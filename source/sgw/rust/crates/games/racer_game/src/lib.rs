// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod aids;
pub mod files;
pub mod fx;
pub mod stream;
pub mod replay;
use racer_session::Session;
use racer_sim::trace::Frame;
use racer_sim::world::{Input, World};
use racer_view::input::{PlayerInput, ShiftGate};
use racer_view::live::WorldSource;
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub enum Driver {
    Person,
    Auto,
    Recorded(Arc<Vec<Frame>>),
}

#[derive(Clone, Debug, Default)]
pub struct Watch {
    pub focus: usize, pub next: bool,
    pub drive: Option<racer_view::live::FocusDrive>,
    pub eng: Option<(usize, racer_phys::enginetemp::EngineTemp, f64, f64)>,
    pub set55: bool,
}

pub fn follow_label(name: &str, car: &str) -> String {
    let name = name.trim();
    let (n, inner) = match name.rsplit_once(" (") { Some((n, c)) if c.ends_with(')') => (n.trim(), c.trim_end_matches(')')), _ => (name, "") };
    let car = if car.trim().is_empty() { inner } else { car.trim() };
    iq_sgwplay::seats::window_label(n, &racer_build::field::car_display(car))
}

pub fn throttle_guess(v0: f64, v: f64, dt: f64) -> f64 {
    if !(dt > 0.0) { return 0.35; }
    let a = (v - v0) / dt;
    if a > 0.3 { 1.0 } else if a < -1.0 { 0.0 } else { 0.35 }
}

pub fn rank_in(w: &racer_sim::world::World, focus: usize) -> racer_sim::world::Rank {
    let ex = |k: &str| w.extra.iter().find(|e| e.0 == k).map(|e| e.1);
    let stand: Vec<(i64, f64)> = (1..).map_while(|k| Some((ex(&format!("rc.stand_id_{k}"))? as i64, ex(&format!("rc.stand_pp_{k}"))?))).collect();
    match stand.iter().position(|e| e.0 == focus as i64) {
        Some(p) => racer_sim::world::Rank::Of { pos: p + 1, field: stand.len(), laps: stand[p].1.floor().max(0.0) as i64 },
        None => racer_sim::world::Rank::Hidden,
    }
}

impl Watch {
    pub fn cars(s: &Session) -> Vec<usize> {
        let nai = s.ai.len();
        let mut v: Vec<usize> = s.net.as_ref().map(|n| { let mut ids: Vec<u8> = n.drawn.iter().filter(|d| d.id < racer_net::AI_ID0).map(|d| d.id).collect(); ids.sort(); ids.into_iter().map(|id| nai + id as usize).collect() }).unwrap_or_default();
        v.extend(1..=nai);
        v
    }

    pub fn pick(&mut self, cars: &[usize]) -> usize {
        if cars.is_empty() { return 0; }
        let at = cars.iter().position(|c| *c == self.focus);
        self.focus = match (at, self.next) { (Some(i), true) => cars[(i + 1) % cars.len()], (Some(_), false) => self.focus, (None, _) => cars[0] };
        self.next = false;
        self.focus
    }
}

pub struct SessionSource {
    pub watch: Option<Watch>,
    pub session: Session,
    pub driver: Driver,
    gate: ShiftGate,
    pub auto: bool,
    ticks: u64,
    step_time: Duration,
    worst: Duration,
    pub last_input: Input,
    pub rebuild: Option<Box<dyn Fn() -> Result<Session, String>>>,
    pub start_lights: Option<bool>,
    pub restarts: u32,
    pub fx: Option<fx::FxRig>,
    pub result_dir: Option<(std::path::PathBuf, String)>,
    pub rec: Option<files::Recorder>,
    pub stream: Option<stream::Streamer>,
    pub practice_over: bool,
    stop_t: Option<f64>,
    pub auto_button: Option<String>,
    pub replay_button: Option<String>,
    pub net: bool,
    ai: AiDrive,
    note: Option<(String, u64)>,
    recover_at: Option<f64>,
    pub aids: Option<aids::RaceAids>,
    pub aids_off: bool,
    aids_kept_auto: Option<bool>,
    gears_at: Option<f64>,
    pub auto_clutch: bool,
}

