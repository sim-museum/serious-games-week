// SPDX-License-Identifier: MPL-2.0

use std::cell::RefCell;
use vu_gd::*;

pub const LENGTH: f64 = 100.0;
pub const WIDTH: f64 = 37.0;
pub const ENDZONE: f64 = 18.0;
pub const BRICK: f64 = 18.0;
pub const HALF_L: f64 = LENGTH / 2.0;
pub const HALF_W: f64 = WIDTH / 2.0;
pub const GOAL_LINE: f64 = HALF_L - ENDZONE;

#[derive(Clone, Debug)]
pub struct Pitch {
    pub l: f64,
    pub w: f64,
    pub goal: f64,
    pub lines: Vec<(Vec3, Vec3)>,
    pub n: i64,
}

thread_local! {
    pub static PITCH: RefCell<Pitch> = const { RefCell::new(Pitch { l: HALF_L, w: HALF_W, goal: GOAL_LINE, lines: Vec::new(), n: 0 }) };
}

pub fn pitch_l() -> f64 {
    PITCH.with(|p| p.borrow().l)
}
pub fn pitch_w() -> f64 {
    PITCH.with(|p| p.borrow().w)
}
pub fn pitch_goal() -> f64 {
    PITCH.with(|p| p.borrow().goal)
}
pub fn pitch_n() -> i64 {
    PITCH.with(|p| p.borrow().n)
}
pub fn pitch_lines() -> Vec<(Vec3, Vec3)> {
    PITCH.with(|p| p.borrow().lines.clone())
}

pub fn set_pitch(half_l: f64, half_w: f64, goal: f64, lines: Vec<(Vec3, Vec3)>) {
    PITCH.with(|p| {
        let mut p = p.borrow_mut();
        p.l = half_l;
        p.w = half_w;
        p.goal = goal;
        p.lines = lines;
        p.n += 1;
    })
}
pub fn clear_pitch() {
    if small_pitch() || PITCH.with(|p| !p.borrow().lines.is_empty()) {
        set_pitch(HALF_L, HALF_W, GOAL_LINE, Vec::new());
    }
}
pub fn small_pitch() -> bool {
    pitch_l() < HALF_L || pitch_w() < HALF_W
}
pub fn in_bounds(p: Vec3) -> bool {
    absf(p.x as f64) < pitch_l() && absf(p.z as f64) < pitch_w()
}
pub fn in_attacking_endzone(p: Vec3, dir: i64) -> bool {
    in_bounds(p) && p.x as f64 * dir as f64 > pitch_goal()
}
pub fn goal_line_x(dir: i64) -> f64 {
    GOAL_LINE * dir as f64
}
pub fn brick(dir: i64) -> Vec3 {
    Vec3::new(-dir as f64 * (GOAL_LINE - BRICK), 0.0, 0.0)
}
pub fn restart_point(exit: Vec3) -> Vec3 {
    let (l, w) = (pitch_l(), pitch_w());
    Vec3::new(clampf(exit.x as f64, -l + 0.5, l - 0.5), 0.0, clampf(exit.z as f64, -w + 0.5, w - 0.5))
}
pub fn clamp_restart(p: Vec3, dir: i64) -> Vec3 {
    let w = pitch_w();
    let mut q = Vec3::new(p.x as f64, 0.0, clampf(p.z as f64, -w + 0.5, w - 0.5));
    let g = pitch_goal();
    if (q.x as f64) * (dir as f64) < -g {
        q.x = (-g * dir as f64) as f32;
    }
    q
}

pub const COMPASS: [(&str, &str); 8] = [
    ("N", "north"), ("NE", "north-east"), ("E", "east"), ("SE", "south-east"),
    ("S", "south"), ("SW", "south-west"), ("W", "west"), ("NW", "north-west"),
];

pub fn compass_point(deg: f64) -> usize {
    ((deg.rem_euclid(360.0) / 45.0).round() as usize) % 8
}

pub fn compass_short(deg: f64) -> &'static str {
    COMPASS[compass_point(deg)].0
}

pub fn compass_words(deg: f64) -> &'static str {
    COMPASS[compass_point(deg)].1
}

pub fn parse_bearing(s: &str) -> Option<f64> {
    let t = s.trim().to_lowercase().replace([' ', '_'], "-");
    if t.is_empty() || t == "any" || t == "random" {
        return None;
    }
    if let Some(i) = COMPASS.iter().position(|(a, w)| t == a.to_lowercase() || t == *w || t == w.replace('-', "")) {
        return Some(i as f64 * 45.0);
    }
    let n = t.trim_end_matches("deg").trim_end_matches('°').trim_end_matches('-');
    n.parse::<f64>().ok().filter(|d| d.is_finite()).map(|d| d.rem_euclid(360.0))
}

pub fn toward(deg: f64) -> Vec3 {
    let r = deg_to_rad(deg);
    Vec3::new(-r.cos(), 0.0, -r.sin())
}

pub fn wind_from(w: Vec3) -> Option<f64> {
    let (x, z) = (w.x as f64, w.z as f64);
    if (x * x + z * z).sqrt() < 1e-6 {
        return None;
    }
    Some(rad_to_deg(z.atan2(x)).rem_euclid(360.0))
}

#[cfg(test)]
mod compass_tests {
    use super::*;

    #[test]
    fn bearings_words_and_the_way_the_wind_blows() {
        assert_eq!(parse_bearing("N"), Some(0.0));
        assert_eq!(parse_bearing("north east"), Some(45.0));
        assert_eq!(parse_bearing("SW"), Some(225.0));
        assert_eq!(parse_bearing("200°"), Some(200.0));
        assert_eq!(parse_bearing("-90"), Some(270.0));
        assert_eq!(parse_bearing("any"), None);
        assert_eq!(parse_bearing("sideways"), None);
        assert_eq!((compass_short(0.0), compass_short(359.0), compass_short(200.0), compass_words(315.0)), ("N", "N", "S", "north-west"));
        assert!(toward(0.0).distance_to(Vec3::new(-1.0, 0.0, 0.0)) < 1e-6);
        assert!(toward(90.0).distance_to(Vec3::new(0.0, 0.0, -1.0)) < 1e-6);
        for b in [0.0, 45.0, 90.0, 200.0, 315.0] {
            let r = deg_to_rad(b);
            let w = Vec3::new(r.cos(), 0.0, r.sin()) * 5.0;
            assert!(w.normalized().distance_to(toward(b + 180.0)) < 1e-5, "{b}");
            assert!((wind_from(w).unwrap() - b).abs() < 1e-4, "{b}");
        }
        assert_eq!(wind_from(Vec3::ZERO), None);
    }
}
