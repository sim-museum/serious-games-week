// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analog::{board_region, diff_lines, lines_of, look_board, moves_words, Phase, Reader, Reading, Session, PITCH_X, PITCH_Y};
use go::analog::{self as an, colour_words};
use go::game::Game;
use go::sgf::{Colour, Move};
use iq_pad::dev::PadEvent;
use iq_ui::analog::{ButtonSpec, CorrectionRow, Opener};
use iq_ui::analog_ui::{AnalogTable, AnalogTableOptions, Page};
use iq_vision::calib::{Calibration, Surface};
use iq_vision::camera::{Camera, CameraError, Frame, SharedCamera};
use iq_vision::Rgb;
use std::collections::VecDeque;
use iq_vision::status::Steadiness;
use iq_vision::v4l2::{self, V4l2Camera};
use slint::ComponentHandle;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::sync::mpsc;
use std::time::{Duration, Instant};

pub const NO_CAMERA: &str = "No camera was found. Connect a camera to this computer (it looks down at the Go board), then choose Real board with the table camera again in the game menu.";

pub const TAB: &str = "&Go";

pub const DEVICES_ENV: &str = "GO_ANALOG_DEVICES";

pub const DUMP_ENV: &str = "GO_ANALOG_DUMP";

pub const DIAG_FRAMES: usize = 10;

pub const AUTO_SAVES: u32 = 5;
pub const AUTO_GAP: Duration = Duration::from_secs(20);
pub const HISTORY: Duration = Duration::from_secs(3);
pub const EVENT_LINES: u32 = 5000;

#[derive(Clone, Debug, PartialEq)]
pub struct StartSpec {
    pub size: usize,
    pub komi: String,
    pub handicap: i64,
    pub rules: String,
    pub computer: Option<Colour>,
}

impl StartSpec {
    pub fn from_cfg(cfg: &crate::settings::Config) -> StartSpec {
        let size = cfg.s("game/size", "19");
        let parts: Vec<usize> = size.split(':').filter_map(|t| t.trim().parse().ok()).collect();
        let size = match parts.as_slice() {
            [n] | [n, _] if parts.iter().all(|m| m == n) && (2..=19).contains(n) => *n,
            _ => 19,
        };
        StartSpec {
            size,
            komi: format!("{}", cfg.f("game/komi", 6.5)),
            handicap: cfg.f("game/handicap", 0.0) as i64,
            rules: cfg.s("game/rules", "japanese"),
            computer: None,
        }
    }
    pub fn game(&self) -> Result<Game, String> {
        let (sz, km) = (self.size.to_string(), self.komi.clone());
        Game::new_game(&[("SZ", sz.as_str()), ("KM", km.as_str()), ("RU", self.rules.as_str())], self.handicap).map_err(|e| e.to_string())
    }
}

pub struct LiveDeps {
    pub devices: Vec<PathBuf>,
    pub proc_root: PathBuf,
    pub tracker_home: Option<PathBuf>,
    pub calibration_path: Option<PathBuf>,
    pub pictures_path: Option<PathBuf>,
    pub open: Box<dyn FnMut(&Path) -> Result<Box<dyn Camera>, CameraError>>,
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
            open: Box::new(|p: &Path| Ok(Box::new(V4l2Camera::open(p, &v4l2::Request::default())?) as Box<dyn Camera>)),
            camera_height_mm: 700.0,
            steady_frames: 3,
            read_every: Duration::from_millis(150),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    StartGame,
    Play(Vec<Move>),
    Pass,
    Resign,
    TakeBack,
    Analyse,
}