fn shot_steer() -> Option<(f64, f64)> {
    static V: std::sync::OnceLock<Option<(f64, f64)>> = std::sync::OnceLock::new();
    *V.get_or_init(|| std::env::var("RACER_SHOT_STEER").ok().and_then(|s| { let (a, b) = s.split_once(',')?; Some((a.trim().parse().ok()?, b.trim().parse().ok()?)) }))
}

pub fn auto_is_aidrive() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| std::env::var("RACER_AUTO_DRIVER").map_or(true, |v| v != "measure")) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AiDrive { Off, Counting(u32), On }
pub const AI_COUNTDOWN_TICKS: u32 = 180;
pub const NOTICE_TICKS: u64 = 180;

impl SessionSource {
    fn watch_view(&mut self) {
        let Some(w) = self.watch.as_mut() else { return };
        let cars = Watch::cars(&self.session);
        let focus = w.pick(&cars);
        let nai = self.session.ai.len();
        let name = if focus > nai { self.session.net.as_ref().map(|n| n.name_of((focus - nai) as u8)).unwrap_or_default() } else { self.session.names().get(focus).cloned().unwrap_or_default() };
        let id = if focus > nai { (focus - nai) as u8 } else { racer_net::AI_ID0 + (focus as u8).saturating_sub(1) };
        let d = self.session.net.as_ref().and_then(|n| n.drawn.iter().find(|d| d.id == id)).copied();
        let (v, steer) = d.map_or((0.0, 0.0), |d| (d.v.abs(), d.steer));
        let (rpm, gear) = replay::gear_rpm(v);
        let t = self.session.player.car.t;
        w.eng = match (self.session.eng.as_ref().map(|e| (e.spec, e.ta)), w.eng.take()) {
            (Some(_), Some((f, mut e, v0, t0))) if f == focus => { if t > t0 { e.step(rpm, throttle_guess(v0, v, t - t0), v, t - t0); } Some((f, e, v, t)) }
            (Some((spec, ta)), _) if focus >= 1 => Some((focus, racer_phys::enginetemp::EngineTemp::new(spec, ta, false), v, t)),
            _ => None,
        };
        let engine_c = w.eng.as_ref().map(|e| (e.1.water(), e.1.oil()));
        w.drive = (focus >= 1).then_some(racer_view::live::FocusDrive { steer, rpm, gear, v, auto: focus <= nai, engine_c });
        let rank = rank_in(&self.session.world, focus);
        let world = &mut self.session.world;
        world.view.focus = focus;
        world.view.rank = rank;
        if focus >= 1 { world.view.engine_c = engine_c; }
        let car = if focus > nai { d.map(|d| files::set_car(w.set55, d.car)).unwrap_or_default() } else { String::new() };
        let rgb = if focus > nai { self.session.net.as_ref().and_then(|n| n.colour_of(id)).and_then(|k| iq_sgwplay::seats::colour_rgb(&k)) } else { None };
        world.view.follow = Some(if focus >= 1 { (follow_label(&name, &car), rgb) } else { (String::new(), None) });
        world.you.y -= 1000.0;
        if world.view.net_wait.is_none() { world.view.net_wait = Some(format!("WATCHING {}  (C: next car)", if name.trim().is_empty() { format!("car {focus}") } else { name })); }
    }

    pub fn new(session: Session, driver: Driver) -> SessionSource {
        SessionSource { watch: None, session, driver, gate: ShiftGate::default(), auto: true, ticks: 0, step_time: Duration::ZERO, worst: Duration::ZERO, last_input: Input { throttle: 0.0, brake: 0.0, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true }, rebuild: None, start_lights: None, restarts: 0, fx: None, result_dir: None, rec: None, stream: None, practice_over: false, stop_t: None, auto_button: None, replay_button: None, net: false, ai: AiDrive::Off, note: None,
            recover_at: std::env::var("RACER_RECOVER_AT").ok().and_then(|v| v.parse::<f64>().ok()), aids: None, aids_off: false, aids_kept_auto: None,
            gears_at: std::env::var("RACER_GEARS_TOGGLE_AT").ok().and_then(|v| v.parse::<f64>().ok()), auto_clutch: false }
    }

