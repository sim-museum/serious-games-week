// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::camera::CarPose;
use racer_sim::trace::Frame;
use racer_sim::world::World;

#[derive(Clone, Debug)]
pub struct SceneFrame {
    pub t: f64,
    pub you: CarPose,
    pub ai: Vec<CarPose>,
    pub speed_kmh: f64,
    pub gear: i64,
    pub lap: i64,
    pub position: usize,
    pub field: usize,
    pub rpm: f64,
    pub hud: crate::hud::Hud,
    pub slide: Vec<f64>,
    pub damage: f64,
}

pub fn scene_frame(f: &Frame) -> Result<SceneFrame, String> { Ok(scene_from_world(&World::from_frame(f)?)) }

pub fn scene_from_world_poses(w: &World) -> SceneFrame {
    let y = &w.you;
    SceneFrame {
        t: w.session.t,
        you: CarPose { x: y.x, y: y.y, z: y.z, theta: y.theta, pitch: y.pitch, roll: y.roll },
        ai: w.poses.iter().map(|p| CarPose { x: p.x, y: p.y, z: p.z, theta: p.yaw, pitch: p.pitch, roll: p.roll }).collect(),
        speed_kmh: y.v * 3.6, gear: y.gear, lap: y.laps + 1, position: 1, field: w.ai.len() + 1, rpm: y.rpm, hud: crate::hud::Hud::default(), slide: Vec::new(), damage: 0.0,
    }
}

pub fn scene_from_world(w: &World) -> SceneFrame {
    let y = &w.you;
    let mine = (y.laps as f64, y.lapdist);
    let ahead = w.ai.iter().filter(|a| (a.lap as f64, a.s) > mine).count();
    SceneFrame {
        t: w.session.t,
        you: CarPose { x: y.x, y: y.y, z: y.z, theta: y.theta, pitch: y.pitch, roll: y.roll },
        ai: w.poses.iter().map(|p| CarPose { x: p.x, y: p.y, z: p.z, theta: p.yaw, pitch: p.pitch, roll: p.roll }).collect(),
        speed_kmh: y.v * 3.6, gear: y.gear, lap: y.laps + 1, position: ahead + 1, field: w.ai.len() + 1, rpm: y.rpm,
        hud: crate::hud::Hud::from_world(w, None),
        slide: w.view.slide.first().map_or_else(Vec::new, |s| s.to_vec()), damage: w.view.damage,
    }
}

pub fn nearest(frames: &[Frame], t: f64) -> Option<usize> {
    let key = |f: &Frame| f.get("s.t");
    let mut best: Option<(usize, f64)> = None;
    let (mut lo, mut hi) = (0usize, frames.len());
    while lo < hi { let m = (lo + hi) / 2; if key(&frames[m]).unwrap_or(f64::NAN) < t { lo = m + 1 } else { hi = m } }
    for i in [lo.saturating_sub(1), lo.min(frames.len().saturating_sub(1))] {
        if let Some(v) = frames.get(i).and_then(key) { let d = (v - t).abs(); if best.map_or(true, |b| d < b.1) { best = Some((i, d)); } }
    }
    best.map(|b| b.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    fn fr(t: f64) -> Frame { Frame { names: Arc::new(vec!["s.t".into()]), vals: vec![t], syms: Arc::new(vec![]) } }
    #[test]
    fn nearest_finds_the_closest_time() {
        let v: Vec<Frame> = (0..10).map(|i| fr(i as f64 * 0.5)).collect();
        assert_eq!(nearest(&v, 1.2), Some(2));
        assert_eq!(nearest(&v, 1.3), Some(3));
        assert_eq!(nearest(&v, -5.0), Some(0));
        assert_eq!(nearest(&v, 99.0), Some(9));
        assert_eq!(nearest(&[], 1.0), None);
    }
}
