// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io;
use std::path::{Path, PathBuf};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use iq_sgwplay::browser::Browser;
use iq_sgwplay::lobby::{LobbyModel, LobbyView, Outcome};
use iq_sgwplay::pads::{PadInfo, PadSource};
use iq_sgwplay::seats::Plan;
use slint::ComponentHandle;
use slint::Model;

use crate::suite_lobby;
use iq_common::procs;

slint::include_modules!();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Launch {
    Sub(&'static str),
    DayScript,
    Rust(&'static str),
}

pub struct Day {
    pub code: &'static str,
    pub day: &'static str,
    pub game: &'static str,
    pub what: &'static str,
    pub launch: Launch,
}

impl Day {
    pub fn title(&self) -> &'static str {
        if self.code == "SUN" {
            bob::TITLE
        } else {
            self.game
        }
    }
}

pub const FLIGHT_CHOOSER: bool = false;

pub const WEEK: [Day; 7] = [
    Day { code: "MON", day: "Monday", game: "Poker", what: "Texas hold'em poker", launch: Launch::Sub("poker") },
    Day { code: "TUE", day: "Tuesday", game: "Ultimate", what: "ultimate", launch: Launch::Rust("ultimate") },
    Day { code: "WED", day: "Wednesday", game: "Kramnik Chess", what: "chess", launch: Launch::Sub("chess") },
    Day { code: "THU", day: "Thursday", game: "Go", what: "Go", launch: Launch::Sub("go") },
    Day { code: "FRI", day: "Friday", game: "Bridge", what: "bridge", launch: Launch::Sub("bridge") },
    Day { code: "SAT", day: "Saturday", game: "Sim Racing", what: "motor racing", launch: Launch::Rust("racing") },
    Day { code: "SUN", day: "Sunday", game: "Flight Sim", what: "flight sim", launch: Launch::Sub("flight") },
];

pub fn headtracker_autostart() {
    use iq_sgwplay::headtracker as ht;
    let env = ht::Env::from_env();
    let set = ht::Setting::load(&env);
    if !set.on {
        return;
    }
    if set.kind == ht::Kind::IrTracker && (env.bundle.is_none() || !ht::ir_tracker_ready(&env)) {
        return;
    }
    match ht::start(&env, set.kind) {
        Ok(m) => eprintln!("sgw: head tracking: {m}"),
        Err((code, m)) => eprintln!("sgw: head tracking ({}) not started ({code}): {m}", set.kind.word()),
    }
}

pub const IN_MENU: usize = 7;

pub fn default_selection(today: usize) -> i32 {
    if today < IN_MENU { today as i32 } else { -1 }
}

pub fn day_index(code: &str) -> Option<usize> {
    WEEK.iter().position(|d| d.code.eq_ignore_ascii_case(code))
}

pub fn today_index() -> usize {
    if let Some(i) = std::env::var("SGW_TODAY").ok().and_then(|v| day_index(&v)) {
        return i;
    }
    #[cfg(not(unix))]
    {
        use iq_common::localtime as lt;
        let [y, m, d, ..] = lt::local_now();
        ((lt::weekday(lt::days_from_civil(y, m, d)) + 6) % 7) as usize
    }
    #[cfg(unix)]
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        ((tm.tm_wday + 6) % 7) as usize
    }
}

fn has_day_script(root: &Path) -> bool {
    root.join("bin").join("sgw-day").is_file()
}

pub fn sgw_root(env_root: Option<&str>, exe: Option<&Path>, home: Option<&str>) -> Option<PathBuf> {
    if let Some(r) = env_root.filter(|r| !r.is_empty()) {
        return Some(PathBuf::from(r));
    }
    if let Some(r) = exe.and_then(|e| e.ancestors().skip(1).find(|d| has_day_script(d))) {
        return Some(r.to_path_buf());
    }
    let r = PathBuf::from(home.filter(|h| !h.is_empty())?).join("sgw");
    has_day_script(&r).then_some(r)
}