pub fn opponent_words(computer: Option<Colour>) -> String {
    match computer {
        None => "a person at this board".into(),
        Some(c) => format!("the computer, playing {}", colour_words(c)),
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameView {
    pub to_move: Option<Colour>,
    pub moves: usize,
    pub last: String,
    pub captured: (usize, usize),
    pub over: Option<String>,
    pub aids: String,
    pub clock: String,
    pub computer: Option<Colour>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Ready,
    Starting,
    TimedOut,
    Playing,
}

pub const LEARN_TIMEOUT: Duration = Duration::from_secs(20);

pub fn size_buttons() -> Vec<ButtonSpec> {
    vec![
        ButtonSpec::new("lines:9", "&9 x 9"),
        ButtonSpec::new("lines:13", "1&3 x 13"),
        ButtonSpec::new("lines:19", "&19 x 19"),
        ButtonSpec::new("lines:fewer", "Two lines fe&wer"),
        ButtonSpec::new("lines:more", "Two lines mo&re"),
        ButtonSpec::new("lines:count", "&Count again"),
    ]
}

fn other_size_button() -> Vec<ButtonSpec> {
    vec![ButtonSpec::new("othersize", "&Other board size")]
}

enum Got {
    Start(Result<(Reader, Reading), String>),
    Read(Reading),
}

struct State {
    cam: Rc<RefCell<Option<SharedCamera>>>,
    cal: Option<Calibration>,
    spec: StartSpec,
    settings_size: usize,
    session: Session,
    need: u32,
    mode: Mode,
    steady: Steadiness,
    rx: Option<mpsc::Receiver<Got>>,
    last_read: Option<Instant>,
    read_every: Duration,
    actions: Vec<Action>,
    fix_asked: bool,
    message: (String, bool),
    view: GameView,
    started: Option<Instant>,
    progress: String,
    learn_timeout: Duration,
    recent: VecDeque<Frame>,
    last_rgb: Option<Rgb>,
    can_force: bool,
    dumped: bool,
    moved_at: Option<Instant>,
    history: VecDeque<(Instant, String)>,
    auto_saves: u32,
    last_auto: Option<Instant>,
    faint_seen: u32,
    event_lines: u32,
    events: Option<mpsc::Sender<(PathBuf, String)>>,
    table_timer: Option<slint::Timer>,
    on_close: Option<Box<dyn FnMut()>>,
    closed: bool,
}

impl State {
    fn remember(&mut self, now: Instant, line: String) {
        self.history.push_back((now, format!("{} {line}", clock_words())));
        while self.history.front().is_some_and(|(t, _)| now.duration_since(*t) > HISTORY) {
            self.history.pop_front();
        }
    }

    fn history_text(&self, now: Instant) -> String {
        let mut s = format!(
            "What the camera saw in the last {} seconds, oldest first: each reading (taken only on a still picture), what it meant, the move it points at and every point that is not plain board; and the pictures that moved.\n\n",
            HISTORY.as_secs()
        );
        for (t, l) in &self.history {
            s += &format!("-{:.2} s  {l}\n", now.duration_since(*t).as_secs_f64());
        }
        s
    }

    fn event(&mut self, line: String) {
        if self.event_lines >= EVENT_LINES {
            return;
        }
        self.event_lines += 1;
        let tx = self.events.get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel::<(PathBuf, String)>();
            std::thread::spawn(move || {
                use std::io::Write;
                for (path, line) in rx {
                    if let Some(d) = path.parent() {
                        let _ = std::fs::create_dir_all(d);
                    }
                    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
                        let _ = writeln!(f, "{line}");
                    }
                }
            });
            tx
        });
        let _ = tx.send((iq_common::files::player_dir("Go").join("events.txt"), format!("{} {} {line}", diagnostics_day(), clock_words())));
    }

    fn note_reading(&mut self, now: Instant, r: &Reading, played: Option<&Vec<Move>>) {
        let n = self.spec.size;
        let verdict = self.session.verdict().cloned();
        let vw = verdict.as_ref().map(verdict_words).unwrap_or_default();
        let pending = self.session.pending().map_or(String::new(), |p| {
            format!(
                "; the move {} for {:.2} s of still picture: {} sure, {} faint",
                moves_words(&p.moves),
                now.duration_since(p.since).as_secs_f64(),
                p.sure,
                p.faint
            )
        });
        let points: Vec<String> = (0..n * n)
            .filter(|&t| {
                let p = crate::analog::game_point(n, t);
                let c = r.cells[p.1 as usize * n + p.0 as usize];
                !(c.sure && c.seen == an::Seen::Empty)
            })
            .map(|t| format!("    {}", point_words(r, n, t)))
            .collect();
        let played_w = played.map_or(String::new(), |m| format!("; played {}", moves_words(m)));
        self.remember(now, format!("reading (still picture): {vw}{pending}{played_w}\n{}", points.join("\n")));
        let unread: Vec<an::Pt> = match &verdict {
            Some(an::Verdict::Unsure { unread, .. }) => unread.clone(),
            _ => Vec::new(),
        };
        for t in 0..n * n {
            let p = crate::analog::game_point(n, t);
            let c = r.cells[p.1 as usize * n + p.0 as usize];
            if c.sure || c.seen.colour().is_none() {
                continue;
            }
            let whose = if unread.contains(&p) { "the stone of the move" } else { "not the move's point" };
            self.event(format!("faint {} ({whose}; reading: {vw})", point_words(r, n, t)));
        }
        if matches!(verdict, Some(an::Verdict::Unsure { .. })) {
            self.faint_seen += 1;
        }
        if let Some(m) = played {
            if self.faint_seen > 0 {
                let f = self.faint_seen;
                self.event(format!("played {} by itself after {f} faint readings (no Confirm move)", moves_words(m)));
            }
            self.faint_seen = 0;
        } else if !matches!(verdict, Some(an::Verdict::Unsure { .. } | an::Verdict::Moves { .. })) {
            if self.faint_seen > 0 {
                let f = self.faint_seen;
                self.event(format!("the faint stone went after {f} faint readings ({vw})"));
            }
            self.faint_seen = 0;
        }
    }

    fn auto_capture(&mut self, now: Instant) -> Option<PathBuf> {
        if self.auto_saves >= AUTO_SAVES || self.last_auto.is_some_and(|t| now.duration_since(t) < AUTO_GAP) {
            return None;
        }
        self.auto_saves += 1;
        self.last_auto = Some(now);
        let dir = iq_common::files::player_dir("Go").join(format!("{}_notsure", diagnostics_name()));
        let frames: Vec<Frame> = self.recent.iter().cloned().collect();
        let start = self.spec.game().map(|g| an::position(&g)).unwrap_or_default();
        let page = match &self.session.phase {
            Phase::Confirm { moves, unread, pass: false } => format!("Confirm move: not sure about {} (faint on {})", moves_words(moves), an::point_list(unread)),
            Phase::Confirm { moves, pass: true, .. } => format!("Confirm move: a side played twice ({})", moves_words(moves)),
            p => format!("{p:?}"),
        };
        let notes = format!(
            "Go analog board diagnostics, saved by themselves when the page asked Confirm move ({} of at most {AUTO_SAVES})\npage: {page}\nlast move: {}\ncamera: {}\n",
            self.auto_saves,
            self.view.last,
            self.cal.as_ref().map(|c| c.camera.clone()).unwrap_or_else(|| "not calibrated".into())
        );
        let extra = vec![("decisions.txt".to_string(), self.history_text(now))];
        let _ = save_diagnostics_with(dir.clone(), frames, self.cal.clone(), start, notes, self.session.reader.clone(), extra);
        Some(dir)
    }
}

