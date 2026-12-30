// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analog::{diff_lines, read_board, Phase, Reading, Session, BOARD_MM};
use iq_pad::dev::PadEvent;
use iq_ui::analog::{ButtonSpec, CorrectionRow, Opener};
use iq_ui::analog_ui::{AnalogTable, AnalogTableOptions, Page};
use iq_vision::calib::{Calibration, Surface};
use iq_vision::camera::{Camera, CameraError, SharedCamera};
use iq_vision::status::Steadiness;
use iq_vision::v4l2::{self, V4l2Camera};
use slint::ComponentHandle;
use kramnik::analog::side_words;
use kramnik::{apply_move, san_of, sqname, Board, Color, Game, Kind, Mode, Move, Over};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub const NO_CAMERA: &str = "No camera was found. Connect a camera to this computer (it looks down at the chess board), then choose Players > Real board with the table camera again.";

pub const TAB: &str = "C&hess";

pub const DEVICES_ENV: &str = "KRAMNIK_ANALOG_DEVICES";

pub const SHEET_FILE: &str = "chess_sticker_sheet.pdf";

pub struct LiveDeps {
    pub devices: Vec<PathBuf>,
    pub proc_root: PathBuf,
    pub tracker_home: Option<PathBuf>,
    pub calibration_path: Option<PathBuf>,
    pub pictures_path: Option<PathBuf>,
    pub game_folder: Option<PathBuf>,
    pub open: Box<dyn FnMut(&Path) -> Result<Box<dyn Camera>, CameraError>>,
    pub board_mm: f64,
    pub camera_height_mm: f64,
    pub steady_frames: u32,
    pub read_every: Duration,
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
            pictures_path: iq_llm::PictureSetting::path_with(&env),
            game_folder: Some(iq_common::files::player_dir("Kramnik Chess")),
            open: Box::new(|p: &Path| Ok(Box::new(V4l2Camera::open(p, &v4l2::Request::default())?) as Box<dyn Camera>)),
            board_mm: BOARD_MM,
            camera_height_mm: 700.0,
            steady_frames: 6,
            read_every: Duration::from_millis(150),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    StartGame,
    Play(Vec<Move>),
    TakeBack,
    Analyse,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode2 {
    Ready,
    Starting,
    Playing,
}

struct State {
    cam: Rc<RefCell<Option<SharedCamera>>>,
    cal: Option<Calibration>,
    lock_line: String,
    game_folder: Option<PathBuf>,
    session: Session,
    need: u32,
    mode: Mode2,
    steady: Steadiness,
    rx: Option<mpsc::Receiver<Reading>>,
    last_read: Option<Instant>,
    read_every: Duration,
    actions: Vec<Action>,
    message: (String, bool),
    pos: (Board, Color, Option<u8>),
    plies: usize,
    last_san: String,
    over: Option<String>,
    sheet: Option<PathBuf>,
    computer: Option<Color>,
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
pub struct AnalogChess(Rc<Inner>);

fn result_words(o: &Over) -> String {
    match o {
        Over::Mate { winner } => format!("{} wins by checkmate", side_words(*winner)),
        Over::Stalemate => "a draw by stalemate".into(),
        Over::Draw { reason } => format!("a draw ({})", reason.trim_end_matches('.')),
        Over::Resign { winner } => format!("{} wins (the other side resigned)", side_words(*winner)),
        Over::Time { winner } => format!("{} wins on time", side_words(*winner)),
    }
}

pub fn opponent_words(computer: Option<Color>) -> String {
    match computer {
        None => "a person at this board".into(),
        Some(c) => format!("the computer, playing {}", side_words(c)),
    }
}

fn sans(pos: &(Board, Color, Option<u8>), moves: &[Move]) -> String {
    let (mut b, mut ep) = (pos.0, pos.2);
    let mut out = Vec::new();
    for m in moves {
        if b[m.frm as usize].is_none() {
            break;
        }
        out.push(san_of(&b, m, ep));
        b = apply_move(&b, m);
        ep = m.dbl;
    }
    out.join(" ")
}

fn sync_game(st: &mut State, game: &Game) -> bool {
    let over = game.over.as_ref().map(result_words);
    let mut changed = st.plies != game.history.len() || st.over != over || st.pos.1 != game.turn;
    st.pos = (game.board, game.turn, game.ep);
    st.plies = game.history.len();
    st.last_san = game.history.last().map(|h| h.san.clone()).unwrap_or_default();
    st.over = over;
    if st.mode == Mode2::Playing && game.over.is_some() && st.session.phase != Phase::Over {
        st.session.phase = Phase::Over;
        changed = true;
    }
    changed
}

fn steadiness(need: u32) -> Steadiness {
    let mut s = Steadiness::default();
    s.need = need.min(3);
    s
}

const PROMO: [(Kind, &str, &str); 4] =
    [(Kind::Q, "promote:q", "&Queen"), (Kind::R, "promote:r", "&Rook"), (Kind::B, "promote:b", "&Bishop"), (Kind::N, "promote:n", "K&night")];

impl AnalogChess {
    pub fn open(deps: LiveDeps) -> Result<AnalogChess, String> {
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
            surface: Surface::ChessBoard,
            width_mm: deps.board_mm,
            height_mm: deps.board_mm,
            camera_height_mm: deps.camera_height_mm,
            devices: deps.devices.clone(),
            proc_root: deps.proc_root.clone(),
            tracker_home: deps.tracker_home.clone(),
            calibration_path: deps.calibration_path.clone(),
            pictures_path: deps.pictures_path.clone(),
            pages: vec![Page::Camera, Page::Calibrate, Page::Corrections, Page::StickerSheet],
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
            return Err(format!("{why}. Check that the camera is connected and free, then choose Players > Real board with the table camera again."));
        }
        let need = deps.steady_frames.max(1);
        let st = State {
            cam: slot,
            cal: None,
            lock_line: String::new(),
            game_folder: deps.game_folder,
            session: Session::new(need),
            computer: None,
            need,
            mode: Mode2::Ready,
            steady: steadiness(need),
            rx: None,
            last_read: None,
            read_every: deps.read_every,
            actions: Vec::new(),
            message: Default::default(),
            pos: (kramnik::init_board(), Color::W, None),
            plies: 0,
            last_san: String::new(),
            over: None,
            sheet: None,
            timer: None,
            table_timer: None,
            on_close: None,
            closed: false,
        };
        let me = AnalogChess(Rc::new(Inner { table: table.clone(), st: RefCell::new(st) }));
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
        let up = |w: &Weak<Inner>| w.upgrade().map(AnalogChess);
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
    }