pub fn current_root() -> Option<PathBuf> {
    sgw_root(
        std::env::var("SGW_ROOT").ok().as_deref(),
        std::env::current_exe().ok().as_deref(),
        std::env::var("HOME").ok().as_deref(),
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchCmd {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

pub fn plan_launch(i: usize, exe: &Path, root: Option<&Path>, radeon: bool, rusticl_set: bool) -> Result<LaunchCmd, String> {
    plan_launch_in(i, exe, root, radeon, rusticl_set, true)
}

fn plan_launch_in(i: usize, exe: &Path, root: Option<&Path>, radeon: bool, rusticl_set: bool, outside: bool) -> Result<LaunchCmd, String> {
    let d = WEEK.get(i).ok_or("no such day")?;
    let mut env = Vec::new();
    if let Some(r) = root {
        env.push(("SGW_ROOT".to_string(), r.to_string_lossy().into_owned()));
    }
    match d.launch {
        Launch::Sub(word) => {
            if d.code == "THU" && radeon && !rusticl_set {
                env.push(("RUSTICL_ENABLE".to_string(), "radeonsi".to_string()));
            }
            Ok(LaunchCmd { program: exe.to_path_buf(), args: vec![word.to_string()], env })
        }
        Launch::Rust(word)
            if crate::spawn::program(word)
                .and_then(|p| if outside { crate::spawn::find_from(p, Some(exe), root) } else { crate::spawn::find_local(p, Some(exe), root) })
                .is_some() =>
        {
            Ok(LaunchCmd { program: exe.to_path_buf(), args: vec![word.to_string()], env })
        }
        Launch::DayScript | Launch::Rust(_) => {
            let script = root.map(|r| r.join("bin").join("sgw-day")).filter(|p| p.is_file()).ok_or_else(|| {
                format!("{} cannot start: bin/sgw-day not found (set SGW_ROOT to the suite folder)", d.title())
            })?;
            Ok(LaunchCmd { program: script, args: vec![d.code.to_string()], env })
        }
    }
}

pub trait Child {
    fn running(&mut self) -> bool;
    fn left(&mut self) -> bool {
        self.running()
    }
    fn close(&mut self) {}
    fn kill(&mut self) {}
    fn pid(&self) -> Option<u32> {
        None
    }
}

pub trait Spawner {
    fn spawn(&self, cmd: &LaunchCmd) -> io::Result<Box<dyn Child>>;
}

pub struct RealChild(procs::Game);

impl Child for RealChild {
    fn running(&mut self) -> bool {
        self.0.running()
    }
    fn left(&mut self) -> bool {
        self.0.left()
    }
    fn close(&mut self) {
        self.0.close()
    }
    fn kill(&mut self) {
        self.0.kill()
    }
    fn pid(&self) -> Option<u32> {
        Some(self.0.id())
    }
}

pub struct ProcessSpawner;

impl Spawner for ProcessSpawner {
    fn spawn(&self, cmd: &LaunchCmd) -> io::Result<Box<dyn Child>> {
        let mut c = std::process::Command::new(&cmd.program);
        c.args(&cmd.args).envs(cmd.env.iter().map(|(k, v)| (k, v)));
        Ok(Box::new(RealChild(procs::Game::spawn(c)?)))
    }
}

struct Exiting {
    deadline: Instant,
    killed: bool,
    entries: Vec<procs::Entry>,
    count: usize,
}

pub const KILL_WAIT: Duration = Duration::from_secs(2);

#[derive(Debug, PartialEq, Eq)]
pub enum Started {
    Yes,
    AlreadyRunning,
    Failed(String),
}

pub struct Week {
    spawner: Box<dyn Spawner>,
    exe: PathBuf,
    root: Option<PathBuf>,
    radeon: bool,
    rusticl_set: bool,
    kids: Vec<Option<Box<dyn Child>>>,
    kid_plans: Vec<Option<String>>,
    pub flight: &'static str,
    registry: procs::Registry,
    exiting: Option<Exiting>,
    orphans: Vec<Box<dyn Child>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ExitReport {
    pub asked: usize,
    pub left: usize,
}

impl ExitReport {
    pub fn line(&self) -> String {
        match (self.asked, self.left) {
            (0, _) => "No game is running.".into(),
            (_, 0) => "All games are closed.".into(),
            (_, n) => format!("{n} program(s) of the games could not be ended."),
        }
    }
}

impl Week {
    pub fn new(spawner: Box<dyn Spawner>, exe: PathBuf, root: Option<PathBuf>) -> Week {
        Week {
            spawner,
            exe,
            root,
            radeon: iq_engine::lc0::gpu_vendors().contains("amd"),
            rusticl_set: std::env::var_os("RUSTICL_ENABLE").is_some(),
            kids: (0..WEEK.len()).map(|_| None).collect(),
            kid_plans: vec![None; WEEK.len()],
            flight: "bob",
            registry: procs::Registry::default(),
            exiting: None,
            orphans: vec![],
        }
    }

    pub fn with_registry(mut self, reg: procs::Registry) -> Week {
        self.registry = reg;
        self
    }

    pub fn exit_all_begin(&mut self, now: Instant) -> usize {
        let mut count = 0;
        let mut ours = vec![];
        for k in self.kids.iter_mut().flatten().chain(self.orphans.iter_mut()) {
            ours.extend(k.pid());
            if k.left() {
                k.close();
                count += 1;
            }
        }
        let entries: Vec<procs::Entry> = self.registry.live().into_iter().filter(|e| !ours.contains(&e.pid)).collect();
        for e in &entries {
            e.close();
        }
        count += entries.len();
        self.exiting = Some(Exiting { deadline: now + procs::GRACE, killed: false, entries, count });
        count
    }

    pub fn exiting(&self) -> bool {
        self.exiting.is_some()
    }

    pub fn exit_all_step(&mut self, now: Instant) -> Option<ExitReport> {
        let ex = self.exiting.as_mut()?;
        let kids_left = self.kids.iter_mut().flatten().chain(self.orphans.iter_mut()).filter_map(|k| k.left().then_some(())).count();
        let entries_left = ex.entries.iter().filter(|e| e.alive()).count();
        let left = kids_left + entries_left;
        if left > 0 && now < ex.deadline {
            return None;
        }
        if left > 0 && !ex.killed {
            for k in self.kids.iter_mut().flatten().chain(self.orphans.iter_mut()) {
                k.kill();
            }
            for e in ex.entries.iter().filter(|e| e.alive()) {
                e.kill();
            }
            ex.killed = true;
            ex.deadline = now + KILL_WAIT;
            return None;
        }
        let ex = self.exiting.take()?;
        for e in &ex.entries {
            self.registry.unregister(e.pid);
        }
        self.forget_ended();
        Some(ExitReport { asked: ex.count, left })
    }

    pub fn exit_all_wait(&mut self) -> ExitReport {
        if self.exit_all_begin(Instant::now()) == 0 {
            self.exiting = None;
            return ExitReport { asked: 0, left: 0 };
        }
        loop {
            if let Some(r) = self.exit_all_step(Instant::now()) {
                return r;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    pub fn forget_ended(&mut self) {
        self.orphans.retain_mut(|k| k.left());
        for i in 0..self.kids.len() {
            let gone = self.kids[i].as_mut().is_some_and(|k| !k.left());
            if gone {
                if let Some(pid) = self.kids[i].as_ref().and_then(|k| k.pid()) {
                    self.registry.unregister(pid);
                }
                self.kids[i] = None;
                self.kid_plans[i] = None;
            }
        }
    }

    pub fn flight_sims(&self) -> Vec<(crate::spawn::FlightSim, PathBuf)> {
        crate::spawn::flight_sims_from(Some(&self.exe), self.root.as_deref())
    }

    pub fn running(&mut self, i: usize) -> bool {
        self.kids.get_mut(i).and_then(|k| k.as_mut()).is_some_and(|c| c.running())
    }

    pub fn any_running(&mut self) -> bool {
        (0..self.kids.len()).any(|i| self.running(i))
    }

    pub fn start(&mut self, i: usize) -> Started {
        self.start_with(i, None)
    }

    pub fn start_with(&mut self, i: usize, plan: Option<&Plan>) -> Started {
        if self.running(i) {
            if plan.is_some_and(|p| self.kid_plans.get(i).cloned().flatten() != Some(p.to_json())) {
                return Started::Failed(format!("{} is already open from an earlier start: close it, then press Start again. Only a game started from this lobby plays with these players and the host's settings.", WEEK[i].title()));
            }
            return Started::AlreadyRunning;
        }
        let mut cmd = match plan_launch(i, &self.exe, self.root.as_deref(), self.radeon, self.rusticl_set) {
            Ok(c) => c,
            Err(e) => return Started::Failed(e),
        };
        let mut takes_plan = true;
        if WEEK[i].code == "SUN" {
            cmd.args = vec!["flight".into(), self.flight.into()];
            takes_plan = crate::spawn::flight_sim(self.flight).is_some_and(|f| f.plan);
        }
        if let Some(p) = plan.filter(|_| takes_plan) {
            cmd.env.extend(suite_lobby::plan_env(WEEK[i].code, p));
        }
        if matches!(WEEK[i].code, "TUE" | "SAT" | "SUN") {
            headtracker_autostart();
        }
        match self.spawner.spawn(&cmd) {
            Ok(c) => {
                if let Some(old) = self.kids[i].as_ref().and_then(|k| k.pid()) {
                    self.registry.unregister(old);
                }
                if let Some(mut old) = self.kids[i].take() {
                    if old.left() {
                        self.orphans.push(old);
                    }
                }
                if let Some(pid) = c.pid() {
                    let _ = self.registry.register(pid, &format!("game:{}", WEEK[i].code));
                }
                self.kids[i] = Some(c);
                self.kid_plans[i] = plan.filter(|_| takes_plan).map(|p| p.to_json());
                Started::Yes
            }
            Err(e) => Started::Failed(format!("{} could not start: {e}", WEEK[i].title())),
        }
    }
}

struct Inner {
    week: Week,
    day: Option<usize>,
    model: Option<LobbyModel>,
    browser: Option<Browser>,
    pads: Box<dyn PadSource>,
    pad_list: Vec<PadInfo>,
    kinds: std::collections::HashMap<String, iq_pad::kind::DeviceKind>,
    lan: bool,
    small: Option<slint::LogicalSize>,
    flight_ids: Vec<&'static str>,
    pad: Option<iq_pad::screen::Dispatcher>,
    choice: Option<(usize, Instant)>,
    game_was_running: bool,
    help: iq_help::Help,
}

fn seat_devices(src: &mut dyn PadSource, controllers: bool, kinds: &mut std::collections::HashMap<String, iq_pad::kind::DeviceKind>) -> Vec<PadInfo> {
    let devs = src.devices();
    kinds.clear();
    kinds.extend(devs.iter().map(|(p, k)| (p.path.clone(), *k)));
    devs.into_iter().filter(|(_, k)| iq_pad::kind::offered(*k, controllers)).map(|(p, _)| p).collect()
}

fn any_gamepad(kinds: &std::collections::HashMap<String, iq_pad::kind::DeviceKind>) -> bool {
    kinds.values().any(|k| k.is_pad())
}

pub const CHOICE_GUARD: Duration = Duration::from_millis(400);

pub const PAD_HINT: &str = "Pad: the d-pad moves, A plays, B goes back.  Press R3 to pick with the pad.";

const LOBBY_SIZE: (f32, f32) = (920.0, 700.0);

#[derive(Clone)]
pub struct Ctl(Rc<RefCell<Inner>>, slint::Weak<Menu>);

#[cfg(not(unix))]
pub fn week_dates() -> [(u32, u32, i32); 7] {
    use iq_common::localtime as lt;
    let [y, m, d, ..] = lt::local_now();
    let today = lt::days_from_civil(y, m, d);
    let monday = today - i64::from((lt::weekday(today) + 6) % 7);
    std::array::from_fn(|i| {
        let [y, m, d, ..] = lt::utc_parts((monday + i as i64) * 86400);
        (d as u32, m as u32, y)
    })
}

#[cfg(unix)]
pub fn week_dates() -> [(u32, u32, i32); 7] {
    unsafe {
        let t = libc::time(std::ptr::null_mut());
        let mut now: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut now);
        let monday = now.tm_mday - (now.tm_wday + 6) % 7;
        std::array::from_fn(|i| {
            let mut tm: libc::tm = std::mem::zeroed();
            tm.tm_year = now.tm_year;
            tm.tm_mon = now.tm_mon;
            tm.tm_mday = monday + i as i32;
            tm.tm_hour = 12;
            tm.tm_isdst = -1;
            libc::mktime(&mut tm);
            (tm.tm_mday as u32, tm.tm_mon as u32 + 1, tm.tm_year + 1900)
        })
    }
}

const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

pub fn week_range(first: (u32, u32, i32), last: (u32, u32, i32)) -> String {
    let m = |k: u32| MONTHS[(k as usize + 11) % 12];
    if first.2 != last.2 {
        format!("{} {} {} \u{2013} {} {} {}", first.0, m(first.1), first.2, last.0, m(last.1), last.2)
    } else if first.1 != last.1 {
        format!("{} {} \u{2013} {} {} {}", first.0, m(first.1), last.0, m(last.1), last.2)
    } else {
        format!("{} \u{2013} {} {} {}", first.0, last.0, m(last.1), last.2)
    }
}

fn art_of(d: &Day) -> &'static str {
    match d.launch {
        Launch::Sub(w) | Launch::Rust(w) => w,
        Launch::DayScript => "",
    }
}

fn marks(week: &mut Week) -> slint::ModelRc<DayButton> {
    week.forget_ended();
    let today = today_index();
    let dates = week_dates();
    let v: Vec<DayButton> = WEEK
        .iter()
        .take(IN_MENU)
        .enumerate()
        .map(|(i, d)| DayButton {
            label: d.day.into(),
            game: d.game.into(),
            today: i == today,
            running: week.running(i),
            note: Default::default(),
            code: d.code.into(),
            date: dates[i].0.to_string().into(),
            art: art_of(d).into(),
        })
        .collect();
    slint::ModelRc::new(slint::VecModel::from(v))
}

fn push_lobby(win: &Menu, v: Option<LobbyView>) {
    use slint::{ModelRc, SharedString, VecModel};
    let Some(v) = v else {
        win.set_lobby_open(false);
        return;
    };
    let row = |r: &iq_sgwplay::lobby::RowView| LobbyRow {
        seat: r.seat.as_str().into(),
        who: r.who.as_str().into(),
        name: r.name.as_str().into(),
        screen: r.screen.as_str().into(),
        colour: slint::Color::from_rgb_u8(r.colour.0, r.colour.1, r.colour.2),
        focus: r.focus,
        pad: r.pad,
    };
    let strings = |v: &[String]| ModelRc::new(VecModel::from(v.iter().map(|s| SharedString::from(s.as_str())).collect::<Vec<_>>()));
    win.set_lobby_sounds(strings(&v.rows.iter().map(|r| r.sound.clone()).collect::<Vec<_>>()));
    let ints = |v: Vec<i32>| ModelRc::new(VecModel::from(v));
    win.set_lobby_pcolours(ints(iq_sgwplay::lobby::pcolour_states(&v.rows)));
    win.set_lobby_extra_pcolours(ints(iq_sgwplay::lobby::pcolour_states(&v.extras)));
    win.set_lobby_join_pcolours(ints(iq_sgwplay::lobby::pcolour_ints(&v.join_pcolours)));
    win.set_lobby_name_states(ints(v.name_states.clone()));
    win.set_lobby_extra_name_states(ints(v.extra_name_states.clone()));
    win.set_lobby_name_typing(strings(&v.name_typing));
    win.set_lobby_extra_name_typing(strings(&v.extra_name_typing));
    win.set_lobby_join_name_need(v.join_name_need);
    win.set_lobby_ok_why(v.ok_why.as_str().into());
    win.set_lobby_solo(v.solo);
    win.set_lobby_board(LetterBoardData {
        open: v.board.open,
        title: v.board.title.as_str().into(),
        text: v.board.text.as_str().into(),
        sel: v.board.sel,
        labels: strings(&v.board.labels),
        hint: v.board.hint.as_str().into(),
    });
    win.set_lobby_layout_text(v.layout_text.as_str().into());
    win.set_lobby_mode_words(v.mode_words.as_str().into());
    win.set_lobby_tell(v.tell.as_str().into());
    win.set_lobby_setup(iq_ui::lobby_setup_data!(&v.setup, win.get_lobby_setup().rows, SetupData, SetupRowData));
    win.set_lobby_layout_focus(v.layout_focus);
    win.set_lobby_table_text(v.table_text.as_str().into());
    win.set_lobby_table_focus(v.table_focus);
    win.set_lobby(LobbyData {
        title: v.title.as_str().into(),
        head: v.head.as_str().into(),
        mode: v.mode as i32,
        modes: strings(&v.modes),
        rows: iq_ui::update_rows(win.get_lobby().rows, v.rows.iter().map(row).collect::<Vec<_>>()),
        extras: iq_ui::update_rows(win.get_lobby().extras, v.extras.iter().map(row).collect::<Vec<_>>()),
        join: v.join,
        host: v.host,
        addresses: v.addresses.as_str().into(),
        found: strings(&v.found),
        found_sel: v.found_sel,
        found_focus: v.found_focus,
        seek_note: v.seek_note.as_str().into(),
        trouble: v.trouble.as_str().into(),
        hint: v.hint.as_str().into(),
        pad_seen: v.pad_seen.as_str().into(),
        ok_text: v.ok_text.as_str().into(),
        ok_enabled: v.ok_enabled,
        mode_focus: v.mode_focus,
        buttons_focus: v.buttons_focus,
        ok_focus: v.ok_focus,
    });
    if !win.get_lobby_open() {
        win.set_lobby_port(v.port.as_str().into());
        win.set_lobby_password(v.password.as_str().into());
        win.set_lobby_address(v.address.as_str().into());
        win.set_lobby_join_name(v.join_name.as_str().into());
        win.set_lobby_join_password(v.join_password.as_str().into());
    }
    win.set_lobby_open(true);
}

impl Ctl {
    fn menu(&self) -> Option<Menu> {
        self.1.upgrade()
    }

    fn show(&self) {
        let v = self.0.borrow().model.as_ref().map(|m| m.view());
        let fill = self.0.borrow_mut().model.as_mut().and_then(|m| m.take_address_fill());
        if let Some(menu) = self.menu() {
            push_lobby(&menu, v);
            if let Some(a) = fill {
                menu.set_lobby_address(a.as_str().into());
            }
        }
    }

    fn refresh_days(&self) {
        if let Some(menu) = self.menu() {
            menu.set_days(marks(&mut self.0.borrow_mut().week));
            set_week_range(&menu);
        }
    }

    fn status(&self, text: &str) {
        if let Some(menu) = self.menu() {
            menu.set_status(text.into());
        }
    }

    pub fn exit_all(&self) {
        if self.0.borrow().week.exiting() {
            return;
        }
        let n = self.0.borrow_mut().week.exit_all_begin(Instant::now());
        if n == 0 {
            self.0.borrow_mut().week.exiting = None;
            self.status("No game is running.");
        } else {
            self.status("Closing the games ...");
        }
        self.refresh_days();
    }

    fn exit_all_pump(&self, now: Instant) {
        let r = {
            let mut g = self.0.borrow_mut();
            if !g.week.exiting() {
                return;
            }
            g.week.exit_all_step(now)
        };
        if let Some(r) = r {
            self.refresh_days();
            self.status(&r.line());
        }
    }

    pub fn open(&self, i: usize) {
        if self.0.borrow_mut().week.running(i) {
            self.refresh_days();
            return;
        }
        if let Some(m) = crate::spawn::flight_missing_here().filter(|_| WEEK.get(i).is_some_and(|d| d.code == "SUN")) {
            self.status(m);
            return;
        }
        if WEEK.get(i).is_some_and(|d| d.code == "SUN") && !FLIGHT_CHOOSER {
            self.0.borrow_mut().week.flight = "bob";
        }
        if WEEK.get(i).is_some_and(|d| d.code == "SUN") && FLIGHT_CHOOSER {
            let (ids, names, n_ok) = flight_rows(&self.0.borrow().week.flight_sims());
            self.0.borrow_mut().flight_ids = ids;
            if let Some(menu) = self.menu() {
                menu.set_flight_names(slint::ModelRc::new(slint::VecModel::from(names)));
                menu.set_flight_ok(n_ok as i32);
                menu.set_flight_selected(0);
                menu.set_flight_open(true);
            }
            return;
        }
        self.open_choice(i);
    }

    fn open_choice(&self, i: usize) {
        if suite_lobby::rules_for(i).is_none() {
            return;
        }
        self.0.borrow_mut().choice = Some((i, Instant::now()));
        self.status("");
        if let Some(menu) = self.menu() {
            let title = if WEEK[i].code == "SUN" { crate::spawn::flight_sim(self.0.borrow().week.flight).map_or(WEEK[i].title(), |f| f.name) } else { WEEK[i].title() };
            menu.set_choice_title(title.into());
            menu.set_choice_focus(0);
            menu.set_choice_open(true);
        }
    }

    pub fn choice_pick(&self, k: usize) {
        let Some((i, _)) = self.0.borrow_mut().choice.take() else { return };
        if let Some(menu) = self.menu() {
            menu.set_choice_open(false);
        }
        if k == 0 {
            self.play_alone(i);
        } else {
            self.open_lobby(i);
        }
    }

    pub fn choice_cancel(&self) {
        self.0.borrow_mut().choice = None;
        if let Some(menu) = self.menu() {
            menu.set_choice_open(false);
        }
    }

    fn choice_guarded(&self, now: Instant) -> bool {
        self.0.borrow().choice.is_some_and(|(_, t)| now.saturating_duration_since(t) < CHOICE_GUARD)
    }

    pub fn choose_flight(&self, k: usize) {
        let Some(id) = self.0.borrow().flight_ids.get(k).copied() else { return };
        if !crate::spawn::flight_sim(id).is_some_and(|f| f.available()) {
            return;
        }
        if let Some(menu) = self.menu() {
            menu.set_flight_open(false);
        }
        self.0.borrow_mut().week.flight = id;
        let i = WEEK.iter().position(|d| d.code == "SUN").unwrap_or(6);
        if crate::spawn::flight_sim(id).is_some_and(|f| f.plan) {
            self.open_choice(i);
        } else {
            self.play_alone(i);
        }
    }

    pub fn open_lobby(&self, i: usize) {
        self.open_lobby_as(i, false);
    }

    fn open_lobby_as(&self, i: usize, solo: bool) {
        let Some(rules) = suite_lobby::rules_for(i) else { return };
        {
            let mut g = self.0.borrow_mut();
            if g.week.running(i) {
                drop(g);
                self.refresh_days();
                return;
            }
            let Inner { pads: src, kinds, .. } = &mut *g;
            let pads = seat_devices(src.as_mut(), rules.controllers, kinds);
            g.pad_list = pads.clone();
            let kinds: Vec<(String, iq_pad::kind::DeviceKind)> = g.kinds.iter().map(|(p, k)| (p.clone(), *k)).collect();
            let mut m = if solo {
                LobbyModel::new(rules.clone(), Some(iq_sgwplay::seats::default_plan(&rules)), "", pads, suite_lobby::screens()).with_device_kinds(kinds).into_solo()
            } else {
                LobbyModel::new(rules.clone(), None, &suite_lobby::player_name(), pads, suite_lobby::screens()).with_device_kinds(kinds).with_setup()
            };
            m.set_sinks(iq_sgwplay::sound::sinks());
            let browser = if g.lan && !solo { Browser::new(Some(&rules.game)).with_tailscale(rules.port) } else { Browser::silent(Some(&rules.game)) };
            if !browser.error.is_empty() {
                m.seek_note = format!("Not listening for games on the local network: {}", browser.error);
            }
            g.browser = Some(browser);
            g.model = Some(m);
            g.day = Some(i);
        }
        self.status("");
        if let Some(menu) = self.menu() {
            let w = menu.window();
            let cur = w.size().to_logical(w.scale_factor());
            if self.0.borrow().small.is_none() {
                self.0.borrow_mut().small = Some(cur);
            }
            w.set_size(slint::LogicalSize::new(cur.width.max(LOBBY_SIZE.0), LOBBY_SIZE.1));
        }
        self.show();
    }

    fn close(&self) {
        let small = {
            let mut g = self.0.borrow_mut();
            g.model = None;
            g.browser = None;
            g.day = None;
            g.small.take()
        };
        if let Some(menu) = self.menu() {
            push_lobby(&menu, None);
            if let Some(s) = small {
                menu.window().set_size(s);
            }
        }
    }

    fn launch(&self, plan: &Plan) {
        let Some(i) = self.0.borrow().day else { return };
        self.launch_day(i, plan);
    }

    fn launch_day(&self, i: usize, plan: &Plan) {
        let mut plan = plan.clone();
        if matches!(WEEK[i].code, "SAT" | "MON" | "WED" | "THU" | "FRI" | "SUN") {
            let mut g = self.0.borrow_mut();
            for s in plan.seats.iter_mut().chain(plan.extra.iter_mut()).filter(|s| s.device.starts_with("gilrs:")) {
                if let Some(n) = g.pads.node_id(&s.device) {
                    s.device = n;
                }
            }
        }
        let plan = &plan;
        let r = self.0.borrow_mut().week.start_with(i, Some(plan));
        self.close();
        self.status(&match r {
            Started::Failed(e) => e,
            _ => String::new(),
        });
        self.refresh_days();
    }

    fn pull_fields(&self) {
        let Some(menu) = self.menu() else { return };
        if let Some(l) = self.0.borrow_mut().model.as_mut() {
            l.set_port(menu.get_lobby_port().as_str());
            l.set_host_password(menu.get_lobby_password().as_str());
            l.set_address(menu.get_lobby_address().as_str());
            l.set_join_name(menu.get_lobby_join_name().as_str());
            l.set_join_password(menu.get_lobby_join_password().as_str());
        }
    }

    fn ok(&self) {
        self.pull_fields();
        let plan = match self.0.borrow_mut().model.as_mut() {
            Some(l) => match l.accepted.clone() {
                Some(p) => Ok(p),
                None => l.accept(),
            },
            None => return,
        };
        match plan {
            Ok(p) => {
                let failed = self.0.borrow_mut().model.as_mut().is_some_and(|m| iq_sgwplay::joinprobe::tcp_game(&m.rules.game) && !m.check_join(&p));
                if failed {
                    self.show();
                    return;
                }
                self.launch(&p)
            }
            Err(_) => self.show(),
        }
    }

    fn just_play(&self) {
        let Some(i) = self.0.borrow().day else { return };
        self.play_alone(i);
    }

    fn play_alone(&self, i: usize) {
        let Some(rules) = suite_lobby::rules_for(i) else { return };
        if rules.names_required {
            self.open_lobby_as(i, true);
            return;
        }
        let mut plan = iq_sgwplay::seats::default_plan(&rules);
        plan.name = suite_lobby::player_name();
        self.launch_day(i, &plan);
    }

    pub fn shot_board(&self, letters: &str) {
        self.with_model(|l| {
            l.start_typing(iq_sgwplay::lobby::Focus::Who(0), "shot");
            for c in letters.chars() {
                let k = if c == ' ' { iq_pad::letters::SPACE } else { iq_pad::letters::CHARS.iter().position(|k| *k == c.to_ascii_uppercase()).unwrap_or(0) };
                l.board_click(k);
            }
        });
    }

    pub fn shot_setup(&self, steps: &str) {
        self.with_model(|l| {
            for st in steps.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                let (k, v) = st.split_once('=').unwrap_or((st, ""));
                match k {
                    "here" => {
                        l.add_here();
                        let row = l.setup_rows().len() - 1 - usize::from(l.net_total() > 0);
                        l.set_row_name(row, v);
                    }
                    "net" => {
                        l.add_net();
                        l.set_net_count(v.parse().unwrap_or(1));
                    }
                    "next" => {
                        l.next();
                    }
                    "join" | "host" => l.set_mode_key(k),
                    "back" => l.back(),
                    "watch" => l.toggle_watch_only(),
                    "address" => l.set_address(v),
                    _ => {}
                }
            }
        });
    }

    pub fn shot_lobby(&self) {
        let get = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
        let mode = get("SGW_SHOT_MODE");
        let pw = get("SGW_SHOT_PASSWORD");
        self.with_model(|l| {
            if let Some(m) = mode.as_deref() {
                l.set_mode_key(m);
            }
            if let Some(n) = get("SGW_SHOT_NAME") {
                if l.mode_key() == "join" {
                    l.set_join_name(&n);
                    l.set_join_colour(1);
                } else {
                    let me = l.host_seat();
                    l.set_name(me, &n);
                    l.set_colour(me, 0);
                }
            }
            if let Some(i) = get("SGW_SHOT_SEAT").and_then(|v| v.parse::<usize>().ok()) {
                l.set_host_seat(i);
            }
            if let Some(n) = get("SGW_SHOT_OTHERS").and_then(|v| v.parse::<usize>().ok()) {
                l.set_others(n);
            }
            if let Some(p) = pw.as_deref() {
                if l.mode_key() == "join" { l.set_join_password(p) } else { l.set_host_password(p) }
            }
            if let Some(v) = get("SGW_SHOT_SAVED") {
                l.saved = v.split(',').map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect();
            }
            if let Some(v) = get("SGW_SHOT_TAILSCALE") {
                let (n, a) = v.split_once(',').unwrap_or((v.as_str(), "100.101.102.103"));
                l.tailscale = Some(iq_sgwplay::tailscale::SelfInfo { host: n.into(), dns: String::new(), addr: a.into() });
                l.addresses = vec![("192.168.1.20".into(), "local network".into()), (a.into(), "Tailscale".into())];
            }
            if let Some(a) = get("SGW_SHOT_ADDRESS") {
                l.set_address(&a);
            }
            if get("SGW_SHOT_FOUND").is_some() {
                let now = Instant::now();
                let g = |addr: &str, name: &str, free: i64, locked: bool| iq_sgwplay::browser::FoundGame { address: addr.into(), port: l.rules.port, game: l.rules.game.clone(), name: name.into(), title: l.rules.title.clone(), joined: Some(1), free: Some(free), seen: now, colours: vec![], release: None, locked };
                l.set_found(vec![g("192.168.1.20", "Dana", 2, true), g("192.168.1.31", "Gus", 1, false)]);
                l.pick_found(0);
            }
        });
        if let (Some(n), Some(m), Some("join")) = (get("SGW_SHOT_NAME"), self.menu(), mode.as_deref()) {
            m.set_lobby_join_name(n.as_str().into());
        }
        if let (Some(p), Some(m)) = (pw, self.menu()) {
            if mode.as_deref() == Some("join") { m.set_lobby_join_password(p.as_str().into()) } else { m.set_lobby_password(p.as_str().into()) }
        }
        if let (Some(m), Some(a)) = (self.menu(), get("SGW_SHOT_ADDRESS")) {
            m.set_lobby_address(a.as_str().into());
        }
        if let (Some(m), Some(a)) = (self.menu(), self.0.borrow_mut().model.as_mut().and_then(|l| l.take_address_fill())) {
            m.set_lobby_address(a.as_str().into());
        }
    }

    pub fn help_toggle(&self) {
        self.help_toggle_with(false);
    }

    fn help_toggle_with(&self, pad: bool) {
        let Some(m) = self.menu() else { return };
        let mut g = self.0.borrow_mut();
        crate::help::toggle(&mut g.help, &m, pad);
    }

    pub fn help_key(&self, text: &str, shift: bool, ctrl: bool) -> bool {
        let Some(m) = self.menu() else { return false };
        let mut g = self.0.borrow_mut();
        crate::help::key(&mut g.help, &m, text, shift, ctrl)
    }

    pub fn help_click(&self, c: iq_help::Click) {
        let Some(m) = self.menu() else { return };
        let mut g = self.0.borrow_mut();
        if g.help.click(c) == iq_help::Outcome::Close {
            g.help.close();
        }
        crate::help::show(&g.help, &m);
    }

    pub fn help_view(&self) -> Option<iq_help::View> {
        let g = self.0.borrow();
        g.help.open.then(|| g.help.view())
    }

    pub fn help_context(&self) -> String {
        self.0.borrow().help.context_id().to_string()
    }

    fn with_model(&self, f: impl FnOnce(&mut LobbyModel)) {
        if let Some(l) = self.0.borrow_mut().model.as_mut() {
            f(l);
        }
        self.show();
    }

    fn menu_pad(&self, presses: &[iq_sgwplay::pads::PadEvent], now: Instant) {
        let Some(m) = self.menu() else { return };
        let mut d = self.0.borrow_mut().pad.take();
        if d.is_none() && !presses.is_empty() {
            d = Some(iq_pad::screen::Dispatcher::new_pointing(0, true, 0x1d6fb8, "", iq_pad::buttons::DEFAULT));
        }
        let Some(mut d) = d else { return };
        if presses.iter().any(|e| !e.repeat) && m.get_keys_last() {
            m.set_keys_last(false);
        }
        let mut g = crate::weekpad::WeekPad { menu: &m };
        let use_ = d.buttons.use_;
        let card = d.buttons.card;
        for e in presses {
            if self.0.borrow().help.open {
                if !e.repeat || e.button().is_some_and(|b| b.dir().is_some()) {
                    let mut g = self.0.borrow_mut();
                    crate::help::pad(&mut g.help, &m, &e.name);
                }
                continue;
            }
            if e.button() == Some(card) && !e.repeat {
                self.help_toggle_with(true);
                continue;
            }
            if e.button() == Some(use_) && self.choice_guarded(now) {
                continue;
            }
            d.press(&mut g, e, now);
        }
        d.tick(&mut g, now);
        if any_gamepad(&self.0.borrow().kinds) {
            let hint = if d.grid_open() { d.hint(&g) } else { PAD_HINT.to_string() };
            if m.get_pad_hint() != hint.as_str() {
                m.set_pad_hint(hint.into());
            }
        }
        let rings = if m.get_lobby_open() && !d.grid_open() { vec![] } else { iq_ui::pad::ring_views(&d.dialog_rings(&g)) };
        let rows: Vec<PadRing> = rings
            .iter()
            .map(|r| PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label.clone(), kind: r.kind })
            .collect();
        if m.get_pad_rings().row_count() != rows.len() || !presses.is_empty() {
            m.set_pad_rings(slint::ModelRc::new(slint::VecModel::from(rows)));
        }
        self.0.borrow_mut().pad = Some(d);
    }

    pub fn pump(&self) {
        self.pump_at(Instant::now());
    }

    pub fn pump_at(&self, now: Instant) {
        self.exit_all_pump(now);
        let mut changed = false;
        let mut outcomes = vec![];
        let mut menu_presses = vec![];
        let mut hint_changed = false;
        {
            let mut g = self.0.borrow_mut();
            let Inner { week, model, browser, pads, pad_list, kinds, pad, game_was_running, .. } = &mut *g;
            let controllers = model.as_ref().is_some_and(|l| l.rules.controllers);
            let infos = seat_devices(pads.as_mut(), controllers, kinds);
            if infos != *pad_list {
                *pad_list = infos.clone();
                hint_changed = true;
                if let Some(l) = model.as_mut() {
                    l.set_pads(infos);
                }
                changed = true;
            }
            if let (Some(b), Some(l)) = (browser.as_mut(), model.as_mut()) {
                if b.poll(now) {
                    l.set_found(b.games());
                    changed = true;
                }
            }
            let running = week.any_running();
            let muted = running || *game_was_running;
            *game_was_running = running;
            let polled = pads.poll(now);
            if muted {
                if let Some(d) = pad.as_mut() {
                    d.grid = None;
                }
            }
            for e in polled.into_iter().filter(|_| !muted) {
                if kinds.get(&e.pad).is_some_and(|k| !k.is_pad()) {
                    if let Some(l) = model.as_mut() {
                        outcomes.push(l.controller_pressed(&e.pad, &e.name, e.repeat));
                        changed = true;
                    }
                    continue;
                }
                let grid_open = pad.as_ref().is_some_and(|d| d.grid_open());
                if model.is_some() && (grid_open || e.name == "rs" || e.stick().is_some()) {
                    menu_presses.push(e);
                } else if let Some(l) = model.as_mut() {
                    outcomes.push(l.pad_pressed(&e.pad, &e.name, e.repeat));
                    changed = true;
                } else {
                    menu_presses.push(e);
                }
            }
        }
        self.menu_pad(&menu_presses, now);
        if hint_changed {
            if let Some(m) = self.menu() {
                let any = any_gamepad(&self.0.borrow().kinds);
                m.set_pad_hint(if any { PAD_HINT.into() } else { "".into() });
            }
        }
        for o in outcomes {
            match o {
                Outcome::Accept => {
                    let plan = self.0.borrow().model.as_ref().and_then(|l| l.accepted.clone());
                    if let Some(p) = plan {
                        self.launch(&p);
                        return;
                    }
                }
                Outcome::Cancel => {
                    self.close();
                    return;
                }
                Outcome::None => {}
            }
        }
        if changed {
            self.show();
        }
    }
}

pub fn flight_rows(found: &[(crate::spawn::FlightSim, PathBuf)]) -> (Vec<&'static str>, Vec<slint::SharedString>, usize) {
    use crate::spawn::{FLIGHT_SIMS, LATER};
    let mut ids: Vec<&'static str> = found.iter().filter(|(f, _)| f.available()).map(|(f, _)| f.id).collect();
    if ids.is_empty() {
        ids.push("bob");
    }
    let mut names: Vec<slint::SharedString> = ids.iter().filter_map(|id| crate::spawn::flight_sim(id)).map(|f| f.name.into()).collect();
    names.extend(FLIGHT_SIMS.iter().filter(|f| !f.available()).map(|f| format!("{}: {LATER}", f.name).into()));
    let n = ids.len();
    (ids, names, n)
}

pub fn about_text() -> String {
    format!(
        "Serious Games Week. {}.\n\nSeven games, one for each day of the week: Poker, Ultimate, Kramnik Chess, Go, Bridge, \
         Sim Racing and Flight Sim (Combat Flight Sim 1940). Today's game comes up first; any game can be played on any day.\n\nThis week menu is built in Rust; its window is built with Slint, used \
         under the Slint Royalty-free Desktop, Mobile, and Web Applications License 2.0.\n\nCombat Flight Sim 1940: street data (c) \
         OpenStreetMap contributors, ODbL 1.0 (https://www.openstreetmap.org/copyright). The game's street and road files \
         made from it (bobstr1.bin, bobpav1.bin) ship with the game in usr/share/bob/terrain, offered under the same licence; \
         the licence text and how the files were made are in LICENCES, ODbL-1.0.txt and FORMAT.md there.",
        iq_common::about::version_line(env!("CARGO_PKG_VERSION"))
    )
}

pub fn choice_index(b: iq_llm::Backend) -> i32 {
    iq_llm::Backend::ALL.iter().position(|x| *x == b).unwrap_or(0) as i32
}

pub fn key_status() -> String {
    let cfg = iq_llm::Config::load();
    let has = cfg.online_key().is_some_and(|k| !k.trim().is_empty());
    if has {
        return "Online model: a key is saved on this PC. It is not checked until a game first asks the online model; a game says so if the key is refused.".into();
    }
    let file = cfg.key_dir.as_ref().map(|d| d.join(iq_llm::config::KEY_FILE)).map(|f| {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        match home.as_ref().and_then(|h| f.strip_prefix(h).ok()) {
            Some(rest) => format!("~/{}", rest.display()),
            None => f.display().to_string(),
        }
    });
    match file {
        Some(f) => format!("Online model: no key: put the key in {f} (one line). Until then, choose Local."),
        None => "Online model: no key (no home folder to keep it in). Choose Local.".into(),
    }
}

fn launcher_sync(menu: &Menu) {
    let shown = crate::desktop::shown();
    menu.set_launcher_shown(shown);
    let line = crate::desktop::status_line();
    menu.set_launcher_on(shown && crate::desktop::enabled());
    menu.set_launcher_status(line.clone().unwrap_or_default().into());
    let mut about = about_text();
    if let Some(l) = line {
        about += &format!("\n\n{l} (the switch is in Global settings).");
    }
    menu.set_about_text(about.into());
}

fn set_week_range(menu: &Menu) {
    let d = week_dates();
    let r = week_range(d[0], d[6]);
    if menu.get_week_range() != r.as_str() {
        menu.set_week_range(r.into());
    }
}

pub fn build_menu(week: Week) -> (Menu, slint::Timer) {
    let (m, t, _) = build_menu_with(week, Box::new(iq_sgwplay::pads::GilrsPads::new().with_right_stick().with_non_pads()), true);
    (m, t)
}

fn keep_logical(w: &slint::Window, logical: slint::LogicalSize) {
    let f = w.scale_factor();
    w.set_size(slint::PhysicalSize::new((logical.width * f).round() as u32, (logical.height * f).round() as u32));
}

pub fn build_menu_with(week: Week, pads: Box<dyn PadSource>, lan: bool) -> (Menu, slint::Timer, Ctl) {
    let menu = Menu::new().expect("window");
    let mut week = week;
    menu.set_days(marks(&mut week));
    set_week_range(&menu);
    menu.set_about_text(about_text().into());
    launcher_sync(&menu);
    menu.set_old_data(crate::datapack::old_data_line().into());
    {
        let mw = menu.as_weak();
        menu.on_old_data_delete(move || {
            let Some(m) = mw.upgrade() else { return };
            let r = crate::datapack::delete_old();
            m.set_old_data(crate::datapack::old_data_line().into());
            m.set_status(r.into());
        });
    }
    {
        let mw = menu.as_weak();
        menu.on_launcher_set(move |on| {
            let Some(m) = mw.upgrade() else { return };
            let r = crate::desktop::set(on);
            launcher_sync(&m);
            if let Err(e) = r {
                m.set_status(format!("The applications menu entry: {e}").into());
            }
        });
    }
    menu.set_analysis_choice(choice_index(iq_llm::Config::saved_backend()));
    {
        let mw = menu.as_weak();
        menu.on_analysis_set(move |i| {
            let next = iq_llm::Backend::ALL.get(i as usize).copied().unwrap_or(iq_llm::Backend::Online);
            let Some(m) = mw.upgrade() else { return };
            match iq_llm::Config::save_backend(next) {
                Ok(()) => {
                    m.set_analysis_choice(choice_index(next));
                    m.set_status(format!("Analysis model: {}. Games started from now on use it.", next.label()).into());
                }
                Err(e) => m.set_status(format!("The analysis model could not be saved: {e}").into()),
            }
        });
    }
    crate::ht_box::wire(&menu);
    {
        let mw = menu.as_weak();
        menu.on_gs_opened(move || {
            let Some(m) = mw.upgrade() else { return };
            m.set_analysis_choice(choice_index(iq_llm::Config::saved_backend()));
            m.set_gs_key_status(key_status().into());
            launcher_sync(&m);
            m.set_old_data(crate::datapack::old_data_line().into());
            if m.get_gs_tab() == crate::ht_box::HT_TAB {
                m.invoke_ht_opened();
            }
        });
    }
    menu.set_selected(default_selection(today_index()));
    {
        let before: Rc<std::cell::Cell<Option<slint::LogicalSize>>> = Rc::new(std::cell::Cell::new(None));
        let mw = menu.as_weak();
        menu.on_about_shown(move |open| {
            let Some(m) = mw.upgrade() else { return };
            let w = m.window();
            if open {
                let cur = w.size().to_logical(w.scale_factor());
                before.set(Some(cur));
                w.set_size(slint::LogicalSize::new(cur.width.max(LOBBY_SIZE.0), cur.height.max(LOBBY_SIZE.1)));
            } else if let Some(s) = before.take() {
                w.set_size(s);
            }
        });
    }
    {
        let tz = Rc::new(RefCell::new(iq_ui::textzoom::TextZoom::load("week", (1.0, 1.0))));
        tz.borrow_mut().max = 1.6;
        let mw = menu.as_weak();
        let z = tz.clone();
        menu.on_text_size(move |d| {
            let Some(m) = mw.upgrade() else { return };
            let w = m.window();
            let logical = w.size().to_logical(w.scale_factor());
            if d == 0 {
                z.borrow_mut().reset(w);
            } else {
                z.borrow_mut().step(d, w);
            }
            keep_logical(w, logical);
        });
        let wm = Rc::new(RefCell::new(iq_ui::winmode::WinMode::load("week")));
        let (mw, m2) = (menu.as_weak(), wm.clone());
        menu.on_toggle_full_screen(move || {
            let Some(m) = mw.upgrade() else { return };
            let on = m2.borrow_mut().toggle(m.window());
            m.set_full_on(on);
            m.set_status(m2.borrow().note().into());
        });
        let (mw, m2, z2) = (menu.as_weak(), wm.clone(), tz.clone());
        menu.window().on_close_requested(move || {
            if let Some(m) = mw.upgrade() {
                let (s, z) = (m.window().size(), z2.borrow().zoom.max(0.5));
                m2.borrow_mut().remember_size((s.width as f32 / z).round() as u32, (s.height as f32 / z).round() as u32);
            }
            slint::CloseRequestResponse::HideWindow
        });
        let mw = menu.as_weak();
        slint::Timer::single_shot(std::time::Duration::from_millis(30), move || {
            if let Some(m) = mw.upgrade() {
                let w = m.window();
                let mut wm = wm.borrow_mut();
                wm.start(w);
                m.set_full_on(wm.is_full);
                let logical = w.size().to_logical(w.scale_factor());
                tz.borrow_mut().apply(w);
                keep_logical(w, logical);
            }
        });
    }
    let inner = Inner { week, day: None, model: None, browser: None, pads, pad_list: vec![], kinds: Default::default(), lan, small: None, flight_ids: vec![], pad: None, choice: None, game_was_running: false, help: iq_help::Help::new(crate::help::book()) };
    let ctl = Ctl(Rc::new(RefCell::new(inner)), menu.as_weak());
    let c = ctl.clone();
    menu.on_start(move |i| c.open(i as usize));
    let c = ctl.clone();
    menu.on_exit_all(move || c.exit_all());
    let c = ctl.clone();
    menu.on_help_toggle(move || c.help_toggle());
    let c = ctl.clone();
    menu.on_help_key(move |t, shift, ctrl| c.help_key(&t, shift, ctrl));
    let c = ctl.clone();
    crate::help::help_clicks(&menu, move |k| c.help_click(k));
    let c = ctl.clone();
    menu.set_release(iq_common::release::line().into());
    menu.on_flight_choose(move |k| c.choose_flight(k as usize));
    let c = ctl.clone();
    menu.on_choice_pick(move |k| c.choice_pick(k as usize));
    let c = ctl.clone();
    menu.on_choice_cancel(move || c.choice_cancel());
    let mw = menu.as_weak();
    menu.on_flight_cancel(move || {
        if let Some(m) = mw.upgrade() {
            m.set_flight_open(false);
        }
    });
    let c = ctl.clone();
    menu.on_lobby_mode(move |i| c.with_model(|l| l.set_mode(i as usize)));
    let c = ctl.clone();
    menu.on_lobby_who(move |r, d| c.with_model(|l| l.step_who(r as usize, d as i64)));
    let c = ctl.clone();
    menu.on_lobby_sound(move |r, d| c.with_model(|l| l.step_sound(r as usize, d as i64)));
    let c = ctl.clone();
    menu.on_lobby_layout(move |d| c.with_model(|l| l.step_layout(d as i64)));
    let c = ctl.clone();
    menu.on_lobby_table(move |d| c.with_model(|l| l.step_table(d as i64)));
    let c = ctl.clone();
    menu.on_lobby_name(move |r, t| c.with_model(|l| l.set_name(r as usize, &t)));
    let c = ctl.clone();
    menu.on_lobby_extra(move |r, d| c.with_model(|l| l.step_extra(r as usize, d as i64)));
    let c = ctl.clone();
    menu.on_lobby_found(move |i| c.with_model(|l| l.pick_found(i as usize)));
    let c = ctl.clone();
    menu.on_lobby_fields(move || {
        c.pull_fields();
        c.show();
    });
    let c = ctl.clone();
    menu.on_lobby_colour(move |r, k| c.with_model(|l| l.set_colour(r as usize, k as usize)));
    let c = ctl.clone();
    menu.on_lobby_extra_colour(move |r, k| c.with_model(|l| l.set_extra_colour(r as usize, k as usize)));
    let c = ctl.clone();
    menu.on_lobby_join_colour(move |k| c.with_model(|l| l.set_join_colour(k as usize)));
    let c = ctl.clone();
    menu.on_lobby_extra_name(move |r, t| c.with_model(|l| l.set_extra_name(r as usize, &t)));
    let c = ctl.clone();
    menu.on_lobby_board_pick(move |i| c.with_model(|l| { l.board_click(i.max(0) as usize); }));
    let c = ctl.clone();
    menu.on_lobby_setup_act(move |a, r, v, t| c.with_model(|l| { iq_ui::lobby_setup_act(l, &a, r, v, &t); }));
    let c = ctl.clone();
    menu.on_lobby_ok(move || c.ok());
    let c = ctl.clone();
    menu.on_lobby_cancel(move || c.close());
    let c = ctl.clone();
    menu.on_lobby_just_play(move || c.just_play());
    let timer = slint::Timer::default();
    let (c, mut n) = (ctl.clone(), 0u32);
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(50), move || {
        c.pump();
        n += 1;
        if n % 20 == 0 {
            c.refresh_days();
        }
        if n % 30 == 0 {
            if let Some(m) = c.menu() {
                crate::ht_box::redetect(&m);
            }
        }
    });
    (menu, timer, ctl)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sgw_week_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn day_table() {
        let codes: Vec<_> = WEEK.iter().map(|d| d.code).collect();
        assert_eq!(codes, ["MON", "TUE", "WED", "THU", "FRI", "SAT", "SUN"]);
        assert_eq!(WEEK[1].game, "Ultimate");
        assert_eq!(WEEK[2].game, "Kramnik Chess");
        assert_eq!((WEEK[0].game, WEEK[3].game, WEEK[4].game, WEEK[5].game), ("Poker", "Go", "Bridge", "Sim Racing"));
        assert_eq!((default_selection(2), default_selection(5), default_selection(6)), (2, 5, 6));
        assert_eq!((WEEK[6].game, WEEK[6].title(), WEEK[6].launch), ("Flight Sim", "Combat Flight Sim 1940", Launch::Sub("flight")));
        assert_eq!(WEEK[2].title(), "Kramnik Chess");
        assert!(!FLIGHT_CHOOSER);
        assert!(!about_text().contains("later version") && !about_text().contains("1950") && about_text().contains("Combat Flight Sim 1940"));
        assert_eq!(day_index("wed"), Some(2));
        assert_eq!(day_index("XYZ"), None);
        assert_eq!(WEEK[2].launch, Launch::Sub("chess"));
        assert_eq!(WEEK[4].launch, Launch::Sub("bridge"));
        assert_eq!(WEEK[1].launch, Launch::Rust("ultimate"));
        assert_eq!(WEEK[5].launch, Launch::Rust("racing"));
    }

    #[test]
    fn calendar_week() {
        assert_eq!(week_range((7, 12, 2026), (13, 12, 2026)), "7 \u{2013} 13 December 2026");
        assert_eq!(week_range((30, 11, 2026), (6, 12, 2026)), "30 November \u{2013} 6 December 2026");
        assert_eq!(week_range((29, 12, 2025), (4, 1, 2026)), "29 December 2025 \u{2013} 4 January 2026");
        let d = week_dates();
        for w in d.windows(2) {
            let (a, b) = (w[0], w[1]);
            assert!(b.0 == a.0 + 1 || (b.0 == 1 && a.0 >= 28), "consecutive days: {d:?}");
        }
        let art: Vec<_> = WEEK.iter().map(art_of).collect();
        assert_eq!(art, ["poker", "ultimate", "chess", "go", "bridge", "racing", "flight"]);
    }

    #[test]
    fn root_resolution() {
        let t = tmp("root");
        let suite = t.join("suite");
        fs::create_dir_all(suite.join("bin")).unwrap();
        fs::write(suite.join("bin/sgw-day"), "#!/bin/sh\n").unwrap();
        let exe = suite.join("rust/target/debug/sgw");
        assert_eq!(sgw_root(Some("/x/y"), Some(&exe), None), Some(PathBuf::from("/x/y")));
        assert_eq!(sgw_root(None, Some(&exe), None), Some(suite.clone()));
        assert_eq!(sgw_root(Some(""), Some(&exe), None), Some(suite.clone()));
        let other = t.join("elsewhere/sgw");
        assert_eq!(sgw_root(None, Some(&t.join("nowhere/sgw")), Some(t.join("elsewhere").to_str().unwrap())), None);
        fs::create_dir_all(other.join("bin")).unwrap();
        fs::write(other.join("bin/sgw-day"), "").unwrap();
        assert_eq!(sgw_root(None, Some(&t.join("nowhere/sgw")), Some(t.join("elsewhere").to_str().unwrap())), Some(other));
        let _ = fs::remove_dir_all(&t);
    }

    #[test]
    fn launch_plans() {
        fn plan_launch_local(i: usize, exe: &Path, root: Option<&Path>, radeon: bool, rusticl_set: bool) -> Result<LaunchCmd, String> {
            plan_launch_in(i, exe, root, radeon, rusticl_set, false)
        }
        let t = tmp("plan");
        fs::create_dir_all(t.join("bin")).unwrap();
        fs::write(t.join("bin/sgw-day"), "").unwrap();
        let exe = PathBuf::from("/opt/fake/sgw");
        let c = plan_launch_local(2, &exe, Some(&t), false, false).unwrap();
        assert_eq!((c.program.as_path(), c.args.as_slice()), (exe.as_path(), &["chess".to_string()][..]));
        assert!(c.env.contains(&("SGW_ROOT".into(), t.to_string_lossy().into_owned())));
        let c = plan_launch_local(1, &exe, Some(&t), false, false).unwrap();
        assert_eq!(c.program, t.join("bin/sgw-day"));
        assert_eq!(c.args, ["TUE"]);
        let go = plan_launch_local(3, &exe, Some(&t), true, false).unwrap();
        assert!(go.env.contains(&("RUSTICL_ENABLE".into(), "radeonsi".into())));
        assert!(!plan_launch_local(3, &exe, Some(&t), true, true).unwrap().env.iter().any(|(k, _)| k == "RUSTICL_ENABLE"));
        assert!(!plan_launch_local(2, &exe, Some(&t), true, false).unwrap().env.iter().any(|(k, _)| k == "RUSTICL_ENABLE"));
        let bin = t.join("bin2");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("vancouver-ultimate"), "#!/bin/sh\n").unwrap();
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(bin.join("vancouver-ultimate"), fs::Permissions::from_mode(0o755)).unwrap();
        }
        let u = plan_launch_local(1, &bin.join("sgw"), Some(&t), false, false).unwrap();
        assert_eq!((u.program.clone(), u.args.clone()), (bin.join("sgw"), vec!["ultimate".to_string()]));
        let e = plan_launch_local(5, &exe, Some(&t.join("none")), false, false).unwrap_err();
        assert!(e.contains("Sim Racing") && e.contains("SGW_ROOT"), "{e}");
        assert!(plan_launch_local(5, &exe, None, false, false).is_err());
        let b = plan_launch_local(4, &exe, None, false, false).unwrap();
        assert_eq!(b.program, exe);
        assert_eq!(b.args, ["bridge"]);
        let _ = fs::remove_dir_all(&t);
    }
}