fn diagnostics_day() -> String {
    let t = iq_common::localtime::local_now();
    format!("{:04}-{:02}-{:02}", t[0], t[1], t[2])
}

pub struct Inner {
    pub table: Rc<AnalogTable>,
    st: RefCell<State>,
}

#[derive(Clone)]
pub struct AnalogGo(Rc<Inner>);

fn learn_progress(s: &Steadiness, light: iq_vision::status::LightHint, steady: bool, moved: bool) -> String {
    use iq_vision::status::LightHint;
    match light {
        LightHint::TooDark => return "Too dark: add light over the board.".into(),
        LightHint::Glare => return "Glare on the board: move the lamp so the board shows clearly.".into(),
        LightHint::Good => {}
    }
    if steady {
        return "The picture is steady: reading the empty board.".into();
    }
    if (s.still() <= 1 && s.last_change.is_finite()) || moved {
        return "The picture is moving: keep hands and shadows off the board.".into();
    }
    format!("Looking: the picture has been still for {} of {} pictures.", s.still().max(1), s.need)
}

fn steadiness(need: u32, cal: Option<&Calibration>) -> Steadiness {
    let mut s = Steadiness::default();
    s.need = need.min(3);
    if let Some(c) = cal {
        s.set_region(board_region(c));
    }
    s
}

pub fn diagnostics_name() -> String {
    let t = iq_common::localtime::local_now();
    format!("analog_diagnostics_{:02}{:02}{:02}-{:02}{:02}{:02}", t[0] % 100, t[1], t[2], t[3], t[4], t[5])
}

pub fn clock_words() -> String {
    let t = iq_common::localtime::local_now();
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_millis());
    format!("{:02}:{:02}:{:02}.{ms:03}", t[3], t[4], t[5])
}

pub fn point_words(r: &Reading, n: usize, t: usize) -> String {
    let p = crate::analog::game_point(n, t);
    let c = r.cells[p.1 as usize * n + p.0 as usize];
    let l = r.looks[t];
    let what = match (c.seen.colour(), c.sure) {
        (None, _) if c.seen == an::Seen::Empty => "empty".to_string(),
        (None, _) => "cannot read".to_string(),
        (Some(k), true) => colour_words(k).to_lowercase(),
        (Some(k), false) => format!("{} (faint)", colour_words(k).to_lowercase()),
    };
    format!(
        "{} {what} white {:.2} rel {:.2} dark {:.2} dim {:.2} far {:.2} ratio {:.2} lines {}/{}{}",
        an::point_name(p),
        l.white,
        l.rel,
        l.dark,
        l.dim,
        l.far,
        l.ratio,
        l.lines,
        l.arms,
        if l.why.is_empty() { String::new() } else { format!(": {}", l.why) }
    )
}

pub fn verdict_words(v: &an::Verdict) -> String {
    use an::Verdict as V;
    match v {
        V::Same { lift } if lift.is_empty() => "the board shows the game".into(),
        V::Same { lift } => format!("the board shows the game; captured stones still there: {}", an::point_list(lift)),
        V::Occluded { unknown } => format!("something over the board ({unknown} points cannot be read)"),
        V::Moves { moves, .. } => format!("move {}, read for sure", moves_words(moves)),
        V::Unsure { moves, unread, .. } => format!("move {}, its stone faint on {}", moves_words(moves), an::point_list(unread)),
        V::PassAndMove { moves, .. } => format!("a side played twice: {}", moves_words(moves)),
        V::Illegal { at, colour, why } => format!("{} on {} is not legal ({why})", colour_words(*colour), an::point_name(*at)),
        V::Mismatch { diffs, .. } => format!("no move explains the board ({} points differ)", diffs.len()),
    }
}

pub fn save_diagnostics(
    dir: PathBuf,
    frames: Vec<Frame>,
    cal: Option<Calibration>,
    start: Vec<Option<Colour>>,
    notes: String,
    reader: Option<Reader>,
) -> std::thread::JoinHandle<Result<PathBuf, String>> {
    save_diagnostics_with(dir, frames, cal, start, notes, reader, Vec::new())
}

