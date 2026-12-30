// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analog::{self, Ask, AuctionEntry, BoardSetup, SessionResult, TableScreens, TrackerConfig};
use crate::camtricks::{self, Question, Readings, TrickEvent, TrickReader, Zone};
use crate::{AnalogButton, AnalogLiveWindow, LiveChoice, LiveZone, PadRing};
use biq_core::game::Game;
use biq_core::models::*;
use biq_core::sgw;
use iq_pad::dev::PadEvent;
use iq_ui::analog::{button_for_letter, ButtonSpec, CorrectionRow, Opener};
use iq_ui::analog_ui::{AnalogTable, AnalogTableOptions, Page};
use iq_ui::pointpad::WindowGrid;
use iq_vision::calib::{Calibration, Surface};
use iq_vision::camera::{Camera, CameraError, CameraInfo, ControlError, ControlResult, Frame, SharedCamera};
use iq_vision::cards::{Deck, DeckError};
use iq_vision::image::{Gray, Rgb};
use iq_vision::Pt;
use iq_vision::status::Steadiness;
use iq_vision::v4l2::{self, V4l2Camera};
use slint::{ComponentHandle, Image, Model, ModelRc, Rgb8Pixel, SharedPixelBuffer, VecModel};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

pub const TABLE_MM: f64 = 900.0;

pub const PLAY_MM: f64 = 500.0;

pub const AUTO_SAVES: u32 = 3;

pub const REREAD: u32 = 25;

pub const KEEP_FRAMES: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Scan,
    Cards,
}

pub const NO_CAMERA: &str =
    "No camera was found. Connect a camera to this computer (it looks down at the card table), then choose File > A real table with the table camera again.";

pub const TEXT_VIEW: &str = "bridge_camera";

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
    pub cfg: TrackerConfig,
}

impl LiveDeps {
    pub fn for_this_pc() -> LiveDeps {
        let env = |k: &str| std::env::var(k).ok();
        let devices = match std::env::var("BIQ_ANALOG_DEVICES") {
            Ok(v) => v.split(':').filter(|s| !s.trim().is_empty()).map(PathBuf::from).collect(),
            Err(_) => v4l2::list_devices(),
        };
        LiveDeps {
            devices,
            proc_root: PathBuf::from("/proc"),
            tracker_home: iq_vision::ownership::default_head_tracker_home(),
            calibration_path: iq_vision::calib::path_with(&env),
            pictures_path: iq_llm::PictureSetting::path_with(&env),
            deck_dir: deck_dir_with(&env),
            game_folder: Some(crate::paths::player_dir()),
            open: Box::new(|p: &Path| Ok(Box::new(V4l2Camera::open(p, &v4l2::Request::default())?) as Box<dyn Camera>)),
            cfg: TrackerConfig::default(),
        }
    }
}

pub use iq_vision::cards::{deck_dir_with, DECK_FOLDER};

pub fn load_deck(dir: &Path) -> (Deck, Option<String>) {
    match Deck::load(dir) {
        Ok(d) => (d, None),
        Err(DeckError::Missing(_)) => (Deck::default(), None),
        Err(e) => (Deck::default(), Some(format!("{e}: learn this deck again."))),
    }
}

pub fn learn_order(k: usize) -> Card {
    Card::new((k / 13) as Suit, (k % 13) as u8)
}

fn card_words(c: Card) -> String {
    analog::to_card_id(c).words()
}

pub struct DeckLearner {
    cal: Calibration,
    faces: Vec<(Card, Gray)>,
    steady: Steadiness,
    await_clear: bool,
    pub note: String,
}

impl DeckLearner {
    pub fn new(cal: Calibration, steady_frames: u32) -> DeckLearner {
        let mut steady = Steadiness::default();
        steady.need = steady_frames.max(1);
        DeckLearner { cal, faces: vec![], steady, await_clear: false, note: String::new() }
    }
    pub fn learned(&self) -> usize {
        self.faces.len()
    }
    pub fn wanted(&self) -> Option<Card> {
        (self.faces.len() < 52).then(|| learn_order(self.faces.len()))
    }
    pub fn done(&self) -> bool {
        self.faces.len() == 52
    }
    pub fn feed(&mut self, g: &Gray) -> Option<Card> {
        if self.done() || !self.steady.feed(g) {
            return None;
        }
        let (w, h) = (self.cal.width_mm, self.cal.height_mm);
        let seen: Vec<_> = iq_vision::cardzones::table_cards(g, &self.cal)
            .into_iter()
            .filter(|f| {
                let at = self.cal.table_point(f.centre);
                (0.0..=w).contains(&at.x) && (0.0..=h).contains(&at.y)
            })
            .collect();
        if self.await_clear {
            if seen.is_empty() {
                self.await_clear = false;
            }
            return None;
        }
        match seen.len() {
            0 => None,
            1 => {
                let c = self.wanted()?;
                self.faces.push((c, analog::upright(analog::card_face(g, &seen[0]))));
                self.await_clear = true;
                self.note.clear();
                Some(c)
            }
            n => {
                self.note = format!("The camera sees {n} cards: lay one card at a time.");
                None
            }
        }
    }
    pub fn back(&mut self) {
        self.faces.pop();
        self.await_clear = false;
        self.note.clear();
    }
    pub fn prompt(&self) -> String {
        match (self.wanted(), self.await_clear, self.faces.last()) {
            (None, _, _) => "All 52 cards are learned.".into(),
            (Some(_), true, Some((c, _))) => format!("The {} is learned ({} of 52). Take it away.", card_words(*c), self.faces.len()),
            (Some(c), _, _) => format!("Card {} of 52: lay the {} face up on the table, alone.", self.faces.len() + 1, card_words(c)),
        }
    }
    pub fn save(&self, dir: &Path) -> Result<Deck, String> {
        if !self.done() {
            return Err(format!("Only {} of 52 cards are learned.", self.faces.len()));
        }
        let mut deck = Deck::default();
        for (c, face) in &self.faces {
            deck.learn(analog::to_card_id(*c), face);
        }
        deck.save(dir).map_err(|e| e.to_string())?;
        Ok(deck)
    }
}

pub enum ToUi {
    Status(String),
    Preview(Rgb),
    Ask(Ask),
    Auction(BoardSetup),
    Playing(usize),
    Done(Result<(SessionResult, String), String>),
}

pub enum FromUi {
    Card(Option<Card>),
    Calls(Option<Vec<Bid>>),
}

struct Watched {
    inner: Box<dyn Camera>,
    tx: mpsc::Sender<ToUi>,
    stop: Arc<AtomicBool>,
    n: u64,
}

impl Camera for Watched {
    fn info(&self) -> CameraInfo {
        self.inner.info()
    }
    fn grab(&mut self) -> Result<Frame, CameraError> {
        if self.stop.load(Ordering::SeqCst) {
            return Err(CameraError::End);
        }
        let f = self.inner.grab()?;
        if self.n % 4 == 0
            && let Ok(rgb) = f.to_rgb()
        {
            let _ = self.tx.send(ToUi::Preview(rgb));
        }
        self.n += 1;
        Ok(f)
    }
}

pub struct LiveScreens {
    cam: Option<Box<dyn Camera>>,
    cal: Calibration,
    deck: Option<Deck>,
    setup: BoardSetup,
    tx: mpsc::Sender<ToUi>,
    rx: mpsc::Receiver<FromUi>,
    claim: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
}

impl TableScreens for LiveScreens {
    fn camera(&mut self) -> Result<Box<dyn Camera>, String> {
        let inner = self.cam.take().ok_or("The camera is not open.")?;
        Ok(Box::new(Watched { inner, tx: self.tx.clone(), stop: self.stop.clone(), n: 0 }))
    }
    fn calibration(&mut self) -> Result<Calibration, String> {
        Ok(self.cal.clone())
    }
    fn deck(&mut self) -> Result<Deck, String> {
        self.deck.take().ok_or_else(|| "The deck is not learned yet.".into())
    }
    fn setup(&mut self) -> BoardSetup {
        self.setup.clone()
    }
    fn auction(&mut self, setup: &BoardSetup, _hands: &[Vec<Card>; 4]) -> Option<Vec<Bid>> {
        self.tx.send(ToUi::Auction(setup.clone())).ok()?;
        loop {
            if let FromUi::Calls(c) = self.rx.recv().ok()? {
                return c;
            }
        }
    }
    fn pick_card(&mut self, ask: &Ask) -> Option<Card> {
        self.tx.send(ToUi::Ask(ask.clone())).ok()?;
        loop {
            if let FromUi::Card(c) = self.rx.recv().ok()? {
                return c;
            }
        }
    }
    fn claim(&mut self, game: &Game, _camera_ended: bool) -> Option<i64> {
        let played = game.board.tricks.len() * 4 + game.board.current_trick.as_ref().map_or(0, |t| t.cards.len());
        let _ = self.tx.send(ToUi::Playing(played));
        self.claim.swap(false, Ordering::SeqCst).then(|| 13 - game.board.defense_tricks)
    }
    fn status(&mut self, line: &str) {
        let _ = self.tx.send(ToUi::Status(line.to_string()));
    }
}

enum Pending {
    Card(Ask),
    Auction(AuctionEntry),
}

struct Run {
    rx: mpsc::Receiver<ToUi>,
    tx: mpsc::Sender<FromUi>,
    claim: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    pending: Option<Pending>,
    played: Option<usize>,
    claimed: bool,
}

