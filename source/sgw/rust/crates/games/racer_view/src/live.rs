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