pub fn save_diagnostics_with(
    dir: PathBuf,
    frames: Vec<Frame>,
    cal: Option<Calibration>,
    start: Vec<Option<Colour>>,
    notes: String,
    reader: Option<Reader>,
    extra: Vec<(String, String)>,
) -> std::thread::JoinHandle<Result<PathBuf, String>> {
    std::thread::spawn(move || {
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for (name, text) in &extra {
            let _ = std::fs::write(dir.join(name), text);
        }
        let mut m = format!("{notes}\nframes: {}\n", frames.len());
        let mut st = steadiness(3, cal.as_ref());
        let mut newest = None;
        for (i, f) in frames.iter().enumerate() {
            m += &format!("frame {i:02}: {} x {} {:?}, {} bytes, number {}", f.width, f.height, f.format, f.data.len(), f.sequence);
            match f.to_rgb() {
                Ok(rgb) => {
                    let g = rgb.to_gray();
                    let steady = st.feed(&g);
                    let burnt = g.data.iter().filter(|&&v| v >= 250).count() as f64 / g.data.len().max(1) as f64;
                    m += &format!(
                        ", mean grey {:.1}, washed out {:.2} %, light {:?}, change against the last frames {:.2} (cells over 12: {}, largest {:.1}), steady {steady}\n",
                        g.mean(),
                        100.0 * burnt,
                        iq_vision::status::light_hint(&g),
                        st.last_change,
                        st.last_big,
                        st.last_max
                    );
                    let _ = std::fs::write(dir.join(format!("frame_{i:02}.png")), rgb.to_png());
                    newest = Some(rgb);
                }
                Err(e) => m += &format!(", not decoded: {e}\n"),
            }
        }
        if let Some(c) = &cal {
            let _ = iq_vision::calib::save(&dir.join("analog_table.toml"), c);
            if let Some(rgb) = &newest {
                m += &format!(
                    "\nlearn the empty board on the newest frame: {}\n\n",
                    match Reader::learn(rgb, c, &start) {
                        Ok(_) => "learned".to_string(),
                        Err(e) => e,
                    }
                );
                let look = look_board(rgb, c);
                m += &look.table();
                let _ = std::fs::write(dir.join("board_top_down.png"), crate::analog::top_down(rgb, c, &look.grid, 2.0).to_png());
                if let Some(rd) = &reader {
                    m += "\nread on the newest frame against the empty board learned at the start of the game:\n";
                    m += &rd.table(rgb, c);
                }
            }
        } else {
            m += "\nnot calibrated: no measurements of the points\n";
        }
        std::fs::write(dir.join("measurements.txt"), m).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(dir)
    })
}

impl AnalogGo {
    pub fn open(deps: LiveDeps, spec: StartSpec) -> Result<AnalogGo, String> {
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
        let lines = spec.size.clamp(2, 19);
        let opts = AnalogTableOptions {
            game_folder: None,
            home: iq_common::files::home_dir(),
            surface: Surface::GoBoard { lines: lines as u8 },
            width_mm: (lines - 1) as f64 * PITCH_X,
            height_mm: (lines - 1) as f64 * PITCH_Y,
            camera_height_mm: deps.camera_height_mm,
            devices: deps.devices.clone(),
            proc_root: deps.proc_root.clone(),
            tracker_home: deps.tracker_home.clone(),
            calibration_path: deps.calibration_path.clone(),
            pictures_path: deps.pictures_path.clone(),
            pages: vec![Page::Camera, Page::Calibrate, Page::Corrections],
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
            return Err(format!("{why}. Check that the camera is connected and free, then choose Real board with the table camera again."));
        }
        let need = deps.steady_frames.max(1);
        let st = State {
            cam: slot,
            cal: None,
            settings_size: spec.size,
            spec,
            session: Session::new(need),
            need,
            mode: Mode::Ready,
            steady: steadiness(need, None),
            rx: None,
            last_read: None,
            read_every: deps.read_every,
            actions: Vec::new(),
            fix_asked: false,
            message: Default::default(),
            view: GameView::default(),
            started: None,
            progress: String::new(),
            learn_timeout: LEARN_TIMEOUT,
            recent: VecDeque::new(),
            last_rgb: None,
            can_force: false,
            dumped: false,
            moved_at: None,
            history: VecDeque::new(),
            auto_saves: 0,
            last_auto: None,
            faint_seen: 0,
            event_lines: 0,
            events: None,
            table_timer: None,
            on_close: None,
            closed: false,
        };
        let me = AnalogGo(Rc::new(Inner { table: table.clone(), st: RefCell::new(st) }));
        if let Err(e) = table.set_game_buttons(Page::Calibrate, other_size_button()) {
            eprintln!("go analog: {e}");
        }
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
        let up = |w: &Weak<Inner>| w.upgrade().map(AnalogGo);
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
        self.0.st.borrow().mode == Mode::Playing
    }
    pub fn calibrated(&self) -> bool {
        self.0.st.borrow().cal.is_some()
    }
    pub fn session_note(&self) -> String {
        self.0.st.borrow().session.note.clone()
    }
    pub fn to_lift(&self) -> Vec<an::Pt> {
        self.0.st.borrow().session.lift.clone()
    }
    pub fn spec(&self) -> StartSpec {
        self.0.st.borrow().spec.clone()
    }
    pub fn progress(&self) -> String {
        self.0.st.borrow().progress.clone()
    }
    pub fn timed_out(&self) -> bool {
        self.0.st.borrow().mode == Mode::TimedOut
    }
    pub fn starting(&self) -> bool {
        self.0.st.borrow().mode == Mode::Starting
    }
    pub fn set_learn_timeout(&self, d: Duration) {
        self.0.st.borrow_mut().learn_timeout = d;
    }

