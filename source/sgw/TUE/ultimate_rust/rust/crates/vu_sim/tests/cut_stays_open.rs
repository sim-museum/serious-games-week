// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_gd::Vec3;
use vu_sim::match_::consts::{BK_CLEAR, DT};
use vu_sim::match_::{Match, Phase};

const SEP_OPEN: f64 = 4.0;
const SEP_LOST: f64 = BK_CLEAR;
const BACK_MIN: f64 = 1.0;

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x as f64, 0.0, v.z as f64)
}

#[derive(Default, Debug, Clone, Copy)]
struct Tally {
    gained: usize,
    lost_doubling: usize,
    cut_gained: usize,
    cut_doubling: usize,
    lost_closed: usize,
    throws: usize,
    catches: usize,
    clear_catches: usize,
    out_of_bounds: usize,
    out_staying: usize,
    beyond_reach: usize,
}

impl Tally {
    fn add(&mut self, o: Tally) {
        self.gained += o.gained;
        self.lost_doubling += o.lost_doubling;
        self.cut_gained += o.cut_gained;
        self.cut_doubling += o.cut_doubling;
        self.lost_closed += o.lost_closed;
        self.throws += o.throws;
        self.catches += o.catches;
        self.clear_catches += o.clear_catches;
        self.out_of_bounds += o.out_of_bounds;
        self.out_staying += o.out_staying;
        self.beyond_reach += o.beyond_reach;
    }
    fn doubling_share(&self) -> f64 {
        self.lost_doubling as f64 / self.gained.max(1) as f64
    }
    fn cut_share(&self) -> f64 {
        self.cut_doubling as f64 / self.cut_gained.max(1) as f64
    }
    fn completion(&self) -> f64 {
        self.catches as f64 / self.throws.max(1) as f64
    }
    fn line(&self) -> String {
        format!(
            "gained {} | lost by doubling back {} ({:.1}%; cutters {} of {}, {:.1}%) | lost, defender closed {} | throws {} | caught {} ({:.1}%) | caught clear {} | out of bounds ticks {} (staying open {}) | beyond reach staying open {}",
            self.gained,
            self.lost_doubling,
            100.0 * self.doubling_share(),
            self.cut_doubling,
            self.cut_gained,
            100.0 * self.cut_share(),
            self.lost_closed,
            self.throws,
            self.catches,
            100.0 * self.completion(),
            self.clear_catches,
            self.out_of_bounds,
            self.out_staying,
            self.beyond_reach
        )
    }
}

#[derive(Clone, Copy)]
struct Open {
    by_her: f64,
    by_def: f64,
    peak: f64,
    cut: bool,
}

