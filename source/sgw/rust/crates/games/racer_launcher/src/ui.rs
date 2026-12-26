// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::calib::{Calibrator, Joy, STEP_TEXT};
use crate::garage::{Choice, Garage};
use crate::replay::{Replays, label as replay_label, step_ui_scale, ui_scale};
use crate::launch::LaunchSpec;
use crate::val::Val;
use crate::model::{Drive, TRACK_NAMES, World};

slint::include_modules!();

pub type Spawn = Box<dyn FnMut(&LaunchSpec) -> Result<Option<std::process::Child>, String>>;

pub struct State {
    pub drive: Drive,
    pub world: World,
    pub base_env: BTreeMap<String, String>,
    pub here: PathBuf,
    pub conf: Option<PathBuf>,
    pub spawn: Spawn,
    pub running: bool,
    pub status: String,
    pub garage: Option<Garage>,
    pub replays: Option<Replays>,
    pub calib: Option<Calibrator>,
    pub controls: Option<crate::controls::Screen>,
    pub controls_at: Option<(PathBuf, String)>,
    pub last_replay: Option<LaunchSpec>,
    pub analyse_asked: Option<std::path::PathBuf>,
    pub analysis: crate::analyse_ui::AnalyseHolder,
    pub dash: crate::dash_ui::DashHolder,
    pub child: Option<std::process::Child>,
    pub seat_children: Vec<std::process::Child>,
    pub pad: crate::padlayer::PadLayer,
    pub tracker_started: bool,
    pub host_probe: Option<racer_net::SettingsProbe>,
    pub host_lobby: Option<racer_net::HostLobby>,
    pub start_anyway: Option<std::time::Instant>,
    pub zoom: iq_ui::textzoom::TextZoom,
    pub full_screen: bool,
    pub launcher: slint::Weak<Launcher>,
    pub room: Option<iq_lobby::Room>,
    pub room_probe: Option<racer_net::room::RoomProbe>,
    pub room_id: std::cell::Cell<u32>,
    pub room_go_at: Option<std::time::Instant>,
    pub room_go: bool,
    pub room_launch: bool,
    pub room_open_left: bool,
    pub room_ready_again: bool,
    pub room_colour_note: Option<String>,
    pub room_aids: BTreeMap<u32, Option<String>>,
    pub room_aid_names: Vec<(String, Option<String>)>,
    pub room_host_racing: bool,
    pub room_cal_warned: Option<String>,
    pub room_seat_ctl: Option<(std::time::Instant, Vec<iq_lobby::Controller>)>,
    pub room_track_before: usize,
    pub room_beacon: Option<iq_sgwplay::beacon::Beacon>,
    pub room_beacon_info: std::sync::Arc<std::sync::Mutex<serde_json::Map<String, serde_json::Value>>>,
    pub help: crate::help::HelpHolder,
    pub help_win: crate::help::HelpHolder,
    pub start_file: Option<PathBuf>,
    pub start_said: Option<String>,
}

pub fn start_file_path() -> PathBuf {
    iq_common::logs::dir().join(format!("racer-start-{}.txt", std::process::id()))
}

pub const RACER_MIN_LAYOUT: (f32, f32) = (840.0, 520.0);
pub const DASH_MIN_LAYOUT: (f32, f32) = (640.0, 420.0);

pub const TEXT_SIZE_ENV: &str = "RACER_TEXT_SIZE";

pub fn text_size_value(k: f64) -> String { format!("{}", (k * 100.0).round() / 100.0) }

pub fn julia_text_scale() -> bool {
    std::env::var("RACER_TEXT_JULIA").is_ok_and(|v| v == "1")
}

pub fn load_zoom(store: &crate::qsettings::Store) -> iq_ui::textzoom::TextZoom {
    let mut z = iq_ui::textzoom::TextZoom::load("racer", RACER_MIN_LAYOUT);
    let base = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config"));
    if !base.join("sgw/text_size_racer").exists() && store.get("ui/text_scale").is_some() {
        let old = ui_scale(store) as f32;
        z.zoom = iq_ui::textzoom::STEPS.iter().copied().min_by(|a, b| (a - old).abs().total_cmp(&(b - old).abs())).unwrap_or(1.0);
    }
    z
}

fn full_screen(w: &slint::Window, on: bool) {
    if !iq_ui::monitor::fullscreen_on(w, if on { window_screen(w) } else { -1 }) {
        w.set_fullscreen(on);
    }
}

fn window_screen(w: &slint::Window) -> i64 {
    let (p, sz) = (w.position(), w.size());
    if p.x == 0 && p.y == 0 {
        return 0;
    }
    let (cx, cy) = (p.x as i64 + sz.width as i64 / 2, p.y as i64 + sz.height as i64 / 2);
    iq_sgwplay::screens::monitors().iter().position(|m| cx >= m.x && cx < m.x + m.w && cy >= m.y && cy < m.y + m.h).map_or(0, |i| i as i64)
}

pub struct App {
    pub win: Launcher,
    pub state: Rc<RefCell<State>>,
    pub poll: slint::Timer,
    pub script: Option<slint::Timer>,
    pub pad_timer: slint::Timer,
    pub room_timer: slint::Timer,
}

fn strings(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.into_iter().map(SharedString::from).collect::<Vec<_>>()))
}

fn setup_label(k: &str) -> String {
    match k {
        "default" => "Default setup".into(),
        "ww103" => "WW103 fast loose (Wolfgang Wagner, Watkins Glen)".into(),
        k => match k.strip_prefix("saved:") {
            Some(n) => n.to_string(),
            None => format!("Classic: {}", k.strip_prefix("classic:").unwrap_or(k).rsplit('/').next().unwrap_or(k)),
        },
    }
}

pub fn rouen_shown() -> bool {
    std::env::var("SIM_RACING_ROUEN").is_ok_and(|v| v == "1")
}

