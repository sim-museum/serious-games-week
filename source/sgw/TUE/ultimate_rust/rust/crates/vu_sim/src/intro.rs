// SPDX-License-Identifier: MPL-2.0

use crate::disc_flight::State;
use crate::match_::{Match, Phase, CATCH_FROM, DT, PLAYERS};
use crate::player_state::PlayerState;
use crate::var::{Arr, Dict, PId, Var};
use crate::{dict, field};
use indexmap::IndexMap;
use vu_gd::*;

pub const ROLES: [&str; 7] = ["thrower", "dump", "swing", "layout", "cutter", "scorer", "arriving"];
pub const SPOTS_A: [(f32, f32); 7] =
    [(-31.3, -0.5), (-30.5, -11.0), (-29.0, 7.0), (-15.0, 3.0), (-13.0, -5.0), (-17.0, -8.0), (-22.0, 1.0)];
pub const PUNT_AT: f64 = 1.6;
pub const PUNT_FROM: (f32, f32) = (-2.5, -0.5);
pub const PUNT_SPOT: (f32, f32) = (-34.0, 3.0);
pub const PUNT_FLOAT: f64 = 0.6;
pub const DISC_REST: f64 = 0.03;
pub const DISC_SLIDE: f64 = 2.2;
pub const PICK_REACH: f64 = 0.7;
pub const PICK_SHARE: f64 = 0.45;
pub const WALK_SHARE: f64 = 0.3;
pub const ZONE_JOG: f64 = 0.75;
pub const WALK_NEAR: f64 = 1.0;
pub const WALK_MAX: f64 = 9.0;
pub const SNAP: f64 = 1.5;
pub const HUCK_AT: f64 = 4.0;
pub const PASS_AT: f64 = 9.9;
pub const FINAL_AT: f64 = 16.1;
pub const THROW_LATE: f64 = 3.0;
pub const LAYOUT_NEAR: f64 = 2.4;
pub const LAYOUT_LOW: f64 = 1.1;
pub const HANDS: f64 = 1.3;
pub const FLOAT_LATE: f64 = 0.5;
pub const TURN_BACK: f64 = 0.6;
pub const TURN_JOG: f64 = 0.4;
pub const CHASE_AFTER: f64 = 0.7;
pub const MARK_CLEAR: f64 = 5.0;
pub const CHASE_TRAIL: f64 = 1.5;
pub const CELEBRATE: f64 = 9.0;
pub const PILE_DIVERS: i64 = 2;
pub const DIVE_FROM: f64 = 1.0;
pub const DIVE_LIFT: [f64; 2] = [0.22, 0.42];
pub const KNEEL_R: f64 = 0.9;
pub const DOWN_AFTER: [f64; 2] = [0.5, 2.4];
pub const DOWN_SHARE: f64 = 0.6;
pub const BENCH_X: [f64; 2] = [14.0, 30.0];
pub const BENCH_GO: [f64; 2] = [0.2, 0.9];
pub const BENCH_BACK: f64 = 4.5;
pub const BENCH_KNEEL: i64 = 3;
pub const LEAN_R: f64 = 1.75;
pub const BENCH_JUMP: i64 = 2;
pub const JUMP_R: f64 = 2.6;
pub const ROOM: f64 = 0.8;

#[derive(Clone)]
pub struct Run {
    pub from: f64,
    pub p: PId,
    pub spot: Vec3,
    pub share: f64,
}

#[derive(Clone)]
pub struct Throw {
    pub at: f64,
    pub thrower: &'static str,
    pub receiver: &'static str,
    pub kind: &'static str,
    pub opts: Dict,
    pub spot: Vec3,
}

fn inf3() -> Vec3 {
    Vec3::f32(f32::INFINITY, f32::INFINITY, f32::INFINITY)
}

fn cheer(p: &mut PlayerState, clip: &str, face: Vec3) {
    p.cheer = clip.to_string();
    p.cheer_n += 1;
    p.cheer_face = face;
}

fn role_ix(role: &str) -> usize {
    ROLES.iter().position(|r| *r == role).unwrap()
}

pub struct IntroPlay {
    pub t: f64,
    pub frozen: bool,
    pub done: bool,
    pub failed: String,
    pub after: f64,
    pub d: i64,
    pub who: [PId; 7],
    pub stage: String,
    pub pre: f64,
    pub punter: PId,
    pub deep_c: PId,
    pub walk_to: IndexMap<PId, Vec3>,
    pub walked: f64,
    pub human_was: i64,
    pub throws_before: i64,
    pub runs: Vec<Run>,
    pub throws: Vec<Throw>,
    pub pass_to: Option<PId>,
    pub pass_spot: Vec3,
    pub laid_out: f64,
    pub huck_at: f64,
    pub off_balance: Option<PId>,
    pub chase: IndexMap<PId, PId>,
    pub dir_was: Vec<i64>,
    pub piled: Vec<PId>,
    pub pile_next: f64,
    pub pile_at: Vec3,
    pub divers: i64,
    pub down_at: IndexMap<PId, f64>,
    pub bench: Vec<PlayerState>,
    pub bench_go: Vec<f64>,
    pub bench_spot: IndexMap<usize, Vec3>,
    pub bench_kneel: i64,
    pub bench_kind: IndexMap<usize, &'static str>,
    pub bench_placed: i64,
}