    fn save_diag_now(&self, st: &mut State, dir: PathBuf) -> String {
        if st.recent.len() < DIAG_FRAMES {
            if let Some(mut c) = st.cam.borrow().clone() {
                for _ in 0..DIAG_FRAMES * 2 {
                    if st.recent.len() >= DIAG_FRAMES {
                        break;
                    }
                    if let Ok(f) = c.grab() {
                        st.recent.push_back(f);
                    }
                }
            }
        }
        let frames: Vec<Frame> = st.recent.iter().cloned().collect();
        let start = st.spec.game().map(|g| an::position(&g)).unwrap_or_default();
        let notes = format!(
            "Go analog board diagnostics\nmode: {:?}\nlast move: {}\nprogress: {}\nmessage: {}\ncamera: {}\n",
            st.mode,
            st.view.last,
            st.progress,
            st.message.0,
            st.cal.as_ref().map(|c| c.camera.clone()).unwrap_or_else(|| "not calibrated".into())
        );
        let _ = save_diagnostics(dir.clone(), frames, st.cal.clone(), start, notes, st.session.reader.clone());
        format!("Saving {} camera frames and the measurements in {} (it takes a few seconds).", st.recent.len(), dir.display())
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
        let n = lines_of(cal);
        t.set_corrections(&format!("Calibration accepted: a {n} x {n} board. {lock_line} Press Start with the camera, then Start the game on the Go page."), rows);
        {
            let mut st = self.0.st.borrow_mut();
            st.spec.size = n;
            st.cal = Some(cal.clone());
        }
        t.set_game_picture(true);
        t.show_page(Page::Corrections);
        self.refresh();
    }

    pub fn game_page(&self) -> (String, String, Vec<ButtonSpec>) {
        let st = self.0.st.borrow();
        let n = st.spec.size;
        let title = format!("Go on the real board ({n} x {n})");
        let start = |on: bool| ButtonSpec::new("start", "&Start the game").enabled(on).primary(true);
        let fix = ButtonSpec::new("fix", "&Fix the board");
        let v = &st.view;
        let mut b = Vec::new();
        let mut text = match st.mode {
            Mode::Ready => {
                b.push(start(st.cal.is_some()));
                b.push(ButtonSpec::new("opponent", &format!("&Opponent: {}", opponent_words(st.spec.computer))));
                if st.cal.is_some() {
                    let ha = if st.spec.handicap >= 2 { format!(" Put the {} handicap stones on their points.", st.spec.handicap) } else { String::new() };
                    let g = st.settings_size;
                    let size = if n != g {
                        format!("The board has {n} lines; the game is set to {n} x {n} (the New Game settings stay {g} x {g}).\n")
                    } else {
                        String::new()
                    };
                    let vs = match st.spec.computer {
                        None => "Two players at this board.".to_string(),
                        Some(c) => format!(
                            "You play {} against the computer: it shows its moves on the screen and you put its stones on the real board.",
                            colour_words(c.opponent()).to_lowercase()
                        ),
                    };
                    format!("{size}{vs}\nTake every stone off the board and your hands away.{ha} Then press Start the game: the camera learns the empty board first.")
                } else {
                    "The camera needs a board that does not fold.\nPut the board under the camera. Then calibrate: on the Calibrate page mark the four corners of the outer lines (far left, far right, near right, near left) and press Accept.".to_string()
                }
            }
            Mode::Starting => {
                if st.can_force {
                    b.push(ButtonSpec::new("anyway", "&Learn anyway (the board is empty)"));
                }
                b.push(ButtonSpec::new("recalibrate", "&Back to calibrate"));
                let p = if st.progress.is_empty() { "Waiting for the first picture." } else { st.progress.as_str() };
                format!("Looking at the empty board. Keep your hands off the board for a moment.\n{p}")
            }
            Mode::TimedOut => {
                b.push(ButtonSpec::new("relook", "Look &again").primary(true));
                if st.can_force {
                    b.push(ButtonSpec::new("anyway", "&Learn anyway (the board is empty)"));
                }
                b.push(ButtonSpec::new("recalibrate", "&Back to calibrate"));
                format!(
                    "The empty board could not be learned in {} seconds. {}\nPut the board right, then press Look again; or calibrate again.",
                    st.learn_timeout.as_secs().max(1),
                    if st.progress.is_empty() { "No picture came from the camera." } else { st.progress.as_str() }
                )
            }
            Mode::Playing => {
                let turn = v.to_move.map_or("", colour_words);
                let last = if v.last.is_empty() { String::new() } else { format!(" Last move: {}.", v.last) };
                let caps = format!(" Captured: {} black, {} white.", v.captured.0, v.captured.1);
                match &st.session.phase {
                    Phase::Setup | Phase::Watching => {
                        let computer = v.to_move.is_some() && v.to_move == v.computer;
                        b.push(ButtonSpec::new("pass", "&Pass").enabled(!computer));
                        b.push(ButtonSpec::new("resign", "&Resign"));
                        b.push(fix);
                        let place = st.session.place_words("The computer");
                        if !place.is_empty() {
                            format!("{place}{last}{caps}")
                        } else if computer {
                            format!("The computer ({}) is thinking: its move comes on the screen.{last}{caps}", turn.to_lowercase())
                        } else {
                            format!("{turn} to move. Put the stone on the real board: the game on the screen follows it. The camera cannot see a pass: press Pass.{last}{caps}")
                        }
                    }
                    Phase::Confirm { moves, unread, pass } => {
                        b.push(ButtonSpec::new("confirm", "&Confirm move").primary(true));
                        b.push(fix);
                        if *pass {
                            let other = moves.first().and_then(|m| m.player).map_or("", colour_words);
                            format!(
                                "It looks as if {} played twice. Did {other} pass? Press Confirm move to record {}. Otherwise take the stone back off the board.",
                                moves.get(1).and_then(|m| m.player).map_or("", colour_words),
                                moves_words(moves).replace(&format!("{other} pass"), &format!("{other}'s pass"))
                            )
                        } else {
                            format!(
                                "Not sure about the move {}: the camera sees the stone on {} only faintly. Press Confirm move if it is right; otherwise put the real board right.",
                                moves_words(moves),
                                an::point_list(unread)
                            )
                        }
                    }
                    Phase::Fix { diffs, note } => {
                        b.push(ButtonSpec::new("takeback", "Take &back the last move").enabled(v.moves > 0));
                        b.push(ButtonSpec::new("again", "Look &again").primary(true));
                        format!("The real board does not match the game ({turn} to move):\n{}\n{note}", diff_lines(diffs))
                    }
                    Phase::Over => {
                        b.push(ButtonSpec::new("analyse", "&Analyse the game").primary(true));
                        b.push(start(st.cal.is_some()));
                        format!(
                            "The game is over: {}. Analyse the game, or clear the board and start a new one.",
                            v.over.clone().unwrap_or_default().replace('\n', " ")
                        )
                    }
                }
            }
        };
        if st.mode == Mode::Playing {
            if !st.session.note.is_empty() {
                text = format!("{text}\n{}", st.session.note);
            }
            if !v.clock.is_empty() {
                text = format!("{text}\n{}", v.clock);
            }
            let who = if v.computer.is_some() { "" } else { " (both players see them)" };
            text = format!("{text}\nAids on this screen{who}: {}.", if v.aids.is_empty() { "none" } else { &v.aids });
        }
        if !st.message.0.is_empty() && !(matches!(st.mode, Mode::Starting | Mode::TimedOut) && st.message.0 == st.progress) {
            text = format!("{text}\n\n{}", st.message.0);
        }
        if st.cam.borrow().is_some() {
            b.push(ButtonSpec::new("diag", "Save &diagnostic frames"));
        }
        (title, text, b)
    }