    pub fn start_timers(&self) {
        let tt = self.0.table.start_timer();
        self.0.st.borrow_mut().table_timer = Some(tt);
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
    pub fn message(&self) -> String {
        self.0.st.borrow().message.0.clone()
    }
    pub fn phase(&self) -> Phase {
        self.0.st.borrow().session.phase.clone()
    }
    pub fn playing(&self) -> bool {
        self.0.st.borrow().mode == Mode2::Playing
    }
    pub fn calibrated(&self) -> bool {
        self.0.st.borrow().cal.is_some()
    }
    pub fn board_turns(&self) -> u8 {
        self.0.st.borrow().session.rot
    }
    pub fn session_note(&self) -> String {
        self.0.st.borrow().session.note.clone()
    }
    pub fn sheet_written(&self) -> Option<PathBuf> {
        self.0.st.borrow().sheet.clone()
    }

    fn after_accept(&self, cal: &Calibration) {
        let t = &self.0.table;
        let cam = self.0.st.borrow().cam.borrow().clone();
        let results = cam.map(|mut c| c.lock_automatics()).unwrap_or_default();
        let rows: Vec<CorrectionRow> = results
            .iter()
            .map(|r| {
                let mut what = r.control.name().to_string();
                what[..1].make_ascii_uppercase();
                CorrectionRow::new(&what, &r.words(), !r.locked())
            })
            .collect();
        let locked: Vec<&str> = results.iter().filter(|r| r.locked()).map(|r| r.control.name()).collect();
        let lock_line = if locked.is_empty() {
            "This camera cannot lock its automatics: keep the light on the board steady.".to_string()
        } else {
            format!("Locked on the camera: {}.", locked.join(", "))
        };
        t.set_corrections(&format!("Calibration accepted. {lock_line} Press Start with the camera, then Start the game on the Chess page."), rows);
        {
            let mut st = self.0.st.borrow_mut();
            st.lock_line = lock_line;
            st.cal = Some(cal.clone());
        }
        t.show_page(Page::Corrections);
        self.refresh();
    }

    pub fn game_page(&self) -> (String, String, Vec<ButtonSpec>) {
        let st = self.0.st.borrow();
        let title = "Kramnik Chess on the real board".to_string();
        let start = |on: bool| ButtonSpec::new("start", "Start the &game").enabled(on).primary(true);
        let fix = ButtonSpec::new("fix", "&Fix the board");
        let mut b = Vec::new();
        let mut text = match st.mode {
            Mode2::Ready => {
                b.push(start(st.cal.is_some()));
                b.push(ButtonSpec::new("opponent", &format!("&Opponent: {}", opponent_words(st.computer))));
                b.push(ButtonSpec::new("sheet", "Print the &sticker sheet"));
                if st.cal.is_some() {
                    let vs = match st.computer {
                        None => "Two players at this board.".to_string(),
                        Some(c) => format!(
                            "You play {} against the computer: it shows its moves on the screen and you make them on the real board.",
                            side_words(c.opp()).to_lowercase()
                        ),
                    };
                    format!("{vs}\nSet up the pieces for a new game on the real board, then press Start the game. The camera checks the start position first, and finds which way round the board lies.")
                } else {
                    "Each piece carries a sticker on a flat round cap disc on its top: print the sticker sheet, stick the markers on the discs and the discs on the pieces (page two of the sheet says which goes where). Then calibrate: mark the four corners of the 64 squares on the Calibrate page and press Accept.".to_string()
                }
            }
            Mode2::Starting => "Looking at the board for the start position. Keep your hands off the board for a moment.".to_string(),
            Mode2::Playing => {
                let turn = side_words(st.pos.1);
                let last = if st.last_san.is_empty() { String::new() } else { format!(" Last move: {}.", st.last_san) };
                match &st.session.phase {
                    Phase::Setup | Phase::Watching => {
                        b.push(fix);
                        let wait = st.session.awaiting_words("The computer");
                        if !wait.is_empty() {
                            wait
                        } else if st.computer == Some(st.pos.1) && st.over.is_none() {
                            format!("The computer ({}) is thinking: its move comes on the screen.{last}", turn.to_lowercase())
                        } else {
                            format!("{turn} to move. Make the move on the real board: the game on the screen follows it.{last}")
                        }
                    }
                    Phase::Confirm { moves, unread } => {
                        b.push(ButtonSpec::new("confirm", "&Confirm move").primary(true));
                        b.push(fix);
                        let squares: Vec<String> = unread.iter().map(|&s| sqname(s)).collect();
                        format!(
                            "Not sure about the move {}: the camera could not read {}. Press Confirm move if it is right; otherwise put the real board right.",
                            sans(&st.pos, moves),
                            squares.join(", ")
                        )
                    }
                    Phase::Choose(ms) => {
                        for (i, m) in ms.iter().take(9).enumerate() {
                            b.push(ButtonSpec::new(&format!("choose:{i}"), &format!("&{} {}", i + 1, sans(&st.pos, &[*m]))));
                        }
                        b.push(fix);
                        "More than one move fits what the camera sees. Choose the move that was made:".to_string()
                    }
                    Phase::Promote(ms) => {
                        for (k, id, label) in PROMO {
                            if ms.iter().any(|m| m.promo == Some(k)) {
                                b.push(ButtonSpec::new(id, label));
                            }
                        }
                        format!("A pawn reached the last rank ({}). Which piece did it become?", ms.first().map_or(String::new(), |m| sqname(m.to as usize)))
                    }
                    Phase::Fix { diffs, note } => {
                        b.push(ButtonSpec::new("takeback", "Take &back the last move").enabled(st.plies > 0));
                        b.push(ButtonSpec::new("again", "L&ook again").primary(true));
                        format!("The real board does not match the game ({turn} to move):\n{}\n{note}", diff_lines(diffs))
                    }
                    Phase::Over => {
                        b.push(ButtonSpec::new("analyse", "&Analyse the game").primary(true));
                        b.push(start(st.cal.is_some()));
                        format!("The game is over: {}. Analyse the game, or set up the pieces and start a new one.", st.over.clone().unwrap_or_default())
                    }
                }
            }
        };
        if !st.session.note.is_empty() && st.mode == Mode2::Playing && !text.contains(&st.session.note) {
            text = format!("{text}\n{}", st.session.note);
        }
        if !st.message.0.is_empty() {
            text = format!("{text}\n\n{}", st.message.0);
        }
        (title, text, b)
    }

    pub fn computer(&self) -> Option<Color> {
        self.0.st.borrow().computer
    }

    pub fn sheet_buttons(&self) -> Vec<ButtonSpec> {
        vec![ButtonSpec::new("sheet", "Print the &sticker sheet")]
    }

    pub fn press(&self, id: &str) {
        {
            let mut guard = self.0.st.borrow_mut();
            let st = &mut *guard;
            match id {
                "opponent" if st.mode == Mode2::Ready => {
                    st.computer = match st.computer {
                        None => Some(Color::B),
                        Some(Color::B) => Some(Color::W),
                        Some(Color::W) => None,
                    };
                }
                "start" if st.cal.is_some() => {
                    st.session = Session::new(st.need);
                    st.session.computer = st.computer;
                    st.mode = Mode2::Starting;
                    st.steady = steadiness(st.need);
                    st.rx = None;
                    st.message = Default::default();
                }
                "sheet" => {
                    st.message = match &st.game_folder {
                        Some(d) => {
                            let p = d.join(SHEET_FILE);
                            match std::fs::create_dir_all(d).and_then(|_| std::fs::write(&p, iq_vision::sheet::render_pdf())) {
                                Ok(()) => {
                                    st.sheet = Some(p.clone());
                                    (format!("The sticker sheet is saved: {}. Print it at 100 percent (no scaling), on matt label paper; page two says which sticker goes on which piece.", p.display()), false)
                                }
                                Err(e) => (format!("The sticker sheet could not be saved in {}: {e}", d.display()), true),
                            }
                        }
                        None => ("There is no player folder to save the sticker sheet in.".into(), true),
                    };
                }
                "confirm" => {
                    if let Some(ms) = st.session.confirm() {
                        st.actions.push(Action::Play(ms));
                    }
                }
                c if c.starts_with("choose:") => {
                    if let Some(m) = c[7..].parse().ok().and_then(|i| st.session.choose(i)) {
                        st.actions.push(Action::Play(vec![m]));
                    }
                }
                p if p.starts_with("promote:") => {
                    let k = PROMO.iter().find(|x| x.1 == p).map(|x| x.0);
                    if let Some(m) = k.and_then(|k| st.session.promote(k)) {
                        st.actions.push(Action::Play(vec![m]));
                    }
                }
                "fix" => {
                    let b = st.pos.0;
                    st.session.fix_now(&b);
                }
                "takeback" => {
                    st.actions.push(Action::TakeBack);
                    st.session.look_again();
                }
                "again" => st.session.look_again(),
                "analyse" => st.actions.push(Action::Analyse),
                _ => {}
            }
        }
        if id == "start" || id == "fix" || id == "again" {
            self.0.table.show_page(Page::Game);
        }
        self.refresh();
    }

    pub fn refuse_start(&self, why: &str) {
        {
            let mut st = self.0.st.borrow_mut();
            st.mode = Mode2::Ready;
            st.session = Session::new(st.need);
            st.session.computer = st.computer;
            st.message = (why.into(), true);
        }
        self.refresh();
    }

    pub fn poll(&self, game: &Game) -> Vec<Action> {
        let mut changed = false;
        let out = {
            let mut guard = self.0.st.borrow_mut();
            let st = &mut *guard;
            changed |= sync_game(st, game);
            if st.actions.is_empty() && !st.closed {
                if let Some(rx) = &st.rx {
                    match rx.try_recv() {
                        Ok(r) => {
                            st.rx = None;
                            changed = true;
                            match st.mode {
                                Mode2::Starting => match st.session.start(&r) {
                                    Ok(()) => {
                                        st.mode = Mode2::Playing;
                                        st.actions.push(Action::StartGame);
                                        st.message = ("The start position is right: White to move. Play on the real board.".into(), false);
                                    }
                                    Err(e) => {
                                        st.mode = Mode2::Ready;
                                        st.message = (e, true);
                                    }
                                },
                                Mode2::Playing => {
                                    let before = st.session.phase.clone();
                                    if let Some(ms) = st.session.feed(&r, game) {
                                        st.actions.push(Action::Play(ms));
                                        st.message = Default::default();
                                    } else if st.session.phase != before {
                                        st.message = Default::default();
                                    }
                                }
                                Mode2::Ready => {}
                            }
                        }
                        Err(mpsc::TryRecvError::Empty) => {}
                        Err(mpsc::TryRecvError::Disconnected) => {
                            st.rx = None;
                            st.message = ("The picture could not be read: the camera looks again.".into(), true);
                            changed = true;
                        }
                    }
                } else if matches!(st.mode, Mode2::Starting | Mode2::Playing)
                    && st.session.phase != Phase::Over
                    && st.last_read.is_none_or(|t| t.elapsed() >= st.read_every)
                    && let Some(cal) = st.cal.clone()
                {
                    let cam = st.cam.borrow().clone();
                    match cam.map(|mut c| c.grab()) {
                        Some(Ok(f)) => match f.to_rgb() {
                            Ok(rgb) => {
                                if st.steady.feed(&rgb.to_gray()) {
                                    let (tx, r) = mpsc::channel();
                                    let refs = st.session.refs.clone();
                                    std::thread::spawn(move || {
                                        let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read_board(&rgb, &cal, &refs)));
                                        if let Ok(read) = read {
                                            let _ = tx.send(read);
                                        }
                                    });
                                    st.rx = Some(r);
                                    st.last_read = Some(Instant::now());
                                }
                            }
                            Err(e) => st.message = (format!("No picture from the camera: {e}"), true),
                        },
                        Some(Err(CameraError::Timeout)) => {}
                        Some(Err(e)) => st.message = (format!("No picture from the camera: {e}"), true),
                        None => st.message = ("The camera is not open.".into(), true),
                    }
                }
            }
            std::mem::take(&mut st.actions)
        };
        if changed || !out.is_empty() {
            self.refresh();
        }
        out
    }