impl Default for IntroPlay {
    fn default() -> Self {
        Self::new()
    }
}

impl IntroPlay {
    pub fn new() -> IntroPlay {
        IntroPlay {
            t: 0.0,
            frozen: false,
            done: false,
            failed: String::new(),
            after: 0.0,
            d: 1,
            who: [0; 7],
            stage: "punt".into(),
            pre: 0.0,
            punter: 0,
            deep_c: 0,
            walk_to: IndexMap::new(),
            walked: 0.0,
            human_was: 0,
            throws_before: 0,
            runs: Vec::new(),
            throws: Vec::new(),
            pass_to: None,
            pass_spot: Vec3::ZERO,
            laid_out: -1.0,
            huck_at: -1.0,
            off_balance: None,
            chase: IndexMap::new(),
            dir_was: Vec::new(),
            piled: Vec::new(),
            pile_next: 0.0,
            pile_at: Vec3::ZERO,
            divers: 0,
            down_at: IndexMap::new(),
            bench: Vec::new(),
            bench_go: Vec::new(),
            bench_spot: IndexMap::new(),
            bench_kneel: 0,
            bench_kind: IndexMap::new(),
            bench_placed: 0,
        }
    }

    fn who(&self, role: &str) -> PId {
        self.who[role_ix(role)]
    }

    pub fn a(&self, a: f64, r: f64) -> Vec3 {
        let d = self.d as f64;
        Vec3::new(d * a, 0.0, d * r)
    }

    fn spot_a(&self, i: usize) -> Vec3 {
        self.a(SPOTS_A[i].0 as f64, SPOTS_A[i].1 as f64)
    }

    pub fn setup(&mut self, sim: &mut Match) {
        sim.scripted = true;
        sim.calls_on = false;
        sim.huddles = false;
        sim.score = vec![13, 13];
        sim.set_wind(0.0, 0.0);
        sim.gust = 0.0;
        self.dir_was = vec![sim.dir[0], sim.dir[1]];
        self.human_was = sim.human_team;
        sim.dir[0] = -1;
        sim.dir[1] = 1;
        sim.defence = vec!["person".to_string(), "zone".to_string()];
        sim.start_point(1);
        self.d = sim.dir[0];
        let o = sim.teams[0].clone();
        for i in 0..PLAYERS as usize {
            self.who[i] = o[i];
        }
        let mut punter: Option<PId> = None;
        let mut deep_c: Option<PId> = None;
        for q in sim.teams[1].clone() {
            if sim.pl[q].zone_role == "deep" && punter.is_none() {
                punter = Some(q);
            } else if sim.pl[q].zone_role == "cup" && deep_c.is_none() {
                deep_c = Some(q);
            }
        }
        self.punter = punter.unwrap();
        self.deep_c = deep_c.unwrap();
        self.punt_setup(sim);
        self.bench = Vec::new();
        let nums = sim.bench_numbers(0);
        let mut br = GdRng::with_seed(21);
        for i in 0..nums.len() {
            let mut b = PlayerState::new(0, 100 + i as i64, nums.at(i as i64).i());
            let along = lerpf(BENCH_X[0], BENCH_X[1], i as f64 / maxf(1.0, nums.len() as f64 - 1.0)) + br.randf_range(-0.6, 0.6);
            b.pos = Vec3::new(self.d as f64 * along, 0.0, -(field::HALF_W + BENCH_BACK + br.randf_range(-1.2, 0.4)));
            b.goal = b.pos;
            self.bench.push(b);
            self.bench_go.push(br.randf_range(BENCH_GO[0], BENCH_GO[1]));
        }
    }

    fn punt_setup(&mut self, sim: &mut Match) {
        self.stage = "punt".into();
        sim.offence = 1;
        sim.human_team = 1;
        let wspot: [(&str, Vec3); 7] = [
            ("thrower", self.a(-32.0, 1.6)), ("dump", self.a(-26.5, -9.0)), ("swing", self.a(-25.0, 7.0)),
            ("layout", self.a(-14.0, 4.0)), ("cutter", self.a(-3.8, -0.8)), ("scorer", self.a(-17.0, -7.0)),
            ("arriving", self.a(-21.0, 1.0)),
        ];
        for r in ROLES {
            let at = wspot.iter().find(|(k, _)| *k == r).unwrap().1;
            self.place(sim, self.who(r), at);
        }
        self.place(sim, self.punter, self.a(PUNT_FROM.0 as f64, PUNT_FROM.1 as f64));
        self.place(sim, self.deep_c, self.a(-31.0, 2.5));
        let guarded = ["dump", "swing", "layout", "scorer", "arriving"];
        let mut k = 0;
        for q in sim.teams[1].clone() {
            if q == self.punter || q == self.deep_c {
                continue;
            }
            let base = wspot.iter().find(|(n, _)| *n == guarded[k]).unwrap().1;
            self.place(sim, q, base + self.a(1.5, 0.6));
            k += 1;
        }
        sim.disc = State::new(sim.pl[self.punter].pos + Vec3::new(0.0, 1.0, 0.0), Vec3::ZERO, Vec3::UP);
        sim.is_pull = false;
        sim.set_phase(Phase::HOLD);
        sim.take_(Some(self.punter));
        sim.human = None;
        let mut all: Vec<PId> = sim.teams[0].clone();
        all.extend(sim.teams[1].iter().cloned());
        sim.cannot_catch = Arr::from_vec(all.iter().map(|p| Var::P(*p)).collect());
        self.runs = Vec::new();
        for &p in all.iter() {
            if p != self.punter {
                self.runs.push(Run { from: 0.0, p, spot: sim.pl[p].pos, share: 0.5 });
            }
        }
        let c1 = self.a(-34.6, 3.6);
        let c2 = self.a(-34.4, 2.6);
        self.runs.push(Run { from: 0.5, p: self.deep_c, spot: c1, share: 0.6 });
        self.runs.push(Run { from: 0.5, p: self.who("thrower"), spot: c2, share: 0.6 });
    }

