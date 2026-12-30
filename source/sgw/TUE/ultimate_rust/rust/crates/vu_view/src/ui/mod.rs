// SPDX-License-Identifier: MPL-2.0

pub mod ai;
pub mod analysis;
pub mod attract;
pub mod calib;
pub mod join_step;
pub mod canvas;
pub mod headpage;
pub mod lobby;
pub mod menu;
pub mod mouse;
pub mod padtest;
pub mod record;
pub mod room;
pub mod scores;
pub mod screens;
pub mod ttb;

use crate::camera::CameraRig;
use crate::input::{Human, MenuEv};
use crate::padlayer;
use crate::sim::Sim;
use bevy::prelude::*;
use canvas::{Align, Canvas, CanvasState};
use std::path::PathBuf;

pub const KEY_ESCAPE: i64 = 4194305;
pub const KEY_ENTER: i64 = 4194309;
pub const KEY_KP_ENTER: i64 = 4194310;
pub const KEY_BACKSPACE: i64 = 4194308;
pub const KEY_DELETE: i64 = 4194312;
pub const KEY_TAB: i64 = 4194306;
pub const KEY_UP: i64 = 4194320;
pub const KEY_LEFT: i64 = 4194319;
pub const KEY_RIGHT: i64 = 4194321;
pub const KEY_DOWN: i64 = 4194322;
pub const KEY_F4: i64 = 4194335;
pub const KEY_KP_4: i64 = 4194442;
pub const KEY_SPACE: i64 = 32;
pub const KEY_EQUAL: i64 = 61;
pub const KEY_PLUS: i64 = 43;
pub const KEY_MINUS: i64 = 45;
pub const KEY_KP_ADD: i64 = 4194437;
pub const KEY_KP_SUBTRACT: i64 = 4194435;
pub const KEY_0: i64 = 48;
pub const KEY_BRACKETLEFT: i64 = 91;
pub const KEY_BRACKETRIGHT: i64 = 93;
pub const KEY_P: i64 = 80;
pub const KEY_R: i64 = 82;
pub const KEY_C: i64 = 67;
pub const KEY_M: i64 = 77;
pub const KEY_H: i64 = 72;
pub const KEY_J: i64 = 74;

pub use crate::bindings::jb;

pub struct Ctx<'a> {
    pub h: &'a mut Human,
    pub sim: &'a mut Sim,
    pub cam: &'a mut CameraRig,
}