fn run(seed: i64, practice: &str, secs: f64) -> Tally {
    let mut m = Match::new(seed, if practice.is_empty() { -1 } else { 0 });
    m.async_ai = false;
    if !practice.is_empty() {
        m.start_practice(practice, 1);
        m.pr_wait_start = false;
    }
    let mut t = Tally::default();
    let mut open: std::collections::HashMap<usize, Open> = Default::default();
    let mut was = m.phase;
    let mut thrown_by: Option<i64> = None;
    let reach = vu_sim::throw_solver::MAX_REACH;
    for _ in 0..(secs / DT) as usize {
        if !practice.is_empty() && m.phase == Phase::HOLD && m.holder.is_some() && !m.ai_holds() {
            m.ai_throw_();
        }
        m.step(DT);
        let ph = m.phase;
        if was == Phase::HOLD && ph == Phase::FLIGHT {
            t.throws += 1;
            thrown_by = Some(m.offence);
            if std::env::var("CUT_DIAG").is_ok() && !practice.is_empty() {
                if let (Some(r), Some(th)) = (m.receiver, m.thrower) {
                    let near = m.teams[1 - m.offence as usize].iter().filter(|&&q| !m.pl[q].benched && m.pl[q].role != "mark").map(|&q| flat(m.pl[q].pos - m.pl[r].pos).length()).fold(1e9, f64::min);
                    eprintln!("THROW seed{seed} dist={:.1} sep={:.1} staying={}", flat(m.pl[r].pos - m.pl[th].pos).length(), near, m.staying_open(r));
                }
            }
        }
        if std::env::var("CUT_DIAG").is_ok() && !practice.is_empty() && ph == Phase::GOAL && was != Phase::GOAL {
            eprintln!("REP seed{seed} {}", m.pr_result);
        }
        if was == Phase::FLIGHT && ph != Phase::FLIGHT {
            if let (Some(h), Some(o)) = (m.holder, thrown_by) {
                if m.pl[h].team == o && m.offence == o {
                    t.catches += 1;
                    let near = m.teams[1 - o as usize]
                        .iter()
                        .filter(|&&q| !m.pl[q].benched)
                        .map(|&q| flat(m.pl[q].pos - m.pl[h].pos).length())
                        .fold(1e9, f64::min);
                    if near >= BK_CLEAR {
                        t.clear_catches += 1;
                    }
                }
            }
            thrown_by = None;
        }
        was = ph;
        let person = m.defence[1 - m.offence as usize] == "person";
        if ph != Phase::HOLD || m.holder.is_none() || !person {
            open.clear();
            continue;
        }
        let h = m.holder.unwrap();
        let hp = flat(m.pl[h].pos);
        let off = m.offence as usize;
        for &r in m.teams[off].clone().iter() {
            if Some(r) == m.holder || m.pl[r].benched {
                continue;
            }
            let rp = flat(m.pl[r].pos);
            let (lx, lz) = (vu_sim::field::pitch_l(), vu_sim::field::pitch_w());
            if (rp.x as f64).abs() > lx || (rp.z as f64).abs() > lz {
                t.out_of_bounds += 1;
                t.out_staying += m.staying_open(r) as usize;
                if std::env::var("CUT_DIAG").is_ok() {
                    eprintln!("OOB seed{seed} {} stay={} pos=({:.1},{:.1}) goal=({:.1},{:.1}) ph={}", m.pl[r].role, m.staying_open(r), rp.x, rp.z, m.pl[r].goal.x, m.pl[r].goal.z, m.practice);
                }
            }
            let Some(c) = m.teams[1 - off].iter().copied().find(|&q| m.pl[q].mark == Some(r) && !m.pl[q].benched) else {
                open.remove(&r);
                continue;
            };
            let cp = flat(m.pl[c].pos);
            let gap = cp - rp;
            let sep = gap.length();
            match open.get_mut(&r) {
                None => {
                    let d = rp.distance_to(hp);
                    let ahead = (rp.x as f64 - hp.x as f64) * m.dir[off] as f64;
                    if sep >= SEP_OPEN && d >= 5.0 && d <= reach && ahead >= 0.0 {
                        t.gained += 1;
                        let cut = m.pl[r].role == "cut" || m.pl[r].role == "lane";
                        t.cut_gained += cut as usize;
                        open.insert(r, Open { by_her: 0.0, by_def: 0.0, peak: sep, cut });
                    }
                }
                Some(o) => {
                    if rp.distance_to(hp) > reach && m.staying_open(r) {
                        t.beyond_reach += 1;
                    }
                    if sep >= o.peak {
                        *o = Open { by_her: 0.0, by_def: 0.0, peak: sep, cut: o.cut };
                    } else if sep > 0.01 {
                        let u = gap / sep;
                        o.by_her += flat(m.pl[r].vel).dot(u) * DT;
                        o.by_def -= flat(m.pl[c].vel).dot(u) * DT;
                    }
                    if sep < SEP_LOST {
                        if o.by_her >= BACK_MIN {
                            t.lost_doubling += 1;
                            t.cut_doubling += o.cut as usize;
                            if std::env::var("CUT_DIAG").is_ok() {
                                let l0 = if m.pl[r].legs.is_empty() { String::from("-") } else { let l = m.pl[r].legs.at(0).dict(); ["fake", "read", "bite", "plant", "hold"].iter().filter(|k| l.has(**k)).map(|k| k.to_string()).collect::<Vec<_>>().join("+") };
                                eprintln!("BACK {} stay={} legs={} leg0={} timer={:.1} chain={} sep_peak={:.1}", m.pl[r].role, m.staying_open(r), m.pl[r].legs.len(), l0, m.pl[r].timer, m.pl[r].chain, o.peak);
                            }
                        } else {
                            t.lost_closed += 1;
                        }
                        open.remove(&r);
                    }
                }
            }
        }
    }
    t
}

fn many(practice: &str, seeds: i64, secs: f64) -> Tally {
    let mut all = Tally::default();
    let s0: i64 = std::env::var("CUT_SEED0").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    for s in s0..s0 + seeds {
        all.add(run(s, practice, secs));
    }
    all
}

