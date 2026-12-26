// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analog::{self, Act, Betting, DeckLearner, HandSetup, Showdown, Spot};
use iq_llm::{Client, Config, PictureReading, PictureSetting, Queue, Ticket};
use iq_pad::dev::PadEvent;
use iq_ui::analog::{ButtonSpec, CorrectionRow, Opener};
use iq_ui::analog_ui::{AnalogTable, AnalogTableOptions, Page};
use iq_vision::calib::{Calibration, Surface};
use iq_vision::camera::{Camera, CameraError, ControlError, ControlResult, SharedCamera};
use iq_vision::cards::Deck;
use iq_vision::image::Gray;
use iq_vision::status::Steadiness;
use iq_vision::v4l2::{self, V4l2Camera};
use poker::analysis::{self, Built};
use poker::cards::Card;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub const NO_CAMERA: &str = "No camera was found. Connect a camera to this computer (it looks down at the card table), then choose File > Real cards with the table camera again.";

pub const TAB: &str = "Sho&wdown";

pub const DEVICES_ENV: &str = "POKER_ANALOG_DEVICES";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LockReport {
    pub locked: Vec<&'static str>,
    pub not_offered: Vec<&'static str>,
    pub refused: Vec<&'static str>,
}

impl LockReport {
    pub fn from_results(r: &[ControlResult]) -> LockReport {
        let mut out = LockReport::default();
        for c in r {
            match &c.outcome {
                Ok(()) => out.locked.push(c.control.name()),
                Err(ControlError::NotOffered) => out.not_offered.push(c.control.name()),
                Err(ControlError::Refused(_)) => out.refused.push(c.control.name()),
            }
        }
        out
    }
    pub fn line(&self) -> String {
        let locked = self.locked.join(", ");
        let not: Vec<&str> = self.not_offered.iter().chain(&self.refused).copied().collect();
        let not = not.join(", ");
        match (self.locked.is_empty(), not.is_empty()) {
            (false, true) => format!("Locked on the camera: {locked}."),
            (false, false) => format!("Locked on the camera: {locked}. This camera cannot set {not}."),
            (true, _) => format!("This camera cannot set {not}: keep the light on the table steady."),
        }
    }
}

pub struct LiveDeps {
    pub devices: Vec<PathBuf>,
    pub proc_root: PathBuf,
    pub tracker_home: Option<PathBuf>,
    pub calibration_path: Option<PathBuf>,
    pub pictures_path: Option<PathBuf>,
    pub deck_dir: Option<PathBuf>,
    pub game_folder: Option<PathBuf>,
    pub open: Box<dyn FnMut(&Path) -> Result<Box<dyn Camera>, CameraError>>,
    pub llm: Option<Config>,
    pub steady_frames: u32,
    pub seed: u128,
}

pub fn devices_with(env: &dyn Fn(&str) -> Option<String>) -> Vec<PathBuf> {
    match env(DEVICES_ENV) {
        Some(v) => v.split(':').filter(|s| !s.trim().is_empty()).map(PathBuf::from).collect(),
        None => v4l2::list_devices(),
    }
}