    pub fn say_for(&mut self, text: impl Into<String>, ticks: u64) { self.note = Some((text.into(), self.ticks + ticks)); }
    pub fn say(&mut self, text: impl Into<String>) { self.say_for(text, NOTICE_TICKS); }
    pub fn brief_note(&self) -> Option<String> { self.note.as_ref().filter(|n| self.ticks < n.1).map(|n| n.0.clone()) }
    pub fn ai_state(&self) -> AiDrive { self.ai }

    pub fn sim_input(&mut self, inp: &PlayerInput) -> Input {
        let mut p = inp.clone();
        if p.toggle_auto {
            if self.aids_ruled_off() && !self.auto { self.say(format!("{}: automatic shifting stays off", aids::RULE_NOTE)); }
            else { self.auto = !self.auto; self.say(if self.auto { "Automatic shifting on" } else { "Automatic shifting off" }); }
        }
        let s = &self.session;
        let (gear, rpm, ng, now) = (s.gear(), s.rpm(), s.ngears(), s.player.car.t + s.start_held_secs());
        self.gate.auto_clutch = self.auto_clutch;
        self.gate.apply(now, &mut p, self.auto, gear, rpm, ng, |g| s.rpm_in_gear(g));
        p.to_sim(self.auto)
    }

    pub fn step_ms(&self) -> (f64, f64) { (1000.0 * self.step_time.as_secs_f64() / self.ticks.max(1) as f64, 1000.0 * self.worst.as_secs_f64()) }
    pub fn ticks(&self) -> u64 { self.ticks }

    pub fn aids_ruled_off(&self) -> bool { self.aids.as_ref().map_or(self.aids_off && self.session.net.is_some(), |a| a.rule_off) }

    fn aids_tick(&mut self) {
        let Some(n) = self.session.net.as_mut() else { return };
        let (host, me) = (n.ishost, n.my_id());
        let a = self.aids.get_or_insert_with(|| aids::RaceAids::new(host, me, self.aids_off));
        a.me = me;
        let mut ids: BTreeSet<u8> = n.link.aid_table().keys().copied().collect();
        ids.extend(n.link.roster.keys().copied());
        ids.insert(me);
        if !host { ids.insert(1); }
        let rgb = |c: Option<String>| c.and_then(|k| iq_sgwplay::seats::colour_rgb(&k)).map_or([200, 200, 200], |c| [c.0, c.1, c.2]);
        let people: Vec<(u8, String, [u8; 3])> = ids.into_iter().filter(|id| *id >= 1 && *id < racer_net::AI_ID0).map(|id| (id, n.name_of(id), rgb(n.colour_of(id)))).collect();
        let t = self.session.player.car.t;
        let ruled = a.rule_off;
        if ruled {
            if self.auto { self.aids_kept_auto.get_or_insert(true); self.auto = false; }
            if self.ai != AiDrive::Off && matches!(self.driver, Driver::Person) { self.ai = AiDrive::Off; self.note = Some((format!("{}: you are driving", aids::RULE_NOTE), self.ticks + NOTICE_TICKS)); }
        } else if let Some(k) = self.aids_kept_auto.take() { self.auto = k; }
        let ai = match self.driver { Driver::Person => self.ai == AiDrive::On, Driver::Auto => true, Driver::Recorded(_) => false };
        let mine = a.mine(self.auto, ai, t);
        let moment = aids::moment(self.session.race.laps, t, self.session.race.green_t);
        let n = self.session.net.as_mut().unwrap();
        a.tick(&mut n.link, &mine, t, &moment, &people);
        if a.rule_off != ruled { self.aids_tick(); }
    }

    pub fn aids_report(&self) -> String { self.aids.as_ref().map_or(String::new(), |a| a.report_text(self.session.player.car.t)) }
}

