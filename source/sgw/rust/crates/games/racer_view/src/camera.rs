// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use bevy::math::{Mat3, Quat, Vec3};

pub const CHASE_D: f32 = 5.75;
pub const CHASE_H: f32 = 1.93;
pub const CHASE_LY: f32 = 0.63;
pub const CHASE_FOV_DEG: f32 = 51.0;
pub const CHASE_NEAR: f32 = 0.35;
pub const COCKPIT_FOV_DEG: f32 = 50.0;
pub const COCKPIT_NEAR: f32 = 0.05;
pub fn cockpit_near() -> f32 { static N: std::sync::OnceLock<f32> = std::sync::OnceLock::new(); *N.get_or_init(|| std::env::var("RV_COCKPIT_NEAR").ok().and_then(|s| s.parse().ok()).filter(|n: &f32| *n > 0.0).unwrap_or(COCKPIT_NEAR)) }
pub const FAR: f32 = 3000.0;
pub const CHASE_MIN: f32 = 0.45;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum View { Chase, Cockpit, Tv, F10, Nose, Rsusp }

impl View {
    pub fn outside(self) -> bool { self != View::Cockpit }
}

pub const REPLAY_CAMS: [View; 6] = [View::Cockpit, View::Chase, View::Tv, View::F10, View::Nose, View::Rsusp];
pub const REPLAY_CAM_LABEL: [&str; 6] = ["COCKPIT", "CHASE (above rear)", "TV / DISTANT", "F10 REAR", "NOSE / FRONT", "RR SUSPENSION"];
pub const REPLAY_FOV_DEG: f32 = 62.0;
pub const REPLAY_NEAR: f32 = 0.35;

pub fn replay_cam_label(v: View) -> &'static str { REPLAY_CAMS.iter().position(|c| *c == v).map_or("", |i| REPLAY_CAM_LABEL[i]) }
pub fn next_replay_cam(v: View) -> View { REPLAY_CAMS[(REPLAY_CAMS.iter().position(|c| *c == v).unwrap_or(0) + 1) % REPLAY_CAMS.len()] }
pub fn replay_start_cam() -> View {
    let i = std::env::var("JM_REPLAY_CAM").ok().and_then(|v| v.trim().parse::<usize>().ok()).unwrap_or(2).clamp(1, REPLAY_CAMS.len());
    REPLAY_CAMS[i - 1]
}
pub fn view_step(view: View, kept: &mut Option<View>, replay: bool, toggle: bool) -> View {
    let mut v = view;
    match (replay, *kept) {
        (true, None) => { *kept = Some(view); v = replay_start_cam(); }
        (false, Some(r)) => { *kept = None; v = r; }
        _ => {}
    }
    if toggle { v = if replay { next_replay_cam(v) } else if v == View::Chase { View::Cockpit } else { View::Chase }; }
    v
}

#[derive(Clone, Copy, Debug)]
pub struct CarPose { pub x: f64, pub y: f64, pub z: f64, pub theta: f64, pub pitch: f64, pub roll: f64 }

#[derive(Clone, Copy, Debug)]
pub struct Cam { pub eye: Vec3, pub target: Vec3, pub up: Vec3, pub fov_y: f32, pub near: f32 }

pub fn body_rot(theta: f64, pitch: f64, roll: f64) -> Quat {
    Quat::from_rotation_y(theta as f32) * Quat::from_rotation_z(pitch as f32) * Quat::from_rotation_x(roll as f32)
}

pub fn chase(p: &CarPose, road_under_eye: Option<f32>) -> Cam {
    let (wx, wy, wz) = (p.x as f32, p.y as f32, -(p.z as f32));
    let (fx, fz) = ((p.theta as f32).cos(), -(p.theta as f32).sin());
    let mut eye = Vec3::new(wx - fx * CHASE_D, wy + CHASE_H, wz - fz * CHASE_D);
    let target = Vec3::new(wx + fx * 2.0, wy + CHASE_LY, wz + fz * 2.0);
    if let Some(h) = road_under_eye { eye.y = eye.y.max(h + CHASE_MIN); }
    Cam { eye, target, up: Vec3::Y, fov_y: CHASE_FOV_DEG.to_radians(), near: CHASE_NEAR }
}

