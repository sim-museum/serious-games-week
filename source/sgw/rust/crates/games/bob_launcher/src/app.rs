// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use iq_pad::dev::PadSource;
use iq_pad::screen::Dispatcher;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::model::{translate, Cmd, GameEnd, KeyAct, Launch, Screen, State};
use crate::padlayer;
use crate::room;

slint::include_modules!();

pub const MIN_LAYOUT: (f32, f32) = (760.0, 520.0);

pub const CARD_GAME_LINES: &str = bob_screens::help::LAUNCHER_CARD;

pub struct App {
    pub st: State,
    pub d: Dispatcher,
    pub zoom: iq_ui::textzoom::TextZoom,
    pub win_mode: iq_ui::winmode::WinMode,
    pub source: Box<dyn PadSource>,
    pub pad_on: bool,
    pub follow: iq_pad::hints::Follow,
    pub outcome: Option<Cmd>,
    pub cfg: GameCfg,
    pub game: Option<Game>,
    pub exit: Option<i32>,
    pub beacon: Option<iq_sgwplay::beacon::Beacon>,
    pub room: Option<iq_lobby::Room>,
    pub room_add: iq_lobby::AddHere,
    pub room_shut: bool,
    pub room_end: Option<String>,
    pub room_ear: Option<std::net::UdpSocket>,
    pub beacon_settings: Arc<Mutex<Vec<String>>>,
    pub hidden: bool,
    pub room_password: Option<String>,
    pub room_host_net: Option<crate::roomnet::RoomHost>,
    pub room_guest_net: Option<crate::roomnet::RoomGuest>,
    pub room_cal: bool,
    pub aids_net: Option<crate::aids::AidsNet>,
    pub room_pilots: Vec<(String, String)>,
    last_size: (i32, i32),
    pub help: iq_help::Help,
}

#[derive(Clone)]
pub struct GameCfg {
    pub launcher: Option<PathBuf>,
    pub args: Vec<String>,
    pub plan: Option<iq_sgwplay::seats::Plan>,
    pub guest: bool,
    pub screens: bool,
    pub join_wait: Duration,
    pub join_patience: Duration,
    pub room_side: Arc<Mutex<Option<u8>>>,
}

impl Default for GameCfg {
    fn default() -> GameCfg {
        GameCfg { launcher: None, args: vec![], plan: None, guest: false, screens: false, join_wait: Duration::from_millis(2500), join_patience: Duration::ZERO, room_side: Arc::default() }
    }
}

pub struct Game {
    rx: Receiver<GameEnd>,
    pub watch: Arc<bob::Watch>,
    pub waiting: Arc<AtomicBool>,
    pub join: Arc<crate::joinwait::Shared>,
}

impl App {
    pub fn new(mut st: State) -> App {
        if st.desktop.is_none() {
            st.desktop = iq_sgwplay::screens::monitors().first().filter(|m| m.w > 0 && m.h > 0).map(|m| (m.w as u32, m.h as u32));
        }
        App {
            st,
            d: padlayer::new_dispatcher(),
            zoom: iq_ui::textzoom::TextZoom::load("bob", MIN_LAYOUT),
            win_mode: iq_ui::winmode::WinMode::load("bob"),
            source: Box::new(iq_pad::dev::InjectedPads::new()),
            pad_on: false,
            follow: iq_pad::hints::Follow::last_used(iq_pad::InputKind::KeyboardMouse),
            outcome: None,
            cfg: GameCfg::default(),
            game: None,
            exit: None,
            beacon: None,
            room: None,
            room_add: iq_lobby::AddHere { screens: iq_sgwplay::local::monitor_names(), screen_at: usize::from(iq_sgwplay::local::monitor_names().len() > 1), any_time: true, ..Default::default() },
            room_shut: false,
            room_end: None,
            room_ear: None,
            beacon_settings: Arc::default(),
            hidden: false,
            room_password: None,
            room_host_net: None,
            room_guest_net: None,
            room_cal: false,
            aids_net: None,
            room_pilots: vec![],
            last_size: (0, 0),
            help: iq_help::Help::new(iq_help::Book::parse(bob_screens::help::BOOK).expect("help/bob.md")),
        }
    }
}

fn size_of(win: &LauncherWindow) -> (i32, i32) {
    let s = win.window().size().to_logical(win.window().scale_factor());
    (s.width as i32, s.height as i32)
}

fn keys_hint(a: &mut App, size: (i32, i32)) -> String {
    let pad = padlayer::hint(&mut a.st, &a.d, size);
    if a.d.grid.is_some() {
        return pad;
    }
    let on_pad = a.pad_on && a.kind().is_pad();
    if let Some(r) = a.room.as_ref().filter(|_| !a.room_cal) {
        return room_keys_line(r, on_pad);
    }
    if !on_pad {
        return keys_line(&a.st, None);
    }
    if pad.is_empty() { PAD_KEYS.into() } else { format!("{pad}    {PAD_KEYS}") }
}