impl WorldSource for SessionSource {
    fn people(&self) -> Option<racer_view::live::People> {
        if !self.net { return None; }
        let n = self.session.net.as_ref()?;
        let (nai, me) = (self.session.ai.len(), n.my_id());
        let rgb = |c: Option<String>| c.and_then(|k| iq_sgwplay::seats::colour_rgb(&k));
        let drivers = (1..=racer_session::session::NET_SLOTS as u8).filter(|id| *id != me).map(|id| (nai + id as usize - 1, n.name_of(id), rgb(n.colour_of(id)))).collect();
        Some(racer_view::live::People { drivers, mine: rgb(n.colour_of(me)) })
    }
    fn step(&mut self, input: &PlayerInput) -> &World {
        let host_restarted = self.session.net_restart_due();
        if (input.restart && self.session.net_may_restart()) || host_restarted {
            if let Some(f) = &self.rebuild {
                match f() { Ok(mut s) => { if let Some(r) = self.rec.as_mut() { r.flush(true); } s.take_net_from(&mut self.session); if let Some(a) = self.start_lights { s.set_start_lights(a); } self.session = s; if let Some(x) = self.session.x55.as_mut() { x.cold_drums(); } self.restarts += 1; if self.ai != AiDrive::Off { self.ai = AiDrive::Off; self.say("You are driving"); } if let Some(x) = self.fx.as_mut() { x.new_session(); }
                                eprintln!("racer: restart: the session is reset on the same track{}", if host_restarted { " (the host restarted the race)" } else { "" }); }
                            Err(e) => { eprintln!("racer: restart failed: {e}"); if host_restarted { self.session.net_skip_round(); } } }
            } else if host_restarted { self.session.net_skip_round(); }
        }
        self.session.end_practice = self.session.net_practice_end(input.end_practice);
        let hook = self.recover_at.is_some_and(|t| self.session.player.car.t >= t);
        if hook { self.recover_at = None; }
        let gears_hook = self.gears_at.is_some_and(|t| self.session.player.car.t >= t);
        let mut input = std::borrow::Cow::Borrowed(input);
        if gears_hook { self.gears_at = None; input.to_mut().toggle_auto = true; if !matches!(self.driver, Driver::Person) { self.auto = !self.auto; } }
        let input: &PlayerInput = &input;
        if (input.recover || hook) && self.aids_ruled_off() && self.session.net.is_some() {
            self.say(format!("{}: no Shift+R in this race (R-restarts are the host's)", aids::RULE_NOTE));
            eprintln!("racer: recover: refused, the host has turned aids off");
        } else if input.recover || hook {
            if let Some(a) = self.aids.as_mut() { a.recover_until = self.session.player.car.t + aids::RECOVER_SHOW_S; }
            if !self.session.recover() { eprintln!("racer: recover: refused, a wheel has come off (R restarts)"); }
            else if self.session.pad.is_some() { eprintln!("racer: recover: a fresh car in the pit at the pad's centre"); } else { eprintln!("racer: recover: back on the road at the lap position"); }
        }
        let sim = match &self.driver {
            Driver::Person => {
                if input.toggle_ai { match self.ai {
                    AiDrive::Off if self.aids_ruled_off() => { self.say(format!("{}: no AI driver", aids::RULE_NOTE)); }
                    AiDrive::Off => { self.ai = AiDrive::Counting(AI_COUNTDOWN_TICKS); }
                    _ => { self.ai = AiDrive::Off; self.say("You are driving"); }
                } }
                if let AiDrive::Counting(n) = self.ai {
                    if n <= 1 { self.ai = AiDrive::On; self.say("AI driver is driving: press its button or P to take over"); }
                    else { self.ai = AiDrive::Counting(n - 1); if n % 60 == 0 { self.say_for(format!("AI driver takes over in {} s", n / 60), 61); } }
                }
                self.session.aid.on = self.ai == AiDrive::On;
                if self.ai == AiDrive::On { self.session.autodrive_next() } else { self.sim_input(input) }
            }
            Driver::Auto => {
                self.session.aid.on = auto_is_aidrive();
                let mut i = self.session.autodrive_next();
                if let Some((t0, st)) = shot_steer() { if self.session.player.car.t >= t0 { i.steer = st; } }
                i
            }
            Driver::Recorded(fr) => {
                let f = &fr[self.session.next_frame() % fr.len()]; let g = |n: &str| f.get(n).unwrap_or(0.0);
                Input { throttle: g("in.throttle"), brake: g("in.brake"), steer: g("in.steer"), clutch: g("in.clutch"), shift_up: g("in.shift_up") != 0.0,
                        shift_down: g("in.shift_down") != 0.0, autoshift: g("in.autoshift") != 0.0 }
            }
        };
        let sim = if self.watch.is_some() { Input { throttle: 0.0, brake: 1.0, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true } } else { sim };
        if (input.shift_up || input.shift_down) && self.session.start_holding() { self.session.start_arm(); }
        let t0 = Instant::now();
        self.last_input = sim.clone();
        self.session.want_ffb = self.fx.as_ref().map_or(false, |x| x.wants_ffb());
        self.session.step(&sim);
        { let (t, v) = (self.session.player.car.t, self.session.player.car.v); let live = self.session.opts.practice || self.session.race.go; self.stop_t = if live && v < 0.5 { self.stop_t.or(Some(t)) } else { None }; }
        if self.session.net_join_timeout() { eprintln!("racer: {}", racer_session::netrace::NO_HOST_TEXT); std::process::exit(1); }
        let d = t0.elapsed();
        self.aids_tick();
        self.ticks += 1; self.step_time += d; if d > self.worst { self.worst = d; }
        if let Some(x) = self.fx.as_mut() { x.tick(&mut self.session, &sim); }
        let held = self.session.start_holding();
        if let Some(r) = self.rec.as_mut().filter(|_| !held) { r.sample(&self.session, &sim, self.session.rst_last); }
        if let Some(x) = self.stream.as_mut().filter(|_| !held) { x.step(&self.session, &sim); }
        self.watch_view();
        &self.session.world
    }
    fn hot_key(&mut self, name: &str) { if let Some(x) = self.stream.as_mut() { x.key(name); } }
    fn focus_drive(&self) -> Option<racer_view::live::FocusDrive> { self.watch.as_ref().and_then(|w| w.drive) }
    fn can_pause(&self) -> bool { matches!(self.driver, Driver::Person) && self.session.net_may_pause() }
    fn hold_tick(&mut self) { if let Some(x) = self.fx.as_mut() { x.quiet(); } self.session.net_idle(true); }
    fn quit(&self) -> bool { self.session.net_host_left_for().is_some_and(|s| s >= racer_session::netrace::HOST_LEFT_CLOSE_S) }
    fn notes(&self) -> racer_view::live::HudNotes {
        let instant = !self.net && self.rec.as_ref().is_some_and(|r| r.sw.replay);
        if !matches!(self.driver, Driver::Person) { return racer_view::live::HudNotes { instant, ..Default::default() }; }
        let steady = (self.auto && self.ai == AiDrive::Off).then(|| racer_view::input::auto_shift_line(self.auto_button.as_deref()));
        racer_view::live::HudNotes { steady, brief: self.brief_note(), instant }
    }
    fn finished(&self) -> bool { self.session.race.done && self.session.player.car.t > self.session.race.lap_t0 + 5.0 }
}