enum Mode {
    Ready,
    Learning(DeckLearner),
    Board(Run),
    Cards(Box<CardsRun>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stage {
    Auction(AuctionEntry),
    Play,
    FixSeat,
    FixCard(Seat),
    ClaimTotal,
    Rest(Seat),
    PassedOut,
}

pub struct CardsRun {
    pub setup: BoardSetup,
    pub stage: Stage,
    pub reader: Option<TrickReader>,
    steady: Steadiness,
    pub zones: [Zone; 4],
    faces: [Option<Rgb>; 4],
    detail: [String; 4],
    pub rest: [Vec<Card>; 4],
    since_read: u32,
    picture_steady: bool,
    auto_saves: u32,
    last_auto: Option<Instant>,
    pub announce: String,
}

impl CardsRun {
    fn new(setup: BoardSetup, cal: Option<&Calibration>, steady_frames: u32) -> CardsRun {
        let mut steady = Steadiness::default();
        steady.need = steady_frames.max(1);
        if let Some(c) = cal {
            steady.set_region(c.corners_px.to_vec());
        }
        CardsRun {
            stage: Stage::Auction(AuctionEntry::new(setup.dealer)),
            setup,
            reader: None,
            steady,
            zones: [Zone::Empty, Zone::Empty, Zone::Empty, Zone::Empty],
            faces: [None, None, None, None],
            detail: Default::default(),
            rest: Default::default(),
            since_read: 0,
            picture_steady: false,
            auto_saves: 0,
            last_auto: None,
            announce: String::new(),
        }
    }
}

pub fn zone_of(seat: Seat, p: &iq_vision::cardzones::PlaceReading) -> Zone {
    use iq_vision::cardzones::PlaceReading as P;
    let who = camtricks::SEAT_WORDS[seat as usize];
    match p {
        P::Empty => Zone::Empty,
        P::Card { card, confidence, sure, .. } => Zone::Card { card: analog::to_card(*card), confidence: *confidence, sure: *sure },
        P::Several(n) => Zone::Unclear(format!("{n} cards lie in front of {who}: one card in each place, please.")),
        P::Covered => Zone::Unclear(format!("Something covers {who}'s place (a hand, or cards overlapping).")),
        P::Between(o) => Zone::Unclear(format!(
            "A card lies between {who}'s and {}'s places: move it in front of its player.",
            camtricks::SEAT_WORDS[*o as usize % 4]
        )),
    }
}

pub fn progress_path(folder: &Path) -> PathBuf {
    folder.join("camera_board_unfinished.txt")
}

pub fn save_diagnostics(dir: PathBuf, frames: Vec<Rgb>, cal: Option<Calibration>, notes: String) -> std::thread::JoinHandle<Result<(), String>> {
    std::thread::spawn(move || {
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for (i, f) in frames.iter().enumerate() {
            std::fs::write(dir.join(format!("frame{i:02}.png")), f.to_png()).map_err(|e| e.to_string())?;
        }
        if let Some(c) = &cal {
            iq_vision::calib::save(&dir.join("analog_table.toml"), c)?;
        }
        std::fs::write(dir.join("readings.txt"), notes).map_err(|e| e.to_string())
    })
}

pub fn diagnostics_name() -> String {
    let t = iq_common::localtime::local_now();
    format!("analog_diagnostics_{:02}{:02}{:02}-{:02}{:02}{:02}", t[0] % 100, t[1], t[2], t[3], t[4], t[5])
}

type DoneFn = Box<dyn FnMut(Result<(SessionResult, String), String>)>;

struct Inner {
    table: Option<Rc<AnalogTable>>,
    table_timer: Option<slint::Timer>,
    cam: Rc<RefCell<Option<SharedCamera>>>,
    lock: Option<LockReport>,
    cal: Option<Calibration>,
    deck: Deck,
    deck_dir: Option<PathBuf>,
    cfg: TrackerConfig,
    board: i64,
    mode: Mode,
    status: String,
    message: (String, bool),
    preview: Option<Rgb>,
    grid: WindowGrid,
    timer: Option<slint::Timer>,
    on_done: Option<DoneFn>,
    on_close: Option<Box<dyn FnMut()>>,
    closed: bool,
    kind: Kind,
    index: iq_vision::cardzones::IndexReader,
    frames: std::collections::VecDeque<Rgb>,
    folder: Option<PathBuf>,
    started: Option<i64>,
    on_board: Option<Box<dyn FnMut(i64)>>,
    clicks: Vec<String>,
}

pub struct LiveInner {
    pub win: AnalogLiveWindow,
    st: RefCell<Inner>,
}

#[derive(Clone)]
pub struct AnalogLive(Rc<LiveInner>);

fn button(b: &ButtonSpec) -> AnalogButton {
    let (pre, mn, post) = iq_common::palette::mnemonic_parts(&b.text);
    AnalogButton { id: b.id.clone().into(), label: b.label().into(), pre: pre.into(), mn: mn.into(), post: post.into(), enabled: b.enabled, primary: b.primary }
}

fn kept<T: Clone + PartialEq + 'static>(cur: ModelRc<T>, new: Vec<T>) -> Option<ModelRc<T>> {
    let Some(vm) = cur.as_any().downcast_ref::<VecModel<T>>() else { return Some(ModelRc::new(VecModel::from(new))) };
    let n = new.len();
    for (i, r) in new.into_iter().enumerate() {
        if i < vm.row_count() {
            if vm.row_data(i).as_ref() != Some(&r) {
                vm.set_row_data(i, r);
            }
        } else {
            vm.push(r);
        }
    }
    while vm.row_count() > n {
        vm.remove(vm.row_count() - 1);
    }
    None
}

macro_rules! keep {
    ($w:expr, $get:ident, $set:ident, $rows:expr) => {{
        let rows = $rows;
        if let Some(m) = kept($w.$get(), rows) {
            $w.$set(m);
        }
    }};
}

fn image_of(rgb: &Rgb) -> Image {
    Image::from_rgb8(SharedPixelBuffer::<Rgb8Pixel>::clone_from_slice(&rgb.data, rgb.width as u32, rgb.height as u32))
}

fn card_place(c: Card) -> (i32, i32) {
    (c.rank as i32, c.suit as i32)
}

fn call_place(b: &Bid) -> (i32, i32) {
    if b.is_pass {
        (0, 0)
    } else if b.is_double {
        (1, 0)
    } else if b.is_redouble {
        (2, 0)
    } else {
        let col = match b.suit.unwrap_or(NOTRUMP) {
            CLUBS => 0,
            DIAMONDS => 1,
            HEARTS => 2,
            SPADES => 3,
            _ => 4,
        };
        (col, b.level as i32)
    }
}

thread_local! {
    static CURRENT: RefCell<Option<AnalogLive>> = const { RefCell::new(None) };
}

pub fn current() -> Option<AnalogLive> {
    CURRENT.with(|c| c.borrow().clone())
}

pub fn set_current(l: Option<AnalogLive>) {
    CURRENT.with(|c| *c.borrow_mut() = l);
}

impl AnalogLive {
    pub fn open(deps: LiveDeps) -> Result<AnalogLive, String> {
        AnalogLive::open_kind(deps, Kind::Scan)
    }

    pub fn open_cards(deps: LiveDeps) -> Result<AnalogLive, String> {
        AnalogLive::open_kind(deps, Kind::Cards)
    }

    pub fn open_kind(deps: LiveDeps, kind: Kind) -> Result<AnalogLive, String> {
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
            width_mm: if kind == Kind::Cards { PLAY_MM } else { TABLE_MM },
            height_mm: if kind == Kind::Cards { PLAY_MM } else { TABLE_MM },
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
            return Err(format!("{why}. Check that the camera is connected and free, then choose File > A real table with the table camera again."));
        }
        crate::headless::separate_next();
        let win = AnalogLiveWindow::new().map_err(|e| format!("The table camera window could not open: {e}"))?;
        let (deck, deck_note) = deps.deck_dir.as_deref().map(load_deck).unwrap_or_default();
        let index = if deck.len() == 52 { iq_vision::cardzones::IndexReader::from_deck(&deck) } else { iq_vision::cardzones::IndexReader::builtin() };
        let inner = Inner {
            table: Some(table.clone()),
            table_timer: None,
            cam: slot,
            lock: None,
            cal: None,
            deck,
            deck_dir: deps.deck_dir,
            cfg: deps.cfg,
            board: 1,
            mode: Mode::Ready,
            status: String::new(),
            message: deck_note.map(|n| (n, true)).unwrap_or_default(),
            preview: None,
            grid: WindowGrid::new(),
            timer: None,
            on_done: None,
            on_close: None,
            closed: false,
            kind,
            index,
            frames: Default::default(),
            folder: deps.game_folder.clone(),
            started: None,
            on_board: None,
            clicks: vec![],
        };
        let me = AnalogLive(Rc::new(LiveInner { win, st: RefCell::new(inner) }));
        me.wire(&table);
        table.win.show().map_err(|e| e.to_string())?;
        Ok(me)
    }

    fn weak(&self) -> Weak<LiveInner> {
        Rc::downgrade(&self.0)
    }

    fn wire(&self, table: &AnalogTable) {
        let up = |w: &Weak<LiveInner>| w.upgrade().map(AnalogLive);
        let w = self.weak();
        table.on_accept(move |cal| {
            if let Some(l) = up(&w) {
                l.after_accept(cal);
            }
        });
        let w = self.weak();
        table.on_start(move || {
            if let Some(l) = up(&w) {
                l.start_ready();
            }
        });
        let w = self.weak();
        table.on_close(move || {
            if let Some(l) = up(&w) {
                l.close();
            }
        });
        let w = self.weak();
        self.0.win.on_pressed(move |id| {
            if let Some(l) = up(&w) {
                {
                    let mut st = l.0.st.borrow_mut();
                    st.clicks.push(id.to_string());
                    let n = st.clicks.len();
                    if n > 64 {
                        st.clicks.drain(..n - 64);
                    }
                }
                l.press(&id);
            }
        });
        for win in [self.0.win.window(), table.win.window()] {
            let w = self.weak();
            win.on_close_requested(move || {
                if let Some(l) = up(&w) {
                    l.close();
                }
                slint::CloseRequestResponse::HideWindow
            });
        }
        let w = self.weak();
        self.0.win.on_key(move |t, c, a| up(&w).is_some_and(|l| l.key(&t, c, a)));
        self.0.win.set_f(crate::viewtext::load(TEXT_VIEW));
        let w = self.weak();
        self.0.win.on_text_size(move |d| {
            if let Some(l) = up(&w) {
                l.text_step(d);
            }
        });
        let w = self.weak();
        self.0.win.on_typed(move |t| {
            if let Some(l) = up(&w) {
                l.typed(&t);
            }
        });
    }

