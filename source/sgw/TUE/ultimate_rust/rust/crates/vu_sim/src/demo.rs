// SPDX-License-Identifier: MPL-2.0

use crate::disc_flight::State;
use crate::match_::{Match, Phase};
use crate::var::{Arr, PId, Var};
use crate::{dict, field, throw_solver};
use indexmap::IndexMap;
use vu_gd::*;

pub const THROW_AT: f64 = 1.4;
pub const AFTER: f64 = 2.5;
pub const SLOW: f64 = 0.5;
pub const PASS_BY: f64 = 1.1;
pub const D_AT: [f64; 2] = [0.33, 0.72];

const PHASE_KEYS: [&str; 8] = ["LINE_UP", "PULL", "PICKUP", "HOLD", "FLIGHT", "GOAL", "OVER", "DEAD"];

pub struct DemoPlay {
    pub t: f64,
    pub done: bool,
    pub failed: String,
    pub thrower: PId,
    pub receiver: PId,
    pub defenders: Vec<PId>,
    pub spots: IndexMap<PId, Vec3>,
    pub nail: Vec3,
    pub d: i64,
    pub dir_was: Vec<i64>,
    pub human_was: i64,
    pub thrown: bool,
    pub caught_at: f64,
    pub lefty_was: bool,
    pub bows: [f64; 2],
    pub lefty: bool,
}

impl Default for DemoPlay {
    fn default() -> Self {
        Self::new()
    }
}

impl DemoPlay {
    pub fn new() -> DemoPlay {
        DemoPlay {
            t: 0.0,
            done: false,
            failed: String::new(),
            thrower: 0,
            receiver: 0,
            defenders: Vec::new(),
            spots: IndexMap::new(),
            nail: Vec3::ZERO,
            d: 1,
            dir_was: Vec::new(),
            human_was: 0,
            thrown: false,
            caught_at: -1.0,
            lefty_was: false,
            bows: [0.0, 0.0],
            lefty: false,
        }
    }

    pub fn setup(&mut self, sim: &mut Match) {
        sim.scripted = true;
        sim.calls_on = false;
        sim.huddles = false;
        sim.set_wind(0.0, 0.0);
        sim.gust = 0.0;
        self.dir_was = vec![sim.dir[0], sim.dir[1]];
        self.human_was = sim.human_team;
        sim.dir[0] = 1;
        sim.dir[1] = -1;
        sim.start_point(1);
        self.d = sim.dir[0];
        sim.offence = 0;
        sim.human_team = 0;
        self.thrower = sim.teams[0][0];
        self.receiver = sim.teams[0][1];
        self.lefty_was = sim.pl[self.thrower].lefty;
        sim.pl[self.thrower].lefty = self.lefty;
        self.defenders = vec![sim.teams[1][0], sim.teams[1][1]];
        for tm in 0..2usize {
            for p in sim.teams[tm].clone() {
                sim.pl[p].benched = p != self.thrower && p != self.receiver && !self.defenders.contains(&p);
            }
        }
        let d = self.d as f64;
        let g = field::goal_line_x(self.d);
        self.stand(sim, self.thrower, Vec3::new(g - d * 17.0, 0.0, -5.0));
        self.stand(sim, self.receiver, Vec3::new(g + d * 4.0, 0.0, 2.0));
        let face = (sim.pl[self.thrower].pos - sim.pl[self.receiver].pos).normalized();
        self.nail = sim.pl[self.receiver].pos + face * 0.4 + Vec3::new(0.0, throw_solver::CATCH_HEIGHT, 0.0);
        sim.disc = State::new(sim.pl[self.thrower].pos + Vec3::new(0.0, 1.0, 0.0), Vec3::ZERO, Vec3::UP);
        sim.is_pull = false;
        sim.set_phase(Phase::HOLD);
        sim.take_(Some(self.thrower));
        sim.human = None;
        self.place_defenders(sim);
        let others = Arr::new();
        for tm in 0..2usize {
            for p in sim.teams[tm].clone() {
                if p != self.receiver {
                    others.push(Var::P(p));
                }
            }
        }
        sim.cannot_catch = others;
    }