    fn walk_setup(&mut self, sim: &mut Match) {
        self.stage = "walk".into();
        self.walked = 0.0;
        sim.disc.pos.y = DISC_REST as f32;
        sim.disc.vel.y = 0.0;
        self.runs = Vec::new();
        for i in 0..ROLES.len() {
            let at = self.spot_a(i);
            self.walk_to.insert(self.who[i], at);
        }
        self.zone_targets(sim);
    }

    fn zone_targets(&mut self, sim: &mut Match) {
        let at = self.spot_a(0);
        for q in sim.teams[1].clone() {
            let s = sim.zone_spot(Some(q), at, self.d);
            self.walk_to.insert(q, s);
        }
    }

    fn walk(&mut self, sim: &mut Match, dt: f64) {
        self.walked += dt;
        let th = self.who("thrower");
        if sim.holder.is_none() {
            let hv = Vec3::new(sim.disc.vel.x as f64, 0.0, sim.disc.vel.z as f64) * f64::exp(-DISC_SLIDE * dt);
            sim.disc.vel = hv;
            sim.disc.pos += hv * dt;
            sim.disc.pos.y = DISC_REST as f32;
            let lie = Vec3::new(sim.disc.pos.x as f64, 0.0, sim.disc.pos.z as f64);
            let tp = sim.pl[th].pos;
            if hv.length() < 0.6 && Vec2::new(lie.x as f64 - tp.x as f64, lie.z as f64 - tp.z as f64).length() < PICK_REACH {
                sim.offence = 0;
                sim.human_team = self.human_was;
                sim.take_(Some(th));
                sim.set_phase(Phase::HOLD);
                sim.human = None;
                self.zone_targets(sim);
            } else {
                self.walk_step(sim, th, lie, PICK_SHARE);
            }
        }
        if sim.holder == Some(th) {
            sim.disc.pos = sim.pl[th].pos + Vec3::new(0.0, 1.0, 0.0);
            let to = *self.walk_to.get(&th).unwrap();
            self.walk_step(sim, th, to, WALK_SHARE);
        }
        let mut set = sim.holder == Some(th);
        let mut all: Vec<PId> = sim.teams[0].clone();
        all.extend(sim.teams[1].iter().cloned());
        for &p in all.iter() {
            if p != th {
                let at = self.walk_to.get(&p).cloned().unwrap_or(sim.pl[p].pos);
                let share = if sim.pl[p].team == 0 { WALK_SHARE } else { ZONE_JOG };
                self.walk_step(sim, p, at, share);
            }
            let at = self.walk_to.get(&p).cloned().unwrap_or(sim.pl[p].pos);
            if at.distance_to(sim.pl[p].pos) > WALK_NEAR {
                set = false;
            }
        }
        for &p in all.iter() {
            sim.pl[p].move_(dt);
        }
        if set || (sim.holder == Some(th) && self.walked > WALK_MAX) {
            self.play_setup(sim);
        }
    }

    fn walk_step(&self, sim: &mut Match, p: PId, at: Vec3, share: f64) {
        let q = &mut sim.pl[p];
        let to = Vec3::new(at.x as f64 - q.pos.x as f64, 0.0, at.z as f64 - q.pos.z as f64);
        q.goal = at;
        q.steer = if to.length() > 0.35 { to.normalized() * minf(share, to.length() * 0.3) } else { Vec3::ZERO };
    }

    fn place(&self, sim: &mut Match, p: PId, at: Vec3) {
        let q = &mut sim.pl[p];
        q.pos = at;
        q.goal = at;
        q.vel = Vec3::ZERO;
        q.steer = Vec3::ZERO;
        q.role = "stack".into();
        q.energy = 1.0;
    }