pub const PAD_KEYS: &str = "D-pad  choose / change    A  use    B  back    Y  next screen    Start  menu    Back  help";

impl App {
    pub fn kind(&self) -> iq_pad::InputKind {
        self.follow.kind()
    }
}

fn room_keys_line(r: &iq_lobby::Room, pad: bool) -> String {
    use iq_pad::hints::{Ctl, act};
    let kind = iq_pad::InputKind::of_pad(pad);
    let rows: Vec<(Ctl, &str)> = if r.is_host {
        vec![(act::CONFIRM, "start the game"), (act::BACK, "back to the launcher"), (act::TEXT_SIZE, "text size")]
    } else {
        vec![(act::BACK, if r.connected || r.target.is_none() { "leave the waiting room" } else { "stop waiting" }), (act::TEXT_SIZE, "text size")]
    };
    iq_pad::hints::legend_sep(kind, &rows, "  ", "      ")
}

fn keys_line(st: &State, room: Option<&iq_lobby::Room>) -> String {
    if let Some(r) = room {
        return room_keys_line(r, false);
    }
    if st.editing.is_some() {
        "Type the name      Enter  done      Backspace  delete".into()
    } else if st.screen == Screen::Running {
        "Enter or S  stop the game      F1  keys      Ctrl +/-  text size".into()
    } else if st.guest {
        "Enter  use      F1  controls      Ctrl + / -  text size".into()
    } else {
        if st.bottom().is_some() {
            "Up/Down  choose, then the button    Left/Right  change    Enter  use    Alt+letter  screen    letter  use that row    Esc  back    F1  keys".into()
        } else {
            "Up/Down  choose    Left/Right  change    Enter  use    Alt+letter  screen    Esc  back    F1  keys    Ctrl +/-  text size".into()
        }
    }
}

pub fn game_hides_window(a: &App) -> bool {
    a.game.as_ref().is_some_and(|g| !g.waiting.load(Ordering::Relaxed))
}

fn sync_window(win: &LauncherWindow, a: &mut App) {
    let hide = game_hides_window(a);
    if hide != a.hidden {
        a.hidden = hide;
        if hide {
            eprintln!("bob_launcher: the game runs; the launcher window is hidden until it ends");
            let _ = win.hide();
        } else {
            let _ = win.show();
        }
    }
}

pub fn refresh(win: &LauncherWindow, a: &mut App) {
    let pad = a.pad_on && a.kind().is_pad();
    a.st.pad_hints = pad;
    if let Some(r) = a.room.as_mut() {
        room::player_words(r, pad);
    }
    sync_window(win, a);
    a.st.full_screen = a.win_mode.is_full;
    a.st.window_size = a.win_mode.size_text();
    let size = size_of(win);
    a.last_size = size;
    a.st.fit(padlayer::visible_rows(size.1));
    let (tab_marks, row_marks) = a.st.marks();
    let tabs: Vec<TabView> = a.st.tabs().iter().enumerate().map(|(i, _)| {
        let (pre, mn, post) = tab_marks.get(i).cloned().unwrap_or_default();
        TabView { pre: pre.into(), mn: mn.into(), post: post.into(), active: a.st.tab_index() == Some(i) }
    }).collect();
    let rows = a.st.rows();
    let end = (a.st.first + a.st.visible).min(rows.len());
    let first = a.st.first.min(end);
    let rows_total = rows.len();
    let cursor = match a.st.cur { crate::model::Cur::Row(i) => Some(i), _ => None };
    let views: Vec<RowView> = rows[first..end].iter().enumerate().map(|(k, r)| {
        let (pre, mn, post) = row_marks.get(first + k).cloned().unwrap_or_else(|| (r.label.clone(), String::new(), String::new()));
        RowView {
            pre: pre.into(), mn: mn.into(), post: post.into(), value: r.value.clone().into(),
            kind: match r.kind { crate::model::RowKind::Choice => 0, crate::model::RowKind::Text => 1, crate::model::RowKind::Action => 2 },
            selected: cursor == Some(first + k),
            chosen: r.chosen,
        }
    }).collect();
    win.set_heading(if a.st.screen == Screen::Running {
        format!("{} is running", bob::TITLE)
    } else if a.st.screen == Screen::Menu || a.st.screen == Screen::Seat { format!("{}: {}", bob::TITLE, a.st.screen.title()) } else { bob::TITLE.to_string() }.into());
    win.set_tabs(ModelRc::new(VecModel::from(tabs)));
    win.set_rows(ModelRc::new(VecModel::from(views)));
    win.set_first_row(first as i32);
    win.set_row_count(rows_total as i32);
    win.set_rows_shown(a.st.visible as i32);
    let bottom = a.st.bottom();
    let (bp, bm, bq) = match &bottom {
        Some(b) => row_marks.get(rows_total).cloned().unwrap_or_else(|| (b.label.to_string(), String::new(), String::new())),
        None => Default::default(),
    };
    win.set_bottom_visible(bottom.is_some());
    win.set_bottom_enabled(bottom.as_ref().is_some_and(|b| b.enabled));
    win.set_bottom_pre(bp.into());
    win.set_bottom_mn(bm.into());
    win.set_bottom_post(bq.into());
    let br = padlayer::button_rect(size.0, size.1);
    win.set_bottom_x(br.x as f32);
    win.set_bottom_y(br.y as f32);
    win.set_bottom_w(br.w as f32);
    win.set_bottom_h(br.h as f32);
    win.set_info(SharedString::from(a.st.info()));
    let hint = keys_hint(a, size);
    win.set_keys_hint(hint.into());
    a.help_sync();
    if a.help.open {
        help_push(win, &a.help.view());
    }
    win.set_card_open(a.st.card_open);
    win.set_card_text(iq_ui::padnav::card_grid(CARD_GAME_LINES).into());
    win.set_tabs_y(padlayer::TABS_Y as f32);
    win.set_tabs_h(padlayer::TABS_H as f32);
    win.set_rows_y(padlayer::ROWS_Y as f32);
    win.set_row_h(padlayer::ROW_H as f32);
    win.set_margin(padlayer::MARGIN as f32);
    padlayer::sync_focus(&a.st, &mut a.d);
    let rings = iq_ui::pad::ring_views(&padlayer::rings(&mut a.st, &a.d, size));
    let rows: Vec<PadRing> = rings.iter().map(|r| PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label.clone(), kind: r.kind }).collect();
    win.set_pad_rings(ModelRc::new(VecModel::from(rows)));
    let rv = room::view(a);
    if let Some(v) = rv.as_ref() {
        iq_lobby::push_room_plus!(win, DisplayLine, v);
    }
    win.set_room_aids_rule(if rv.is_some() { if a.st.aids_off { 2 } else { 1 } } else { 0 });
    if let Some(v) = rv.as_ref() {
        iq_lobby::push_room_add!(win, v);
    }
    iq_lobby::push_room!(win, RoomRow, rv);
}