pub struct TextBox {
    pub what: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum NetAsk {
    Join,
    Host,
    Single,
    Leave,
    JoinLan(String),
    Retry(String),
}

pub struct Ui {
    pub menu: menu::GameMenu,
    pub dir: PathBuf,
    pub text_box: Option<TextBox>,
    pub bind_slot: usize,
    pub bind_msg: String,
    pub bind_left: f64,
    pub toast: String,
    pub toast_left: f64,
    pub last_game: Option<serde_json::Value>,
    pub last_game_open: bool,
    pub analysis: Option<analysis::Analysis>,
    pub ai: ai::AiSide,
    pub help_open: bool,
    pub pad_test: Option<padtest::PadTest>,
    pub lobby: lobby::Lobby,
    pub net_asks: Vec<NetAsk>,
    pub net_start: Option<bool>,
    pub layer: crate::padlayer::PadLayer,
    pub ptr: mouse::Pointer,
    pub want_lobby: bool,
    pub net: Option<crate::netplay::NetStatus>,
    pub plan: Option<iq_sgwplay::seats::Plan>,
    pub game_log: Vec<serde_json::Value>,
    pub session_games: Vec<String>,
    pub run_log: Vec<serde_json::Value>,
    pub parked: Option<screens::Parked>,
    pub calib: Option<calib::Calib>,
    pub window_req: Option<(bool, Option<(u32, u32)>)>,
    pub net_back_to_room: bool,
    calib_offered: bool,
    calib_deferred: bool,
    bound_note_due: bool,
    pads_log_due: bool,
    pub rec: record::GameRec,
    pub watch: Option<record::Watch>,
    pub replay: record::Replay,
    pub intro: Option<screens::IntroRun>,
    pub quit: bool,
    pub want_scene: Option<bool>,
    pub attract: Option<attract::Attract>,
    pub scene_pickup: bool,
    pub last_ticks: u64,
    pub replay_seen: u32,
    pub over_logged: bool,
    pub dialog_up: bool,
    pub dlg_sel: usize,
    pub dlg_page: usize,
    pub dlg_place: (bool, bool),
    pub cam_seen: u32,
    pub analysis_seen: u32,
    pub timeline: Vec<(f64, i64, i64)>,
    pub size: Vec2,
    pub tick: u64,
    pub tracker_busy: bool,
    last_state: String,
}

impl Ui {
    pub fn new(dir: PathBuf) -> Ui {
        let mut u = Ui {
            menu: menu::GameMenu::default(),
            dir: dir.clone(),
            text_box: None,
            bind_slot: 1,
            bind_msg: String::new(),
            bind_left: 0.0,
            toast: String::new(),
            toast_left: 0.0,
            last_game: None,
            last_game_open: false,
            analysis: None,
            ai: Default::default(),
            help_open: false,
            pad_test: None,
            lobby: lobby::Lobby::default(),
            net_asks: Vec::new(),
            net_start: None,
            layer: Default::default(),
            ptr: Default::default(),
            want_lobby: false,
            net: None,
            plan: None,
            game_log: Vec::new(),
            session_games: Vec::new(),
            run_log: Vec::new(),
            parked: None,
            calib: None,
            window_req: None,
            net_back_to_room: false,
            calib_offered: false,
            calib_deferred: false,
            bound_note_due: false,
            pads_log_due: false,
            rec: record::GameRec::default(),
            watch: None,
            replay: record::Replay::default(),
            intro: None,
            quit: false,
            want_scene: None,
            attract: None,
            scene_pickup: crate::args::config().args.pickup,
            last_ticks: 0,
            replay_seen: 0,
            over_logged: false,
            dialog_up: false,
            dlg_sel: 1,
            dlg_page: 0,
            dlg_place: (false, false),
            cam_seen: 0,
            analysis_seen: 0,
            timeline: Vec::new(),
            size: Vec2::new(crate::VIEW_W as f32, crate::VIEW_H as f32),
            tick: 0,
            tracker_busy: false,
            last_state: String::new(),
        };
        u.menu.show_main();
        u.load_last_game();
        u
    }