impl Drop for SessionSource {
    fn drop(&mut self) {
        if let Some(x) = self.fx.as_mut() { x.finish(); }
        if let Some(r) = self.rec.as_mut() { r.flush(true); }
        if let Some(x) = self.stream.as_mut() { x.end(); }
        if let Some((dir, track)) = &self.result_dir {
            if let Some(text) = self.session.result_text(track).map(|t| t + &self.aids_report()) {
                let p = files::result_path(dir);
                if let Some(d) = p.parent() { let _ = std::fs::create_dir_all(d); }
                match std::fs::write(&p, text) { Ok(()) => eprintln!("racer: result written to {}", p.display()), Err(e) => eprintln!("racer: result file {}: {e}", p.display()) }
            }
        }
        let (mean, worst) = self.step_ms();
        { let r = &self.session.race; let mu = self.session.tt.mu;
          eprintln!("racer: your race: lap {} done, last lap {:.2} s, best {:.2} s, t {:.1} s, wrecked {}, tyre grip factors {:.3} {:.3} {:.3} {:.3}", r.laps, r.last_lap, r.best_lap, self.session.player.car.t, self.session.wreck.active, mu[0], mu[1], mu[2], mu[3]); }
        eprintln!("racer: {} session steps: mean {:.2} ms, worst {:.2} ms (physics, {} AI cars, contacts, race; no drawing)", self.ticks, mean, worst, self.session.ai.len());
    }
}

pub fn tracks_dir(root: &std::path::Path) -> std::path::PathBuf { if root.join("tracks").is_dir() { root.join("tracks") } else { root.to_path_buf() } }

pub fn start_lights_for(person: bool, race: bool, cars: usize, net: bool) -> Option<bool> {
    if !person || !race || (cars == 0 && !net) || std::env::var("RACER_START_LIGHTS").is_ok_and(|v| v == "0") { return None; }
    Some(!net)
}