    pub fn start_timers(&self) {
        let table = self.table();
        let mut st = self.0.st.borrow_mut();
        st.table_timer = table.map(|t| t.start_timer());
        let t = slint::Timer::default();
        let w = self.weak();
        t.start(slint::TimerMode::Repeated, Duration::from_millis(60), move || {
            if let Some(l) = w.upgrade().map(AnalogLive) {
                l.poll();
            }
        });
        st.timer = Some(t);
    }

    pub fn on_done(&self, f: impl FnMut(Result<(SessionResult, String), String>) + 'static) {
        self.0.st.borrow_mut().on_done = Some(Box::new(f));
    }

    pub fn on_close(&self, f: impl FnMut() + 'static) {
        self.0.st.borrow_mut().on_close = Some(Box::new(f));
    }

    pub fn on_board(&self, f: impl FnMut(i64) + 'static) {
        self.0.st.borrow_mut().on_board = Some(Box::new(f));
    }

    pub fn clicks(&self) -> Vec<String> {
        self.0.st.borrow().clicks.clone()
    }

    fn tell_started(&self) {
        let (n, f) = {
            let mut st = self.0.st.borrow_mut();
            let Some(n) = st.started.take() else { return };
            (n, st.on_board.take())
        };
        if let Some(mut f) = f {
            f(n);
            self.0.st.borrow_mut().on_board.get_or_insert(f);
        }
    }

    pub fn table(&self) -> Option<Rc<AnalogTable>> {
        self.0.st.borrow().table.clone()
    }

    pub fn win(&self) -> &AnalogLiveWindow {
        &self.0.win
    }

    fn after_accept(&self, cal: &Calibration) {
        let Some(t) = self.table() else { return };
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
        let cards_kind = self.0.st.borrow().kind == Kind::Cards;
        if cards_kind {
            rows.push(CorrectionRow::new(
                "Card deck",
                &if n == 52 { "learned: the corner index is read with this deck's own ranks and suits".to_string() } else { "not learned: the cards are read by their corner index (Learn this deck makes it surer)".to_string() },
                false,
            ));
        } else {
            rows.push(CorrectionRow::new("Card deck", &if n == 52 { "learned".to_string() } else { format!("{n} of 52 cards learned: learn it after Start") }, n < 52));
        }
        t.set_corrections(&format!("Calibration accepted. {} Press Start with the camera.", lock.line()), rows);
        t.show_page(Page::Corrections);
        let mut st = self.0.st.borrow_mut();
        st.status = lock.line();
        st.lock = Some(lock);
        st.cal = Some(cal.clone());
    }

    pub fn lock_report(&self) -> Option<LockReport> {
        self.0.st.borrow().lock.clone()
    }

    fn start_ready(&self) {
        let Some(t) = self.table() else { return };
        let cal = t.calibration();
        drop(t.take_camera());
        let _ = t.win.hide();
        {
            let mut st = self.0.st.borrow_mut();
            st.table_timer = None;
            st.table = None;
            if cal.is_some() {
                st.cal = cal;
            }
            st.mode = Mode::Ready;
            st.message = (String::new(), false);
        }
        let _ = self.0.win.show();
        self.refresh();
    }

    pub fn buttons(&self) -> Vec<ButtonSpec> {
        let st = self.0.st.borrow();
        if st.kind == Kind::Cards && matches!(st.mode, Mode::Ready | Mode::Cards(_)) {
            return Self::cards_buttons(&st);
        }
        match &st.mode {
            Mode::Ready => vec![
                ButtonSpec::new("learn", "Learn this &deck").enabled(st.cal.is_some()),
                ButtonSpec::new("start", &format!("&Start board {}", st.board)).enabled(st.deck.len() == 52 && st.cal.is_some()).primary(true),
                ButtonSpec::new("close", "Close (&X)"),
            ],
            Mode::Learning(l) => vec![ButtonSpec::new("back", "&Back one card").enabled(l.learned() > 0), ButtonSpec::new("stop", "Sto&p learning")],
            Mode::Board(r) => {
                let auction = matches!(r.pending, Some(Pending::Auction(_)));
                let mut v = vec![];
                if auction {
                    let any = matches!(&r.pending, Some(Pending::Auction(a)) if !a.calls().is_empty());
                    v.push(ButtonSpec::new("undo", "&Undo call").enabled(any));
                }
                v.push(ButtonSpec::new("claim", "&Claim the rest").enabled(r.played.is_some() && r.pending.is_none() && !r.claimed).primary(true));
                v.push(ButtonSpec::new("stop", "Sto&p the board"));
                v
            }
            Mode::Cards(_) => vec![],
        }
    }

