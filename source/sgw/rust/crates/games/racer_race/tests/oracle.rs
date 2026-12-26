// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_race::{input::Reader, Compat, Race};
use racer_sim::trace;
use std::collections::BTreeMap;

const SHOWN: [&str; 24] = ["lap.", "rc.prev_laps", "rc.prog", "rc.s_prev", "rc.cd_", "rc.green_t", "rc.ai_release", "rc.grid", "rc.live", "rc.bf_",
    "rc.last_lap", "rc.ai_lap_prev", "rc.ai_lapt0", "rc.ai_best", "rc.player_laps", "rc.stand_", "inc.", "bfdue.", "bfdead.", "bfnext.",
    "rc.incseq.", "rc.dsq.", "rc.nc.", "rc.lc."];

fn same(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }

pub fn run(path: &std::path::Path, track: &str, compat: Compat) -> (usize, usize, BTreeMap<String, (usize, usize, String, String)>, Race, f64) {
    let (a, b, c, d, e, _) = run_pits(path, track, compat, false);
    (a, b, c, d, e)
}

pub fn run_pits(path: &std::path::Path, track: &str, compat: Compat, pits: bool) -> (usize, usize, BTreeMap<String, (usize, usize, String, String)>, Race, f64, usize) {
    let frames = trace::read(path).unwrap();
    let mut rd = Reader::default();
    let cfg = rd.cfg(&frames[0]).unwrap();
    let nai = cfg.nai;
    let mut race = Race::new(cfg, track, compat);
    if pits { if let Some(pc) = rd.pit_cfg(&frames[0], nai) { race.enable_pits(pc); } }
    let mut bad: BTreeMap<String, (usize, usize, String, String)> = BTreeMap::new();
    let mut compared = 0usize;
    let mut mishap_frames = 0usize; let mut draws = 0usize;
    let (mut dt_frames, mut dt_served, mut prev_due0) = (0usize, 0usize, 0i64);
    let (mut restarts, mut recovers, mut respawns) = (0usize, 0usize, 0usize);
    let mut last_t = 0.0;
    for (k, f) in frames.iter().enumerate() {
        let fin = rd.frame_in(f, nai).unwrap_or_else(|e| panic!("frame {k}: {e}"));
        race.step(&fin);
        last_t = fin.t;
        let due0 = race.inc.due.get(&0).copied().unwrap_or(0);
        if race.inc.pit.0 { dt_frames += 1; }
        if due0 < prev_due0 { dt_served += 1; }
        prev_due0 = due0;
        let mine: BTreeMap<String, f64> = race.flatten().into_iter().collect();
        let theirs: BTreeMap<&str, f64> = f.names.iter().zip(&f.vals)
            .filter(|(n, _)| n.as_str() == "s.go" || n.as_str() == "s.done" || n.as_str() == "you.laps" || SHOWN.iter().any(|p| n.starts_with(p)))
            .map(|(n, v)| (n.as_str(), *v)).collect();
        for (n, v) in &theirs {
            compared += 1;
            match mine.get(*n) {
                Some(m) if same(*m, *v) => {}
                Some(m) => { let e = bad.entry(n.to_string()).or_insert((0, k, format!("{m}"), format!("{v}"))); e.0 += 1; }
                None => { let e = bad.entry(n.to_string()).or_insert((0, k, "(absent)".into(), format!("{v}"))); e.0 += 1; }
            }
        }
        for n in mine.keys() {
            if !theirs.contains_key(n.as_str()) { let e = bad.entry(format!("{n} (extra)")).or_insert((0, k, "present".into(), "(absent)".into())); e.0 += 1; }
        }
        if race.pits.is_some() {
            for (n, m) in race.pit_flatten() {
                let Some(t) = f.get(&n) else { continue };
                compared += 1;
                if !same(m, t) { let e = bad.entry(n.clone()).or_insert((0, k, format!("{m}"), format!("{t}"))); e.0 += 1; }
            }
            let pi = fin.pit.as_ref().unwrap();
            if pi.restart { restarts += 1; } if pi.recover { recovers += 1; } if pi.respawn { respawns += 1; }
            compared += 1;
            if fin.rst != (pi.recover || pi.respawn) { let e = bad.entry("s.rst (vs recover/respawn)".into()).or_insert((0, k, format!("{}", pi.recover || pi.respawn), format!("{}", fin.rst))); e.0 += 1; }
            {
                let pc = &race.pits.as_ref().unwrap().cfg;
                let mut j = 0;
                for a in &pi.ai {
                    if a.draw.is_nan() { continue; }
                    j += 1;
                    let u = f.get(&format!("dec.tape2_{j}")).unwrap_or(f64::NAN);
                    let (l, p) = (pc.practice_laps.0 + (pc.practice_laps.1 - pc.practice_laps.0) * u, pc.pause.0 + (pc.pause.1 - pc.pause.0) * u);
                    compared += 1; draws += 1;
                    if !(same(l, a.draw) || same(p, a.draw)) { let e = bad.entry("practice draw (vs the Mersenne tape)".into()).or_insert((0, k, format!("{l} or {p}"), format!("{}", a.draw))); e.0 += 1; }
                }
            }
            let o = race.pit_out.as_ref().unwrap();
            let mut mine: Vec<i64> = o.serves.clone(); mine.sort();
            let mut theirs: Vec<i64> = fin.events.iter().filter_map(|e| if let racer_race::Ev::Serve { car } = e { Some(*car) } else { None }).collect(); theirs.sort();
            compared += 1;
            if mine != theirs { let e = bad.entry("ev.serve".into()).or_insert((0, k, format!("{mine:?}"), format!("{theirs:?}"))); e.0 += 1; }
        }
        if let Some(m) = race.mishaps.as_ref() {
            let ddt = f.get("dec.ddt").unwrap_or(0.0);
            for (i, v) in m.iter().enumerate() {
                let n = format!("ai{}.mishap", i + 1);
                compared += 1;
                let t = f.get(&n).unwrap();
                let v = if *v > 0.0 { *v - ddt } else { *v };
                if !same(v, t) { let e = bad.entry(format!("{n} (start draw)")).or_insert((0, k, format!("{v}"), format!("{t}"))); e.0 += 1; }
            }
            mishap_frames += 1;
        }
        let ph = f.get("s.phase").unwrap() as usize;
        compared += 1;
        if f.syms[ph] != race.phase { let e = bad.entry("s.phase".into()).or_insert((0, k, race.phase.clone(), f.syms[ph].clone())); e.0 += 1; }
    }
    if restarts + recovers + respawns > 0 { eprintln!("restart frames {restarts}, recover frames {recovers}, respawn frames {respawns} (restart, recover and respawn all checked against the trace)"); }
    if dt_frames > 0 || dt_served > 0 { eprintln!("your drive-through: {dt_frames} frames in the pit-box stretch, {dt_served} penalty served"); }
    if draws > 0 { eprintln!("{draws} practice draws checked against the generator's tape"); }
    if mishap_frames > 0 { eprintln!("start mishaps drawn and compared on {mishap_frames} frame(s)"); }
    let ext = race.pits.as_ref().map_or(0, |p| p.ext_total);
    let ext_out = race.pits.as_ref().map_or(0, |p| p.ext_out);
    if ext_out > 0 { eprintln!("of the external pit-state changes, {ext_out} were retirements made by the stuck/wreck code (RAI_OUT)"); }
    (frames.len(), compared, bad, race, last_t, ext)
}

