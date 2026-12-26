// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::jlog::{log, tanh32};
use racer_phys::jmath::basic::{clamp, hypot, max, min};
use racer_phys::jmath::trig::{atan2, cos, sin};
use racer_sim::world::World;

pub const CLASSIC_ENGINE_RPM: f64 = 5200.0;
const AI_C: f64 = 348.0;
pub const AI_NVOICE: usize = 15;
const TWO_PI: f64 = 2.0 * std::f64::consts::PI;

pub fn load_wav(b: &[u8]) -> Result<(Vec<f32>, u32), String> {
    if b.len() < 44 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" { return Err("not a WAVE".into()); }
    let u32_at = |o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize;
    let u16_at = |o: usize| u16::from_le_bytes([b[o], b[o + 1]]) as usize;
    let (mut pos, mut channels, mut rate) = (12usize, 2usize, 44100usize);
    let mut data: Vec<i16> = vec![];
    while pos + 8 <= b.len() {
        let cid = &b[pos..pos + 4];
        let csz = u32_at(pos + 4);
        let body = pos + 8;
        if cid == b"fmt " { channels = u16_at(body + 2); rate = u32_at(body + 4); }
        else if cid == b"data" {
            let stop = (body + csz).min(b.len());
            let end = stop - (stop - body) % 2;
            data = b[body..end].chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
        }
        pos = body + csz + (csz & 1);
    }
    let mono: Vec<f32> = if channels == 2 {
        (0..data.len() / 2).map(|i| (data[2 * i] as f32 + data[2 * i + 1] as f32) * (1.0f32 / 65536.0f32)).collect()
    } else {
        data.iter().map(|&s| s as f32 * (1.0f32 / 32768.0f32)).collect()
    };
    Ok((mono, rate as u32))
}

pub fn resample44k(data: &[f32], sr: u32) -> Vec<f32> {
    if sr == 44100 { return data.to_vec(); }
    let l = data.len();
    let n = ((l as f64 * 44100.0 / sr as f64).round_ties_even() as i64).max(1) as usize;
    let step = sr as f64 / 44100.0;
    (1..=n).map(|i| {
        let p = (i - 1) as f64 * step + 1.0;
        let k = p as i64;
        let fr = (p - k as f64) as f32;
        let ix = |j: i64| data[(j.clamp(1, l as i64) - 1) as usize];
        let (a, b) = (ix(k), ix(k + 1));
        a * (1.0f32 - fr) + b * fr
    }).collect()
}

#[derive(Clone, Debug)]
pub struct AiVoice { pub data: Vec<f32>, pub phase: f64, pub rate: f64, pub gl: f64, pub gr: f64, crate_: f64, cgl: f64, cgr: f64 }

#[derive(Clone, Debug)]
pub struct Engine {
    pub data: Vec<f32>,
    pub natural: f64,
    pub phase: f64,
    pub rpm: f64,
    pub master: f64,
    pub load: f64,
    pub ai: Vec<AiVoice>,
    pub ai_bus: f64,
}

impl Engine {
    pub fn new(loop44k: Vec<f32>) -> Engine {
        Engine { data: loop44k, natural: CLASSIC_ENGINE_RPM, phase: 0.0, rpm: 1800.0, master: 0.7, load: 1.0, ai: vec![], ai_bus: 0.5 }
    }
    pub fn set_ai(&mut self, loops: Vec<Vec<f32>>) {
        self.ai = loops.into_iter().enumerate().map(|(i, d)| {
            let k = (i + 1) as i64;
            let d = if d.is_empty() { vec![0.0f32] } else { d };
            let ph = ((k * 7919) % (d.len().max(1) as i64)) as f64 + 0.0;
            AiVoice { data: d, phase: ph, rate: 1.0, gl: 0.0, gr: 0.0, crate_: 1.0, cgl: 0.0, cgr: 0.0 }
        }).collect();
    }