    pub fn show_game(&self, game: &Game) {
        let changed = sync_game(&mut self.0.st.borrow_mut(), game);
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
            st.mode = Mode2::Ready;
            st.rx = None;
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
            eprintln!("kramnik analog: {e}");
        }
        if let Err(e) = t.set_game_buttons(Page::StickerSheet, self.sheet_buttons()) {
            eprintln!("kramnik analog: {e}");
        }
    }
}

impl crate::App {
    pub fn open_analog(&mut self) {
        self.open_analog_with(LiveDeps::for_this_pc());
    }

    pub fn open_analog_with(&mut self, deps: LiveDeps) {
        if self.analog.as_ref().is_some_and(|t| !t.closed()) {
            self.note = "The table camera is open already.".into();
            return;
        }
        if self.net.is_some() {
            self.note = "Leave the network game first: the table camera reads the board at this computer.".into();
            return;
        }
        match AnalogChess::open(deps) {
            Ok(t) => {
                t.start_timers();
                self.analog = Some(t);
                self.note = "The table camera is open in its own window: calibrate the camera, then start the game there.".into();
            }
            Err(m) => {
                self.analog = None;
                self.note = m;
            }
        }
    }

    pub fn pump_analog(&mut self) -> bool {
        let Some(an) = self.analog.clone() else { return false };
        if an.closed() {
            self.analog = None;
            return true;
        }
        let acts = an.poll(&self.game);
        let any = !acts.is_empty();
        for a in acts {
            match a {
                Action::StartGame => {
                    if let Err(why) = self.start_analog_game_vs(an.computer()) {
                        an.refuse_start(&why);
                    }
                }
                Action::Play(ms) => {
                    for m in ms {
                        if self.game.over.is_none() && self.game.legal().iter().any(|l| l.same(&m)) {
                            self.play(m);
                        }
                    }
                }
                Action::TakeBack => self.undo(),
                Action::Analyse => {
                    if self.env.available() {
                        self.start_postgame();
                    } else {
                        self.note = "The after-game analysis needs the chess engine, which is not installed with this copy.".into();
                    }
                }
            }
        }
        if any {
            an.show_game(&self.game);
        }
        any
    }

    pub fn start_analog_game(&mut self) -> Result<(), String> {
        self.start_analog_game_vs(None)
    }

    pub fn start_analog_game_vs(&mut self, computer: Option<Color>) -> Result<(), String> {
        if self.net.is_some() {
            return Err("Leave the network game first.".into());
        }
        if self.rated_in_progress() {
            return Err("A rated game is not finished: finish it (or start a new game in the main window) first.".into());
        }
        let keep = (self.mode_sel, self.side_sel);
        if let Some(c) = computer {
            self.mode_sel = 0;
            self.side_sel = if c == Color::B { 0 } else { 1 };
            self.start_fresh();
            (self.mode_sel, self.side_sel) = keep;
            self.orient = c.opp();
            self.note = "A game on the real board against the computer: make your moves there; make the computer's moves there too when the screen shows them.".into();
            return Ok(());
        }
        self.mode_sel = 1;
        self.side_sel = 0;
        self.start_fresh();
        (self.mode_sel, self.side_sel) = keep;
        self.game.mode = Mode::Human;
        self.orient = Color::W;
        self.note = "A game on the real board: make the moves there, the camera tells the game.".into();
        Ok(())
    }
}
