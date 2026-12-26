// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_phys::enginetemp::{drive_input, step, EngineSpec, ThermalState};

#[test]
fn rust_meets_the_julia_toolkit_over_a_five_minute_drive() {
    let csv = include_str!("data/enginetemp_ref.csv");
    let rows: Vec<Vec<&str>> = csv.lines().skip(1).map(|l| l.split(',').collect()).collect();
    assert_eq!(rows.len(), 3 * 301);
    let mut worst = 0.0f64;
    for case in rows.chunks(301) {
        let n = |i: usize, j: usize| case[i][j].parse::<f64>().unwrap();
        let (kr, kp) = (n(0, 1), n(0, 2));
        let s = if case[0][0] == "55" { EngineSpec::set55(kr, kp) } else { EngineSpec::set67(kr, kp) };
        let ta = 25.6;
        let mut st = if case[0][3] == "warm" { ThermalState::warm(&s) } else { ThermalState::cold(ta) };
        let dt = 1.0 / 60.0;
        let mut k = 0;
        for i in 0..18000usize {
            if i % 60 == 0 {
                let d = [(st.tc - n(k, 5)).abs(), (st.to - n(k, 6)).abs(), (st.tm - n(k, 7)).abs()];
                worst = d.iter().copied().fold(worst, f64::max);
                assert!(d.iter().all(|&x| x < 0.5), "{} kr {kr} t {}: rust {:?} julia {:?}", case[0][0], n(k, 4), st, &case[k][5..8]);
                assert!((st.fuel - n(k, 8)).abs() < 1e-3);
                k += 1;
            }
            let (rpm, thr, v) = drive_input(i as f64 * dt, s.kr);
            step(&mut st, &s, rpm, thr, v, ta, dt);
        }
        assert!((st.tc - n(300, 5)).abs() < 0.5 && (st.to - n(300, 6)).abs() < 0.5);
    }
    eprintln!("enginetemp: worst difference from the Julia toolkit {worst:.3e} C");
    assert!(worst < 1e-6, "the same equations and functions: {worst}");
}