    fn play_setup(&mut self, sim: &mut Match) {
        self.stage = "play".into();
        self.t = 0.0;
        sim.offence = 0;
        sim.human_team = self.human_was;
        sim.cannot_catch = Arr::new();
        let o = sim.teams[0].clone();
        for i in 0..PLAYERS as usize {
            let p = o[i];
            let at = self.spot_a(i);
            if sim.pl[p].pos.distance_to(at) < SNAP {
                sim.pl[p].pos = at;
            }
            let q = &mut sim.pl[p];
            q.goal = q.pos;
            q.vel = Vec3::ZERO;
            q.steer = Vec3::ZERO;
            q.role = "stack".into();
            q.energy = 1.0;
            q.throw_k = maxf(q.throw_k, 1.0);
        }
        let th = self.who("thrower");
        if sim.holder != Some(th) {
            sim.take_(Some(th));
        }
        sim.disc.pos = sim.pl[th].pos + Vec3::new(0.0, 1.0, 0.0);
        sim.disc.vel = Vec3::ZERO;
        sim.is_pull = false;
        sim.set_phase(Phase::HOLD);
        sim.human = None;
        sim.defence_roles_(1);
        for q in sim.teams[1].clone() {
            let thpos = sim.pl[th].pos;
            let at = sim.zone_spot(Some(q), thpos, self.d);
            if sim.pl[q].pos.distance_to(at) < SNAP {
                sim.pl[q].pos = at;
            }
            let p = &mut sim.pl[q];
            p.goal = p.pos;
            p.vel = Vec3::ZERO;
            p.steer = Vec3::ZERO;
            p.energy = 1.0;
        }
        self.catchers(sim, &[]);
        self.throws_before = sim.stats.at("throws").i();
        self.runs = Vec::new();
        for i in 0..ROLES.len() {
            let at = self.spot_a(i);
            self.runs.push(Run { from: 0.0, p: self.who[i], spot: at, share: 0.5 });
        }
        let plan: [(f64, &str, Vec3, f64); 11] = [
            (3.4, "layout", self.a(-6.0, 13.5), 1.0),
            (4.4, "cutter", self.a(5.0, 7.0), 0.95),
            (7.4, "cutter", self.a(-1.5, 11.5), 0.8),
            (9.3, "cutter", self.a(-3.0, 12.0), 0.6),
            (9.8, "cutter", self.a(16.0, 10.5), 1.0),
            (4.6, "scorer", self.a(33.5, -6.2), 0.92),
            (5.0, "arriving", self.a(31.0, -3.0), 0.8),
            (4.7, "swing", self.a(-8.0, 4.0), 0.75),
            (9.0, "swing", self.a(8.0, -2.0), 0.8),
            (4.6, "thrower", self.a(-20.0, -4.0), 0.5),
            (4.8, "dump", self.a(-16.0, -10.0), 0.55),
        ];
        for r in plan.iter() {
            self.runs.push(Run { from: r.0, p: self.who(r.1), spot: r.2, share: r.3 });
        }
        let end_spot = self.a(field::GOAL_LINE + 1.5, -field::HALF_W + 2.0 * field::HALF_W / 3.0);
        self.throws = vec![
            Throw {
                at: HUCK_AT, thrower: "thrower", receiver: "layout", kind: "forehand",
                opts: dict! {"io" => true, "hook" => 0.6}, spot: self.a(-4.5, 14.0),
            },
            Throw {
                at: PASS_AT, thrower: "layout", receiver: "cutter", kind: "backhand", opts: dict! {"floaty" => 0.6},
                spot: self.a(10.5, 11.0),
            },
            Throw {
                at: FINAL_AT, thrower: "cutter", receiver: "scorer", kind: "forehand",
                opts: dict! {"floaty" => 0.45, "space" => false}, spot: end_spot,
            },
        ];
    }

    pub fn sim_steps(&self) -> bool {
        !self.frozen && self.stage != "walk"
    }

    pub fn lead(&self) -> f64 {
        if self.stage == "play" { self.d as f64 } else { -(self.d as f64) }
    }

    pub fn restore(&mut self, sim: &mut Match) {
        if self.dir_was.len() == 2 {
            sim.dir[0] = self.dir_was[0];
            sim.dir[1] = self.dir_was[1];
        }
        sim.human_team = self.human_was;
    }