impl State {
    pub(crate) fn sync(&self, win: &Launcher) {
        let (d, w) = (&self.drive, &self.world);
        let s = win.global::<DriveState>();
        let shown = if rouen_shown() { TRACK_NAMES.len() } else { TRACK_NAMES.len() - 1 };
        s.set_tracks(strings(TRACK_NAMES[..shown].iter().map(|t| t.to_string()).collect()));
        s.set_track((d.track as usize).min(shown - 1) as i32);
        s.set_mode(d.mode as i32);
        s.set_laps(d.laps as i32);
        s.set_ai(d.ai as i32);
        s.set_ai_max(d.ai_max as i32);
        s.set_ai_pct(d.ai_pct as i32);
        s.set_qual(d.qual);
        s.set_has_radial(w.radial);
        s.set_wet(d.wet as i32);
        s.set_ai_style(if d.ai_style == "racecraft" { 0 } else { 1 });
        s.set_aggression((d.aggr * 100.0).round() as i32);
        s.set_inc_limit(d.inclim as i32);
        s.set_inc_max(d.incmax as i32);
        s.set_pit_repairs(d.pit_repairs as i32);
        s.set_has_carset(w.has55);
        s.set_carset(if d.car_set(w) == "55" { 1 } else { 0 });
        let cars = d.cars(w);
        s.set_car(cars.iter().position(|c| c.1 == d.player).unwrap_or(0) as i32);
        let n = d.couch_seats();
        s.set_seats(n as i32);
        if n > 1 {
            let k2 = d.seat_car(w, 1);
            s.set_car2(cars.iter().position(|c| c.1 == k2).unwrap_or(0) as i32);
            s.set_car1_label(format!("{} drives:", d.seat_name(0)).into());
            s.set_car2_label(format!("{} drives:", d.seat_name(1)).into());
        }
        let taken = self.room_cars_taken();
        s.set_cars(strings(cars.into_iter().map(|c| if taken.contains(&c.0) { format!("{} (taken)", c.0) } else { c.0 }).collect()));
        let keys = d.setup_keys(w);
        s.set_setup(keys.iter().position(|k| Some(k) == d.setup_key.as_ref()).unwrap_or(0) as i32);
        s.set_setups(strings(keys.iter().map(|k| setup_label(k)).collect()));
        s.set_gearbox(d.gearbox as i32);
        s.set_fuel(d.fuel as i32);
        s.set_has_tyre_choice(w.crossply && w.radial);
        s.set_tyre(if d.tyre == "crossply" { 1 } else { 0 });
        s.set_telemetry(d.telemetry);
        s.set_mute(d.mute);
        s.set_noffb(d.noffb);
        s.set_drivelog(d.drivelog);
        s.set_replay(d.replay);
        s.set_d2(d.d2);
        s.set_resolutions(strings(w.res_labels()));
        s.set_res(d.res as i32);
        s.set_fullscreen(d.full);
        s.set_msaa(d.msaa as i32);
        s.set_gfx_preset(d.gfx_preset as i32);
        s.set_segnames(d.segnames);
        s.set_show_fps(d.show_fps);
        s.set_mirror_detail(d.mirror_detail as i32);
        s.set_head_tracker(d.head_tracker);
        s.set_head_sens(d.head_sens);
        s.set_hud_delta(d.hud[0]);
        s.set_hud_timing(d.hud[1]);
        s.set_hud_map(d.hud[2]);
        s.set_spectators(d.spect);
        s.set_net_mode(d.net_mode as i32);
        s.set_net_host(d.net_host.clone().into());
        s.set_net_port(d.net_port as i32);
        s.set_net_pw(d.net_pw.clone().into());
        s.set_locked(d.locked);
        s.set_host_set(d.net_mode == 2);
        s.set_net_info(if d.locked { d.net_summary(w) } else { d.info.clone() }.into());
        s.set_status(self.status.clone().into());
        s.set_running(self.running);
        let ask = d.plan.as_ref().is_some_and(|p| p.ask);
        s.set_ask_names(ask);
        if ask {
            let players = d.plan.as_ref().map(|p| p.players()).unwrap_or_default();
            let first = players.iter().position(|p| p.1.trim().is_empty()).or_else(|| players.iter().position(|p| iq_sgwplay::seats::colour_rgb(&p.2).is_none()));
            let states: Vec<i32> = players.iter().enumerate().map(|(k, p)| (p.1.trim().is_empty() as i32) | if first == Some(k) { 2 } else { 0 } | if iq_sgwplay::seats::colour_rgb(&p.2).is_none() { 4 } else { 0 }).collect();
            let colours: Vec<i32> = (0..players.len()).flat_map(|k| d.player_colour_states(k)).collect();
            s.set_player_who(strings(players.iter().map(|p| p.0.clone()).collect()));
            s.set_player_names(strings(players.iter().map(|p| p.1.clone()).collect()));
            s.set_player_states(slint::ModelRc::new(slint::VecModel::from(states)));
            s.set_player_colours(slint::ModelRc::new(slint::VecModel::from(colours)));
            s.set_player_given_words(strings(players.iter().map(|p| match iq_sgwplay::seats::colour_words(&p.2) { "" => "No colour yet".to_string(), w => w.to_string() }).collect()));
            s.set_player_notes(strings((0..players.len()).map(|k| d.plan.as_ref().and_then(|p| p.colour_notes.get(k).cloned()).unwrap_or_default()).collect()));
            s.set_letters_for(d.plan.as_ref().map_or(0, |p| p.letters_for) as i32);
            let rows: Vec<slint::ModelRc<LetterKey>> = d.letter_rows().into_iter().map(|r| slint::ModelRc::new(slint::VecModel::from(r.into_iter().map(|(id, label)| LetterKey { id: id.into(), label: label.into() }).collect::<Vec<_>>()))).collect();
            s.set_letter_rows(slint::ModelRc::new(slint::VecModel::from(rows)));
        }
        s.set_start_why(if self.running { String::new() } else { d.player_blocker().map_or(String::new(), |w| format!("Start is off: {w}")) }.into());
        self.sync_garage(win);
        self.sync_pages(win);
    }

    pub(crate) fn save(&self) {
        if let Some(p) = &self.conf {
            let _ = self.drive.store.save(p);
        }
    }

    fn int_edit(&mut self, name: &str, v: i32) {
        let (w, v) = (self.world.clone(), v as i64);
        let taken = if name == "car" { self.room_cars_taken() } else { vec![] };
        let d = &mut self.drive;
        let idx = v.max(0) as usize;
        match name {
            "track" => d.set_track(&w, idx),
            "mode" => d.set_mode(&w, idx),
            "laps" => d.set_laps(v),
            "ai" => d.set_ai(v),
            "ai-pct" => d.set_ai_pct(v),
            "head-sens" => d.head_sens = (v as i32).clamp(50, 200),
            "wet" => d.set_wet(idx),
            "ai-style" => d.set_ai_style(if v == 1 { "line" } else { "racecraft" }),
            "aggression" => d.set_aggr(v as f64 / 100.0),
            "inc-limit" => d.set_inclim(v),
            "inc-max" => d.set_incmax(v),
            "pit-repairs" => d.set_pit_repairs(idx),
            "carset" => d.set_car_set(&w, if v == 1 { "55" } else { "67" }),
            n if n.starts_with("pcolour:") => {
                if let Ok(k) = n["pcolour:".len()..].parse::<usize>() {
                    d.pick_player_colour(k, idx);
                }
            }
            "letters-for" => d.set_letters_for(idx),
            "car" => {
                if let Some(c) = d.cars(&w).get(idx).filter(|c| !taken.contains(&c.0)) {
                    d.set_player(&w, &c.1.clone());
                }
            }
            "car2" => {
                if let Some(c) = d.cars(&w).get(idx) {
                    d.set_seat_car(&w, 1, &c.1.clone());
                }
            }
            "setup" => {
                if let Some(k) = d.setup_keys(&w).get(idx) {
                    d.set_setup(&w, &k.clone());
                }
            }
            "gearbox" => d.gearbox = idx.min(1),
            "fuel" => d.set_fuel(idx),
            "tyre" => d.set_tyre(&w, if v == 1 { "crossply" } else { "radial" }),
            "gfx-preset" => d.set_gfx_preset(&w, idx),
            "res" | "mirror-detail" | "msaa" => d.set_gfx(&w, name, idx),
            "net-mode" => d.set_net_mode(idx),
            "net-port" => d.set_net_port(v),
            _ => {}
        }
    }

    fn bool_edit(&mut self, name: &str, on: bool) {
        let d = &mut self.drive;
        match name {
            "qual" => d.qual = on,
            "telemetry" | "mute" | "noffb" | "drivelog" | "replay" | "d2" => d.set_pref(name, on),
            "full" => d.full = on,
            "segnames" => d.segnames = on,
            "showfps" => d.show_fps = on,
            "headtracker" => d.head_tracker = on,
            "hud0" => d.hud[0] = on,
            "hud1" => d.hud[1] = on,
            "hud2" => d.hud[2] = on,
            "spect" => d.spect = on,
            _ => {}
        }
    }

    fn start_head_tracker(&mut self) {
        use iq_sgwplay::headtracker as ht;
        let env = ht::Env::from_env();
        let kind = ht::Setting::load(&env).kind;
        match ht::start(&env, kind) {
            Ok(m) => {
                if !m.contains("already") {
                    self.tracker_started = true;
                }
                eprintln!("racer_launcher: {m}");
            }
            Err((ht::EXIT_RUNNING_ELSEWHERE, m)) => eprintln!("racer_launcher: {m} (its poses are used)"),
            Err((_, m)) => eprintln!("racer_launcher: head tracking ({}) not started: {m}", kind.word()),
        }
    }

