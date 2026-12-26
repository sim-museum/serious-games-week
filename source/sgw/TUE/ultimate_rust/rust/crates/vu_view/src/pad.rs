// SPDX-License-Identifier: MPL-2.0

use crate::bindings::jb;
use iq_pad::hints::Ctl;
use vu_gd::{clampf, minf, posmod, Vec2, Vec3};

fn remap(x: f64, a: f64, b: f64, c: f64, d: f64) -> f64 {
    c + (d - c) * ((x - a) / (b - a))
}
use vu_sim::match_::consts::{Phase, CALLS, CALL_NAMES, DEF_CALLS, DUMP_FLOAT, EZ_CALLS, EZ_NAMES, LEAD_OUT, PULL_AIM_SPEED, SET_PLAYS};
use vu_sim::match_::Match;
use vu_sim::throw_bundle as tb;
use vu_sim::throw_solver as ts;
use vu_sim::var::{Dict, PId, Var};
use vu_sim::{arr, dict};

pub const DEADZONE: f64 = 0.2;
pub const AIM_SPEED: f64 = 22.0;
pub const AIM_START: f64 = 12.0;
pub const AIM_MAX: f64 = 45.0;
pub const FLOAT_Y: f64 = 0.6;
pub const TRIGGER_ON: f64 = 0.5;
pub const TRIGGER_FEEL: f64 = 0.12;
pub const TOUCH_TOP: f64 = 0.4;
pub const SNAP_PUSH: f64 = 0.45;
pub const SNAP_CONE: f64 = 0.5;
pub const MENU_STEP: f64 = 0.25;
pub const CALLS_TIME: f64 = 4.0;
pub const BACK_HOLD: f64 = 0.4;
pub const PATH_EVERY: f64 = 0.1;
pub const SNAP_NEAR: f64 = 6.0;
pub const CLOUD_RT: f64 = 0.9;
pub const FREE_LOOK_DEG: f32 = 20.0;
pub const NOT_PADS: [&str; 12] =
    ["extreme 3d", "joystick", "throttle", "rudder", "pedal", "hotas", "flight", "wheel", "x52", "x56", "t.16000", "warthog"];
pub const NINTENDO_NAMES: [&str; 6] = ["switch", "nintendo", "magic ns", "pro controller", "joy-con", "joycon"];

pub fn throws(button: i64) -> Option<&'static str> {
    match button {
        jb::DPAD_RIGHT => Some("forehand"),
        jb::DPAD_LEFT => Some("backhand"),
        jb::DPAD_UP => Some("hammer"),
        jb::DPAD_DOWN => Some("dump"),
        _ => None,
    }
}

pub fn free_speed(push: f64) -> f64 {
    clampf((push - DEADZONE) / (1.0 - DEADZONE), 0.0, 1.0) * AIM_SPEED
}

pub const CAMERA_ON_L3: bool = cfg!(windows);

pub const LOOK_HOLD: f64 = 0.5;
pub const RECENTRE_HOLD: f64 = 1.0;

pub const fn camera_ctl(camera_on_l3: bool) -> Ctl {
    Ctl::new("C", if camera_on_l3 { "L3" } else { "Guide" })
}
pub const fn look_switch_ctl(camera_on_l3: bool) -> Ctl {
    Ctl::new(".", if camera_on_l3 { "L3 held" } else { "L3" })
}
pub const fn recentre_ctl(camera_on_l3: bool) -> Ctl {
    Ctl::new("Home", if camera_on_l3 { "R3 held a second" } else { "both sticks in" })
}
pub const CAMERA: Ctl = camera_ctl(CAMERA_ON_L3);
pub const LOOK_SWITCH: Ctl = look_switch_ctl(CAMERA_ON_L3);
pub const RECENTRE: Ctl = recentre_ctl(CAMERA_ON_L3);
pub const fn pad_words(c: Ctl) -> &'static str {
    match c.pad {
        Some(p) => p,
        None => "",
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub at: Vec3,
    pub who: Option<PId>,
    pub open: bool,
}

pub fn targets(sim: &mut Match) -> Vec<Target> {
    let arr = sim.snap_targets();
    let n = arr.len();
    let mut out = Vec::new();
    for i in 0..n {
        let t = arr.at(i as i64).arr();
        out.push(Target { at: t.at(0).v3(), who: t.at(1).p(), open: t.len() > 2 && t.at(2).truthy() });
    }
    out
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::f32(v.x, 0.0, v.z)
}

#[derive(Clone, Debug)]
pub struct Gamepad {
    pub seat: i64,
    pub team: i64,
    pub aim: Vec3,
    pub aiming: bool,
    pub holder_seen: Option<PId>,
    pub snapped: Option<PId>,
    pub snapped_cut: i64,
    pub snapped_spot: bool,
    pub aim_set: bool,
    snap_out: bool,
    pub paused: bool,
    pub last_action: String,
    pub screen_right: Vec3,
    pub screen_up: Vec3,
    pub lt: f64,
    pub rt: f64,
    pub lb_down: bool,
    pub rb_down: bool,
    pub fake_first: bool,
    pub menu_open: bool,
    pub menu_sel: usize,
    pub menu_defence: bool,
    pub chosen_play: String,
    pub chosen_call: String,
    menu_wait: f64,
    pull_flick: bool,
    right_out: bool,
    pub def_pick: Option<PId>,
    pub x_down: bool,
    pub l3_down: bool,
    pub r3_down: bool,
    pub sticks_chord: bool,
    pub l3_camera: bool,
    pub camera_on_l3: bool,
    pub r3_replay: bool,
    pub r3_t: f64,
    pub r3_long: bool,
    pub recentre_req: bool,
    pub y_down: bool,
    pub calls_open: bool,
    pub calls_left: f64,
    pub calls_ez: bool,
    pub scheme: String,
    pub a_down: bool,
    pub a_used: bool,
    pub back_down: bool,
    pub back_t: f64,
    pub back_menu: bool,
    pub pull_aim_on: bool,
    pub show_path: bool,
    pub path_throw: String,
    path_t: f64,
    pub ttb_held: String,
    pub main_menu_req: bool,
    pub release_throws: bool,
    pub held_btn: i64,
    pub held_what: String,
    pub aim_size: f32,
    size_seen: Vec<bool>,
    ttb_key: String,
    lt_on: bool,
    rt_on: bool,
    pub ttb_read: String,
    ttb_prev: (String, f64),
    pub look: Option<(bevy::math::Vec3, bevy::math::Vec3)>,
    pub free_aim: bool,
    free_look: Option<bevy::math::Vec3>,
    free_key: String,
    free_seen: i64,
    free_t: f64,
    pub variety: crate::variety::Variety,
    pub fake_x: Option<bool>,
    pub fake_low: bool,
}

impl Gamepad {
    pub fn new(seat: i64) -> Gamepad {
        Gamepad {
            seat,
            team: -1,
            aim: Vec3::ZERO,
            aiming: false,
            holder_seen: None,
            snapped: None,
            snapped_cut: -1,
            snapped_spot: false,
            aim_set: true,
            snap_out: false,
            paused: false,
            last_action: String::new(),
            screen_right: Vec3::new(1.0, 0.0, 0.0),
            screen_up: Vec3::new(0.0, 0.0, -1.0),
            lt: 0.0,
            rt: 0.0,
            lb_down: false,
            rb_down: false,
            fake_first: false,
            menu_open: false,
            menu_sel: 0,
            menu_defence: false,
            chosen_play: "iso".into(),
            chosen_call: "force_forehand".into(),
            menu_wait: 0.0,
            pull_flick: false,
            right_out: false,
            def_pick: None,
            x_down: false,
            l3_down: false,
            r3_down: false,
            sticks_chord: false,
            l3_camera: false,
            camera_on_l3: CAMERA_ON_L3,
            r3_replay: false,
            r3_t: 0.0,
            r3_long: false,
            recentre_req: false,
            y_down: false,
            calls_open: false,
            calls_left: 0.0,
            calls_ez: false,
            scheme: "full".into(),
            a_down: false,
            a_used: false,
            back_down: false,
            back_t: 0.0,
            back_menu: false,
            pull_aim_on: false,
            show_path: false,
            path_throw: String::new(),
            path_t: 0.0,
            ttb_held: String::new(),
            main_menu_req: false,
            release_throws: false,
            held_btn: -1,
            held_what: String::new(),
            aim_size: 1.0,
            size_seen: vec![true; vu_sim::match_::aim::SIZE_THROWS.len()],
            ttb_key: String::new(),
            lt_on: false,
            rt_on: false,
            ttb_read: String::new(),
            ttb_prev: (String::new(), 0.0),
            look: None,
            free_aim: false,
            free_look: None,
            free_key: String::new(),
            free_seen: -1,
            free_t: 0.0,
            variety: crate::variety::Variety::default(),
            fake_x: None,
            fake_low: false,
        }
    }

    pub fn send_throw(&mut self, sim: &mut Match, at: Vec3, kind: &str, opts: Dict) -> bool {
        self.send_throw_as(sim, at, kind, opts, None)
    }

