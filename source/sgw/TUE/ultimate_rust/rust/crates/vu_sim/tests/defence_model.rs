// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_gd::Vec3;
use vu_sim::match_::consts::DT;
use vu_sim::match_::defence::*;
use vu_sim::match_::{Match, Phase};
use vu_sim::player_state::PlayerState;

struct Drill {
    m: Match,
    me: usize,
    mk: usize,
    h: usize,
}

fn drill(seed: i64, model: bool, pass: bool) -> Drill {
    let mut m = Match::new(seed, 0);
    m.async_ai = false;
    m.def_model = model;
    m.start_practice("moving_recv", 1);
    m.pr_wait_start = false;
    if !pass {
        m.mr_lane_deg = 999.0;
        m.cs_time = 1.0e9;
    }
    let me = m.cutter_seat.unwrap();
    let h = m.holder.unwrap();
    let mk = (0..m.pl.len()).find(|&q| m.pl[q].team != m.offence && m.pl[q].mark == Some(h)).unwrap();
    Drill { m, me, mk, h }
}

fn ang(v: Vec3) -> f64 {
    (v.z as f64).atan2(v.x as f64)
}

impl Drill {
    fn across(&self) -> Vec3 {
        let to = self.m.pl[self.me].pos - self.m.pl[self.h].pos;
        let to = Vec3::new(to.x as f64, 0.0, to.z as f64).normalized();
        Vec3::new(-(to.z as f64), 0.0, to.x as f64)
    }
    fn step(&mut self, steer: Vec3) {
        if self.m.phase == Phase::HOLD && self.m.holder != Some(self.me) {
            self.m.pl[self.me].steer = steer;
        }
        self.m.step(DT);
    }
    fn idle(&mut self, secs: f64) {
        for _ in 0..(secs / DT) as usize {
            self.step(Vec3::ZERO);
        }
    }
    fn about(&self, at: Vec3) -> f64 {
        ang(at - self.m.pl[self.h].pos)
    }
    fn lane(&mut self) -> f64 {
        self.m.mr_angle_now()
    }
}

fn wrap(a: f64) -> f64 {
    let mut a = a;
    while a > std::f64::consts::PI {
        a -= 2.0 * std::f64::consts::PI;
    }
    while a < -std::f64::consts::PI {
        a += 2.0 * std::f64::consts::PI;
    }
    a
}

fn turn_response(d: &mut Drill, way: Vec3, secs: f64) -> f64 {
    for _ in 0..(secs / DT) as usize {
        d.step(way);
    }
    let here = d.m.pl[d.me].pos;
    let new_way = wrap(d.about(here - way * 0.2) - d.about(here)).signum();
    let mut last = d.about(d.m.pl[d.mk].goal);
    for i in 0..(2.0 / DT) as usize {
        d.step(-way);
        let g = d.about(d.m.pl[d.mk].goal);
        let dg = wrap(g - last);
        last = g;
        if dg * new_way > 1e-4 {
            return i as f64 * DT;
        }
    }
    f64::INFINITY
}

#[test]
fn the_defender_follows_a_turn_one_lag_late_when_she_sees_it() {
    let mut lags = Vec::new();
    for seed in 1..=4 {
        let mut d = drill(seed, true, false);
        d.idle(0.5);
        let way = d.across();
        let lag = turn_response(&mut d, way, 1.6);
        eprintln!("seed {seed}: the defender's goal turned {lag:.3} s after the receiver (eyes on: {})", d.m.dm[d.mk].on_cutter);
        lags.push(lag);
    }
    let mean = lags.iter().sum::<f64>() / lags.len() as f64;
    assert!(mean > DM_LAG - 0.05 && mean < DM_LAG + 0.15, "mean response {mean:.3} s, the lag is {DM_LAG}");
}

fn walk_off_response(seed: i64, blind: f64) -> f64 {
    let mut d = drill(seed, true, false);
    d.idle(0.6);
    let way = d.across();
    let (mk, h) = (d.mk, d.h);
    let start = d.about(d.m.pl[mk].goal);
    for i in 0..(3.0 / DT) as usize {
        let t = i as f64 * DT;
        if t < blind {
            let to = d.m.pl[h].pos - d.m.pl[mk].pos;
            d.m.pl[mk].gaze = Vec3::new(to.x as f64, 0.0, to.z as f64).normalized();
            d.m.pl[mk].gaze_held = true;
        } else {
            d.m.pl[mk].gaze_held = false;
        }
        d.step(way);
        let g = d.about(d.m.pl[mk].goal);
        if wrap(g - start).abs() > 3.0f64.to_radians() {
            return t;
        }
    }
    f64::INFINITY
}