    pub fn mix(&mut self, n: usize) -> Vec<f32> {
        let mut out = vec![0.0f32; 2 * n];
        let len = self.data.len();
        let r = self.rpm;
        let rpm = if r.is_finite() { max(r, 500.0) } else { 500.0 };
        let g = self.load;
        let gain = if g.is_finite() { clamp(1.0 + log(max(g, 1e-6)) / 8.0, 0.0, 1.0) } else { 1.0 };
        let master = (self.master * gain) as f32;
        let rate = clamp(rpm / self.natural, 0.22, 2.4);
        let mut ph = if self.phase.is_finite() { self.phase } else { 0.0 };
        for i in 0..n {
            let idx = ph as i64;
            let fr = (ph - idx as f64) as f32;
            let a = self.data[(idx as usize) % len];
            let b = self.data[(idx as usize + 1) % len];
            let s = (a * (1.0f32 - fr) + b * fr) * master;
            out[2 * i] = s;
            out[2 * i + 1] = s;
            ph += rate;
            if ph >= len as f64 { ph -= len as f64; }
        }
        self.phase = ph;
        if !self.ai.is_empty() { self.mix_ai(&mut out, n); }
        out
    }

    fn mix_ai(&mut self, out: &mut [f32], n: usize) {
        let m = self.master * self.ai_bus;
        for v in self.ai.iter_mut() {
            let r1 = v.rate;
            let l1 = v.gl * m;
            let g1 = v.gr * m;
            if !(r1.is_finite() && l1.is_finite() && g1.is_finite()) { continue; }
            let r1 = clamp(r1, 0.05, 3.0);
            let (mut r0, l0, g0) = (v.crate_, v.cgl, v.cgr);
            v.crate_ = r1; v.cgl = l1; v.cgr = g1;
            if max(max(l0, l1), max(g0, g1)) < 1e-4 { continue; }
            let len = v.data.len();
            let mut ph = if v.phase.is_finite() { v.phase } else { 0.0 };
            if r0 <= 0.0 { r0 = r1; }
            let inv = 1.0 / n as f64;
            for i in 1..=n {
                let f = i as f64 * inv;
                let idx = ph as i64;
                let fr = (ph - idx as f64) as f32;
                let a = v.data[(idx as usize) % len];
                let b = v.data[(idx as usize + 1) % len];
                let s = a * (1.0f32 - fr) + b * fr;
                out[2 * (i - 1)] += s * ((l0 + (l1 - l0) * f) as f32);
                out[2 * (i - 1) + 1] += s * ((g0 + (g1 - g0) * f) as f32);
                ph += r0 + (r1 - r0) * f;
                if ph >= len as f64 { ph -= len as f64; }
            }
            v.phase = ph;
        }
        for s in out.iter_mut() {
            let a = s.abs();
            if a > 0.8f32 { *s = (0.8f32 + 0.2f32 * tanh32((a - 0.8f32) / 0.2f32)).copysign(*s); }
        }
    }

    pub fn ai_commit(&mut self, t: &[Option<(f64, f64, f64)>]) {
        let n = self.ai.len();
        if n == 0 { return; }
        let g: Vec<f64> = (0..n).map(|k| match t.get(k).copied().flatten() { Some(x) => max(x.1, x.2), None => 0.0 }).collect();
        let mut ord: Vec<usize> = (0..n).collect();
        ord.sort_by(|&a, &b| g[b].partial_cmp(&g[a]).unwrap_or(std::cmp::Ordering::Equal));
        for (j, &k) in ord.iter().enumerate() {
            let x = t.get(k).copied().flatten();
            let v = &mut self.ai[k];
            match x {
                Some(x) if j < AI_NVOICE => { v.rate = x.0; v.gl = x.1; v.gr = x.2; }
                _ => { v.gl = 0.0; v.gr = 0.0; }
            }
        }
    }
}

pub fn sanitise(buf: &mut [f32]) {
    for x in buf.iter_mut() { *x = if x.is_finite() { x.clamp(-1.0, 1.0) } else { 0.0 }; }
}

