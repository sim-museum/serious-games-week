// SPDX-License-Identifier: MPL-2.0

use crate::input::Human;
use bevy::input::gamepad::{GamepadButton, GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent, RawGamepadEvent};
use bevy::prelude::*;

pub const PO_X360: &str = r#"{"a":{"button":0},"b":{"button":1},"back":{"button":4},"down":{"button":12},"guide":{"button":5},
"l3":{"button":7},"lb":{"button":9},"left":{"button":13},"ls":{"x":0,"sx":1,"y":1,"sy":1},"lt":{"axis":4,"sign":1},
"r3":{"button":8},"rb":{"button":10},"right":{"button":14},"rs":{"x":2,"sx":1,"y":3,"sy":1},"rt":{"axis":5,"sign":1},
"start":{"button":6},"up":{"button":11},"x":{"button":2},"y":{"button":3}}"#;

pub const DPAD: [(GamepadButton, i64, &str); 4] = [
    (GamepadButton::DPadUp, crate::bindings::jb::DPAD_UP, "hammer"),
    (GamepadButton::DPadLeft, crate::bindings::jb::DPAD_LEFT, "backhand"),
    (GamepadButton::DPadRight, crate::bindings::jb::DPAD_RIGHT, "forehand"),
    (GamepadButton::DPadDown, crate::bindings::jb::DPAD_DOWN, "dump"),
];

pub struct BevyPads {
    app: App,
    pub pads: Vec<Entity>,
    spare: Option<Human>,
}

impl BevyPads {
    pub fn new(h: &mut Human, names: &[&str]) -> BevyPads {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin)).add_message::<CursorMoved>().add_systems(First, crate::input::collect_input);
        let pads: Vec<Entity> = names.iter().map(|_| app.world_mut().spawn_empty().id()).collect();
        let mut b = BevyPads { app, pads, spare: Some(Human::new(crate::args::init(true))) };
        let names: Vec<String> = names.iter().map(|s| s.to_string()).collect();
        b.with(h, |app, pads| {
            for (e, n) in pads.iter().zip(&names) {
                let conn = GamepadConnectionEvent::new(*e, GamepadConnection::Connected { name: n.clone(), vendor_id: Some(0x045e), product_id: Some(0x028e) });
                app.world_mut().write_message(RawGamepadEvent::Connection(conn.clone()));
                app.world_mut().write_message(conn);
            }
            app.update();
            app.update();
        });
        b
    }

    fn with(&mut self, h: &mut Human, f: impl FnOnce(&mut App, &[Entity])) {
        let lent = std::mem::replace(h, self.spare.take().expect("a spare Human"));
        self.app.insert_resource(lent);
        f(&mut self.app, &self.pads);
        let back = self.app.world_mut().remove_resource::<Human>().expect("the Human back");
        self.spare = Some(std::mem::replace(h, back));
    }

    pub fn axis(&mut self, h: &mut Human, pad: usize, a: bevy::input::gamepad::GamepadAxis, v: f32) {
        use bevy::input::gamepad::RawGamepadAxisChangedEvent;
        self.with(h, |app, pads| {
            app.world_mut().write_message(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(pads[pad], a, v)));
            app.world_mut().write_message(RawGamepadAxisChangedEvent::new(pads[pad], a, v));
            app.update();
            app.update();
        });
    }

    pub fn button(&mut self, h: &mut Human, pad: usize, b: GamepadButton, pressed: bool) {
        let v = if pressed { 1.0 } else { 0.0 };
        self.with(h, |app, pads| {
            app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pads[pad], b, v)));
            app.world_mut().write_message(RawGamepadButtonChangedEvent::new(pads[pad], b, v));
            app.update();
            app.update();
        });
    }
}

pub struct Win {
    pub ui: crate::ui::Ui,
    pub h: Human,
    pub sim: crate::sim::Sim,
    pub cam: crate::camera::CameraRig,
    pub bevy: BevyPads,
}

pub fn hermetic() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if std::env::var_os("XDG_CONFIG_HOME").is_none_or(|v| !v.to_string_lossy().contains("scratch")) {
            let d = std::env::temp_dir().join(format!("vu_e2e_cfg_{}", std::process::id()));
            std::fs::create_dir_all(&d).unwrap();
            unsafe { std::env::set_var("XDG_CONFIG_HOME", &d) };
        }
    });
}

impl Win {
    pub fn new(tag: &str, pads: &[&str], scheme: &str, binds: &str, keyboard: bool) -> Win {
        Win::with_path(tag, pads, scheme, binds, keyboard, false)
    }

