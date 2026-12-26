// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::Read;
use std::path::PathBuf;

use racer_launcher::analyser::Replay;
use racer_launcher::analysis::Analysis;
use racer_launcher::engine::{self, Curves};
use racer_launcher::graphs::*;
use racer_launcher::racegraphs::*;
use racer_launcher::scene::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

const TOL: f64 = 1.5e-4;

fn oracle() -> Value {
    let raw = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/oracle/oracle_graphs.json.gz")).unwrap();
    let mut s = String::new();
    flate2::read::GzDecoder::new(&raw[..]).read_to_string(&mut s).unwrap();
    serde_json::from_str(&s).unwrap()
}

fn fl(v: &[f64]) -> String {
    let mut h = Sha256::new();
    for x in v {
        h.update(x.to_le_bytes());
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
fn pt(v: &Value) -> Pt {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()]
}
fn rc(v: &Value) -> Rect {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap(), v[2].as_f64().unwrap(), v[3].as_f64().unwrap()]
}
fn pen(v: &Value) -> Pen {
    Pen(v[0].as_str().unwrap().to_string(), v[1].as_f64().unwrap(), v[2].as_bool().unwrap())
}
fn brush(v: &Value) -> Option<String> {
    v.as_str().map(String::from)
}
fn pts(v: &Value) -> Vec<Pt> {
    v.as_array().unwrap().iter().map(pt).collect()
}
fn named(s: &str) -> String {
    s.replace("julia racer", "Sim Racing")
}

fn ops(v: &Value) -> Vec<Op> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|o| match o["op"].as_str().unwrap() {
            "fill" => Op::Fill { r: rc(&o["r"]), col: o["col"].as_str().unwrap().into() },
            "rect" => Op::Rect { r: rc(&o["r"]), pen: pen(&o["pen"]), brush: brush(&o["brush"]) },
            "line" => Op::Line { a: pt(&o["a"]), b: pt(&o["b"]), pen: pen(&o["pen"]) },
            "point" => Op::Point { a: pt(&o["a"]), pen: pen(&o["pen"]) },
            "path" => Op::Path { pts: pts(&o["pts"]), pen: pen(&o["pen"]) },
            "ellipse" => Op::Ellipse { c: pt(&o["c"]), r: pt(&o["r"]), pen: pen(&o["pen"]), brush: brush(&o["brush"]) },
            "poly" => Op::Poly { pts: pts(&o["pts"]), pen: pen(&o["pen"]), brush: brush(&o["brush"]) },
            "text" => Op::Text { at: pt(&o["at"]), s: named(o["s"].as_str().unwrap()), pen: pen(&o["pen"]), pt: o["pt"].as_f64().unwrap(), bold: o["bold"].as_bool().unwrap() },
            "textr" => Op::TextR { r: rc(&o["r"]), flags: o["flags"].as_u64().unwrap() as u32, s: named(o["s"].as_str().unwrap()), pen: pen(&o["pen"]), bold: o["bold"].as_bool().unwrap(), pt: o["pt"].as_f64().unwrap() },
            "save" => Op::Save,
            "restore" => Op::Restore,
            "clip" => Op::Clip { r: rc(&o["r"]) },
            "translate" => Op::Translate { x: o["x"].as_f64().unwrap(), y: o["y"].as_f64().unwrap() },
            "rotate" => Op::Rotate { a: o["a"].as_f64().unwrap() },
            k => panic!("op {k}"),
        })
        .collect()
}
fn size(o: &[Op]) -> (f64, f64) {
    match &o[0] {
        Op::Fill { r, .. } => (r[2], r[3]),
        o => panic!("first op {o:?}"),
    }
}

fn ints(v: &Value) -> Vec<i64> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect()
}

fn check_ops(what: &str, p: Painter, want: &Value, bad: &mut Vec<String>, n: &mut usize) {
    let w = ops(want);
    *n += w.len();
    if let Some(d) = first_diff(&p.ops, &w, TOL) {
        bad.push(format!("{what}: {d}"));
    }
}