    pub fn stop_head_tracker(&mut self) {
        if std::mem::take(&mut self.tracker_started) {
            let _ = iq_sgwplay::headtracker::stop(&iq_sgwplay::headtracker::Env::from_env());
        }
    }

    fn start(&mut self) {
        self.world.garage_file = self.garage.as_ref().and_then(|g| g.garage_file_for_launch()).map(|p| p.to_string_lossy().into_owned());
        let exe = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf()));
        if let Some(why) = self.start_blocked() { self.status = why; return; }
        let without = self.drive.net_mode == 1 && self.start_anyway.take().is_some() && self.host_lobby.is_some();
        let room_open = self.room_go && self.drive.net_mode == 1 && self.room_open_left;
        let r = self.drive.launch_engine_seats(&self.world, &self.base_env, &self.here, exe.as_deref());
        match r {
            Err(e) => self.status = e,
            Ok(mut specs) => {
                if without { if let Some(s) = specs.first_mut() { s.env.entry("RACER_NET_FIELD_WAIT".into()).or_insert_with(|| "1".into()); } }
                if room_open { if let Some(s) = specs.first_mut() { s.env.entry("RACER_NET_FIELD_WAIT".into()).or_insert_with(|| "6".into()); } }
                self.host_lobby = None;
                self.save();
                if self.drive.head_tracker {
                    self.start_head_tracker();
                }
                self.stop_game();
                self.start_file = None;
                if !crate::launch::julia_engine(&self.base_env) {
                    let sf = start_file_path();
                    let _ = std::fs::create_dir_all(sf.parent().unwrap_or(std::path::Path::new(".")));
                    let _ = std::fs::remove_file(&sf);
                    if let Some(s) = specs.first_mut() { s.env.insert(crate::startnote::ENV.into(), sf.to_string_lossy().into_owned()); }
                    self.start_file = Some(sf);
                }
                self.start_said = None;
                self.dash.start_note = None;
                for s in specs.iter_mut() { s.env.insert(TEXT_SIZE_ENV.into(), text_size_value(self.text_size())); }
                let mut started = Ok(());
                for (k, spec) in specs.iter().enumerate() {
                    match (self.spawn)(spec) {
                        Ok(child) if k == 0 => self.child = child,
                        Ok(child) => self.seat_children.extend(child),
                        Err(e) => { started = Err(e); break; }
                    }
                }
                match started {
                    Ok(()) => {
                        self.running = true;
                        if let Some(r) = self.replays.as_mut() {
                            r.session_since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs_f64());
                        }
                        self.status = format!("Starting {} at {}... (the game window opens when loading finishes)", if self.drive.mode == 1 { "race" } else { "practice" }, TRACK_NAMES[self.drive.track.min(crate::model::TRACK_MAX)]);
                    }
                    Err(e) => { self.stop_game(); self.status = format!("Could not start the game: {e}") }
                }
            }
        }
    }
}

impl State {
    pub fn stop_game(&mut self) {
        for mut c in self.child.take().into_iter().chain(self.seat_children.drain(..)) {
            if matches!(c.try_wait(), Ok(None)) {
                let _ = c.kill();
            }
            let _ = c.wait();
        }
    }
    pub fn poll_host_race(&mut self) -> bool {
        let d = &self.drive;
        if d.net_mode != 2 || self.running || d.net_host.trim().is_empty() || self.room.is_some() { self.host_probe = None; return false; }
        if self.host_probe.is_none() {
            let mut cfg = racer_net::Config::from_env();
            cfg.password = d.net_pw.trim().to_string();
            self.host_probe = racer_net::SettingsProbe::open(d.net_host.trim(), d.net_port.clamp(1, 65535) as u16, &cfg).ok();
        }
        let text = match self.host_probe.as_mut().and_then(|p| p.tick()) {
            Some(Ok(t)) => t,
            Some(Err(why)) => { let changed = self.drive.host_refusal.as_deref() != Some(why.as_str()); self.drive.host_refusal = Some(why); return changed; }
            None => return false,
        };
        let w = self.world.clone();
        let before = (self.drive.host_race.clone(), self.drive.host_refusal.take());
        self.drive.apply_host_race(&w, &text);
        before.0 != self.drive.host_race || before.1.is_some()
    }

    pub fn poll_host_lobby(&mut self) -> bool {
        let d = &self.drive;
        if d.net_mode != 1 || self.running {
            self.host_lobby = None;
            let changed = !self.drive.joiners.is_empty();
            self.drive.joiners.clear();
            return changed;
        }
        if self.host_lobby.is_none() {
            let mut cfg = racer_net::Config::from_env();
            cfg.password = d.net_pw.trim().to_string();
            self.host_lobby = racer_net::HostLobby::open(d.net_port.clamp(1, 65535) as u16, &cfg).ok();
        }
        let text = racer_net::settings::to_text(&self.drive.race_settings(&self.world));
        let places = self.drive.remote_places();
        let Some(l) = self.host_lobby.as_mut() else { return false };
        l.settings = text;
        l.room_guests = places;
        if !l.tick() { return false; }
        self.drive.joiners = l.joiners();
        true
    }

    fn start_blocked(&mut self) -> Option<String> {
        let d = &self.drive;
        if let Some(why) = d.player_blocker() { return Some(why); }
        if self.room_go { return None; }
        if d.net_mode == 2 && d.host_race.is_none() {
            return Some(match &d.host_refusal { Some(why) => format!("The host refused this computer: {why}"), None => format!("Waiting for the host's race from {}: Start works once its track shows here (the host's Sim Racing must be open).", d.net_host.trim()) });
        }
        if d.net_mode != 1 || self.host_lobby.is_none() { return None; }
        let (ready, idle) = d.joiners_ready();
        let want = d.remote_drivers();
        if ready.len() >= want { self.start_anyway = None; return None; }
        if self.start_anyway.is_some_and(|t| std::time::Instant::now() < t) { return None; }
        self.start_anyway = Some(std::time::Instant::now() + std::time::Duration::from_secs(15));
        let missing = if !idle.is_empty() { format!("{} {} not pressed Start yet", idle.join(" and "), if idle.len() == 1 { "has" } else { "have" }) }
                      else if ready.is_empty() { "nobody has joined yet".to_string() } else { format!("{} of {want} drivers are ready", ready.len()) };
        Some(format!("Not everyone is ready: {missing}. Press Start again to race without waiting (a driver who joins later still gets your race)."))
    }

    pub fn poll_start_note(&mut self) -> bool {
        if self.child.is_none() { return false; }
        let Some(f) = self.start_file.as_deref() else { return false };
        let note = crate::startnote::read(f);
        let line = crate::startnote::launcher_line(note.as_ref(), None, "");
        if line == self.start_said { return false; }
        self.start_said = line.clone();
        self.dash.start_note = line.clone();
        self.dash.dirty = true;
        match line {
            Some(l) => self.status = l,
            None if note.as_ref().is_some_and(|n| n.stage == crate::startnote::Stage::Window) => self.status = "The game is running.".into(),
            None => {}
        }
        true
    }

