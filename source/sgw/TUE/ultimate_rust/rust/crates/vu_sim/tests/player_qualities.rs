// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use vu_gd::Vec3;
use vu_sim::player_state::PlayerState;
use vu_sim::qualities;

const DT: f64 = 1.0 / 120.0;
const LAG: f64 = 0.25;

fn player(quick: f64, endurance: f64) -> PlayerState {
    let mut p = PlayerState::new(0, 0, 1);
    p.speed = 6.95;
    p.set_qualities(quick, endurance);
    p
}

fn sprint(p: &mut PlayerState, way: Vec3) {
    p.steer = way;
    p.sprint = true;
    p.move_(DT);
}

fn rest(p: &mut PlayerState) {
    p.steer = Vec3::ZERO;
    p.goal = p.pos;
    p.move_(DT);
}

fn after_sprint(quick: f64, endurance: f64, secs: f64) -> (f64, f64) {
    let mut p = player(quick, endurance);
    let x = Vec3::new(1.0, 0.0, 0.0);
    for _ in 0..(secs / DT).round() as usize {
        sprint(&mut p, x);
    }
    (p.vel.length(), p.energy)
}

#[test]
fn fatigue_curve_low_stamina_fades_and_recovers() {
    println!("seconds of sprinting -> speed m/s (energy): low stamina 0.2 | average 0.5 | high stamina 0.8");
    let mut rows = vec![];
    for secs in [2.0, 5.0, 8.0, 12.0, 16.0, 20.0] {
        let r: Vec<(f64, f64)> = [0.2, 0.5, 0.8].iter().map(|&e| after_sprint(0.5, e, secs)).collect();
        println!("{secs:5.1} s: {:.2} ({:.2}) | {:.2} ({:.2}) | {:.2} ({:.2})", r[0].0, r[0].1, r[1].0, r[1].1, r[2].0, r[2].1);
        rows.push(r);
    }
    assert!((rows[0][0].0 - rows[0][2].0).abs() < 0.1, "no fade in the first 2 s: {:?}", rows[0]);
    assert!(rows[3][0].0 < rows[3][2].0 - 0.5, "after 12 s the low-stamina player is >0.5 m/s slower: {:?}", rows[3]);
    assert!(rows[4][0].1 < 0.05 && rows[4][2].1 > 0.15, "at 16 s the low one is empty, the high one not: {:?}", rows[4]);
    assert!((rows[1][1].1 - (1.0 - (5.0 - 0.75) / 14.0)).abs() < 0.06, "{:?}", rows[1][1]);
    println!("standing after 25 s of sprinting -> energy: low stamina | high stamina");
    let (mut lo, mut hi) = (player(0.5, 0.2), player(0.5, 0.8));
    for _ in 0..(25.0 / DT) as usize {
        sprint(&mut lo, Vec3::new(1.0, 0.0, 0.0));
        sprint(&mut hi, Vec3::new(1.0, 0.0, 0.0));
    }
    let mut full = [f64::NAN; 2];
    for k in 0..(40.0 / DT) as usize {
        rest(&mut lo);
        rest(&mut hi);
        let t = (k + 1) as f64 * DT;
        if (t * 10.0).round() as i64 % 50 == 0 && ((t * 10.0).round() / 10.0 - t).abs() < DT / 2.0 {
            println!("{t:5.1} s: {:.2} | {:.2}", lo.energy, hi.energy);
        }
        for (i, p) in [&lo, &hi].iter().enumerate() {
            if full[i].is_nan() && p.energy >= 0.999 {
                full[i] = t;
            }
        }
    }
    println!("full again after: low stamina {:.1} s, high stamina {:.1} s", full[0], full[1]);
    assert!(full[1] < full[0] - 3.0, "{full:?}");
}

fn separation(quick: f64, endurance: f64, plant: bool, ts: &[f64]) -> Vec<f64> {
    let mut c = player(quick, endurance);
    let mut d = player(0.5, 0.5);
    let go = Vec3::new(1.0, 0.0, 0.0);
    if plant {
        for p in [&mut c, &mut d] {
            p.vel = Vec3::new(-3.0, 0.0, 0.0);
        }
    }
    let mut out = vec![];
    let mut t = 0.0;
    let mut k = 0;
    while k < ts.len() {
        sprint(&mut c, go);
        if t >= LAG {
            sprint(&mut d, go);
        } else {
            if plant {
                d.steer = Vec3::new(-0.43, 0.0, 0.0);
                d.move_(DT);
            } else {
                rest(&mut d);
            }
        }
        t += DT;
        if t >= ts[k] - 1e-9 {
            out.push((c.pos.x - d.pos.x) as f64);
            k += 1;
        }
    }
    out
}