    pub fn send_throw_as(&mut self, sim: &mut Match, at: Vec3, kind: &str, opts: Dict, row: Option<&str>) -> bool {
        let look = opts.get("preview", false).truthy() || (sim.practice == "throw" && sim.tp_basket() && (sim.tp_preview || sim.ttb));
        let (lt, rt) = (self.lt, self.rt);
        let id = match crate::variety::gate_throw(&mut self.variety, sim, at, kind, &opts, look, lt, rt, row) {
            crate::variety::Gate::Refused => {
                self.last_action = "variety".into();
                return false;
            }
            crate::variety::Gate::Go(id) => id,
        };
        let before = sim.windups;
        let opts = opts.duplicate(false);
        opts.set("by_hand", true);
        let ok = sim.user_throw_opts(at, kind, opts);
        if let Some(id) = id.filter(|_| ok && sim.windups > before) {
            self.variety.made(&id);
        }
        ok
    }

    pub fn send_fake(&mut self, sim: &mut Match, kind: Option<&str>, low: bool) -> bool {
        let id = match crate::variety::gate_fake(&mut self.variety, sim, kind, low) {
            crate::variety::Gate::Refused => return false,
            crate::variety::Gate::Go(id) => id,
        };
        let ok = match kind {
            Some(k) => sim.user_fake_throw(k, low),
            None => sim.user_fake_away(low),
        };
        if let Some(id) = id.filter(|_| ok) {
            self.variety.made(&id);
        }
        if ok && sim.ttb_fakes_on() {
            sim.ttb_tries += 1;
            sim.ttb_credit_fake(&crate::variety::entry_of_fake(kind, low));
        }
        ok
    }

    pub fn team_of(&self, sim: &Match) -> i64 {
        if self.team >= 0 {
            return self.team;
        }
        if self.seat == 1 { sim.human_team2 } else { sim.human_team }
    }

    pub fn on_ground(&self, v: Vec2) -> Vec3 {
        self.screen_right * (v.x as f64) - self.screen_up * (v.y as f64)
    }

    fn marking(&self, sim: &mut Match) -> bool {
        let m = sim.marker_();
        self.team_of(sim) >= 0 && sim.human.is_some() && sim.human == m && sim.holder.is_some()
    }

    fn mates_alive(sim: &Match, t: i64, skip: Option<PId>) -> Vec<PId> {
        sim.teams[t as usize].iter().copied().filter(|&q| !sim.pl[q].benched && Some(q) != skip).collect()
    }

    pub fn update(&mut self, sim: &mut Match, dt: f64, mut left: Vec2, right: Vec2, bid: bool, keys: Vec2, lt_now: f64, rt_now: f64) {
        self.lt = lt_now;
        self.rt = rt_now;
        let on_o = sim.offence == self.team_of(sim);
        if self.held_btn >= 0 && (!on_o || sim.phase != Phase::HOLD || !self.aiming) {
            self.held_btn = -1;
            self.held_what.clear();
        }
        self.tick_held(dt);
        if self.back_down {
            self.back_t += dt;
            if self.back_t >= BACK_HOLD && !self.back_menu && !self.menu_open {
                self.back_menu = true;
                if sim.practice.is_empty() {
                    self.main_menu_req = true;
                } else {
                    self.open_menu(sim);
                    self.last_action = "menu".into();
                }
            }
        }
        if sim.huddle_open {
            if self.x_down {
                sim.breathe(dt);
            }
            return;
        }
        let tm = self.team_of(sim);
        if sim.pull_aiming && tm >= 0 && sim.pulling_team() == tm && sim.pull_self && sim.pull_mine() {
            if left.length() > 0.15 {
                let m = self.on_ground(left) * PULL_AIM_SPEED * dt;
                sim.aim_pull(m);
            }
            return;
        }
        if sim.pull_aiming && tm >= 0 && sim.pulling_team() == tm && sim.pull_mine() {
            let flick = if (left.x as f64).abs() >= (left.y as f64).abs() { left.x as f64 } else { left.y as f64 };
            if flick.abs() > 0.6 && !self.pull_flick {
                sim.pull_choose(if flick > 0.0 { 1 } else { -1 }, "");
            }
            self.pull_flick = flick.abs() > 0.3;
            return;
        }
        if sim.phase == Phase::LINE_UP && tm >= 0 && sim.pulling_team() == tm {
            return;
        }
        if self.pull_aim_on {
            self.path_throw.clear();
        }
        self.pull_aim_on = false;
        if self.calls_open {
            self.calls_left -= dt;
            if self.calls_left <= 0.0 || !on_o {
                self.calls_open = false;
            }
        }
        let lt_on = self.lt >= TRIGGER_ON;
        let rt_on = self.rt >= TRIGGER_ON;
        if tm >= 0 && (!on_o || sim.recv_may_()) {
            if lt_on && !self.lt_on {
                let way = if (left.length() as f64) > DEADZONE { self.on_ground(left.limit_length(1.0)) } else { Vec3::ZERO };
                if sim.human_dive(Vec3::ZERO, true) || sim.human_dive(way, false) {
                    self.last_action = "layout".into();
                }
            }
            if rt_on && !self.rt_on && sim.human_jump() {
                self.last_action = "jump".into();
            }
        }
        self.lt_on = lt_on;
        self.rt_on = rt_on;
        if self.menu_open {
            self.menu_stick(dt, left);
            left = Vec2::ZERO;
        }
        let mine_d = !on_o || !sim.two_players();
        if let (Some(h), true) = (sim.human, mine_d) {
            let mut v = keys.limit_length(1.0);
            if (left.length() as f64) > DEADZONE {
                v = left.limit_length(1.0);
            }
            sim.pl[h].steer = self.on_ground(v);
        }
        let seat = if on_o { sim.seat_for(self.team_of(sim)) } else { None };
        if let Some(s) = seat {
            let mut vc = keys.limit_length(1.0);
            if (left.length() as f64) > DEADZONE {
                vc = left.limit_length(1.0);
            }
            sim.pl[s].steer = self.on_ground(vc);
        }
        if mine_d {
            sim.human_bid = bid && !on_o;
        }
        if on_o || tm < 0 || sim.human.is_none() {
            self.def_pick = None;
        } else if let Some(p) = self.def_pick {
            if sim.pl[p].benched || Some(p) == sim.human {
                self.def_pick = None;
            }
        }
        if !on_o && (right.length() as f64) > SNAP_PUSH && !self.right_out && sim.human.is_some() && tm >= 0 {
            let human = sim.human.unwrap();
            let from_p = self.def_pick.unwrap_or(human);
            let mates = Self::mates_alive(sim, tm, Some(human));
            if mates.is_empty() {
                let atts = Self::mates_alive(sim, 1 - tm, None);
                let hp = sim.pl[human].pos;
                if let Some(att) = self.pick_toward(sim, &atts, hp, self.on_ground(right), None) {
                    sim.choose_mark(Some(att));
                    self.last_action = format!("mark {}", sim.pl[att].number);
                }
            } else {
                let fp = sim.pl[from_p].pos;
                if let Some(pick) = self.pick_toward(sim, &mates, fp, self.on_ground(right), Some(from_p)) {
                    self.def_pick = Some(pick);
                    self.last_action = format!("pick #{}", sim.pl[pick].number);
                }
            }
        }
        self.right_out = (right.length() as f64) > SNAP_PUSH;
        let holding = sim.phase == Phase::HOLD && on_o && sim.holder.is_some() && !sim.ai_holds() && sim.acting_holds();
        if !holding {
            self.path_throw.clear();
            self.end_free(sim);
            self.aiming = false;
            self.holder_seen = None;
            self.snapped = None;
            self.snapped_spot = false;
            self.fake_first = false;
            if (on_o || !sim.two_players()) && !(sim.multi() && sim.human_holds()) {
                sim.human_aiming = false;
                sim.human_aim_limit = false;
                sim.human_aim_size = 1.0;
            }
            return;
        }
        let holder = sim.holder.unwrap();
        if !self.aiming || self.holder_seen != Some(holder) {
            self.reset_aim(sim);
        }
        let mut right = right;
        if self.l3_down && self.scheme == "full" && vu_sim::fixes::thrower_pivot() {
            if (right.y as f64) > 0.7 {
                sim.pivot_ang = 0.0;
            } else if (right.x as f64).abs() > 0.3 {
                sim.pivot_turn(right.x as f64, dt);
            }
            right = Vec2::ZERO;
        }
        let right_on = (right.length() as f64) > if sim.practice == "throw" { DEADZONE } else { SNAP_PUSH };
        if right_on {
            let was = self.snapped;
            let g = self.on_ground(right);
            self.snap(sim, g);
            if let Some(sn) = self.snapped {
                if (Some(sn) != was || !self.snap_out) && sim.call_cut(Some(sn)) {
                    self.snapped_cut = sim.pl[sn].cut_n;
                }
            }
        }
        self.snap_out = right_on;
        let free_push = (left.length() as f64) > DEADZONE;
        if let Some((eye, dir)) = self.look {
            if free_push {
                self.free_look = Some(dir);
            }
            let kept = self.free_aim && self.free_look.is_some_and(|d| d.angle_between(dir).to_degrees() < FREE_LOOK_DEG);
            if !free_push && !kept {
                self.look_lock(sim, eye, dir);
            }
        }
        if let Some(sn) = self.snapped {
            if !sim.lockable(Some(sn)) || sim.pl[sn].cut_n != self.snapped_cut {
                self.snapped = None;
                self.aim_set = false;
            }
        }
        if let Some(sn) = self.snapped {
            if self.scheme == "full" && sim.huck_length(sim.pl[sn].pos) {
                self.snapped = None;
            }
        }
        if free_push {
            self.snapped = None;
            self.snapped_spot = false;
            self.aim_set = true;
            self.free_aim = true;
            self.aim += self.on_ground(left.normalized()) * free_speed(left.length() as f64) * dt;
        } else if let Some(sn) = self.snapped {
            let kind = sim.side_throw(sim.pl[sn].pos);
            let o = self.throw_opts();
            self.aim = sim.lead_for(Some(sn), &kind, o);
        }
        let hp = sim.pl[holder].pos;
        let from = Vec3::f32(hp.x, 0.0, hp.z);
        if self.aim.distance_to(from) > AIM_MAX {
            self.aim = from + (self.aim - from).normalized() * AIM_MAX;
        }
        let out = if self.snapped.is_some() { LEAD_OUT } else { 0.0 };
        let (pl, pw) = (vu_sim::field::pitch_l(), vu_sim::field::pitch_w());
        self.aim.x = clampf(self.aim.x as f64, -pl - out, pl + out) as f32;
        self.aim.z = clampf(self.aim.z as f64, -pw - out, pw + out) as f32;
        let (kind, o) = self.marker_throw(sim, self.held_throw().is_none());
        let (at, limit) = sim.clamp_to_reach(self.aim, &kind, &o);
        self.aim = Vec3::f32(at.x, 0.0, at.z);
        sim.human_aim_limit = limit;
        self.update_size(sim);
        sim.human_aim_size = self.aim_size;
        sim.human_aim = self.aim;
        sim.human_aiming = true;
        if self.snapped.is_some() || self.snapped_spot {
            self.end_free(sim);
        }
        if self.free_aim && self.path_throw.is_empty() && !sim.ttb && self.show_path {
            self.free_t -= dt;
            if self.free_t <= 0.0 {
                self.free_t = PATH_EVERY;
                let key = self.pull_path_key();
                if key != self.free_key || sim.previews != self.free_seen {
                    self.free_key = key;
                    let what = if self.scheme == "simple" { "simple".to_string() } else { sim.side_throw(self.aim) };
                    if !self.do_throw(sim, &what, true) {
                        sim.clear_preview();
                    }
                    self.free_seen = sim.previews;
                }
            }
        }
        if !self.path_throw.is_empty() && !(sim.ttb && self.ttb_held.is_empty()) {
            self.path_t -= dt;
            if self.path_t <= 0.0 {
                self.path_t = PATH_EVERY;
                let key = format!("{}{}", self.pull_path_key(), if sim.ttb_ready() { " ready" } else { "" });
                if !sim.ttb || key != self.ttb_key {
                    self.ttb_key = key;
                    let w = self.path_throw.clone();
                    if !self.do_throw(sim, &w, true) {
                        sim.clear_preview();
                    }
                }
            }
        }
    }