fn run_game(cfg: &GameCfg, l: Launch, watch: &bob::Watch, waiting: &AtomicBool, join: &crate::joinwait::Shared) -> GameEnd {
    let plan = if l.plan { cfg.plan.clone() } else { None };
    let mut jw = crate::joinwait::JoinWait::new(join.started, cfg.join_patience);
    loop {
        let Some(msg) = plan.as_ref().filter(|_| !cfg.guest).and_then(|p| bob::join_check(p, cfg.join_wait)) else { break };
        let now = std::time::Instant::now();
        if join.heard.swap(false, Ordering::Relaxed) {
            jw.heard(now);
        }
        if watch.stopped() || jw.expired(now) {
            let msg = if watch.stopped() {
                room::LEFT.to_string()
            } else {
                let p = plan.as_ref().map(room::join_target_of);
                p.map_or(msg, |(h, port)| crate::joinwait::failure(&h, port, now.saturating_duration_since(join.started)))
            };
            eprintln!("bob_launcher: {msg}");
            waiting.store(false, Ordering::Relaxed);
            return GameEnd::Refused(msg);
        }
        if let Some(line) = jw.line(&msg) {
            eprintln!("bob_launcher: {line}");
        }
        let until = std::time::Instant::now() + jw.next_pause();
        while std::time::Instant::now() < until && !watch.stopped() {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    waiting.store(false, Ordering::Relaxed);
    let mut l = l;
    if let Some(side) = *cfg.room_side.lock().unwrap_or_else(|e| e.into_inner()) {
        l.env.retain(|(k, _)| k != "BOB_MP_SIDE");
        l.env.push(("BOB_MP_SIDE".into(), if side == 1 { "luftwaffe" } else { "raf" }.into()));
    }
    let (screens, extra) = if cfg.screens { start_all_screens(plan.as_ref()) } else { (vec![], vec![]) };
    let mut env = l.env;
    env.extend(extra);
    let code = bob::run_with_env_watch(cfg.launcher.clone(), &cfg.args, &env, plan.clone(), watch);
    let ran = !screens.is_empty();
    for s in screens {
        s.stop();
    }
    if let Some(why) = watch.password_refusal() {
        return GameEnd::Refused(why);
    }
    GameEnd::Ended { code, back: bob_screens::launch::back_to_launcher(code, ran, plan.as_ref()) }
}

pub fn host_beacon(a: &mut App) {
    let want = a.game.is_none() && !a.cfg.guest && a.st.plan_hosts();
    if !want {
        a.beacon = None;
        return;
    }
    if a.beacon.is_some() {
        return;
    }
    let name = a.cfg.plan.as_ref().map(|p| p.name.clone()).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| bob::TITLE.into());
    let settings = a.beacon_settings.clone();
    let locked = a.cfg.plan.as_ref().is_some_and(|p| !iq_sgwplay::joinauth::clean(&p.password).is_empty());
    let info: Box<dyn Fn() -> serde_json::Map<String, serde_json::Value> + Send> = Box::new(move || {
        let lines = settings.lock().map(|s| s.clone()).unwrap_or_default();
        serde_json::json!({"title": bob::TITLE, "joined": 0, "version": iq_common::release::version(), "settings": lines, "locked": locked}).as_object().cloned().unwrap_or_default()
    });
    let port = std::env::var("SGW_BEACON_PORT").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(iq_sgwplay::beacon::PORT);
    a.beacon = iq_sgwplay::beacon::Beacon::start(bob::GAME, &name, a.st.plan_port(), Some(info), iq_sgwplay::beacon::broadcast_addresses(&[]), port, Duration::from_secs(1)).ok();
}

pub fn start_game(a: &mut App, mut l: Launch) {
    if a.game.is_some() {
        return;
    }
    if !(l.plan && !a.st.mp_others_here().is_empty()) {
        if let Some(kv) = crate::controls::env_of(&a.st.store.dir) {
            l.env.push(kv);
        }
    }
    eprintln!("bob_launcher: starting {}", l.what);
    let what = l.what.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let watch = Arc::new(bob::Watch::default());
    let joins = l.plan && !a.cfg.guest && a.cfg.plan.as_ref().is_some_and(|p| p.mode == "join");
    let waiting = Arc::new(AtomicBool::new(joins));
    let join = Arc::new(crate::joinwait::Shared::new(std::time::Instant::now()));
    let (cfg, w, wt, jn) = (a.cfg.clone(), watch.clone(), waiting.clone(), join.clone());
    std::thread::spawn(move || {
        let _ = tx.send(run_game(&cfg, l, &w, &wt, &jn));
    });
    a.st.game_started(&what);
    a.game = Some(Game { rx, watch, waiting, join });
    start_aids(a);
    if joins {
        a.room_shut = false;
    }
}

fn start_aids(a: &mut App) {
    a.aids_net = None;
    let Some(p) = a.st.plan.clone().filter(|_| a.st.plan_is_multiplayer() && !a.cfg.guest) else { return };
    let get = |k: &str| std::env::var(k).ok();
    let sock = bob_screens::launch::socket_path(&get, std::process::id(), &std::env::temp_dir());
    let (file, strip) = (crate::aids::aids_file(&sock), crate::aids::strip_file(&sock));
    let host = a.st.plan_hosts();
    let port = (a.st.plan_port().clamp(1, 65534) + 1) as u16;
    let target = if host { None } else { let (h, pt) = crate::room::join_target_of(&p); format!("{h}:{}", pt + 1).parse::<std::net::SocketAddr>().ok().or_else(|| { use std::net::ToSocketAddrs; format!("{h}:{}", pt + 1).to_socket_addrs().ok().and_then(|mut i| i.next()) }) };
    let (name, colour) = crate::room::my_pilot(&p);
    match crate::aids::AidsNet::open(host, target, port, &name, &colour, file, strip, a.st.aids_off) {
        Ok(mut n) => {
            n.expect(&a.room_pilots);
            if a.st.mp_live_lab_on() {
                n.own = crate::aids::LIVE_LAB.into();
            }
            a.aids_net = Some(n);
        }
        Err(e) => eprintln!("bob_launcher: the aids between the launchers are off ({e})"),
    }
}

pub fn poll_game(win: &LauncherWindow, a: &mut App) -> bool {
    let Some(g) = &a.game else { return false };
    let end = match g.rx.try_recv() {
        Ok(e) => e,
        Err(TryRecvError::Empty) => return false,
        Err(TryRecvError::Disconnected) => GameEnd::Refused("The game stopped unexpectedly.".into()),
    };
    a.game = None;
    let aids_report = a.aids_net.take().map(|n| n.report_lines()).unwrap_or_default();
    if !aids_report.is_empty() {
        for l in &aids_report {
            eprintln!("bob_launcher: {l}");
        }
    }
    if let GameEnd::Refused(why) = &end {
        if iq_sgwplay::joinauth::is_password_refusal(why) {
            a.room_password = Some(why.clone());
            a.room_shut = false;
        } else if !a.cfg.guest && a.st.plan.as_ref().is_some_and(|p| p.mode == "join") && !a.room_shut {
            a.room_end = Some(why.clone());
        }
    }
    match a.st.game_ended(end) {
        Some(code) => {
            a.exit = Some(code);
            true
        }
        None => {
            if !aids_report.is_empty() {
                let short: Vec<String> = aids_report.iter().filter(|l| !l.contains(" had ") && !l.contains("did not tell")).cloned().collect();
                a.st.note = short.join("   ");
            }
            eprintln!("bob_launcher: the game ended; back to the launcher");
            let _ = win.show();
            refresh(win, a);
            false
        }
    }
}

fn after(win: &LauncherWindow, a: &mut App) -> bool {
    match a.st.cmd.take() {
        None => false,
        Some(Cmd::Zoom(d)) => {
            match d {
                0 => { a.zoom.reset(win.window()); }
                d => { a.zoom.step(d, win.window()); }
            }
            if !a.zoom.note.is_empty() {
                a.st.note = a.zoom.note.clone();
            }
            false
        }
        Some(Cmd::FullScreen) => {
            a.win_mode.toggle(win.window());
            a.st.note = a.win_mode.note().into();
            false
        }
        Some(Cmd::WindowSize(d)) => {
            a.win_mode.step_size(d, win.window());
            a.st.note = format!("Launcher window size: {} (kept for the next start).", a.win_mode.size_text());
            false
        }
        Some(Cmd::Start(l)) => {
            start_game(a, l);
            false
        }
        Some(Cmd::Stop) => {
            if a.st.stop_asked() {
                if let Some(g) = &a.game {
                    g.watch.stop();
                }
            }
            false
        }
        Some(Cmd::Spawn { .. }) if a.game.is_some() && a.st.aids_off && a.st.plan_is_multiplayer() => {
            a.st.note = "The host has turned aids off: the Replay Lab opens after the game.".into();
            false
        }
        Some(Cmd::Spawn { program, args, env }) => {
            a.st.note = match crate::labwin::spawn(&*a.st.get, &program, &args, &env) {
                Ok(_) => "Opened in the Replay Lab.".into(),
                Err(e) => format!("Cannot start {}: {e}", program.display()),
            };
            false
        }
        Some(c) => {
            a.outcome = Some(c);
            true
        }
    }
}

fn finish(win: &LauncherWindow, a: &mut App) {
    if after(win, a) {
        let _ = slint::quit_event_loop();
    }
    refresh(win, a);
}

fn presses(win: &LauncherWindow, a: &mut App, names: Vec<(String, bool)>) {
    pad_events(win, a, names.into_iter().map(|(name, repeat)| iq_pad::dev::PadEvent { pad: String::new(), name, repeat }).collect());
}

pub fn pad_events(win: &LauncherWindow, a: &mut App, events: Vec<iq_pad::dev::PadEvent>) {
    let size = size_of(win);
    if game_hides_window(a) {
        finish(win, a);
        return;
    }
    a.pad_on |= !events.is_empty();
    if !events.is_empty() {
        a.follow.used(iq_pad::InputKind::Pad, Instant::now());
    }
    if a.help.open {
        for e in events.iter().filter(|e| !e.repeat || matches!(e.name.as_str(), "up" | "down" | "left" | "right")) {
            a.help_pad(&e.name);
        }
        finish(win, a);
        return;
    }
    if a.room.is_some() && !a.room_cal {
        for e in events.iter().filter(|e| !e.repeat) {
            if e.name == "back" {
                a.st.card_open = true;
            } else {
                room::press(a, &e.name);
            }
        }
        finish(win, a);
        return;
    }
    padlayer::run_events(&mut a.st, &mut a.d, size, events, Instant::now());
    finish(win, a);
}

pub fn wire(win: &LauncherWindow, app: &Rc<RefCell<App>>) {
    let (w, s) = (win.as_weak(), app.clone());
    win.on_key(move |text, ctrl, alt, shift| {
        let (Some(win), mut a) = (w.upgrade(), s.borrow_mut()) else { return false };
        let a = &mut *a;
        if a.follow.used(iq_pad::InputKind::KeyboardMouse, Instant::now()) {
            refresh(&win, a);
        }
        if a.win_mode.key(text.as_str(), ctrl, alt, win.window()) {
            a.st.note = a.win_mode.note().into();
            refresh(&win, a);
            return true;
        }
        if a.help_key(text.as_str(), ctrl, shift) {
            refresh(&win, a);
            return true;
        }
        if a.room.is_some() && !a.room_cal {
            match translate(text.as_str(), ctrl, alt, false) {
                KeyAct::Press(n) => {
                    room::press(a, n);
                }
                KeyAct::Zoom(d) => a.st.cmd = Some(Cmd::Zoom(d)),
                KeyAct::Card => a.st.card_open = true,
                _ => return false,
            }
            finish(&win, a);
            return true;
        }
        let used = match translate(text.as_str(), ctrl, alt, a.st.editing.is_some()) {
            KeyAct::Press(n) => {
                presses(&win, a, vec![(n.to_string(), false)]);
                return true;
            }
            KeyAct::Letter(c) => a.st.letter(c),
            KeyAct::Alt(c) => a.st.alt_letter(c),
            KeyAct::Zoom(d) => {
                a.st.cmd = Some(Cmd::Zoom(d));
                true
            }
            KeyAct::Char(c) => {
                a.st.type_char(c);
                true
            }
            KeyAct::Backspace => {
                a.st.backspace();
                true
            }
            KeyAct::Card => {
                a.st.card_open = true;
                true
            }
            KeyAct::Ignore => false,
        };
        if used {
            finish(&win, a);
        }
        used
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_row_clicked(move |slot| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        let a = &mut *a;
        let i = a.st.first + slot as usize;
        if let Some(r) = a.st.rows().get(i).map(|r| r.id.clone()) {
            a.st.use_point(&format!("row:{r}"));
        }
        finish(&win, a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_row_adjust(move |slot, d| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        let a = &mut *a;
        let i = a.st.first + slot as usize;
        if let Some(r) = a.st.rows().get(i).map(|r| r.id.clone()) {
            a.st.use_point(&format!("{}:{r}", if d < 0 { "dec" } else { "inc" }));
        }
        finish(&win, a);
    });
    let (wb, sb) = (win.as_weak(), app.clone());
    win.on_bottom_clicked(move || {
        let Some(win) = wb.upgrade() else { return };
        let mut a = sb.borrow_mut();
        let a = &mut *a;
        if let Some(b) = a.st.bottom() {
            a.st.use_point(&format!("btn:{}", b.id));
        }
        finish(&win, a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_tab_clicked(move |i| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        a.st.use_point(&format!("tab:{i}"));
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_wheel(move |dy| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        if a.st.card_open || a.st.editing.is_some() {
            return;
        }
        if a.st.wheel(dy) {
            refresh(&win, &mut a);
        }
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_room_start(move || {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        room::start(&mut a);
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_room_aids_toggled(move |off| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        if a.room.as_ref().is_some_and(|r| r.is_host && !r.started()) {
            a.st.aids_off = off;
        }
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_room_seat(move |i| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        room::seat_clicked(&mut a, i.max(0) as usize);
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_room_add_toggle(move || {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        room::add_toggle(&mut a);
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_room_add_step(move |which, d| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        room::add_step(&mut a, which, d);
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_room_add_name_edited(move |t| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        room::add_name(&mut a, t.as_str());
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_room_add_confirm(move || {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        room::add_confirm(&mut a);
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_room_password_retry(move |pw| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        room::password_retry(&mut a, pw.as_str());
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_room_task_step(move |d| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        room::step_task(&mut a, d);
        room::tick(&mut a);
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_room_calibrate(move || {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        room::calibrate(&mut a);
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_room_display(move |what, i, d| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        room::display(&mut a, what.as_str(), i, d);
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_room_leave(move || {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        room::back(&mut a);
        finish(&win, &mut a);
    });
    {
        let (w, s) = (win.as_weak(), app.clone());
        help_clicks(win, move |c| {
            let Some(win) = w.upgrade() else { return };
            let mut a = s.borrow_mut();
            a.help_click(c);
            refresh(&win, &mut a);
        });
    }
    let (w, s) = (win.as_weak(), app.clone());
    win.on_card_close(move || {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        a.st.card_open = false;
        refresh(&win, &mut a);
    });
}

fn shown_size(s: &str) -> Option<(u32, u32)> {
    let (a, b) = s.split_once('x')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

fn run_shot(path: &str) -> i32 {
    let (w, h) = std::env::var("BOB_LAUNCHER_SHOT_SIZE").ok().and_then(|s| shown_size(&s)).unwrap_or((1200, 800));
    let sw = crate::shot::install(w, h);
    let guest = std::env::var("BOB_LAUNCHER_SHOT_GUEST").is_ok_and(|v| v == "1");
    let st = State::new(Box::new(|k| std::env::var(k).ok()), guest, iq_sgwplay::seats::plan_from_env());
    let mut a = App::new(st);
    let win = LauncherWindow::new().expect("window");
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().expect("show");
    let shot_screen = std::env::var("BOB_LAUNCHER_SHOT_SCREEN").unwrap_or_default();
    if shot_screen == "controls" || shot_screen == "controls-wizard" {
        a.st.set_screen(Screen::Settings);
        let id = if shot_screen == "controls" { "ctl_assign" } else { "ctl_wizard" };
        if let Some(i) = a.st.rows().iter().position(|r| r.id == id) {
            a.st.use_row(i);
        }
        let n: usize = std::env::var("BOB_LAUNCHER_SHOT_TICKS").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
        for _ in 0..n {
            if let Some(c) = a.st.controls.as_mut() {
                c.tick();
            }
        }
    } else if let Some(s) = Screen::from_name(&shot_screen) {
        if !guest {
            a.st.set_screen(s);
        }
    } else if shot_screen == "running" {
        a.st.set_screen(Screen::Campaign);
        a.st.game_started("campaign");
    }
    if let Some(z) = std::env::var("BOB_LAUNCHER_SHOT_ZOOM").ok().and_then(|v| v.parse::<f32>().ok()) {
        a.zoom.zoom = z;
        a.zoom.apply(win.window());
        win.window().set_size(slint::PhysicalSize::new(w, h));
    }
    refresh(&win, &mut a);
    if let Ok(p) = std::env::var("BOB_LAUNCHER_SHOT_PAD") {
        let q: Vec<(String, bool)> = p.split(',').map(|t| t.trim()).filter(|t| !t.is_empty()).map(|t| (t.to_string(), false)).collect();
        padlayer::run(&mut a.st, &mut a.d, size_of(&win), q, Instant::now());
        refresh(&win, &mut a);
    }
    let rgb = crate::shot::render(&sw, w, h);
    match crate::shot::write_png(&rgb, w, h, path) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("bob_launcher: {e}");
            1
        }
    }
}

pub fn run(launcher: Option<PathBuf>, args: &[String]) -> i32 {
    if let Ok(p) = std::env::var("BOB_LAUNCHER_SHOT") {
        return run_shot(&p);
    }
    let guest = iq_sgwplay::local::child_role(bob::BOB_PORT).is_some();
    let plan = iq_sgwplay::seats::plan_from_env();
    let st = State::new(Box::new(|k| std::env::var(k).ok()), guest, plan.clone());
    let app = Rc::new(RefCell::new(App::new(st)));
    if guest {
        app.borrow_mut().win_mode.seat = Some(-1);
    }
    app.borrow_mut().source = Box::new(iq_pad::dev::GilrsPads::new().with_pick_stick());
    app.borrow_mut().cfg = GameCfg {
        launcher: launcher.clone(),
        args: args.to_vec(),
        plan: plan.clone(),
        guest,
        screens: true,
        join_wait: Duration::from_millis(std::env::var("BOB_JOIN_PROBE_MS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(2500u64)),
        join_patience: Duration::from_secs(std::env::var("BOB_JOIN_WAIT_S").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(crate::joinwait::LIMIT.as_secs())),
        room_side: Arc::default(),
    };
    let win = match LauncherWindow::new() {
        Ok(w) => w,
        Err(e) => {
            eprintln!("bob_launcher: no window ({e}); starting the game with its plain screens");
            return run_direct(launcher, args);
        }
    };
    iq_ui::app_id();
    wire(&win, &app);
    if !guest && plan.as_ref().is_some_and(|p| p.mode == "join") {
        let l = app.borrow().st.mp_launch();
        app.borrow_mut().st.cmd = Some(Cmd::Start(l));
    }
    {
        let (w, s) = (win.as_weak(), app.clone());
        slint::Timer::single_shot(Duration::from_millis(30), move || {
            if let Some(win) = w.upgrade() {
                let mut a = s.borrow_mut();
                a.win_mode.start(win.window());
                a.zoom.apply(win.window());
                refresh(&win, &mut a);
            }
        });
    }
    let timer = slint::Timer::default();
    {
        let (w, s) = (win.as_weak(), app.clone());
        timer.start(slint::TimerMode::Repeated, Duration::from_millis(40), move || {
            let Some(win) = w.upgrade() else { return };
            let mut a = s.borrow_mut();
            let a = &mut *a;
            host_beacon(a);
            if let Some(n) = a.aids_net.as_mut() {
                n.tick();
            }
            if poll_game(&win, a) {
                let _ = slint::quit_event_loop();
                return;
            }
            if game_hides_window(a) {
                sync_window(&win, a);
                let _ = a.source.poll(Instant::now());
                return;
            }
            if room::tick(a) {
                refresh(&win, a);
            }
            let now = Instant::now();
            if a.follow.tick(now) {
                refresh(&win, a);
            }
            let mut q = a.source.poll(now);
            let ctl = a.st.controls.as_mut().is_some_and(|c| c.tick());
            if a.st.controls.as_ref().is_some_and(|c| c.listening()) {
                q.retain(|e| e.pad.is_empty());
            }
            let size = size_of(&win);
            let pad_on = !q.is_empty() || !a.source.pads().is_empty();
            let plugged = pad_on != a.pad_on;
            a.pad_on = pad_on;
            if a.room.is_some() && !a.room_cal {
                if !q.is_empty() {
                    pad_events(&win, a, q);
                } else if plugged || size != a.last_size {
                    finish(&win, a);
                }
                return;
            }
            let changed = padlayer::run_events(&mut a.st, &mut a.d, size, q, now);
            if changed || ctl || plugged || size != a.last_size || a.st.cmd.is_some() {
                finish(&win, a);
            }
        });
    }
    {
        let s = app.clone();
        win.window().on_close_requested(move || {
            if s.borrow().game.is_none() {
                let _ = slint::quit_event_loop();
            }
            slint::CloseRequestResponse::HideWindow
        });
    }
    refresh(&win, &mut app.borrow_mut());
    if std::env::var_os("SGW_SMOKE").is_some() {
        let quit = slint::Timer::default();
        quit.start(slint::TimerMode::SingleShot, Duration::from_secs(2), || {
            let _ = slint::quit_event_loop();
        });
        win.run().expect("run");
        println!("bob_launcher: smoke ok");
        return 0;
    }
    win.show().expect("show");
    slint::run_event_loop_until_quit().expect("run");
    let _ = win.hide();
    app.borrow_mut().win_mode.remember(win.window());
    if let Some(code) = app.borrow_mut().exit.take() {
        return code;
    }
    0
}

pub fn start_all_screens(plan: Option<&iq_sgwplay::seats::Plan>) -> (Vec<bob_screens::launch::Screens>, Vec<(String, String)>) {
    let Some((first, mut env)) = start_screens(plan) else { return (vec![], vec![]) };
    let mut all = vec![first];
    let rects = seat_rects(plan);
    let pads = pilot_pads(plan);
    for (i, mon) in plan.map(bob::other_pilots_monitors).unwrap_or_default().into_iter().enumerate() {
        let copy = i + 2;
        match start_copy_screens(copy, mon, rects.get(i + 1).cloned().flatten(), pads.get(i + 1).cloned()) {
            Some((s, sock)) => {
                env.push((format!("BOB_SCREENS_SOCK_{copy}"), sock));
                env.push((format!("BOB_SCREENS_SCREEN_{copy}"), mon.to_string()));
                all.push(s);
            }
            None => eprintln!("bob_launcher: the plain screens of pilot {copy} here did not start; his copy cannot start either"),
        }
    }
    (all, env)
}

pub fn run_direct(launcher: Option<PathBuf>, args: &[String]) -> i32 {
    let plan = iq_sgwplay::seats::plan_from_env();
    let dry = std::env::var("SGW_BOB_DRYRUN").is_ok_and(|v| v == "1");
    let (screens, env) = if dry { (vec![], vec![]) } else { start_all_screens(plan.as_ref()) };
    let code = bob::run_with_env(launcher, args, &env, plan);
    for s in screens {
        s.stop();
    }
    code
}

pub fn start_screens(plan: Option<&iq_sgwplay::seats::Plan>) -> Option<(bob_screens::launch::Screens, Vec<(String, String)>)> {
    let exe = std::env::current_exe().ok()?;
    start_screens_with(&exe, &|k| std::env::var(k).ok(), plan)
}

fn seat_rects(plan: Option<&iq_sgwplay::seats::Plan>) -> Vec<Option<String>> {
    let Some(p) = plan.filter(|p| !bob::other_pilots_here(p).is_empty()) else { return vec![] };
    let Ok(s) = bob::setup_for_on(p, &iq_sgwplay::screens::monitors()) else { return vec![] };
    let get = |env: &[(String, String)]| env.iter().find(|(k, _)| k == "BOB_WINRECT").map(|(_, v)| v.clone());
    std::iter::once(get(&s.env)).chain(s.guests.iter().map(|g| get(&g.env))).collect()
}

pub fn pilot_pads(plan: Option<&iq_sgwplay::seats::Plan>) -> Vec<String> {
    let Some(p) = plan.filter(|p| !bob::other_pilots_here(p).is_empty()) else { return vec![] };
    let main = p.main_seat();
    let mut seats: Vec<&iq_sgwplay::seats::Seat> = main.into_iter().collect();
    seats.extend(p.here().into_iter().filter(|x| main.map_or(true, |m| !std::ptr::eq(*x, m))));
    seats.extend(p.extra.iter());
    seats.truncate(bob::MAX_COPIES);
    seats.iter().map(|s| s.device.clone()).collect()
}

fn start_copy_screens(copy: usize, mon: i64, rect: Option<String>, pad: Option<String>) -> Option<(bob_screens::launch::Screens, String)> {
    use bob_screens::launch;
    let get = |k: &str| std::env::var(k).ok();
    if !launch::enabled(&get) {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let sock = launch::copy_socket_path(&get, std::process::id(), copy, &std::env::temp_dir());
    let (prog, mut args) = launch::command(&exe, &sock, Some(mon))?;
    args.extend(launch::rect_args(rect.as_deref()));
    args.extend(launch::pad_args(pad.as_deref()));
    let s = launch::Screens::start(&prog, &args, &sock, Duration::from_secs(5))?;
    Some((s, sock.display().to_string()))
}

pub fn start_screens_with(exe: &std::path::Path, get: &dyn Fn(&str) -> Option<String>, plan: Option<&iq_sgwplay::seats::Plan>) -> Option<(bob_screens::launch::Screens, Vec<(String, String)>)> {
    use bob_screens::launch;
    if !launch::enabled(get) {
        return None;
    }
    let sock = launch::socket_path(get, std::process::id(), &std::env::temp_dir());
    let screen = launch::plan_screen(plan);
    let (prog, mut args) = launch::command(exe, &sock, screen)?;
    let monitors = get("SGW_SCREENS").and_then(|v| v.trim().parse::<usize>().ok()).map(|n| n.max(1)).unwrap_or_else(|| iq_sgwplay::screens::labels().len());
    args.extend(launch::menu_args(launch::menu_screen(plan, monitors)));
    args.extend(launch::rect_args(seat_rects(plan).first().and_then(|r| r.as_deref())));
    args.extend(launch::pad_args(pilot_pads(plan).first().map(String::as_str)));
    match launch::Screens::start(&prog, &args, &sock, Duration::from_secs(5)) {
        Some(s) => Some((s, launch::game_env(&sock, screen))),
        None => {
            eprintln!("bob_launcher: the plain in-game screens did not start ({}); the game cannot start without them", prog.display());
            None
        }
    }
}

iq_ui::help_bridge!(LauncherWindow);