    pub fn press(&self, id: &str) {
        {
            let mut guard = self.0.st.borrow_mut();
            let st = &mut *guard;
            match id {
                "opponent" if st.mode == Mode::Ready => {
                    st.spec.computer = match st.spec.computer {
                        None => Some(Colour::W),
                        Some(Colour::W) => Some(Colour::B),
                        Some(Colour::B) => None,
                    };
                }
                "start" | "relook" if st.cal.is_some() => {
                    st.session = Session::new(st.need);
                    st.session.computer = st.spec.computer;
                    st.mode = Mode::Starting;
                    st.steady = steadiness(st.need, st.cal.as_ref());
                    st.rx = None;
                    st.can_force = false;
                    st.dumped = false;
                    st.message = Default::default();
                    st.progress.clear();
                    st.started = Some(Instant::now());
                }
                "recalibrate" if matches!(st.mode, Mode::Starting | Mode::TimedOut) => {
                    st.mode = Mode::Ready;
                    st.rx = None;
                    st.started = None;
                    st.progress.clear();
                }
                "confirm" => {
                    if let Some(ms) = st.session.confirm() {
                        st.event(format!("Confirm move pressed: {}", moves_words(&ms)));
                        st.faint_seen = 0;
                        st.actions.push(Action::Play(ms));
                        st.message = Default::default();
                    }
                }
                "pass" if st.mode == Mode::Playing => st.actions.push(Action::Pass),
                "resign" if st.mode == Mode::Playing => st.actions.push(Action::Resign),
                "fix" => {
                    st.fix_asked = true;
                    st.message = Default::default();
                }
                "takeback" => {
                    st.actions.push(Action::TakeBack);
                    st.session.taken_back();
                }
                "again" => st.session.look_again(),
                "anyway" if st.can_force && matches!(st.mode, Mode::Starting | Mode::TimedOut) => {
                    let got = match (&st.last_rgb, &st.cal, st.spec.game()) {
                        (Some(rgb), Some(cal), Ok(g)) => Reader::learn_anyway(rgb, cal, &an::position(&g)),
                        (_, _, Err(e)) => Err(e),
                        _ => Err("There is no picture of the board yet: press Start the game again.".into()),
                    };
                    match got {
                        Ok(reader) => {
                            st.session = Session::new(st.need);
                            st.session.computer = st.spec.computer;
                            st.session.start(reader);
                            st.mode = Mode::Playing;
                            st.started = None;
                            st.rx = None;
                            st.progress.clear();
                            st.can_force = false;
                            st.actions.push(Action::StartGame);
                            st.message = ("The board is learned as it is: place the first stone (Black to move).".into(), false);
                        }
                        Err(e) => st.message = (e, true),
                    }
                }
                "diag" => {
                    let dir = iq_common::files::player_dir("Go").join(diagnostics_name());
                    st.message = (self.save_diag_now(st, dir), false);
                }
                "analyse" => st.actions.push(Action::Analyse),
                _ => {}
            }
        }
        if id == "start" || id == "relook" || id == "fix" || id == "again" {
            self.0.table.show_page(Page::Game);
        }
        if id == "recalibrate" {
            self.0.table.show_page(Page::Calibrate);
        }
        if id == "othersize" {
            if let Err(e) = self.0.table.set_game_buttons(Page::Calibrate, size_buttons()) {
                eprintln!("go analog: {e}");
            }
        }
        if let Some(what) = id.strip_prefix("lines:") {
            let t = &self.0.table;
            let now = t.lines().unwrap_or(19);
            match what {
                "count" => t.count_again(),
                "fewer" => t.choose_lines(now.saturating_sub(2).max(5)),
                "more" => t.choose_lines((now + 2).min(19)),
                n => t.choose_lines(n.parse().unwrap_or(now)),
            }
            if !matches!(what, "fewer" | "more") {
                if let Err(e) = t.set_game_buttons(Page::Calibrate, other_size_button()) {
                    eprintln!("go analog: {e}");
                }
            }
        }
        self.refresh();
    }