    pub fn poll_game(&mut self) -> bool {
        self.seat_children.retain_mut(|c| matches!(c.try_wait(), Ok(None)));
        let Some(c) = self.child.as_mut() else { return false };
        match c.try_wait() {
            r @ (Ok(Some(_)) | Err(_)) if self.seat_children.is_empty() => {
                let code = match r { Ok(Some(st)) => st.code().unwrap_or(-1), _ => -1 };
                self.child = None;
                self.running = false;
                if let Some(r) = self.replays.as_mut().filter(|r| r.running) {
                    r.done();
                }
                let race = self.replays.as_mut().and_then(|r| r.session_since.take().map(|since| (r, since)));
                if let Some((r, since)) = race {
                    r.show_latest(Some(since));
                }
                let note = self.start_file.as_deref().and_then(crate::startnote::read);
                let racer_log = iq_common::logs::dir().join("racer.log").display().to_string();
                let line = if self.start_file.is_some() { crate::startnote::launcher_line(note.as_ref(), Some(code), &racer_log) } else { None };
                self.status = line.unwrap_or_else(|| "The game has ended.".into());
                if self.status != "The game has ended." { eprintln!("racer_launcher: {}", self.status); }
                self.dash.start_note = None;
                if let Some(f) = self.start_file.take() { let _ = std::fs::remove_file(f); }
                true
            }
            _ => false,
        }
    }
}

pub(crate) fn press_start(st: &Rc<RefCell<State>>) {
    {
        let mut s = st.borrow_mut();
        if s.drive.telemetry {
            crate::dash_ui::ensure(&mut s.dash, crate::dash_ui::default_port());
        }
    }
    st.borrow_mut().start();
    let open = { let s = st.borrow(); s.drive.telemetry && s.running };
    if open {
        crate::dash_ui::open_window(st);
    }
}

fn script_timer(state: &Rc<RefCell<State>>, win: &Launcher) -> Option<slint::Timer> {
    let text = std::env::var("RACER_LAUNCHER_SCRIPT").ok().filter(|s| !s.trim().is_empty())?;
    let steps: std::collections::VecDeque<String> = text.split(';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    let steps = Rc::new(RefCell::new(steps));
    let next_at = Rc::new(std::cell::Cell::new(std::time::Instant::now()));
    let timer = slint::Timer::default();
    let (st, wk) = (state.clone(), win.as_weak());
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(100), move || {
        if std::time::Instant::now() < next_at.get() { return }
        let Some(step) = steps.borrow_mut().pop_front() else { return };
        let pid = |s: &State| s.child.as_ref().map(|c| c.id().to_string()).unwrap_or_else(|| "none".into());
        match step.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["start"] => {
                press_start(&st);
                let s = st.borrow();
                eprintln!("launcher script: start -> game pid {} ({})", pid(&s), s.status);
            }
            ["stop"] => {
                crate::dash_ui::close_window(&st);
                let before = pid(&st.borrow());
                {
                    let mut s = st.borrow_mut();
                    s.stop_game();
                    s.running = false;
                    s.status = "Stopped.".into();
                }
                eprintln!("launcher script: stop -> ended game pid {before}");
            }
            ["wait", n] => {
                let secs = n.parse::<f64>().unwrap_or(1.0);
                next_at.set(std::time::Instant::now() + std::time::Duration::from_secs_f64(secs));
                eprintln!("launcher script: wait {secs} s");
            }
            ["quit"] => {
                st.borrow_mut().stop_game();
                eprintln!("launcher script: quit");
                let _ = slint::quit_event_loop();
            }
            other => eprintln!("launcher script: unknown step {other:?} (start, stop, wait <s>, quit)"),
        }
        if let Some(w) = wk.upgrade() {
            st.borrow().sync(&w);
        }
    });
    Some(timer)
}

impl App {
    pub fn new(drive: Drive, world: World, base_env: BTreeMap<String, String>, here: PathBuf, conf: Option<PathBuf>, spawn: Spawn) -> App {
        let win = Launcher::new().expect("window");
        win.set_about_text(format!("{}\n\nSim Racing: start, set up and review your racing sessions. Built with Slint (credit below).", iq_common::about::version_line(env!("CARGO_PKG_VERSION"))).into());
        let state = Rc::new(RefCell::new(State { drive, world, base_env, here, conf, spawn, running: false, status: String::new(), garage: None, replays: None, calib: None, controls: None, controls_at: None, last_replay: None, child: None, seat_children: vec![], analyse_asked: None, analysis: Default::default(), dash: Default::default(), pad: crate::padlayer::PadLayer::new(false), tracker_started: false, host_probe: None, host_lobby: None, start_anyway: None, zoom: iq_ui::textzoom::TextZoom::load("racer", RACER_MIN_LAYOUT), full_screen: false, launcher: win.as_weak(), room: None, room_probe: None, room_id: Default::default(), room_go_at: None, room_go: false, room_launch: false, room_open_left: false, room_ready_again: false, room_colour_note: None, room_aids: BTreeMap::new(), room_aid_names: Vec::new(), room_host_racing: false, room_cal_warned: None, room_seat_ctl: None, room_track_before: 0, room_beacon: None, room_beacon_info: Default::default(), help: Default::default(), help_win: Default::default(), start_file: None, start_said: None }));
        let room = crate::netroom::room_for(&state.borrow().drive);
        state.borrow_mut().room = room;
        let z = load_zoom(&state.borrow().drive.store);
        state.borrow_mut().zoom = z;
        {
            let (st, wk) = (state.clone(), win.as_weak());
            slint::Timer::single_shot(std::time::Duration::from_millis(30), move || {
                if let Some(w) = wk.upgrade() {
                    if !julia_text_scale() {
                        st.borrow_mut().zoom.apply(w.window());
                    }
                    st.borrow().sync(&w);
                }
            });
        }
        let (st, wk) = (state.clone(), win.as_weak());
        win.on_toggle_full_screen(move || {
            st.borrow_mut().toggle_full_screen(false);
            if let Some(w) = wk.upgrade() {
                st.borrow().sync(&w);
            }
        });
        state.borrow().sync(&win);
        let g = win.global::<DriveState>();
        let (st, wk) = (state.clone(), win.as_weak());
        g.on_int_edited(move |n, v| {
            st.borrow_mut().int_edit(&n, v);
            if n.starts_with("pcolour:") { st.borrow_mut().status.clear(); }
            st.borrow_mut().follow_drive();
            st.borrow().save();
            if let Some(w) = wk.upgrade() {
                st.borrow().sync(&w);
            }
        });
        let (st, wk) = (state.clone(), win.as_weak());
        g.on_bool_edited(move |n, v| {
            st.borrow_mut().bool_edit(&n, v);
            st.borrow().save();
            if let Some(w) = wk.upgrade() {
                st.borrow().sync(&w);
            }
        });
        let (st, wk) = (state.clone(), win.as_weak());
        g.on_text_edited(move |n, t| {
            {
                let mut s = st.borrow_mut();
                match n.as_str() {
                    "net-host" => s.drive.net_host = t.to_string(),
                    "net-pw" => s.drive.net_pw = t.to_string(),
                    "letter" => { s.drive.letter_key(t.as_str()); s.status.clear(); }
                    n if n.starts_with("pname:") => {
                        if let Ok(k) = n["pname:".len()..].parse::<usize>() {
                            s.drive.set_letters_for(k);
                            s.drive.set_player_name(k, t.as_str());
                            s.status.clear();
                        }
                    }
                    _ => {}
                }
            }
            if let Some(w) = wk.upgrade() {
                st.borrow().sync(&w);
            }
        });
        let (st, wk) = (state.clone(), win.as_weak());
        g.on_start(move || {
            press_start(&st);
            if let Some(w) = wk.upgrade() {
                st.borrow().sync(&w);
            }
        });
        let (st, wk) = (state.clone(), win.as_weak());
        g.on_stop(move || {
            crate::dash_ui::close_window(&st);
            {
                let mut s = st.borrow_mut();
                s.stop_game();
                s.running = false;
                s.status = "Stopped.".into();
            }
            if let Some(w) = wk.upgrade() {
                st.borrow().sync(&w);
            }
        });
        let poll = slint::Timer::default();
        {
            let (st, wk) = (state.clone(), win.as_weak());
            poll.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(500), move || {
                let said = st.borrow_mut().poll_start_note();
                if said { if let Some(w) = wk.upgrade() { st.borrow().sync(&w); } }
                let changed = st.borrow_mut().poll_game();
                let changed = st.borrow_mut().poll_host_race() || changed;
                let changed = st.borrow_mut().poll_host_lobby() || changed;
                if changed {
                    crate::dash_ui::close_window(&st);
                    if let Some(w) = wk.upgrade() {
                        st.borrow().sync(&w);
                    }
                }
            });
        }
        let script = script_timer(&state, &win);
        let pad_timer = crate::padlayer::wire(&state, &win);
        crate::help::wire(&state, &win);
        let room_timer = crate::netroom::wire(&state, &win);
        let app = App { win, state, poll, script, pad_timer, room_timer };
        app.wire_settings();
        crate::analyse_ui::wire(&app.state, &app.win);
        crate::analyse_ui::wire_engine(&app.state, &app.win);
        crate::dash_ui::wire(&app.state, &app.win);
        app
    }
}