    pub fn tick(&mut self, sim: &mut Match, dt: f64) {
        if self.done {
            return;
        }
        self.pre += dt;
        if self.stage == "punt" {
            self.punt_tick(sim);
            return;
        }
        if self.stage == "walk" {
            self.walk(sim, dt);
            return;
        }
        self.t += dt;
        if self.frozen {
            self.celebrate(sim, dt);
            return;
        }
        let d = self.d as f64;
        if sim.phase == Phase::GOAL {
            self.frozen = true;
            self.after = 0.0;
            let sc = sim.holder.unwrap();
            let mut way = Vec3::new(sim.pl[sc].vel.x as f64, 0.0, sim.pl[sc].vel.z as f64);
            way = if way.length() > 0.5 { way.normalized() } else { Vec3::new(d, 0.0, 0.0) };
            self.pile_at = sim.pl[sc].pos + way * 0.5;
            let face = sim.pl[sc].pos + way;
            cheer(&mut sim.pl[sc], "drop_down", face);
            self.pile_next = 0.9;
            let mut r = GdRng::with_seed(14);
            for q in sim.teams[1].clone() {
                sim.pl[q].steer = Vec3::ZERO;
                if r.randf() < DOWN_SHARE {
                    self.down_at.insert(q, r.randf_range(DOWN_AFTER[0], DOWN_AFTER[1]));
                }
            }
            return;
        }
        if sim.phase == Phase::PICKUP || sim.phase == Phase::DEAD || sim.phase == Phase::OVER || sim.offence != 0 {
            self.failed = format!("the disc went down at {:.1} s", self.t);
            self.done = true;
            return;
        }
        self.steer(sim);
        self.defend(sim);
        let huck_up = sim.phase == Phase::FLIGHT && sim.stats.at("throws").i() == self.throws_before + 1;
        if huck_up {
            if self.huck_at < 0.0 {
                self.huck_at = self.t;
            }
            let lp = self.who("layout");
            let cp = self.catch_point(sim);
            sim.pl[lp].steer = self.toward(sim, lp, cp, 1.0);
            let flat = Vec2::new(sim.disc.pos.x as f64 - sim.pl[lp].pos.x as f64, sim.disc.pos.z as f64 - sim.pl[lp].pos.z as f64).length();
            if sim.disc.time > 1.0 && sim.disc.vel.y < 0.0 && (sim.disc.pos.y as f64) < LAYOUT_LOW && flat < LAYOUT_NEAR {
                self.layout(sim, lp);
            }
        } else if sim.phase == Phase::FLIGHT && self.pass_to.is_some() {
            let pass_to = self.pass_to.unwrap();
            if pass_to == self.who("scorer") {
                if !field::in_attacking_endzone(sim.pl[pass_to].pos, self.d) {
                    self.catchers(sim, &[]);
                } else {
                    self.catchers(sim, &[pass_to]);
                }
            }
            if pass_to == self.who("cutter") {
                let ft = sim.release.as_ref().unwrap().borrow().flight_time;
                let late = sim.disc.time >= ft - FLOAT_LATE;
                if late {
                    self.catchers(sim, &[pass_to]);
                } else {
                    self.catchers(sim, &[]);
                }
                let arr = sim.release.as_ref().unwrap().borrow().arrival;
                self.take_it(sim, pass_to, Vec3::new(arr.x as f64, 0.0, arr.z as f64), late);
            } else {
                let rp = self.reach_point(sim, pass_to);
                self.take_it(sim, pass_to, rp, true);
            }
        }
        if !self.throws.is_empty() && sim.phase == Phase::HOLD && sim.windup_left <= 0.0 {
            let th = self.throws[0].clone();
            if self.t >= th.at && sim.holder == Some(self.who(th.thrower)) {
                let rc = self.who(th.receiver);
                let opts = th.opts.duplicate(false);
                opts.set("to", Some(rc));
                if !opts.has("space") {
                    opts.set("space", true);
                }
                let spot = th.spot;
                if sim.user_throw_opts(spot, th.kind, opts) {
                    self.throws.remove(0);
                    self.pass_to = if th.receiver == "layout" { None } else { Some(rc) };
                    self.pass_spot = spot;
                    if th.receiver == "layout" {
                        self.catchers(sim, &[]);
                    } else {
                        self.catchers(sim, &[rc]);
                    }
                    self.stop(sim, Some(rc));
                    self.stop(sim, Some(self.who(th.thrower)));
                }
            } else if self.t >= th.at + THROW_LATE {
                self.failed = format!("no throw for {} at {:.1} s", th.thrower, self.t);
                self.done = true;
            }
        }
    }

    fn punt_tick(&mut self, sim: &mut Match) {
        self.steer(sim);
        if sim.phase == Phase::HOLD && sim.holder == Some(self.punter) && self.pre >= PUNT_AT && sim.windup_left <= 0.0 {
            let spot = self.a(PUNT_SPOT.0 as f64, PUNT_SPOT.1 as f64);
            if sim.user_throw_opts(spot, "backhand", dict! {"to" => Some(self.deep_c), "space" => true, "floaty" => PUNT_FLOAT}) {
                self.zone_targets(sim);
                let mut back: IndexMap<PId, Vec3> = IndexMap::new();
                for i in 0..ROLES.len() {
                    back.insert(self.who[i], self.spot_a(i));
                }
                let keep = [self.deep_c, self.who("thrower")];
                self.runs.retain(|r| keep.contains(&r.p));
                for q in sim.teams[1].clone() {
                    if q != self.deep_c {
                        let s = *self.walk_to.get(&q).unwrap();
                        self.runs.push(Run { from: self.pre + 0.4, p: q, spot: s, share: ZONE_JOG });
                    }
                }
                for p in sim.teams[0].clone() {
                    if p != self.who("thrower") {
                        self.runs.push(Run { from: self.pre + 0.6, p, spot: back[&p], share: WALK_SHARE });
                    }
                }
            }
        } else if sim.phase == Phase::FLIGHT {
            if sim.disc.time > 1.0 && sim.disc.pos.y as f64 + sim.disc.vel.y as f64 * DT * 2.0 < DISC_REST {
                self.walk_setup(sim);
            }
        } else if sim.phase != Phase::HOLD {
            self.failed = format!("the punt went wrong at {:.1} s", self.pre);
            self.done = true;
        } else if self.pre > PUNT_AT + THROW_LATE {
            self.failed = format!("no punt at {:.1} s", self.pre);
            self.done = true;
        }
    }

    fn layout(&mut self, sim: &mut Match, p: PId) {
        self.laid_out = self.t;
        sim.layouts += 1;
        sim.layout_by = Some(p);
        sim.layout_aim = Vec3::new(sim.disc.pos.x as f64, 0.0, sim.disc.pos.z as f64);
        sim.layout_aim_n = sim.layouts;
        self.stop(sim, Some(p));
        let to = Vec3::new(sim.disc.pos.x as f64 - sim.pl[p].pos.x as f64, 0.0, sim.disc.pos.z as f64 - sim.pl[p].pos.z as f64);
        sim.pl[p].vel = if to.length() > 0.05 { to.normalized() * 2.0 } else { sim.pl[p].vel * 0.3 };
        sim.caught_(Some(p), "");
        if let Some(ob) = self.off_balance {
            sim.pl[ob].steer = Vec3::ZERO;
            sim.pl[ob].vel *= 0.25;
        }
        let n = sim.pl[p].number;
        sim.say(&format!("Layout! #{} has it", n));
    }

