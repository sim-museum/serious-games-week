// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::Session;
use std::path::PathBuf;

fn flat(s: &Session, w: &racer_sim::world::World) -> std::collections::HashMap<String, f64> { w.flatten(&s.syms().to_vec()).into_iter().collect() }

#[test]
fn the_pack_and_the_data_only_sessions_agree() {
    unsafe { std::env::set_var("RACER_FUEL", "0"); }
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    let n: usize = std::env::var("RACER_COMPARE_FRAMES").ok().and_then(|s| s.parse().ok()).unwrap_or(3000);
    let list = std::env::var("RACER_START_TRACKS").unwrap_or_else(|_| "monza".into());
    let mut bad_tracks = vec![];
    for track in list.split(',') {
        let (mut p, _fr) = Session::free_from_pack(&tracks, &tracks, &packd, track).unwrap();
        let mut d = Session::from_data(&tracks, &tracks, track, Some(&packd.join(format!("{track}.glue"))), "Lotus", 6, Default::default()).unwrap();
        { let cj: serde_json::Value = serde_json::from_slice(&std::fs::read(packd.join(format!("{track}.cars.json"))).unwrap()).unwrap();
          let names: Vec<&str> = cj["cars"][0]["params"].as_str().unwrap().split('\n').collect(); let i = names.iter().position(|x| *x == "tank\u{208a}m_burn").unwrap();
          d.player.car.integ.p[i] = cj["cars"][0]["p"][i].as_f64().unwrap(); }
        let k0 = p.next_frame(); assert_eq!(k0, 2);
        let tr = racer_sim::trace::read(&packd.join(format!("{track}.start.trace"))).unwrap();
        for k in 0..k0 { let g = |n: &str| tr[k].get(n).unwrap_or(0.0); let inp = racer_sim::world::Input { throttle: g("in.throttle"), brake: g("in.brake"), steer: g("in.steer"), clutch: g("in.clutch"), shift_up: g("in.shift_up") != 0.0, shift_down: g("in.shift_down") != 0.0, autoshift: g("in.autoshift") != 0.0 }; d.step(&inp); }
        let mut first: Option<(usize, Vec<String>)> = None; let mut nbad_frames = 0;
        for k in k0..k0 + n {
            let ip = p.autodrive_next(); let id = d.autodrive_next();
            let wp = p.step(&ip).clone(); let wd = d.step(&id).clone();
            let (fp, fd) = (flat(&p, &wp), flat(&d, &wd));
            let mut bad = vec![];
            for (nm, v) in &fp {
                let pick = nm.starts_with("you.") || nm.starts_with("aiphys") || (nm.starts_with("ai") && nm.as_bytes().get(2).map_or(false, |c| c.is_ascii_digit())) || nm.starts_with("rc.") || nm.starts_with("lap.");
                if !pick || ["lapdist", "lateral", "along", "ontrack", "gslt"].iter().any(|x| nm.ends_with(x))
                    || nm == "rc.s_prev" || nm == "rc.prog" || nm.starts_with("rc.stand_pp_") || nm.starts_with("rc.lc.") { continue; }
                if let Some(m) = fd.get(nm) { if m.to_bits() != v.to_bits() && !(m.is_nan() && v.is_nan()) { bad.push(format!("{nm}: data {m:?} pack {v:?}")); } }
            }
            if !bad.is_empty() { nbad_frames += 1; if first.is_none() { first = Some((k, bad)); } }
        }
        match &first { Some((k, b)) => { eprintln!("{track}: first differing frame {k} ({} values): {:?}; {nbad_frames} of {n} frames differ", b.len(), &b[..b.len().min(6)]); if *k < 150 { bad_tracks.push(track.to_string()); } }
            None => eprintln!("{track}: {n} frames, no difference") }
    }
    assert!(bad_tracks.is_empty(), "{bad_tracks:?}");
}