    pub fn with_path(tag: &str, pads: &[&str], scheme: &str, binds: &str, keyboard: bool, path: bool) -> Win {
        hermetic();
        let cfg = crate::args::init(true);
        let dir = std::env::temp_dir().join(format!("vu_e2e_{}_{tag}_{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = crate::ui::Ui::new(dir);
        ui.size = Vec2::new(1600.0, 900.0);
        ui.menu.visible = false;
        let mut h = Human::new(cfg);
        h.persist = false;
        h.keyboard = keyboard;
        h.pause_throw = false;
        h.throw_on_press = !path;
        for gp in [0usize, 1] {
            h.gp_mut(gp).scheme = scheme.into();
            h.gp_mut(gp).show_path = path;
        }
        if !binds.is_empty() {
            assert!(h.bind1.from_json(binds) && h.bind2.from_json(binds));
        }
        let mut sim = crate::sim::build_sim(1);
        sim.m.async_ai = false;
        sim.m.human_team = 0;
        let bevy = BevyPads::new(&mut h, pads);
        assert_eq!(h.devices.len(), pads.len(), "the pads came in through Bevy");
        Win { ui, h, sim, cam: crate::camera::CameraRig::default(), bevy }
    }

    pub fn frame(&mut self) {
        let hold = self.h.drive(&mut self.sim.m);
        crate::input::steer_targets(&mut self.h, &self.sim.m, &mut self.cam);
        let mut c = crate::ui::Ctx { h: &mut self.h, sim: &mut self.sim, cam: &mut self.cam };
        self.ui.pump(&mut c);
        if !hold {
            self.sim.m.step(vu_sim::match_::consts::DT);
        }
    }

    pub fn tap(&mut self, pad: usize, b: GamepadButton) {
        self.bevy.button(&mut self.h, pad, b, true);
        self.frame();
        self.bevy.button(&mut self.h, pad, b, false);
        self.frame();
    }

    pub fn until(&mut self, max: usize, mut f: impl FnMut(&mut Win) -> bool) -> bool {
        for _ in 0..max {
            if f(self) {
                return true;
            }
            let m = &self.sim.m;
            if self.ui.dialog_up || m.huddle_open || (m.pull_aiming && m.pull_mine()) {
                self.tap(0, GamepadButton::South);
                continue;
            }
            self.frame();
        }
        f(self)
    }
}

#[cfg(test)]
mod dpad {
    use super::*;

    fn check_throw(w: &mut Win, gp: usize, pad: usize, d: usize, what: &str) {
        let (b, _, kind) = DPAD[d];
        let m = &mut w.sim.m;
        let before = m.windups;
        let said = m.events.len();
        let no_dump = kind == "dump" && m.dump_target().is_none();
        let release = !w.h.throw_on_press;
        w.bevy.button(&mut w.h, pad, b, true);
        w.frame();
        if !no_dump {
            if release {
                assert_eq!(w.sim.m.windups, before, "{what}: D-pad {kind} held: nothing thrown yet");
                assert_eq!(w.h.pad_ref(gp).path_throw, kind, "{what}: the {kind}'s path shown while held");
            } else {
                assert_eq!(w.sim.m.windups, before + 1, "{what}: the press of D-pad {kind} throws at once (action {:?})", w.h.pad_ref(gp).last_action);
            }
        }
        w.bevy.button(&mut w.h, pad, b, false);
        w.frame();
        let m = &mut w.sim.m;
        if no_dump {
            let told: Vec<String> = (said..m.events.len()).map(|i| m.events.at(i as i64).dict().get("text", "").s().to_string()).collect();
            assert!(told.iter().any(|t| t.starts_with("Dump: no team-mate")), "{what}: the dump is answered ({told:?})");
            return;
        }
        let act = w.h.gp_mut(gp).last_action.clone();
        if w.sim.m.windups != before + 1 {
            let ai = w.sim.m.ai_holds();
            let g = w.h.pad_ref(gp);
            eprintln!("[e2e] {what}: aiming {} aim_set {} snapped {:?} holder {:?} human {:?} own_on {} phase {:?} windup_left {} pick_left {} acting {} offence {} pull_aiming {} ai_holds {}", g.aiming, g.aim_set, g.snapped, w.sim.m.holder, w.sim.m.human, w.sim.m.own_on(), w.sim.m.phase, w.sim.m.windup_left, w.sim.m.pick_left, w.sim.m.acting_team(), w.sim.m.offence, w.sim.m.pull_aiming, ai);
        }
        let m = &mut w.sim.m;
        assert_eq!(m.windups, before + 1, "{what}: D-pad {kind} starts a throw (action {act:?})");
        let got = m.windup_kind.clone();
        let ok = match kind {
            "dump" => !got.is_empty(),
            "hammer" => got.contains("hammer") || got == vu_sim::throw_solver::UDBH,
            k => got.contains(k),
        };
        assert!(ok, "{what}: D-pad {kind} threw a {got}");
    }

    fn start(w: &mut Win, what: &str) {
        let mut c = crate::ui::Ctx { h: &mut w.h, sim: &mut w.sim, cam: &mut w.cam };
        crate::ui::menu::choose(&mut w.ui, &mut c, what);
        w.frame();

    }

    fn holds(w: &mut Win, gp: usize) -> bool {
        if !w.h.pad_ref(gp).aiming {
            return false;
        }
        let m = &mut w.sim.m;
        if m.multi() {
            let seat = (0..w.h.pick.humans.len()).find(|&i| w.h.pick.gp_index(i) == Some(gp)).map(|i| w.h.pick.humans[i].seat).filter(|&s| s >= 0);
            seat.and_then(|s| m.seat_player(s)).is_some_and(|p| m.holder == Some(p))
        } else {
            m.human_holds()
        }
    }

    fn to_aim(w: &mut Win, gp: usize, what: &str) {
        if w.until(2400, |w| holds(w, gp)) {
            return;
        }
        let t = w.h.pad_ref(gp).team_of(&w.sim.m);
        assert!(t >= 0, "{what}: gamepad {gp} plays a team (human_team {}, phase {:?}, practice {:?})", w.sim.m.human_team, w.sim.m.phase, w.sim.m.practice);
        let still = |m: &vu_sim::match_::Match| m.phase == vu_sim::match_::Phase::HOLD && m.holder.is_some() && m.windup_left <= 0.0 && m.pending.is_none() && m.pick_left <= 0.0;
        assert!(w.until(20000, |w| still(&w.sim.m)), "{what}: a hold with no throw begun");
        let seat = (0..w.h.pick.humans.len()).find(|&i| w.h.pick.gp_index(i) == Some(gp)).map(|i| w.h.pick.humans[i].seat).filter(|&s| s >= 0);
        let m = &mut w.sim.m;
        m.offence = t;
        let mine = if m.multi() { seat.and_then(|s| m.seat_player(s)) } else if m.own_on() { m.own_of(t) } else { None };
        let p = mine.unwrap_or_else(|| m.teams[t as usize].iter().copied().find(|&q| !m.pl[q].benched).unwrap());
        m.take_(Some(p));
        m.switch_human();
        assert!(w.until(300, |w| holds(w, gp)), "{what}: gamepad {gp}'s human holds and aims (phase {:?}, holder {:?})", w.sim.m.phase, w.sim.m.holder);
    }

    #[test]
    fn the_dpad_throws_through_bevy_in_every_practice_and_game_for_the_host() {
        for what in ["match", "pickup", "p_throw", "p_swings", "p_breakaway"] {
            for scheme in ["simple", "full"] {
                for (binds, keyboard, path) in [(PO_X360, false, true), (PO_X360, false, false), ("", true, false)] {
                    for d in 0..4 {
                        let label = format!("{what} {scheme} {} {}{}", if binds.is_empty() { "standard" } else { "calibrated" }, if keyboard { "keyboard mode, pad in use" } else { "pad mode" }, if path { ", Throw on press NO" } else { "" });
                        let mut w = Win::with_path("host", &["Xbox 360 Controller"], scheme, binds, keyboard, path);
                        start(&mut w, what);
                        to_aim(&mut w, 0, &label);
                        check_throw(&mut w, 0, 0, d, &label);
                        if keyboard {
                            assert!(!w.h.keys_on(), "{label}: the pad's press hid the keyboard chart");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_dpad_throws_through_bevy_for_the_second_seat_here() {
        for what in ["p_breakaway", "p_swings", "pickup"] {
            for (scheme, release) in [("simple", false), ("full", false), ("simple", true), ("full", true)] {
                let label = format!("{what} {scheme}{}", if release { ", Throw on press NO" } else { "" });
                let mut w = Win::with_path("seat2", &["Xbox 360 Controller", "Xbox 360 Controller #2"], scheme, PO_X360, false, release);
                w.h.pick.local = true;
                start(&mut w, what);
                assert!(w.until(10, |w| w.h.pick.on), "{label}: the seat pick");
                let srcs: Vec<&str> = w.h.pick.humans.iter().filter(|x| x.lead == x.src).map(|x| x.src).collect();
                assert!(srcs.contains(&"pad1") && srcs.contains(&"pad2"), "{label}: {srcs:?}");
                w.tap(1, GamepadButton::DPadUp);
                w.tap(1, GamepadButton::South);
                let i2 = w.h.pick.humans.iter().position(|x| x.src == "pad2").unwrap();
                let p2 = w.h.pick.humans[i2].pick.clone().expect("pad 2 chose with its D-pad and A");
                let mine = crate::pick::pickables(&w.sim.m).into_iter().find(|e| e.team == p2.team && *e != p2 && e.line != "d").unwrap();
                let i1 = w.h.pick.humans.iter().position(|x| x.src == "pad1").unwrap();
                w.h.pick.humans[i1].pick = Some(mine);
                w.tap(0, GamepadButton::Start);
                assert!(!w.h.pick.on, "{label}: begun");
                for (gp, pad) in [(1usize, 1usize), (0, 0)] {
                    let who = format!("{label}, pad {}", pad + 1);
                    to_aim(&mut w, gp, &who);
                    check_throw(&mut w, gp, pad, 2, &who);
                    w.until(240, |w| w.sim.m.phase == vu_sim::match_::Phase::HOLD);
                }
            }
        }
    }

    use bevy::input::gamepad::GamepadAxis as GA;

    fn hold_stick(w: &mut Win, pad: usize, ax: GA, ay: GA, x: f32, y: f32, frames: usize) {
        w.bevy.axis(&mut w.h, pad, ax, x);
        w.bevy.axis(&mut w.h, pad, ay, -y);
        for _ in 0..frames {
            w.frame();
        }
    }

    fn flat_d(a: vu_gd::Vec3, b: vu_gd::Vec3) -> f64 {
        vu_gd::Vec2::new(a.x as f64 - b.x as f64, a.z as f64 - b.z as f64).length()
    }

    fn free_aim_checks(w: &mut Win, gp: usize, pad: usize, label: &str) {
        let scale = w.h.time_scale.max(0.05);
        let n = 48usize;
        let hp = w.sim.m.pl[w.sim.m.holder.unwrap()].pos;
        let side = if (hp.z as f64) > 0.0 { -1.0f32 } else { 1.0 };
        let a0 = w.h.pad_ref(gp).aim;
        hold_stick(w, pad, GA::LeftStickX, GA::LeftStickY, 0.0, side, n);
        let a1 = w.h.pad_ref(gp).aim;
        let full = (a1.z - a0.z) as f64 * side as f64;
        let want = crate::pad::AIM_SPEED * n as f64 * vu_sim::match_::consts::DT / scale;
        assert!(w.h.pad_ref(gp).free_aim && w.h.pad_ref(gp).snapped.is_none(), "{label}: the left stick aims freely, no lock");
        assert!((full - want).abs() < want * 0.25, "{label}: full push moved the target {full:.2} m, want about {want:.2}");
        assert!(((a1.x - a0.x) as f64).abs() < 0.5, "{label}: straight across, not toward anyone ({a0:?} -> {a1:?})");
        let half = crate::pad::DEADZONE as f32 + (1.0 - crate::pad::DEADZONE as f32) * 0.5;
        hold_stick(w, pad, GA::LeftStickX, GA::LeftStickY, 0.0, -side * half, n);
        let a2 = w.h.pad_ref(gp).aim;
        let back = (a1.z - a2.z) as f64 * side as f64;
        assert!(back > full * 0.3 && back < full * 0.7, "{label}: half the push, about half the speed ({back:.2} of {full:.2} m)");
        hold_stick(w, pad, GA::LeftStickX, GA::LeftStickY, 0.1, 0.1, n);
        assert!(flat_d(w.h.pad_ref(gp).aim, a2) < 1e-3, "{label}: a stick at rest leaves the target");
        hold_stick(w, pad, GA::LeftStickX, GA::LeftStickY, 0.0, 0.0, 30);
        let g = w.h.pad_ref(gp);
        assert!(g.free_aim && flat_d(g.aim, a2) < 1e-3, "{label}: let go, the target stays");
        assert_eq!(w.sim.m.human_aim, g.aim, "{label}: the field's marker is at the free target");
        let path = w.sim.m.preview_path.clone();
        assert!(path.len() >= 2, "{label}: the free target's flight is shown");
        let end = *path.last().unwrap();
        if std::env::var_os("VU_E2E_DEBUG").is_some() {
            eprintln!("[e2e] {label}: holder {hp:?} aim {:?} path {} first {:?} mid {:?} last {:?} previews {}", g.aim, path.len(), path[0], path[path.len() / 2], end, w.sim.m.previews);
        }
        let near = path.iter().map(|p| flat_d(*p, g.aim)).fold(f64::MAX, f64::min);
        assert!(near < 2.5, "{label}: the shown flight passes the target ({near:.2} m; last {end:?}, target {:?})", g.aim);
        let tg: Vec<crate::pad::Target> = crate::pad::targets(&mut w.sim.m).into_iter().filter(|t| t.who.is_some() && flat_d(t.at, hp) > 3.0 && flat_d(t.at, hp) < 28.0).collect();
        if let Some(t) = tg.first() {
            let d = vu_gd::Vec2::new(t.at.x as f64 - hp.x as f64, t.at.z as f64 - hp.z as f64).normalized();
            hold_stick(w, pad, GA::RightStickX, GA::RightStickY, d.x as f32, d.y as f32, 6);
            hold_stick(w, pad, GA::RightStickX, GA::RightStickY, 0.0, 0.0, 4);
            let g = w.h.pad_ref(gp);
            if g.snapped.is_some() {
                assert!(!g.free_aim, "{label}: the right stick's lock ends the free aim");
            } else {
                eprintln!("[e2e] {label}: no lock that way (a huck, or the cut over): free aim kept {}", g.free_aim);
            }
            hold_stick(w, pad, GA::LeftStickX, GA::LeftStickY, 0.0, side * 0.5, 12);
            hold_stick(w, pad, GA::LeftStickX, GA::LeftStickY, 0.0, 0.0, 2);
            assert!(w.h.pad_ref(gp).free_aim && w.h.pad_ref(gp).snapped.is_none(), "{label}: the left stick frees the target again");
        }
        let aim = w.h.pad_ref(gp).aim;
        let before = w.sim.m.windups;
        let b = if (aim.z as f64 - hp.z as f64) * w.sim.m.pl[w.sim.m.holder.unwrap()].hand() * w.sim.m.dir[w.sim.m.offence as usize] as f64 > 0.0 { GamepadButton::DPadRight } else { GamepadButton::DPadLeft };
        w.bevy.button(&mut w.h, pad, b, true);
        w.frame();
        w.bevy.button(&mut w.h, pad, b, false);
        w.frame();
        let m = &w.sim.m;
        assert_eq!(m.windups, before + 1, "{label}: the D-pad threw (action {:?})", w.h.pad_ref(gp).last_action);
        let p = m.pending.as_ref().expect("a throw in the air or on its way");
        let arr = p.borrow().arrival;
        if m.free_throw {
            assert!(flat_d(arr, aim) < 4.0, "{label}: thrown to the free target ({arr:?} vs {aim:?})");
        } else {
            let to = m.pending_to.expect("a throw to her");
            let at = m.pl[to].pos;
            assert!(flat_d(at, aim) < vu_sim::match_::consts::AIM_AT + 0.5, "{label}: the free target was on her ({at:?} vs {aim:?})");
            eprintln!("[e2e] {label}: the free target was on #{}: led, {:.1} m from the stick's spot", m.pl[to].number, flat_d(arr, aim));
        }
    }

    fn dump_behind_checks(w: &mut Win, gp: usize, pad: usize, button: GamepadButton, label: &str) {
        let h = w.sim.m.holder.unwrap();
        let d = w.sim.m.dir[w.sim.m.offence as usize] as f32;
        let back = -vu_sim::field::pitch_l() as f32 + 10.0;
        if w.sim.m.pl[h].pos.x * d < back {
            w.sim.m.pl[h].pos.x = back * d;
        }
        let behind = |w: &Win| (w.h.pad_ref(gp).aim.x - w.sim.m.pl[h].pos.x) * d < -3.0;
        w.bevy.axis(&mut w.h, pad, GA::LeftStickX, -d);
        for _ in 0..600 {
            if behind(w) {
                break;
            }
            w.frame();
        }
        hold_stick(w, pad, GA::LeftStickX, GA::LeftStickY, 0.0, 0.0, 2);
        assert!(behind(w), "{label}: the target behind her (aim {:?}, holder {:?} now {:?}, dir {d}, aiming {}, free {}, phase {:?})", w.h.pad_ref(gp).aim, w.sim.m.pl[h].pos, w.sim.m.holder, w.h.pad_ref(gp).aiming, w.h.pad_ref(gp).free_aim, w.sim.m.phase);
        let aim = w.h.pad_ref(gp).aim;
        let (before, said) = (w.sim.m.windups, w.sim.m.events.len());
        w.bevy.button(&mut w.h, pad, button, true);
        w.frame();
        w.bevy.button(&mut w.h, pad, button, false);
        w.frame();
        let m = &mut w.sim.m;
        let told: Vec<String> = (said..m.events.len()).map(|i| m.events.at(i as i64).dict().get("text", "").s().to_string()).collect();
        assert_eq!(m.windups, before + 1, "{label}: the dump to the target behind was thrown (said {told:?}, action {:?})", w.h.pad_ref(gp).last_action);
        assert!(m.windup_kind.contains("hand"), "{label}: a backhand or forehand back ({})", m.windup_kind);
        let arr = m.pending.as_ref().unwrap().borrow().arrival;
        assert!(flat_d(arr, aim) < 4.0, "{label}: dumped to the target ({arr:?} vs {aim:?})");
    }

    #[test]
    fn the_left_stick_aims_freely_and_the_right_stick_snaps_for_the_host() {
        for what in ["pickup", "p_breakaway"] {
            for scheme in ["simple", "full"] {
                for path in [false, true] {
                    let label = format!("{what} {scheme}{}", if path { ", Throw on press NO" } else { "" });
                    let mut w = Win::with_path("free", &["Xbox 360 Controller"], scheme, PO_X360, false, path);
                    w.h.gp_mut(0).show_path = true;
                    start(&mut w, what);
                    to_aim(&mut w, 0, &label);
                    free_aim_checks(&mut w, 0, 0, &label);
                }
            }
        }
    }

    #[test]
    fn no_throw_path_unless_the_setting_is_on_in_a_match_pickup_and_a_drill() {
        assert!(!crate::settings::Settings::default().show_path, "Show throw path: off by default");
        for what in ["match", "pickup", "p_breakaway"] {
            for on in [false, true] {
                for held in [false, true] {
                    let label = format!("{what}, Show throw path {}{}", if on { "ON" } else { "OFF" }, if held { ", Throw on press NO" } else { "" });
                    let mut w = Win::with_path("pathgate", &["Xbox 360 Controller"], "full", PO_X360, false, held);
                    w.h.gp_mut(0).show_path = on;
                    start(&mut w, what);
                    to_aim(&mut w, 0, &label);
                    let hp = w.sim.m.pl[w.sim.m.holder.unwrap()].pos;
                    let side = if (hp.z as f64) > 0.0 { -1.0f32 } else { 1.0 };
                    hold_stick(&mut w, 0, GA::LeftStickX, GA::LeftStickY, 0.0, side, 30);
                    hold_stick(&mut w, 0, GA::LeftStickX, GA::LeftStickY, 0.0, 0.0, 30);
                    assert!(w.h.pad_ref(0).free_aim, "{label}: aiming freely");
                    let shown = w.sim.m.preview_path.len() >= 2;
                    assert_eq!(shown, on, "{label}: the free target's ribbon");
                    if held {
                        w.bevy.button(&mut w.h, 0, GamepadButton::DPadRight, true);
                        for _ in 0..20 {
                            w.frame();
                        }
                        let shown = w.sim.m.preview_path.len() >= 2;
                        assert_eq!(shown, on, "{label}: the held throw's ribbon");
                        w.bevy.button(&mut w.h, 0, GamepadButton::DPadRight, false);
                        w.frame();
                    }
                }
            }
        }
    }

    #[test]
    fn a_target_behind_her_takes_the_dump_for_the_host() {
        for what in ["p_throw", "pickup"] {
            for (scheme, b) in [("full", GamepadButton::DPadDown), ("simple", GamepadButton::DPadDown), ("simple", GamepadButton::East)] {
                let label = format!("{what} {scheme} {b:?}");
                let mut w = Win::with_path("dumpback", &["Xbox 360 Controller"], scheme, PO_X360, false, false);
                start(&mut w, what);
                to_aim(&mut w, 0, &label);
                dump_behind_checks(&mut w, 0, 0, b, &label);
            }
        }
    }

    #[test]
    fn a_receiver_locked_behind_her_takes_the_dump() {
        let mut w = Win::new("dumplock", &["Xbox 360 Controller"], "full", PO_X360, false);
        start(&mut w, "pickup");
        to_aim(&mut w, 0, "pickup");
        let m = &mut w.sim.m;
        let h = m.holder.unwrap();
        let d = m.dir[m.offence as usize] as f32;
        let q = m.teams[m.offence as usize].iter().copied().find(|&q| q != h && !m.pl[q].benched).unwrap();
        let mut at = m.pl[h].pos;
        at.x -= d * 9.0;
        at.z += 4.0;
        m.pl[q].pos = at;
        let g = w.h.gp_mut(0);
        g.snapped = Some(q);
        g.aim = at;
        g.aim_set = true;
        let before = w.sim.m.windups;
        assert!(w.h.gp_mut(0).throw(&mut w.sim.m, "dump", false), "the dump to her thrown");
        assert_eq!(w.sim.m.windups, before + 1);
        assert_eq!(w.sim.m.pending_to, Some(q), "the dump goes to the receiver locked behind");
    }

    #[test]
    fn the_right_stick_locks_on_in_wind_in_the_full_controls() {
        let mut w = Win::new("windlock", &["Xbox 360 Controller"], "full", PO_X360, false);
        w.sim.m.wind_mode = "gusting".into();
        to_aim(&mut w, 0, "windy game");
        assert!(w.sim.m.no_lock(), "a wind is on (the case under test)");
        w.sim.m.pick_left = 0.0;
        let m = &mut w.sim.m;
        let h = m.holder.unwrap();
        let t = m.pl[h].team as usize;
        let d = m.dir[t] as f32;
        let hp = m.pl[h].pos;
        let q = m.teams[t].iter().copied().find(|&q| q != h && !m.pl[q].benched).unwrap();
        m.pl[q].pos = vu_gd::Vec3::f32(hp.x + d * 9.0, 0.0, hp.z + 5.0);
        let mk = m.marker_();
        for o in m.teams[1 - t].clone() {
            if Some(o) != mk {
                m.pl[o].pos.x -= d * 40.0;
            }
        }
        let at = w.sim.m.pl[q].pos;
        let dv = vu_gd::Vec2::new(at.x as f64 - hp.x as f64, at.z as f64 - hp.z as f64).normalized();
        assert!(w.h.pad_ref(0).snapped.is_none(), "no lock before the push");
        hold_stick(&mut w, 0, GA::RightStickX, GA::RightStickY, dv.x as f32, dv.y as f32, 6);
        hold_stick(&mut w, 0, GA::RightStickX, GA::RightStickY, 0.0, 0.0, 4);
        let g = w.h.pad_ref(0);
        let got = g.snapped.filter(|&s| s != h && w.sim.m.pl[s].team as usize == t);
        assert!(got.is_some(), "the right stick locked on a cutter in wind (snapped {:?}, action {:?})", g.snapped, g.last_action);
        assert!(g.aim_set && !g.free_aim, "the lock set the aim");
        assert_eq!(w.sim.m.human_aim, g.aim, "the field's green target is the lock's");
    }

    #[test]
    fn first_person_the_left_stick_aims_and_a_head_turn_locks_again() {
        let mut w = Win::new("fpfree", &["Xbox 360 Controller"], "full", PO_X360, false);
        start(&mut w, "pickup");
        to_aim(&mut w, 0, "pickup");
        let m = &w.sim.m;
        let hp = crate::sim::gd(m.pl[m.holder.unwrap()].pos);
        let fwd = Vec3::new(m.dir[m.offence as usize] as f32, 0.0, 0.0);
        let eye = hp + Vec3::Y * 1.6;
        w.h.pad.look = Some((eye, fwd));
        hold_stick(&mut w, 0, GA::LeftStickX, GA::LeftStickY, 0.0, 1.0, 24);
        hold_stick(&mut w, 0, GA::LeftStickX, GA::LeftStickY, 0.0, 0.0, 24);
        let a = w.h.pad.aim;
        assert!(w.h.pad.free_aim && w.h.pad.snapped.is_none(), "first person: the left stick aims freely");
        w.h.pad.look = Some((eye, Quat::from_rotation_y(0.15) * fwd));
        for _ in 0..12 {
            w.frame();
        }
        assert!(w.h.pad.free_aim && flat_d(w.h.pad.aim, a) < 1e-3, "a glance keeps the free target");
        w.h.pad.look = Some((eye, -fwd));
        for _ in 0..12 {
            w.frame();
        }
        let any = crate::pad::targets(&mut w.sim.m)
            .iter()
            .any(|t| t.who.is_none_or(|p| w.sim.m.lockable(Some(p)) && !w.sim.m.huck_length(w.sim.m.pl[p].pos)));
        if any {
            assert!(w.h.pad.snapped.is_some() && !w.h.pad.free_aim, "turned away: the view's centre locks again");
        }
    }

    #[test]
    fn two_players_here_each_choose_their_player() {
        let mut w = Win::with_path("pick2", &["Xbox 360 Controller", "Xbox 360 Controller #2"], "full", PO_X360, false, false);
        w.h.pick.local = true;
        start(&mut w, "pickup");
        assert!(w.until(10, |w| w.h.pick.on), "the chooser opens");
        let legend = crate::pick::pick_legend(&w.h, &mut w.sim.m);
        assert!(legend.len() == 2 && legend.iter().all(|l| l.ends_with(": still choosing")), "both choose: {legend:?}");
        w.tap(1, GamepadButton::DPadUp);
        w.tap(1, GamepadButton::South);
        let i2 = w.h.pick.humans.iter().position(|x| x.src == "pad2").unwrap();
        let p2 = w.h.pick.humans[i2].pick.clone().expect("pad 2 chose with her own pad");
        let lines = crate::pick::roster_lines(&w.h, &w.sim.m);
        let l2 = lines.iter().find(|l| l.row.entry == p2).unwrap();
        assert!(l2.by.as_ref().is_some_and(|b| b.0 == w.h.pick.humans[i2].name) && l2.greyed, "pad 2's choice named and greyed for the other: {:?}", l2.by);
        let i1 = w.h.pick.humans.iter().position(|x| x.src == "pad1").unwrap();
        for b in [GamepadButton::DPadUp, GamepadButton::DPadRight, GamepadButton::DPadDown, GamepadButton::DPadLeft, GamepadButton::DPadUp, GamepadButton::DPadRight] {
            w.tap(0, b);
            assert_ne!(w.h.pick.humans[i1].ring.as_ref(), Some(&p2), "pad 1's ring skips the taken player");
        }
        w.tap(0, GamepadButton::South);
        let p1 = w.h.pick.humans[i1].pick.clone().expect("pad 1 chose with her own pad");
        assert_ne!(p1, p2);
        let named = crate::pick::roster_lines(&w.h, &w.sim.m).into_iter().filter(|l| l.by.is_some()).count();
        assert_eq!(named, 2, "both choices named in the roster");
        assert!(crate::pick::pick_legend(&w.h, &mut w.sim.m).iter().all(|l| !l.ends_with("still choosing")), "everyone has chosen");
        w.tap(0, GamepadButton::Start);
        assert!(!w.h.pick.on, "begun");
        assert!(w.h.pick.humans.iter().filter(|x| !x.follower()).all(|x| x.seat >= 0), "each has her seat");
    }

    #[test]
    fn the_second_pad_here_aims_freely_and_dumps_behind() {
        for scheme in ["simple", "full"] {
            let label = format!("seat 2 {scheme}");
            let mut w = Win::with_path("free2", &["Xbox 360 Controller", "Xbox 360 Controller #2"], scheme, PO_X360, false, false);
            w.h.gp_mut(0).show_path = true;
            w.h.pick.local = true;
            start(&mut w, "pickup");
            assert!(w.until(10, |w| w.h.pick.on), "{label}: the seat pick");
            w.tap(1, GamepadButton::DPadUp);
            w.tap(1, GamepadButton::South);
            let i2 = w.h.pick.humans.iter().position(|x| x.src == "pad2").unwrap();
            let p2 = w.h.pick.humans[i2].pick.clone().expect("pad 2 chose");
            let mine = crate::pick::pickables(&w.sim.m).into_iter().find(|e| e.team == p2.team && *e != p2 && e.line != "d").unwrap();
            let i1 = w.h.pick.humans.iter().position(|x| x.src == "pad1").unwrap();
            w.h.pick.humans[i1].pick = Some(mine);
            w.tap(0, GamepadButton::Start);
            assert!(!w.h.pick.on, "{label}: begun");
            to_aim(&mut w, 1, &label);
            free_aim_checks(&mut w, 1, 1, &label);
            assert!(w.until(1200, |w| w.sim.m.phase != vu_sim::match_::Phase::HOLD), "{label}: the throw left her hand");
            to_aim(&mut w, 1, &label);
            dump_behind_checks(&mut w, 1, 1, GamepadButton::DPadDown, &label);
        }
    }
}