    fn defend(&mut self, sim: &mut Match) {
        if self.huck_at < 0.0 || self.t < self.huck_at + TURN_BACK {
            return;
        }
        let d = self.d as f64;
        let def: Vec<PId> = sim.teams[1].clone();
        if self.laid_out < 0.0 || self.t < self.laid_out + CHASE_AFTER {
            if self.off_balance.is_none() {
                let mut best: Option<PId> = None;
                for &q in def.iter() {
                    let cp = self.catch_point(sim);
                    if best.is_none() || sim.pl[q].pos.distance_to(cp) < sim.pl[best.unwrap()].pos.distance_to(cp) {
                        best = Some(q);
                    }
                }
                self.off_balance = best;
            }
            for &q in def.iter() {
                if Some(q) == self.off_balance && self.laid_out < 0.0 {
                    let cp = self.catch_point(sim);
                    sim.pl[q].steer = self.toward(sim, q, cp, 0.95);
                } else if Some(q) == self.off_balance {
                    sim.pl[q].steer = Vec3::ZERO;
                    sim.pl[q].goal = sim.pl[q].pos;
                } else {
                    sim.pl[q].steer = Vec3::new(-d, 0.0, 0.0) * TURN_JOG;
                }
            }
            return;
        }
        let busy = self.with_disc(sim);
        if self.chase.is_empty() {
            let mut free: Vec<PId> = sim.teams[0].iter().cloned().filter(|a| Some(*a) != busy).collect();
            for &q in def.iter() {
                if free.is_empty() {
                    free = sim.teams[0].iter().cloned().filter(|a| Some(*a) != busy).collect();
                }
                let mut best: Option<PId> = None;
                for &a in free.iter() {
                    if best.is_none() || sim.pl[q].pos.distance_to(sim.pl[a].pos) < sim.pl[q].pos.distance_to(sim.pl[best.unwrap()].pos) {
                        best = Some(a);
                    }
                }
                if let Some(ix) = free.iter().position(|a| Some(*a) == best) {
                    free.remove(ix);
                }
                self.chase.insert(q, best.unwrap());
            }
        }
        for &q in def.iter() {
            if busy.is_some() && self.chase[&q] == busy.unwrap() {
                let nd = self.deeper(sim, q, busy.unwrap());
                self.chase.insert(q, nd);
            }
            let a = self.chase[&q];
            let av = Vec3::new(sim.pl[a].vel.x as f64, 0.0, sim.pl[a].vel.z as f64);
            let mut aim = sim.pl[a].pos - (if av.length() > 1.0 { av.normalized() * CHASE_TRAIL } else { Vec3::new(d * CHASE_TRAIL, 0.0, 0.0) });
            let qp = sim.pl[q].pos;
            let mut to = Vec3::new(aim.x as f64 - qp.x as f64, 0.0, aim.z as f64 - qp.z as f64);
            if let Some(b) = busy {
                let bp = sim.pl[b].pos;
                let off = Vec3::new(aim.x as f64 - bp.x as f64, 0.0, aim.z as f64 - bp.z as f64);
                if off.length() < MARK_CLEAR {
                    aim = bp + (if off.length() > 0.1 { off.normalized() } else { Vec3::new(d, 0.0, 0.0) }) * MARK_CLEAR;
                    to = Vec3::new(aim.x as f64 - qp.x as f64, 0.0, aim.z as f64 - qp.z as f64);
                }
            }
            sim.pl[q].steer = to.normalized() * clampf(to.length() / 3.0, 0.12, 1.0);
        }
    }

    fn with_disc(&self, sim: &Match) -> Option<PId> {
        if sim.holder.is_some() {
            return sim.holder;
        }
        if sim.phase == Phase::FLIGHT { sim.thrower } else { None }
    }

    fn deeper(&self, sim: &Match, q: PId, busy: PId) -> PId {
        let mut best: Option<PId> = None;
        let mut any: Option<PId> = None;
        for &a in sim.teams[0].iter() {
            if a == busy {
                continue;
            }
            if any.is_none() || sim.pl[q].pos.distance_to(sim.pl[a].pos) < sim.pl[q].pos.distance_to(sim.pl[any.unwrap()].pos) {
                any = Some(a);
            }
            if (sim.pl[a].pos.x as f64 - sim.pl[busy].pos.x as f64) * self.d as f64 > 0.0
                && (best.is_none() || sim.pl[q].pos.distance_to(sim.pl[a].pos) < sim.pl[q].pos.distance_to(sim.pl[best.unwrap()].pos))
            {
                best = Some(a);
            }
        }
        if best.is_some() { best.unwrap() } else { any.unwrap() }
    }