#[test]
fn with_her_back_to_the_receiver_she_must_notice_first() {
    for seed in 1..=3 {
        let seen = walk_off_response(seed, 0.0);
        let back = walk_off_response(seed, 0.6);
        let back2 = walk_off_response(seed, 1.0);
        eprintln!("seed {seed}: eyes on {seen:.3} s; back turned 0.6 s: {back:.3} s; 1.0 s: {back2:.3} s");
        assert!(back > seen + 0.5, "back turned 0.6 s: {back:.3} s vs eyes on {seen:.3} s");
        assert!(back2 > back + 0.3, "longer turned, later: {back2:.3} vs {back:.3}");
        assert!(back > 0.6 + DM_LAG - 0.05, "notice (0.6 s) + lag: {back:.3}");
    }
}

fn fake_rep(d: &mut Drill, way: Vec3, jab: f64) -> f64 {
    for _ in 0..(jab / DT) as usize {
        d.step(way);
    }
    let mut widest: f64 = 0.0;
    for _ in 0..(1.4 / DT) as usize {
        d.step(-way);
        widest = widest.max(d.lane());
    }
    for _ in 0..(1.2 / DT) as usize {
        d.step(Vec3::ZERO);
    }
    widest
}

#[test]
fn a_receiver_who_fakes_the_same_way_every_time_is_read() {
    let mut d = drill(5, true, false);
    d.idle(0.5);
    let mut lanes = Vec::new();
    for rep in 0..10 {
        let way = if rep % 2 == 0 { d.across() } else { -d.across() };
        lanes.push(fake_rep(&mut d, way, 0.5));
    }
    let r = d.m.scout.cuts.get(&d.me).cloned().unwrap();
    eprintln!("lanes per rep: {:?}", lanes.iter().map(|x| format!("{x:.1}")).collect::<Vec<_>>());
    eprintln!("read: fake {:.2} (n {:.1}), jab {:.2} s, fakes {} reals {}", r.p_fake[0], r.n[0], r.jab_t, r.fakes, r.reals);
    assert!(r.p_fake[0] > 0.7, "she reads the fakes: {:.2}", r.p_fake[0]);
    assert!((r.jab_t - 0.5).abs() < 0.2, "and their timing: {:.2} s", r.jab_t);
    let early = (lanes[0] + lanes[1]) / 2.0;
    let late = (lanes[8] + lanes[9]) / 2.0;
    assert!(late < early - 3.0, "the lane closes as she reads it: first {early:.1} deg, last {late:.1} deg");
}

#[test]
fn a_fake_after_real_moves_makes_her_bite_and_the_pass_comes() {
    let mut caught = 0;
    let mut bites = 0;
    let runs = 4;
    for seed in 1..=runs {
        let mut d = drill(seed, true, true);
        d.m.mr_lane_deg = 20.0;
        d.idle(0.4);
        let mut done = false;
        for rep in 0..4 {
            let way = if rep % 2 == 0 { d.across() } else { -d.across() };
            for _ in 0..(1.4 / DT) as usize {
                d.step(way * 0.5);
            }
            if d.m.phase != Phase::HOLD {
                done = true;
                break;
            }
        }
        if done {
            eprintln!("seed {seed}: the pass came on a plain walk ({})", d.m.pr_result);
            continue;
        }
        let read = d.m.scout.cuts.get(&d.me).map(|r| r.belief(0)).unwrap_or((0.0, 0.0));
        let way = d.across();
        let b0 = d.m.dm[d.mk].bites;
        for _ in 0..(0.45 / DT) as usize {
            d.step(way);
        }
        for _ in 0..(3.0 / DT) as usize {
            d.step(-way);
            if d.m.phase != Phase::HOLD && d.m.phase != Phase::FLIGHT {
                break;
            }
        }
        let bit = d.m.dm[d.mk].bites > b0;
        bites += bit as usize;
        let hit = d.m.pr_result.starts_with("CAUGHT:");
        caught += hit as usize;
        eprintln!("seed {seed}: belief real {:.2} fake {:.2}; bit {bit}; {}", read.1, read.0, d.m.pr_result);
    }
    assert!(bites >= runs as usize - 1, "she bites on the fake ({bites} of {runs})");
    assert!(caught >= runs as usize - 1, "the receiver leaves her and gets the pass ({caught} of {runs})");
}

