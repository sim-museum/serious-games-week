// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::Path;

use racer_launcher::guides::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

const DOCS: &str = "/home/user/sgw/SAT/jrpkg/data/gamedocs";
const JL: &str = "/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native/track_sections.jl";
const LAPLEN: [(&str, f64); 5] = [("nurburgring", 22835.0), ("watglen", 5430.0), ("monza", 5750.0), ("spa", 6950.0), ("zandvoort", 4260.0)];

fn sha(s: &str) -> String {
    Sha256::digest(s.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}
fn num(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn check(e: &Entry, w: &Value, what: &str, bad: &mut Vec<String>) {
    let f = |name: &str, got: Option<f64>| {
        if got != num(&w[name]) {
            Some(format!("{what}: {name} rust {got:?} python {}", w[name]))
        } else {
            None
        }
    };
    bad.extend(
        [f("entry", e.entry), f("through", e.through), f("arrive", e.arrive), f("negotiate", e.negotiate), f("exit", e.exit),
         f("s_arrive", e.s_arrive), f("s_exit", e.s_exit), f("you_entry", e.you_entry), f("you_min", e.you_min), f("you_time", e.you_time)]
            .into_iter()
            .flatten()
            .filter(|m| !m.contains("rust None python null") && !(m.contains("python null") && m.contains("rust None"))),
    );
    if w["title"].as_str() != Some(&e.title) || sha(&e.advice) != w["advice"].as_str().unwrap() || w["anchor"].as_bool() != Some(e.anchor) || w["section"].as_str() != e.section.as_deref() {
        bad.push(format!("{what}: title/advice/anchor/section differ (rust {:?} {:?} {}, python {} {})", e.title, e.section, e.anchor, w["title"], w["section"]));
    }
}

#[test]
fn the_track_guides_match_trackguide_py() {
    unsafe { std::env::set_var("SIM_RACING_DIR", std::env::temp_dir().join(format!("racer_simdir_{}", std::process::id()))) };
    let docs = Path::new(DOCS);
    if !docs.is_dir() {
        eprintln!("SKIPPED: the guide documents are not on this machine ({DOCS})");
        return;
    }
    let all: Value = serde_json::from_str(include_str!("oracle/oracle_guides.json")).unwrap();
    let (mut checked, mut bad) = (0, vec![]);
    for (track, laplen) in LAPLEN {
        let w = &all[track];
        let (lor, fs) = guide_paths(docs, track);
        let text = pdf_text(&lor.unwrap()).expect("pdftotext");
        let secs = current_sections(Path::new(JL), track, laplen, &[]);
        let want_secs: Vec<(f64, String)> = w["sections"].as_array().unwrap().iter().map(|s| (s[0].as_f64().unwrap(), s[1].as_str().unwrap().to_string())).collect();
        if secs != want_secs {
            bad.push(format!("{track}: sections differ"));
        }
        let names: Vec<String> = secs.iter().map(|s| s.1.clone()).collect();
        if sha(&text) != w["text_sha"].as_str().unwrap() {
            bad.push(format!("{track}: pdftotext output differs from the oracle's (different poppler?)"));
        }
        if guide_lap(&text) != num(&w["guide_lap"]) || replay_lap_text(&text).as_deref() != w["replay"].as_str() {
            bad.push(format!("{track}: replay lap differs"));
        }
        if fs.map(|p| sha(&fs_prose(&pdf_text(&p).unwrap()))).as_deref() != w["fs_sha"].as_str() {
            bad.push(format!("{track}: fs prose differs"));
        }
        let ent = parse_lor(&text, &names, Some(track));
        let we = w["entries"].as_array().unwrap();
        if ent.len() != we.len() {
            bad.push(format!("{track}: {} entries, python {}", ent.len(), we.len()));
            continue;
        }
        for (i, (e, x)) in ent.iter().zip(we).enumerate() {
            checked += 1;
            let mut b = vec![];
            check(e, &serde_json::json!({"entry": x["entry"], "through": x["through"], "arrive": x["arrive"], "negotiate": x["negotiate"], "exit": x["exit"],
                "title": x["title"], "advice": x["advice"], "anchor": x["anchor"], "section": x["section"]}), &format!("{track}#{i}"), &mut b);
            bad.extend(b);
        }
        for p in w["placed"].as_array().unwrap() {
            let dm = p["dm"].as_f64().unwrap();
            let time: Vec<f64> = p["time"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
            let kmh: Vec<f64> = p["kmh"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
            let lap = Lap { dist: (0..time.len()).map(|i| i as f64 * dm).collect(), time, kmh };
            let mut pe = ent.clone();
            place(&mut pe, &lap, &secs, if p["use_guide_lap"].as_bool().unwrap() { guide_lap(&text) } else { None });
            let rows = compare(&pe, &lap);
            for (i, (r, x)) in rows.iter().zip(p["rows"].as_array().unwrap()).enumerate() {
                checked += 1;
                check(r, x, &format!("{track} placed seed {} #{i}", p["seed"]), &mut bad);
            }
        }
    }
    println!("guides oracle: {checked} entries/rows compared, {} mismatches", bad.len());
    assert!(bad.is_empty(), "{}", bad.iter().take(15).cloned().collect::<Vec<_>>().join("\n"));
}