    fn pull_path_key(&self) -> String {
        let sn = Vec3::new(0.5, 0.5, 0.5);
        let a = self.aim.snapped(sn);
        format!(
            "{} ({}, {}, {}) {} {} {} {} {:.1} {:.1}",
            self.path_throw,
            a.x,
            a.y,
            a.z,
            self.lb_down,
            self.rb_down,
            self.x_down,
            self.y_down,
            vu_gd::snappedf(self.lt, 0.1),
            vu_gd::snappedf(self.rt, 0.1)
        )
    }

    pub fn reset_aim(&mut self, sim: &mut Match) {
        self.end_free(sim);
        self.aiming = true;
        self.aim_set = true;
        let h = sim.holder.unwrap();
        self.holder_seen = Some(h);
        self.snapped = None;
        self.snapped_spot = false;
        let hp = sim.pl[h].pos;
        self.aim = Vec3::new(hp.x as f64 + sim.dir[sim.offence as usize] as f64 * AIM_START, 0.0, hp.z as f64);
    }

    fn end_free(&mut self, sim: &mut Match) {
        if !self.free_aim {
            return;
        }
        self.free_aim = false;
        self.free_look = None;
        self.free_key.clear();
        if self.path_throw.is_empty() && sim.previews == self.free_seen {
            sim.clear_preview();
        }
        self.free_seen = -1;
    }

    fn lock_on(&mut self, sim: &mut Match, t: &Target) {
        self.snapped = t.who;
        self.snapped_spot = t.who.is_none();
        self.snapped_cut = t.who.map_or(-1, |w| sim.pl[w].cut_n);
        self.aim = match t.who {
            Some(w) => sim.lead_for(Some(w), "backhand", Dict::new()),
            None => Vec3::f32(t.at.x, 0.0, t.at.z),
        };
        self.aim_set = true;
    }

    pub fn look_lock(&mut self, sim: &mut Match, eye: bevy::math::Vec3, dir: bevy::math::Vec3) {
        let full = self.scheme == "full";
        let mut tg: Vec<Target> = Vec::new();
        for t in targets(sim) {
            let ok = t.who.is_none() || sim.lockable(t.who);
            let huck = full && t.who.is_some_and(|w| {
                let p = sim.pl[w].pos;
                sim.huck_length(p)
            });
            if ok && !huck {
                tg.push(t);
            }
        }
        let spots: Vec<bevy::math::Vec3> = tg
            .iter()
            .map(|t| match t.who {
                Some(w) => crate::sim::gd(sim.pl[w].pos) + bevy::math::Vec3::Y * crate::headset::AIM_HEIGHT,
                None => crate::sim::gd(t.at) + bevy::math::Vec3::Y,
            })
            .collect();
        let Some(i) = crate::headset::pick_in_view(eye, dir, &spots) else { return };
        let t = tg[i];
        if t.who.is_some() && t.who == self.snapped {
            return;
        }
        if t.who.is_none() && self.snapped_spot {
            return;
        }
        self.lock_on(sim, &t);
    }

    fn snap(&mut self, sim: &mut Match, toward: Vec3) {
        let h = sim.holder.unwrap();
        let hp = sim.pl[h].pos;
        let from = Vec3::f32(hp.x, 0.0, hp.z);
        let tg = targets(sim);
        if sim.practice == "throw" && tg.len() == 1 {
            let best = tg[0];
            if self.too_far(sim, &best) {
                return;
            }
            self.lock_on(sim, &best);
            return;
        }
        let mut best: Option<Target> = None;
        let mut best_s = -1e9;
        for pass_cuts in [true, false] {
            for t in &tg {
                if pass_cuts && !t.open {
                    continue;
                }
                let off = Vec3::f32(t.at.x, 0.0, t.at.z) - from;
                if off.length() < 1.0 {
                    continue;
                }
                let c = off.normalized().dot(toward.normalized());
                if c < SNAP_CONE {
                    continue;
                }
                let sc = c - 0.004 * off.length();
                if sc > best_s {
                    best_s = sc;
                    best = Some(*t);
                }
            }
            if best.is_some() {
                break;
            }
        }
        let Some(best) = best else { return };
        if self.too_far(sim, &best) {
            return;
        }
        self.lock_on(sim, &best);
    }

    pub fn cycle_cut(&mut self, sim: &mut Match) -> String {
        if !self.aiming || sim.holder.is_none() {
            return String::new();
        }
        let tg = targets(sim);
        let mut keep: Vec<Target> = vec![];
        let mut far: Vec<Target> = vec![];
        for t in tg.iter().copied() {
            if t.who.is_some_and(|w| !sim.lockable(Some(w))) {
                continue;
            }
            if self.scheme == "full" && sim.huck_length(t.at) {
                far.push(t);
            } else {
                keep.push(t);
            }
        }
        let mut list: Vec<Target> = keep.iter().copied().filter(|t| t.open).collect();
        if list.is_empty() {
            list = keep;
        }
        if list.is_empty() {
            if let Some(w) = far.iter().filter_map(|t| t.who).next() {
                sim.call_cut(Some(w));
                return format!("#{} is a huck away: no lock (aim with the mouse)", sim.pl[w].number);
            }
            return String::new();
        }
        let hp = sim.pl[sim.holder.unwrap()].pos;
        let d = sim.dir[sim.offence as usize] as f64;
        let across = |t: &Target| ((t.at.z as f64 - hp.z as f64) * -d).atan2((t.at.x as f64 - hp.x as f64) * d);
        list.sort_by(|a, b| across(b).partial_cmp(&across(a)).unwrap_or(std::cmp::Ordering::Equal));
        let mut i: i64 = -1;
        for (j, t) in list.iter().enumerate() {
            if t.who == self.snapped && (self.snapped.is_some() || self.snapped_spot) {
                i = j as i64;
            }
        }
        let t = list[((i + 1) as usize) % list.len()];
        self.snapped = t.who;
        self.snapped_spot = t.who.is_none();
        if let Some(w) = self.snapped {
            sim.call_cut(Some(w));
            if sim.is_cutting(Some(w)) && !sim.pl[w].was_cutting {
                sim.pl[w].cut_n += 1;
                sim.pl[w].was_cutting = true;
            }
            self.snapped_cut = sim.pl[w].cut_n;
            self.aim = sim.lead_for(Some(w), "backhand", Dict::new());
        } else {
            self.snapped_cut = -1;
            self.aim = Vec3::f32(t.at.x, 0.0, t.at.z);
        }
        self.aim_set = true;
        match self.snapped {
            Some(w) => format!("pick #{}", sim.pl[w].number),
            None => "pick".into(),
        }
    }