#[test]
fn crouched_she_turns_round_faster_than_upright() {
    let turn = |ready: f64| -> f64 {
        let mut p = PlayerState::new(0, 0, 1);
        p.crouch_gain = CROUCH_GAIN;
        p.vel = Vec3::new(5.0, 0.0, 0.0);
        p.crouch = ready;
        p.ready = ready;
        for i in 0..400 {
            p.goal = p.pos + Vec3::new(-20.0, 0.0, 0.0);
            p.sprint = true;
            p.move_(DT);
            if (p.vel.x as f64) < 0.0 {
                return i as f64 * DT;
            }
        }
        f64::INFINITY
    };
    let low = turn(1.0);
    let up = turn(0.0);
    eprintln!("5 m/s to the other way: crouched {low:.3} s, upright {up:.3} s");
    assert!(low < up, "crouched {low:.3} s, upright {up:.3} s");
    let mut p = PlayerState::new(0, 0, 1);
    p.vel = Vec3::new(5.0, 0.0, 0.0);
    let mut old = f64::INFINITY;
    for i in 0..400 {
        p.goal = p.pos + Vec3::new(-20.0, 0.0, 0.0);
        p.sprint = true;
        p.move_(DT);
        if (p.vel.x as f64) < 0.0 {
            old = i as f64 * DT;
            break;
        }
    }
    assert!(low < old, "crouched {low:.3} < old {old:.3} (upright {up:.3})");
}

#[derive(Default, Debug)]
struct Bal {
    throws: usize,
    catches: usize,
    points: i64,
    hold: f64,
    bites: i64,
    looks: i64,
    back: i64,
    ticks: i64,
    fakes: i64,
    reals: i64,
    stalls: i64,
    turnovers: i64,
}

fn balance_run(seed: i64, secs: f64, model: bool, person: bool) -> Bal {
    let mut m = Match::new(seed, -1);
    m.async_ai = false;
    m.cont_cuts = true;
    m.adapt_d = true;
    m.def_model = model;
    if std::env::var("DM_QUAL").is_ok() {
        m.set_qualities(true);
    }
    if std::env::var("DM_PACE").is_ok_and(|v| v != "0") {
        m.set_real_pace(true);
    }
    let mut b = Bal::default();
    let mut was = m.phase;
    let mut held = 0.0;
    let s0 = m.score[0] + m.score[1];
    for _ in 0..(secs / DT) as usize {
        if m.phase == Phase::OVER {
            break;
        }
        if person {
            m.defence[0] = "person".to_string();
            m.defence[1] = "person".to_string();
        }
        let off0 = m.offence;
        let th = m.holder;
        m.step(DT);
        if m.phase == Phase::HOLD {
            held += DT;
        }
        if was == Phase::HOLD && m.phase == Phase::FLIGHT && !m.is_pull {
            b.throws += 1;
            b.hold += held;
        }
        if m.phase != Phase::HOLD {
            held = 0.0;
        }
        if was == Phase::FLIGHT && m.phase != Phase::FLIGHT && !m.is_pull {
            if let Some(h) = m.holder {
                if m.offence == off0 && m.pl[h].team == off0 && Some(h) != th {
                    b.catches += 1;
                }
            }
        }
        was = m.phase;
    }
    b.points = m.score[0] + m.score[1] - s0;
    b.stalls = m.stats.at("stalls").i();
    b.turnovers = m.stats.at("turnovers").i();
    for d in &m.dm {
        b.bites += d.bites;
        b.looks += d.looks;
        b.back += d.turned_back_ticks;
        b.ticks += d.ticks;
    }
    for r in m.scout.cuts.values() {
        b.fakes += r.fakes;
        b.reals += r.reals;
    }
    b
}

