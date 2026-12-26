// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::fx::{self, FxOptions, FxRig, Switch};
use racer_game::{tracks_dir, Driver, SessionSource};
use racer_view::input::PlayerInput;
use racer_view::live::WorldSource;
use std::path::PathBuf;

fn data() -> Option<PathBuf> {
    let d = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/SAT/jrpkg/data/gamedata"));
    (d.join("sound").exists() && d.join("Mods").exists() && d.join("tracks").exists()).then_some(d)
}

#[test]
fn the_sound_figures_follow_the_cars_fig() {
    for (k, (key, _, _)) in racer_build::field::ALL55.iter().enumerate() {
        let c = fx::sound_car55(key).unwrap_or_else(|| panic!("{key}: no Fig"));
        let x = racer_build::xply::classic55_fig(key).unwrap();
        assert_eq!(c.gears.len(), x.gears.len(), "{key}: the car's own gear count");
        assert!((c.kr - x.rev_limit / 9400.0).abs() < 1e-12, "{key}: kR is the rev limit over the Lotus' 9400");
        assert!(c.kp > 0.3 && c.kp < 1.5 && c.final_drive > 1.0, "{key}: kP {} final {}", c.kp, c.final_drive);
        assert!(fx::is_key55(key) && k < 9);
    }
    assert!(!fx::is_key55("Lotus") && !fx::is_key55("55s"));
    let w = fx::sound_car55("55s6").unwrap();
    let l = fx::sound_car55("55s0").unwrap();
    assert!(w.kr != l.kr, "two cars, two rev bands");
}

#[test]
fn the_cars_recording_comes_from_the_car_set_file() {
    let Some(d) = data() else { return };
    for k in 0..9 { assert_eq!(fx::wav55(&d, &format!("55s{k}")), Some(format!("55{k}")), "slot {k}"); }
    assert_eq!(fx::wav55(&d, "55s9"), None);
}

#[test]
fn a_1955_run_records_sound_and_the_cross_ply_force() {
    let Some(d) = data() else { return };
    let table = PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/SAT/racer/ffb/crossply_ffb_data.jl");
    if std::env::var_os("RACER_FFB_TABLE").is_none() && table.is_file() { unsafe { std::env::set_var("RACER_FFB_TABLE", &table); } }
    let s = racer_session::Session::from_data(&d, &tracks_dir(&d), "watglen", None, "55s6", 8, racer_session::SessionOpts { radial55: false, ..Default::default() }).expect("session");
    assert_eq!(s.ai.len(), 8);
    assert!(s.names().iter().all(|n| n.rsplit_once('(').is_some_and(|(_, c)| racer_build::field::car55_key(c.trim_end_matches(')')).is_some())), "{:?}", s.names());
    let mut src = SessionSource::new(s, Driver::Auto);
    let o = FxOptions { sound: Switch::Record, ffb: Switch::Record, offscreen: true, data_root: d.clone(), car: "55s6".into(), out_dir: None };
    src.fx = FxRig::build(&o, &src.session, false);
    let rig = src.fx.as_ref().expect("rig");
    assert!(rig.notes.iter().any(|n| n.contains("engine loop 556")), "{:?}", rig.notes);
    assert!(rig.notes.iter().any(|n| n.contains("kR 0.9894") && n.contains("5 gears")), "{:?}", rig.notes);
    if rig.notes.iter().any(|n| n.contains("no trail table")) { eprintln!("no trail table: the force law check is skipped"); return; }
    let inp = PlayerInput::default();
    for _ in 0..600 { src.step(&inp); }
    let st = src.fx.as_ref().unwrap().stats.clone();
    assert_eq!(st.snd_frames, 600);
    assert!(src.fx.as_ref().unwrap().notes.iter().any(|n| n.contains("8 AI voices")));
    assert!(st.rpm_max > 3000.0, "rpm {}", st.rpm_max);
    assert!(st.ffb_frames == 600 && st.ffb_nonzero > 100 && st.ffb_max > 0.01 && st.ffb_max <= 1.0, "force: {:?}", st.ffb_max);
    src.fx.as_mut().unwrap().finish();
}