#[test]
fn an_open_cutter_stays_open() {
    let report = |what: &str, seeds: i64, secs: f64, on: bool| {
        vu_sim::fixes::set("cut_stays_open", on);
        let t = many(what, seeds, secs);
        vu_sim::fixes::set("cut_stays_open", false);
        let name = if what.is_empty() { "AI match" } else { what };
        eprintln!("{name} ({seeds} seeds x {secs:.0} s), {}: {}", if on { "fixed   " } else { "original" }, t.line());
        t
    };
    let bs: i64 = std::env::var("CUT_BK_SEEDS").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    let (bk0, bk1) = (report("breakaway", bs, 90.0, false), report("breakaway", bs, 90.0, true));
    let ms: i64 = std::env::var("CUT_MATCH_SEEDS").ok().and_then(|v| v.parse().ok()).unwrap_or(6);
    let (mt0, mt1) = (report("", ms, 240.0, false), report("", ms, 240.0, true));
    if std::env::var("CUT_NO_ASSERT").is_ok() {
        return;
    }
    assert!(bk0.cut_doubling >= 5, "breakaway: the original doubles back ({} cuts): the test measures something", bk0.cut_doubling);
    assert!(bk1.cut_share() <= 0.5 * bk0.cut_share(), "breakaway: open cuts lost by doubling back {:.1}% fixed vs {:.1}%", 100.0 * bk1.cut_share(), 100.0 * bk0.cut_share());
    assert!(bk1.clear_catches >= bk0.clear_catches, "breakaway: clear catches {} fixed vs {}", bk1.clear_catches, bk0.clear_catches);
    assert!(mt1.cut_share() <= 0.8 * mt0.cut_share(), "match: open cuts lost by doubling back {:.1}% fixed vs {:.1}%", 100.0 * mt1.cut_share(), 100.0 * mt0.cut_share());
    assert!(mt1.completion() >= mt0.completion() - 0.02, "match: completions {:.1}% fixed vs {:.1}%", 100.0 * mt1.completion(), 100.0 * mt0.completion());
    for (what, b) in [("breakaway", bk1), ("match", mt1)] {
        assert!(b.lost_closed > 0, "{what}: a defender still closes on an open cutter ({})", b.lost_closed);
        assert_eq!(b.out_staying, 0, "{what}: a cutter staying open never runs out of bounds");
        assert_eq!(b.beyond_reach, 0, "{what}: a cutter staying open never leaves the thrower's reach");
    }
}

#[test]
#[ignore]
fn trace_breakaway() {
    let mut m = Match::new(1, 0);
    m.async_ai = false;
    m.start_practice("breakaway", 1);
    m.pr_wait_start = false;
    let mut was_res = String::new();
    for i in 0..(40.0 / DT) as usize {
        if m.phase == Phase::HOLD && m.holder.is_some() && !m.ai_holds() {
            m.ai_throw_();
        }
        m.step(DT);
        if m.pr_result != was_res {
            eprintln!("t={:.2} RESULT {}", m.clock, m.pr_result);
            was_res = m.pr_result.clone();
        }
        if i % 30 == 0 {
            let off = m.offence as usize;
            let mut s = format!("t={:.2} ph={} hold={:?} ht={:.1} stack={} cutter={:?} |", m.clock, m.phase, m.holder, m.hold_time, m.bk_stack, m.bk_cutter);
            for &r in &m.teams[off] {
                if m.pl[r].benched { continue; }
                let c = m.teams[1 - off].iter().copied().find(|&q| m.pl[q].mark == Some(r));
                let p = m.pl[r].pos;
                let g = m.pl[r].goal;
                let sep = c.map(|c| flat(m.pl[c].pos - p).length()).unwrap_or(-1.0);
                let cp = c.map(|c| m.pl[c].pos).unwrap_or(Vec3::ZERO);
                s += &format!(" {r}:{} ({:.1},{:.1})->({:.1},{:.1}) v({:.1},{:.1}) sep{:.1} c({:.1},{:.1}) |", m.pl[r].role, p.x, p.z, g.x, g.z, m.pl[r].vel.x, m.pl[r].vel.z, sep, cp.x, cp.z);
            }
            eprintln!("{s}");
        }
    }
}