pub fn cockpit(p: &CarPose) -> Cam { cockpit_at(p, viewpoint(), seat()) }
pub fn cockpit_at(p: &CarPose, vp: Viewpoint, seat: Vec3) -> Cam {
    let o = Vec3::new(p.x as f32, p.y as f32, -(p.z as f32));
    let r = Mat3::from_quat(body_rot(p.theta, p.pitch, p.roll));
    let body_off = Vec3::new(-0.55, 0.30, 0.0);
    let eye = o + r * (body_off + vp.eye + seat);
    Cam { eye, target: eye + r * (Quat::from_rotation_z(-vp.pitch.to_radians()) * Vec3::new(4.0, 0.0, 0.0)), up: r * Vec3::Y, fov_y: vp.fov_y.to_radians(), near: cockpit_near() }
}

pub const CLASSIC_ASPECT: f32 = 1280.0 / 812.0;
pub const CLASSIC_HFOV_DEG: f32 = 78.0;
pub fn classic_fov_y() -> f32 { 2.0 * ((CLASSIC_HFOV_DEG.to_radians() / 2.0).tan() / CLASSIC_ASPECT).atan().to_degrees() }
pub fn cockpit_aspect() -> f32 { if std::env::var_os("RV_VIEWPOINT_JULIA").is_some() { crate::gfx::WIDE } else { CLASSIC_ASPECT } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewpoint { pub eye: Vec3, pub pitch: f32, pub fov_y: f32 }
impl Viewpoint {
    pub fn julia(extra_pitch: f32) -> Viewpoint { Viewpoint { eye: Vec3::new(0.095, 0.40, 0.0), pitch: (0.22f32 / 4.0).atan().to_degrees() + extra_pitch, fov_y: COCKPIT_FOV_DEG } }
}
static VIEWPOINT: std::sync::Mutex<Option<Viewpoint>> = std::sync::Mutex::new(None);
pub fn set_viewpoint(v: Viewpoint) { *VIEWPOINT.lock().unwrap() = Some(v); }
pub fn viewpoint() -> Viewpoint {
    static OVR: std::sync::OnceLock<Option<Viewpoint>> = std::sync::OnceLock::new();
    let o = *OVR.get_or_init(|| std::env::var("RV_COCKPIT_VIEW").ok().map(|s| s.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect::<Vec<_>>()).filter(|v| v.len() == 4)
        .map(|v| Viewpoint { eye: Vec3::new(v[0], v[1], 0.0), pitch: v[2], fov_y: v[3] }));
    o.or(*VIEWPOINT.lock().unwrap()).unwrap_or(Viewpoint::julia(0.0))
}

pub const MIRROR_FOV_DEG: f32 = 95.0;
static SEAT: std::sync::Mutex<[f32; 2]> = std::sync::Mutex::new([0.0; 2]);
pub fn set_seat(s: Vec3) { *SEAT.lock().unwrap() = [s.x, s.y]; }
pub fn seat() -> Vec3 { let s = *SEAT.lock().unwrap(); Vec3::new(s[0], s[1], 0.0) }
pub const MIRROR_NEAR: f32 = 0.35;
pub fn mirror(p: &CarPose, side: f32, seat: Vec3) -> Cam {
    let o = Vec3::new(p.x as f32, p.y as f32, -(p.z as f32));
    let r = Mat3::from_quat(body_rot(p.theta, p.pitch, p.roll));
    let body_off = Vec3::new(-0.55, 0.30, 0.0);
    let eye = o + r * (body_off + Vec3::new(0.55, 0.45, side * 0.55) + seat);
    Cam { eye, target: eye + r * Vec3::new(-4.0, -0.45, side * 0.8), up: r * Vec3::Y, fov_y: MIRROR_FOV_DEG.to_radians(), near: MIRROR_NEAR }
}

pub const LOOK_SIDE_DEG: f32 = 60.0;
pub const LOOK_TAU: f32 = 0.06;
pub const NECK_AHEAD: f32 = 0.09;
pub const LOOK_BACK_UP: f32 = 0.40;
pub const LOOK_BACK_DOWN_DEG: f32 = 14.0;
pub const LOOK_FLANK_DEG: f32 = 8.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look { pub yaw: f32, pub back: bool }
impl Look {
    pub fn wanted(look: f64, back: bool, view: View) -> Look {
        let side = look.clamp(-1.0, 1.0) as f32 * LOOK_SIDE_DEG;
        if back && view != View::Cockpit { return Look { yaw: if side < 0.0 { -180.0 } else { 180.0 }, back: false }; }
        Look { yaw: if back { 0.0 } else { side }, back }
    }
    pub fn step(&mut self, want: Look, dt: f32) {
        self.back = want.back;
        let a = 1.0 - (-dt.max(0.0) / LOOK_TAU).exp();
        self.yaw += (want.yaw - self.yaw) * a;
        if (want.yaw - self.yaw).abs() < 0.05 { self.yaw = want.yaw; }
    }
    pub fn flank(&self) -> bool { self.yaw.abs() > LOOK_FLANK_DEG }
    pub fn is_none(&self) -> bool { !self.back && self.yaw == 0.0 }
}

pub fn looked(c: Cam, view: View, l: Look, p: &CarPose) -> Cam {
    if l.is_none() { return c; }
    let r = Mat3::from_quat(body_rot(p.theta, p.pitch, p.roll));
    if view == View::Cockpit {
        if l.back {
            let eye = c.eye + r * Vec3::new(0.0, LOOK_BACK_UP, 0.0);
            let d = LOOK_BACK_DOWN_DEG.to_radians();
            return Cam { eye, target: eye + r * Vec3::new(-d.cos(), -d.sin(), 0.0) * 4.0, ..c };
        }
        let q = Quat::from_axis_angle(c.up.normalize(), -l.yaw.to_radians());
        let neck = c.eye - r * Vec3::new(NECK_AHEAD, 0.0, 0.0);
        let eye = neck + q * (c.eye - neck);
        return Cam { eye, target: eye + q * (c.target - c.eye), ..c };
    }
    let o = Vec3::new(p.x as f32, p.y as f32, -(p.z as f32));
    let q = Quat::from_rotation_y(-l.yaw.to_radians());
    Cam { eye: o + q * (c.eye - o), target: o + q * (c.target - o), ..c }
}

pub fn camera(view: View, p: &CarPose, road_under_eye: Option<f32>) -> Cam {
    match view { View::Chase => chase(p, road_under_eye), View::Cockpit => cockpit(p), v => replay(v, p, f64::NAN) }
}

pub fn replay(view: View, p: &CarPose, psi: f64) -> Cam {
    if view == View::Cockpit { return cockpit(p); }
    let th = if matches!(view, View::Chase | View::Tv | View::F10 | View::Nose) && psi.is_finite() { psi } else { p.theta };
    let (wx, wy, wz) = (p.x as f32, p.y as f32, -(p.z as f32));
    let (fx, fz) = ((th as f32).cos(), -(th as f32).sin());
    let (rx, rz) = (-fz, fx);
    let (eye, target) = match view {
        View::Chase => (Vec3::new(wx - fx * 9.0, wy + 3.2, wz - fz * 9.0), Vec3::new(wx + fx * 3.0, wy + 0.6, wz + fz * 3.0)),
        View::Tv => (Vec3::new(wx + rx * 15.0 - fx * 5.0, wy + 9.5, wz + rz * 15.0 - fz * 5.0), Vec3::new(wx, wy + 0.6, wz)),
        View::F10 => (Vec3::new(wx - fx * 6.0, wy + 1.3, wz - fz * 6.0), Vec3::new(wx + fx * 8.0, wy + 0.9, wz + fz * 8.0)),
        View::Nose => (Vec3::new(wx + fx * 7.0, wy + 1.2, wz + fz * 7.0), Vec3::new(wx, wy + 0.7, wz)),
        _ => {
            let (cx, cz) = (wx - fx * 1.8 + rx * 1.0, wz - fz * 1.8 + rz * 1.0);
            (Vec3::new(cx + rx * 1.6 - fx * 0.4, wy + 0.75, cz + rz * 1.6 - fz * 0.4), Vec3::new(cx, wy + 0.40, cz))
        }
    };
    Cam { eye, target, up: Vec3::Y, fov_y: REPLAY_FOV_DEG.to_radians(), near: REPLAY_NEAR }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pose(theta: f64) -> CarPose { CarPose { x: 10.0, y: 2.0, z: 5.0, theta, pitch: 0.0, roll: 0.0 } }
    #[test]
    fn chase_sits_behind_and_above() {
        let c = chase(&pose(0.0), None);
        assert!((c.eye - Vec3::new(10.0 - 5.75, 3.93, -5.0)).length() < 1e-5);
        assert!((c.target - Vec3::new(12.0, 2.63, -5.0)).length() < 1e-5);
    }
    #[test]
    fn heading_turns_with_theta() {
        let c = chase(&pose(std::f64::consts::FRAC_PI_2), None);
        assert!((c.eye - Vec3::new(10.0, 3.93, -5.0 + 5.75)).length() < 1e-4);
    }
    #[test]
    fn the_mirror_cameras_sit_beside_the_cowl_looking_back_and_out() {
        let r = mirror(&pose(0.0), 1.0, Vec3::ZERO);
        assert!((r.eye - Vec3::new(10.0, 2.0 + 0.75, -5.0 + 0.55)).length() < 1e-5);
        assert!(r.target.x < r.eye.x && r.target.z > r.eye.z && r.target.y < r.eye.y);
        let l = mirror(&pose(0.0), -1.0, Vec3::ZERO);
        assert!((l.eye.z - (-5.0 - 0.55)).abs() < 1e-5 && l.target.z < l.eye.z);
    }
    #[test]
    fn eye_is_kept_above_the_road() {
        let c = chase(&pose(0.0), Some(5.0));
        assert!((c.eye.y - 5.45).abs() < 1e-6);
    }
    #[test]
    fn v_in_a_replay_cycles_julias_six_cameras_and_the_race_gets_its_view_back() {
        let mut v = View::Cockpit; let mut seen = vec![v];
        for _ in 0..6 { v = next_replay_cam(v); seen.push(v); }
        assert_eq!(seen, vec![View::Cockpit, View::Chase, View::Tv, View::F10, View::Nose, View::Rsusp, View::Cockpit]);
        assert_eq!(REPLAY_CAM_LABEL.len(), REPLAY_CAMS.len()); assert_eq!(replay_cam_label(View::Tv), "TV / DISTANT");
        let mut kept = None;
        let mut v = view_step(View::Cockpit, &mut kept, false, false);
        assert_eq!(v, View::Cockpit);
        v = view_step(v, &mut kept, true, false); assert_eq!((v, kept), (View::Chase, Some(View::Cockpit)));
        let mut cyc = vec![v];
        for _ in 0..6 { v = view_step(v, &mut kept, true, true); cyc.push(v); }
        assert_eq!(cyc, vec![View::Chase, View::Tv, View::F10, View::Nose, View::Rsusp, View::Cockpit, View::Chase]);
        v = view_step(View::Nose, &mut kept, false, false); assert_eq!((v, kept), (View::Cockpit, None));
        v = view_step(v, &mut kept, false, true); assert_eq!(v, View::Chase);
        v = view_step(v, &mut kept, false, true); assert_eq!(v, View::Cockpit);
    }
    #[test]
    fn the_replay_cameras_sit_where_julias_do() {
        let p = pose(0.0);
        let c = replay(View::Chase, &p, f64::NAN);
        assert!((c.eye - Vec3::new(1.0, 5.2, -5.0)).length() < 1e-5 && (c.target - Vec3::new(13.0, 2.6, -5.0)).length() < 1e-5);
        assert!((c.fov_y - 62f32.to_radians()).abs() < 1e-6 && c.near == 0.35);
        let c = replay(View::Tv, &p, f64::NAN);
        assert!((c.eye - Vec3::new(5.0, 11.5, 10.0)).length() < 1e-5 && (c.target - Vec3::new(10.0, 2.6, -5.0)).length() < 1e-5);
        let c = replay(View::F10, &p, f64::NAN);
        assert!((c.eye - Vec3::new(4.0, 3.3, -5.0)).length() < 1e-5 && (c.target - Vec3::new(18.0, 2.9, -5.0)).length() < 1e-5);
        let c = replay(View::Nose, &p, f64::NAN);
        assert!((c.eye - Vec3::new(17.0, 3.2, -5.0)).length() < 1e-5 && (c.target - Vec3::new(10.0, 2.7, -5.0)).length() < 1e-5);
        let c = replay(View::Rsusp, &p, f64::NAN);
        assert!((c.target - Vec3::new(8.2, 2.4, -4.0)).length() < 1e-5 && (c.eye - Vec3::new(7.8, 2.75, -2.4)).length() < 1e-5);
        let q = replay(View::Chase, &p, std::f64::consts::FRAC_PI_2);
        assert!((q.eye - Vec3::new(10.0, 5.2, 4.0)).length() < 1e-4, "{:?}", q.eye);
        assert!((replay(View::Rsusp, &p, 1.0).eye - c.eye).length() < 1e-6);
        assert!((replay(View::Cockpit, &p, 1.0).eye - cockpit(&p).eye).length() < 1e-6);
    }
    #[test]
    fn a_cars_viewpoint_places_the_eye_and_the_gaze() {
        let vp = Viewpoint { eye: Vec3::new(0.174, 0.435, 0.0), pitch: 6.58, fov_y: classic_fov_y() };
        let c = cockpit_at(&pose(0.0), vp, Vec3::new(0.124, 0.057, 0.0));
        assert!((c.eye - Vec3::new(10.0 - 0.55 + 0.174 + 0.124, 2.0 + 0.30 + 0.435 + 0.057, -5.0)).length() < 1e-5, "{:?}", c.eye);
        let d = (c.target - c.eye).normalize();
        assert!((d.y.asin().to_degrees() + 6.58).abs() < 1e-3 && d.z.abs() < 1e-6);
        assert!((classic_fov_y() - 54.38).abs() < 0.02, "{}", classic_fov_y());
        let j = Viewpoint::julia(0.0);
        assert!((j.pitch - 3.148).abs() < 1e-3 && j.fov_y == COCKPIT_FOV_DEG && j.eye == Vec3::new(0.095, 0.40, 0.0));
    }
    #[test]
    fn a_held_look_turns_smoothly_and_returns_on_release() {
        let mut l = Look::default();
        let want = Look::wanted(-1.0, false, View::Cockpit);
        assert_eq!(want, Look { yaw: -LOOK_SIDE_DEG, back: false });
        let mut n = 0;
        while (l.yaw - want.yaw).abs() > 0.05 * LOOK_SIDE_DEG { l.step(want, 1.0 / 60.0); n += 1; assert!(l.yaw <= 0.0 && l.yaw >= want.yaw); }
        assert!((8..=12).contains(&n), "{n} frames to 95 %");
        for _ in 0..60 { l.step(want, 1.0 / 60.0); }
        assert_eq!(l.yaw, want.yaw, "it settles on the look");
        let mut k = 0;
        while !l.is_none() { l.step(Look::wanted(0.0, false, View::Cockpit), 1.0 / 60.0); k += 1; assert!(k < 120); }
        assert_eq!(Look::wanted(0.0, true, View::Cockpit), Look { yaw: 0.0, back: true });
        assert_eq!(Look::wanted(0.0, true, View::Chase), Look { yaw: 180.0, back: false });
        l.step(Look::wanted(0.0, true, View::Cockpit), 1.0 / 60.0);
        assert!(l.back && !l.flank());
    }
    #[test]
    fn a_cockpit_look_turns_the_gaze_level_about_the_neck_and_back_looks_over_the_head() {
        let p = pose(0.0);
        let c = cockpit_at(&p, Viewpoint::julia(0.0), Vec3::ZERO);
        let lc = looked(c, View::Cockpit, Look { yaw: -70.0, back: false }, &p);
        let (d0, d1) = ((c.target - c.eye).normalize(), (lc.target - lc.eye).normalize());
        let plan = |d: Vec3| d.z.atan2(d.x).to_degrees();
        assert!((plan(d1) - plan(d0) + 70.0).abs() < 0.01 && d1.z < 0.0, "{} -> {}", plan(d0), plan(d1));
        assert!((d1.y - d0.y).abs() < 1e-5 && lc.up == c.up);
        assert!(lc.eye.z < c.eye.z && lc.eye.x < c.eye.x && (lc.eye - c.eye).length() < 0.11 && (lc.eye.y - c.eye.y).abs() < 1e-5);
        let b = looked(c, View::Cockpit, Look { yaw: 0.0, back: true }, &p);
        assert!((b.eye - c.eye - Vec3::new(0.0, LOOK_BACK_UP, 0.0)).length() < 1e-5);
        let db = (b.target - b.eye).normalize();
        assert!(db.z.abs() < 1e-6 && (db.y.asin().to_degrees() + LOOK_BACK_DOWN_DEG).abs() < 1e-3 && db.x < 0.0, "back along the car, a little down: {db:?}");
        assert_eq!(looked(c, View::Cockpit, Look::default(), &p).eye, c.eye);
    }
    #[test]
    fn outside_a_look_takes_the_camera_round_the_car() {
        let p = pose(0.0);
        let c = chase(&p, None);
        let o = Vec3::new(10.0, 2.0, -5.0);
        let l = looked(c, View::Chase, Look { yaw: -90.0, back: false }, &p);
        assert!(l.eye.z > o.z + 5.0 && (l.eye.x - o.x).abs() < 1e-4 && l.target.z < o.z);
        assert!(((l.eye - o).length() - (c.eye - o).length()).abs() < 1e-4 && (l.eye.y - c.eye.y).abs() < 1e-6);
        let b = looked(c, View::Chase, Look::wanted(0.0, true, View::Chase), &p);
        assert!(b.eye.x > o.x + 5.0 && b.target.x < b.eye.x);
    }
    #[test]
    fn cockpit_eye_is_in_the_body_frame() {
        let c = cockpit_at(&pose(0.0), Viewpoint::julia(0.0), Vec3::ZERO);
        assert!((c.eye - Vec3::new(10.0 - 0.55 + 0.095, 2.0 + 0.30 + 0.40, -5.0)).length() < 1e-5);
        assert!(c.target.x > c.eye.x && c.target.y < c.eye.y);
        assert!((c.up - Vec3::Y).length() < 1e-6);
    }
}
