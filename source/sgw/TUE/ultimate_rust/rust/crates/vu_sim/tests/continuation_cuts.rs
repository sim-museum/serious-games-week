// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_gd::Vec2;
use vu_sim::match_::consts::DT;
use vu_sim::match_::{Match, Phase};

fn after() -> f64 {
    std::env::var("CC_AFTER").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0)
}
fn lead() -> f64 {
    std::env::var("CC_LEAD").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0)
}
const SLOW: f64 = 2.5;
const FAST: f64 = 4.5;
const TURN: f64 = 60.0;
const TURN_T: f64 = 0.3;
const FLOW: f64 = 3.0;

#[derive(Default, Debug, Clone, Copy)]
struct Tally {
    throws: usize,
    catches: usize,
    with_cont: usize,
    cont_passes: usize,
    cont_caught: usize,
    points: i64,
    in_flight: usize,
    after_catch: usize,
    sim_cuts: i64,
    sim_gg: i64,
    to_sim_cont: usize,
}

impl Tally {
    fn add(&mut self, o: Tally) {
        self.throws += o.throws;
        self.catches += o.catches;
        self.with_cont += o.with_cont;
        self.cont_passes += o.cont_passes;
        self.cont_caught += o.cont_caught;
        self.points += o.points;
        self.in_flight += o.in_flight;
        self.after_catch += o.after_catch;
        self.sim_cuts += o.sim_cuts;
        self.sim_gg += o.sim_gg;
        self.to_sim_cont += o.to_sim_cont;
    }
    fn line(&self) -> String {
        let pct = |a: usize, n: usize| 100.0 * a as f64 / n.max(1) as f64;
        format!(
            "throws {:5} | completion {:5.1}% | completions followed by a continuation cut {:5.1}% ({} in flight, {} after the catch) | continuation passes {} ({:.2} per point, {:.1}% of passes, caught {:.1}%) | points {} | sim: cuts {} give-and-go {} passes to them {}",
            self.throws,
            pct(self.catches, self.throws),
            pct(self.with_cont, self.catches),
            self.in_flight,
            self.after_catch,
            self.cont_passes,
            self.cont_passes as f64 / self.points.max(1) as f64,
            pct(self.cont_passes, self.throws),
            pct(self.cont_caught, self.cont_passes),
            self.points,
            self.sim_cuts,
            self.sim_gg,
            self.to_sim_cont
        )
    }
}

struct Open {
    tc: f64,
    tr: f64,
    catcher: usize,
    thrower: usize,
    cutters: Vec<usize>,
    counted: bool,
}