#[allow(clippy::too_many_arguments)]
pub fn ai_target(lx: f64, lz: f64, th: f64, vlx: f64, vlz: f64, sx: f64, sz: f64, vsx: f64, vsz: f64, rpm: f64, g_: f64,
                 pan_sign: f64, hypot_fma: bool) -> (f64, f64, f64) {
    let dx = sx - lx;
    let dz = sz - lz;
    let d = hypot(dx, dz, hypot_fma);
    let (ux, uz) = if d > 1e-3 { (dx / d, dz / d) } else { (cos(th), sin(th)) };
    let dop = clamp((AI_C + vlx * ux + vlz * uz) / (AI_C + vsx * ux + vsz * uz), 0.5, 2.0);
    let rate = clamp(rpm, 500.0, 16000.0) / CLASSIC_ENGINE_RPM * dop;
    let q = 4.0 / max(d, 1e-3);
    let gain = clamp(1.0 + log(max(g_ * min(1.0, q * q), 1e-9)) / 8.0, 0.0, 1.0);
    let fw = ux * cos(th) + uz * sin(th);
    let rt = ux * sin(th) - uz * cos(th);
    let x = (1.0 - 2.0 / (d + 2.0)) * 0.2865 * atan2(rt, fw.abs()) * pan_sign;
    (rate, gain * min(1.0, 1.0 - 2.0 * x), gain * min(1.0, 1.0 + 2.0 * x))
}

const WOT_KNOTS_S14: [(f64, f64); 15] = [(1875.0, 219.0), (2125.0, 231.0), (2375.0, 235.5), (3500.0, 235.5), (4400.0, 236.5), (4900.0, 255.0),
    (5400.0, 273.5), (5900.0, 288.5), (6400.0, 302.5), (6850.0, 311.0), (7150.0, 312.0), (7650.0, 307.5), (8100.0, 300.5), (8650.0, 284.5), (8900.0, 278.5)];
const THROTTLE_KNOTS_LOW: [(f64, f64); 11] = [(0.0, 0.0), (0.1, 0.02), (0.2, 0.13), (0.3, 0.235), (0.4, 0.363), (0.5, 0.514), (0.6, 0.63), (0.7, 0.76), (0.8, 0.88), (0.9, 0.965), (1.0, 1.0)];
const THROTTLE_KNOTS_LO: [(f64, f64); 11] = [(0.0, 0.0), (0.1, 0.01), (0.2, 0.11), (0.3, 0.212), (0.4, 0.294), (0.5, 0.449), (0.6, 0.570), (0.7, 0.706), (0.8, 0.850), (0.9, 0.96), (1.0, 1.0)];
const THROTTLE_KNOTS_HI: [(f64, f64); 11] = [(0.0, 0.0), (0.1, 0.005), (0.2, 0.055), (0.3, 0.110), (0.4, 0.235), (0.5, 0.361), (0.6, 0.530), (0.7, 0.690), (0.8, 0.840), (0.9, 0.95), (1.0, 1.0)];
const EFRIC_T0: f64 = 14.24;
const EFRIC_K: f64 = 0.00389;

fn ramps(x: f64, k: &[(f64, f64)]) -> f64 {
    let mut t = k[0].1 + 0.0 * x;
    let mut s0 = 0.0;
    for i in 0..k.len() - 1 {
        let s = (k[i + 1].1 - k[i].1) / (k[i + 1].0 - k[i].0);
        t += (s - s0) * max(0.0, x - k[i].0);
        s0 = s;
    }
    t
}
fn wot_torque(rpm: f64) -> f64 { ramps(rpm, &WOT_KNOTS_S14) }
fn knots_frac(thr: f64, k: &[(f64, f64)]) -> f64 {
    let mut f = 0.0 * thr;
    let mut s0 = 0.0;
    for i in 0..k.len() - 1 {
        let s = (k[i + 1].1 - k[i].1) / (k[i + 1].0 - k[i].0);
        f += (s - s0) * max(0.0, thr - k[i].0);
        s0 = s;
    }
    f
}
fn throttle_map(thr: f64, rpm: f64) -> f64 {
    let wr = min(max((rpm - 4750.0) / 2750.0, 0.0), 1.4);
    let wl = min(max((4750.0 - rpm) / 1250.0, 0.0), 1.8);
    let lo = knots_frac(thr, &THROTTLE_KNOTS_LO);
    lo + wr * (knots_frac(thr, &THROTTLE_KNOTS_HI) - lo) + wl * (knots_frac(thr, &THROTTLE_KNOTS_LOW) - lo)
}

