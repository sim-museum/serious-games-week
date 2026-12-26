// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::camera::{self, CarPose, View};
use crate::input::{PlayerInput, MAXSTEER_RAD};
use crate::meshbuild::Part;
use bevy::math::{Quat, Vec3};
use racer_data::trihat::{Tri, TriangleHAT};
use racer_sim::trace::Frame;
use racer_sim::world::World;

pub const SIM_HZ: f64 = 60.0;
pub const SIM_DT: f64 = 1.0 / SIM_HZ;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HudNotes { pub steady: Option<String>, pub brief: Option<String>, pub instant: bool }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct People { pub drivers: Vec<(usize, String, Option<(u8, u8, u8)>)>, pub mine: Option<(u8, u8, u8)> }

pub trait WorldSource {
    fn people(&self) -> Option<People> { None }
    fn notes(&self) -> HudNotes { HudNotes::default() }
    fn can_pause(&self) -> bool { false }
    fn step(&mut self, input: &PlayerInput) -> &World;
    fn finished(&self) -> bool { false }
    fn hot_key(&mut self, _name: &str) {}
    fn keys(&mut self, _keys: &crate::input::Keys) {}
    fn quit(&self) -> bool { false }
    fn owns_esc(&self) -> bool { false }
    fn hold_tick(&mut self) {}
    fn replay_heading(&self) -> Option<f64> { None }
    fn replays(&self) -> bool { self.replay_heading().is_some() }
    fn focus_drive(&self) -> Option<FocusDrive> { None }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FocusDrive { pub steer: f64, pub rpm: f64, pub gear: i64, pub v: f64,
    pub auto: bool,
    pub engine_c: Option<(f64, f64)> }

pub struct TraceSource { frames: Vec<Frame>, t0: f64, n: u64, idx: usize, world: World }

impl TraceSource {
    pub fn new(frames: Vec<Frame>) -> Result<TraceSource, String> { TraceSource::from_time(frames, f64::NEG_INFINITY) }
    pub fn from_time(frames: Vec<Frame>, t: f64) -> Result<TraceSource, String> {
        let first = frames.first().and_then(|f| f.get("s.t")).ok_or("empty trace")?;
        let t0 = first.max(t);
        let idx = crate::frames::nearest(&frames, t0).ok_or("empty trace")?;
        let world = World::from_frame(&frames[idx])?;
        Ok(TraceSource { frames, t0, n: 0, idx, world })
    }
    pub fn time(&self) -> f64 { self.world.session.t }
    pub fn frames(&self) -> &[Frame] { &self.frames }
    pub fn index(&self) -> usize { self.idx }
}

impl WorldSource for TraceSource {
    fn step(&mut self, _input: &PlayerInput) -> &World {
        self.n += 1;
        let t = self.t0 + self.n as f64 * SIM_DT;
        if let Some(i) = crate::frames::nearest(&self.frames, t) {
            if i != self.idx {
                if let Ok(w) = World::from_frame(&self.frames[i]) { self.world = w; self.idx = i; }
            }
        }
        &self.world
    }
    fn finished(&self) -> bool { self.idx + 1 >= self.frames.len() }
}

pub trait Ground { fn height(&self, x: f64, z: f64, ref_y: f64) -> Option<f64>; }

pub struct HatGround(pub TriangleHAT);

const VERTICAL: [&str; 7] = ["wiref_s", "hayba_s", "hayba_t", "hayba_e", "armco_s", "armco_t", "armco_e"];

impl HatGround {
    pub fn from_parts(parts: &[Part]) -> Result<HatGround, String> {
        let mut tris = Vec::new();
        for p in parts {
            if VERTICAL.contains(&p.tex.to_lowercase().as_str()) { continue; }
            for t in p.pos.chunks_exact(3) {
                let g = |v: [f32; 3]| [v[0] as f64, v[1] as f64, -(v[2] as f64)];
                tris.push(Tri { a: g(t[0]), b: g(t[1]), c: g(t[2]) });
            }
        }
        Ok(HatGround(TriangleHAT::new(tris, 20.0)?))
    }
}
impl Ground for HatGround {
    fn height(&self, x: f64, z: f64, ref_y: f64) -> Option<f64> {
        let (h, _, ok) = self.0.hat3d(x, z, ref_y);
        ok.then_some(h)
    }
}

pub const SUSP_GAIN: f64 = 0.9;
pub const CAM_TILT_TAU: f64 = 0.05;
pub const TILT_REF_UP: f64 = 1.5;
pub fn tilt_max() -> f64 { 25f64.to_radians() }
pub const SPIN_R: f64 = 0.33;

pub fn terrain_pitch(g: &dyn Ground, x: f64, y: f64, z: f64, th: f64) -> Option<f64> {
    let l = 1.5;
    let (fx, fz) = (th.cos(), th.sin());
    let r = y + TILT_REF_UP;
    let (hf, hr) = (g.height(x + fx * l, z + fz * l, r)?, g.height(x - fx * l, z - fz * l, r)?);
    Some((hf - hr).atan2(2.0 * l).clamp(-tilt_max(), tilt_max()))
}
pub fn terrain_roll(g: &dyn Ground, x: f64, y: f64, z: f64, th: f64) -> Option<f64> {
    let l = 1.3;
    let (lx, lz) = (-th.sin(), th.cos());
    let r = y + TILT_REF_UP;
    let (hl, hr) = (g.height(x + lx * l, z + lz * l, r)?, g.height(x - lx * l, z - lz * l, r)?);
    Some((hl - hr).atan2(2.0 * l).clamp(-tilt_max(), tilt_max()))
}

#[derive(Clone, Debug)]
pub struct Drawn {
    pub you: CarPose,
    pub you_ground_pitch: f64,
    pub you_ground_roll: f64,
    pub body_pitch: f64,
    pub body_roll: f64,
    pub steer: f32,
    pub spin: f32,
    pub cam: CarPose,
    pub ai: Vec<(CarPose, f32)>,
    pub steer_in: f64,
    pub rpm: f64,
    pub peak_rpm: f64,
    pub lever: (f32, f32),
    pub rep_heading: Option<f64>,
    pub wheels_off: [bool; 4],
    pub loose: Vec<(usize, [f64; 3], f64)>,
    pub pitin: Option<[f64; 3]>,
    pub focus: usize,
}

pub fn extrapolate_pose(cur: &CarPose, prev: &CarPose, f: f64, dt: f64) -> CarPose {
    if f <= 0.0 || (cur.x - prev.x).hypot(cur.z - prev.z) > TELEPORT_VMAX * dt { return *cur; }
    let wrap = |a: f64| (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
    CarPose { x: cur.x + (cur.x - prev.x) * f, y: cur.y + (cur.y - prev.y) * f, z: cur.z + (cur.z - prev.z) * f,
              theta: cur.theta + wrap(cur.theta - prev.theta) * f, pitch: cur.pitch, roll: cur.roll }
}
pub const TELEPORT_VMAX: f64 = 150.0;

impl Drawn {
    pub fn extrapolated(&self, prev: &Drawn, f: f64) -> Drawn {
        let mut d = self.clone();
        if f <= 0.0 { return d; }
        d.you = extrapolate_pose(&self.you, &prev.you, f, SIM_DT);
        let was = if prev.focus == self.focus { Some(prev.cam) } else if self.focus == 0 { Some(prev.you) } else { prev.ai.get(self.focus - 1).map(|a| a.0) };
        d.cam = was.map_or(self.cam, |w| extrapolate_pose(&self.cam, &w, f, SIM_DT));
        for (i, a) in d.ai.iter_mut().enumerate() {
            if let Some(p) = prev.ai.get(i) { a.0 = extrapolate_pose(&self.ai[i].0, &p.0, f, SIM_DT); a.1 += (self.ai[i].1 - p.1) * f as f32; }
        }
        d.spin += (self.spin - prev.spin) * f as f32;
        d
    }
    pub fn car_rot(&self) -> Quat { camera::body_rot(self.you.theta, self.you_ground_pitch, self.you_ground_roll) }
    pub fn body_rot(&self) -> Quat { Quat::from_rotation_z(self.body_pitch as f32) * Quat::from_rotation_x(self.body_roll as f32) }
    pub fn wheel_steer_rot(&self) -> Quat { Quat::from_rotation_y(self.steer) }
}

#[derive(Clone, Debug, Default)]
pub struct Rig {
    pitch_ter: f64, roll_ter: f64, cam_pitch: f64, cam_roll: f64,
    spin: f64, ai_spin: Vec<f64>, ai_prev: Vec<(f64, f64, f64)>, started: bool,
    pub peak_rpm: f64,
    lever: (f32, f32),
    pub focus: Option<FocusDrive>,
    focus_peak: f64, focus_lever: (f32, f32), focus_car: usize,
}

impl Rig {
    pub fn new() -> Rig { Rig::default() }

    pub fn update(&mut self, w: &World, dt: f64, ground: Option<&dyn Ground>) -> Drawn {
        let y = &w.you;
        self.peak_rpm = self.peak_rpm.max(y.rpm);
        let gear = std::env::var("RV_LEVER_GEAR").ok().and_then(|v| v.parse::<i64>().ok()).unwrap_or(y.gear);
        self.lever = if self.started { crate::interior::shift_step(self.lever, gear, if dt > 1e-4 { dt as f32 } else { SIM_DT as f32 }) } else { crate::interior::shift_target(gear) };
        let focus = self.focus.filter(|_| w.view.focus >= 1);
        if let Some(f) = focus {
            if self.focus_car != w.view.focus { self.focus_car = w.view.focus; self.focus_peak = 0.0; self.focus_lever = crate::interior::shift_target(f.gear); }
            self.focus_peak = self.focus_peak.max(f.rpm);
            self.focus_lever = crate::interior::shift_step(self.focus_lever, f.gear, if dt > 1e-4 { dt as f32 } else { SIM_DT as f32 });
        } else { self.focus_car = 0; }
        let (tp, tr) = match ground {
            Some(g) => (terrain_pitch(g, y.x, y.y, y.z, y.theta).unwrap_or(0.0), terrain_roll(g, y.x, y.y, y.z, y.theta).unwrap_or(0.0)),
            None => (y.pitch, y.roll),
        };
        if !self.started { self.pitch_ter = tp; self.roll_ter = tr; self.cam_pitch = y.pitch; self.cam_roll = y.roll; self.started = true; }
        let k = (dt * 6.0).min(1.0);
        self.pitch_ter += (tp - self.pitch_ter) * k;
        self.roll_ter += (tr - self.roll_ter) * k;
        let body_pitch = ((y.pitch - self.pitch_ter) * SUSP_GAIN).clamp(-0.11, 0.11);
        let body_roll = ((y.roll - self.roll_ter) * SUSP_GAIN).clamp(-0.10, 0.10);
        let a = 1.0 - (-(if dt > 1e-4 { dt } else { SIM_DT }) / CAM_TILT_TAU).exp();
        self.cam_pitch += ((self.pitch_ter + body_pitch) - self.cam_pitch) * a;
        self.cam_roll += ((self.roll_ter + body_roll) - self.cam_roll) * a;
        self.spin -= y.v * dt / SPIN_R;
        if self.ai_spin.len() != w.poses.len() { self.ai_spin = vec![0.0; w.poses.len()]; self.ai_prev.clear(); }
        for (k, p) in w.poses.iter().enumerate() {
            if let Some(&(px, py, pz)) = self.ai_prev.get(k) {
                let d = ((p.x - px).powi(2) + (p.y - py).powi(2) + (p.z - pz).powi(2)).sqrt();
                if d < 5.0 { self.ai_spin[k] -= d / SPIN_R; }
            }
        }
        self.ai_prev = w.poses.iter().map(|p| (p.x, p.y, p.z)).collect();
        Drawn {
            you: CarPose { x: y.x, y: y.y, z: y.z, theta: y.theta, pitch: self.pitch_ter, roll: self.roll_ter },
            you_ground_pitch: self.pitch_ter, you_ground_roll: self.roll_ter, body_pitch, body_roll,
            steer: (w.input.steer * MAXSTEER_RAD) as f32, spin: self.spin as f32,
            cam: match w.view.focus.checked_sub(1).and_then(|k| w.poses.get(k)) { Some(p) => CarPose { x: p.x, y: p.y, z: p.z, theta: p.yaw, pitch: p.pitch, roll: p.roll }, None => CarPose { x: y.x, y: y.y, z: y.z, theta: y.theta, pitch: self.cam_pitch, roll: self.cam_roll } },
            steer_in: focus.map_or(w.input.steer, |f| f.steer), rpm: focus.map_or(y.rpm, |f| f.rpm), peak_rpm: if focus.is_some() { self.focus_peak } else { self.peak_rpm },
            lever: if focus.is_some() { self.focus_lever } else { self.lever }, rep_heading: None, wheels_off: w.view.wheels_off, loose: w.view.loose_wheels.clone(), pitin: w.view.pitin, focus: w.view.focus,
            ai: w.poses.iter().enumerate().map(|(k, p)| (CarPose { x: p.x, y: p.y, z: p.z, theta: p.yaw, pitch: p.pitch, roll: p.roll }, self.ai_spin[k] as f32)).collect(),
        }
    }

    pub fn camera(d: &Drawn, view: View, ground: Option<&dyn Ground>) -> camera::Cam {
        if let Some(psi) = d.rep_heading { return camera::replay(view, &d.cam, psi); }
        let road = match (view, ground) {
            (View::Chase, Some(g)) => {
                let c = camera::chase(&d.cam, None);
                g.height(c.eye.x as f64, -(c.eye.z as f64), f64::INFINITY).map(|h| h as f32)
            }
            _ => None,
        };
        camera::camera(view, &d.cam, road)
    }
}

pub fn eye_of(c: &camera::Cam) -> Vec3 { c.eye }

#[cfg(test)]
mod tests {
    #[test]
    fn the_camera_does_not_slide_from_the_last_car_after_a_c() {
        let base = Rig::new().update(&World::empty(2), SIM_DT, None);
        let prev = Drawn { cam: pose(0.0, 0.0), focus: 1, ai: vec![(pose(0.0, 0.0), 0.0), (pose(1.0, 0.0), 0.0)], ..base.clone() };
        let cur = Drawn { cam: pose(2.0, 0.0), focus: 2, ai: vec![(pose(0.0, 0.0), 0.0), (pose(2.0, 0.0), 0.0)], ..base.clone() };
        let d = cur.extrapolated(&prev, 0.5);
        assert_eq!((d.cam.x, d.ai[1].0.x), (2.5, 2.5), "the eye moves on with the car now followed, not from the other car, not left behind");
        let same = Drawn { focus: 2, cam: pose(1.0, 0.0), ..prev.clone() };
        assert_eq!(cur.extrapolated(&same, 0.5).cam.x, 2.5, "the same car: moved on half a tick");
    }

    use super::*;
    use std::sync::Arc;

    fn pose(x: f64, theta: f64) -> CarPose { CarPose { x, y: 1.0, z: 0.0, theta, pitch: 0.0, roll: 0.0 } }

    #[test]
    fn the_followed_cars_cockpit_takes_its_own_controls() {
        let mut w = World::empty(2);
        w.input.steer = 0.25; w.you.rpm = 4000.0; w.you.gear = 2;
        let mut rig = Rig::new();
        rig.focus = Some(FocusDrive { steer: -0.5, rpm: 8000.0, gear: 4, v: 60.0, auto: true, engine_c: None });
        let d = rig.update(&w, SIM_DT, None);
        assert_eq!((d.focus, d.steer_in, d.rpm), (0, 0.25, 4000.0), "the camera on you: your own");
        w.view.focus = 2;
        let d = rig.update(&w, SIM_DT, None);
        assert_eq!((d.focus, d.steer_in, d.rpm, d.peak_rpm), (2, -0.5, 8000.0, 8000.0));
        assert_eq!(d.lever, crate::interior::shift_target(4), "its lever stands in its gear from the first frame");
        rig.focus = None;
        let d = rig.update(&w, SIM_DT, None);
        assert_eq!((d.steer_in, d.rpm), (0.25, 4000.0), "no controls offered: your own");
    }

    #[test]
    fn between_ticks_a_car_moves_on_along_its_last_step() {
        let (a, b) = (pose(10.0, 0.0), pose(11.0, 0.0));
        assert!((extrapolate_pose(&b, &a, 0.5, SIM_DT).x - 11.5).abs() < 1e-12);
        assert_eq!(extrapolate_pose(&b, &a, 0.0, SIM_DT).x, 11.0);
        let mut drawn = Vec::new();
        let mut prev = pose(0.0, 0.0);
        let (mut tick_t, mut cur) = (0.0f64, pose(0.0, 0.0));
        for k in 0..288 {
            let t = k as f64 / 144.0;
            while tick_t + SIM_DT <= t + 1e-12 { prev = cur; tick_t += SIM_DT; cur = pose(60.0 * tick_t, 0.0); }
            drawn.push(extrapolate_pose(&cur, &prev, (t - tick_t) / SIM_DT, SIM_DT).x);
        }
        let steps: Vec<f64> = drawn.windows(2).skip(4).map(|p| p[1] - p[0]).collect();
        assert!(steps.iter().all(|s| (s - 60.0 / 144.0).abs() < 1e-9), "even steps: {:?}", &steps[..8]);
    }

    #[test]
    fn a_teleport_is_not_extrapolated_and_the_heading_wraps() {
        assert_eq!(extrapolate_pose(&pose(500.0, 0.0), &pose(0.0, 0.0), 0.5, SIM_DT).x, 500.0);
        let t = extrapolate_pose(&pose(1.0, -3.1), &pose(1.0, 3.1), 1.0, SIM_DT).theta;
        assert!((t - (-3.1 + (2.0 * std::f64::consts::PI - 6.2))).abs() < 1e-9, "{t}");
    }

    struct Flat(f64);
    impl Ground for Flat { fn height(&self, _: f64, _: f64, _: f64) -> Option<f64> { Some(self.0) } }
    struct Slope;
    impl Ground for Slope { fn height(&self, x: f64, z: f64, _: f64) -> Option<f64> { Some(0.1 * x + 0.05 * z) } }

    fn world(v: f64, pitch: f64, roll: f64, steer: f64) -> World {
        let mut names: Vec<String> = vec!["s.t", "s.phase", "s.go", "s.done", "s.rst", "in.throttle", "in.brake", "in.steer", "in.clutch", "in.shift_up", "in.shift_down", "in.autoshift",
            "lap.last", "lap.best", "lap.t0", "lap.finpos", "wreck.wrecked", "wreck.airborne"].into_iter().map(String::from).collect();
        let mut vals: Vec<f64> = vec![1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, steer, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        for f in ["gear", "zref", "zr_prev_1", "zr_prev_2", "zr_prev_3", "zr_prev_4", "x", "y", "z", "θ", "v", "t", "rpm", "gear_n", "lapdist", "laps", "lateral", "along", "ontrack", "pitch", "roll", "vacc", "heave", "rh_1", "rh_2", "rh_3", "rh_4", "grounded", "toff", "vref", "vref_set", "gsl_1", "gsl_2", "gsl_set", "gslt"] {
            names.push(format!("you.{f}"));
            vals.push(match f { "v" => v, "pitch" => pitch, "roll" => roll, "y" => 0.0, _ => 0.0 });
        }
        let fr = Frame { names: Arc::new(names), vals, syms: Arc::new(vec!["race".into()]) };
        World::from_frame(&fr).unwrap()
    }

    #[test]
    fn wheels_spin_with_the_road_speed_and_steer_with_the_input() {
        let mut r = Rig::new();
        let w = world(33.0, 0.0, 0.0, 0.5);
        let mut d = r.update(&w, SIM_DT, None);
        for _ in 0..59 { d = r.update(&w, SIM_DT, None); }
        assert!((d.spin as f64 + 100.0).abs() < 1e-2, "spin {}", d.spin);
        assert!((d.steer - 0.15).abs() < 1e-6, "steer {}", d.steer);
    }
    #[test]
    fn the_body_rocks_on_its_springs_over_the_ground_tilt() {
        let mut r = Rig::new();
        let g = Slope;
        let tilt = (0.1f64).atan();
        let w = world(0.0, tilt + 0.05, 0.0, 0.0);
        let mut d = r.update(&w, SIM_DT, Some(&g));
        for _ in 0..120 { d = r.update(&w, SIM_DT, Some(&g)); }
        assert!((d.you_ground_pitch - tilt).abs() < 1e-3, "ground pitch {} vs {tilt}", d.you_ground_pitch);
        assert!((d.body_pitch - 0.05 * SUSP_GAIN).abs() < 1e-3, "body pitch {}", d.body_pitch);
    }
    #[test]
    fn the_cockpit_tilt_is_a_low_pass() {
        let mut r = Rig::new();
        let g = Flat(0.0);
        let w0 = world(0.0, 0.0, 0.0, 0.0);
        r.update(&w0, SIM_DT, Some(&g));
        let w1 = world(0.0, 0.1, 0.0, 0.0);
        let mut d = r.update(&w1, SIM_DT, Some(&g));
        let a = 1.0 - (-SIM_DT / CAM_TILT_TAU).exp();
        assert!((d.cam.pitch - 0.09 * a).abs() < 1e-9, "one step {} vs {}", d.cam.pitch, 0.09 * a);
        for _ in 0..30 { d = r.update(&w1, SIM_DT, Some(&g)); }
        assert!((d.cam.pitch - 0.09).abs() < 1e-3);
    }
    #[test]
    fn the_chase_eye_is_lifted_over_a_rising_road() {
        let r = Rig::new();
        let w = world(0.0, 0.0, 0.0, 0.0);
        let mut rr = Rig::new();
        let d = rr.update(&w, SIM_DT, None);
        let low = Rig::camera(&d, View::Chase, Some(&Flat(0.0)));
        assert!((low.eye.y - 1.93).abs() < 1e-5, "free eye {}", low.eye.y);
        let hi = Rig::camera(&d, View::Chase, Some(&Flat(2.0)));
        assert!((hi.eye.y - 2.45).abs() < 1e-5, "eye held at road + 0.45: {}", hi.eye.y);
    }
    #[test]
    fn terrain_tilt_reads_slope_and_bank() {
        let p = terrain_pitch(&Slope, 0.0, 0.0, 0.0, 0.0).unwrap();
        assert!((p - 0.1f64.atan()).abs() < 1e-9);
        let p = terrain_pitch(&Slope, 0.0, 0.0, 0.0, std::f64::consts::FRAC_PI_2).unwrap();
        assert!((p - 0.05f64.atan()).abs() < 1e-9);
        let r = terrain_roll(&Slope, 0.0, 0.0, 0.0, 0.0).unwrap();
        assert!((r - 0.05f64.atan()).abs() < 1e-9);
    }
}