#[test]
fn analysis_windows_equal_the_pythons() {
    racer_data::names::force_show(Some(true));
    let Ok(dir) = std::env::var("RACER_ORACLE_REC") else {
        eprintln!("graphs oracle SKIPPED: set RACER_ORACLE_REC to a folder of recordings (the oracle's scratch copy)");
        return;
    };
    let all = oracle();
    let labels: std::collections::BTreeMap<String, String> = all["labels"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().to_string())).collect();
    let (mut bad, mut nops, mut recs) = (vec![], 0usize, 0);
    for f in all["recordings"].as_array().unwrap() {
        let name = f["file"].as_str().unwrap();
        let rep = Replay::load(&PathBuf::from(&dir).join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
        recs += 1;
        let tag = |s: &str| format!("{}: {s}", &name[7..name.len().min(40)]);
        let cums: Vec<Vec<f64>> = (0..rep.h.ncar).map(|c| rep.cum(c)).collect();
        let ch = race_chart(&rep, &labels);
        let w = &f["chart"];
        match (&ch, w.is_null()) {
            (None, true) => {}
            (Some(c), false) => {
                let mut b = |ok: bool, what: &str| {
                    if !ok {
                        bad.push(tag(&format!("chart {what}")));
                    }
                };
                b(c.names == w["names"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect::<Vec<_>>(), "names");
                b(c.nlaps as i64 == w["nlaps"].as_i64().unwrap(), "nlaps");
                b(c.grid.iter().map(|x| *x as i64).collect::<Vec<_>>() == ints(&w["grid"]), "grid");
                b(c.pos.iter().map(|p| p.iter().flat_map(|(a, b)| [*a, *b]).collect::<Vec<_>>()).collect::<Vec<_>>() == w["pos"].as_array().unwrap().iter().map(|p| p.as_array().unwrap().iter().flat_map(|q| ints(q)).collect::<Vec<_>>()).collect::<Vec<_>>(), "pos");
                b(c.lapped.iter().map(|s| s.iter().copied().collect::<Vec<_>>()).collect::<Vec<_>>() == w["lapped"].as_array().unwrap().iter().map(ints).collect::<Vec<_>>(), "lapped");
                b(c.nlapped == ints(&w["nlapped"]), "nlapped");
                b(c.status == w["status"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect::<Vec<_>>(), "status");
                b(c.done.iter().map(|x| *x as i64).collect::<Vec<_>>() == ints(&w["done"]), "done");
                b(c.cross.iter().map(|x| fl(x)).collect::<Vec<_>>() == w["cross"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect::<Vec<_>>(), "cross");
                b(c.final_.iter().map(|x| *x as i64).collect::<Vec<_>>() == ints(&w["final"]), "final");
                b(c.laps_down.iter().map(|x| *x as i64).collect::<Vec<_>>() == ints(&w["laps_down"]), "laps_down");
                b(c.race_laps == w["race_laps"].as_i64().unwrap() && c.track == w["track"].as_str().unwrap() && c.ncar as i64 == w["ncar"].as_i64().unwrap(), "race_laps/track/ncar");
                b(c.lapped_cols.iter().copied().collect::<Vec<_>>() == ints(&w["lapped_cols"]), "lapped_cols");
            }
            _ => bad.push(tag("chart presence")),
        }
        let (win, hist) = race_history(&rep);
        if win.map(|x| x as i64) != f["history"]["win"].as_i64() || hist.len() != f["history"]["hist"].as_array().unwrap().len() {
            bad.push(tag("history winner"));
        } else {
            for (h, wh) in hist.iter().zip(f["history"]["hist"].as_array().unwrap()) {
                let wv: Vec<(i64, f64)> = wh.as_array().unwrap().iter().map(|q| (q[0].as_i64().unwrap(), q[1].as_f64().unwrap())).collect();
                if *h != wv {
                    bad.push(tag("history series"));
                }
            }
        }
        let lp = lap_positions(&rep, &cums);
        if lp.iter().map(|p| p.iter().flat_map(|(a, b)| [*a, *b]).collect::<Vec<_>>()).collect::<Vec<_>>() != f["lap_positions"].as_array().unwrap().iter().map(|p| p.as_array().unwrap().iter().flat_map(|q| ints(q)).collect::<Vec<_>>()).collect::<Vec<_>>() {
            bad.push(tag("lap positions"));
        }
        let cr = crossings(&rep);
        let wcr = f["crossings"].as_array().unwrap();
        if cr.len() != wcr.len() || cr.iter().zip(wcr).any(|(a, b)| a.len() != b.as_array().unwrap().len() || a.iter().zip(b.as_array().unwrap()).any(|(x, y)| (x - y.as_f64().unwrap()).abs() > TOL)) {
            bad.push(tag("crossings"));
        }
        if lap_durations(&rep).iter().map(|d| d.len()).collect::<Vec<_>>() != f["durations"].as_array().unwrap().iter().map(|d| d.as_array().unwrap().len()).collect::<Vec<_>>() {
            bad.push(tag("durations"));
        }
        if display_names(&rep, &labels) != f["display_names"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect::<Vec<_>>() {
            bad.push(tag("display names"));
        }
        if f["ops_racechart"].is_null() {
            let mut p = Painter::new();
            draw_race_chart(&mut p, [0.0, 0.0, 820.0, 520.0], ch.as_ref(), &rep.track_name());
            assert!(!p.ops.is_empty());
        } else {
            let mut p = Painter::new();
            draw_race_chart(&mut p, [0.0, 0.0, 820.0, 520.0], ch.as_ref(), &rep.track_name());
            check_ops(&tag("race chart"), p, &f["ops_racechart"], &mut bad, &mut nops);
        }
        for (mode, key) in [(1, "ops_history"), (2, "ops_laps")] {
            let want = ops(&f[key]);
            if want.is_empty() {
                continue;
            }
            let (w, h) = size(&want);
            let mut p = Painter::new();
            draw_graph_mode(&mut p, &rep, mode, w, h);
            check_ops(&tag(key), p, &f[key], &mut bad, &mut nops);
        }
        let an = Analysis::new(rep);
        let sel_ids: Vec<Vec<i64>> = an.selected().iter().map(|l| vec![l.car as i64, l.num, l.i0 as i64, l.i1 as i64]).collect();
        if sel_ids != f["selected"].as_array().unwrap().iter().map(ints).collect::<Vec<_>>() {
            bad.push(tag(&format!("preselection {sel_ids:?}")));
        }
        let wr = f["rows"].as_array().unwrap();
        if an.rows.len() != wr.len() {
            bad.push(tag("lap list length"));
        } else {
            for (i, (r, w)) in an.rows.iter().zip(wr).enumerate() {
                let id = vec![r.lap.car as i64, r.lap.num, r.lap.i0 as i64, r.lap.i1 as i64];
                if id != ints(&w[0]) || r.name != w[1].as_str().unwrap() || r.num != w[2].as_str().unwrap() || r.time != w[3].as_str().unwrap() || an.is_hidden(i) != w[4].as_bool().unwrap() {
                    bad.push(tag(&format!("lap list row {i}")));
                }
            }
        }
        if an.hint() != f["hint"].as_str().unwrap() || an.show_ai != f["show_ai"].as_bool().unwrap() || an.show_unf != f["show_unf"].as_bool().unwrap() {
            bad.push(tag("hint / filters"));
        }
        let (_, trows) = an.times_table();
        if serde_json::to_value(&trows).unwrap() != f["times"] {
            bad.push(tag("split times"));
        }
        let sel = an.selected();
        let mut gv = GraphView::new(an.rep.h.laplen);
        let draw_g = |gv: &GraphView, key: &str, bad: &mut Vec<String>, nops: &mut usize| {
            let want = ops(&f[key]);
            let (w, h) = size(&want);
            let mut p = Painter::new();
            draw_graphs(&mut p, &sel, gv, w, h);
            check_ops(&tag(key), p, &f[key], bad, nops);
        };
        draw_g(&gv, "ops_graphs", &mut bad, &mut nops);
        gv.cursor = Some(1234.0);
        draw_g(&gv, "ops_graphs_cursor", &mut bad, &mut nops);
        gv.cursor = None;
        (gv.x0, gv.x1) = (800.0, 2400.0);
        draw_g(&gv, "ops_graphs_zoom", &mut bad, &mut nops);
        gv.reset_window();
        for (i, (k, ..)) in GRAPH_CHANNELS.iter().enumerate() {
            gv.enabled[i] = match *k {
                "throttle" | "brake" | "steer" | "glat" => false,
                "glong" | "lateral" | "rpm" => true,
                _ => gv.enabled[i],
            };
        }
        draw_g(&gv, "ops_graphs_chans", &mut bad, &mut nops);
        let mut mv = MapView::default();
        let draw_m = |mv: &MapView, key: &str, bad: &mut Vec<String>, nops: &mut usize| {
            let want = ops(&f[key]);
            let (w, h) = size(&want);
            let mut p = Painter::new();
            draw_map(&mut p, &an.rep, &sel, mv, w, h);
            check_ops(&tag(key), p, &f[key], bad, nops);
        };
        draw_m(&mv, "ops_map", &mut bad, &mut nops);
        mv.cursor_d = Some(1500.0);
        draw_m(&mv, "ops_map_cursor", &mut bad, &mut nops);
        mv.cursor_d = None;
        mv.speed_diff = true;
        draw_m(&mv, "ops_map_speed", &mut bad, &mut nops);
        mv.speed_diff = false;
        if let Some(t) = f.get("anim_t").and_then(|t| t.as_f64()) {
            mv.anim_t = Some(t);
            draw_m(&mv, "ops_map_anim", &mut bad, &mut nops);
            assert!(an.anim_len() * 0.6 > 0.0);
        }
        let want = ops(&f["ops_traction"]);
        let (w, h) = size(&want);
        let mut p = Painter::new();
        draw_traction(&mut p, &sel, w, h);
        check_ops(&tag("traction"), p, &f["ops_traction"], &mut bad, &mut nops);
    }
    let c = Curves::load();
    let mut cases = 0;
    for case in all["engine"]["cases"].as_array().unwrap() {
        cases += 1;
        let car = case["car"].as_str().unwrap();
        let gears: Vec<f64> = case["gears"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        let s = engine::summary(&c, car, &gears, case["final"].as_f64().unwrap(), case["rpm_r"].as_f64().unwrap());
        let ws = &case["summary"];
        let vf = |k: &str| -> Vec<f64> { ws[k].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect() };
        let close = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1e-9 * y.abs().max(1.0));
        let mut ok = close(&s.rpm, &vf("rpm")) && close(&s.tq, &vf("tq")) && close(&s.kw, &vf("kw"));
        ok &= close(&[s.peak_tq, s.peak_tq_rpm, s.peak_kw, s.peak_kw_rpm, s.top_kmh, s.redline, s.torque_band.0, s.torque_band.1, s.power_band.0, s.power_band.1], &[ws["peak_tq"].as_f64().unwrap(), ws["peak_tq_rpm"].as_f64().unwrap(), ws["peak_kw"].as_f64().unwrap(), ws["peak_kw_rpm"].as_f64().unwrap(), ws["top_kmh"].as_f64().unwrap(), ws["redline"].as_f64().unwrap(), ws["torque_band"][0].as_f64().unwrap(), ws["torque_band"][1].as_f64().unwrap(), ws["power_band"][0].as_f64().unwrap(), ws["power_band"][1].as_f64().unwrap()]);
        let flat: Vec<f64> = s.gear_bands.iter().flat_map(|b| [b.0, b.1, b.2, b.3]).collect();
        let wflat: Vec<f64> = ws["gear_bands"].as_array().unwrap().iter().flat_map(|b| b.as_array().unwrap().iter().map(|x| x.as_f64().unwrap())).collect();
        ok &= close(&flat, &wflat);
        if !ok {
            bad.push(format!("engine {car} numbers"));
        }
        if let Some(o) = case.get("ops") {
            let want = ops(o);
            let (w, h) = size(&want);
            let mut p = Painter::new();
            engine::draw(&mut p, car, Some(&s), w, h);
            check_ops(&format!("engine {car} {} gears", gears.len()), p, o, &mut bad, &mut nops);
        }
    }
    println!("graphs oracle: {recs} recordings, {cases} engine cases, {nops} draw calls compared, {} differences", bad.len());
    assert!(recs > 0 && nops > 1000);
    assert!(bad.is_empty(), "{}", bad.iter().take(8).cloned().collect::<Vec<_>>().join("\n"));
}
