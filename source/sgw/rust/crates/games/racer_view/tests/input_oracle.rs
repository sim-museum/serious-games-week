// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::calib::{Ctrl, JoyMap};
use racer_view::input::*;

fn nums(s: &str) -> Vec<f64> { s.split(',').filter(|x| !x.trim().is_empty()).map(|x| x.trim().parse().unwrap()).collect() }

fn map(v: &[f64]) -> JoyMap {
    JoyMap {
        steer: Ctrl::new(v[0] as i64, v[1], v[2]), throttle: Ctrl::new(v[3] as i64, v[4], v[5]), brake: Ctrl::new(v[6] as i64, v[7], v[8]), clutch: Ctrl::new(v[9] as i64, v[10], v[11]),
        up_btn: v[12] as i64, dn_btn: v[13] as i64, clutch_btn: v[14] as i64, fullscreen_btn: 0, map_btn: 0, aidrive_btn: 0, pause_btn: 0, autoshift_btn: 0, look_left_btn: 0, look_right_btn: 0, look_back_btn: 0, deadzone: v[15], wheel_half_deg: v[16],
    }
}

#[test]
fn every_recorded_device_frame_maps_as_julia_maps_it() {
    let cases = include_str!("data/joy_cases.tsv");
    let exp = include_str!("data/joy_expected.tsv");
    let w = WheelSteer::new(450.0, 10.0).unwrap();
    let (mut n, mut moved) = (0, 0);
    for (ln, ex) in cases.lines().zip(exp.lines()) {
        let p: Vec<&str> = ln.split('\t').collect();
        let (m, axes, btns) = (map(&nums(p[0])), nums(p[1]), nums(p[2]).into_iter().map(|x| x as i64).collect::<Vec<_>>());
        let e = nums(ex);
        let dev = DeviceFrame { axes: axes.clone(), buttons: btns };
        let got = InputState::new(m.clone(), None, false).read(0.016, &Keys::default(), Some(&dev), None);
        let tol = 1e-12;
        assert!((got.steer - e[0]).abs() < tol, "frame {n} steer {} vs {}", got.steer, e[0]);
        assert!((got.throttle - e[1]).abs() < tol, "frame {n} throttle {} vs {}", got.throttle, e[1]);
        assert!((got.brake - e[2]).abs() < tol, "frame {n} brake {} vs {}", got.brake, e[2]);
        assert!((got.clutch - e[3]).abs() < tol, "frame {n} clutch {} vs {}", got.clutch, e[3]);
        assert_eq!((got.shift_up, got.shift_down), (e[4] == 1.0, e[5] == 1.0), "frame {n} shift buttons");
        let wheel = InputState::new(m.clone(), Some(w), false).read(0.016, &Keys::default(), Some(&dev), None);
        assert!((wheel.steer - e[6]).abs() < tol, "frame {n} wheel steer {} vs {}", wheel.steer, e[6]);
        if e[0].abs() > 0.01 || e[1] > 0.0 || e[2] > 0.0 || e[4] + e[5] > 0.0 { moved += 1; }
        n += 1;
    }
    assert_eq!(n, 4120);
    assert!(moved > 1000, "the frames exercise the mapping ({moved} non-trivial)");
}