pub const INSTANT_HINT: &str = "I or left arrow: instant replay   -   Esc to leave";
pub fn instant_hint(button: Option<&str>) -> String {
    match button { Some(b) => format!("{b}: instant replay   -   Esc to leave"), None => INSTANT_HINT.to_string() }
}

impl SessionSource {
    pub fn finish_ready(&self) -> bool { self.finished() || self.session.wreck.active || self.practice_over }
    pub fn stopped(&self) -> bool { self.stop_t.is_some_and(|t0| self.session.player.car.t - t0 >= 1.0) }
    pub fn replay_ready(&self) -> bool {
        self.rec.as_ref().is_some_and(|r| r.sw.replay) && (self.finish_ready() || self.stopped())
    }
}

pub struct InstantReplay {
    pub live: SessionSource,
    pub play: Option<replay::JrtSource>,
    prev: racer_view::input::Keys,
    esc_latch: bool,
    hook_at: Option<u64>,
    ready_ticks: u64,
    esc_finish: bool,
}

impl InstantReplay {
    pub fn new(live: SessionSource) -> InstantReplay {
        let hook_at = std::env::var("RACER_INSTANT_AT").ok().and_then(|v| v.parse::<f64>().ok()).map(|s| (s * 60.0) as u64);
        InstantReplay { live, play: None, prev: Default::default(), esc_latch: false, hook_at, ready_ticks: 0, esc_finish: std::env::var("RACER_PRACTICE_ESC").map_or(true, |v| v != "julia") }
    }
    pub fn replaying(&self) -> bool { self.play.is_some() }
}

impl InstantReplay {
    fn start_instant(&mut self) {
        match self.live.rec.as_ref().and_then(|r| r.replay()) {
            Some(j) => {
                eprintln!("racer: instant replay: {} frames from memory", j.nframes());
                let layout = if self.live.net { j.net_layout() } else { None };
                if self.live.net && layout.is_none() { eprintln!("racer: instant replay: no network layout: the other humans are not drawn"); }
                let src = replay::JrtSource::new(j);
                self.play = Some(match layout { Some(l) => src.with_layout(l), None => src });
                if let Some(x) = self.live.fx.as_mut() { x.quiet(); }
            }
            None => eprintln!("racer: instant replay: nothing recorded"),
        }
    }
}

impl WorldSource for InstantReplay {
    fn people(&self) -> Option<racer_view::live::People> { self.live.people() }
    fn keys(&mut self, k: &racer_view::input::Keys) {
        use racer_view::input::Key;
        let edge = |key: Key| k.is(key) && !self.prev.is(key);
        if !k.is(Key::Esc) { self.esc_latch = false; }
        if self.esc_finish && self.play.is_none() && edge(Key::Esc) && !self.live.practice_over && self.live.session.opts.practice && self.live.rec.as_ref().is_some_and(|r| r.sw.replay) {
            self.live.practice_over = true; self.esc_latch = true;
            eprintln!("racer: practice ends: the finish screen ({INSTANT_HINT}); Esc again leaves");
        }
        if self.play.is_none() && edge(Key::C) { if let Some(w) = self.live.watch.as_mut() { w.next = true; } }
        if self.play.is_none() && self.live.session.start_holding() && k.any_new(&self.prev) { self.live.session.start_arm(); }
        if let Some(p) = self.play.as_mut() {
            if edge(Key::Esc) { self.esc_latch = true; }
            p.keys(k);
            if self.esc_latch || p.quit() { self.play = None; eprintln!("racer: instant replay ends: back to the finish screen"); }
        } else if self.live.replay_ready() {
            self.ready_ticks += 1;
            if self.ready_ticks == 1 { eprintln!("racer: finish screen: {INSTANT_HINT} (race clock {:.1} s)", self.live.session.player.car.t); }
            let hook = self.hook_at.is_some_and(|n| self.ready_ticks == n);
            if edge(Key::I) || (edge(Key::Left) && self.live.finish_ready()) || hook { self.start_instant(); }
        }
        self.prev = k.clone();
    }
    fn step(&mut self, input: &PlayerInput) -> &World {
        if input.replay && self.play.is_none() && self.live.replay_ready() { self.start_instant(); }
        if let Some(p) = self.play.as_mut() {
            if let Some(x) = self.live.fx.as_mut() { x.quiet(); }
            return p.step(input);
        }
        self.live.step(input);
        if self.live.replay_ready() { self.live.session.world.view.net_wait = Some(instant_hint(self.live.replay_button.as_deref())); }
        &self.live.session.world
    }
    fn finished(&self) -> bool { self.play.is_none() && self.live.finished() }
    fn hot_key(&mut self, name: &str) { self.live.hot_key(name) }
    fn can_pause(&self) -> bool { self.play.is_none() && self.live.can_pause() }
    fn hold_tick(&mut self) { if self.play.is_none() { self.live.hold_tick(); } }
    fn replay_heading(&self) -> Option<f64> { self.play.as_ref().and_then(|p| p.replay_heading()) }
    fn replays(&self) -> bool { self.play.is_some() || (!self.live.net && self.live.rec.as_ref().is_some_and(|r| r.sw.replay)) }
    fn focus_drive(&self) -> Option<racer_view::live::FocusDrive> { match &self.play { Some(p) => p.focus_drive(), None => self.live.focus_drive() } }
    fn notes(&self) -> racer_view::live::HudNotes { if self.play.is_some() { Default::default() } else { self.live.notes() } }
    fn owns_esc(&self) -> bool { self.play.is_some() || self.esc_latch }
    fn quit(&self) -> bool { self.live.quit() }
}