    fn place_defenders(&mut self, sim: &mut Match) {
        throw_solver::for_thrower(Some(&sim.pl[self.thrower]), false);
        throw_solver::set(|s| s.roll_over = 1.0);
        let r = throw_solver::solve(sim.pl[self.thrower].pos, self.nail, throw_solver::UDBH, false, false);
        throw_solver::set(|s| s.roll_over = 0.0);
        throw_solver::for_thrower(None, false);
        let tp = sim.pl[self.thrower].pos;
        let a = Vec3::new(tp.x as f64, 0.0, tp.z as f64);
        let b = Vec3::new(self.nail.x as f64, 0.0, self.nail.z as f64);
        let line = (b - a).normalized();
        let side = line.cross(Vec3::UP).normalized();
        let length = a.distance_to(b);
        for k in 0..2usize {
            let want = D_AT[k] * length;
            let mut off = 0.0;
            for e in r.borrow().path.iter() {
                let q = Vec3::new(e.1.x as f64, 0.0, e.1.z as f64) - a;
                if q.dot(line) >= want {
                    off = q.dot(side);
                    break;
                }
            }
            self.bows[k] = off;
            let lean = if absf(off) > PASS_BY {
                off - signf(off) * PASS_BY
            } else {
                -signf(off) * maxf(PASS_BY - absf(off), 0.0)
            };
            self.stand(sim, self.defenders[k], a + line * want + side * lean);
        }
    }

    fn stand(&mut self, sim: &mut Match, p: PId, at: Vec3) {
        let q = &mut sim.pl[p];
        q.pos = at;
        q.goal = at;
        q.vel = Vec3::ZERO;
        q.steer = Vec3::ZERO;
        q.role = "stack".into();
        q.energy = 1.0;
        self.spots.insert(p, at);
    }

    pub fn sim_steps(&self) -> bool {
        true
    }

    pub fn restore(&mut self, sim: &mut Match) {
        if self.dir_was.len() == 2 {
            sim.dir[0] = self.dir_was[0];
            sim.dir[1] = self.dir_was[1];
        }
        sim.human_team = self.human_was;
        sim.pl[self.thrower].lefty = self.lefty_was;
        for tm in 0..2usize {
            for p in sim.teams[tm].clone() {
                sim.pl[p].benched = false;
            }
        }
        sim.cannot_catch = Arr::new();
    }

    pub fn tick(&mut self, sim: &mut Match, dt: f64) {
        if self.done {
            return;
        }
        self.t += dt;
        let d = self.d as f64;
        for (&p, &spot) in self.spots.iter() {
            if Some(p) == sim.holder {
                continue;
            }
            let mut to = spot - sim.pl[p].pos;
            to.y = 0.0;
            sim.pl[p].steer = if to.length() > 0.05 {
                to.normalized() * (if to.length() > 0.3 { 0.4 } else { 0.12 })
            } else {
                Vec3::new(0.001 * d, 0.0, 0.0)
            };
        }
        if !self.thrown && self.t >= THROW_AT && sim.phase == Phase::HOLD && sim.windup_left <= 0.0 {
            if !sim.user_throw_opts(self.nail, throw_solver::UDBH, dict! {"roll" => 1.0}) {
                self.failed = "the throw was not made".into();
                self.done = true;
                return;
            }
            self.thrown = true;
        }
        if self.thrown && self.caught_at < 0.0 && sim.holder == Some(self.receiver) {
            self.caught_at = self.t;
        } else if self.thrown && self.caught_at < 0.0 && (sim.phase == Phase::DEAD || sim.phase == Phase::PICKUP) {
            self.failed = format!("it came down ({})", PHASE_KEYS[sim.phase as usize]);
            self.done = true;
        }
        if self.caught_at >= 0.0 && self.t - self.caught_at >= AFTER {
            self.done = true;
        }
        if self.t > THROW_AT + 12.0 {
            self.failed = "nothing came of it".into();
            self.done = true;
        }
    }

    pub fn caption(&self) -> String {
        if !self.thrown {
            return "The upside-down backhand: turned over, near vertical (half speed)".into();
        }
        if self.caught_at >= 0.0 {
            return "Caught: round one, rolled over, round the other".into();
        }
        "Out round the first, rolls over, back round the second".into()
    }
}