    fn take_it(&mut self, sim: &mut Match, p: PId, at: Vec3, now: bool) {
        sim.pl[p].steer = self.toward(sim, p, at, 1.0);
        let dp = sim.disc.pos;
        let pp = sim.pl[p].pos;
        if now
            && sim.disc.time > CATCH_FROM
            && (dp.y as f64) < 2.4
            && dp.y as f64 > 0.3
            && (p != self.who("scorer") || (field::in_attacking_endzone(dp, self.d) && field::in_attacking_endzone(pp, self.d)))
            && Vec2::new(dp.x as f64 - pp.x as f64, dp.z as f64 - pp.z as f64).length() < HANDS
        {
            sim.pl[p].steer = Vec3::ZERO;
            sim.caught_(Some(p), "");
        }
    }

    fn catchers(&self, sim: &mut Match, ok: &[PId]) {
        let v: Vec<Var> = sim.teams[0].iter().filter(|p| !ok.contains(p)).map(|p| Var::P(*p)).collect();
        sim.cannot_catch = Arr::from_vec(v);
    }

    fn reach_point(&self, sim: &Match, p: PId) -> Vec3 {
        let mut best = self.pass_spot;
        let mut best_d = 1e9;
        let rel = sim.release.as_ref().unwrap().borrow();
        for e in rel.path.iter() {
            let q = e.1;
            if e.0 < sim.disc.time || (q.y as f64) < 0.5 || q.y as f64 > 2.3 {
                continue;
            }
            if p == self.who("scorer") && !field::in_attacking_endzone(q, self.d) {
                continue;
            }
            let dd = Vec2::new(q.x as f64 - sim.pl[p].pos.x as f64, q.z as f64 - sim.pl[p].pos.z as f64).length();
            if dd < best_d {
                best_d = dd;
                best = Vec3::new(q.x as f64, 0.0, q.z as f64);
            }
        }
        best
    }

    fn catch_point(&self, sim: &Match) -> Vec3 {
        let rel = match sim.release.as_ref() {
            None => return Vec3::new(sim.disc.pos.x as f64, 0.0, sim.disc.pos.z as f64),
            Some(r) => r.borrow(),
        };
        let last = rel.arrival;
        for e in rel.path.iter() {
            let q = e.1;
            if e.0 > sim.disc.time && (q.y as f64) < LAYOUT_LOW && e.0 > 1.0 {
                return Vec3::new(q.x as f64, 0.0, q.z as f64);
            }
        }
        Vec3::new(last.x as f64, 0.0, last.z as f64)
    }

    fn toward(&self, sim: &Match, p: PId, at: Vec3, share: f64) -> Vec3 {
        let pp = sim.pl[p].pos;
        let to = Vec3::new(at.x as f64 - pp.x as f64, 0.0, at.z as f64 - pp.z as f64);
        to.normalized() * (if to.length() > 0.8 { share } else { 0.12 })
    }

    fn steer(&mut self, sim: &mut Match) {
        let huck_up = self.stage == "play" && sim.phase == Phase::FLIGHT && sim.stats.at("throws").i() == self.throws_before + 1;
        let now = if self.stage == "play" { self.t } else { self.pre };
        let mut ps: Vec<PId> = sim.teams[0].clone();
        if self.stage == "punt" {
            ps.extend(sim.teams[1].iter().cloned());
        }
        for p in ps {
            if Some(p) == sim.holder || Some(p) == self.pass_to || (huck_up && p == self.who("layout")) {
                continue;
            }
            let mut run: Option<&Run> = None;
            for r in self.runs.iter() {
                if now >= r.from && r.p == p && (run.is_none() || r.from > run.unwrap().from) {
                    run = Some(r);
                }
            }
            let run = match run {
                Some(r) => r,
                None => continue,
            };
            let mut to = run.spot - sim.pl[p].pos;
            to.y = 0.0;
            sim.pl[p].steer = to.normalized() * (if to.length() < 0.8 { 0.12 } else { run.share });
        }
    }

    fn stop(&mut self, sim: &mut Match, p: Option<PId>) {
        let p = match p {
            None => return,
            Some(p) => p,
        };
        sim.pl[p].steer = Vec3::ZERO;
        let t = self.t;
        self.runs.retain(|r| r.p != p || r.from > t);
    }

