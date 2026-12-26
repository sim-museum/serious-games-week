// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{aidrive::Steer, startpack, Session, SessionOpts};
use std::path::PathBuf;

const BYPASS_PIN: &[(&str, &str, f64, f64)] = &[("monza", "Lotus", 118.117, 107.533), ("monza", "55s0", 147.317, 137.083)];

const JULIA: &[(&str, &str, f64, f64)] = &[("monza", "Lotus", 127.600, 120.783), ("monza", "55s0", 154.933, 147.150), ("watglen", "Lotus", 91.233, 84.300),
                                           ("nurburg", "Lotus", 650.183, 637.917)];

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

struct Lap { times: Vec<f64>, dmg1: Option<(f64, f64, i64, f64)>, wrecked: Option<(f64, f64, i64)>, stuck_max: (f64, f64), recov: u32, drum: Vec<(i64, f64, f64, u8)>, peak_t: f64, seg: Vec<(i64, f64, f64, f64)>, bypass: bool }

fn run(track: &str, car: &str, pct: Option<f64>, steer: Option<&str>) -> Option<Lap> {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let dir = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/racer/start"));
    let tracks = data.join("tracks");
    if !tracks.join(track).is_dir() { eprintln!("no game data for {track}: skipped"); return None; }
    let glue = startpack::find_glue(&dir, track);
    let mut s = Session::from_data(&data, &tracks, track, glue.as_deref(), car, 0, SessionOpts { no_stall_start: true, radial55: false, ..Default::default() }).expect("session");
    s.race.cfg.laps_r = 2; s.rc.pk.race_laps = 2;
    s.aid.on = true;
    if let Some((x0, x1)) = std::env::var("RACER_AIDRIVE_KDBG").ok().and_then(|r| r.split_once(':').map(|(a, b)| (a.parse::<f64>().unwrap_or(0.0), b.parse::<f64>().unwrap_or(0.0)))) {
        let l = &s.cline; let tot = l.total;
        let pp = |x: f64| { let x_ = x.rem_euclid(tot); let p = l.pose_at(x_, l.racelane(x_)); (p.0, p.2) };
        let cc = |x: f64| { let x_ = x.rem_euclid(tot); let p = l.pose_at(x_, 0.0); (p.0, p.2) };
        let k3 = |x: f64, ll: f64| { let (p1, p2, p3) = (pp(x - ll), pp(x), pp(x + ll));
            let d = |a: (f64, f64), b: (f64, f64)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
            let cr = (p2.0 - p1.0) * (p3.1 - p1.1) - (p2.1 - p1.1) * (p3.0 - p1.0); 2.0 * cr.abs() / (d(p1, p2) * d(p2, p3) * d(p3, p1)).max(1e-6) };
        let turn = |x: f64| { let (a1, a2, b1, b2) = (cc(x - 40.0), cc(x - 20.0), cc(x + 20.0), cc(x + 40.0)); let h1 = (a2.1 - a1.1).atan2(a2.0 - a1.0); let h2 = (b2.1 - b1.1).atan2(b2.0 - b1.0); (h2 - h1).sin().atan2((h2 - h1).cos()).abs() };
        if let Some((pr, sg, pm)) = s.aid.src.as_mut() {
            let (a, b) = racer_session::aidrive::AiDrive::plan(70.0, *sg, *pm);
            let (f0, k0) = (pr.classic_floor, pr.kcap);
            eprintln!("  [kdbg] floor {} classicv {} kcap {} classick {:?} wetk {} kappa3 {} jog {} turn {}", pr.classic_floor, pr.classicv.as_ref().map_or(0, |v| v.len()), pr.kcap, pr.classick.as_ref().map(|c| c.0.len()), pr.wetk, pr.kappa3, pr.kappa3_jog, pr.kappa3_turn);
            for (nm, fl, kc) in [("full", f0, k0), ("nofloor", false, k0), ("nokcap", f0, 0.0), ("neither", false, 0.0)] {
                pr.classic_floor = fl; pr.kcap = kc;
                let (st, v) = pr.profile(&s.cline, a, b);
                let row: Vec<String> = st.iter().zip(&v).filter(|(x, _)| **x >= x0 && **x <= x1 && (**x as i64) % 10 == 0).map(|(x, v)| format!("{x:.0}:{:.0}", 3.6 * v)).collect();
                eprintln!("  [kdbg] plan {nm}: {}", row.join(" "));
            }
            pr.classic_floor = f0; pr.kcap = k0;
        }
        let mut x = x0;
        while x <= x1 { let node = [-4.0, -2.0, 0.0, 2.0, 4.0].iter().map(|d| l.curv_at((x + d).rem_euclid(tot)).abs()).fold(0.0f64, f64::max);
            let p = cc(x); eprintln!("  [kdbg] s {x:.0} xz ({:.1}, {:.1}) rl {:.2} turn {:.1} deg node {:.4} k3(20) {:.4} k3(8) {:.4}", p.0, p.1, l.racelane(x.rem_euclid(tot)), turn(x).to_degrees(), node, k3(x, 20.0), k3(x, 8.0)); x += 10.0; }
    }
    if let Some((x0, x1)) = std::env::var("RACER_AIDRIVE_LINEDBG").ok().and_then(|r| r.split_once(':').map(|(a, b)| (a.parse::<f64>().unwrap_or(0.0), b.parse::<f64>().unwrap_or(0.0)))) {
        if let Some(l) = s.ad_line.as_ref() {
            let mut row = Vec::new(); let mut x = x0;
            while x <= x1 { let p = l.pose_at(x.rem_euclid(l.total), 0.0); let (sc, lat) = racer_session::proj::project(&s.cline, p.0, p.2, None); row.push(format!("{x:.0}->{sc:.0}:{lat:.1}")); x += 20.0; }
            eprintln!("  [adline] {track}: totals ad {:.1} cline {:.1}; {}", l.total, s.cline.total, row.join(" "));
        }
    }
    let walldbg = std::env::var("RACER_AIDRIVE_WALLDBG").ok().and_then(|r| r.split_once(':').map(|(a, b)| (a.parse::<f64>().unwrap_or(0.0), b.parse::<f64>().unwrap_or(0.0))));
    if let Some((x0, x1)) = walldbg {
        let l = s.ad_fork.as_ref().or(s.ad_line.as_ref()).unwrap_or(&s.cline);
        let mut x = x0;
        while x <= x1 {
            let (sa, _) = racer_session::proj::project(l, s.cline.pose_at(x, 0.0).0, s.cline.pose_at(x, 0.0).2, None);
            let rl = l.racelane(sa); let p = l.pose_at(sa, rl); let p0 = l.pose_at(sa, 0.0);
            let (_, lat) = racer_session::proj::project(&s.cline, p.0, p.2, None); let (_, lat0) = racer_session::proj::project(&s.cline, p0.0, p0.2, None);
            let fr = s.classic_free_at(p.0, p.2);
            eprintln!("  [wall] s {x:.0} cl ({:.1},{:.1}) adl {sa:.1} rail-lat {lat0:.2} rl {rl:.2} path-lat {lat:.2} cline-rl {:.2} classic {:?}", s.cline.pose_at(x, 0.0).0, s.cline.pose_at(x, 0.0).2, s.cline.racelane(x), fr.map(|f| (f.0, (f.1 * 100.0).round() / 100.0, (f.2 * 100.0).round() / 100.0, (f.3 * 100.0).round() / 100.0, (f.4 * 100.0).round() / 100.0)));
            x += 5.0;
        }
    }
    if let Some(p) = pct { s.aid.pct = p; }
    match steer { Some("pp") => s.aid.steer = Steer::Pp, Some("old") => s.aid.steer = Steer::Old, Some("auto") => s.aid.steer = Steer::Auto, _ => {} }
    let mut dmg1 = None;
    let bypass = if s.aid.forkplan && s.ad_fork.is_some() { s.ad_fork_spans.first().copied() } else { None };
    let segr = std::env::var("RACER_AIDRIVE_SEG").ok().and_then(|r| r.split_once(':').map(|(a, b)| (a.parse::<f64>().unwrap_or(0.0), b.parse::<f64>().unwrap_or(0.0)))).or(bypass);
    let (mut seg, mut seg_in): (Vec<(i64, f64, f64, f64)>, Option<(i64, f64, f64, f64)>) = (Vec::new(), None);
    let (mut slow, mut stuck_max, mut wrecked, mut drum, mut peak_t, mut sp) = (0.0f64, (0.0f64, 0.0f64), None, Vec::new(), 0.0f64, 0.0f64);
    let cap = 60 * 60 * 25;
    let mut tail: std::collections::VecDeque<String> = Default::default();
    for n in 0..cap {
        let i = s.autodrive_next();
        s.step(&i);
        let c = &s.player.car;
        if n % 10 == 0 {
            let (sc, lat) = racer_session::proj::project(&s.cline, c.x, c.z, None);
            tail.push_back(format!("t {:.2} s {:.0} lat {:.2} v {:.1} st {:.3} thr {:.2} brk {:.2} yaw {:.3}", c.t, sc, lat, c.v, i.steer, i.throttle, i.brake, s.player.yaw()));
            if tail.len() > 48 { tail.pop_front(); }
            if let Some((x0, x1)) = walldbg { if sc >= x0 && sc <= x1 && s.race.laps == 0 {
                let fr = s.classic_free_at(c.x, c.z);
                eprintln!("    [wallcar] {} classic {:?} dmg {:.3}", tail.back().unwrap(), fr.map(|f| (f.0, (f.1 * 100.0).round() / 100.0, (f.2 * 100.0).round() / 100.0, (f.3 * 100.0).round() / 100.0, (f.4 * 100.0).round() / 100.0)), s.pre.damage.iter().sum::<f64>() + s.pre.engine);
            } }
            if let Some((t0, t1)) = std::env::var("RACER_AIDRIVE_TRACE_AT").ok().and_then(|r| r.split_once(':').map(|(a, b)| (a.parse::<f64>().unwrap_or(0.0), b.parse::<f64>().unwrap_or(0.0)))) {
                if c.t >= t0 && c.t <= t1 { eprintln!("    at {}", tail.back().unwrap()); }
            }
        }
        if s.race.go && !s.race.done {
            slow = if c.v.abs() < 1.0 { slow + 1.0 / 60.0 } else { 0.0 };
            if slow > stuck_max.0 { stuck_max = (slow, s.race.s_prev); }
        }
        if s.wreck.active && wrecked.is_none() {
            wrecked = Some((c.t, s.race.s_prev, s.race.laps + 1));
            if std::env::var("RACER_AIDRIVE_TRACE").is_ok() { for l in &tail { eprintln!("    {l}"); } }
            break;
        }
        if let Some(t) = s.x55.as_ref().and_then(|x| x.drums()) {
            peak_t = peak_t.max(t);
            if sp < 1314.0 && s.race.s_prev >= 1314.0 && s.race.s_prev < 1400.0 { drum.push((s.race.laps + 1, c.t, (t * 10.0).round() / 10.0, racer_view_lamp(t))); }
        }
        if let Some((x0, x1)) = segr {
            let (x, t, v) = (s.race.s_prev, c.t, 3.6 * c.v);
            if let Some(g) = seg_in.as_mut() { if v < g.2 { g.2 = v; g.3 = x; } }
            if seg_in.is_some() && (x >= x1 || x < sp - 100.0) { let g = seg_in.take().unwrap(); seg.push((g.0, ((t - g.1) * 1000.0).round() / 1000.0, (g.2 * 10.0).round() / 10.0, g.3.round())); }
            if seg_in.is_none() && sp < x0 && x >= x0 && x < x1 { seg_in = Some((s.race.laps + 1, t, v, x)); }
        }
        sp = s.race.s_prev;
        let dm = s.pre.damage.iter().sum::<f64>() + s.pre.engine;
        if dm >= 0.01 && dmg1.is_none() { dmg1 = Some(((c.t * 100.0).round() / 100.0, s.race.s_prev.round(), s.race.laps + 1, (dm * 1000.0).round() / 1000.0)); }
        if s.race.done { break; }
    }
    Some(Lap { times: s.race.player_laps.clone(), dmg1, wrecked, stuck_max, recov: s.ad_recoveries, drum, peak_t, seg, bypass: bypass.is_some() })
}