pub fn default_car_names() -> Vec<String> {
    crate::model::player_cars().into_iter().map(|c| c.0).collect()
}


fn shown(v: &Val) -> String {
    match v {
        Val::I(i) => i.to_string(),
        Val::F(f) => {
            let t = format!("{f:.3}");
            let t = t.trim_end_matches('0').trim_end_matches('.');
            if t.is_empty() || t == "-" { "0".into() } else { t.to_string() }
        }
        o => o.text(),
    }
}

pub fn garage_rows(g: &Garage) -> Vec<GarageRow> {
    let mut pages: Vec<String> = vec![];
    for s in &g.data.specs {
        let p = s.get("page").map(|p| p.text()).unwrap_or_default();
        if !pages.contains(&p) {
            pages.push(p);
        }
    }
    let mut rows = vec![];
    for page in pages {
        rows.push(GarageRow { kind: "header".into(), label: page.clone().into(), key: "".into(), unit: "".into(), values: strings(vec![]), options: strings(vec![]), cur: 0 });
        for s in g.data.specs.iter().filter(|s| s.get("page").map(|p| p.text()).unwrap_or_default() == page) {
            let key = s["key"].text();
            let mut label = s.get("label").map(|l| l.text()).unwrap_or_else(|| key.replace('_', " "));
            if key.starts_with("farb") {
                label.push_str(" (front)");
            } else if key.starts_with("rarb") {
                label.push_str(" (rear)");
            }
            let unit = s.get("unit").map(|l| l.text()).unwrap_or_default();
            let per_corner = s.get("per").map(|p| p.text()) == Some("corner".into());
            let mut row = GarageRow { kind: "scalar".into(), label: label.into(), key: key.clone().into(), unit: unit.into(), values: strings(vec![]), options: strings(vec![]), cur: 0 };
            if per_corner {
                row.kind = "corner".into();
                row.values = strings(g.k[&key].list().iter().map(shown).collect());
            } else if let Some(n) = key.strip_prefix("gear").and_then(|n| n.parse::<usize>().ok()) {
                let vals = s["values"].flist();
                let cur = g.k["gears"].list().get(n - 1).map(|v| v.f());
                row.kind = "option".into();
                row.options = strings(vals.iter().map(|v| shown(&Val::F(*v))).collect());
                row.cur = cur.and_then(|c| vals.iter().position(|v| (*v - c).abs() < 1e-9)).map_or(-1, |p| p as i32);
            } else if s.contains_key("values") || s.contains_key("options") {
                row.kind = "option".into();
                let opts: Vec<String> = match s.get("options") {
                    Some(o) => o.list().iter().map(|v| v.text()).collect(),
                    None => s["values"].list().iter().map(shown).collect(),
                };
                let cur = &g.k[&key];
                row.cur = if s.contains_key("values") {
                    s["values"].flist().iter().position(|v| (*v - cur.f()).abs() < 1e-9).map_or(-1, |p| p as i32)
                } else {
                    opts.iter().position(|o| *o == cur.text()).map_or(-1, |p| p as i32)
                };
                row.options = strings(opts);
            } else {
                row.values = strings(vec![shown(&g.k[&key])]);
            }
            rows.push(row);
        }
    }
    rows
}

impl State {
    fn sync_garage(&self, win: &Launcher) {
        let Some(g) = &self.garage else { return };
        let s = win.global::<GarageState>();
        s.set_rows(ModelRc::new(VecModel::from(garage_rows(g))));
        s.set_base_text(match &g.choice.name {
            Some(n) => format!("Setup: {n} on the base {}", g.choice.base),
            None => format!("Base setup: {} ({})", g.choice.base, g.session().source),
        }.into());
        s.set_modified(g.is_modified());
        s.set_use_garage(g.use_garage);
        s.set_status(g.status.clone().into());
    }

    fn follow_drive(&mut self) {
        let (d, w) = (&self.drive, &self.world);
        let Some(g) = self.garage.as_mut() else { return };
        let (base, named) = d.setup_choice(w);
        let name = d.setup_key.as_deref().and_then(|k| k.strip_prefix("saved:")).map(|n| n.to_string())
            .or_else(|| d.setup_key.as_deref().and_then(|k| k.strip_prefix("classic:")).map(|p| format!("Classic {}", std::path::Path::new(p).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default())));
        let choice = Choice { base, named: named.filter(|_| name.is_some()), name: name.filter(|_| true) };
        g.car_key = d.player.clone();
        g.track = Some(d.track_key().to_string());
        g.crossply = d.crossply_on(w);
        if choice.base != g.choice.base || choice.named != g.choice.named || choice.name != g.choice.name {
            g.choice = choice;
            g.load_session(true);
        }
    }
}

impl App {
    pub fn attach_garage(&self, garage: Garage) {
        self.state.borrow_mut().garage = Some(garage);
        self.state.borrow_mut().follow_drive();
        self.state.borrow().sync(&self.win);
        let g = self.win.global::<GarageState>();
        let (st, wk) = (self.state.clone(), self.win.as_weak());
        let refresh = move || {
            if let Some(w) = wk.upgrade() {
                st.borrow().sync(&w);
            }
        };
        let (st, r) = (self.state.clone(), refresh.clone());
        g.on_text_edit(move |key, i, text| {
            if let (Some(gar), Ok(v)) = (st.borrow_mut().garage.as_mut(), text.trim().parse::<f64>()) {
                let corner = gar.k.get(key.as_str()).is_some_and(|k| matches!(k, Val::L(_)));
                if corner { gar.set_corner(&key, i as usize, v) } else { gar.set_scalar(&key, v) }
            }
            r();
        });
        let (st, r) = (self.state.clone(), refresh.clone());
        g.on_option_edit(move |key, idx| {
            if let Some(gar) = st.borrow_mut().garage.as_mut() {
                if let Some(n) = key.strip_prefix("gear").and_then(|n| n.parse::<usize>().ok()) {
                    gar.set_gear(n, idx.max(0) as usize)
                } else {
                    gar.set_option(&key, idx.max(0) as usize)
                }
            }
            r();
        });
        let (st, r) = (self.state.clone(), refresh.clone());
        g.on_use_edited(move |on| {
            if let Some(gar) = st.borrow_mut().garage.as_mut() {
                gar.use_garage = on;
            }
            r();
        });
        let (st, r) = (self.state.clone(), refresh.clone());
        g.on_reset(move || {
            if let Some(gar) = st.borrow_mut().garage.as_mut() {
                gar.reset();
            }
            r();
        });
        let (st, r, wk) = (self.state.clone(), refresh.clone(), self.win.as_weak());
        g.on_save(move || {
            let name = wk.upgrade().map(|w| w.global::<GarageState>().get_save_name().to_string()).unwrap_or_default();
            if !name.trim().is_empty() {
                st.borrow_mut().saved_setup(&name);
            }
            r();
        });
        let (st, r, wk) = (self.state.clone(), refresh, self.win.as_weak());
        g.on_import_file(move || {
            let path = wk.upgrade().map(|w| w.global::<GarageState>().get_import_path().to_string()).unwrap_or_default();
            let notes = st.borrow_mut().import_setup(&path);
            if let Some(w) = wk.upgrade() {
                w.global::<GarageState>().set_notes(notes.into());
            }
            r();
        });
    }
}