    pub fn refuse_start(&self, why: &str) {
        {
            let mut st = self.0.st.borrow_mut();
            st.mode = Mode::Ready;
            st.session = Session::new(st.need);
            st.message = (why.into(), true);
        }
        self.refresh();
    }

    pub fn played(&self) {
        self.0.st.borrow_mut().session.played();
    }

    pub fn poll(&self, game: &Game, view: GameView) -> Vec<Action> {
        let mut changed = false;
        let out = {
            let mut guard = self.0.st.borrow_mut();
            let st = &mut *guard;
            if st.view != view {
                changed = true;
                st.view = view;
            }
            if st.mode == Mode::Playing && st.view.over.is_some() && st.session.phase != Phase::Over {
                st.session.phase = Phase::Over;
                changed = true;
            }
            if st.actions.is_empty() && !st.closed {
                if let Some(rx) = &st.rx {
                    match rx.try_recv() {
                        Ok(got) => {
                            st.rx = None;
                            changed = true;
                            match (st.mode, got) {
                                (Mode::Starting, Got::Start(Ok((reader, _)))) => {
                                    st.session.start(reader);
                                    st.mode = Mode::Playing;
                                    st.started = None;
                                    st.progress.clear();
                                    st.actions.push(Action::StartGame);
                                    st.message = ("The empty board is learned: place the first stone (Black to move).".into(), false);
                                }
                                (Mode::Starting, Got::Start(Err(e))) => {
                                    if e.contains("calibrated as") {
                                        st.mode = Mode::Ready;
                                        st.started = None;
                                        st.can_force = false;
                                    } else {
                                        st.steady = steadiness(st.need, st.cal.as_ref());
                                        st.can_force = st.last_rgb.is_some();
                                    }
                                    st.progress = e.clone();
                                    st.message = (e, true);
                                }
                                (Mode::Playing, Got::Read(r)) if st.view.to_move.is_some() && st.view.to_move == st.view.computer && st.view.over.is_none() => {
                                    st.session.observe(&r, game);
                                }
                                (Mode::Playing, Got::Read(r)) => {
                                    let before = st.session.phase.clone();
                                    let over = st.view.over.is_some();
                                    let now = Instant::now();
                                    let played = st.session.feed_at(&r, game, over, now);
                                    st.note_reading(now, &r, played.as_ref());
                                    if let Some(ms) = played {
                                        st.actions.push(Action::Play(ms));
                                        st.message = Default::default();
                                    } else if st.session.phase != before {
                                        st.message = Default::default();
                                        if matches!(st.session.phase, Phase::Confirm { .. }) && !matches!(before, Phase::Confirm { .. }) {
                                            let w = verdict_words(&st.session.verdict().cloned().unwrap_or(an::Verdict::Occluded { unknown: 0 }));
                                            match st.auto_capture(now) {
                                                Some(dir) => {
                                                    st.event(format!("Confirm move asked ({w}); saved in {}", dir.display()));
                                                    st.message = (format!("Saved what the camera saw for this unsure move in {}", dir.display()), false);
                                                }
                                                None => st.event(format!("Confirm move asked ({w}); not saved (at most {AUTO_SAVES}, {} s apart)", AUTO_GAP.as_secs())),
                                            }
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                        Err(mpsc::TryRecvError::Empty) => {}
                        Err(mpsc::TryRecvError::Disconnected) => {
                            st.rx = None;
                            st.message = ("The picture could not be read: the camera looks again.".into(), true);
                            changed = true;
                        }
                    }
                } else if matches!(st.mode, Mode::Starting | Mode::Playing)
                    && st.session.phase != Phase::Over
                    && st.last_read.is_none_or(|t| t.elapsed() >= st.read_every)
                    && let Some(cal) = st.cal.clone()
                {
                    let cam = st.cam.borrow().clone();
                    match cam.map(|mut c| c.grab()) {
                        Some(Ok(f)) => match {
                            st.recent.push_back(f.clone());
                            while st.recent.len() > DIAG_FRAMES {
                                st.recent.pop_front();
                            }
                            f.to_rgb()
                        } {
                            Ok(rgb) => {
                                let g = rgb.to_gray();
                                let steady = st.steady.feed(&g);
                                if st.mode == Mode::Playing && !steady {
                                    st.session.moving();
                                    let line = format!(
                                        "picture not still: change {:.2}, cells over 12: {}, largest {:.1}",
                                        st.steady.last_change, st.steady.last_big, st.steady.last_max
                                    );
                                    st.remember(Instant::now(), line);
                                }
                                if st.mode == Mode::Starting {
                                    if !steady && st.steady.still() <= 1 && st.steady.last_change.is_finite() {
                                        st.moved_at = Some(Instant::now());
                                    }
                                    let moved = !steady && st.moved_at.is_some_and(|t| t.elapsed() < Duration::from_secs(1));
                                    let p = learn_progress(&st.steady, iq_vision::status::light_hint(&g), steady, moved);
                                    if st.progress != p {
                                        st.progress = p;
                                        changed = true;
                                    }
                                }
                                if steady {
                                    let (tx, r) = mpsc::channel();
                                    let job: Box<dyn FnOnce() -> Got + Send> = if st.mode == Mode::Starting {
                                        st.last_rgb = Some(rgb.clone());
                                        let start = st.spec.game().map(|g| an::position(&g));
                                        Box::new(move || {
                                            Got::Start(start.and_then(|s| {
                                                let rd = Reader::learn(&rgb, &cal, &s)?;
                                                let r = rd.read(&rgb, &cal);
                                                Ok((rd, r))
                                            }))
                                        })
                                    } else if let Some(rd) = st.session.reader.clone() {
                                        Box::new(move || Got::Read(rd.read(&rgb, &cal)))
                                    } else {
                                        Box::new(|| Got::Start(Err("The board was not learned: press Start the game again.".into())))
                                    };
                                    std::thread::spawn(move || {
                                        if let Ok(g) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)) {
                                            let _ = tx.send(g);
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
            if st.mode == Mode::Starting && st.rx.is_none() && st.started.is_some_and(|t| t.elapsed() >= st.learn_timeout) {
                st.mode = Mode::TimedOut;
                st.started = None;
                changed = true;
            }
            if !st.dumped && (st.mode == Mode::TimedOut || (st.mode == Mode::Starting && st.message.1 && !st.message.0.is_empty())) {
                if let Some(d) = std::env::var_os(DUMP_ENV).filter(|d| !d.is_empty()) {
                    st.dumped = true;
                    let note = self.save_diag_now(st, PathBuf::from(d).join(diagnostics_name()));
                    eprintln!("go analog: {note}");
                }
            }
            if st.fix_asked && st.actions.is_empty() {
                st.fix_asked = false;
                if st.mode == Mode::Playing {
                    st.session.fix_now(game);
                    changed = true;
                }
            }
            std::mem::take(&mut st.actions)
        };
        if changed || !out.is_empty() {
            self.refresh();
        }
        out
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
            st.rx = None;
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
        if let Err(e) = self.0.table.set_game_page(TAB, &title, &text, buttons) {
            eprintln!("go analog: {e}");
        }
    }
}

impl crate::App {
    pub fn open_analog(&mut self) {
        self.open_analog_with(LiveDeps::for_this_pc());
    }

    pub fn open_analog_with(&mut self, deps: LiveDeps) {
        if self.analog.as_ref().is_some_and(|t| !t.closed()) {
            self.say("The table camera is open already.", false);
            return;
        }
        if self.net.is_some() {
            self.say("Leave the network game first: the table camera reads the board at this computer.", true);
            return;
        }
        match AnalogGo::open(deps, StartSpec::from_cfg(&self.cfg)) {
            Ok(t) => {
                t.start_timers();
                self.analog = Some(t);
                self.say("The table camera is open in its own window: calibrate the camera, then start the game there.", false);
            }
            Err(m) => {
                self.analog = None;
                self.say(m, true);
            }
        }
    }

    fn analog_view(&self) -> GameView {
        let t = &self.game.tree;
        let cur = self.game.current;
        let last = t.single_move(cur).ok().flatten().map(|m| moves_words(&[m])).unwrap_or_default();
        let (cfg, mover) = (self.clock_cfg(), crate::play::idx(self.next_player()));
        let tm = &self.timer;
        GameView {
            to_move: Some(self.next_player()),
            moves: t.depth(cur).unwrap_or(0).max(0) as usize,
            last,
            captured: self.game.prisoner_count(),
            over: self.end_result(),
            aids: self.aid_names().join(", "),
            clock: format!("Clock: Black {}, White {}{}", tm.side_text(cfg, 0, mover), tm.side_text(cfg, 1, mover), if tm.paused { " (stopped)" } else { "" }),
            computer: self.analog_computer,
        }
    }

    pub fn pump_analog(&mut self) -> bool {
        let Some(an) = self.analog.clone() else { return false };
        if an.closed() {
            self.analog = None;
            return true;
        }
        let acts = an.poll(&self.game, self.analog_view());
        let any = !acts.is_empty();
        for a in acts {
            match a {
                Action::StartGame => {
                    if let Err(why) = self.start_analog_game(&an.spec()) {
                        an.refuse_start(&why);
                    }
                }
                Action::Play(ms) => {
                    let mut all = true;
                    for m in ms {
                        if self.end_result().is_some() || !self.play(m) {
                            all = false;
                            break;
                        }
                    }
                    if all {
                        an.played();
                    }
                }
                Action::Pass => {
                    self.pass();
                }
                Action::Resign => {
                    self.resign_now();
                    self.timer.paused = true;
                }
                Action::TakeBack => self.undo(),
                Action::Analyse => {
                    if self.engine_allowed {
                        self.analyze_all_fast();
                    }
                    self.open_form(crate::forms::FormId::Report);
                }
            }
        }
        if any {
            an.poll(&self.game, self.analog_view());
        }
        any
    }

    pub fn start_analog_game(&mut self, spec: &StartSpec) -> Result<(), String> {
        if self.net.is_some() {
            return Err("Leave the network game first.".into());
        }
        for (i, p) in self.players.iter_mut().enumerate() {
            p.ai = spec.computer.is_some_and(|c| crate::play::idx(c) == i);
            p.teaching = false;
        }
        self.analog_computer = spec.computer;
        self.start_game(spec.size as i32, &spec.komi, spec.handicap, &spec.rules, spec.computer.is_none())?;
        self.timer.paused = false;
        self.say(
            if spec.computer.is_some() {
                "A game on the real board against the computer: put your stones there; put the computer's stones where the screen shows them."
            } else {
                "A game on the real board: put the stones there, the camera tells the game."
            },
            false,
        );
        Ok(())
    }
}