#[test]
fn quick_gets_separation_within_a_couple_of_steps() {
    let ts = [0.6, 1.0, 1.5];
    println!("separation from an average defender ({LAG} s late) after {ts:?} s");
    let mut res = vec![];
    for plant in [false, true] {
        for (name, q) in [("slow 0.15", 0.15), ("average 0.5", 0.5), ("quick 0.85", 0.85)] {
            let s = separation(q, 0.5, plant, &ts);
            println!("{} {name}: {:.2} m, {:.2} m, {:.2} m", if plant { "plant and go" } else { "standstill  " }, s[0], s[1], s[2]);
            res.push(s);
        }
    }
    let (slow, avg, quick) = (&res[0], &res[1], &res[2]);
    assert!(quick[1] - slow[1] > 1.2, "{quick:?} vs {slow:?}");
    assert!(quick[1] > avg[1] && avg[1] > slow[1]);
    assert!(quick[1] > 1.8 && quick[1] < 3.5, "the quick cutter's gap after 1 s: {quick:?}");
    let (slow, quick) = (&res[3], &res[5]);
    assert!(quick[1] - slow[1] > 1.0, "{quick:?} vs {slow:?}");
    assert!(quick[0] > slow[0], "{quick:?} vs {slow:?}");
}

#[test]
fn a_quick_low_stamina_cutter_fades_on_a_long_route() {
    let marks = [5.0, 10.0, 20.0, 30.0, 40.0];
    let run = |quick: f64, endurance: f64, energy0: f64| -> Vec<(f64, f64)> {
        let mut c = player(quick, endurance);
        let mut d = player(0.5, 0.5);
        c.energy = energy0;
        d.energy = energy0;
        let go = Vec3::new(1.0, 0.0, 0.0);
        let (mut t, mut k, mut out) = (0.0, 0, vec![]);
        while k < marks.len() {
            sprint(&mut c, go);
            if t >= LAG {
                sprint(&mut d, go);
            } else {
                rest(&mut d);
            }
            t += DT;
            if c.pos.x as f64 >= marks[k] {
                out.push((t, (c.pos.x - d.pos.x) as f64));
                k += 1;
            }
        }
        out
    };
    for energy0 in [1.0, 0.7] {
        let q = run(0.85, 0.15, energy0);
        let e = run(0.4, 0.85, energy0);
        println!("40 m route, energy at the start {energy0}: metres run -> (time s, separation m)");
        println!("  quick 0.85 / stamina 0.15: {}", q.iter().zip(marks).map(|((t, s), m)| format!("{m} m {t:.2} s {s:+.2}")).collect::<Vec<_>>().join(", "));
        println!("  quick 0.40 / stamina 0.85: {}", e.iter().zip(marks).map(|((t, s), m)| format!("{m} m {t:.2} s {s:+.2}")).collect::<Vec<_>>().join(", "));
        let peak = q.iter().map(|x| x.1).fold(f64::MIN, f64::max);
        assert!(q[1].1 > e[1].1 + 0.3, "10 m: {:?} vs {:?}", q[1], e[1]);
        assert!(q[4].1 < peak - 0.3, "the quick low-stamina cutter fades: {q:?}");
        assert!(e[4].1 > q[4].1, "40 m: {:?} vs {:?}", e[4], q[4]);
    }
}

