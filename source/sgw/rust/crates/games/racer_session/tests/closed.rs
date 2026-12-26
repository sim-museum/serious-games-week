// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{ground::Tape, Session, SessionConfig, TraceFeed};
use racer_sim::trace;
use racer_sim::world::Input;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

fn same(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }

fn skipped(n: &str) -> bool {
    ["lapdist", "lateral", "along", "ontrack", "gslt", ".spin", ".vlane"].iter().any(|s| n.ends_with(s) || n.contains(&format!("{s}_")))
}

fn subsystem(n: &str) -> Option<&'static str> {
    if n.starts_with("you.") { Some("player (you.*)") }
    else if n.starts_with("aiphys") { Some("AI physics (aiphys*)") }
    else if n.starts_with("pose") { if std::env::var("RACER_SESSION_POSES").is_ok() { Some("AI poses (pose*, the view's smoothed pose)") } else { None } }
    else if n.starts_with("ai") && n.as_bytes().get(2).map_or(false, |c| c.is_ascii_digit()) { Some("AI drivers (ai*)") }
    else if n.starts_with("rc.") || n.starts_with("lap.") || n.starts_with("inc.") || n.starts_with("bf") || n == "s.go" || n == "s.done" { Some("race bookkeeping") }
    else { None }
}

#[derive(Default)]
struct Acc { compared: u64, bad: u64, first: Option<(usize, String, f64, f64)>, bad_frames: u64, first_names: Vec<String> }