    pub fn snap_at(&mut self, sim: &mut Match, spot: Vec3) -> String {
        if !self.aiming || sim.holder.is_none() {
            return String::new();
        }
        let holder = sim.holder.unwrap();
        let hp = sim.pl[holder].pos;
        let from = Vec3::f32(hp.x, 0.0, hp.z);
        let at = Vec3::f32(spot.x, 0.0, spot.z);
        let mut best: Option<Target> = None;
        let mut best_d = SNAP_NEAR;
        for t in targets(sim) {
            let mut d = at.distance_to(Vec3::f32(t.at.x, 0.0, t.at.z));
            if let Some(w) = t.who {
                let wp = sim.pl[w].pos;
                d = minf(d, at.distance_to(Vec3::f32(wp.x, 0.0, wp.z)));
            }
            if d < best_d {
                best_d = d;
                best = Some(t);
            }
        }
        self.last_action.clear();
        self.snap_out = false;
        match best {
            None => {
                if (at - from).length() < 1.0 {
                    return String::new();
                }
                self.snap(sim, at - from);
            }
            Some(b) => {
                if !self.too_far(sim, &b) {
                    self.lock_on(sim, &b);
                }
            }
        }
        if let Some(w) = self.snapped {
            sim.call_cut(Some(w));
            self.snapped_cut = sim.pl[w].cut_n;
            return format!("pick #{}", sim.pl[w].number);
        }
        if self.snapped_spot {
            return "basket".into();
        }
        self.last_action.clone()
    }

    pub fn set_aim(&mut self, spot: Vec3) {
        if !self.aiming {
            return;
        }
        self.snapped = None;
        self.snapped_spot = false;
        self.aim = Vec3::f32(spot.x, 0.0, spot.z);
        self.aim_set = true;
    }

    pub fn composing(&self, sim: &Match) -> bool {
        self.aiming
            && sim.offence == self.team_of(sim)
            && sim.phase == Phase::HOLD
            && (self.lb_down
                || self.rb_down
                || self.x_down
                || self.y_down
                || self.a_down
                || self.lt >= TRIGGER_FEEL
                || self.rt >= TRIGGER_FEEL
                || self.held_btn >= 0)
    }

    fn too_far(&mut self, sim: &mut Match, t: &Target) -> bool {
        if self.scheme != "full" || !sim.huck_length(Vec3::f32(t.at.x, 0.0, t.at.z)) {
            return false;
        }
        self.snapped = None;
        self.snapped_spot = false;
        if let Some(w) = t.who {
            if !self.snap_out && sim.call_cut(Some(w)) {
                self.last_action = format!("cut #{}", sim.pl[w].number);
            }
        }
        true
    }

    fn pick_toward(&self, sim: &Match, people: &[PId], from: Vec3, toward: Vec3, skip: Option<PId>) -> Option<PId> {
        let mut best = None;
        let mut best_s = -1e9;
        for &q in people {
            if Some(q) == skip {
                continue;
            }
            let qp = sim.pl[q].pos;
            let off = Vec3::f32(qp.x - from.x, 0.0, qp.z - from.z);
            if off.length() < 0.5 {
                continue;
            }
            let c = off.normalized().dot(toward.normalized());
            if c >= SNAP_CONE && c - 0.004 * off.length() > best_s {
                best_s = c - 0.004 * off.length();
                best = Some(q);
            }
        }
        best
    }

    pub fn shape_of(l: f64, r: f64) -> Dict {
        let o = Dict::new();
        if l >= TRIGGER_FEEL && r >= TRIGGER_FEEL {
            o.set("high", clampf(minf(l, r), 0.0, 1.0));
        } else if l >= TRIGGER_FEEL {
            if l < TOUCH_TOP {
                o.set("touch", true);
            } else {
                o.set("bounce", remap(clampf(l, TOUCH_TOP, 1.0), TOUCH_TOP, 1.0, 0.3, 1.0));
            }
        } else if r >= TRIGGER_FEEL {
            o.set("more", clampf(r, 0.0, 1.0));
        }
        o
    }

    pub fn bent_shape(l: f64, r: f64, low: bool) -> Dict {
        let o = Dict::new();
        if low && l >= TRIGGER_FEEL {
            o.set("bounce", remap(clampf(l, TRIGGER_FEEL, 1.0), TRIGGER_FEEL, 1.0, 0.3, 1.0));
        } else if l >= TRIGGER_FEEL {
            o.set("hook", clampf(l, 0.0, 1.0));
        }
        if r >= TRIGGER_FEEL {
            o.set("more", clampf(r, 0.0, 1.0));
        }
        o
    }

    pub fn held_throw(&self) -> Option<&str> {
        let w = if !self.path_throw.is_empty() { self.path_throw.as_str() } else if self.held_btn >= 0 { self.held_what.as_str() } else { "" };
        (self.release_throws && !w.is_empty() && w != "dump").then_some(w)
    }

    fn update_size(&mut self, sim: &mut Match) {
        use vu_sim::match_::aim::{aim_size, SIZE_THROWS};
        let Some(h) = sim.holder else { return };
        let hp = sim.pl[h].pos;
        let d = Vec2::new(self.aim.x as f64 - hp.x as f64, self.aim.z as f64 - hp.z as f64).length();
        let side = sim.side_throw(self.aim);
        let mut solves = 0;
        let mut reaching = 0;
        for (i, (k, huck)) in SIZE_THROWS.iter().enumerate() {
            let (kind, o) = if *huck { (side.clone(), dict! {"huck" => true}) } else { (k.to_string(), Dict::new()) };
            let r = match sim.reach_known(&kind, &o, self.aim, d) {
                Some(r) => r,
                None if solves < 2 => {
                    solves += 1;
                    sim.past_reach(&kind, &o, self.aim, d).is_none()
                }
                None => self.size_seen[i],
            };
            self.size_seen[i] = r;
            reaching += r as usize;
        }
        self.aim_size = aim_size(reaching);
    }

    pub fn marker_throw(&self, sim: &mut Match, longest: bool) -> (String, Dict) {
        if longest {
            let o = dict! {"huck" => true};
            if let Some(sn) = self.snapped {
                o.set("to", Var::P(sn));
            }
            return (sim.side_throw(self.aim), o);
        }
        let o = self.throw_opts();
        if let Some(sn) = self.snapped {
            o.set("to", Var::P(sn));
        }
        let held = if self.path_throw.is_empty() { self.held_what.as_str() } else { self.path_throw.as_str() };
        let mut kind = match held {
            "hammer" | "scoober" | "blade" | "push" | "cloud" | "backhand" | "forehand" => held.to_string(),
            "huck" => {
                o.set("huck", true);
                sim.side_throw(self.aim)
            }
            _ => sim.side_throw(self.aim),
        };
        if o.get("low", false).truthy() && (kind == "backhand" || kind == "forehand") {
            kind = format!("low_{kind}");
        }
        (kind, o)
    }

    pub fn throw_opts(&self) -> Dict {
        let bent = self.lb_down || self.rb_down;
        let o = if bent { Self::bent_shape(self.lt, self.rt, self.x_down) } else { Self::shape_of(self.lt, self.rt) };
        if self.lt >= TRIGGER_FEEL {
            o.set("arc", clampf(self.lt, 0.0, 1.0));
        }
        o.set("oi", self.lb_down);
        o.set("io", self.rb_down && !self.lb_down);
        o.set("fake_first", self.fake_first);
        if self.x_down && !(bent && o.has("bounce")) {
            o.set("low", true);
        }
        if self.y_down {
            o.set("high", 1.0);
            o.erase("touch");
            o.erase("bounce");
        }
        if self.snapped_spot {
            o.set("basket", true);
        }
        if self.scheme == "simple" {
            o.set("no_force", true);
        }
        o
    }