fn names_from_file(text: &str, order: &[(i64, f64)]) -> BTreeMap<i64, String> {
    let mut m = BTreeMap::new();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix('P') {
            let mut c = rest.split('\t');
            if let (Some(p), Some(name)) = (c.next().and_then(|p| p.parse::<usize>().ok()), c.next()) {
                if p >= 1 && p <= order.len() { m.insert(order[p - 1].0, name.to_string()); }
            }
        }
    }
    m
}

fn check_trace(path: &std::path::Path, track: &str, result: Option<&std::path::Path>, pits: bool) {
    let (n, compared, bad, race, last_t, ext) = run_pits(path, track, Compat::julia(), pits);
    eprintln!("{n} frames, {} cars, {compared} values compared, {} names with mismatches, {ext} external pit-state changes adopted", race.cfg.nai + 1, bad.len());
    if let Some(p) = race.pits.as_ref() { eprintln!("pit flow, frames in each state: {:?}", p.seen); }
    for (name, (c, k, m, t)) in &bad { eprintln!("  MISMATCH {name}: {c} frames, first at frame {k}: mine {m}, traced {t}"); }
    if let Some(rp) = result {
        let want = std::fs::read_to_string(rp).unwrap_or_else(|e| panic!("{}: {e}", rp.display()));
        let ri = race.finish.clone().or_else(|| race.left(last_t)).expect("the race neither finished nor was left");
        let nm = names_from_file(&want, &ri.order);
        let got = ri.render(track, &|id| nm.get(&id).cloned().unwrap_or_else(|| format!("?{id}")), &Compat::julia());
        if got != want { eprintln!("--- result file differs\nmine:\n{got}\nJulia:\n{want}"); }
        assert_eq!(got, want, "the race result file");
        eprintln!("result file byte-identical ({} bytes, {} rows)", want.len(), ri.order.len());
    }
    assert!(bad.is_empty(), "{} names differ from the trace", bad.len());
}