    fn choices(&self) -> Vec<(ButtonSpec, i32, i32)> {
        let st = self.0.st.borrow();
        if let Mode::Cards(_) = &st.mode {
            return Self::cards_choices(&st);
        }
        let Mode::Board(r) = &st.mode else { return vec![] };
        match &r.pending {
            Some(Pending::Card(a)) => a
                .allowed
                .iter()
                .map(|&c| {
                    let (col, row) = card_place(c);
                    (ButtonSpec::new(&format!("card:{}", c.code52()), &sgw::card_text(c).replace('&', "")).primary(a.likely.first() == Some(&c)), col, row)
                })
                .collect(),
            Some(Pending::Auction(a)) => a
                .legal()
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    let (col, row) = call_place(b);
                    (ButtonSpec::new(&format!("call:{i}"), &sgw::call_text(b)), col, row)
                })
                .collect(),
            None => vec![],
        }
    }

    pub fn prompt(&self) -> String {
        let st = self.0.st.borrow();
        if st.kind == Kind::Cards && matches!(st.mode, Mode::Ready | Mode::Cards(_)) {
            return Self::cards_prompt(&st);
        }
        match &st.mode {
            Mode::Ready if st.cal.is_none() => "Calibrate the table first.".into(),
            Mode::Ready if st.deck.len() < 52 => format!("The camera needs to learn this deck first ({} of 52 cards known): press Learn this deck.", st.deck.len()),
            Mode::Ready => format!("Shuffle and deal board {}, lay the four hands face up, each in front of its seat, then press Start.", st.board),
            Mode::Learning(l) => l.prompt(),
            Mode::Board(r) => match &r.pending {
                Some(Pending::Card(a)) => a.question.clone(),
                Some(Pending::Auction(a)) => {
                    let so_far: Vec<String> = a.calls().iter().map(sgw::call_text).collect();
                    format!(
                        "Enter the auction: {}'s call.{}",
                        ["North", "East", "South", "West"][a.to_call() as usize],
                        if so_far.is_empty() { String::new() } else { format!(" So far: {}", so_far.join(" ")) }
                    )
                }
                None if r.played.is_some() => "Play the cards; the camera reads them. The declarer may claim the rest at any time.".into(),
                None => "Reading the deal ...".into(),
            },
            Mode::Cards(_) => String::new(),
        }
    }

    pub fn pending_ask(&self) -> Option<Ask> {
        match &self.0.st.borrow().mode {
            Mode::Board(Run { pending: Some(Pending::Card(a)), .. }) => Some(a.clone()),
            _ => None,
        }
    }

    pub fn auction_open(&self) -> bool {
        matches!(&self.0.st.borrow().mode, Mode::Board(Run { pending: Some(Pending::Auction(_)), .. }))
    }

    pub fn played(&self) -> Option<usize> {
        match &self.0.st.borrow().mode {
            Mode::Board(r) => r.played,
            _ => None,
        }
    }

    pub fn learning(&self) -> Option<(usize, String)> {
        match &self.0.st.borrow().mode {
            Mode::Learning(l) => Some((l.learned(), l.prompt())),
            _ => None,
        }
    }

    pub fn deck_len(&self) -> usize {
        self.0.st.borrow().deck.len()
    }

    pub fn status_line(&self) -> String {
        self.0.st.borrow().status.clone()
    }

    pub fn message(&self) -> String {
        self.0.st.borrow().message.0.clone()
    }

    pub fn closed(&self) -> bool {
        self.0.st.borrow().closed
    }

    fn say(&self, text: &str, bad: bool) {
        self.0.st.borrow_mut().message = (text.to_string(), bad);
    }

    pub fn press(&self, id: &str) {
        if self.cards_press(id) {
            self.tell_started();
            self.refresh();
            return;
        }
        match id {
            "learn" => {
                let mut st = self.0.st.borrow_mut();
                if matches!(st.mode, Mode::Ready)
                    && let Some(cal) = st.cal.clone()
                {
                    let n = st.cfg.steady_frames;
                    st.mode = Mode::Learning(DeckLearner::new(cal, n));
                    st.message = (String::new(), false);
                }
            }
            "back" => {
                if let Mode::Learning(l) = &mut self.0.st.borrow_mut().mode {
                    l.back();
                }
            }
            "start" => self.start_board(),
            "claim" => {
                let mut st = self.0.st.borrow_mut();
                if let Mode::Board(r) = &mut st.mode
                    && r.played.is_some()
                    && r.pending.is_none()
                {
                    r.claim.store(true, Ordering::SeqCst);
                    r.claimed = true;
                    st.message = ("Claim: the rest of the tricks go to the declarer.".into(), false);
                }
            }
            "undo" => {
                if let Mode::Board(Run { pending: Some(Pending::Auction(a)), .. }) = &mut self.0.st.borrow_mut().mode {
                    a.undo();
                }
            }
            "stop" => {
                let was_board = {
                    let mut st = self.0.st.borrow_mut();
                    let was = matches!(st.mode, Mode::Board(_));
                    if let Mode::Board(r) = &st.mode {
                        r.stop.store(true, Ordering::SeqCst);
                    }
                    st.mode = Mode::Ready;
                    was
                };
                self.say(if was_board { "The board was stopped; nothing is recorded." } else { "Learning stopped; the deck kept is the one learned before." }, false);
            }
            "close" => {
                self.close();
                return;
            }
            c if c.starts_with("card:") => {
                if let Some(card) = c[5..].parse::<u8>().ok().map(Card::from_code52) {
                    self.answer_card(card);
                }
            }
            c if c.starts_with("call:") => {
                if let Some(i) = c[5..].parse::<usize>().ok() {
                    self.enter_call(i);
                }
            }
            _ => {}
        }
        self.refresh();
    }

    fn answer_card(&self, card: Card) {
        let mut st = self.0.st.borrow_mut();
        let Mode::Board(r) = &mut st.mode else { return };
        let Some(Pending::Card(a)) = &r.pending else { return };
        if !a.allowed.contains(&card) {
            let m = format!("{} cannot be chosen here.", sgw::card_text(card));
            st.message = (m, true);
            return;
        }
        let _ = r.tx.send(FromUi::Card(Some(card)));
        r.pending = None;
        st.message = (String::new(), false);
    }

    fn enter_call(&self, i: usize) {
        let mut st = self.0.st.borrow_mut();
        let Mode::Board(r) = &mut st.mode else { return };
        let Some(Pending::Auction(a)) = &mut r.pending else { return };
        let Some(b) = a.legal().get(i).cloned() else { return };
        let res = a.enter(b);
        Self::auction_check(&mut st, res);
    }

    fn auction_check(st: &mut Inner, res: Result<(), String>) {
        let Mode::Board(r) = &mut st.mode else { return };
        if let Err(e) = res {
            st.message = (e, true);
            return;
        }
        if let Some(Pending::Auction(a)) = &r.pending
            && a.done()
        {
            if a.contract().is_none() {
                st.message = ("Passed out: there is nothing to play. Press Stop the board, then deal again.".into(), true);
                return;
            }
            let _ = r.tx.send(FromUi::Calls(Some(a.calls().to_vec())));
            r.pending = None;
        }
        st.message = (String::new(), false);
    }

    pub fn typed(&self, text: &str) {
        if self.cards_typed(text) {
            self.refresh();
            return;
        }
        let card = {
            let mut st = self.0.st.borrow_mut();
            let is_card = matches!(&st.mode, Mode::Board(Run { pending: Some(Pending::Card(_)), .. }));
            if is_card {
                match sgw::parse_card(text) {
                    Some(c) => Some(c),
                    None => {
                        st.message = (format!("\"{}\" is not a card (type it as SQ, H10 or ♠Q).", text.trim()), true);
                        None
                    }
                }
            } else {
                if let Mode::Board(Run { pending: Some(Pending::Auction(a)), .. }) = &mut st.mode {
                    let res = a.enter_text(text);
                    Self::auction_check(&mut st, res);
                }
                None
            }
        };
        if let Some(c) = card {
            self.answer_card(c);
        }
        self.refresh();
    }

    pub fn text_step(&self, d: i32) -> bool {
        let cur = self.0.win.get_f();
        let f = if d == 0 { 1.0 } else { crate::viewtext::step(cur, d) };
        if (f - cur).abs() < 1e-4 {
            return false;
        }
        self.0.win.set_f(f);
        iq_ui::textzoom::save_view(TEXT_VIEW, f);
        true
    }

    pub fn key(&self, text: &str, ctrl: bool, alt: bool) -> bool {
        if !alt {
            if let Some(d) = crate::viewtext::key_step(text) {
                self.text_step(d);
                return true;
            }
            if ctrl && text == "0" {
                self.text_step(0);
                return true;
            }
        }
        if ctrl {
            return false;
        }
        if alt {
            if let Some(id) = button_for_letter(&self.buttons(), text) {
                self.press(&id);
                return true;
            }
            return false;
        }
        if text == String::from(char::from(slint::platform::Key::Escape)) {
            let (ready, sub) = {
                let st = self.0.st.borrow();
                let sub = matches!(&st.mode, Mode::Cards(r) if matches!(r.stage, Stage::FixSeat | Stage::FixCard(_) | Stage::ClaimTotal | Stage::Rest(_)));
                (matches!(st.mode, Mode::Ready), sub)
            };
            self.press(if ready {
                "close"
            } else if sub {
                "back"
            } else {
                "stop"
            });
            return true;
        }
        false
    }

    pub fn pad(&self, e: &PadEvent) -> bool {
        let colour = crate::youare::COLOURS[2];
        if let Some(t) = self.table() {
            return t.pad(e, colour);
        }
        let mut grid = std::mem::take(&mut self.0.st.borrow_mut().grid);
        let mut took = grid.feed(&self.0.win, None, e, colour, Instant::now());
        if !took && !e.repeat && matches!(e.name.as_str(), "lt" | "rt") {
            self.text_step(if e.name == "rt" { 1 } else { -1 });
            took = true;
        }
        self.0.st.borrow_mut().grid = grid;
        self.refresh();
        took
    }

    fn start_board(&self) {
        let mut st = self.0.st.borrow_mut();
        if !matches!(st.mode, Mode::Ready) {
            return;
        }
        let (Some(cal), Some(cam)) = (st.cal.clone(), st.cam.borrow().clone()) else {
            st.message = ("The camera is not open: close this window and open File > A real table with the table camera again.".into(), true);
            return;
        };
        if st.deck.len() < 52 {
            st.message = ("Learn this deck first.".into(), true);
            return;
        }
        let (to_ui, rx) = mpsc::channel();
        let (tx, from_ui) = mpsc::channel();
        let claim = Arc::new(AtomicBool::new(false));
        let stop = Arc::new(AtomicBool::new(false));
        let mut screens = LiveScreens {
            cam: Some(Box::new(cam)),
            cal,
            deck: Some(st.deck.clone()),
            setup: BoardSetup::for_number(st.board),
            tx: to_ui.clone(),
            rx: from_ui,
            claim: claim.clone(),
            stop: stop.clone(),
        };
        let cfg = st.cfg.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| analog::run_session(&mut screens, cfg)))
                .unwrap_or_else(|_| Err("The picture reading failed.".into()));
            let _ = to_ui.send(ToUi::Done(r.map(|res| {
                let text = analog::session_text(&res);
                (res, text)
            })));
        });
        st.mode = Mode::Board(Run { rx, tx, claim, stop, pending: None, played: None, claimed: false });
        st.message = (String::new(), false);
        st.status = format!("Board {}: reading the deal.", st.board);
    }

    pub fn poll(&self) {
        let mut done = None;
        let mut changed = false;
        let mut cards_done = None;
        {
            let mut guard = self.0.st.borrow_mut();
            let st = &mut *guard;
            if matches!(st.mode, Mode::Cards(_)) || (st.kind == Kind::Cards && matches!(st.mode, Mode::Ready) && st.cal.is_some()) {
                let (ch, d) = Self::cards_poll(st);
                changed |= ch;
                cards_done = d;
            }
            match &mut st.mode {
                Mode::Ready | Mode::Cards(_) => {}
                Mode::Learning(l) => {
                    let cam = st.cam.borrow().clone();
                    match cam.map(|mut c| c.grab()) {
                        Some(Ok(f)) => match f.to_rgb() {
                            Ok(rgb) => {
                                if let Some(c) = l.feed(&rgb.to_gray()) {
                                    st.status = format!("Learned: the {}.", card_words(c));
                                }
                                if !l.note.is_empty() {
                                    st.message = (l.note.clone(), true);
                                }
                                st.preview = Some(rgb);
                                changed = true;
                            }
                            Err(e) => st.message = (e.to_string(), true),
                        },
                        Some(Err(CameraError::Timeout)) => {}
                        Some(Err(e)) => st.message = (format!("No picture from the camera: {e}"), true),
                        None => st.message = ("The camera is not open.".into(), true),
                    }
                    if l.done() {
                        let saved = match &st.deck_dir {
                            Some(d) => l.save(d).map(|deck| (deck, d.clone())),
                            None => Err("There is no settings folder to keep the deck in.".into()),
                        };
                        match saved {
                            Ok((deck, d)) => {
                                st.index = iq_vision::cardzones::IndexReader::from_deck(&deck);
                                st.deck = deck;
                                st.message = (format!("The deck is learned: 52 cards, kept in {}.", d.display()), false);
                            }
                            Err(e) => st.message = (format!("The deck could not be kept: {e}"), true),
                        }
                        st.mode = Mode::Ready;
                    }
                }
                Mode::Board(r) => {
                    while let Ok(m) = r.rx.try_recv() {
                        changed = true;
                        match m {
                            ToUi::Status(s) => st.status = s,
                            ToUi::Preview(rgb) => st.preview = Some(rgb),
                            ToUi::Ask(a) => r.pending = Some(Pending::Card(a)),
                            ToUi::Auction(setup) => r.pending = Some(Pending::Auction(AuctionEntry::new(setup.dealer))),
                            ToUi::Playing(n) => {
                                if r.played != Some(n) {
                                    st.status = format!("Board {}: {n} cards played.", st.board);
                                }
                                r.played = Some(n);
                            }
                            ToUi::Done(res) => {
                                done = Some(res);
                                break;
                            }
                        }
                    }
                }
            }
            if let Some(res) = &done {
                st.mode = Mode::Ready;
                match res {
                    Ok(_) => {
                        st.message = (format!("Board {} is recorded.", st.board), false);
                        st.board += 1;
                    }
                    Err(e) => st.message = (e.clone(), true),
                }
            }
        }
        if let Some(res) = cards_done {
            self.deliver(res);
            changed = true;
        }
        if let Some(res) = done {
            let f = self.0.st.borrow_mut().on_done.take();
            if let Some(mut f) = f {
                f(res);
                self.0.st.borrow_mut().on_done.get_or_insert(f);
            }
        }
        let grid = {
            let mut g = std::mem::take(&mut self.0.st.borrow_mut().grid);
            let ch = g.open() && g.tick(&self.0.win, None, Instant::now());
            self.0.st.borrow_mut().grid = g;
            ch
        };
        if changed || grid {
            self.refresh();
        }
    }

    pub fn close(&self) {
        let f = {
            let mut st = self.0.st.borrow_mut();
            if let Mode::Board(r) = &st.mode {
                r.stop.store(true, Ordering::SeqCst);
            }
            if matches!(&st.mode, Mode::Cards(r) if r.reader.as_ref().is_some_and(|x| !x.tricks.is_empty())) {
                Self::keep_progress(&mut st);
            }
            st.mode = Mode::Ready;
            st.timer = None;
            st.table_timer = None;
            if let Some(t) = st.table.take() {
                let _ = t.win.hide();
            }
            *st.cam.borrow_mut() = None;
            st.closed = true;
            st.on_close.take()
        };
        let _ = self.0.win.hide();
        if let Some(mut f) = f {
            f();
        }
    }

    pub fn refresh(&self) {
        let buttons: Vec<AnalogButton> = self.buttons().iter().map(button).collect();
        let choices = self.choices();
        let rows = choices.iter().map(|c| c.2 + 1).max().unwrap_or(0);
        let choices: Vec<LiveChoice> = choices.iter().map(|(b, col, row)| LiveChoice { b: button(b), col: *col, row: *row }).collect();
        let prompt = self.prompt();
        let w = &self.0.win;
        let st = self.0.st.borrow();
        w.set_heading(match &st.mode {
            Mode::Ready | Mode::Cards(_) if st.kind == Kind::Cards => format!("Real cards with the table camera: board {}", st.board).into(),
            Mode::Ready | Mode::Board(_) | Mode::Cards(_) => format!("Analog table: board {}", st.board).into(),
            Mode::Learning(l) => format!("Learn this deck: {} of 52 cards", l.learned()).into(),
        });
        let (zones, centre, record) = Self::cards_panel(&st);
        keep!(w, get_zones, set_zones, zones);
        w.set_centre_text(centre.into());
        w.set_record(record.into());
        w.set_status_line(st.status.clone().into());
        w.set_prompt(prompt.into());
        w.set_message(st.message.0.clone().into());
        w.set_message_bad(st.message.1);
        match &st.preview {
            Some(r) => {
                w.set_preview(image_of(r));
                w.set_has_preview(true);
            }
            None => w.set_has_preview(false),
        }
        keep!(w, get_buttons, set_buttons, buttons);
        keep!(w, get_choices, set_choices, choices);
        w.set_choice_rows(rows);
        let (entry, hint) = match &st.mode {
            Mode::Board(Run { pending: Some(Pending::Card(_)), .. }) => (true, "Or type the card (SQ, H10) and press Enter"),
            Mode::Board(Run { pending: Some(Pending::Auction(_)), .. }) => (true, "Or type the calls (1NT P 3NT P P P) and press Enter"),
            Mode::Cards(r) => match r.stage {
                Stage::Auction(_) => (true, "Or type the calls (1NT P 3NT P P P) and press Enter"),
                Stage::FixCard(_) | Stage::Rest(_) => (true, "Or type the card (SQ, H10) and press Enter"),
                _ => (false, ""),
            },
            Mode::Ready if st.kind == Kind::Cards => (true, "Or type a board number and press Enter"),
            _ => (false, ""),
        };
        w.set_entry_shown(entry);
        w.set_entry_hint(hint.into());
        let rings: Vec<PadRing> =
            st.grid.rings(w, None).into_iter().map(|r| PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label, kind: r.kind }).collect();
        keep!(w, get_pad_rings, set_pad_rings, rings);
        w.set_pad_hint(if st.grid.open() { st.grid.hint(w, None).into() } else { Default::default() });
    }
}