    pub fn tick_held(&mut self, dt: f64) {
        if self.camera_on_l3 && self.r3_down && !self.sticks_chord && !self.r3_long {
            self.r3_t += dt;
            if self.r3_t >= RECENTRE_HOLD {
                self.r3_long = true;
                self.r3_replay = false;
                self.recentre_req = true;
            }
        }
    }

    pub fn press(&mut self, sim: &mut Match, button: i64) -> String {
        let on_o = sim.offence == self.team_of(sim);
        let tm = self.team_of(sim);
        self.last_action.clear();
        if button == jb::LEFT_STICK || button == jb::RIGHT_STICK {
            let other = if button == jb::LEFT_STICK { self.r3_down } else { self.l3_down };
            if other {
                (self.l3_down, self.r3_down) = (true, true);
                self.sticks_chord = true;
                self.r3_replay = false;
                self.last_action = if self.camera_on_l3 { String::new() } else { "recentre".into() };
                return self.last_action.clone();
            }
            if button == jb::RIGHT_STICK {
                (self.r3_t, self.r3_long) = (0.0, false);
            }
            if self.scheme == "simple" {
                if button == jb::LEFT_STICK { self.l3_down = true } else { self.r3_down = true }
            }
        }
        if self.menu_open && [jb::DPAD_UP, jb::DPAD_DOWN, jb::B, jb::GUIDE].contains(&button) {
            match button {
                jb::DPAD_UP => self.menu_move(-1),
                jb::DPAD_DOWN => self.menu_move(1),
                jb::B => {
                    let items = self.menu_items();
                    let pick = items[self.menu_sel].clone();
                    if self.menu_defence {
                        self.chosen_call = pick;
                    } else {
                        self.chosen_play = pick;
                    }
                    self.menu_open = false;
                    self.last_action = self.run_chosen(sim);
                }
                _ => {
                    self.menu_open = false;
                    self.last_action = "menu".into();
                }
            }
            return self.last_action.clone();
        }
        if self.calls_open && [jb::Y, jb::B, jb::A, jb::X].contains(&button) {
            self.calls_open = false;
            let key = match button {
                jb::Y => "Y",
                jb::B => "B",
                jb::A => "A",
                _ => "X",
            };
            let what = if on_o { sim.call_offence(tm, key) } else { String::new() };
            self.last_action = format!("call {what}");
            return self.last_action.clone();
        }
        if sim.pickup && sim.spirit_open && button == jb::A {
            self.last_action = "again".into();
            return self.last_action.clone();
        }
        if !sim.call.is_empty() && (button == jb::A || button == jb::B) {
            if sim.human_answers() {
                sim.answer_call(button == jb::A);
                self.last_action = if button == jb::A { "no contest" } else { "contest" }.into();
            } else if button == jb::B && sim.retract_call() {
                self.last_action = "retract".into();
            }
            return self.last_action.clone();
        }
        if sim.huddle_open && ![jb::BACK, jb::START, jb::GUIDE].contains(&button) {
            return self.huddle_press(sim, button);
        }
        if sim.pull_aiming && tm >= 0 && sim.pulling_team() == tm && sim.pull_mine() {
            match button {
                jb::DPAD_LEFT | jb::DPAD_UP | jb::LEFT_SHOULDER => {
                    sim.pull_choose(-1, "");
                    self.last_action = sim.pull_style.clone();
                    return self.last_action.clone();
                }
                jb::DPAD_RIGHT | jb::DPAD_DOWN | jb::RIGHT_SHOULDER => {
                    sim.pull_choose(1, "");
                    self.last_action = sim.pull_style.clone();
                    return self.last_action.clone();
                }
                jb::A => {
                    let inf = Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY);
                    self.last_action = if sim.user_pull(inf) { "pull".into() } else { String::new() };
                    return self.last_action.clone();
                }
                _ => {}
            }
            if ![jb::BACK, jb::START].contains(&button) {
                return String::new();
            }
        }
        if sim.phase == Phase::LINE_UP && tm >= 0 && sim.pulling_team() == tm && ![jb::BACK, jb::START].contains(&button) {
            match button {
                jb::LEFT_SHOULDER => self.lb_down = true,
                jb::RIGHT_SHOULDER => self.rb_down = true,
                jb::X => self.x_down = true,
                jb::Y => self.y_down = true,
                _ => {}
            }
            return String::new();
        }
        if sim.practice == "throw" && sim.tp_basket() && (button == jb::LEFT_STICK || button == jb::RIGHT_STICK) {
            let shown = sim.tp_preview && !sim.last_preview.is_empty();
            let done = if button == jb::LEFT_STICK { sim.preview_again() } else { sim.set_tp_preview(false) };
            self.last_action = if done {
                if sim.tp_preview {
                    "preview"
                } else if shown && button == jb::LEFT_STICK {
                    "thrown"
                } else {
                    "throwing"
                }
                .into()
            } else {
                String::new()
            };
            return self.last_action.clone();
        }
        if self.scheme == "simple" && ![jb::BACK, jb::START, jb::GUIDE].contains(&button) {
            return self.simple_press(sim, button, on_o);
        }
        match button {
            jb::BACK => {
                self.back_down = true;
                self.back_t = 0.0;
                self.back_menu = false;
            }
            jb::START => {
                if sim.practice.is_empty() && tm >= 0 && !sim.huddle_open && !self.paused {
                    if self.menu_open {
                        self.menu_open = false;
                    } else {
                        self.open_menu(sim);
                    }
                    self.last_action = "menu".into();
                } else {
                    self.paused = !self.paused;
                    self.last_action = "pause".into();
                }
            }
            jb::GUIDE => {
                if on_o && self.aiming {
                    if sim.ttb {
                        self.ttb_held = "floater".into();
                        self.ttb_credit(sim);
                        self.last_action = self.throw_button(sim, "floater");
                    } else {
                        self.last_action = self.throw_press(sim, button, "floater");
                    }
                } else {
                    self.last_action = "camera".into();
                }
            }
            jb::LEFT_STICK => {
                self.l3_down = true;
                if self.r3_down {
                    self.sticks_chord = true;
                    self.r3_replay = false;
                    return self.last_action.clone();
                }
                if self.aiming {
                    self.reset_aim(sim);
                    self.last_action = "aim".into();
                } else if !on_o && sim.back_on_mark() {
                    self.last_action = "mark".into();
                } else if self.camera_on_l3 {
                    self.l3_camera = true;
                }
            }
            jb::RIGHT_STICK => {
                self.r3_down = true;
                if self.l3_down {
                    self.sticks_chord = true;
                    return self.last_action.clone();
                }
                let c = sim.human_call();
                self.last_action = if !c.is_empty() { format!("call {c}") } else { String::new() };
                self.r3_replay = c.is_empty() && sim.practice.is_empty();
            }
            jb::LEFT_SHOULDER => {
                self.lb_down = true;
                if !on_o && tm >= 0 {
                    let p = sim.cycle_human(-1);
                    self.last_action = p.map_or(String::new(), |p| format!("you #{}", sim.pl[p].number));
                    self.def_pick = None;
                }
            }
            jb::RIGHT_SHOULDER => {
                self.rb_down = true;
                if !on_o && tm >= 0 && self.def_pick.is_some() {
                    let dp = self.def_pick.unwrap();
                    sim.switch_to(Some(dp));
                    self.last_action = format!("you #{}", sim.pl[dp].number);
                    self.def_pick = None;
                } else if !on_o && tm >= 0 {
                    let p = sim.cycle_human(1);
                    self.last_action = p.map_or(String::new(), |p| format!("you #{}", sim.pl[p].number));
                }
            }
            jb::A => {
                if on_o && self.aiming {
                    self.a_down = true;
                    self.a_used = false;
                } else if on_o && sim.recv_may_() {
                    self.last_action = if sim.human_recv_go() { "go to the disc".into() } else { String::new() };
                } else if !on_o && tm >= 0 {
                    sim.call_up(tm);
                    self.last_action = "up".into();
                }
            }
            jb::X => {
                if on_o {
                    self.x_down = true;
                    self.last_action = "low".into();
                } else if self.marking(sim) {
                    self.last_action = format!("stance {}", sim.set_mark_pose(tm, "strike"));
                } else if tm >= 0 {
                    sim.call_deep(tm);
                    self.last_action = "deep".into();
                }
            }
            jb::Y => {
                if on_o {
                    self.y_down = true;
                    self.last_action = "high".into();
                } else if self.marking(sim) {
                    self.last_action = format!("stance {}", sim.set_mark_pose(tm, "tight"));
                } else if tm >= 0 {
                    sim.call_poach(tm);
                    self.last_action = "poach".into();
                }
            }
            jb::B => {
                if on_o && self.held_btn >= 0 {
                    self.clear_throw(sim);
                    self.last_action = "clear".into();
                } else if on_o {
                    self.calls_open = true;
                    self.calls_left = CALLS_TIME;
                    self.calls_ez = sim.in_red_zone();
                    self.last_action = "calls".into();
                } else if self.marking(sim) {
                    self.last_action = format!("stance {}", sim.set_mark_pose(tm, "deny_high"));
                } else if tm >= 0 {
                    sim.call_switch(tm);
                    self.last_action = "switch".into();
                }
            }
            _ => {
                if let Some(t) = throws(button) {
                    if on_o && self.a_down && self.aiming {
                        self.a_used = true;
                        self.last_action = if self.send_fake(sim, Some(t), self.x_down) { format!("fake {t}") } else { String::new() };
                    } else if on_o {
                        let mut what = t.to_string();
                        if button == jb::DPAD_DOWN && self.y_down {
                            what = "floater".into();
                        }
                        if sim.ttb {
                            self.ttb_held = what.clone();
                            self.ttb_credit(sim);
                            self.last_action = self.throw_button(sim, &what);
                        } else {
                            self.last_action = self.throw_press(sim, button, &what);
                        }
                    } else {
                        self.last_action = self.read_for(sim, button);
                    }
                }
            }
        }
        self.last_action.clone()
    }

    pub fn release(&mut self, sim: &mut Match, button: i64) -> String {
        self.last_action.clear();
        if button == jb::LEFT_STICK || button == jb::RIGHT_STICK {
            if button == jb::LEFT_STICK {
                self.l3_down = false;
                if std::mem::take(&mut self.l3_camera) && !self.sticks_chord {
                    self.last_action = "camera".into();
                }
            } else {
                self.r3_down = false;
                if self.r3_replay && !self.sticks_chord {
                    self.last_action = "replay".into();
                }
                self.r3_replay = false;
            }
            if !self.l3_down && !self.r3_down {
                self.sticks_chord = false;
            }
            return self.last_action.clone();
        }
        if self.held_btn >= 0 && button == self.held_btn {
            let mut w = self.held_what.clone();
            if button == jb::DPAD_DOWN && self.y_down && self.scheme != "simple" {
                w = "floater".into();
            }
            self.held_btn = -1;
            self.held_what.clear();
            self.path_throw.clear();
            if sim.offence == self.team_of(sim) && self.aiming {
                if self.do_throw(sim, &w, false) {
                    self.last_action = "throw".into();
                } else {
                    sim.clear_preview();
                    self.why_not(sim, &w);
                }
            } else {
                sim.clear_preview();
            }
            return self.last_action.clone();
        }
        if throws(button).is_some_and(|t| t == self.ttb_held)
            || ((button == jb::GUIDE || button == jb::DPAD_DOWN) && self.ttb_held == "floater")
        {
            self.ttb_held.clear();
        }
        if self.scheme == "simple" && (button == jb::X || button == jb::LEFT_SHOULDER) {
            if button == jb::LEFT_SHOULDER {
                self.fake_low = false;
            } else if self.fake_x.take() == Some(false) && self.aiming && sim.offence == self.team_of(sim) {
                let low = self.fake_low;
                self.last_action = if self.send_fake(sim, None, low) { "fake".into() } else { String::new() };
                return self.last_action.clone();
            }
        }
        if button == jb::A && self.a_down {
            self.a_down = false;
            if !self.a_used && self.aiming && sim.offence == self.team_of(sim) {
                self.last_action = if self.send_fake(sim, None, self.x_down) { "fake".into() } else { String::new() };
            }
            return self.last_action.clone();
        }
        if button == jb::BACK && self.back_down {
            self.back_down = false;
            if !self.back_menu {
                self.last_action = "card".into();
            }
            self.back_menu = false;
            return self.last_action.clone();
        }
        match button {
            jb::LEFT_SHOULDER => self.lb_down = false,
            jb::RIGHT_SHOULDER => self.rb_down = false,
            jb::X => self.x_down = false,
            jb::Y => self.y_down = false,
            _ => {}
        }
        self.last_action.clone()
    }

    pub fn calls_items(&self) -> Vec<(String, String)> {
        let (c, names) = if self.calls_ez { (EZ_CALLS, EZ_NAMES) } else { (CALLS, CALL_NAMES) };
        let look = |tab: &[(&str, &str)], k: &str| tab.iter().find(|(a, _)| *a == k).map(|(_, b)| b.to_string()).unwrap_or_default();
        ["Y", "B", "A", "X"].iter().map(|b| (b.to_string(), look(names, &look(c, b)))).collect()
    }

    pub fn throw(&mut self, sim: &mut Match, kind: &str, look: bool) -> bool {
        if !self.aiming || (!self.aim_set && kind != "dump") {
            return false;
        }
        let mut kind = kind.to_string();
        let mut o = self.throw_opts();
        let mut at = self.aim;
        if kind == "hammer" && self.y_down && tb::udbh_on() {
            kind = ts::UDBH.to_string();
            o = dict! {"roll" => clampf(self.rt, 0.0, 1.0), "fake_first" => self.fake_first};
            if self.lt >= TRIGGER_FEEL {
                o.set("arc", clampf(self.lt, 0.0, 1.0));
            }
        }
        let behind = kind == "dump" && self.aim_set && sim.behind_(self.aim);
        if kind == "dump" {
            let over = sim.cloud_dump(self.aim, self.snapped);
            if behind && (over.is_empty() || over.at(0).v3().distance_to(self.aim) > 1e-3) {
                kind = sim.side_throw(self.aim);
                o = dict! {"floaty" => DUMP_FLOAT, "fake_first" => self.fake_first};
                if let Some(sn) = self.snapped {
                    o.set("to", Var::P(sn));
                }
            } else if !over.is_empty() {
                at = over.at(0).v3();
                kind = "cloud".into();
                o = dict! {"fake_first" => self.fake_first};
                let who = over.at(1);
                if !who.is_nil() {
                    o.set("to", who);
                }
            } else {
                let dt = sim.dump_throw();
                if dt.is_empty() {
                    if !look || self.path_throw != "dump" {
                        self.last_action = "no dump behind her".into();
                        sim.say("Dump: no team-mate behind you to dump to");
                    }
                    return false;
                }
                at = dt.at(0).v3();
                kind = dt.at(1).s().to_string();
                o = dt.at(2).dict();
                o.set("fake_first", self.fake_first);
                self.aim = Vec3::f32(at.x, 0.0, at.z);
                sim.human_aim = self.aim;
            }
        } else if let Some(sn) = self.snapped {
            o.set("to", Var::P(sn));
        }
        if look {
            o.set("preview", true);
        }
        let ok = self.send_throw(sim, at, &kind, o);
        if crate::netplay::debug_log() {
            eprintln!("[pad] throw {kind} look {look} at ({:.1},{:.1}) snapped {:?} acting {} -> {ok}", at.x, at.z, self.snapped, sim.acting);
        }
        if ok && !look {
            self.fake_first = false;
        }
        ok
    }

    pub fn throw_press(&mut self, sim: &mut Match, button: i64, what: &str) -> String {
        if sim.ttb {
            return self.throw_button(sim, what);
        }
        if self.release_throws && self.aiming {
            self.held_btn = button;
            self.held_what = what.to_string();
            self.path_throw.clear();
            if self.show_path && self.do_throw(sim, what, true) {
                self.path_throw = what.to_string();
                self.path_t = PATH_EVERY;
            }
            return "path".into();
        }
        self.throw_button(sim, what)
    }

    pub fn throw_button(&mut self, sim: &mut Match, what: &str) -> String {
        self.path_throw.clear();
        if sim.ttb {
            return "path".into();
        }
        if self.do_throw(sim, what, false) {
            return "throw".into();
        }
        self.why_not(sim, what);
        String::new()
    }

    fn why_not(&mut self, sim: &mut Match, what: &str) {
        if !self.aiming || self.aim_set || what == "dump" || what == "huck" || sim.offence != self.team_of(sim) || sim.phase != Phase::HOLD {
            return;
        }
        self.last_action = "no target".into();
        sim.say(if self.scheme == "simple" {
            "No target: the right stick picks a team-mate, or the left stick aims anywhere"
        } else {
            "No target: the right stick locks a team-mate, or the left stick aims"
        });
    }

    pub fn do_throw(&mut self, sim: &mut Match, what: &str, look: bool) -> bool {
        match what {
            "floater" => self.floater(sim, look),
            "cloud" => {
                let hi = self.y_down;
                self.cloud(sim, look, hi)
            }
            "huck" => self.simple_huck(sim, look),
            "simple" => {
                let Some(h) = sim.holder else { return false };
                if !self.aiming || !self.aim_set {
                    return false;
                }
                let o = Dict::new();
                if sim.is_break(sim.pl[h].pos, self.aim) {
                    o.set("high", 1.0);
                }
                if let Some(sn) = self.snapped {
                    o.set("to", Var::P(sn));
                }
                if look {
                    o.set("preview", true);
                }
                let k = sim.side_throw(self.aim);
                let at = self.aim;
                self.send_throw(sim, at, &k, o)
            }
            _ => self.throw(sim, what, look),
        }
    }

    pub fn floater(&mut self, sim: &mut Match, look: bool) -> bool {
        if !self.aiming || !self.aim_set {
            return false;
        }
        let mut o = dict! {"floaty" => FLOAT_Y + (1.0 - FLOAT_Y) * clampf(self.rt, 0.0, 1.0), "fake_first" => self.fake_first};
        if self.snapped_spot {
            o.set("basket", true);
        }
        if let Some(sn) = self.snapped {
            o.set("to", Var::P(sn));
        }
        if look {
            o.set("preview", true);
        }
        let mut kind = sim.side_throw(self.aim);
        if let Some(h) = sim.holder {
            let hp = sim.pl[h].pos;
            let d = Vec2::new(self.aim.x as f64 - hp.x as f64, self.aim.z as f64 - hp.z as f64).length();
            if self.rt >= CLOUD_RT && !sim.pull_aiming && d <= ts::range_of("cloud") {
                kind = "cloud".into();
                o = dict! {"fake_first" => self.fake_first, "preview" => look, "basket" => self.snapped_spot};
                if let Some(sn) = self.snapped {
                    o.set("to", Var::P(sn));
                }
            }
        }
        let at = self.aim;
        let ok = self.send_throw(sim, at, &kind, o);
        if ok && !look {
            self.fake_first = false;
        }
        ok
    }

    pub fn cloud(&mut self, sim: &mut Match, look: bool, high: bool) -> bool {
        let Some(h) = sim.holder else { return false };
        if !self.aiming || !self.aim_set {
            return false;
        }
        let hp = sim.pl[h].pos;
        if Vec2::new(self.aim.x as f64 - hp.x as f64, self.aim.z as f64 - hp.z as f64).length() > ts::cloud_range(high) {
            if !look {
                self.last_action = format!("too far for a cloud ({} m)", ts::cloud_range(high) as i64);
            }
            return false;
        }
        let o = dict! {"fake_first" => self.fake_first, "basket" => self.snapped_spot};
        if high {
            o.set("high", 1.0);
        }
        if let Some(sn) = self.snapped {
            o.set("to", Var::P(sn));
        }
        if look {
            o.set("preview", true);
        }
        let at = self.aim;
        let ok = self.send_throw(sim, at, "cloud", o);
        if ok && !look {
            self.fake_first = false;
        }
        ok
    }

    pub fn menu_items(&self) -> Vec<String> {
        if self.menu_defence {
            let mut v: Vec<String> = DEF_CALLS.iter().map(|s| s.to_string()).collect();
            v.push("zone".into());
            v.push("person".into());
            v
        } else {
            SET_PLAYS.iter().map(|s| s.to_string()).collect()
        }
    }

    fn open_menu(&mut self, sim: &Match) {
        self.menu_open = true;
        self.menu_defence = sim.offence != self.team_of(sim);
        let cur = if self.menu_defence { self.chosen_call.clone() } else { self.chosen_play.clone() };
        self.menu_sel = self.menu_items().iter().position(|s| *s == cur).unwrap_or(0);
    }

    fn huddle_press(&mut self, sim: &mut Match, button: i64) -> String {
        let t = self.team_of(sim);
        match button {
            jb::A => self.last_action = if sim.huddle_ready() { "ready".into() } else { String::new() },
            jb::LEFT_SHOULDER | jb::RIGHT_SHOULDER => {
                if !sim.multi() {
                    sim.huddle_line(if button == jb::RIGHT_SHOULDER { 1 } else { -1 });
                    self.last_action = format!("line {}", sim.line_on.at(t).i() + 1);
                }
            }
            jb::Y | jb::B => {
                self.last_action = sim.huddle_choose(if button == jb::Y { "Y" } else { "B" });
            }
            jb::X => {
                self.x_down = true;
                self.last_action = "breathe".into();
            }
            jb::DPAD_LEFT | jb::DPAD_RIGHT | jb::DPAD_UP | jb::DPAD_DOWN => {
                if sim.offence != t {
                    let f = match button {
                        jb::DPAD_LEFT => "forehand",
                        jb::DPAD_RIGHT => "backhand",
                        jb::DPAD_UP => "straight",
                        _ => "trap",
                    };
                    sim.call_force(t, f);
                    self.last_action = format!("force {f}");
                }
            }
            _ => {}
        }
        self.last_action.clone()
    }

    fn simple_press(&mut self, sim: &mut Match, button: i64, on_o: bool) -> String {
        let tm = self.team_of(sim);
        if button == jb::RIGHT_STICK || (button == jb::Y && !sim.human_can_call().is_empty()) {
            let c = sim.human_call();
            self.last_action = if !c.is_empty() {
                format!("call {c}")
            } else if button == jb::RIGHT_STICK && sim.practice.is_empty() {
                "replay".into()
            } else {
                String::new()
            };
            return self.last_action.clone();
        }
        if on_o {
            match button {
                jb::A => self.last_action = self.throw_press(sim, button, "simple"),
                jb::B => self.last_action = self.throw_press(sim, button, "dump"),
                jb::X => self.fake_x = Some(false),
                jb::LEFT_SHOULDER => self.fake_low = true,
                jb::Y => self.last_action = self.throw_press(sim, button, "huck"),
                b => {
                    if let Some(t) = throws(b) {
                        if self.fake_x.is_some() {
                            self.fake_x = Some(true);
                            let low = self.fake_low;
                            self.last_action = if self.aiming && self.send_fake(sim, Some(t), low) { format!("fake {t}") } else { String::new() };
                        } else {
                            self.last_action = self.throw_press(sim, b, t);
                        }
                    }
                }
            }
            return self.last_action.clone();
        }
        if tm < 0 {
            return String::new();
        }
        match button {
            jb::A => self.last_action = self.simple_play_disc(sim),
            jb::B => {
                self.last_action = if sim.human_to_nearest() {
                    format!("you #{}", sim.pl[sim.human.unwrap()].number)
                } else {
                    String::new()
                }
            }
            jb::X => {
                sim.call_switch(tm);
                self.last_action = "switch".into();
            }
            _ => {}
        }
        self.last_action.clone()
    }

    fn simple_huck(&mut self, sim: &mut Match, look: bool) -> bool {
        let Some(h) = sim.holder else { return false };
        if !self.aiming {
            return false;
        }
        let d = sim.dir[sim.offence as usize] as f64;
        let mut best: Option<PId> = None;
        for &q in sim.teams[sim.offence as usize].clone().iter() {
            if q != h && !sim.pl[q].benched && best.is_none_or(|b| (sim.pl[q].pos.x as f64) * d > (sim.pl[b].pos.x as f64) * d) {
                best = Some(q);
            }
        }
        let Some(best) = best else { return false };
        let k = sim.side_throw(sim.pl[best].pos);
        let at = sim.lead_for(Some(best), &k, Dict::new());
        let k2 = sim.side_throw(at);
        self.send_throw(sim, at, &k2, dict! {"huck" => true, "preview" => look, "no_force" => true})
    }

    fn simple_play_disc(&mut self, sim: &mut Match) -> String {
        let tm = self.team_of(sim);
        if sim.phase == Phase::FLIGHT && !sim.is_pull {
            if let Some(me) = sim.human {
                let (dp, mp) = (sim.disc.pos, sim.pl[me].pos);
                if dp.y as f64 > 2.0 && Vec2::new(dp.x as f64 - mp.x as f64, dp.z as f64 - mp.z as f64).length() < 3.0 {
                    return if sim.human_jump() { "jump".into() } else { String::new() };
                }
            }
            if sim.human_dive(Vec3::ZERO, true) {
                return "layout".into();
            }
            return if sim.human_jump() { "jump".into() } else { String::new() };
        }
        let mk = sim.marker_();
        if sim.phase == Phase::HOLD && sim.human.is_some() && sim.human == mk {
            let f = sim.force_now(tm);
            let k = if f == "forehand" || f == "backhand" { f } else { "forehand".to_string() };
            if sim.guess_lock > 0.0 {
                return "clawing the air".into();
            }
            return if sim.guess_throw(&k) { format!("read {k}") } else { String::new() };
        }
        String::new()
    }

    fn menu_move(&mut self, step: i64) {
        self.menu_sel = posmod(self.menu_sel as i64 + step, self.menu_items().len() as i64) as usize;
    }

    fn menu_stick(&mut self, dt: f64, left: Vec2) {
        self.menu_wait -= dt;
        if (left.y as f64).abs() < 0.5 {
            self.menu_wait = 0.0;
            return;
        }
        if self.menu_wait <= 0.0 {
            self.menu_move(if left.y > 0.0 { 1 } else { -1 });
            self.menu_wait = MENU_STEP;
        }
    }

    pub fn ttb_credit(&mut self, sim: &mut Match) -> bool {
        sim.ttb_tries += 1;
        let c = self.ttb_now();
        self.ttb_prev = c.clone();
        self.ttb_read = self.read_words(&c);
        sim.ttb_credit(&c.0, c.1)
    }

    pub fn ttb_sweep(&mut self, sim: &mut Match) {
        if self.ttb_held.is_empty() {
            self.ttb_prev = (String::new(), 0.0);
            return;
        }
        let c = self.ttb_now();
        let prev_id = self.ttb_prev.0.clone();
        if !prev_id.is_empty() && prev_id != c.0 {
            let pr = tb::row(&prev_id);
            let axis = pr.get("axis", "").s().to_string();
            let low = (axis == "rt" && self.rt < TRIGGER_FEEL)
                || (axis == "lt" && self.lt < TRIGGER_FEEL)
                || (axis == "both" && minf(self.lt, self.rt) < TRIGGER_FEEL);
            if low && *pr.get("button", "").s() == *self.ttb_held {
                sim.ttb_credit_range(&prev_id, self.ttb_prev.1, 0.0);
            }
        }
        let from = if prev_id == c.0 { self.ttb_prev.1 } else { c.1 };
        if !c.0.is_empty() {
            sim.ttb_credit_range(&c.0, from, c.1);
        }
        self.ttb_prev = c;
    }

    fn read_words(&self, c: &(String, f64)) -> String {
        let mut held: Vec<String> = Vec::new();
        if self.lb_down {
            held.push("LB".into());
        }
        if self.rb_down {
            held.push("RB".into());
        }
        if self.x_down {
            held.push("X".into());
        }
        if self.y_down {
            held.push("Y".into());
        }
        held.push(
            match self.ttb_held.as_str() {
                "backhand" => "<",
                "forehand" => ">",
                "hammer" => "^",
                "dump" | "floater" => "v",
                other => other,
            }
            .to_string(),
        );
        let t = format!("  LT {:.2}  RT {:.2}", self.lt, self.rt);
        if c.0.is_empty() {
            return format!("{}{t}  ->  nothing in the bundle (the dump)", held.join(" + "));
        }
        let r = tb::row(&c.0);
        let q = if tb::is_band(&r) { format!("  quarter {}", tb::slice_of(&r, c.1) + 1) } else { String::new() };
        format!("{}{t}  ->  {}{q}", held.join(" + "), r.at("name").s())
    }

    pub fn ttb_now(&self) -> (String, f64) {
        if self.ttb_held.is_empty() {
            return (String::new(), 0.0);
        }
        let a = tb::classify(&self.ttb_held, self.lb_down, self.rb_down, self.x_down, self.y_down, self.lt, self.rt);
        (a.at(0).s().to_string(), a.at(1).f())
    }

    pub fn clear_throw(&mut self, sim: &mut Match) {
        self.held_btn = -1;
        self.held_what.clear();
        self.path_throw.clear();
        sim.clear_preview();
    }

    pub fn clear_held(&mut self) {
        self.ttb_held.clear();
        self.held_btn = -1;
        self.held_what.clear();
        self.lb_down = false;
        self.rb_down = false;
        self.x_down = false;
        self.y_down = false;
        self.a_down = false;
        self.a_used = false;
        self.fake_x = None;
        self.fake_low = false;
        self.back_down = false;
        self.back_menu = false;
        self.path_throw.clear();
        self.fake_first = false;
        self.aiming = false;
        self.snapped = None;
        self.snapped_spot = false;
        self.menu_open = false;
        self.calls_open = false;
    }

    fn run_chosen(&mut self, sim: &mut Match) -> String {
        let t = self.team_of(sim);
        if t < 0 {
            return String::new();
        }
        if sim.offence == t {
            sim.run_set_play(t, &self.chosen_play);
            return format!("set {}", self.chosen_play);
        }
        sim.run_set_play(t, &self.chosen_call);
        format!("call {}", self.chosen_call)
    }

    fn read_for(&mut self, sim: &mut Match, button: i64) -> String {
        if sim.guess_lock > 0.0 {
            return "clawing the air".into();
        }
        let g = throws(button).unwrap();
        if sim.guess_throw(g) { format!("read {g}") } else { String::new() }
    }

    pub fn nintendo_layout(name: &str, raw_name: &str) -> bool {
        let n = format!("{name} {raw_name}").to_lowercase();
        NINTENDO_NAMES.iter().any(|w| n.contains(w))
    }

    pub fn pick(devices: &[(i64, String, bool)]) -> i64 {
        let mut fallback = -1;
        for (d, name, known) in devices {
            let n = name.to_lowercase();
            if NOT_PADS.iter().any(|w| n.contains(w)) {
                continue;
            }
            if *known {
                return *d;
            }
            if fallback < 0 {
                fallback = *d;
            }
        }
        fallback
    }
}