pub fn set_aside_held_clutch(st: &mut racer_view::input::InputState, rest: &[f64]) -> Option<String> {
    let (ax, v) = st.map.clutch_held_at_rest(rest)?;
    st.map.clutch = racer_launcher::calib::Ctrl::new(0, 0.0, 1.0);
    Some(format!("The clutch (axis {ax}) reads {:.0}% with your feet off: not used, the gearbox works the clutch", v * 100.0))
}

pub fn auto_clutch(input: Option<&racer_view::input::InputState>, naxes: usize) -> bool {
    input.is_some_and(|i| !i.nojoy && i.map.auto_clutch(naxes))
}

pub fn start_gearbox(manual_saved: bool, input: Option<&racer_view::input::InputState>, naxes: usize) -> (bool, Option<String>) {
    let Some(i) = input.filter(|i| !i.nojoy) else { return (true, None) };
    if !manual_saved { return (true, None); }
    let m = &i.map;
    if !m.manual_ready(naxes) { return (true, Some("No shift buttons calibrated: automatic shifting".into())); }
    let clutch = if m.clutch_axis_on(naxes) { format!("clutch axis {}", m.clutch.axis) } else if m.clutch_btn >= 1 { format!("automatic clutch (or button {})", m.clutch_btn) } else { "automatic clutch".into() };
    (false, Some(format!("Manual shifting: shift up button {}, shift down button {}, {clutch}; G switches automatic shifting on", m.up_btn, m.dn_btn)))
}

#[cfg(test)]
mod watch_tests {
    use super::Watch;

    #[test]
    fn a_followed_cars_label_is_its_driver_and_car() {
        assert_eq!(super::follow_label("J Clarkin (Lotus)", ""), "J Clarkin: Lotus");
        assert_eq!(super::follow_label("Driver 6 (BRM)", ""), "Driver 6: BRM");
        assert_eq!(super::follow_label("side2", "Lotus"), "side2: Lotus");
        assert_eq!(super::follow_label("Ann", "55s0"), "Ann: Vanwall VW55");
        assert_eq!(super::follow_label("You (55s3)", "55s3"), "You: Maserati 250F");
        assert_eq!(super::follow_label("Bo", ""), "Bo");
    }

    #[test]
    fn c_moves_the_watchers_camera_to_the_next_car() {
        let mut w = Watch::default();
        let cars = [4, 5, 1, 2, 3];
        assert_eq!(w.pick(&cars), 4, "the host's car first");
        assert_eq!(w.pick(&cars), 4, "it stays");
        w.next = true;
        assert_eq!(w.pick(&cars), 5);
        w.focus = 3; w.next = true;
        assert_eq!(w.pick(&cars), 4, "round again");
        assert_eq!(w.pick(&[1, 2]), 1, "the car followed has gone: the first there is");
        assert_eq!(w.pick(&[]), 0);
    }
}
