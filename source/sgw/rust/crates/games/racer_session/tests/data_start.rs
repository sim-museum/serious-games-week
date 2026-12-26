// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::Session;
use racer_sim::world::Input;
use std::path::PathBuf;

#[test]
fn the_data_only_start_matches_the_traced_first_frames() {
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let list = std::env::var("RACER_START_TRACKS").unwrap_or_else(|_| "monza".into());
    let mut total_bad = 0;
    for track in list.split(',') {
        let fr = racer_sim::trace::read(&packd.join(format!("{track}.start.trace"))).unwrap();
        let mut s = Session::from_data(&tracks, &tracks, track, Some(&packd.join(format!("{track}.glue"))), "Lotus", 6, racer_session::SessionOpts { wet: std::env::var("RACER_WET").ok().and_then(|v| v.parse().ok()).unwrap_or(1), ..Default::default() }).unwrap();
        { let cj: serde_json::Value = serde_json::from_slice(&std::fs::read(packd.join(format!("{track}.cars.json"))).unwrap()).unwrap();
          let names: Vec<&str> = cj["cars"][0]["params"].as_str().unwrap().split('\n').collect(); let i = names.iter().position(|n| *n == "tank\u{208a}m_burn").unwrap();
          s.player.car.integ.p[i] = cj["cars"][0]["p"][i].as_f64().unwrap(); }
        eprintln!("player fields before: rpm {} gear {} gear_n {} vacc {} zref {} y {} toff {} vref_set {} gsl_set {} grounded {} t {}", s.player.car.rpm, s.player.car.gear, s.player.car.gear_n, s.player.car.vacc, s.player.car.zref, s.player.car.y, s.player.car.toff, s.player.car.vref_set, s.player.car.gsl_set, s.player.car.grounded, s.player.car.t);
        let mut first: Vec<String> = vec![]; let mut nbad = 0usize;
        for k in 0..fr.len() {
            let f = &fr[k]; let g = |n: &str| f.get(n).unwrap_or(0.0);
            let inp = Input { throttle: g("in.throttle"), brake: g("in.brake"), steer: g("in.steer"), clutch: g("in.clutch"), shift_up: g("in.shift_up") != 0.0, shift_down: g("in.shift_down") != 0.0, autoshift: g("in.autoshift") != 0.0 };
            if k == 0 {
                let p = &s.player.car.integ.p; let names = s.player.case.param_names;
                let d: Vec<String> = (0..p.len()).filter_map(|i| { let t = f.get(&format!("pq0.{}_{}", i / 64, i % 64 + 1))?; (t.to_bits() != p[i].to_bits() && !(t.is_nan() && p[i].is_nan())).then(|| format!("{}: {:?} vs {:?}", names[i], p[i], t)) }).collect();
                eprintln!("  params BEFORE the step: {} differ: {:?}", d.len(), d);
            }
            let w = s.step(&inp).clone();
            if k <= 2 || (std::env::var("RACER_DBG_K").ok().and_then(|v| v.parse::<usize>().ok()).map_or(false, |d| k + 1 >= d && k <= d + 1)) {
                { let p = &s.player.car.integ.p; let names = s.player.case.param_names;
                  let sel: Vec<String> = (0..p.len()).filter(|&i| names[i].ends_with("\u{208a}\u{3bc}scale") || names[i].ends_with("\u{208a}\u{3bc}x") || names[i].ends_with("\u{208a}kp\u{3bc}") || names[i] == "brake" || names[i] == "throttle" || names[i].ends_with("_ext") || names[i] == "CdA_scale" || names[i] == "gear" || names[i] == "clutch" || names[i] == "\u{3b4}").filter_map(|i| { let t = f.get(&format!("pq0.{}_{}", i / 64, i % 64 + 1))?; Some(format!("{}: {:?} vs {:?}{}", names[i], p[i], t, if p[i].to_bits() == t.to_bits() { "" } else { " <-- differs" })) }).collect();
                  eprintln!("  k {k}: grip parameters after my pre-step (mine vs trace): {:?}", sel); }
                let p = &s.player.car.integ.p; let names = s.player.case.param_names;
                let d: Vec<String> = (0..p.len()).filter_map(|i| { let n = names[i]; if !(n.ends_with("_ext") || n == "CdA_scale" || n.ends_with("₊μscale") || n.starts_with("zr") || n.starts_with("vr") || n.starts_with("sg")) { return None; } let t = f.get(&format!("pq0.{}_{}", i / 64, i % 64 + 1))?; (t.to_bits() != p[i].to_bits()).then(|| format!("{}: {:?} vs {:?}", n, p[i], t)) }).collect();
                eprintln!("  k {k}: prestep params differ {} {:?}", d.len(), d);
            }
            if k == 0 {
                let cj: serde_json::Value = serde_json::from_slice(&std::fs::read(packd.join(format!("{track}.cars.json"))).unwrap()).unwrap();
                let flat: Vec<f64> = cj["cars"][0]["settings"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
                let mut want = racer_phys::drive::Settings::from_flat(&flat); want.hypot_fma = false;
                let (a, b) = (format!("{:?}", want), format!("{:?}", s.player.car.set));
                eprintln!("  player settings equal: {}", a == b);
                if a != b { let (xa, xb): (Vec<&str>, Vec<&str>) = (a.split(", ").collect(), b.split(", ").collect()); for (p, q) in xa.iter().zip(&xb) { if p != q { eprintln!("     pack {p}  mine {q}"); } } }
                let p = &s.player.car.integ.p; let names = s.player.case.param_names;
                let mut d = vec![];
                for i in 0..p.len() { if let Some(t) = f.get(&format!("pq0.{}_{}", i / 64, i % 64 + 1)) { if t.to_bits() != p[i].to_bits() && !(t.is_nan() && p[i].is_nan()) { d.push(format!("{}: {:?} vs {:?}", names[i], p[i], t)); } } }
                eprintln!("  params at the step: {} differ: {:?}", d.len(), d);
                let tt: Vec<String> = (0..24).filter_map(|j| { let t = f.get(&format!("tt0_{}", j + 1))?; let z = j / 12; let r = j % 12; let (zz, w) = (r / 4, r % 4); let m = if z == 0 { s.tt.surf[w][zz] } else { s.tt.carc[w][zz] }; (m.to_bits() != t.to_bits()).then(|| format!("tt0_{}: {m:?} vs {t:?}", j + 1)) }).collect();
                eprintln!("  tyre temps after step differ: {} {:?}", tt.len(), &tt[..tt.len().min(4)]);
            }
            if k == 0 && fr.len() > 1 { let f1 = &fr[1];
                let tt: Vec<String> = (0..24).filter_map(|j| { let t = f1.get(&format!("tt0_{}", j + 1))?; let z = j / 12; let r = j % 12; let (zz, w) = (r / 4, r % 4); let m = if z == 0 { s.tt.surf[w][zz] } else { s.tt.carc[w][zz] }; (m.to_bits() != t.to_bits()).then(|| format!("tt0_{}: {m:?} vs {t:?}", j + 1)) }).collect();
                eprintln!("  TT after step 0 vs frame 1's tt0: {} differ {:?}", tt.len(), &tt[..tt.len().min(6)]);
                eprintln!("  TT initial(frame0 tt0): {:?}", (0..24).map(|j| fr[0].get(&format!("tt0_{}", j + 1))).collect::<Vec<_>>());
            }
            let syms = s.syms().to_vec();
            let flat: std::collections::HashMap<String, f64> = w.flatten(&syms).into_iter().collect();
            let mut bad = vec![];
            for (n, v) in f.names.iter().zip(&f.vals) {
                let pick = (n.starts_with("you.") && !n.starts_with("you.u_") || n.starts_with("you.u_")) || n.starts_with("aiphys") || (n.starts_with("ai") && n.as_bytes().get(2).map_or(false, |c| c.is_ascii_digit())) || n.starts_with("rc.") || n.starts_with("lap.");
                if !pick || ["lapdist", "lateral", "along", "ontrack", "gslt", ".spin", ".vlane"].iter().any(|x| n.ends_with(x)) { continue; }
                match flat.get(n) { Some(m) if m.to_bits() == v.to_bits() || (m.is_nan() && v.is_nan()) => {}, Some(m) => bad.push(format!("{n}: {m:?} vs {v:?}")), None => {} }
            }
            if k == 0 { let mut c: std::collections::BTreeMap<String, usize> = Default::default(); for b in &bad { let n = b.split(':').next().unwrap(); let pre: String = n.chars().take_while(|c| *c != '_' && *c != '.').collect::<String>() + if n.starts_with("you.u_") { ".u" } else { "" }; *c.entry(pre).or_default() += 1; } eprintln!("  frame 0 by group: {c:?}"); for b in bad.iter().filter(|b| b.starts_with("rc.") || b.starts_with("you.")).take(40) { eprintln!("    {b}"); } }
            if k < 1 || !bad.is_empty() && first.len() < 3 { eprintln!("{track} frame {k}: {} names differ {:?}", bad.len(), bad.iter().map(|b| b.split(':').next().unwrap().to_string()).collect::<Vec<_>>()); }
            if !bad.is_empty() && first.is_empty() { eprintln!("  first differing values (mine vs trace): {:?}", &bad[..bad.len().min(12)]); }
            if !bad.is_empty() { nbad += bad.len(); if first.is_empty() { first = bad.clone(); } }
        }
        eprintln!("{track}: {nbad} differing values over {} frames", fr.len());
        total_bad += nbad;
    }
    assert_eq!(total_bad, 0);
}