#[derive(Clone, Debug)]
pub struct SoundCar { pub kr: f64, pub kp: f64, pub gears: Vec<f64>, pub final_drive: f64, pub rw_r: f64 }
impl Default for SoundCar {
    fn default() -> Self { SoundCar { kr: 1.0, kp: 1.0, gears: vec![2.23, 1.72, 1.32, 1.09, 0.916], final_drive: 4.11, rw_r: 0.334 } }
}

pub fn engine_sound_load(car: &SoundCar, rpm: f64, thr: f64) -> f64 {
    if !(rpm.is_finite() && thr.is_finite() && rpm > 140.0) { return 0.0; }
    let r = rpm / car.kr;
    let tf = EFRIC_T0 + EFRIC_K * r;
    let tc = clamp(throttle_map(clamp(thr, 0.0, 1.0), r), 0.0, 1.0) * (wot_torque(r) + tf);
    let w = rpm * std::f64::consts::PI / 30.0;
    let s = car.kp / car.kr;
    let g = (s * tc * w + 0.33 * s * tf * w) / 422_000.0;
    if g.is_finite() { clamp(g, 0.0, 1.0) } else { 1.0 }
}

#[derive(Clone, Debug)]
pub struct Sound {
    pub eng: Engine,
    pub car: SoundCar,
    pub ai_on: bool,
    pub pan_sign: f64,
    pub hypot_fma: bool,
    pub p: Vec<(f64, f64)>,
    pub v: Vec<(f64, f64, f64)>,
    pub gear: Vec<usize>,
    pub ld: Vec<f64>,
    pub t: Vec<Option<(f64, f64, f64)>>,
}

impl Sound {
    pub fn new(eng: Engine, car: SoundCar) -> Sound {
        Sound { eng, car, ai_on: true, pan_sign: 1.0, hypot_fma: false, p: vec![], v: vec![], gear: vec![], ld: vec![], t: vec![] }
    }
    pub fn step(&mut self, w: &World, dt: f64, thr: f64) {
        self.eng.rpm = if w.you.rpm.is_finite() { w.you.rpm } else { 700.0 };
        self.eng.load = engine_sound_load(&self.car, w.you.rpm, thr);
        self.ai_step(w, dt);
    }

    pub fn ai_step(&mut self, w: &World, dt: f64) {
        if !(self.ai_on && !self.eng.ai.is_empty() && dt > 1e-4) { return; }
        let n = self.eng.ai.len();
        let m = w.poses.len();
        if self.p.len() != n {
            self.p = vec![(f64::NAN, f64::NAN); n]; self.v = vec![(0.0, 0.0, 0.0); n]; self.gear = vec![1; n];
            self.ld = vec![0.3; n]; self.t = vec![None; n];
        }
        let th = w.you.theta;
        let v0 = if w.you.v.is_finite() { w.you.v } else { 0.0 };
        let (vlx, vlz) = (v0 * cos(th), v0 * sin(th));
        let k_r = 60.0 / TWO_PI * self.car.final_drive / self.car.rw_r;
        let ng = self.car.gears.len();
        let hf = self.hypot_fma;
        for k in 0..n {
            if k >= m { self.t[k] = None; self.p[k] = (f64::NAN, f64::NAN); continue; }
            let (x, z) = (w.poses[k].x, w.poses[k].z);
            if !(x.is_finite() && z.is_finite()) { self.t[k] = None; continue; }
            let (px, pz) = self.p[k];
            self.p[k] = (x, z);
            let (mut vx, mut vz, vs) = self.v[k];
            if px.is_finite() && hypot(x - px, z - pz, hf) < 120.0 * dt + 2.0 {
                vx += 0.3 * ((x - px) / dt - vx);
                vz += 0.3 * ((z - pz) / dt - vz);
            }
            let sp = hypot(vx, vz, hf);
            let acc = (sp - vs) / dt;
            self.v[k] = (vx, vz, sp);
            let mut g = self.gear[k];
            while g < ng && sp * k_r * self.car.gears[g - 1] > 9300.0 { g += 1; }
            while g > 1 && sp * k_r * self.car.gears[g - 2] < 8800.0 { g -= 1; }
            self.gear[k] = g;
            let rpm = max(sp * k_r * self.car.gears[g - 1], if g == 1 && acc > 0.4 { 5000.0 } else { 1800.0 });
            let tgt = if acc > 0.4 { engine_sound_load(&self.car, rpm, 1.0) } else { 0.08 };
            self.ld[k] += (max(tgt, 0.08) - self.ld[k]) / 3.0;
            self.t[k] = Some(ai_target(w.you.x, w.you.z, th, vlx, vlz, x, z, vx, vz, rpm, self.ld[k], self.pan_sign, hf));
        }
        let t = self.t.clone();
        self.eng.ai_commit(&t);
    }