#[test]
fn ratings_are_bell_shaped_around_the_average_club_player() {
    let mut all: Vec<(f64, f64)> = vec![];
    let match_kinds = [["shifty", "quick", "stamina", "leaper", "shuttle", "quick", "stamina"], ["stamina", "shifty", "quick", "shuttle", "leaper", "stamina", "quick"]];
    let line_kinds = [["quick", "stamina", "shifty", "shuttle", "leaper", "stamina", "quick"], ["shuttle", "quick", "leaper", "stamina", "shifty", "quick", "stamina"]];
    let numbers = [[4, 7, 10, 12, 21, 23, 88], [2, 5, 9, 14, 17, 31, 44]];
    let bench = [[1, 3, 8, 11, 15, 19, 27], [6, 10, 13, 20, 22, 33, 50]];
    for t in 0..2 {
        for i in 0..7 {
            all.push(qualities::rate(t as i64, numbers[t][i], match_kinds[t][i], 0));
            all.push(qualities::rate(t as i64, bench[t][i], line_kinds[t][i], 0));
        }
    }
    let pickup = ["quick", "stamina", "shifty", "shuttle", "leaper"];
    for style in 0..400i64 {
        for t in 0..2i64 {
            for n in 1..=7i64 {
                all.push(qualities::rate(t, n, pickup[((n + 2 * t) % 5) as usize], style + 1));
            }
        }
    }
    let n = all.len() as f64;
    let mean = |f: &dyn Fn(&(f64, f64)) -> f64| all.iter().map(f).sum::<f64>() / n;
    let (mq, me) = (mean(&|x| x.0), mean(&|x| x.1));
    let sd = |f: &dyn Fn(&(f64, f64)) -> f64, m: f64| (all.iter().map(|x| (f(x) - m).powi(2)).sum::<f64>() / n).sqrt();
    let (sq, se) = (sd(&|x| x.0, mq), sd(&|x| x.1, me));
    let corr = all.iter().map(|x| (x.0 - mq) * (x.1 - me)).sum::<f64>() / n / (sq * se);
    let ext = |f: &dyn Fn(&(f64, f64)) -> f64| all.iter().filter(|x| !(0.15..=0.85).contains(&f(x))).count() as f64 / n;
    let (xq, xe) = (ext(&|x| x.0), ext(&|x| x.1));
    let hist = |f: &dyn Fn(&(f64, f64)) -> f64| {
        let mut h = [0usize; 10];
        for x in &all {
            h[((f(x) * 10.0) as usize).min(9)] += 1;
        }
        h.iter().map(|c| format!("{:.0}", 100.0 * *c as f64 / n)).collect::<Vec<_>>().join(" ")
    };
    println!("{} players: quickness mean {mq:.3} sd {sq:.3} beyond 0.15/0.85 {:.1}% | stamina mean {me:.3} sd {se:.3} beyond {:.1}% | correlation {corr:+.2}", all.len(), 100.0 * xq, 100.0 * xe);
    println!("quickness by tenths (%): {}", hist(&|x| x.0));
    println!("stamina   by tenths (%): {}", hist(&|x| x.1));
    for kind in ["", "quick", "stamina", "shuttle", "shifty", "leaper"] {
        let l = qualities::legs(0.5 + qualities::kind_bias(kind).0, 0.5 + qualities::kind_bias(kind).1);
        println!("kind {kind:8} centre: accel {:.2} m/s2, decel {:.2}, {:.1} s to empty, {:.1} s to refill", l.accel, l.decel, l.stamina, l.recover);
    }
    assert!((mq - 0.5).abs() < 0.06 && (me - 0.5).abs() < 0.06, "{mq} {me}");
    assert!((0.12..0.22).contains(&sq) && (0.12..0.22).contains(&se), "{sq} {se}");
    assert!(xq < 0.10 && xe < 0.10, "few extremes: {xq} {xe}");
    assert!((-0.5..0.0).contains(&corr), "mild negative correlation: {corr}");
}

#[test]
fn split_times_from_a_standstill() {
    println!("quickness -> accel m/s2, 5 m s, 10 m s, 20 m s");
    let mut ten = vec![];
    for q in [0.0, 0.15, 0.3, 0.5, 0.7, 0.85, 1.0] {
        let mut p = player(q, 0.5);
        let mut t = 0.0;
        let mut at = vec![];
        for mark in [5.0, 10.0, 20.0] {
            while (p.pos.x as f64) < mark {
                sprint(&mut p, Vec3::new(1.0, 0.0, 0.0));
                t += DT;
            }
            at.push(t);
        }
        println!("{q:4.2}: {:.2}, {:.2}, {:.2}, {:.2}", p.accel, at[0], at[1], at[2]);
        ten.push(at[1]);
    }
    assert!((ten[3] - 1.93).abs() < 0.05, "the average player's 10 m: {}", ten[3]);
    assert!(ten[0] > ten[6] + 0.3, "{ten:?}");
}