    pub fn load_last_game(&mut self) {
        if let Ok(t) = std::fs::read_to_string(self.dir.join("last_game.json")) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) {
                if v.is_object() {
                    self.last_game = Some(v);
                }
            }
        }
    }

    pub fn net_lobby_up(&self) -> bool {
        self.lobby.waiting || (self.lobby.open && self.lobby.what.is_empty()) || (self.lobby.calibrating && self.calib.is_some())
    }

    pub fn startup_calib_due(&mut self, c: &Ctx) -> bool {
        let in_net_lobby = self.net_lobby_up();
        let later = self.calib_deferred && self.menu.visible && !in_net_lobby && self.net.as_ref().is_none_or(|n| n.role.is_none());
        if self.calib_offered || c.h.pad_device() < 0 || !(self.tick < 600 || later) {
            return false;
        }
        if in_net_lobby || (self.tick < 600 && crate::netplay::NetConfig::from_env().is_some_and(|n| n.role != crate::netplay::NetRole::Off)) {
            self.calib_deferred = true;
            return false;
        }
        self.calib_offered = true;
        true
    }

    pub fn modal(&self) -> bool {
        self.calib.is_some()
            || self.menu.visible
            || self.last_game_open
            || self.analysis.is_some()
            || self.help_open
            || self.pad_test.is_some()
            || self.lobby.open
            || self.text_box.is_some()
            || self.watch.is_some()
            || self.replay.playing
            || self.intro.is_some()
    }

    pub fn timeline_json(&self, now: serde_json::Value) -> serde_json::Value {
        if self.timeline.is_empty() { return now; }
        serde_json::Value::Array(self.timeline.iter().map(|(t, a, b)| serde_json::json!([t, a, b])).collect())
    }

    pub fn say(&mut self, s: &str) {
        self.toast = s.to_string();
        self.toast_left = 4.0;
    }

    pub fn pump(&mut self, c: &mut Ctx) {
        self.tick += 1;
        if self.toast_left > 0.0 {
            self.toast_left -= vu_sim::match_::DT;
        }
        if c.h.out.want_menu {
            c.h.out.want_menu = false;
            if self.watch.is_some() && !self.menu.visible {
                self.open_menu_as(c, false);
            } else if !self.modal() {
                self.open_menu_as(c, false);
            }
        }
        if let Some(n) = c.h.controls_notice.take() {
            self.say(&n);
        }
        if c.h.out.want_guest_menu {
            c.h.out.want_guest_menu = false;
            if !self.modal() {
                self.open_menu_as(c, true);
            }
        }
        if let Some(l) = c.h.out.alt_menu.take() {
            if !self.modal() || self.menu.visible {
                padlayer::alt_heading(self, c, l);
            }
        }
        padlayer::tick(self, c);
        ai::poll(self);
        while self.cam_seen != c.h.out.cam_next {
            self.cam_seen = self.cam_seen.wrapping_add(1);
            if !self.modal() {
                let modes: &[&str] = if c.sim.m.practice.is_empty() || c.sim.m.multi() { &crate::camera::GAME_CAMS } else { &crate::camera::CAMERAS };
                let (mode, fp) = crate::headset::cycle_view(c.cam.mode, crate::headset::wanted(&c.h.s), modes);
                c.cam.mode = mode;
                if fp != crate::headset::wanted(&c.h.s) {
                    menu::set_first_person(self, c, fp);
                }
                self.say(&crate::headset::view_words(c.cam.mode_name(), fp, c.h.hint_kind()));
            }
        }
        while self.analysis_seen != c.h.out.analysis {
            self.analysis_seen = self.analysis_seen.wrapping_add(1);
            if !self.modal() {
                screens::open_analysis(self, c);
            }
        }
        if c.h.pick.cam_due {
            c.h.pick.cam_due = false;
            c.cam.mode = crate::camera::CAMERAS.iter().position(|n| *n == "end").unwrap();
        }
        c.cam.tight = c.h.tight;
        c.cam.cam_fixed = c.h.out.cam_fixed;
        c.sim.m.pr_hold = c.sim.m.human_team >= 0 && (!crate::args::config().shot || std::env::var("VU_PRACTICE_HOLD").is_ok());
        if self.tick == 1 {
            join_step::demo(self);
            lobby::demo(self, c);
            self.load_scores(c);
        }
        if self.tick == 1 && !crate::args::config().args.practice.is_empty() {
            let pr = &crate::args::config().args.practice;
            if pr == "ttb" || pr == "ttb_adv" {
                c.sim.m.start_ttb(pr == "ttb_adv");
            } else {
                if std::env::var("VU_PRACTICE_HOLD").is_ok() { c.sim.m.pr_hold = true; }
                c.sim.m.start_practice(pr, 1);
            }
            menu::set_cam(c, "above");
        }
        if self.tick == 1 && crate::netplay::not_joiner() {
            let cfg = crate::args::config();
            if let Some(plan) = iq_sgwplay::seats::plan_from_env().filter(|p| p.mode == "local" || p.mode == "host") {
                let here: Vec<&iq_sgwplay::seats::Seat> = plan.seats.iter().filter(|s| s.kind == "here").collect();
                if !here.is_empty() {
                    c.h.apply_here_plan(&plan);
                    self.pads_log_due = std::env::var("VU_UI_LOG").is_ok() && !c.h.plan_pads.is_empty();
                    if let Some(n) = here.iter().map(|s| s.name.trim()).find(|n| !n.is_empty()) {
                        c.h.s.net_name = n.to_string();
                    }
                    self.lobby.signed_in = true;
                    if std::env::var("VU_UI_LOG").is_ok() {
                        eprintln!("[suite] local plan: {} here ({}), keyboard={}", here.len(), here.iter().map(|s| s.device.as_str()).collect::<Vec<_>>().join(", "), c.h.keyboard);
                    }
                }
                self.plan = Some(plan);
            }
            let net_off = crate::netplay::NetConfig::from_env().map_or(true, |n| n.role != crate::netplay::NetRole::Join);
            let hosting = crate::netplay::NetConfig::from_env().is_some_and(|n| n.role == crate::netplay::NetRole::Host);
            let forced = std::env::var("VU_ATTRACT").is_ok_and(|v| v == "1");
            if forced || (c.h.persist && net_off && !cfg.shot && !cfg.args.autoplay && cfg.args.practice.is_empty()) {
                if hosting && !forced {
                    lobby::open_waiting(self, c)
                } else {
                    self.open_menu(c);
                    if !hosting && !cfg.args.pickup && std::env::var("VU_SCENE").is_err() {
                        attract::open_start(self, c);
                    }
                }
                self.bound_note_due = true;
            }
        }
        if self.tick == 1 && crate::netplay::not_joiner() {
            let cfg = crate::args::config();
            if std::env::var("VU_INTRO").is_ok() || (c.h.s.intro_at_start && c.h.persist && !cfg.shot && cfg.args.practice.is_empty() && !cfg.args.autoplay) {
                attract::end(self, c);
                screens::start_intro(self, c);
            }
        }
        if self.want_lobby {
            self.want_lobby = false;
            if crate::netplay::net_log() {
                eprintln!("vu_net: the lobby is open again (the game was lost)");
            }
            self.menu.visible = false;
            lobby::open(self, c, "");
        }
        if self.pads_log_due && c.h.plan_devices().len() == c.h.plan_pads.len() {
            self.pads_log_due = false;
            eprintln!("[suite] pads: the plan's gilrs {:?} are devices {:?}: pad 1 = device {}, pad 2 = device {}", c.h.plan_pads, c.h.plan_devices(), c.h.pad_device(), c.h.pad2_device());
        }
        if self.bound_note_due && self.tick < 600 && c.h.pad_device() >= 0 {
            self.bound_note_due = false;
            if vu_sim::fixes::hints_name_bound_buttons() && c.h.bind1.faces_turned() && self.menu.visible && self.menu.page == "main" {
                self.menu.note = format!("Your pad's buttons are bound in another order: {} chooses, {} goes back (Settings: Calibrate the controllers)", c.h.btn("a"), c.h.btn("b"));
            }
        }
        if self.startup_calib_due(c) {
            let cfg = crate::args::config();
            if c.h.persist && !cfg.shot && !cfg.args.autoplay && std::env::var("VU_NO_CALIB").is_err() && crate::netplay::not_joiner() {
                calib::start(self, c, false);
            }
        }
        if c.h.text_step != 0 || c.h.text_reset {
            let was = c.h.s.text_scale;
            let k = if c.h.text_reset { 1.0 } else { ((was * 10.0).round() + c.h.text_step as f64).clamp(7.0, 20.0) / 10.0 };
            c.h.text_step = 0;
            c.h.text_reset = false;
            c.h.s.text_scale = k;
            crate::canvas::set_text_scale(k);
            let allowed = (crate::canvas::text_scale_allowed(self.size) * 100.0).round() as i64;
            let asked = (k * 100.0).round() as i64;
            let msg = if allowed < asked { format!("Text size {asked}% (this window shows {allowed}%: a larger window shows more)") } else { format!("Text size {asked}%") };
            if std::env::var("VU_UI_LOG").is_ok() {
                eprintln!("[text] size {asked}% allowed {allowed}% window {}x{}", self.size.x, self.size.y);
            }
            self.say(&msg);
            if self.menu.visible {
                menu::labels(self, c);
            }
            if (k - was).abs() > 1e-9 {
                self.save_settings(c);
            }
        }
        calib::tick(self, c, vu_sim::match_::DT);
        c.h.calib_up = self.calib.is_some();
        lobby::room_tick(self, c);
        lobby::tick(self, c);
        screens::screens_tick(self, c);
        let evs: Vec<MenuEv> = std::mem::take(&mut c.h.menu_q);
        for ev in evs {
            self.route(c, ev);
        }
        attract::tick(self, c);
        c.h.menu_up = self.modal();
        let _ = &c.h.menu_q;
        c.h.ext_hold = self.intro.is_some() || self.replay.playing || self.watch.is_some();
        if std::env::var("VU_UI_LOG").is_ok() {
            let lines = if self.menu.visible && self.menu.page == "scores" { format!(" lines={}", self.menu.items.iter().map(|i| i.1.as_str()).collect::<Vec<_>>().join(" | ")) } else { String::new() };
            let sel = self.menu.chosen();
            let st = format!("[ui] analysis={} parked={} menu={} page={} sel={} label='{}' folder={} save_dir={} kb={} foot_a={} note={}{lines}", self.analysis.is_some(), self.parked.is_some(), self.menu.visible, self.menu.page, sel, self.menu.labels.get(&sel).cloned().unwrap_or_default(), self.menu.folder, c.h.s.save_dir, c.h.keyboard, c.h.btn("a"), self.menu.note);
            if st != self.last_state {
                eprintln!("{st}");
                self.last_state = st;
            }
        }
    }

    fn route(&mut self, c: &mut Ctx, ev: MenuEv) {
        if !matches!(ev, MenuEv::Hover { .. } | MenuEv::Click { .. } | MenuEv::Wheel { .. } | MenuEv::Stick { .. }) {
            self.ptr.used_elsewhere();
        }
        if crate::padlayer::route(self, c, &ev) {
            return;
        }
        self.route_screen(c, ev);
    }

    pub(crate) fn route_screen(&mut self, c: &mut Ctx, ev: MenuEv) {
        if self.calib.is_some() {
            calib::input(self, c, ev);
        } else if self.lobby.open {
            lobby::input(self, c, ev);
        } else if self.last_game_open {
            if matches!(ev, MenuEv::Key { .. } | MenuEv::Btn { .. }) {
                self.last_game_open = false;
                self.open_menu(c);
            }
        } else if self.analysis.is_some() {
            screens::analysis_input(self, c, ev);
        } else if self.help_open {
            if matches!(ev, MenuEv::Key { .. } | MenuEv::Btn { .. }) {
                self.help_open = false;
                self.open_menu(c);
            }
        } else if self.pad_test.is_some() {
            padtest::input(self, c, ev);
        } else if self.text_box.is_some() {
            menu::text_input(self, c, ev);
        } else if self.intro.is_some() {
            screens::intro_input(self, c, ev);
        } else if self.watch.is_some() && !self.menu.visible {
            record::watch_input(self, c, ev);
        } else if self.replay.playing {
            record::replay_input(self, c, ev);
        } else if self.menu.visible {
            menu::input(self, c, ev);
        } else if self.dialog_up {
            screens::dialog_input(self, c, ev);
        }
    }

    pub fn open_menu(&mut self, c: &mut Ctx) {
        c.h.pad.paused = true;
        self.menu.visible = true;
        menu::open(self, c);
    }

    pub fn open_menu_as(&mut self, c: &mut Ctx, guest: bool) {
        let guest = guest || !crate::netplay::not_joiner();
        if guest != self.menu.guest || guest {
            self.menu.guest = guest;
            self.menu.show_main();
        }
        self.open_menu(c);
    }

    pub fn close_menu(&mut self, c: &mut Ctx) {
        if self.menu.guest {
            self.menu.guest = false;
            self.menu.show_main();
        }
        self.menu.visible = false;
        c.h.pad.paused = false;
        if c.h.pick.pending {
            c.h.pick.pending = false;
            c.h.pick_open(&mut c.sim.m);
        }
    }

    pub fn save_settings(&mut self, c: &mut Ctx) {
        let m = &c.sim.m;
        let s = &mut c.h.s;
        s.scheme = c.h.pad.scheme.clone();
        s.show_path = c.h.pad.show_path;
        s.speed = m.game_speed;
        s.speed_d = m.game_speed_d;
        s.wind = m.wind_mode.clone();
        s.wind_max = m.wind_max;
        s.wind_dir = m.wind_dir.map_or("any".into(), |d| if d % 45.0 == 0.0 { vu_sim::field::compass_short(d).to_string() } else { format!("{d:.0}") });
        s.no_hammers_game = m.no_hammers[0];
        s.no_hammers_pickup = m.no_hammers[1];
        s.realism = m.realism;
        s.pr_wind = m.pr_wind_kind.clone();
        s.own_slot = m.own_slot;
        s.own_line = m.own_line.clone();
        s.cs_time = m.cs_time;
        s.thrower_ctrl = m.thrower_ctrl;
        s.pull_self = m.pull_self;
        s.udbh = vu_sim::throw_bundle::udbh_on();
        s.bindings = c.h.bind1.to_json();
        s.bindings2 = c.h.bind2.to_json();
        s.pause_throw = c.h.pause_throw && c.h.persist || s.pause_throw && !c.h.persist;
        s.throw_on_press = c.h.throw_on_press && c.h.persist || s.throw_on_press && !c.h.persist;
        c.h.out.cam_fixed = s.cam_fixed;
        c.cam.cam_fixed = s.cam_fixed;
        c.h.save_settings();
    }

    pub fn draw(&mut self, c: &mut Ctx) -> Option<Canvas> {
        let mut cv = Canvas::scaled(self.size);
        let mut any = false;
        if self.calib.is_some() {
            calib::draw(self, c, &mut cv);
            return Some(cv);
        }
        if self.last_game_open {
            screens::draw_last_game(self, &mut cv, c.h.hint_kind());
            return Some(cv);
        }
        if self.lobby.open {
            lobby::draw(self, &mut cv, c.h.hint_kind());
            return Some(cv);
        }
        if self.analysis.is_some() {
            screens::draw_analysis(self, &mut cv, c.h.hint_kind());
            return Some(cv);
        }
        if self.pad_test.is_some() {
            padtest::draw(self, c, &mut cv);
            return Some(cv);
        }
        if self.help_open {
            screens::draw_help(self, c, &mut cv);
            return Some(cv);
        }
        if c.sim.m.ttb {
            ttb::draw(c, &mut cv);
            any = true;
        }
        any |= join_step::draw(self, c, &mut cv);
        any |= screens::draw_overlays(self, c, &mut cv);
        if self.menu.visible {
            menu::draw(self, c, &mut cv);
            any = true;
        }
        if self.text_box.is_some() {
            menu::draw_text_box(self, &mut cv);
            any = true;
        }
        if self.toast_left > 0.0 && !self.toast.is_empty() {
            let (w, h) = (cv.size.x, cv.size.y);
            let tw = canvas::measure(&self.toast, 20.0) + 40.0;
            cv.rect((w - tw) * 0.5, h - 90.0, tw, 38.0, Color::srgba(0.0, 0.0, 0.0, 0.7));
            cv.text(0.0, h - 64.0, w, &self.toast, 20.0, Color::WHITE, Align::Center);
            any = true;
        }
        let rings = padlayer::rings(self, &*c);
        if !rings.is_empty() {
            padlayer::draw_rings(&mut cv, &rings);
            any = true;
        }
        if let Some(t) = padlayer::hint(self, &*c) {
            padlayer::draw_hint(&mut cv, &t);
            any = true;
        }
        any.then_some(cv)
    }
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        let dir = crate::args::config().settings_path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
        app.insert_non_send(Ui::new(dir))
            .init_resource::<CanvasState>()
            .init_resource::<canvas::CanvasFont>()
            .add_systems(Startup, load_font)
            .add_systems(PostUpdate, render_ui);
    }
}