#[allow(dead_code)]
fn _unused() -> Var {
    arr![1].into()
}

#[cfg(test)]
mod camera_l3_tests {
    use super::*;

    #[test]
    fn l3_is_the_camera_where_guide_is_windows_own() {
        let mut m = Match::new(1, 0);
        let mut g = Gamepad::new(0);
        g.camera_on_l3 = true;
        g.aiming = false;
        assert_eq!(g.press(&mut m, jb::LEFT_STICK), "", "L3 has nothing else to do at the start");
        assert_eq!(g.release(&mut m, jb::LEFT_STICK), "camera");
        g.press(&mut m, jb::LEFT_STICK);
        g.press(&mut m, jb::RIGHT_STICK);
        assert_ne!(g.release(&mut m, jb::LEFT_STICK), "camera", "the sticks chord is not the camera");
        g.release(&mut m, jb::RIGHT_STICK);
        let mut lin = Gamepad::new(0);
        lin.camera_on_l3 = false;
        lin.aiming = false;
        lin.press(&mut m, jb::LEFT_STICK);
        assert_ne!(lin.release(&mut m, jb::LEFT_STICK), "camera");
    }

    #[test]
    fn windows_recentres_on_r3_held_a_second() {
        let mut m = Match::new(1, 0);
        let mut g = Gamepad::new(0);
        g.camera_on_l3 = true;
        g.aiming = false;
        g.press(&mut m, jb::LEFT_STICK);
        assert_eq!(g.press(&mut m, jb::RIGHT_STICK), "", "both sticks in: nothing on Windows");
        g.tick_held(2.0);
        assert_ne!(g.release(&mut m, jb::LEFT_STICK), "camera", "nor the camera");
        assert_ne!(g.release(&mut m, jb::RIGHT_STICK), "replay");
        assert!(!g.recentre_req, "a chord held is not R3 held");
        g.press(&mut m, jb::RIGHT_STICK);
        for _ in 0..55 {
            g.tick_held(1.0 / 60.0);
        }
        assert!(!g.recentre_req, "under a second: not yet");
        for _ in 0..10 {
            g.tick_held(1.0 / 60.0);
        }
        assert!(g.recentre_req, "R3 held a second: the recentre");
        assert_eq!(g.release(&mut m, jb::RIGHT_STICK), "", "no replay after the hold");
        g.recentre_req = false;
        g.press(&mut m, jb::RIGHT_STICK);
        g.tick_held(0.2);
        assert_eq!(g.release(&mut m, jb::RIGHT_STICK), "replay", "a short R3: the replay");
        assert!(!g.recentre_req);
        let mut lin = Gamepad::new(0);
        lin.camera_on_l3 = false;
        lin.press(&mut m, jb::RIGHT_STICK);
        lin.tick_held(2.0);
        assert!(!lin.recentre_req);
        assert_eq!(lin.release(&mut m, jb::RIGHT_STICK), "replay", "Linux: R3 is the replay, held or not");
        lin.press(&mut m, jb::LEFT_STICK);
        assert_eq!(lin.press(&mut m, jb::RIGHT_STICK), "recentre", "Linux: both sticks in");
    }