fn racer_view_lamp(t: f64) -> u8 { if t <= 400.0 { 1 } else if t < 450.0 { 2 } else { 3 } }

#[test]
fn the_ai_drive_laps_each_track_clean_and_within_five_percent_of_julia() {
    let cases = std::env::var("RACER_AIDRIVE_CASES").unwrap_or_else(|_| "monza:Lotus,monza:55s0,nurburg:Lotus,watglen:Lotus".into());
    let mut bad = Vec::new();
    for case in cases.split(',').filter(|c| !c.is_empty()) {
        let f: Vec<&str> = case.split(':').collect();
        let (track, car, pct) = (f[0], f.get(1).copied().unwrap_or("Lotus"), f.get(2).and_then(|p| p.parse::<f64>().ok()));
        let steer = f.get(3).copied();
        let Some(r) = run(track, car, pct, steer) else { continue };
        let jl = JULIA.iter().find(|j| j.0 == track && j.1 == car);
        let line = format!("  {track} {car} pct {pct:?} steer {steer:?}: laps {:?} s, Julia {:?}; wreck {:?}; longest stop {:.1} s at s {:.0}; recoveries {}; first damage (t, s, lap, sum) {:?}; drums at s 1314 (lap, t, C, lamp) {:?}, peak {:.0} C{}",
                  r.times.iter().map(|t| (t * 1000.0).round() / 1000.0).collect::<Vec<_>>(), jl.map(|j| (j.2, j.3)), r.wrecked, r.stuck_max.0, r.stuck_max.1, r.recov, r.dmg1, r.drum, r.peak_t,
                           if r.seg.is_empty() { String::new() } else { format!("; segment (lap, s, min km/h, at s) {:?}", r.seg) });
        if let Ok(o) = std::env::var("RACER_AIDRIVE_OUT") { use std::io::Write; if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(o) { let _ = writeln!(f, "{line}"); } }
        eprintln!("{line}");
        if let Some(w) = r.wrecked { bad.push(format!("{case}: wrecked in lap {} at t {:.1} s {:.0}", w.2, w.0, w.1)); }
        if r.stuck_max.0 > 5.0 { bad.push(format!("{case}: stopped {:.1} s at s {:.0}", r.stuck_max.0, r.stuck_max.1)); }
        if r.recov > 0 { bad.push(format!("{case}: {} stuck recoveries", r.recov)); }
        if let Some(d) = r.dmg1 { bad.push(format!("{case}: damage {:.3} at t {:.2} s {:.0} lap {}", d.3, d.0, d.1, d.2)); }
        if r.bypass {
            if r.seg.len() < 2 { bad.push(format!("{case}: the bypass measured in {} of 2 laps", r.seg.len())); }
            for g in &r.seg { if g.2 < 150.0 { bad.push(format!("{case}: lap {} {:.0} km/h at s {:.0} on the bypass", g.0, g.2, g.3)); } }
        }
        if r.times.len() < 2 { bad.push(format!("{case}: {} of 2 laps done", r.times.len())); }
        if let Some(j) = jl {
            for (k, (&rt, jt)) in r.times.iter().zip([j.2, j.3]).enumerate() {
                let off = rt / jt - 1.0;
                if jt.is_finite() && (off > 0.05 || (off < -0.05 && !r.bypass)) { bad.push(format!("{case}: lap {} {rt:.2} s vs Julia {jt:.2} s ({:+.1} %)", k + 1, 100.0 * (rt / jt - 1.0))); }
            }
        }
        if r.bypass {
            match BYPASS_PIN.iter().find(|b| b.0 == track && b.1 == car) {
                Some(b) => {
                    for (k, (&rt, pt)) in r.times.iter().zip([b.2, b.3]).enumerate() {
                        if (rt / pt - 1.0).abs() > 0.03 {
                            bad.push(format!("{case}: lap {} {rt:.2} s vs the R-21b pin {pt:.2} s ({:+.1} %)", k + 1, 100.0 * (rt / pt - 1.0)));
                        }
                    }
                }
                None => bad.push(format!("{case}: a bypass lap with no R-21b pin (add its times to BYPASS_PIN)")),
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