    pub fn celebrate(&mut self, sim: &mut Match, dt: f64) {
        self.after += dt;
        let d = self.d as f64;
        let sc = sim.holder.unwrap();
        for p in sim.teams[0].clone() {
            sim.pl[p].steer = Vec3::ZERO;
            if p == sc || self.piled.contains(&p) {
                sim.pl[p].goal = sim.pl[p].pos;
                sim.pl[p].vel = Vec3::ZERO;
            } else {
                let pp = sim.pl[p].pos;
                let from = Vec3::new(pp.x as f64 - self.pile_at.x as f64, 0.0, pp.z as f64 - self.pile_at.z as f64);
                let dist = from.length();
                let mut out = if dist > 0.05 { from / dist } else { Vec3::new(-d, 0.0, 0.0) };
                if self.divers < PILE_DIVERS && self.pile_next <= 0.0 && dist < DIVE_FROM {
                    self.piled.push(p);
                    sim.pl[p].lift = DIVE_LIFT[self.divers as usize];
                    self.divers += 1;
                    cheer(&mut sim.pl[p], "pile_dive", self.pile_at);
                    self.pile_next = 0.35;
                } else if self.divers >= PILE_DIVERS
                    && dist < KNEEL_R + 0.6
                    && (sim.pl[p].pos.distance_to(sim.pl[p].goal) < 0.8 || sim.pl[p].vel.length() < 1.0)
                {
                    self.piled.push(p);
                    cheer(&mut sim.pl[p], "pile_kneel", self.pile_at);
                } else {
                    if self.divers < PILE_DIVERS {
                        sim.pl[p].goal = self.pile_at + out * (if self.pile_next <= 0.0 { 0.0 } else { DIVE_FROM });
                    } else {
                        let mut spot = self.pile_at + out * KNEEL_R;
                        for _k in 0..8 {
                            let mut clear = true;
                            for &k in self.piled.iter() {
                                if sim.pl[k].lift == 0.0 && sim.pl[k].pos.distance_to(spot) < 0.85 {
                                    clear = false;
                                }
                            }
                            if clear {
                                break;
                            }
                            out = out.rotated(Vec3::UP, deg_to_rad(40.0));
                            spot = self.pile_at + out * KNEEL_R;
                        }
                        sim.pl[p].goal = spot;
                    }
                    sim.pl[p].sprint = true;
                }
            }
            sim.pl[p].move_(dt);
        }
        for q in sim.teams[1].clone() {
            sim.pl[q].steer = Vec3::ZERO;
            sim.pl[q].goal = sim.pl[q].pos;
            sim.pl[q].move_(dt);
            if let Some(&at) = self.down_at.get(&q) {
                if self.after >= at && sim.pl[q].cheer == "" {
                    let face = sim.pl[q].pos + Vec3::new(-d, 0.0, 0.0) + sim.pl[q].vel;
                    cheer(&mut sim.pl[q], "knees_head", face);
                }
            }
        }
        for bi in 0..self.bench.len() {
            self.bench_tick(sim, bi);
            self.bench[bi].move_(dt);
        }
        self.pile_next -= dt;
        if self.after >= CELEBRATE {
            self.done = true;
        }
    }

    fn bench_tick(&mut self, sim: &Match, bi: usize) {
        self.bench[bi].steer = Vec3::ZERO;
        if self.bench[bi].cheer != "" || self.after < self.bench_go[bi] {
            self.bench[bi].goal = self.bench[bi].pos;
            return;
        }
        if !self.bench_spot.contains_key(&bi) && self.bench[bi].pos.distance_to(self.pile_at) < JUMP_R + 4.0 {
            let bp = self.bench[bi].pos;
            let out = Vec3::new(bp.x as f64 - self.pile_at.x as f64, 0.0, bp.z as f64 - self.pile_at.z as f64).normalized();
            let mut kind = "lean";
            let mut spot = inf3();
            if self.bench_placed >= self.bench.len() as i64 - BENCH_JUMP {
                kind = "jump";
                spot = self.free_spot(sim, bi, out, JUMP_R);
            } else {
                if self.bench_kneel < BENCH_KNEEL {
                    spot = self.free_spot(sim, bi, out, KNEEL_R);
                    if spot != inf3() {
                        kind = "kneel";
                        self.bench_kneel += 1;
                    }
                }
                if spot == inf3() {
                    spot = self.free_spot(sim, bi, out, LEAN_R);
                }
            }
            if spot == inf3() {
                spot = self.pile_at + out * (LEAN_R + 0.8);
            }
            self.bench_spot.insert(bi, spot);
            self.bench_kind.insert(bi, kind);
            self.bench_placed += 1;
        }
        let goal = self.bench_spot.get(&bi).cloned().unwrap_or(self.pile_at);
        self.bench[bi].goal = goal;
        self.bench[bi].sprint = self.bench[bi].pos.distance_to(goal) > 2.5;
        if self.bench_spot.contains_key(&bi) && self.bench[bi].pos.distance_to(goal) < 0.4 {
            let clip = match self.bench_kind[&bi] {
                "kneel" => "pile_kneel",
                "lean" => "pile_lean",
                _ => "cheer_jump",
            };
            let pa = self.pile_at;
            cheer(&mut self.bench[bi], clip, pa);
            self.bench[bi].goal = self.bench[bi].pos;
            self.bench[bi].vel = Vec3::ZERO;
        }
    }

    fn free_spot(&self, sim: &Match, bi: usize, out: Vec3, r: f64) -> Vec3 {
        for k in 0..15i64 {
            let turn = deg_to_rad(24.0 * f64::ceil(k as f64 / 2.0) * (if k % 2 == 0 { 1.0 } else { -1.0 }));
            let spot = self.pile_at + out.rotated(Vec3::UP, turn) * r;
            let mut clear = true;
            for &q in sim.teams[0].iter() {
                if sim.pl[q].lift == 0.0 && sim.pl[q].pos.distance_to(spot) < ROOM {
                    clear = false;
                }
            }
            for (j, q) in self.bench.iter().enumerate() {
                if j != bi && q.lift == 0.0 && q.pos.distance_to(spot) < ROOM {
                    clear = false;
                }
            }
            for o in self.bench_spot.values() {
                if o.distance_to(spot) < ROOM {
                    clear = false;
                }
            }
            if clear {
                return spot;
            }
        }
        inf3()
    }

    pub fn caption(&self, sim: &Match) -> String {
        format!(
            "UNIVERSE POINT      {} {}  -  {} {}      GAME TO 14",
            sim.names[0].to_uppercase(), sim.score[0], sim.score[1], sim.names[1].to_uppercase()
        )
    }
}