impl State {
    fn saved_setup(&mut self, name: &str) {
        let Some(g) = self.garage.as_mut() else { return };
        let saved = g.save_named(name, false, None, None);
        self.setup_saved(&saved);
    }
    fn setup_saved(&mut self, saved: &str) {
        self.world.refresh_saved();
        let w = self.world.clone();
        self.drive.select_setup(&w, &format!("saved:{saved}"));
        self.follow_drive();
        self.save();
    }
    fn import_setup(&mut self, path: &str) -> String {
        let Some(g) = self.garage.as_mut() else { return String::new() };
        match g.import_classic_file(std::path::Path::new(path.trim())) {
            Ok(notes) => {
                let name = g.status.split('\'').nth(1).unwrap_or("").to_string();
                self.setup_saved(&name);
                notes.join("\n")
            }
            Err(e) => format!("Could not read {path}: {e}"),
        }
    }
}


fn strings_of<T: ToString>(v: impl IntoIterator<Item = T>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(v.into_iter().map(|x| SharedString::from(x.to_string())).collect::<Vec<_>>()))
}

impl State {
    pub fn text_size(&self) -> f64 {
        if julia_text_scale() { ui_scale(&self.drive.store) } else { self.zoom.zoom as f64 }
    }

    pub fn font_scale(&self) -> f32 {
        if julia_text_scale() { ui_scale(&self.drive.store) as f32 } else { 1.0 }
    }

    pub fn text_step(&mut self, d: i32) {
        if julia_text_scale() {
            step_ui_scale(&mut self.drive.store, d as i64);
            self.save();
            return;
        }
        let before = std::mem::take(&mut self.zoom.note);
        if let Some(w) = self.launcher.upgrade() {
            match d {
                0 => { self.zoom.reset(w.window()); }
                d => { self.zoom.step(d, w.window()); }
            }
        }
        self.apply_dash_zoom();
        if !self.zoom.note.is_empty() {
            self.status = self.zoom.note.clone();
        } else if !before.is_empty() && self.status == before {
            self.status.clear();
        }
    }

    pub fn apply_dash_zoom(&mut self) {
        if julia_text_scale() {
            return;
        }
        let zoom = self.zoom.zoom;
        let crate::dash_ui::DashHolder { window, zoom: dz, .. } = &mut self.dash;
        if let Some(w) = window {
            let z = dz.get_or_insert_with(|| iq_ui::textzoom::TextZoom::load("racer", DASH_MIN_LAYOUT));
            z.zoom = zoom;
            z.apply(w.window());
        }
    }

    pub fn toggle_full_screen(&mut self, dash: bool) -> bool {
        let on = if dash { !self.dash.full_screen } else { !self.full_screen };
        let done = if dash {
            self.dash.window.as_ref().map(|w| full_screen(w.window(), on))
        } else {
            self.launcher.upgrade().map(|w| full_screen(w.window(), on))
        };
        if done.is_some() {
            if dash { self.dash.full_screen = on } else { self.full_screen = on }
            self.status = if on { "Full screen: F11 for a window.".into() } else { "A window: F11 for full screen.".into() };
        }
        on && done.is_some()
    }

    fn sync_pages(&self, win: &Launcher) {
        win.set_ui_scale(self.font_scale());
        win.set_scale_text(format!("{:.0}%", self.text_size() * 100.0).into());
        if let Some(w) = &self.dash.window {
            w.set_ui_scale(self.font_scale());
        }
        let note = if julia_text_scale() || self.zoom.note.is_empty() { String::new() } else { format!(" ({})", self.zoom.note.trim_end_matches('.')) };
        win.global::<SettingsState>().set_text_size_text(format!("Text size {:.0}%{note}", self.text_size() * 100.0).into());
        {
            let ss = win.global::<SettingsState>();
            let rows = self.drive.colour_rows();
            ss.set_colour_names(strings_of(rows.iter().map(|r| r.0.clone())));
            ss.set_colour_words(strings_of(rows.iter().map(|r| match iq_sgwplay::seats::colour_words(&r.1) { "" => "No colour yet".to_string(), w => w.to_string() })));
            ss.set_colour_states(slint::ModelRc::new(slint::VecModel::from(rows.iter().flat_map(|r| self.drive.states_of_row(r)).collect::<Vec<i32>>())));
        }
        if let Some(r) = &self.replays {
            let s = win.global::<ReplayState>();
            s.set_labels(strings_of(r.labels()));
            s.set_index(r.index.map_or(-1, |i| i as i32));
            s.set_latest(r.latest.clone().into());
            s.set_log(r.log.clone().into());
            s.set_progress_value(r.progress.value.max(0) as i32);
            s.set_progress_text(r.progress.format.replace("%p%", &format!("{}%", r.progress.value.max(0))).into());
            s.set_progress_visible(r.progress.visible);
            s.set_watch_enabled(r.watch_enabled);
            s.set_stop_enabled(r.stop_enabled);
            s.set_analyse_enabled(r.analyse_enabled);
        }
        if let Some(c) = &self.calib {
            let s = win.global::<CalState>();
            let j = &c.joy;
            let dev = if j.present { format!("{}   ({} axes, {} buttons)", j.name, j.axes.len(), j.buttons.len()) } else { "No game controller found \u{2014} plug in the stick or wheel.".to_string() };
            let dev = match iq_pad::sdl::seen_line() { Some(seen) => format!("{dev}   \u{2014}   {seen}"), None => dev };
            s.set_device_text(dev.into());
            s.set_using_text(c.using.trim_start_matches("The game will use: ").into());
            let key = crate::calib::STEPS[c.step];
            let device_skip = if ["steer", "throttle", "brake", "clutch"].contains(&key) { "  On the controller: press any button to skip this one." } else if c.reading() && c.step > STEPS_BUTTONS_FROM { "  On the controller: press a button already set for another command to skip this one." } else { "" };
            s.set_instruction(format!("{}{device_skip}", STEP_TEXT[c.step]).into());
            s.set_message(c.capl.clone().into());
            s.set_show_capture(["rest", "sweep", "wheel90"].contains(&key));
            s.set_capture_label(if key == "wheel90" { "Capture" } else { "Next" }.into());
            s.set_show_alt(key == "clutch");
            s.set_show_noclutch(key == "clutch" || (!c.reading() && j.present && c.work.clutch_axis_on(j.axes.len())));
            s.set_show_skip(c.reading());
            s.set_skip_label("Skip this one".into());
            s.set_show_back(c.reading() && c.step > 1);
            s.set_done(key == "done");
            s.set_axes(ModelRc::new(VecModel::from(j.axes.iter().map(|x| *x as f32).collect::<Vec<_>>())));
            s.set_buttons_text(format!("buttons held: {}", j.buttons.iter().enumerate().filter(|(_, v)| **v != 0).map(|(i, _)| (i + 1).to_string()).collect::<Vec<_>>().join(" ")).into());
            let (st, th, br, cl, up, dn) = c.work.apply(&j.axes, &j.buttons);
            s.set_preview_text(format!("steer {st:+.2}  throttle {th:.2}  brake {br:.2}  clutch {cl:.2}   shift: up {} down {}", if up { "v" } else { "." }, if dn { "v" } else { "." }).into());
            let m = &c.work;
            s.set_summary(format!("steer ax{}  thr ax{}  brk ax{}  clutch {}  up b{} dn b{}", m.steer.axis, m.throttle.axis, m.brake.axis,
                if m.clutch.axis != 0 { format!("ax{}", m.clutch.axis) } else if m.clutch_btn != 0 { format!("btn{}", m.clutch_btn) } else { "none".into() }, m.up_btn, m.dn_btn).into());
            s.set_profiles(strings_of(c.profiles.iter().map(|p| p.0.clone())));
            if let Some(t) = self.controls_at.as_ref().and_then(|(d, _)| crate::controls::using_text(d)) { s.set_using_text(t.into()); }
        }
        {
            let s = win.global::<CalState>();
            s.set_panel_open(self.controls.is_some());
            if let Some(c) = self.controls.as_ref() {
                let left = c.capture_left_s();
                let rows: Vec<CtlRow> = c.rows().iter().map(|r| {
                    let b = r.bar.unwrap_or(iq_pad::bind::Bar { v: 0.0, lo: -1.0, mid: 0.0, hi: 1.0, marks: false });
                    let value = match (r.busy, &r.id, left) {
                        (true, iq_pad::bind::RowId::Cmd(_), Some(n)) => format!("Press the button or move the control now... {n} s (Esc or Cancel stops)"),
                        _ => r.value.clone(),
                    };
                    CtlRow { label: r.label.clone().into(), value: value.into(), act: r.act.clone().into(), adjustable: r.adjustable, clearable: r.clearable, heading: r.heading, busy: r.busy,
                             has_bar: r.bar.is_some(), v: b.v, lo: b.lo, mid: b.mid, hi: b.hi, marks: b.marks }
                }).collect();
                set_rows_in_place(&s.get_rows(), rows, |m| s.set_rows(m));
                let pr = &c.1;
                let last = crate::controls::profiles::last(&pr.dir);
                let list: Vec<CtlProfile> = crate::controls::profiles::list(&pr.dir).into_iter().map(|p| CtlProfile {
                    last: last.as_deref() == Some(p.name.as_str()), when: crate::controls::profiles::when(p.saved).into(),
                    info: (if p.devices == 1 { "1 controller".to_string() } else { format!("{} controllers", p.devices) }).into(), name: p.name.into() }).collect();
                set_rows_in_place(&s.get_saved_profiles(), list, |m| s.set_saved_profiles(m));
                use crate::controls::Dialog;
                let (k, text, name) = match &pr.dialog {
                    Dialog::None => (0, String::new(), None),
                    Dialog::SaveAs(n) => (1, "Save these controls as:".to_string(), Some(n.clone())),
                    Dialog::Rename(f, n) => (2, format!("Rename \"{f}\" to:"), Some(n.clone())),
                    Dialog::Delete(n) => (3, format!("Delete the profile \"{n}\"?"), None),
                };
                s.set_dialog(k);
                s.set_dialog_text(text.into());
                if let Some(n) = name { if s.get_dialog_name().as_str() != n { s.set_dialog_name(n.into()); } }
                s.set_profile_note(pr.note.clone().into());
            }
        }
    }
}