type DoneResult = Result<(SessionResult, String), String>;

fn seat_name(s: Seat) -> &'static str {
    camtricks::SEAT_WORDS[s as usize % 4]
}

fn vul_words(v: Vulnerability) -> &'static str {
    match v {
        Vulnerability::None => "nobody vulnerable",
        Vulnerability::NS => "North-South vulnerable",
        Vulnerability::EW => "East-West vulnerable",
        Vulnerability::Both => "both sides vulnerable",
    }
}

pub fn saved_board(folder: &Path) -> Option<(i64, usize)> {
    let text = std::fs::read_to_string(progress_path(folder)).ok()?;
    let r = TrickReader::from_text(&text).ok()?;
    (!r.finished()).then(|| (r.setup.number, r.tricks.len() + 1))
}

fn draw_line(img: &mut Rgb, a: Pt, b: Pt, col: [u8; 3]) {
    let n = (a.dist(b).ceil() as usize).max(1);
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let (x, y) = (a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
        for dy in -1..=1i64 {
            for dx in -1..=1i64 {
                let (px, py) = (x as i64 + dx, y as i64 + dy);
                if px >= 0 && py >= 0 && (px as usize) < img.width && (py as usize) < img.height {
                    let k = (py as usize * img.width + px as usize) * 3;
                    img.data[k..k + 3].copy_from_slice(&col);
                }
            }
        }
    }
}

pub fn overlay(img: &Rgb, cal: &Calibration, states: [i32; 4]) -> Rgb {
    let mut out = img.clone();
    let c = cal.corners_px;
    for i in 0..4 {
        draw_line(&mut out, c[i], c[(i + 1) % 4], [230, 230, 230]);
    }
    for s in 0..4u8 {
        let m = iq_vision::cardzones::place_centre(cal, s);
        let h = 60.0;
        let pts = [Pt::new(m.x - h, m.y - h), Pt::new(m.x + h, m.y - h), Pt::new(m.x + h, m.y + h), Pt::new(m.x - h, m.y + h)].map(|p| cal.picture_point(p));
        let col = match states[s as usize] {
            1 => [40, 200, 70],
            2 => [240, 170, 0],
            3 => [230, 30, 30],
            4 => [60, 120, 240],
            _ => [150, 150, 150],
        };
        for i in 0..4 {
            draw_line(&mut out, pts[i], pts[(i + 1) % 4], col);
        }
    }
    out
}

impl AnalogLive {
    pub fn kind(&self) -> Kind {
        self.0.st.borrow().kind
    }

    pub fn cards_stage(&self) -> Option<Stage> {
        match &self.0.st.borrow().mode {
            Mode::Cards(r) => Some(r.stage.clone()),
            _ => None,
        }
    }

    pub fn cards_reader(&self) -> Option<TrickReader> {
        match &self.0.st.borrow().mode {
            Mode::Cards(r) => r.reader.clone(),
            _ => None,
        }
    }

    pub fn board_number(&self) -> i64 {
        self.0.st.borrow().board
    }

    pub fn index_learned(&self) -> (usize, usize) {
        self.0.st.borrow().index.learned()
    }

    fn cards_buttons(st: &Inner) -> Vec<ButtonSpec> {
        match &st.mode {
            Mode::Ready => {
                let saved = st.folder.as_deref().and_then(saved_board);
                let mut v = vec![ButtonSpec::new("start", &format!("&Start board {}", st.board)).enabled(st.cal.is_some()).primary(saved.is_none())];
                if let Some((n, t)) = saved {
                    v.push(ButtonSpec::new("continue", &format!("&Continue board {n} from trick {t}")).enabled(st.cal.is_some()).primary(true));
                }
                v.push(ButtonSpec::new("learn", "Learn this &deck").enabled(st.cal.is_some()));
                v.push(ButtonSpec::new("close", "Close (&X)"));
                v
            }
            Mode::Cards(r) => match &r.stage {
                Stage::Auction(a) => vec![ButtonSpec::new("undo", "&Undo call").enabled(!a.calls().is_empty()), ButtonSpec::new("stop", "Sto&p the board")],
                Stage::Play => {
                    let rd = r.reader.as_ref();
                    let q = rd.and_then(|x| x.question());
                    let taken = matches!(q, Some(Question::TakenBack { .. }));
                    vec![
                        ButtonSpec::new("confirm", if taken { "&Confirm trick" } else { "&Confirm card" }).enabled(q.as_ref().is_some_and(|q| q.confirmable())).primary(true),
                        ButtonSpec::new("fix", "&Fix this trick"),
                        ButtonSpec::new("again", "&Look again"),
                        ButtonSpec::new("takeback", "&Take back the last trick").enabled(rd.is_some_and(|x| !x.tricks.is_empty())),
                        ButtonSpec::new("early", "Board &ended early"),
                        ButtonSpec::new("diag", "Save &diagnostic frames"),
                        ButtonSpec::new("stop", "Sto&p the board"),
                    ]
                }
                Stage::FixSeat => vec![
                    ButtonSpec::new("seat:0", "&North"),
                    ButtonSpec::new("seat:1", "&East"),
                    ButtonSpec::new("seat:2", "&South"),
                    ButtonSpec::new("seat:3", "&West"),
                    ButtonSpec::new("back", "Bac&k"),
                ],
                Stage::FixCard(_) => vec![ButtonSpec::new("clear", "&Clear this card"), ButtonSpec::new("back", "Bac&k")],
                Stage::ClaimTotal => vec![ButtonSpec::new("back", "Bac&k")],
                Stage::Rest(s) => vec![ButtonSpec::new("undo", "&Undo card").enabled(r.rest.iter().any(|h| !h.is_empty()) && (r.rest[*s as usize].len() > usize::from(r.reader.as_ref().is_some_and(|x| x.current_cards()[*s as usize].is_some())) || *s != 0)), ButtonSpec::new("back", "Bac&k")],
                Stage::PassedOut => vec![ButtonSpec::new("next", "&Next board").primary(true), ButtonSpec::new("stop", "Sto&p")],
            },
            _ => vec![],
        }
    }