    pub fn mix(&mut self, n: usize) -> Vec<f32> {
        let mut b = self.eng.mix(n);
        sanitise(&mut b);
        b
    }
}

pub struct SoundOut {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    handle: Option<std::thread::JoinHandle<Vec<String>>>,
}

impl SoundOut {
    pub fn spawn(sound: std::sync::Arc<std::sync::Mutex<Sound>>, mode: iq_audio::Mode, max_buffers: Option<usize>) -> SoundOut {
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let st = stop.clone();
        let handle = std::thread::spawn(move || {
            let mut stream = iq_audio::Stream::open(mode, 44100, 2, 300_000);
            let mut n = 0usize;
            while !st.load(std::sync::atomic::Ordering::Relaxed) && max_buffers.map(|m| n < m).unwrap_or(true) {
                if mode == iq_audio::Mode::Device && !stream.is_live() { break; }
                let buf = sound.lock().unwrap_or_else(|e| e.into_inner()).mix(1024);
                if !stream.write(&buf) && mode == iq_audio::Mode::Device { break; }
                if mode == iq_audio::Mode::Off { break; }
                n += 1;
            }
            stream.log().to_vec()
        });
        SoundOut { stop, handle: Some(handle) }
    }
    pub fn stop(mut self) -> Vec<String> {
        self.stop.store(true, std::sync::atomic::Ordering::Relaxed);
        self.handle.take().and_then(|h| h.join().ok()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn record_output_thread_mixes_and_logs_without_a_device() {
        let mut e = Engine::new((0..4410).map(|i| ((i as f32) * 0.01).sin()).collect());
        e.rpm = 3000.0;
        let s = std::sync::Arc::new(std::sync::Mutex::new(Sound::new(e, SoundCar::default())));
        let out = SoundOut::spawn(s, iq_audio::Mode::Record, Some(5));
        std::thread::sleep(std::time::Duration::from_millis(200));
        let log = out.stop();
        assert_eq!(log.len(), 5);
        assert!(log.iter().all(|l| l.starts_with("stream:1024:")));
    }
    #[test]
    fn engine_loudness_is_zero_below_idle_and_bounded() {
        let c = SoundCar::default();
        assert_eq!(engine_sound_load(&c, 100.0, 1.0), 0.0);
        let g = engine_sound_load(&c, 8000.0, 1.0);
        assert!(g > 0.5 && g <= 1.0, "{g}");
        assert!(engine_sound_load(&c, 8000.0, 0.0) < g);
    }
    #[test]
    fn silent_ai_voices_cost_nothing_and_player_stays_under_the_knee() {
        let mut e = Engine::new(vec![0.5f32; 100]);
        e.rpm = 5200.0;
        e.set_ai(vec![vec![0.9f32; 100]]);
        let b = e.mix(256);
        assert!(b.iter().all(|x| x.abs() <= 0.8));
    }
}
