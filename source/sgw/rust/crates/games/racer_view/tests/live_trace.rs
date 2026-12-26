// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_view::input::PlayerInput;
use racer_view::live::*;
use racer_view::track;
use std::path::PathBuf;

fn trace() -> Option<Vec<racer_sim::trace::Frame>> {
    let p = PathBuf::from(std::env::var("RACER_TRACE").ok()?);
    racer_sim::trace::read(&p).ok()
}

#[test]
fn a_trace_plays_at_the_sim_rate_and_drives_the_rig() {
    let Some(frames) = trace() else { eprintln!("no RACER_TRACE; skipped"); return };
    let mut src = TraceSource::from_time(frames, 0.0).unwrap();
    let t0 = src.time();
    let mut rig = Rig::new();
    let (inp, mut last_spin, mut spun) = (PlayerInput::default(), 0.0f32, false);
    for k in 1..=300 {
        let w = src.step(&inp).clone();
        let d = rig.update(&w, SIM_DT, None);
        assert!((w.session.t - (t0 + k as f64 * SIM_DT)).abs() < 0.5 * SIM_DT + 1e-9, "step {k}: t {} vs {}", w.session.t, t0 + k as f64 * SIM_DT);
        if w.you.v > 1.0 { assert!(d.spin < last_spin, "the wheels turn forward"); spun = true; }
        last_spin = d.spin;
        assert!(d.you.x.is_finite() && d.cam.pitch.is_finite());
    }
    assert!((src.time() - t0 - 5.0).abs() < 0.02, "5 s of steps = 5 s of session: {}", src.time() - t0);
    assert!(spun, "the car moved in the first 5 s");
}

#[test]
fn the_ground_is_under_the_car_and_lifts_the_chase_eye() {
    let (Some(frames), Ok(root)) = (trace(), std::env::var("RACER_DATA")) else { eprintln!("no RACER_TRACE / RACER_DATA; skipped"); return };
    let scene = track::load_track(&PathBuf::from(root), &std::env::var("RACER_TRACK").unwrap_or_else(|_| "monza".into()), false).unwrap();
    let g = HatGround::from_parts(&scene.main).unwrap();
    let mut src = TraceSource::from_time(frames, 20.0).unwrap();
    let mut rig = Rig::new();
    let inp = PlayerInput::default();
    let (mut n, mut worst) = (0, 0.0f64);
    for _ in 0..600 {
        let w = src.step(&inp).clone();
        let d = rig.update(&w, SIM_DT, Some(&g));
        let h = g.height(w.you.x, w.you.z, w.you.y + 1.5).expect("the road under the car");
        worst = worst.max((h - w.you.y).abs());
        let c = Rig::camera(&d, racer_view::camera::View::Chase, Some(&g));
        if let Some(r) = g.height(c.eye.x as f64, -(c.eye.z as f64), f64::INFINITY) { assert!(c.eye.y as f64 >= r + 0.45 - 1e-4, "eye {} under road {r}", c.eye.y); }
        assert!(d.you_ground_pitch.abs() <= tilt_max() + 1e-9 && d.body_pitch.abs() <= 0.11 + 1e-9);
        n += 1;
    }
    assert!(worst < 0.6, "the traced car rides on the surface (worst {worst:.2} m)");
    assert_eq!(n, 600);
}
