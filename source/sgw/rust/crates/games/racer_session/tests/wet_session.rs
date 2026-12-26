// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{wet, Session, SessionOpts};
use racer_sim::world::Input;
use std::path::PathBuf;

#[test]
fn a_wet_session_holds_the_wet_roads_grip() {
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    if !tracks.is_dir() { eprintln!("skip: no {tracks:?}"); return; }
    let mk = |w: u8| Session::from_data(&tracks, &tracks, "watglen", Some(&packd.join("watglen.glue")), "Lotus", 3, SessionOpts { wet: w, ..Default::default() }).unwrap();
    let (mut dry, mut wetter) = (mk(1), mk(4));
    let p = |s: &Session, i: usize| s.player.car.integ.p[i];
    let names = dry.player.case.param_names;
    let ix = |n: &str| names.iter().position(|x| *x == n).unwrap();
    let (mux, mus) = (ix("FL\u{208a}\u{3bc}x"), ix("FL\u{208a}\u{3bc}scale"));
    let mux_dry = p(&dry, mux);
    let go = Input { throttle: 0.6, brake: 0.0, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true };
    for _ in 0..20 { dry.step(&go); wetter.step(&go); }
    assert_eq!(p(&wetter, mux).to_bits(), (mux_dry * wet::wet_mux(4)).to_bits());
    assert_eq!(p(&dry, mux).to_bits(), mux_dry.to_bits());
    let v = wetter.player.car.v;
    assert!(p(&wetter, mus) < p(&dry, mus) && (p(&wetter, mus) - wet::wet_mu(4, v)).abs() < 1e-4, "wet {} dry {} wet_mu({v}) {}", p(&wetter, mus), p(&dry, mus), wet::wet_mu(4, v));
    for (a, d) in wetter.ai.iter().zip(&dry.ai) {
        let (ms, mx) = (a.case.params.FL_mu_scale.unwrap(), a.case.params.FL_mu_x.unwrap());
        assert!(a.car.integ.p[ms] < d.car.integ.p[ms] + 1e-12 && a.car.integ.p[mx] < d.car.integ.p[mx], "AI wheels hold less grip wet");
        assert_eq!(a.car.integ.p[mx].to_bits(), (d.car.integ.p[mx] * wet::wet_mux(4)).to_bits());
    }
}