#[test]
fn closed_loop_matches_julia() {
    let spec = std::env::var("RACER_SESSION_TRACES").unwrap_or_else(|_| format!("{}/sgw/out/r3-loop:mzb=monza,wg=watglen", std::env::var("HOME").unwrap_or_default()));
    let (dir, stems) = spec.split_once(':').unwrap();
    let cap: usize = std::env::var("RACER_SESSION_FRAMES").ok().and_then(|s| s.parse().ok()).unwrap_or(usize::MAX);
    let mut ran = 0usize; let mut tot_bad = 0u64;
    for st in stems.split(',') {
        let (stem, track) = st.split_once('=').unwrap_or((st, "monza"));
        let d = Path::new(dir);
        let tp = d.join(format!("{stem}.trace")); if !tp.exists() { eprintln!("{stem}: no trace, skipped"); continue; }
        let frames = Arc::new(trace::read(&tp).unwrap());
        let tape = Tape::load(&d.join(format!("{stem}.gtape"))).unwrap();
        eprintln!("{stem}: {} frames, {} ground-tape records", frames.len(), tape.records());
        let ground: Box<dyn racer_session::Ground> = match std::env::var("RACER_SESSION_GLUE") {
            Ok(td) => Box::new(racer_session::glue_ground::GlueGround::load(Path::new(&std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| format!("{}/sgw/SAT/jrpkg/data/gamedata/tracks", std::env::var("HOME").unwrap_or_default()))),
                track, &Path::new(&td).join(format!("tabs_{track}/ground.tab")), Some(tape), std::env::var("RACER_SESSION_GLUE_FALLBACK").is_ok()).unwrap()),
            Err(_) => match std::env::var("RACER_SESSION_GLUE_PACK") {
                Ok(pd) => Box::new(racer_session::glue_ground::GlueGround::load_with(Path::new(&std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| format!("{}/sgw/SAT/jrpkg/data/gamedata/tracks", std::env::var("HOME").unwrap_or_default()))),
                    track, &Path::new(&pd).join(format!("{track}.ground.tab")), Some(tape), std::env::var("RACER_SESSION_GLUE_FALLBACK").is_ok(), true).unwrap()),
                Err(_) => Box::new(tape),
            },
        };
        let mut s = Session::new(SessionConfig { cfg_json: d.join(format!("{stem}.trace.cfg.json")), cars_json: d.join(format!("{stem}.trace.cars.json")),
            track: track.into(), ground, feed: Some(TraceFeed { frames: frames.clone() }), dt: 0.016666666666666666, free: false, args_from_trace: std::env::var("RACER_SESSION_OWN_ARGS").is_err(), walls_from_trace: std::env::var("RACER_SESSION_PURE").is_err(), glue_solids: std::env::var("RACER_SESSION_SOLIDS").is_ok(),
            build: std::env::var("RACER_SESSION_BUILD").ok().map(|pd| racer_session::BuildSource { data_root: racer_build::session::default_data_root(), tab: Some(Path::new(&pd).join(format!("{track}.ground.tab"))), laplen: None, player: "Lotus".into() }), sw: racer_session::Switches::from_env() }, Path::new(&std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/nonexistent".into()))).unwrap();
        if let Some(v) = std::env::var("RACER_SESSION_LIMP_MS").ok().and_then(|v| v.parse().ok()) { s.rc.pk.limp_ms = v; }
        eprintln!("  car build: {:?}", s.build_report());
        let syms = s.syms().to_vec();
        let mut acc: BTreeMap<&'static str, Acc> = BTreeMap::new();
        let n = frames.len().min(cap.saturating_add(1));
        let (mut ad_n, mut ad_bad, mut ad_first, mut ad_list) = (0u64, 0u64, None::<(usize, &str, f64, f64)>, Vec::<(usize, &str, f64, f64)>::new());
        for k in s.frame..n {
            let f = &frames[k];
            let g = |nm: &str| f.get(nm).unwrap_or(0.0);
            let inp = Input { throttle: g("in.throttle"), brake: g("in.brake"), steer: g("in.steer"), clutch: g("in.clutch"),
                              shift_up: g("in.shift_up") != 0.0, shift_down: g("in.shift_down") != 0.0, autoshift: g("in.autoshift") != 0.0 };
            if std::env::var("RACER_SESSION_AUTODRIVE").is_ok() {
                let a = s.autodrive_julia();
                let (nm_, mine_, tv_) = [("throttle", a.throttle, inp.throttle), ("brake", a.brake, inp.brake), ("steer", a.steer, inp.steer)].into_iter()
                    .find(|x| !same(x.1, x.2)).map(|x| (x.0, x.1, x.2)).unwrap_or(("", 0.0, 0.0));
                ad_n += 1;
                if !nm_.is_empty() { ad_bad += 1; if ad_first.is_none() { ad_first = Some((k, nm_, mine_, tv_)); } if ad_list.len() < 4 { eprintln!("    ad frame {k}: mine thr {} brk {} st {} | trace thr {} brk {} st {}", a.throttle, a.brake, a.steer, inp.throttle, inp.brake, inp.steer); } if ad_list.len() < 12 { ad_list.push((k, nm_, mine_, tv_)); } }
            }
            let mut mine: std::collections::HashMap<String, f64> = s.step(&inp).flatten(&syms).into_iter().collect();
            mine.retain(|n, _| !(n.starts_with("rc.") || n.starts_with("dec") || n.starts_with("gl.")));
            for (nm, v) in s.race.flatten() { mine.insert(nm, v); }
            let mut frame_bad: std::collections::HashSet<&'static str> = Default::default();
            for (nm, tv) in f.names.iter().zip(&f.vals) {
                let Some(sub) = subsystem(nm) else { continue };
                if skipped(nm) { continue; }
                let Some(m) = mine.get(nm) else { continue };
                let a = acc.entry(sub).or_default();
                a.compared += 1;
                if !same(*m, *tv) {
                    a.bad += 1; frame_bad.insert(sub);
                    if a.first.is_none() { a.first = Some((k, nm.clone(), *m, *tv)); }
                    if a.first.as_ref().map_or(false, |x| x.0 == k) && a.first_names.len() < 40 { a.first_names.push(format!("{nm}: {m:e} vs {tv:e}")); }
                }
            }
            for sub in frame_bad { acc.get_mut(sub).unwrap().bad_frames += 1; }
        }
        if std::env::var("RACER_SESSION_AUTODRIVE").is_ok() { eprintln!("  autodriver: {ad_n} frames, {ad_bad} differ; first {ad_first:?}; list {ad_list:?}"); if std::env::var("RACER_SESSION_STRICT").is_ok() { assert_eq!(ad_bad, 0); } }
        eprintln!("{stem} ({track}): {} frames run; stats {:?}", s.stats.frames, s.stats);
        if !s.ledger.abs.is_empty() { eprintln!("  damage ledger (AI car: sum, hits): {:?}", s.ledger.abs); }
        let gr = s.ground_report(); if !gr.is_empty() { eprintln!("  {gr}"); }
        for (sub, a) in &acc {
            eprintln!("  {sub}: {} values compared, {} differ on {} frames; first divergence {:?}", a.compared, a.bad, a.bad_frames, a.first);
            tot_bad += a.bad;
            if std::env::var("RACER_SESSION_SHOW").is_ok() { for x in &a.first_names { eprintln!("      {x}"); } }
        }
        ran += s.stats.frames;
    }
    if ran == 0 { eprintln!("no traced race found under {dir}: nothing run (RACER_SESSION_TRACES=<dir>:<stem>=<track>)"); return; }
    if std::env::var("RACER_SESSION_STRICT").is_ok() { assert_eq!(tot_bad, 0); }
}