#[test]
#[ignore]
fn balance_ai_matches() {
    let seeds: i64 = std::env::var("DM_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(6);
    let secs: f64 = std::env::var("DM_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(300.0);
    for person in [false, true] {
        for model in [false, true] {
            if !model && std::env::var("DM_ONLY_MODEL").is_ok() {
                continue;
            }
            let mut t = Bal::default();
            for seed in 1..=seeds {
                let b = balance_run(seed, secs, model, person);
                t.throws += b.throws;
                t.catches += b.catches;
                t.points += b.points;
                t.hold += b.hold;
                t.bites += b.bites;
                t.looks += b.looks;
                t.back += b.back;
                t.ticks += b.ticks;
                t.fakes += b.fakes;
                t.reals += b.reals;
                t.stalls += b.stalls;
                t.turnovers += b.turnovers;
            }
            let mins = seeds as f64 * secs / 60.0;
            eprintln!(
                "{} model {}: throws {} completion {:.1}% mean hold {:.2} s points {} | bites {:.2}/min looks {:.1}/min per defender-watching, back turned {:.1}% | cutter moves read: fakes {} reals {}",
                if person { "person" } else { "default" },
                if model { "ON " } else { "off" },
                t.throws,
                100.0 * t.catches as f64 / t.throws.max(1) as f64,
                t.hold / t.throws.max(1) as f64,
                t.points,
                t.bites as f64 / mins,
                t.looks as f64 / (t.ticks.max(1) as f64 * DT / 60.0),
                100.0 * t.back as f64 / t.ticks.max(1) as f64,
                t.fakes,
                t.reals
            );
            eprintln!("    turnovers {} ({:.2}/min), stalls {} ({:.2}/min)", t.turnovers, t.turnovers as f64 / mins, t.stalls, t.stalls as f64 / mins);
        }
    }
}

#[test]
#[ignore]
fn trace_the_walking_drill_fake() {
    let Ok(path) = std::env::var("DM_TRACE") else { return };
    let mut out = String::from("t,model,rx,rz,dx,dz,hx,hz,gx,gz,bitten,lane,phase\n");
    for model in [true, false] {
        let mut d = drill(3, model, true);
        d.m.mr_lane_deg = 20.0;
        let way = d.across();
        let plan = |t: f64| -> Vec3 {
            if (0.5..1.9).contains(&t) {
                way
            } else if (2.9..3.35).contains(&t) {
                -way
            } else if t >= 3.35 {
                way
            } else {
                Vec3::ZERO
            }
        };
        for i in 0..(6.0 / DT) as usize {
            let t = i as f64 * DT;
            d.step(plan(t));
            if i % 6 == 0 {
                let (r, k, h) = (d.m.pl[d.me].pos, d.m.pl[d.mk].pos, d.m.pl[d.h].pos);
                let g = d.m.pl[d.mk].gaze;
                let b = d.m.dm.get(d.mk).map_or(0.0, |x| x.bitten);
                let lane = d.lane();
                out += &format!("{t:.3},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{b:.3},{lane:.1},{:?}\n", model as i32, r.x, r.z, k.x, k.z, h.x, h.z, g.x, g.z, d.m.phase);
            }
            if d.m.phase == Phase::GOAL {
                break;
            }
        }
    }
    std::fs::write(path, out).unwrap();
}

#[test]
fn a_quick_defender_reacts_sooner_than_a_slow_one() {
    let mut out = Vec::new();
    for quick in [0.85, 0.5, 0.15] {
        let mut d = drill(2, true, false);
        d.m.set_qualities(true);
        d.m.pl[d.mk].quick = quick;
        d.idle(0.5);
        let way = d.across();
        out.push(turn_response(&mut d, way, 1.6));
    }
    eprintln!("lag by quickness 0.85 / 0.5 / 0.15: {:.3} / {:.3} / {:.3} s", out[0], out[1], out[2]);
    assert!(out[0] < out[1] && out[1] < out[2], "{out:?}");
    assert!((out[1] - DM_LAG).abs() < 0.03);
}

#[test]
#[ignore]
fn footage_comparison() {
    let seeds: i64 = std::env::var("DM_SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(4);
    let secs: f64 = std::env::var("DM_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(300.0);
    let (mut n, mut hi, mut lo, mut sum) = (0usize, 0usize, 0usize, 0.0f64);
    let mut near: Vec<f64> = Vec::new();
    let mut peaks: Vec<f64> = Vec::new();
    let (mut fakes, mut reals) = (0i64, 0i64);
    let dump_path = std::env::var("DM_DUMP").ok();
    let mut dump: Option<String> = dump_path.as_ref().map(|_| String::from("seed,stretch,t,p,team,x,z,role,pace,holder,mark\n"));
    let mut roles: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
    let mut energy: Vec<f64> = Vec::new();
    for seed in 1..=seeds {
        let mut m = Match::new(seed, -1);
        m.async_ai = false;
        m.cont_cuts = true;
        m.adapt_d = true;
        m.def_model = true;
        m.set_qualities(true);
        if std::env::var("DM_PACE").map_or(true, |v| v != "0") {
            m.set_real_pace(true);
        }
        m.realism_1217 = std::env::var("DM_REALISM").is_ok_and(|v| v == "1");
        let mut run: Vec<f64> = vec![0.0; m.pl.len()];
        let mut stretch = 0i64;
        let mut was_live = false;
        for i in 0..(secs / DT) as usize {
            if m.phase == Phase::OVER {
                break;
            }
            m.defence[0] = "person".to_string();
            m.defence[1] = "person".to_string();
            m.step(DT);
            let live = (m.phase == Phase::HOLD || m.phase == Phase::FLIGHT) && !m.is_pull;
            if live && !was_live {
                stretch += 1;
            }
            was_live = live;
            if !live {
                continue;
            }
            for p in 0..m.pl.len() {
                if m.pl[p].benched {
                    continue;
                }
                let v = m.pl[p].vel;
                let s = (v.x as f64).hypot(v.z as f64);
                if i % 4 == 0 && dump.is_some() {
                    let pp = m.pl[p].pos;
                    let o = dump.as_mut().unwrap();
                    use std::fmt::Write;
                    let _ = writeln!(o, "{seed},{stretch},{:.4},{p},{},{:.3},{:.3},{},{},{},{}", i as f64 * DT, m.pl[p].team, pp.x, pp.z, m.pl[p].role, m.pl[p].pace, (m.holder == Some(p)) as i32, m.pl[p].mark.map_or(-1, |q| q as i64));
                }
                if i % 120 == 0 {
                    energy.push(m.pl[p].energy);
                }
                let rk = m.pl[p].role.clone();
                let e = roles.entry(rk).or_insert((0usize, 0usize));
                e.0 += 1;
                e.1 += (s > 4.0) as usize;
                n += 1;
                sum += s;
                hi += (s > 4.0) as usize;
                lo += (s < 1.0) as usize;
                if s > 4.0 {
                    run[p] = run[p].max(s);
                } else if run[p] > 0.0 {
                    peaks.push(run[p]);
                    run[p] = 0.0;
                }
                if s > 3.0 && i % 3 == 0 {
                    let mut best = f64::INFINITY;
                    for q in 0..m.pl.len() {
                        if m.pl[q].benched || m.pl[q].team == m.pl[p].team {
                            continue;
                        }
                        let d = m.pl[q].pos - m.pl[p].pos;
                        best = best.min((d.x as f64).hypot(d.z as f64));
                    }
                    if best.is_finite() {
                        near.push(best);
                    }
                }
            }
        }
        for r in m.scout.cuts.values() {
            fakes += r.fakes;
            reals += r.reals;
        }
    }
    let q = |v: &mut Vec<f64>, f: f64| -> f64 {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if v.is_empty() { f64::NAN } else { v[((v.len() - 1) as f64 * f) as usize] }
    };
    eprintln!(
        "sim (person, model + qualities on), {} player-ticks: mean speed {:.2} m/s, > 4 m/s {:.1} %, < 1 m/s {:.1} %",
        n,
        sum / n.max(1) as f64,
        100.0 * hi as f64 / n.max(1) as f64,
        100.0 * lo as f64 / n.max(1) as f64
    );
    eprintln!("burst peaks (n {}): p10 {:.2} median {:.2} p90 {:.2} max {:.2} m/s", peaks.len(), q(&mut peaks, 0.1), q(&mut peaks, 0.5), q(&mut peaks, 0.9), q(&mut peaks, 1.0));
    eprintln!("nearest opponent to a player over 3 m/s (n {}): p10 {:.2} median {:.2} p90 {:.2} m", near.len(), q(&mut near, 0.1), q(&mut near, 0.5), q(&mut near, 0.9));
    eprintln!("cutters' moves read: fakes {} reals {} ({:.1} % fakes)", fakes, reals, 100.0 * fakes as f64 / (fakes + reals).max(1) as f64);
    let mut en = energy.clone();
    eprintln!("energy in live play (n {}): mean {:.2}, p10 {:.2}, p1 {:.2}, min {:.2}", en.len(), en.iter().sum::<f64>() / en.len().max(1) as f64, q(&mut en, 0.1), q(&mut en, 0.01), q(&mut en, 0.0));
    for (r, (t, h)) in &roles {
        eprintln!("role {r:>10}: {:5.1} % of player time, over 4 m/s {:5.1} % of it", 100.0 * *t as f64 / n.max(1) as f64, 100.0 * *h as f64 / (*t).max(1) as f64);
    }
    if let (Some(path), Some(d)) = (dump_path, dump) {
        std::fs::write(path, d).unwrap();
    }
}