impl App {
    pub fn attach_replays(&self, dir: &std::path::Path) {
        self.attach_replays_also(dir, vec![]);
    }
    pub fn attach_replays_also(&self, dir: &std::path::Path, also: Vec<std::path::PathBuf>) {
        self.state.borrow_mut().replays = Some(Replays::new(dir).with_also(also));
        self.state.borrow().sync(&self.win);
        let g = self.win.global::<ReplayState>();
        let mk = |f: Rc<dyn Fn(&mut State)>| {
            let (st, wk) = (self.state.clone(), self.win.as_weak());
            move || {
                f(&mut st.borrow_mut());
                if let Some(w) = wk.upgrade() {
                    st.borrow().sync(&w);
                }
            }
        };
        g.on_selected({
            let st = self.state.clone();
            let wk = self.win.as_weak();
            move |i| {
                if let Some(r) = st.borrow_mut().replays.as_mut() {
                    r.select(i.max(0) as usize);
                }
                if let Some(w) = wk.upgrade() {
                    st.borrow().sync(&w);
                }
            }
        });
        g.on_refresh(mk(Rc::new(|s: &mut State| {
            if let Some(r) = s.replays.as_mut() {
                r.refresh();
            }
        })));
        g.on_watch(mk(Rc::new(|s: &mut State| {
            let (base, here, store) = (s.base_env.clone(), s.here.clone(), s.drive.store.clone());
            let Some(r) = s.replays.as_mut() else { return };
            if r.running {
                return;
            }
            let spec = if r.current_is_jrt() {
                let exe = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf()));
                let window = s.drive.window_args(&s.world);
                s.replays.as_mut().unwrap().watch_jrt(&base, exe.as_deref(), &window)
            } else { r.watch(&base, &here, &store) };
            if let Some(mut spec) = spec {
                s.stop_game();
                spec.env.insert(TEXT_SIZE_ENV.into(), text_size_value(s.text_size()));
                match (s.spawn)(&spec) {
                    Ok(child) => s.child = child,
                    Err(e) => {
                        let r = s.replays.as_mut().unwrap();
                        r.output(&format!("Could not start the game: {e}"), 0.0);
                        r.done();
                    }
                }
                s.last_replay = Some(spec);
            }
        })));
        g.on_stop(mk(Rc::new(|s: &mut State| {
            s.stop_game();
            if let Some(r) = s.replays.as_mut() {
                r.done();
            }
        })));
        g.on_analyse({
            let (st, wk) = (self.state.clone(), self.win.as_weak());
            move || {
                let path = {
                    let mut s = st.borrow_mut();
                    let p = s.replays.as_ref().filter(|r| r.analyse_enabled).and_then(|r| r.current_jrt());
                    s.analyse_asked = p.clone();
                    p
                };
                let (Some(path), Some(w)) = (path, wk.upgrade()) else { return };
                match crate::analyse_ui::open(&st, &w, &path) {
                    Ok(()) => w.set_page("analyse".into()),
                    Err(e) => {
                        if let Some(r) = st.borrow_mut().replays.as_mut() {
                            r.output(&format!("Could not read {}: {e}", path.display()), 0.0);
                        }
                        st.borrow().sync(&w);
                    }
                }
            }
        });
    }

    pub fn attach_calibration(&self, paths: crate::calib::CalPaths, default_match: &str, date: &str) {
        self.state.borrow_mut().controls_at = paths.conf.parent().map(|d| (d.to_path_buf(), default_match.to_string()));
        self.state.borrow_mut().calib = Some(Calibrator::new(paths, default_match, date));
        self.state.borrow().sync(&self.win);
        let g = self.win.global::<CalState>();
        let mk = |f: Rc<dyn Fn(&mut Calibrator)>| {
            let (st, wk) = (self.state.clone(), self.win.as_weak());
            move || {
                if let Some(c) = st.borrow_mut().calib.as_mut() {
                    f(c);
                }
                if let Some(w) = wk.upgrade() {
                    st.borrow().sync(&w);
                }
            }
        };
        g.on_start(mk(Rc::new(|c| {
            if !c.start_wizard() {
                c.capl = "No game controller found: plug in the stick or wheel, wait a second and try again.".into();
            }
        })));
        g.on_restart(mk(Rc::new(|c| {
            if !c.restart_wizard() {
                c.capl = "No game controller found: plug in the stick or wheel, wait a second and try again.".into();
            }
        })));
        g.on_capture(mk(Rc::new(|c| c.capture())));
        g.on_skip(mk(Rc::new(|c| c.skip_this())));
        g.on_back(mk(Rc::new(|c| c.back())));
        g.on_noclutch(mk(Rc::new(|c| c.no_clutch())));
        g.on_alt(mk(Rc::new(|c| c.clutch_use_button())));
        g.on_save(mk(Rc::new(|c| c.save())));
        g.on_autodetect_chosen(mk(Rc::new(|c| c.set_autodetect())));
        let ctl = |f: Rc<dyn Fn(&mut crate::controls::Screen)>| {
            let (st, wk) = (self.state.clone(), self.win.as_weak());
            move || {
                if let Some(c) = st.borrow_mut().controls.as_mut() { f(c); }
                if let Some(w) = wk.upgrade() { st.borrow().sync(&w); }
            }
        };
        let (st, wk) = (self.state.clone(), self.win.as_weak());
        g.on_open_panel(move |on| {
            {
                let mut s = st.borrow_mut();
                s.controls = None;
                if on {
                    if let Some((d, m)) = s.controls_at.clone() {
                        let preferred = crate::calib::load_meta(&d.join("joystick.conf")).get("device").cloned().unwrap_or_default();
                        s.controls = Some(crate::controls::Screen::open(std::path::Path::new("/dev/input"), &d, &preferred, &m));
                    }
                }
            }
            if let Some(w) = wk.upgrade() { st.borrow().sync(&w); }
        });
        let (st, wk) = (self.state.clone(), self.win.as_weak());
        let today = date.to_string();
        g.on_row_act(move |i| {
            if let Some(c) = st.borrow_mut().controls.as_mut() {
                let i = i.max(0) as usize;
                let rows = c.rows();
                match rows.get(i).map(|r| (r.id.clone(), r.busy)) {
                    Some((iq_pad::bind::RowId::Save, _)) if !c.panel.busy() && c.panel.wizard.is_none() => c.ask_save_name(&today),
                    Some((iq_pad::bind::RowId::Cmd(_), false)) if rows.iter().any(|r| r.busy && matches!(r.id, iq_pad::bind::RowId::Cmd(_))) => { c.act(i); c.act(i); }
                    _ => { c.act(i); }
                }
            }
            if let Some(w) = wk.upgrade() { st.borrow().sync(&w); }
        });
        let (st, wk) = (self.state.clone(), self.win.as_weak());
        g.on_dialog_edited(move |t| { if let Some(c) = st.borrow_mut().controls.as_mut() { c.set_dialog_name(t.as_str()); } let _ = wk.upgrade(); });
        g.on_dialog_ok(ctl(Rc::new(|c| { c.dialog_ok(); })));
        g.on_dialog_cancel(ctl(Rc::new(|c| { c.dialog_cancel(); })));
        let pick = |f: Rc<dyn Fn(&mut crate::controls::Screen, String)>| {
            let (st, wk) = (self.state.clone(), self.win.as_weak());
            move |i: i32| {
                if let Some(c) = st.borrow_mut().controls.as_mut() {
                    if let Some(p) = crate::controls::profiles::list(&c.1.dir).get(i.max(0) as usize) { f(c, p.name.clone()); }
                }
                if let Some(w) = wk.upgrade() { st.borrow().sync(&w); }
            }
        };
        g.on_profile_load(pick(Rc::new(|c, n| { c.load_profile(&n); })));
        g.on_profile_rename(pick(Rc::new(|c, n| { c.1.dialog = crate::controls::Dialog::Rename(n.clone(), n); })));
        g.on_profile_delete(pick(Rc::new(|c, n| { c.1.dialog = crate::controls::Dialog::Delete(n); })));
        let (st, wk) = (self.state.clone(), self.win.as_weak());
        g.on_row_adjust(move |i, d| { if let Some(c) = st.borrow_mut().controls.as_mut() { c.adjust(i.max(0) as usize, d); } if let Some(w) = wk.upgrade() { st.borrow().sync(&w); } });
        let (st, wk) = (self.state.clone(), self.win.as_weak());
        g.on_row_clear(move |i| { if let Some(c) = st.borrow_mut().controls.as_mut() { c.clear(i.max(0) as usize); } if let Some(w) = wk.upgrade() { st.borrow().sync(&w); } });
        g.on_escape(ctl(Rc::new(|c| { if !c.dialog_cancel() { c.escape(); } })));
        let (st, wk) = (self.state.clone(), self.win.as_weak());
        g.on_use_profile(move |i| {
            if let Some(c) = st.borrow_mut().calib.as_mut() {
                c.use_profile(i.max(0) as usize);
            }
            if let Some(w) = wk.upgrade() {
                st.borrow().sync(&w);
            }
        });
    }

    pub fn start_joy_reader(&self, mut reader: crate::evdev::Reader) -> slint::Timer {
        let (st, wk) = (self.state.clone(), self.win.as_weak());
        let mut last: Option<Joy> = None;
        let timer = slint::Timer::default();
        timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(33), move || {
            let joy = reader.read();
            let wizard = st.borrow_mut().calib.as_mut().is_some_and(|c| joy_tick(c, &joy));
            let wizard = st.borrow_mut().controls.as_mut().is_some_and(|c| c.tick()) || wizard;
            if wizard || last.as_ref() != Some(&joy) {
                if let Some(w) = wk.upgrade() { st.borrow().sync(&w); }
            }
            last = Some(joy);
        });
        timer
    }

    pub fn controls_tick(&self) {
        let changed = self.state.borrow_mut().controls.as_mut().is_some_and(|c| c.tick());
        if changed { self.state.borrow().sync(&self.win); }
    }
    pub fn sync_now(&self) { self.state.borrow().sync(&self.win); }

    pub fn feed_joy(&self, joy: &Joy) {
        if let Some(c) = self.state.borrow_mut().calib.as_mut() {
            c.frame(joy);
        }
        self.state.borrow().sync(&self.win);
    }

    pub fn wire_settings(&self) {
        let step = |st: &Rc<RefCell<State>>, wk: &slint::Weak<Launcher>, d: i32| {
            st.borrow_mut().text_step(d);
            if let Some(w) = wk.upgrade() {
                st.borrow().sync(&w);
            }
        };
        let (st, wk) = (self.state.clone(), self.win.as_weak());
        self.win.global::<SettingsState>().on_text_size(move |d| step(&st, &wk, d));
        let (st, wk) = (self.state.clone(), self.win.as_weak());
        self.win.global::<SettingsState>().on_pick_colour(move |row, c| {
            st.borrow_mut().drive.set_row_colour(row.max(0) as usize, c.max(0) as usize);
            if let Some(w) = wk.upgrade() {
                st.borrow().sync(&w);
            }
        });
        let (st, wk) = (self.state.clone(), self.win.as_weak());
        self.win.global::<SettingsState>().on_forget_colour(move |row| {
            st.borrow_mut().drive.forget_row_colour(row.max(0) as usize);
            if let Some(w) = wk.upgrade() {
                st.borrow().sync(&w);
            }
        });
        let (st, wk) = (self.state.clone(), self.win.as_weak());
        self.win.on_text_size(move |d| step(&st, &wk, d));
    }
}

const STEPS_BUTTONS_FROM: usize = 7;

pub fn joy_tick(c: &mut Calibrator, joy: &Joy) -> bool {
    let before = (c.step, c.capl.clone());
    c.frame(joy);
    before != (c.step, c.capl.clone())
}

fn set_rows_in_place<T: Clone + PartialEq + 'static>(cur: &ModelRc<T>, rows: Vec<T>, set: impl FnOnce(ModelRc<T>)) {
    use slint::Model as _;
    let Some(vm) = cur.as_any().downcast_ref::<VecModel<T>>() else { set(ModelRc::new(VecModel::from(rows))); return };
    while vm.row_count() > rows.len() { vm.remove(vm.row_count() - 1); }
    for (i, r) in rows.into_iter().enumerate() {
        if i < vm.row_count() { if vm.row_data(i).as_ref() != Some(&r) { vm.set_row_data(i, r); } } else { vm.push(r); }
    }
}

pub fn replay_name(file: &str) -> String {
    replay_label(file)
}