    fn cards_choices(st: &Inner) -> Vec<(ButtonSpec, i32, i32)> {
        let Mode::Cards(r) = &st.mode else { return vec![] };
        let card_button = |c: Card, primary: bool| {
            let (col, row) = card_place(c);
            (ButtonSpec::new(&format!("card:{}", c.code52()), &sgw::card_text(c).replace('&', "")).primary(primary), col, row)
        };
        match (&r.stage, r.reader.as_ref()) {
            (Stage::Auction(a), _) => a
                .legal()
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    let (col, row) = call_place(b);
                    (ButtonSpec::new(&format!("call:{i}"), &sgw::call_text(b)), col, row)
                })
                .collect(),
            (Stage::FixCard(seat), Some(rd)) => {
                let now = rd.current_cards()[*seat as usize];
                rd.unseen().into_iter().map(|c| card_button(c, now == Some(c))).collect()
            }
            (Stage::ClaimTotal, Some(rd)) => {
                let (d, f) = rd.tricks_won();
                (d..=13 - f).map(|n| (ButtonSpec::new(&format!("claim:{n}"), &n.to_string()), n as i32, 0)).collect()
            }
            (Stage::Rest(_), Some(rd)) => {
                let given: Vec<Card> = r.rest.iter().flatten().copied().collect();
                rd.unseen().into_iter().filter(|c| !given.contains(c)).map(|c| card_button(c, false)).collect()
            }
            _ => vec![],
        }
    }

    fn cards_prompt(st: &Inner) -> String {
        match &st.mode {
            Mode::Ready if st.cal.is_none() => "Calibrate the play area first: mark its four corners, say where North sits (Turn table), then Accept.".into(),
            Mode::Ready => {
                let s = BoardSetup::for_number(st.board);
                let how = if st.deck.len() == 52 { "" } else { " (The camera reads the cards by their corner index; Learn this deck makes it surer.)" };
                format!(
                    "Board {}: {} deals, {}. Shuffle and deal at the table, then press Start board {} and enter the auction here.{how}",
                    s.number,
                    seat_name(s.dealer),
                    vul_words(s.vul),
                    s.number
                )
            }
            Mode::Cards(r) => match &r.stage {
                Stage::Auction(a) => {
                    let so_far: Vec<String> = a.calls().iter().map(sgw::call_text).collect();
                    format!(
                        "Board {}: {} deals, {}. Enter the auction: {}'s call.{}",
                        r.setup.number,
                        seat_name(r.setup.dealer),
                        vul_words(r.setup.vul),
                        seat_name(a.to_call()),
                        if so_far.is_empty() { String::new() } else { format!(" So far: {}", so_far.join(" ")) }
                    )
                }
                Stage::Play => {
                    let Some(rd) = r.reader.as_ref() else { return String::new() };
                    if let Some(q) = rd.question() {
                        return q.words();
                    }
                    if rd.awaiting_clear() && rd.tricks.is_empty() {
                        return format!(
                            "The contract is {1} by {0}. Clear the four card places in the middle of the table: the camera reads the opening lead once they are empty.",
                            seat_name(rd.declarer()),
                            sgw::contract_text(&rd.contract)
                        );
                    }
                    if rd.awaiting_clear() {
                        return format!("{} Take the four cards off the table.", r.announce);
                    }
                    let hands = if r.picture_steady { "" } else { " (Hands over the table: waiting for a still picture.)" };
                    if rd.tricks.is_empty() {
                        format!(
                            "The contract is {1} by {0}. {2} leads: put the cards down in front of their players, one each; the camera reads the four cards of each trick.{hands}",
                            seat_name(rd.declarer()),
                            sgw::contract_text(&rd.contract),
                            seat_name(rd.leader())
                        )
                    } else {
                        format!("Trick {}: {} leads.{hands}", rd.tricks.len() + 1, seat_name(rd.leader()))
                    }
                }
                Stage::FixSeat => "Fix this trick: whose card is wrong?".into(),
                Stage::FixCard(s) => format!("Choose {}'s card (or Clear this card: the camera reads it again).", seat_name(*s)),
                Stage::ClaimTotal => {
                    let Some(rd) = r.reader.as_ref() else { return String::new() };
                    let (d, f) = rd.tricks_won();
                    format!(
                        "The board ended early. How many tricks in all for the declaring side ({} and {})? So far {d} for them and {f} for the defence.",
                        seat_name(rd.declarer()),
                        seat_name(rd.dummy())
                    )
                }
                Stage::Rest(s) => {
                    let n = r.reader.as_ref().map_or(0, |x| x.still_held());
                    format!(
                        "The board ended before 13 tricks: give each player the cards they still held. {}: {} of {n} cards given. Choose them below, or type them (SQ, H10).",
                        seat_name(*s),
                        r.rest[*s as usize].len()
                    )
                }
                Stage::PassedOut => format!("Board {} was passed out: nothing is played. Press Next board.", r.setup.number),
            },
            _ => String::new(),
        }
    }

    fn cards_panel(st: &Inner) -> (Vec<LiveZone>, String, String) {
        let Mode::Cards(r) = &st.mode else { return (vec![], String::new(), String::new()) };
        let Some(rd) = r.reader.as_ref().filter(|_| !matches!(r.stage, Stage::Auction(_) | Stage::PassedOut)) else {
            return (vec![], String::new(), String::new());
        };
        let cur = rd.current();
        let q = rd.question();
        let zones = (0..4u8)
            .map(|s| {
                let problem = match &q {
                    Some(Question::Twice { seat, other, .. }) => *seat == s || *other == Some(s),
                    Some(Question::Revoke { seat, .. }) => *seat == s,
                    Some(Question::Lead { first, .. }) => *first == s,
                    _ => false,
                };
                let (text, state) = match (cur[s as usize], &r.zones[s as usize]) {
                    (Some(p), _) => {
                        let t = sgw::card_text(p.card);
                        match p.by {
                            camtricks::By::Faint => (format!("{t}?  not sure"), 2),
                            camtricks::By::Player => (format!("{t}  {}", if rd.question().is_some_and(|q| matches!(q, Question::TakenBack { .. })) { "taken back" } else { "set by hand" }), if problem { 3 } else { 4 }),
                            camtricks::By::Confirmed => (format!("{t}  confirmed"), if problem { 3 } else { 1 }),
                            camtricks::By::Camera => (format!("{t}  read"), if problem { 3 } else { 1 }),
                        }
                    }
                    (None, _) if rd.awaiting_clear() => match rd.tricks.last() {
                        Some(t) => {
                            let c = t.cards[(s as usize + 4 - t.leader as usize) % 4];
                            (format!("{}  {}", sgw::card_text(c), if t.winner == Some(s) { "wins" } else { "played" }), 1)
                        }
                        None => (String::new(), 0),
                    },
                    (None, Zone::Unclear(_)) => ("not clear".to_string(), 3),
                    (None, _) => ("nothing yet".to_string(), 0),
                };
                let lead = if s == rd.leader() && !rd.awaiting_clear() { "  (leads)" } else { "" };
                LiveZone { seat: format!("{}{lead}", seat_name(s)).into(), text: text.into(), state }
            })
            .collect();
        let (d, f) = rd.tricks_won();
        let centre = format!("{} by {}\nTricks: {d} : {f}", sgw::contract_text(&rd.contract), seat_name(rd.declarer()));
        let lines: Vec<String> = rd
            .tricks
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let cards: Vec<String> = t.cards.iter().enumerate().map(|(k, c)| format!("{} {}", seat_to_char(((t.leader as usize + k) % 4) as Seat), sgw::card_text(*c))).collect();
                format!("{}: {}, won by {}", i + 1, cards.join("  "), seat_name(t.winner.unwrap_or(t.leader)))
            })
            .collect();
        let record = if lines.is_empty() { String::new() } else { format!("Tricks so far:\n{}", lines.join("\n")) };
        (zones, centre, record)
    }

    fn cards_states(st: &Inner) -> [i32; 4] {
        let (z, _, _) = Self::cards_panel(st);
        let mut out = [0; 4];
        for (i, x) in z.iter().enumerate().take(4) {
            out[i] = x.state;
        }
        out
    }

    fn start_cards(st: &mut Inner, saved: Option<String>) {
        let cfg_steady = st.cfg.steady_frames;
        match saved {
            None => {
                let setup = BoardSetup::for_number(st.board);
                st.mode = Mode::Cards(Box::new(CardsRun::new(setup, st.cal.as_ref(), cfg_steady)));
                st.message = (String::new(), false);
                st.status = format!("Board {}: enter the auction.", st.board);
                st.started = Some(st.board);
            }
            Some(text) => match TrickReader::from_text(&text) {
                Ok(rd) => {
                    let mut run = CardsRun::new(rd.setup.clone(), st.cal.as_ref(), cfg_steady);
                    st.board = rd.setup.number;
                    st.status = format!("Board {} continued from trick {}.", rd.setup.number, rd.tricks.len() + 1);
                    run.stage = Stage::Play;
                    run.reader = Some(rd);
                    st.mode = Mode::Cards(Box::new(run));
                    st.message = (String::new(), false);
                    st.started = Some(st.board);
                }
                Err(e) => st.message = (format!("The unfinished board could not be read: {e}"), true),
            },
        }
    }

    fn keep_progress(st: &mut Inner) {
        let (Some(folder), Mode::Cards(r)) = (st.folder.clone(), &st.mode) else { return };
        let Some(rd) = r.reader.as_ref() else { return };
        let _ = std::fs::create_dir_all(&folder);
        if let Err(e) = std::fs::write(progress_path(&folder), rd.to_text()) {
            st.message = (format!("The board so far could not be kept: {e}"), true);
        }
    }

    fn cards_notes(st: &Inner, why: &str) -> String {
        let mut s = format!("Bridge: play with real cards and the camera, diagnostics ({why})\nboard: {}\n", st.board);
        if let Mode::Cards(r) = &st.mode {
            s.push_str(&format!("stage: {:?}\npicture steady: {}\n", r.stage, r.picture_steady));
            for k in 0..4 {
                s.push_str(&format!("{}: {:?}; {}\n", seat_name(k as Seat), r.zones[k], r.detail[k]));
            }
            if let Some(rd) = &r.reader {
                if let Some(q) = rd.question() {
                    s.push_str(&format!("question: {}\n", q.words()));
                }
                s.push_str(&format!("\n{}", rd.to_text()));
            }
        }
        if let (Some(cal), Some(f)) = (&st.cal, st.frames.back()) {
            s.push_str(&format!("\n{}\n", iq_vision::inkcards::table_note(&f.to_gray(), cal)));
        }
        s.push_str(&format!(
            "\nreader: {}\n",
            if st.deck.len() == 52 { "the corner index, taught by the learned deck".to_string() } else { format!("the corner index ({:?} ranks and suits learned at the table)", st.index.learned()) }
        ));
        s
    }

    fn save_diag(st: &mut Inner, suffix: &str, why: &str) -> Option<PathBuf> {
        let folder = st.folder.clone()?;
        let dir = folder.join(format!("{}{suffix}", diagnostics_name()));
        let frames: Vec<Rgb> = st.frames.iter().cloned().collect();
        let notes = Self::cards_notes(st, why);
        drop(save_diagnostics(dir.clone(), frames, st.cal.clone(), notes));
        Some(dir)
    }

    fn cards_events(st: &mut Inner, ev: Vec<TrickEvent>) -> Option<DoneResult> {
        let mut done = None;
        for e in ev {
            match e {
                TrickEvent::TrickDone { number, winner, cards, leader } => {
                    let k = (winner as usize + 4 - leader as usize) % 4;
                    let next = if number < 13 { format!(" {} leads next.", seat_name(winner)) } else { String::new() };
                    let text = format!("Trick {number}: {} wins with {}.{next}", seat_name(winner), sgw::card_text(cards[k]));
                    st.status = text.clone();
                    if let Mode::Cards(r) = &mut st.mode {
                        r.announce = text;
                    }
                    Self::keep_progress(st);
                }
                TrickEvent::TableClear => {
                    if let Mode::Cards(r) = &mut st.mode {
                        r.announce.clear();
                        if let Some(rd) = &r.reader {
                            st.status = format!("Trick {}: {} leads.", rd.tricks.len() + 1, seat_name(rd.leader()));
                        }
                    }
                }
                TrickEvent::Asked(q) => {
                    st.status = q.words();
                    let auto = match &mut st.mode {
                        Mode::Cards(r) if matches!(q, Question::NotSure { .. }) && r.auto_saves < AUTO_SAVES && r.last_auto.is_none_or(|t| t.elapsed() > Duration::from_secs(5)) => {
                            r.auto_saves += 1;
                            r.last_auto = Some(Instant::now());
                            true
                        }
                        _ => false,
                    };
                    if auto {
                        Self::save_diag(st, "_notsure", "a Not sure question");
                    }
                }
                TrickEvent::BoardDone => done = Some(Self::cards_finish(st, None)),
                _ => {}
            }
        }
        done
    }

    fn cards_finish(st: &mut Inner, rest: Option<[Vec<Card>; 4]>) -> DoneResult {
        let Mode::Cards(r) = &st.mode else { return Err("No board is under way.".into()) };
        let rd = r.reader.as_ref().ok_or("No board is under way.")?;
        let game = rd.finish(rest.as_ref())?;
        let counts = analog::ReadCounts { accepted: rd.read_sure, asked: rd.asked, caught: 0 };
        let text = rd.report();
        if let Some(f) = &st.folder {
            let _ = std::fs::remove_file(progress_path(f));
        }
        Ok((SessionResult { game, deal_read: 0, deal_asked: 0, counts, events: vec![] }, text))
    }

    fn deliver(&self, res: DoneResult) {
        {
            let mut st = self.0.st.borrow_mut();
            match &res {
                Ok(_) => {
                    st.mode = Mode::Ready;
                    st.message = (format!("Board {} is finished: the main window shows the score and the analysis.", st.board), false);
                    st.board += 1;
                }
                Err(e) => {
                    st.message = (e.clone(), true);
                    return;
                }
            }
        }
        let f = self.0.st.borrow_mut().on_done.take();
        if let Some(mut f) = f {
            f(res);
            self.0.st.borrow_mut().on_done.get_or_insert(f);
        }
    }

    fn cards_press(&self, id: &str) -> bool {
        let mut done = None;
        {
            let mut guard = self.0.st.borrow_mut();
            let st = &mut *guard;
            if st.kind != Kind::Cards {
                return false;
            }
            if matches!(st.mode, Mode::Ready) {
                match id {
                    "start" if st.cal.is_some() => Self::start_cards(st, None),
                    "continue" if st.cal.is_some() => {
                        let text = st.folder.as_deref().and_then(|f| std::fs::read_to_string(progress_path(f)).ok());
                        if let Some(t) = text {
                            Self::start_cards(st, Some(t));
                        }
                    }
                    _ => return false,
                }
                return true;
            }
            let Mode::Cards(r) = &mut st.mode else { return false };
            let mut ev = vec![];
            let mut msg: Option<(String, bool)> = None;
            match (id, r.stage.clone()) {
                ("stop", _) => {
                    let kept = r.reader.as_ref().is_some_and(|x| !x.tricks.is_empty());
                    if kept {
                        Self::keep_progress(st);
                    }
                    st.mode = Mode::Ready;
                    st.message = (
                        if kept { "The board was stopped; the tricks so far are kept: Continue picks them up.".into() } else { "The board was stopped; nothing is recorded.".into() },
                        false,
                    );
                    return true;
                }
                ("undo", Stage::Auction(_)) => {
                    if let Stage::Auction(a) = &mut r.stage {
                        a.undo();
                    }
                }
                (c, Stage::Auction(_)) if c.starts_with("call:") => {
                    if let (Some(i), Stage::Auction(a)) = (c[5..].parse::<usize>().ok(), &mut r.stage)
                        && let Some(b) = a.legal().get(i).cloned()
                    {
                        if let Err(e) = a.enter(b) {
                            msg = Some((e, true));
                        }
                    }
                    Self::auction_over(st);
                    if let Some(m) = msg {
                        st.message = m;
                    }
                    return true;
                }
                ("next", Stage::PassedOut) => {
                    st.board += 1;
                    st.mode = Mode::Ready;
                    st.message = (String::new(), false);
                    st.started = Some(st.board);
                    return true;
                }
                ("confirm", Stage::Play) => {
                    if let Some(rd) = r.reader.as_mut() {
                        let q = rd.question();
                        match rd.confirm() {
                            Ok(e) => {
                                if let Some(Question::NotSure { seat, card }) = q
                                    && let Some(face) = &r.faces[seat as usize]
                                {
                                    st.index.learn_seen(analog::to_card_id(card), face);
                                }
                                ev = e;
                            }
                            Err(e) => msg = Some((e, true)),
                        }
                    }
                }
                ("fix", Stage::Play) => r.stage = Stage::FixSeat,
                (c, Stage::FixSeat) if c.starts_with("seat:") => {
                    if let Some(s) = c[5..].parse::<u8>().ok().filter(|s| *s < 4) {
                        r.stage = Stage::FixCard(s);
                    }
                }
                ("clear", Stage::FixCard(s)) => {
                    if let Some(rd) = r.reader.as_mut() {
                        rd.clear_card(s);
                    }
                    r.stage = Stage::Play;
                }
                (c, Stage::FixCard(s)) if c.starts_with("card:") => {
                    if let (Some(card), Some(rd)) = (c[5..].parse::<u8>().ok().map(Card::from_code52), r.reader.as_mut()) {
                        match rd.set_card(s, card) {
                            Ok(e) => {
                                if let Some(face) = &r.faces[s as usize] {
                                    st.index.learn_seen(analog::to_card_id(card), face);
                                }
                                ev = e;
                                r.stage = Stage::Play;
                            }
                            Err(e) => msg = Some((e, true)),
                        }
                    }
                }
                ("back", Stage::ClaimTotal | Stage::Rest(_)) => {
                    if let Some(rd) = r.reader.as_mut() {
                        rd.claimed = None;
                    }
                    r.rest = Default::default();
                    r.stage = Stage::Play;
                }
                ("back", _) => r.stage = Stage::Play,
                ("again", Stage::Play) => {
                    if let Some(rd) = r.reader.as_mut() {
                        rd.look_again();
                    }
                    r.since_read = REREAD + 2;
                    msg = Some(("Looking again: the camera reads the places afresh.".into(), false));
                }
                ("takeback", Stage::Play) => {
                    if let Some(rd) = r.reader.as_mut() {
                        match rd.take_back() {
                            Ok(()) => {
                                r.announce.clear();
                            }
                            Err(e) => msg = Some((e, true)),
                        }
                    }
                }
                ("early", Stage::Play) => r.stage = Stage::ClaimTotal,
                (c, Stage::ClaimTotal) if c.starts_with("claim:") => {
                    if let (Some(n), Some(rd)) = (c[6..].parse::<i64>().ok(), r.reader.as_mut()) {
                        match rd.claim(n) {
                            Ok(()) => {
                                let cur = rd.current_cards();
                                r.rest = Default::default();
                                for s in 0..4 {
                                    if let Some(c) = cur[s] {
                                        r.rest[s].push(c);
                                    }
                                }
                                if rd.still_held() == 0 {
                                    done = Some(());
                                } else {
                                    r.stage = Stage::Rest(Self::next_rest_seat(r).unwrap_or(0));
                                    done = Self::rest_complete(r).then_some(());
                                }
                            }
                            Err(e) => msg = Some((e, true)),
                        }
                    }
                }
                (c, Stage::Rest(s)) if c.starts_with("card:") => {
                    if let Some(card) = c[5..].parse::<u8>().ok().map(Card::from_code52) {
                        msg = Self::give_rest(r, s, card).err().map(|e| (e, true));
                        done = Self::rest_complete(r).then_some(());
                    }
                }
                ("undo", Stage::Rest(s)) => {
                    let cur = r.reader.as_ref().map(|x| x.current_cards()).unwrap_or([None; 4]);
                    let mut seat = s;
                    loop {
                        let keep = usize::from(cur[seat as usize].is_some());
                        if r.rest[seat as usize].len() > keep {
                            r.rest[seat as usize].pop();
                            r.stage = Stage::Rest(seat);
                            break;
                        }
                        if seat == 0 {
                            break;
                        }
                        seat -= 1;
                    }
                }
                ("diag", _) => {
                    msg = Some(match Self::save_diag(st, "", "Save diagnostic frames pressed") {
                        Some(d) => (format!("The diagnostic frames are being saved in {}.", d.display()), false),
                        None => ("There is no player folder to save them in.".into(), true),
                    });
                }
                _ => return false,
            }
            if let Some(m) = msg {
                st.message = m;
            } else if !ev.is_empty() || id != "diag" {
                st.message = (String::new(), false);
            }
            if !ev.is_empty()
                && let Some(res) = Self::cards_events(st, ev)
            {
                drop(guard);
                self.deliver(res);
                return true;
            }
            if done.is_some() {
                let rest = match &st.mode {
                    Mode::Cards(r) => r.rest.clone(),
                    _ => Default::default(),
                };
                let res = Self::cards_finish(st, Some(rest));
                drop(guard);
                self.deliver(res);
                return true;
            }
        }
        true
    }

    fn auction_over(st: &mut Inner) {
        let Mode::Cards(r) = &mut st.mode else { return };
        let Stage::Auction(a) = &r.stage else { return };
        if !a.done() {
            return;
        }
        let calls = a.calls().to_vec();
        match TrickReader::new(r.setup.clone(), calls) {
            Ok(mut rd) => {
                rd.wait_for_clear();
                st.status = format!("The contract is {1} by {0}: {2} leads.", seat_name(rd.declarer()), sgw::contract_text(&rd.contract), seat_name(rd.leader()));
                r.reader = Some(rd);
                r.stage = Stage::Play;
                Self::keep_progress(st);
            }
            Err(_) => r.stage = Stage::PassedOut,
        }
    }

    fn next_rest_seat(r: &CardsRun) -> Option<Seat> {
        let need = r.reader.as_ref()?.still_held();
        (0..4u8).find(|&s| r.rest[s as usize].len() < need)
    }

    fn give_rest(r: &mut CardsRun, seat: Seat, card: Card) -> Result<(), String> {
        let rd = r.reader.as_ref().ok_or("No board is under way.")?;
        if !rd.unseen().contains(&card) || r.rest.iter().flatten().any(|&c| c == card) {
            return Err(format!("{} is played or given already.", sgw::card_text(card)));
        }
        if r.rest[seat as usize].len() >= rd.still_held() {
            return Err(format!("{} has all {} cards.", seat_name(seat), rd.still_held()));
        }
        r.rest[seat as usize].push(card);
        if let Some(s) = Self::next_rest_seat(r) {
            r.stage = Stage::Rest(s);
        }
        Ok(())
    }

    fn rest_complete(r: &mut CardsRun) -> bool {
        let Some(rd) = r.reader.as_ref() else { return false };
        let need = rd.still_held();
        let short: Vec<u8> = (0..4u8).filter(|&s| r.rest[s as usize].len() < need).collect();
        if short.len() == 1 {
            let given: Vec<Card> = r.rest.iter().flatten().copied().collect();
            let left: Vec<Card> = rd.unseen().into_iter().filter(|c| !given.contains(c)).collect();
            if left.len() == need - r.rest[short[0] as usize].len() {
                r.rest[short[0] as usize].extend(left);
            }
        }
        (0..4).all(|s| r.rest[s].len() == need)
    }

    fn cards_typed(&self, text: &str) -> bool {
        let id = {
            let mut guard = self.0.st.borrow_mut();
            let st = &mut *guard;
            if st.kind != Kind::Cards {
                return false;
            }
            match &mut st.mode {
                Mode::Ready => {
                    match text.trim().parse::<i64>() {
                        Ok(n) if (1..=999).contains(&n) => {
                            st.board = n;
                            st.message = (String::new(), false);
                        }
                        _ => st.message = (format!("\"{}\" is not a board number.", text.trim()), true),
                    }
                    return true;
                }
                Mode::Cards(r) => match &mut r.stage {
                    Stage::Auction(a) => {
                        let res = a.enter_text(text);
                        if let Err(e) = res {
                            st.message = (e, true);
                        } else {
                            st.message = (String::new(), false);
                        }
                        Self::auction_over(st);
                        return true;
                    }
                    Stage::FixCard(_) | Stage::Rest(_) => {
                        let mut ids = vec![];
                        for tok in text.split(|c: char| c.is_whitespace() || c == ',').filter(|t| !t.is_empty()) {
                            match sgw::parse_card(tok) {
                                Some(c) => ids.push(format!("card:{}", c.code52())),
                                None => {
                                    st.message = (format!("\"{tok}\" is not a card (type it as SQ, H10 or ♠Q)."), true);
                                    return true;
                                }
                            }
                        }
                        ids
                    }
                    _ => return true,
                },
                _ => return false,
            }
        };
        for i in id {
            self.cards_press(&i);
        }
        true
    }

    fn cards_poll(st: &mut Inner) -> (bool, Option<DoneResult>) {
        let Some(cal) = st.cal.clone() else { return (false, None) };
        let reading = matches!(&st.mode, Mode::Cards(r) if r.reader.is_some() && matches!(r.stage, Stage::Play | Stage::FixSeat | Stage::FixCard(_)));
        let cam = st.cam.borrow().clone();
        let rgb = match cam.map(|mut c| c.grab()) {
            Some(Ok(f)) => match f.to_rgb() {
                Ok(rgb) => rgb,
                Err(e) => {
                    st.message = (e.to_string(), true);
                    return (true, None);
                }
            },
            Some(Err(CameraError::Timeout)) | Some(Err(CameraError::End)) => return (false, None),
            Some(Err(e)) => {
                st.message = (format!("No picture from the camera: {e}"), true);
                return (true, None);
            }
            None => return (false, None),
        };
        st.frames.push_back(rgb.clone());
        while st.frames.len() > KEEP_FRAMES {
            st.frames.pop_front();
        }
        let states = Self::cards_states(st);
        st.preview = Some(overlay(&rgb, &cal, states));
        if !reading {
            return (true, None);
        }
        let Mode::Cards(r) = &mut st.mode else { return (true, None) };
        let steady = r.steady.feed(&rgb.to_gray());
        r.picture_steady = steady;
        if !steady {
            r.since_read = 0;
            return (true, None);
        }
        r.since_read += 1;
        if r.since_read != 2 && r.since_read < REREAD + 2 {
            return (true, None);
        }
        r.since_read = 2;
        let Some(rd) = r.reader.as_ref() else { return (true, None) };
        let candidates: Vec<iq_vision::cards::CardId> = rd.unseen().into_iter().map(analog::to_card_id).collect();
        let places = iq_vision::cardzones::scan_places(&rgb, &cal);
        let sure_at = st.cfg.sure_at;
        let readings = {
            let reader = iq_vision::cardzones::CardReader::Index(std::mem::take(&mut st.index));
            let out = iq_vision::cardzones::read_places(&places, &reader, &candidates, sure_at);
            if let iq_vision::cardzones::CardReader::Index(i) = reader {
                st.index = i;
            }
            out
        };
        let Mode::Cards(r) = &mut st.mode else { return (true, None) };
        let mut zones: [Zone; 4] = [Zone::Empty, Zone::Empty, Zone::Empty, Zone::Empty];
        for s in 0..4 {
            zones[s] = zone_of(s as Seat, &readings[s]);
            r.faces[s] = match &places[s] {
                iq_vision::cardzones::Place::Card(pc) => Some(pc.face.clone()),
                _ => None,
            };
            r.detail[s] = match &readings[s] {
                iq_vision::cardzones::PlaceReading::Card { confidence, ranking, .. } => {
                    let best: Vec<String> = ranking.iter().map(|(c, v)| format!("{} {v:.3}", c.code())).collect();
                    format!("confidence {confidence:.2}: {}", best.join(", "))
                }
                other => format!("{other:?}"),
            };
        }
        let unclear: Vec<String> = zones.iter().filter_map(|z| if let Zone::Unclear(w) = z { Some(w.clone()) } else { None }).collect();
        r.zones = zones.clone();
        let Some(rd) = r.reader.as_mut() else { return (true, None) };
        let ev = rd.feed(&Readings { zones, steady: true });
        if !unclear.is_empty() && rd.question().is_none() {
            st.message = (unclear.join(" "), true);
        } else if matches!(st.message, (_, true)) && unclear.is_empty() {
            st.message = (String::new(), false);
        }
        let done = Self::cards_events(st, ev);
        (true, done)
    }
}