    #[test]
    fn the_hints_name_each_systems_stick_buttons() {
        use iq_pad::hints::{hint, terms, InputKind};
        let pad = InputKind::Pad;
        let kb = InputKind::KeyboardMouse;
        assert_eq!([hint(&camera_ctl(false), pad), hint(&look_switch_ctl(false), pad), hint(&recentre_ctl(false), pad)], ["Guide", "L3", "both sticks in"]);
        assert_eq!([hint(&camera_ctl(true), pad), hint(&look_switch_ctl(true), pad), hint(&recentre_ctl(true), pad)], ["L3", "L3 held", "R3 held a second"]);
        for win in [false, true] {
            assert_eq!([hint(&camera_ctl(win), kb), hint(&look_switch_ctl(win), kb), hint(&recentre_ctl(win), kb)], ["C", ".", "Home"]);
            for c in [camera_ctl(win), look_switch_ctl(win), recentre_ctl(win)] {
                terms::assert_for(pad, "a pad hint", hint(&c, pad));
                terms::assert_for(kb, "a keyboard hint", hint(&c, kb));
            }
        }
        assert_eq!(CAMERA, camera_ctl(CAMERA_ON_L3));
        assert_eq!(RECENTRE, recentre_ctl(CAMERA_ON_L3));
        assert_eq!(LOOK_SWITCH, look_switch_ctl(CAMERA_ON_L3));
    }
}