fn run(seed: i64, pickup: bool, secs: f64, on: bool) -> Tally {
    let mut m = Match::new(seed, -1);
    m.async_ai = false;
    m.cont_cuts = on;
    if pickup {
        m.start_pickup(false);
    }
    let mut t = Tally::default();
    let n = m.pl.len();
    let mut cut_at: Vec<f64> = vec![-1e9; n];
    let mut slow_at: Vec<f64> = vec![0.0; n];
    let mut vel_hist: Vec<std::collections::VecDeque<Vec2>> = vec![Default::default(); n];
    let mut was = m.phase;
    let mut tr = -1.0;
    let mut thrower: Option<usize> = None;
    let mut open: Option<Open> = None;
    let score0 = m.score[0] + m.score[1];
    for _ in 0..(secs / DT) as usize {
        if m.phase == Phase::OVER {
            break;
        }
        let holder0 = m.holder;
        let off0 = m.offence;
        m.step(DT);
        let now = m.clock;
        for p in 0..n {
            let vv = Vec2::new(m.pl[p].vel.x as f64, m.pl[p].vel.z as f64);
            let v = vv.length();
            let back = &vel_hist[p];
            let old = back.front().copied().unwrap_or(vv);
            let turned = v >= SLOW && old.length() >= SLOW && vv.dot(old) / (v * old.length()) < TURN.to_radians().cos();
            if v < SLOW || turned {
                slow_at[p] = now;
                cut_at[p] = -1e9;
            } else if v >= FAST && cut_at[p] < slow_at[p] {
                cut_at[p] = slow_at[p];
            }
            vel_hist[p].push_back(vv);
            while vel_hist[p].len() as f64 > TURN_T / DT {
                vel_hist[p].pop_front();
            }
        }
        let ph = m.phase;
        if was == Phase::HOLD && ph == Phase::FLIGHT && !m.is_pull {
            t.throws += 1;
            tr = now;
            if m.receiver.is_some() && (m.receiver == m.cont_was || m.receiver == m.cont_go_was) {
                t.to_sim_cont += 1;
            }
            thrower = holder0;
            if let (Some(o), Some(r)) = (open.as_ref(), m.receiver) {
                if holder0 == Some(o.catcher) && now - o.tc <= FLOW && o.cutters.contains(&r) {
                    t.cont_passes += 1;
                    open = Some(Open { tc: -1.0, tr, catcher: usize::MAX, thrower: o.catcher, cutters: vec![r], counted: true });
                } else {
                    open = None;
                }
            } else {
                open = None;
            }
        }
        if was == Phase::FLIGHT && ph != Phase::FLIGHT {
            if let Some(o) = open.as_ref() {
                if o.catcher == usize::MAX && m.holder.is_some() && m.offence == off0 && o.cutters.first() == m.holder.as_ref() {
                    t.cont_caught += 1;
                }
            }
            open = None;
            if let (Some(h), Some(th)) = (m.holder, thrower) {
                if m.offence == off0 && m.pl[h].team == off0 && h != th && !m.is_pull {
                    t.catches += 1;
                    open = Some(Open { tc: now, tr, catcher: h, thrower: th, cutters: vec![], counted: false });
                }
            }
        }
        if let Some(o) = open.as_mut() {
            if o.catcher != usize::MAX && now - o.tc <= after() {
                let cp = m.pl[o.catcher].pos;
                let fwd = Vec2::new(m.dir[off0 as usize] as f64, 0.0);
                for &q in &m.teams[off0 as usize] {
                    if q == o.catcher || o.cutters.contains(&q) || cut_at[q] < o.tr.max(o.tc - lead()) || m.pl[q].benched {
                        continue;
                    }
                    let qp = m.pl[q].pos;
                    let v = Vec2::new(m.pl[q].vel.x as f64, m.pl[q].vel.z as f64);
                    let speed = v.length();
                    let rel = Vec2::new(qp.x as f64 - cp.x as f64, qp.z as f64 - cp.z as f64);
                    let ahead = rel.dot(fwd);
                    let d = rel.length();
                    if speed < FAST || d > 35.0 {
                        continue;
                    }
                    let vn = v / speed;
                    let under = ahead > 3.0 && d > 0.1 && vn.dot(-rel / d) > 0.5;
                    let deep = ahead > -3.0 && vn.dot(fwd) > 0.5;
                    if !(under || deep) {
                        continue;
                    }
                    {
                        o.cutters.push(q);
                        if cut_at[q] <= o.tc {
                            t.in_flight += 1;
                        } else {
                            t.after_catch += 1;
                        }
                    }
                }
                if !o.counted && !o.cutters.is_empty() {
                    o.counted = true;
                    t.with_cont += 1;
                }
            }
        }
        was = ph;
    }
    t.points = (m.score[0] + m.score[1] - score0) as i64;
    t.sim_cuts = m.stats.get("cont_cuts", 0).i();
    t.sim_gg = m.stats.get("give_go", 0).i();
    t
}

fn env_i(k: &str, d: i64) -> i64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

#[test]
#[ignore]
fn continuation_cuts_are_part_of_play() {
    let seeds = env_i("CC_SEEDS", 8);
    let secs = env_i("CC_SECS", 600) as f64;
    let mut res = Vec::new();
    let mode = std::env::var("CC_MODE").unwrap_or_default();
    let only = std::env::var("CC_ONLY").unwrap_or_default();
    let s0 = env_i("CC_SEED0", 1);
    for (pickup, name) in [(false, "game"), (true, "pickup")] {
        if !mode.is_empty() && mode != name {
            continue;
        }
        let mut a = Tally::default();
        let mut b = Tally::default();
        for s in s0..s0 + seeds {
            if only != "on" {
                a.add(run(s, pickup, secs, false));
            }
            if only != "orig" {
                b.add(run(s, pickup, secs, true));
            }
        }
        eprintln!("{name:6} original: {}", a.line());
        eprintln!("{name:6} with cuts: {}", b.line());
        res.push((name, a, b));
    }
    if std::env::var("CC_NO_ASSERT").is_ok() {
        return;
    }
    for (name, a, b) in res {
        let comp = |x: &Tally| x.catches as f64 / x.throws.max(1) as f64;
        let per = |x: &Tally| x.cont_passes as f64 / x.throws.max(1) as f64;
        assert!(b.sim_cuts as f64 >= 0.4 * b.catches as f64, "{name}: continuation cuts {} for {} completions", b.sim_cuts, b.catches);
        assert!(b.sim_gg > a.sim_gg, "{name}: give-and-gos {} vs {}", b.sim_gg, a.sim_gg);
        assert!(per(&b) >= per(&a), "{name}: continuation passes {:.3} of passes vs {:.3}", per(&b), per(&a));
        assert!(comp(&b) >= comp(&a) - 0.03, "{name}: completion {:.3} vs {:.3}", comp(&b), comp(&a));
    }
}