#[test]
fn traced_race_is_reproduced() {
    let Ok(p) = std::env::var("RACE_TRACE") else { eprintln!("RACE_TRACE not set: skipped"); return; };
    let path = std::path::Path::new(&p);
    if !path.exists() { eprintln!("no trace at {p}: skipped"); return; }
    let track = std::env::var("RACE_TRACK").unwrap_or_else(|_| "monza".into());
    let rp = std::env::var("RACE_RESULT").ok().map(std::path::PathBuf::from);
    check_trace(path, &track, rp.as_deref(), std::env::var("RACE_PITS").is_ok());
}

const SESSIONS: [(&str, &str); 12] = [("r2", "monza"), ("r3", "zandvoort"), ("r4", "zandvoort"), ("r5", "monza"), ("r6", "monza"), ("r7", "monza"),
    ("s2a", "monza"), ("s2c", "monza"), ("s2e", "monza"), ("s2g", "monza"), ("s2h", "monza"), ("s2i", "zandvoort")];

#[test]
fn all_traced_sessions_are_reproduced() {
    let Ok(d) = std::env::var("RACE_TRACE_DIR") else { eprintln!("RACE_TRACE_DIR not set: skipped"); return; };
    let dir = std::path::Path::new(&d);
    let mut ran = 0;
    for (name, track) in SESSIONS {
        let t = dir.join(format!("{name}.trace"));
        if !t.exists() { eprintln!("{name}: no trace, skipped"); continue; }
        let r = dir.join(format!("{name}.result"));
        eprintln!("== {name} ({track})");
        check_trace(&t, track, if r.exists() { Some(&r) } else { None }, true);
        ran += 1;
    }
    assert!(ran > 0, "no trace in {d}");
}

#[test]
fn practice_laps_are_not_counted_by_julia_and_are_by_the_fix() {
    let p = match (std::env::var("PRACTICE_TRACE"), std::env::var("RACE_TRACE_DIR")) {
        (Ok(p), _) => p,
        (_, Ok(d)) => format!("{d}/s2h.trace"),
        _ => { eprintln!("PRACTICE_TRACE / RACE_TRACE_DIR not set: skipped"); return; }
    };
    let path = std::path::Path::new(&p);
    if !path.exists() { eprintln!("no trace at {p}: skipped"); return; }
    let track = std::env::var("RACE_TRACK").unwrap_or_else(|_| "monza".into());
    let frames = trace::read(path).unwrap();
    let mut rd = Reader::default();
    let cfg = rd.cfg(&frames[0]).unwrap();
    assert!(cfg.do_qual, "the trace is not a session with a practice phase");
    let nai = cfg.nai;
    let (n, compared, bad, _race, _t) = run(path, &track, Compat::julia());
    eprintln!("{n} frames, {compared} values compared, {} names with mismatches", bad.len());
    for (name, (c, k, m, t)) in &bad { eprintln!("  MISMATCH {name}: {c} frames, first at frame {k}: mine {m}, traced {t}"); }
    assert!(bad.is_empty());
    let mut fixed = Race::new(cfg.clone(), &track, Compat::default());
    let mut julia = Race::new(cfg.clone(), &track, Compat::julia());
    let (mut crossings, mut julia_max, mut fixed_max, mut prev_ps) = (0usize, 0i64, 0i64, f64::NAN);
    for f in frames.iter() {
        let fin = rd.frame_in(f, nai).unwrap();
        fixed.step(&fin); julia.step(&fin);
        if julia.phase == "practice" {
            if !prev_ps.is_nan() && !fin.ps.is_nan() && fin.ps - prev_ps < -cfg.cl_total / 2.0 { crossings += 1; }
            julia_max = julia_max.max(julia.laps); fixed_max = fixed_max.max(fixed.laps);
        }
        if !fin.ps.is_nan() { prev_ps = fin.ps; }
    }
    eprintln!("practice phase: {crossings} line crossing(s); laps counted: Julia {julia_max}, fixed {fixed_max}");
    assert!(crossings >= 1, "the car never crossed the line in practice: the trace cannot show the bug");
    assert_eq!(julia_max, 0, "Julia counts no practice lap");
    assert!(fixed_max >= 1, "the fixed behaviour counts the lap");
}