fn load_font(assets: Res<AssetServer>, mut f: ResMut<canvas::CanvasFont>) {
    f.0 = assets.load("fonts/DejaVuSans.ttf");
    f.1 = assets.load("fonts/NotoSans-SemiBold.ttf");
}

#[allow(clippy::too_many_arguments)]
fn render_ui(
    mut commands: Commands,
    mut ui: NonSendMut<Ui>,
    mut sim: NonSendMut<Sim>,
    mut h: ResMut<Human>,
    mut cam: ResMut<CameraRig>,
    mut st: ResMut<CanvasState>,
    font: Res<canvas::CanvasFont>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    cams: Query<Entity, With<crate::canvas::OverlayCam>>,
    old: Query<Entity, With<canvas::CanvasRoot>>,
    tracker: Option<Res<crate::tracker::TrackerReader>>,
) {
    if let Some(t) = tracker.as_ref() {
        ui.tracker_busy = t.busy;
    }
    if let Some(w) = windows.iter().next() {
        ui.size = Vec2::new(w.width(), w.height());
    } else if std::env::var_os("VU_SHOT").is_some() {
        let (w, h) = crate::shot::size();
        ui.size = Vec2::new(w as f32, h as f32);
    }
    let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
    let cv = ui.draw(&mut c);
    let olds: Vec<Entity> = old.iter().collect();
    if olds.is_empty() {
        st.hash = 0;
    }
    canvas::render(&mut commands, &mut st, &font.0, &font.1, cams.iter().next(), cv.as_ref(), &olds);
}

pub fn record_now() -> String {
    let out = std::process::Command::new("date").arg("+%Y-%m-%dT%H:%M:%S").output().ok();
    out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_default()
}