impl LiveDeps {
    pub fn for_this_pc() -> LiveDeps {
        let env = |k: &str| std::env::var(k).ok();
        LiveDeps {
            devices: devices_with(&env),
            proc_root: PathBuf::from("/proc"),
            tracker_home: iq_vision::ownership::default_head_tracker_home(),
            calibration_path: iq_vision::calib::path_with(&env),
            pictures_path: PictureSetting::path_with(&env),
            deck_dir: iq_vision::cards::deck_dir_with(&env),
            game_folder: Some(iq_common::files::player_dir("Poker")),
            open: Box::new(|p: &Path| Ok(Box::new(V4l2Camera::open(p, &v4l2::Request::default())?) as Box<dyn Camera>)),
            llm: None,
            steady_frames: 4,
            seed: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ask {
    spot: Spot,
    suit: Option<u8>,
}

enum Run {
    NotAsked,
    Running { items: Vec<(usize, String, Built, Ticket)>, cfg: Config, started: Instant },
    Done(String),
    Failed(String),
}

struct Outcome {
    bet: Betting,
    record: String,
    story: String,
    run: Run,
    saved: Option<PathBuf>,
}

enum Mode {
    Ready,
    Learning(DeckLearner),
    Reading { steady: Steadiness, rx: Option<mpsc::Receiver<Showdown>> },
    Checking { sd: Showdown, ask: Option<Ask> },
    Betting { bet: Box<Betting>, raise_to: i64 },
    Result(Box<Outcome>),
}

struct State {
    cam: Rc<RefCell<Option<SharedCamera>>>,
    lock: Option<LockReport>,
    cal: Option<Calibration>,
    deck: Deck,
    deck_dir: Option<PathBuf>,
    game_folder: Option<PathBuf>,
    pictures_path: Option<PathBuf>,
    seats: usize,
    button: usize,
    hand: i64,
    mode: Mode,
    message: (String, bool),
    steady_frames: u32,
    seed: u128,
    llm: Option<Config>,
    queue: Option<Queue>,
    timer: Option<slint::Timer>,
    table_timer: Option<slint::Timer>,
    on_close: Option<Box<dyn FnMut()>>,
    closed: bool,
}

pub struct Inner {
    pub table: Rc<AnalogTable>,
    st: RefCell<State>,
}

#[derive(Clone)]
pub struct AnalogPoker(Rc<Inner>);

const SUIT_TEXT: [&str; 4] = ["&Clubs ♣", "&Diamonds ♦", "&Hearts ♥", "&Spades ♠"];
const RANK_TEXT: [&str; 13] = ["&2", "&3", "&4", "&5", "&6", "&7", "&8", "&9", "1&0", "&J", "&Q", "&K", "&A"];

fn gray_of(cam: &mut SharedCamera) -> Result<Option<Gray>, String> {
    match cam.grab() {
        Ok(f) => f.to_rgb().map(|r| Some(r.to_gray())).map_err(|e| e.to_string()),
        Err(CameraError::Timeout) => Ok(None),
        Err(e) => Err(format!("No picture from the camera: {e}")),
    }
}

impl AnalogPoker {
    pub fn open(deps: LiveDeps) -> Result<AnalogPoker, String> {
        if deps.devices.is_empty() {
            return Err(NO_CAMERA.into());
        }
        let slot: Rc<RefCell<Option<SharedCamera>>> = Rc::new(RefCell::new(None));
        let mut open = deps.open;
        let s2 = slot.clone();
        let opener: Opener = Box::new(move |p: &Path| {
            let c = SharedCamera::new(open(p)?);
            *s2.borrow_mut() = Some(c.clone());
            Ok(Box::new(c) as Box<dyn Camera>)
        });
        let opts = AnalogTableOptions {
            game_folder: deps.game_folder.clone(),
            home: iq_common::files::home_dir(),
            surface: Surface::CardTable { north: 0 },
            width_mm: analog::TABLE_MM,
            height_mm: analog::TABLE_MM,
            camera_height_mm: 1000.0,
            devices: deps.devices.clone(),
            proc_root: deps.proc_root.clone(),
            tracker_home: deps.tracker_home.clone(),
            calibration_path: deps.calibration_path.clone(),
            pictures_path: deps.pictures_path.clone(),
            pages: vec![Page::Camera, Page::Calibrate, Page::PictureReading, Page::Corrections],
        };
        let table = Rc::new(AnalogTable::new(opts, opener).map_err(|e| format!("The table camera screens could not open: {e}"))?);
        let mut why = String::new();
        let started = (0..deps.devices.len()).any(|i| match table.pick(i) {
            Ok(()) => true,
            Err(e) => {
                if why.is_empty() {
                    why = e;
                }
                false
            }
        });
        if !started {
            let _ = table.win.hide();
            return Err(format!("{why}. Check that the camera is connected and free, then choose File > Real cards with the table camera again."));
        }
        let (deck, note) = deps.deck_dir.as_deref().map(analog::load_deck).unwrap_or_default();
        let st = State {
            cam: slot,
            lock: None,
            cal: None,
            deck,
            deck_dir: deps.deck_dir,
            game_folder: deps.game_folder,
            pictures_path: deps.pictures_path,
            seats: 6,
            button: 0,
            hand: 1,
            mode: Mode::Ready,
            message: note.map(|n| (n, true)).unwrap_or_default(),
            steady_frames: deps.steady_frames.max(1),
            seed: deps.seed,
            llm: deps.llm,
            queue: None,
            timer: None,
            table_timer: None,
            on_close: None,
            closed: false,
        };
        let me = AnalogPoker(Rc::new(Inner { table: table.clone(), st: RefCell::new(st) }));
        me.wire();
        me.refresh();
        table.win.show().map_err(|e| e.to_string())?;
        Ok(me)
    }

    fn weak(&self) -> Weak<Inner> {
        Rc::downgrade(&self.0)
    }

    fn wire(&self) {
        let t = &self.0.table;
        let up = |w: &Weak<Inner>| w.upgrade().map(AnalogPoker);
        let w = self.weak();
        t.on_accept(move |cal| {
            if let Some(l) = up(&w) {
                l.after_accept(cal);
            }
        });
        let w = self.weak();
        t.on_start(move || {
            if let Some(l) = up(&w) {
                l.0.table.show_page(Page::Game);
                l.refresh();
            }
        });
        let w = self.weak();
        t.on_close(move || {
            if let Some(l) = up(&w) {
                l.close();
            }
        });
        let w = self.weak();
        t.on_game_button(move |id| {
            if let Some(l) = up(&w) {
                l.press(id);
            }
        });
        let w = self.weak();
        t.on_change(move |i| {
            if let Some(l) = up(&w) {
                l.change(i);
            }
        });
    }

    pub fn start_timers(&self) {
        let tt = self.0.table.start_timer();
        let t = slint::Timer::default();
        let w = self.weak();
        t.start(slint::TimerMode::Repeated, Duration::from_millis(80), move || {
            if let Some(l) = w.upgrade().map(AnalogPoker) {
                l.poll();
            }
        });
        let mut st = self.0.st.borrow_mut();
        st.table_timer = Some(tt);
        st.timer = Some(t);
    }

    pub fn table(&self) -> &AnalogTable {
        &self.0.table
    }

    pub fn on_close(&self, f: impl FnMut() + 'static) {
        self.0.st.borrow_mut().on_close = Some(Box::new(f));
    }

    pub fn closed(&self) -> bool {
        self.0.st.borrow().closed
    }
    pub fn lock_report(&self) -> Option<LockReport> {
        self.0.st.borrow().lock.clone()
    }
    pub fn deck_len(&self) -> usize {
        self.0.st.borrow().deck.len()
    }
    pub fn message(&self) -> String {
        self.0.st.borrow().message.0.clone()
    }
    pub fn seats(&self) -> usize {
        self.0.st.borrow().seats
    }
    pub fn button_seat(&self) -> usize {
        self.0.st.borrow().button
    }
    pub fn showdown(&self) -> Option<Showdown> {
        match &self.0.st.borrow().mode {
            Mode::Checking { sd, .. } => Some(sd.clone()),
            _ => None,
        }
    }
    pub fn asking(&self) -> Option<Spot> {
        match &self.0.st.borrow().mode {
            Mode::Checking { ask: Some(a), .. } => Some(a.spot),
            _ => None,
        }
    }
    pub fn learning(&self) -> Option<(usize, String)> {
        match &self.0.st.borrow().mode {
            Mode::Learning(l) => Some((l.learned(), l.prompt())),
            _ => None,
        }
    }
    pub fn betting(&self) -> Option<(Option<usize>, &'static str, i64)> {
        match &self.0.st.borrow().mode {
            Mode::Betting { bet, .. } => Some((bet.to_act(), bet.street(), bet.pot())),
            _ => None,
        }
    }
    pub fn result(&self) -> Option<(String, String, String, Option<PathBuf>)> {
        match &self.0.st.borrow().mode {
            Mode::Result(o) => Some((o.record.clone(), o.story.clone(), run_text(&o.run), o.saved.clone())),
            _ => None,
        }
    }
    pub fn with_result_table<R>(&self, f: impl FnOnce(&poker::window::Window) -> R) -> Option<R> {
        match &self.0.st.borrow().mode {
            Mode::Result(o) => Some(f(&o.bet.w)),
            _ => None,
        }
    }
    pub fn analysing(&self) -> bool {
        matches!(&self.0.st.borrow().mode, Mode::Result(o) if matches!(o.run, Run::Running { .. }))
    }

    fn after_accept(&self, cal: &Calibration) {
        let t = &self.0.table;
        let cam = self.0.st.borrow().cam.borrow().clone();
        let results = cam.map(|mut c| c.lock_automatics()).unwrap_or_default();
        let lock = LockReport::from_results(&results);
        let mut rows: Vec<CorrectionRow> = results
            .iter()
            .map(|r| {
                let mut what = r.control.name().to_string();
                what[..1].make_ascii_uppercase();
                CorrectionRow::new(&what, &r.words(), !r.locked())
            })
            .collect();
        let n = self.0.st.borrow().deck.len();
        rows.push(CorrectionRow::new("Card deck", &if n == 52 { "learned".to_string() } else { format!("{n} of 52 cards learned: learn it first") }, n < 52));
        t.set_corrections(&format!("Calibration accepted. {} Press Start with the camera.", lock.line()), rows);
        {
            let mut st = self.0.st.borrow_mut();
            st.lock = Some(lock);
            st.cal = Some(cal.clone());
        }
        t.show_page(Page::Corrections);
        self.refresh();
    }

    pub fn game_page(&self) -> (String, String, Vec<ButtonSpec>) {
        let st = self.0.st.borrow();
        let hand = st.hand;
        let ready = st.cal.is_some() && st.deck.len() == 52;
        let (title, text, buttons) = match &st.mode {
            Mode::Ready => {
                let text = if st.cal.is_none() {
                    "Calibrate the table first: on the Calibrate page mark the four corners of the playing area, then Accept.".to_string()
                } else if st.deck.len() < 52 {
                    format!("The camera needs to learn this deck first ({} of 52 cards known): press Learn this deck.", st.deck.len())
                } else {
                    let asks: Vec<String> = (0..st.seats).map(lay_down_words).collect();
                    format!(
                        "{} seats, the button at {}. Play the hand with the real cards; nothing is analysed until the hand is over.\n\
                         When the hand is over:\n{}\n(A player who folded lays theirs down too, so the review sees every decision; \
                         cards that are gone can be marked Mucked.) The board stays in one row in the middle, flop, turn, river from \
                         left to right. Then press Read the showdown.",
                        st.seats,
                        analog::seat_name(st.button),
                        asks.join("\n")
                    )
                };
                (
                    format!("Poker: hand {hand}"),
                    text,
                    vec![
                        ButtonSpec::new("learn", "Learn this &deck").enabled(st.cal.is_some()),
                        ButtonSpec::new("read", "&Read the showdown").enabled(ready).primary(true),
                        ButtonSpec::new("fewer", "&Fewer seats").enabled(st.seats > analog::MIN_SEATS),
                        ButtonSpec::new("more", "M&ore seats").enabled(st.seats < analog::MAX_SEATS),
                        ButtonSpec::new("button", "Move the &button"),
                        ButtonSpec::new("close", "Close (&X)"),
                    ],
                )
            }
            Mode::Learning(l) => (
                format!("Learn this deck: {} of 52 cards", l.learned()),
                l.prompt(),
                vec![ButtonSpec::new("back", "&Back one card").enabled(l.learned() > 0), ButtonSpec::new("stop", "&Stop learning")],
            ),
            Mode::Reading { rx, .. } => (
                format!("Poker: hand {hand}"),
                if rx.is_some() { "Reading the cards ...".into() } else { "Hands away from the table: waiting for a steady picture ...".into() },
                vec![ButtonSpec::new("stop", "&Stop reading")],
            ),
            Mode::Checking { sd, ask } => match ask {
                Some(a) => {
                    let likely = sd.slot(a.spot).map(|s| s.likely()).unwrap_or_default();
                    let q = format!("{}: which card is it?", a.spot.words());
                    let mut v: Vec<ButtonSpec> = vec![];
                    match a.suit {
                        None => {
                            for (k, c) in likely.iter().filter(|&&c| sd.holder(c).is_none_or(|h| h == a.spot)).take(3).enumerate() {
                                v.push(ButtonSpec::new(&format!("card:{}", c.0), &analog::card_short(*c)).primary(k == 0));
                            }
                            for (s, text) in SUIT_TEXT.iter().enumerate() {
                                v.push(ButtonSpec::new(&format!("suit:{s}"), text));
                            }
                            if matches!(a.spot, Spot::Seat(..)) {
                                v.push(ButtonSpec::new("muck", "M&ucked: not shown"));
                            }
                            v.push(ButtonSpec::new("again", "Read a&gain"));
                            (format!("Poker: hand {hand}"), format!("{q} Choose a likely card, or its suit."), v)
                        }
                        Some(s) => {
                            for r in (0..13u8).rev() {
                                let c = Card::new(r, s);
                                let free = sd.holder(c).is_none_or(|h| h == a.spot);
                                v.push(ButtonSpec::new(&format!("card:{}", c.0), RANK_TEXT[r as usize]).enabled(free));
                            }
                            v.push(ButtonSpec::new("suits", "&Other suit"));
                            (format!("Poker: hand {hand}"), format!("{q} The {}: choose the rank.", ["clubs", "diamonds", "hearts", "spades"][s as usize]), v)
                        }
                    }
                }
                None => {
                    let check = sd.check();
                    let mut text = format!("Read by the camera: {} of {} cards.\n{}", sd.read_count(), sd.spots().len(), sd.summary());
                    let missing: Vec<String> = sd.seats_without_cards().into_iter().map(lay_down_words).collect();
                    if !missing.is_empty() {
                        text.push_str(&format!("\n{}\nThen press Read again (or mark the cards Mucked on the Corrections page).", missing.join("\n")));
                    }
                    match &check {
                        Ok(_) => text.push_str("\nCheck the cards (change any on the Corrections page), then press Done to enter the betting."),
                        Err(e) => text.push_str(&format!("\n{e}")),
                    }
                    (
                        format!("Poker: hand {hand}, the showdown"),
                        text,
                        vec![
                            ButtonSpec::new("done", "&Done").enabled(check.is_ok()).primary(true),
                            ButtonSpec::new("edit", "&Edit the cards"),
                            ButtonSpec::new("again", "Read a&gain"),
                            ButtonSpec::new("quit", "&Quit this hand"),
                        ],
                    )
                }
            },
            Mode::Betting { bet, raise_to } => {
                let (title, text) = betting_text(bet);
                let mut v = vec![];
                if bet.done() {
                    v.push(ButtonSpec::new("finish", "&Done").primary(true));
                } else {
                    let to_call = bet.to_call();
                    v.push(ButtonSpec::new("fold", "&Fold"));
                    v.push(if to_call > 0 { ButtonSpec::new("call", &format!("&Call {to_call}")) } else { ButtonSpec::new("call", "Chec&k") });
                    match bet.raise_range() {
                        Some((least, most)) => {
                            let to = (*raise_to).clamp(least, most);
                            let verb = if bet.is_bet() { "&Bet" } else { "&Raise to" };
                            v.push(ButtonSpec::new("raise", &format!("{verb} {to}")));
                            v.push(ButtonSpec::new("up", "Raise &up").enabled(to < most));
                            v.push(ButtonSpec::new("down", "Raise dow&n").enabled(to > least));
                            v.push(ButtonSpec::new("allin", "All &in"));
                        }
                        None => {}
                    }
                }
                v.push(ButtonSpec::new("undo", "Und&o").enabled(!bet.acts().is_empty()));
                v.push(ButtonSpec::new("quit", "&Quit this hand"));
                (title, text, v)
            }
            Mode::Result(o) => {
                let winner: Vec<&str> = o.record.lines().filter(|l| l.starts_with("WINNER") || l.starts_with("  Main pot") || l.starts_with("  Side pot")).collect();
                let mut text = format!("{}\n\n{}", winner.join("\n"), o.story);
                let a = run_text(&o.run);
                if !a.is_empty() {
                    text.push_str(&format!("\n\n{a}"));
                }
                if let Some(p) = &o.saved {
                    text.push_str(&format!("\n\nSaved to {}", p.display()));
                }
                (
                    format!("Poker: hand {hand}, the analysis"),
                    text,
                    vec![
                        ButtonSpec::new("analyse", "&Analyse the hand").enabled(!matches!(o.run, Run::Running { .. })).primary(matches!(o.run, Run::NotAsked)),
                        ButtonSpec::new("save", "&Save the hand"),
                        ButtonSpec::new("next", "Next &hand"),
                        ButtonSpec::new("close", "Close (&X)"),
                    ],
                )
            }
        };
        let text = match &st.message {
            (m, _) if !m.is_empty() => format!("{text}\n\n{m}"),
            _ => text,
        };
        (title, text, buttons)
    }

    pub fn correction_buttons(&self) -> Vec<ButtonSpec> {
        let st = self.0.st.borrow();
        match &st.mode {
            Mode::Ready => vec![
                ButtonSpec::new("learn", "Learn this &deck").enabled(st.cal.is_some()),
                ButtonSpec::new("read", "&Read the showdown").enabled(st.cal.is_some() && st.deck.len() == 52),
            ],
            Mode::Checking { sd, ask: None } => {
                vec![ButtonSpec::new("done", "&Done").enabled(sd.check().is_ok()), ButtonSpec::new("again", "Read a&gain")]
            }
            _ => vec![],
        }
    }

    pub fn press(&self, id: &str) {
        match id {
            "learn" => {
                let mut st = self.0.st.borrow_mut();
                if matches!(st.mode, Mode::Ready)
                    && let Some(cal) = st.cal.clone()
                {
                    let n = st.steady_frames;
                    st.mode = Mode::Learning(DeckLearner::new(cal, n));
                    st.message = Default::default();
                }
                drop(st);
                self.0.table.show_page(Page::Game);
            }
            "back" => {
                if let Mode::Learning(l) = &mut self.0.st.borrow_mut().mode {
                    l.back();
                }
            }
            "read" | "again" => self.start_read(),
            "fewer" | "more" => {
                let mut st = self.0.st.borrow_mut();
                if matches!(st.mode, Mode::Ready) {
                    st.seats = if id == "more" { st.seats + 1 } else { st.seats - 1 }.clamp(analog::MIN_SEATS, analog::MAX_SEATS);
                    st.button %= st.seats;
                }
            }
            "button" => {
                let mut st = self.0.st.borrow_mut();
                if matches!(st.mode, Mode::Ready) {
                    st.button = (st.button + 1) % st.seats;
                }
            }
            "stop" => {
                let mut st = self.0.st.borrow_mut();
                let msg = match st.mode {
                    Mode::Learning(_) => "Learning stopped; the deck kept is the one learned before.",
                    _ => "Reading stopped.",
                };
                st.mode = Mode::Ready;
                st.message = (msg.into(), false);
            }
            "quit" => {
                let mut st = self.0.st.borrow_mut();
                st.mode = Mode::Ready;
                st.message = ("The hand was put aside; nothing is recorded.".into(), false);
            }
            "edit" => self.0.table.show_page(Page::Corrections),
            c if c.starts_with("suit:") => {
                if let Mode::Checking { ask: Some(a), .. } = &mut self.0.st.borrow_mut().mode {
                    a.suit = c[5..].parse::<u8>().ok().filter(|s| *s < 4);
                }
            }
            "suits" => {
                if let Mode::Checking { ask: Some(a), .. } = &mut self.0.st.borrow_mut().mode {
                    a.suit = None;
                }
            }
            c if c.starts_with("card:") => {
                if let Some(card) = c[5..].parse::<u8>().ok().filter(|n| *n < 52).map(Card) {
                    self.answer_card(card);
                }
            }
            "muck" => {
                let mut st = self.0.st.borrow_mut();
                if let Mode::Checking { sd, ask } = &mut st.mode
                    && let Some(Ask { spot: Spot::Seat(s, _), .. }) = *ask
                {
                    sd.muck(s);
                    *ask = next_ask(sd);
                    st.message = (format!("{}'s cards are left out (not shown).", analog::seat_name(s)), false);
                }
            }
            "done" => self.start_betting(),
            "fold" => self.bet(Act::Fold),
            "call" => self.bet(Act::CheckCall),
            "allin" => self.bet(Act::AllIn),
            "raise" => {
                let to = match &self.0.st.borrow().mode {
                    Mode::Betting { bet, raise_to } => bet.raise_range().map(|(a, b)| (*raise_to).clamp(a, b)),
                    _ => None,
                };
                if let Some(to) = to {
                    self.bet(Act::RaiseTo(to));
                }
            }
            "up" | "down" => {
                if let Mode::Betting { bet, raise_to } = &mut self.0.st.borrow_mut().mode
                    && let Some((least, most)) = bet.raise_range()
                {
                    let step = bet.big_blind();
                    let now = (*raise_to).clamp(least, most);
                    *raise_to = if id == "up" { now + step } else { now - step }.clamp(least, most);
                }
            }
            "undo" => {
                if let Mode::Betting { bet, raise_to } = &mut self.0.st.borrow_mut().mode {
                    bet.undo();
                    *raise_to = bet.raise_range().map_or(0, |r| r.0);
                }
            }
            "finish" => self.finish_hand(),
            "analyse" => self.start_analysis(),
            "save" => self.save(),
            "next" => {
                let mut st = self.0.st.borrow_mut();
                if matches!(st.mode, Mode::Result(_)) {
                    st.hand += 1;
                    st.button = (st.button + 1) % st.seats;
                    st.mode = Mode::Ready;
                    st.message = Default::default();
                }
            }
            "close" => {
                self.close();
                return;
            }
            _ => {}
        }
        self.refresh();
    }

    fn change(&self, i: usize) {
        {
            let mut st = self.0.st.borrow_mut();
            if let Mode::Checking { sd, ask } = &mut st.mode {
                if let Some(&spot) = sd.spots().get(i) {
                    *ask = Some(Ask { spot, suit: None });
                }
            }
        }
        self.0.table.show_page(Page::Game);
        self.refresh();
    }

    fn answer_card(&self, card: Card) {
        let mut st = self.0.st.borrow_mut();
        let Mode::Checking { sd, ask } = &mut st.mode else { return };
        let Some(a) = *ask else { return };
        match sd.fill(a.spot, card) {
            Ok(()) => {
                *ask = next_ask(sd);
                st.message = Default::default();
            }
            Err(e) => st.message = (e, true),
        }
    }

    fn start_read(&self) {
        let mut st = self.0.st.borrow_mut();
        if !matches!(st.mode, Mode::Ready | Mode::Checking { .. }) {
            return;
        }
        if st.cal.is_none() || st.deck.len() < 52 {
            st.message = ("Calibrate the table and learn this deck first.".into(), true);
            return;
        }
        let mut steady = Steadiness::default();
        steady.need = st.steady_frames;
        st.mode = Mode::Reading { steady, rx: None };
        st.message = Default::default();
        drop(st);
        self.0.table.show_page(Page::Game);
    }

    fn start_betting(&self) {
        let mut st = self.0.st.borrow_mut();
        let Mode::Checking { sd, ask: None } = &st.mode else { return };
        let known = match sd.check() {
            Ok(k) => k,
            Err(e) => {
                st.message = (e, true);
                return;
            }
        };
        let setup = HandSetup { known, button: st.button, hand_number: st.hand, seed: st.seed.wrapping_add(st.hand as u128) };
        match Betting::new(setup) {
            Ok(bet) => {
                let raise_to = bet.raise_range().map_or(0, |r| r.0);
                st.mode = Mode::Betting { bet: Box::new(bet), raise_to };
                st.message = Default::default();
            }
            Err(e) => st.message = (e, true),
        }
        drop(st);
        self.0.table.show_page(Page::Game);
    }

    fn bet(&self, a: Act) {
        let mut st = self.0.st.borrow_mut();
        let Mode::Betting { bet, raise_to } = &mut st.mode else { return };
        match bet.act(a) {
            Ok(()) => {
                *raise_to = bet.raise_range().map_or(0, |r| r.0);
                st.message = Default::default();
            }
            Err(e) => st.message = (e, true),
        }
    }

    fn finish_hand(&self) {
        let mut st = self.0.st.borrow_mut();
        let Mode::Betting { bet, .. } = &st.mode else { return };
        if let Err(e) = bet.finish_check() {
            st.message = (e, true);
            return;
        }
        let hms = poker::savegame::local_iso_now().get(11..19).unwrap_or("00:00:00").to_string();
        let Mode::Betting { bet, .. } = std::mem::replace(&mut st.mode, Mode::Ready) else { return };
        let record = analog::hand_record(&bet.w, &hms);
        let story = analog::story(&bet.w);
        st.mode = Mode::Result(Box::new(Outcome { bet: *bet, record, story, run: Run::NotAsked, saved: None }));
        st.message = Default::default();
    }

    fn start_analysis(&self) {
        let mut guard = self.0.st.borrow_mut();
        let st = &mut *guard;
        let Mode::Result(o) = &mut st.mode else { return };
        if matches!(o.run, Run::Running { .. }) {
            return;
        }
        let cfg = st.llm.clone().unwrap_or_else(Config::load);
        let (w, mode) = match o.bet.analysis_table() {
            Ok(x) => x,
            Err(e) => {
                o.run = Run::Failed(e);
                return;
            }
        };
        let mut built = vec![];
        for seat in o.bet.analysed_seats() {
            if let Some(b) = analysis::build_for(&w, seat, mode, &cfg) {
                built.push((seat, w.g.players[seat].name.clone(), b));
            }
        }
        if built.is_empty() {
            o.run = Run::Failed("There is nothing to analyse: no seat that showed its cards made a decision.".into());
            return;
        }
        let queue = st.queue.get_or_insert_with(|| Queue::new(Client::new(cfg.clone())));
        let items = built
            .into_iter()
            .map(|(seat, name, b)| {
                let t = match analysis::cache().filter(|_| !b.cache_key.is_empty()).and_then(|c| c.load(&b.cache_key)) {
                    Some(v) => Ticket::ready(Ok(v)),
                    None => {
                        analysis::note_used(&b);
                        queue.submit(b.request.clone())
                    }
                };
                (seat, name, b, t)
            })
            .collect();
        o.run = Run::Running { items, cfg, started: Instant::now() };
    }

    fn save(&self) {
        let mut st = self.0.st.borrow_mut();
        let dir = st.game_folder.clone();
        let Mode::Result(o) = &mut st.mode else { return };
        let Some(dir) = dir else {
            st.message = ("There is no Poker folder to save the hand in.".into(), true);
            return;
        };
        let analysis = match &o.run {
            Run::Done(t) => Some(t.clone()),
            _ => None,
        };
        match analog::save_hand(&o.bet.w, analysis.as_deref(), &dir, &poker::savegame::local_iso_now()) {
            Ok(p) => {
                o.saved = Some(p);
                st.message = Default::default();
            }
            Err(e) => st.message = (e, true),
        }
    }

    pub fn poll(&self) {
        let mut changed = false;
        {
            let mut guard = self.0.st.borrow_mut();
            let st = &mut *guard;
            let cam = st.cam.borrow().clone();
            match &mut st.mode {
                Mode::Ready | Mode::Checking { .. } | Mode::Betting { .. } => {}
                Mode::Learning(l) => {
                    match cam.map(|mut c| gray_of(&mut c)) {
                        Some(Ok(Some(g))) => {
                            if let Some(c) = l.feed(&g) {
                                st.message = (format!("Learned: the {}.", analog::card_words(c)), false);
                            } else if !l.note.is_empty() {
                                st.message = (l.note.clone(), true);
                            }
                            changed = true;
                        }
                        Some(Ok(None)) => {}
                        Some(Err(e)) => st.message = (e, true),
                        None => st.message = ("The camera is not open.".into(), true),
                    }
                    if l.done() {
                        let saved = match &st.deck_dir {
                            Some(d) => l.save(d).map(|deck| (deck, d.clone())),
                            None => Err("There is no settings folder to keep the deck in.".into()),
                        };
                        match saved {
                            Ok((deck, d)) => {
                                st.deck = deck;
                                st.message = (format!("The deck is learned: 52 cards, kept in {}.", d.display()), false);
                            }
                            Err(e) => st.message = (format!("The deck could not be kept: {e}"), true),
                        }
                        st.mode = Mode::Ready;
                    }
                }
                Mode::Reading { steady, rx } => {
                    if let Some(r) = rx {
                        match r.try_recv() {
                            Ok(sd) => {
                                let note = sd.notes.join(" ");
                                let ask = next_ask(&sd);
                                st.mode = Mode::Checking { sd, ask };
                                st.message = (note, false);
                                changed = true;
                            }
                            Err(mpsc::TryRecvError::Empty) => {}
                            Err(mpsc::TryRecvError::Disconnected) => {
                                st.mode = Mode::Ready;
                                st.message = ("The picture reading failed: read the showdown again.".into(), true);
                                changed = true;
                            }
                        }
                    } else {
                        match cam.map(|mut c| gray_of(&mut c)) {
                            Some(Ok(Some(g))) => {
                                if steady.feed(&g) {
                                    let (tx, r) = mpsc::channel();
                                    let cal = analog::poker_calibration(st.cal.as_ref().expect("calibrated"), st.seats);
                                    let deck = st.deck.clone();
                                    let reading = PictureSetting::read_or_default(st.pictures_path.as_deref());
                                    let cfg = st.llm.clone();
                                    std::thread::spawn(move || {
                                        let sd = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read_with_model(&g, &cal, &deck, reading, cfg)));
                                        if let Ok(sd) = sd {
                                            let _ = tx.send(sd);
                                        }
                                    });
                                    *rx = Some(r);
                                    changed = true;
                                }
                            }
                            Some(Ok(None)) => {}
                            Some(Err(e)) => st.message = (e, true),
                            None => st.message = ("The camera is not open.".into(), true),
                        }
                    }
                }
                Mode::Result(o) => {
                    if let Run::Running { items, cfg, started } = &o.run
                        && items.iter().all(|(_, _, _, t)| t.is_done())
                    {
                        let _ = started;
                        let mut texts = vec![];
                        let mut failure = None;
                        for (_, name, b, t) in items {
                            match t.wait() {
                                Ok(v) => {
                                    if let Some(c) = analysis::cache().filter(|_| !b.cache_key.is_empty()) {
                                        let _ = c.store(&b.cache_key, &v);
                                    }
                                    texts.push(format!("{}\n{}", analysis::render(b, &v).trim_end(), analysis::written_by(cfg.current_backend().writer())));
                                }
                                Err(e) => {
                                    let msg = analysis::error_text(&e, cfg);
                                    texts.push(format!("{name}: {msg}"));
                                    failure.get_or_insert(msg);
                                }
                            }
                        }
                        o.run = match failure {
                            Some(f) if texts.iter().all(|t| t.contains(&f)) => Run::Failed(f),
                            _ => Run::Done(texts.join("\n\n")),
                        };
                        changed = true;
                    }
                }
            }
        }
        if changed {
            self.refresh();
        }
    }

    pub fn pad(&self, e: &PadEvent) -> bool {
        let took = self.0.table.pad(e, iq_ui::pad::rgb(iq_sgwplay::lobby::SEAT_COLOURS[0]));
        self.refresh();
        took
    }

    pub fn key(&self, text: &str, ctrl: bool, alt: bool) -> bool {
        let r = self.0.table.key(text, ctrl, alt);
        self.refresh();
        r
    }

    pub fn close(&self) {
        let f = {
            let mut st = self.0.st.borrow_mut();
            if st.closed {
                return;
            }
            st.mode = Mode::Ready;
            st.timer = None;
            st.table_timer = None;
            *st.cam.borrow_mut() = None;
            st.closed = true;
            st.on_close.take()
        };
        drop(self.0.table.take_camera());
        let _ = self.0.table.win.hide();
        if let Some(mut f) = f {
            f();
        }
    }

    pub fn refresh(&self) {
        if self.closed() {
            return;
        }
        let (title, text, buttons) = self.game_page();
        let t = &self.0.table;
        if let Err(e) = t.set_game_page(TAB, &title, &text, buttons) {
            eprintln!("poker analog: {e}");
        }
        if let Err(e) = t.set_game_buttons(Page::Corrections, self.correction_buttons()) {
            eprintln!("poker analog: {e}");
        }
        let rows = match &self.0.st.borrow().mode {
            Mode::Checking { sd, .. } => Some((
                format!("The showdown: {} of {} cards read by the camera. Change any card that is wrong.", sd.read_count(), sd.spots().len()),
                sd.spots()
                    .into_iter()
                    .map(|s| {
                        let slot = sd.slot(s);
                        let read = slot.and_then(|x| x.card()).map_or("not known yet".to_string(), analog::card_words);
                        CorrectionRow::new(&s.words(), &read, slot.is_some_and(|x| x.card().is_none()))
                    })
                    .collect::<Vec<_>>(),
            )),
            _ => None,
        };
        if let Some((title, rows)) = rows {
            t.set_corrections(&title, rows);
        }
    }
}

fn next_ask(sd: &Showdown) -> Option<Ask> {
    sd.to_fix().first().map(|&spot| Ask { spot, suit: None })
}

pub fn lay_down_words(seat: usize) -> String {
    format!("Player at {}: please lay your two cards face up in your zone.", analog::seat_name(seat).to_lowercase())
}

fn betting_text(bet: &Betting) -> (String, String) {
    let n = bet.setup.hand_number;
    let log = bet.log_tail(6).join("\n");
    if bet.done() {
        let check = bet.finish_check().err().map(|e| format!("\n{e}")).unwrap_or_default();
        return (format!("Poker: hand {n}, the betting"), format!("The betting is over. Pot {}.\n{log}{check}\nPress Done to see the hand.", bet.pot()));
    }
    let seat = bet.to_act().unwrap_or(0);
    let to_call = bet.to_call();
    let call = if to_call > 0 { format!("{to_call} to call") } else { "nothing to call".to_string() };
    (
        format!("Poker: hand {n}, the betting ({})", bet.street()),
        format!(
            "Enter the betting as it went at the table, one action at a time (blinds {}/{}, each seat starts with {}).\n{}: {}'s turn, {call}, pot {}.\n{log}",
            poker::game::BLIND_LEVELS[0].0,
            poker::game::BLIND_LEVELS[0].1,
            poker::game::STARTING_STACK,
            bet.street(),
            analog::seat_name(seat),
            bet.pot()
        ),
    )
}

fn run_text(r: &Run) -> String {
    match r {
        Run::NotAsked => String::new(),
        Run::Running { started, .. } => format!("Asking the model for the analysis: {} s ...", started.elapsed().as_secs()),
        Run::Done(t) => t.clone(),
        Run::Failed(e) => e.clone(),
    }
}

fn read_with_model(g: &Gray, cal: &Calibration, deck: &Deck, reading: PictureSetting, cfg: Option<Config>) -> Showdown {
    if reading.reading == PictureReading::Off {
        return analog::read_showdown(g, cal, deck, None);
    }
    let client = Client::new(cfg.unwrap_or_else(Config::load));
    let model = iq_vision::cards::ModelReader { client: &client, setting: reading };
    analog::read_showdown(g, cal, deck, Some(&model))
}

trait ReadOrDefault {
    fn read_or_default(p: Option<&Path>) -> PictureSetting;
}

impl ReadOrDefault for PictureSetting {
    fn read_or_default(p: Option<&Path>) -> PictureSetting {
        p.map(PictureSetting::read).unwrap_or_default()
    }
}
