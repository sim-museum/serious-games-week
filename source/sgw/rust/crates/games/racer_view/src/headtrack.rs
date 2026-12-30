// SPDX-License-Identifier: MPL-2.0
use bevy::math::{Quat, Vec3};
use bevy::prelude::Resource;
use std::net::{SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

pub const PORT: u16 = 4242;
pub const FRESH: f32 = 0.5;
pub const YAW_MAX: f64 = 120.0;
pub const PITCH_MAX: f64 = 60.0;
pub const ROLL_MAX: f64 = 30.0;
pub const LEAN_MAX: [f64; 3] = [8.0, 5.0, 8.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeadCfg { pub on: bool, pub sens: f32 }
impl Default for HeadCfg { fn default() -> Self { HeadCfg { on: false, sens: 1.0 } } }
impl HeadCfg {
    pub fn from_args(args: &[String]) -> Self {
        let sens = args.iter().position(|a| a == "--head-sens").and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).map_or(1.0, Self::clamp_sens);
        HeadCfg { on: args.iter().any(|a| a == "--head-tracker"), sens }
    }
    pub fn clamp_sens(s: f32) -> f32 { if s.is_finite() { s.clamp(0.5, 2.0) } else { 1.0 } }
}

pub type Pose6 = [f64; 6];

pub fn parse_packet(pk: &[u8]) -> Option<Pose6> {
    if pk.len() != 48 { return None; }
    let mut p = [0.0; 6];
    for (i, v) in p.iter_mut().enumerate() { *v = f64::from_le_bytes(pk[i * 8..i * 8 + 8].try_into().unwrap()); }
    p.iter().all(|v| v.is_finite()).then_some(p)
}

pub fn offset(pose: &Pose6, zero: &Pose6, sens: f32, signs: [f64; 3]) -> (Quat, Vec3) {
    let s = sens as f64;
    let d = |i: usize| (pose[i] - zero[i]) * s;
    let yaw = (signs[0] * d(3)).clamp(-YAW_MAX, YAW_MAX);
    let pitch = (signs[1] * d(4)).clamp(-PITCH_MAX, PITCH_MAX);
    let roll = (signs[2] * d(5)).clamp(-ROLL_MAX, ROLL_MAX);
    let lean = |i: usize| d(i).clamp(-LEAN_MAX[i], LEAN_MAX[i]) as f32 / 100.0;
    let q = Quat::from_rotation_y(-(yaw as f32).to_radians()) * Quat::from_rotation_x((pitch as f32).to_radians()) * Quat::from_rotation_z(-(roll as f32).to_radians());
    (q, Vec3::new(lean(0), lean(1), -lean(2)))
}

#[derive(Resource)]
pub struct HeadTrack {
    pub cfg: HeadCfg,
    sock: Option<UdpSocket>,
    pub busy: bool,
    pose: Pose6,
    zero: Pose6,
    at: Option<Instant>,
    signs: [f64; 3],
}

impl HeadTrack {
    pub fn new(cfg: HeadCfg) -> Self {
        let port = std::env::var("RACER_HEAD_PORT").ok().and_then(|v| v.parse::<u16>().ok()).unwrap_or(PORT);
        let mut signs = [1.0; 3];
        if let Ok(s) = std::env::var("RACER_HEAD_SIGNS") {
            let v: Vec<f64> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            if v.len() == 3 { signs = [v[0], v[1], v[2]]; }
        }
        Self::on_port(cfg, port, signs)
    }
    pub fn on_port(cfg: HeadCfg, port: u16, signs: [f64; 3]) -> Self {
        let mut h = HeadTrack { cfg, sock: None, busy: false, pose: [0.0; 6], zero: [0.0; 6], at: None, signs };
        if cfg.on {
            match UdpSocket::bind(SocketAddr::from(([127, 0, 0, 1], port))).and_then(|s| s.set_nonblocking(true).map(|_| s)) {
                Ok(s) => { eprintln!("racer: head tracker listening on UDP 127.0.0.1:{}", s.local_addr().map_or(port, |a| a.port())); h.sock = Some(s); }
                Err(_) => { h.busy = true; eprintln!("racer: head tracker: UDP 127.0.0.1:{port} is in use by another program; head tracking is off"); }
            }
        }
        h
    }
    pub fn local_port(&self) -> Option<u16> { self.sock.as_ref().and_then(|s| s.local_addr().ok()).map(|a| a.port()) }
    pub fn read(&mut self) {
        let Some(s) = &self.sock else { return };
        let mut buf = [0u8; 128];
        while let Ok(n) = s.recv(&mut buf) {
            if let Some(p) = parse_packet(&buf[..n]) { self.pose = p; self.at = Some(Instant::now()); }
        }
    }
    pub fn tracking(&self) -> bool { self.at.is_some_and(|t| t.elapsed() < Duration::from_secs_f32(FRESH)) }
    pub fn recentre(&mut self) { if self.tracking() { self.zero = self.pose; } }
    pub fn eye_offset(&self) -> Option<(Quat, Vec3)> { self.tracking().then(|| offset(&self.pose, &self.zero, self.cfg.sens, self.signs)) }
}

