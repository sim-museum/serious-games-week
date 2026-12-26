// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use racer_fx::sound::*;
use racer_sim::world::World;
use std::collections::HashMap;
use std::path::PathBuf;

fn sound_root() -> PathBuf {
    std::env::var("RACER_SOUND_ROOT").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(format!("{}/sgw/SAT/jrpkg/data/gamedata/sound", std::env::var("HOME").unwrap_or_default())))
}
const CARS: [&str; 7] = ["66fordV8", "66wesV12", "66ferV12", "66repV8", "66masaV12", "66honV12", "66brmH16"];
fn loop_of(stem: &str) -> Vec<f32> {
    let b = std::fs::read(sound_root().join(format!("{stem}.wav"))).expect("wav");
    let (d, sr) = load_wav(&b).unwrap();
    resample44k(&d, sr)
}
fn fnv(buf: &[f32]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for x in buf { for b in x.to_bits().to_le_bytes() { h = (h ^ b as u64).wrapping_mul(0x00000100000001b3); } }
    h
}

fn voice_run(name: &str, hypot_fma: bool, verbose: bool) -> (usize, usize) {
    let path = out_dir().join(format!("{name}.trace"));
    if !path.exists() { eprintln!("SKIP {name}"); return (0, 0); }
    let frames = racer_sim::trace::read(&path).unwrap();
    let mut ix = HashMap::new(); let mut last = None;
    let mut sound: Option<Sound> = None;
    let mut prev: Option<World> = None;
    let (mut n, mut bad) = (0usize, 0usize);
    for fr in &frames {
        if last.as_ref().map(|l| !std::sync::Arc::ptr_eq(l, &fr.names)).unwrap_or(true) { ix = index(fr); last = Some(fr.names.clone()); }
        let w = World::from_frame(fr).unwrap();
        if let (Some(pw), Some(_)) = (prev.as_ref(), ix.get("fx.snd.rpm")) {
            let g = |k: &str| get(fr, &ix, k).unwrap_or_else(|| panic!("no {k}"));
            let nai = g("fx.snd.n") as usize;
            let s = sound.get_or_insert_with(|| {
                let mut e = Engine::new(vec![0.0f32; 4]);
                e.set_ai(vec![vec![0.0f32; 4]; nai]);
                e.ai_bus = g("fx.snd.bus");
                let ng = g("fx.snd.ngear") as usize;
                let car = SoundCar { kr: g("fx.snd.kr"), kp: g("fx.snd.kp"), final_drive: g("fx.snd.final"), rw_r: g("fx.snd.rwr"),
                                     gears: (1..=ng).map(|i| g(&format!("fx.snd.gears_{i}"))).collect() };
                let mut s = Sound::new(e, car); s.pan_sign = g("fx.snd.pan"); s.hypot_fma = hypot_fma; s
            });
            s.step(pw, g("fx.snd.dt"), g("fx.snd.thr"));
            n += 1;
            let mut chk = |nm: String, r: f64, j: f64| { if !bits_eq(r, j) { bad += 1; if verbose && bad <= 8 { eprintln!("MISMATCH {name} frame {n} {nm}: rust {r:e} julia {j:e}"); } } };
            chk("rpm".into(), s.eng.rpm, g("fx.snd.rpm"));
            chk("load".into(), s.eng.load, g("fx.snd.load"));
            for k in 0..nai {
                let a = &s.eng.ai[k];
                chk(format!("rate{k}"), a.rate, g(&format!("fx.snd.rate_{}", k + 1)));
                chk(format!("gl{k}"), a.gl, g(&format!("fx.snd.gl_{}", k + 1)));
                chk(format!("gr{k}"), a.gr, g(&format!("fx.snd.gr_{}", k + 1)));
                if !s.ld.is_empty() { chk(format!("gear{k}"), s.gear[k] as f64, g(&format!("fx.snd.gear_{}", k + 1))); chk(format!("vs{k}"), s.v[k].2, g(&format!("fx.snd.vs_{}", k + 1)));
                    chk(format!("vx{k}"), s.v[k].0, g(&format!("fx.snd.vx_{}", k + 1))); chk(format!("vz{k}"), s.v[k].1, g(&format!("fx.snd.vz_{}", k + 1))); }
                if !s.ld.is_empty() { chk(format!("ld{k}"), s.ld[k], g(&format!("fx.snd.ld_{}", k + 1))); }
            }
        }
        prev = Some(w);
    }
    eprintln!("{name} (hypot_fma {hypot_fma}): {n} frames, {bad} mismatches");
    (n, bad)
}

#[test]
fn voices_reproduce() {
    let mut any = false;
    for name in trace_names() {
        let (n0, b0) = voice_run(&name, false, true);
        if n0 == 0 { continue; }
        any = true;
        let (_, b1) = voice_run(&name, true, false);
        eprintln!("{name}: generic-hypot mismatches {b0}, fma-hypot mismatches {b1}");
        assert_eq!(b0.min(b1), 0, "{name}: neither hypot reproduces the voices");
    }
    let _ = any;
}

#[test]
fn buffers_reproduce_sample_for_sample() {
    for name in trace_names() {
        let tr = out_dir().join(format!("{name}.trace"));
        let rf = out_dir().join(format!("{name}.sndref"));
        if !tr.exists() || !rf.exists() { eprintln!("SKIP {name}: no trace or reference"); continue; }
        let refs: Vec<(u64, f64)> = std::fs::read_to_string(&rf).unwrap().lines().map(|l| { let mut p = l.split(' '); p.next(); (u64::from_str_radix(p.next().unwrap(), 16).unwrap(), p.next().unwrap().parse().unwrap()) }).collect();
        let frames = racer_sim::trace::read(&tr).unwrap();
        let mut ix = HashMap::new(); let mut last = None;
        let mut eng = Engine::new(loop_of("66fordV8"));
        let mut inited = false;
        let (mut n, mut bad, mut knee) = (0usize, 0usize, 0usize);
        for fr in &frames {
            if last.as_ref().map(|l| !std::sync::Arc::ptr_eq(l, &fr.names)).unwrap_or(true) { ix = index(fr); last = Some(fr.names.clone()); }
            if !ix.contains_key("fx.snd.rpm") { continue; }
            let g = |k: &str| get(fr, &ix, k).unwrap();
            let nai = g("fx.snd.n") as usize;
            if !inited { eng.set_ai((0..nai).map(|k| loop_of(CARS[k % 7])).collect()); inited = true; }
            eng.rpm = g("fx.snd.rpm"); eng.load = g("fx.snd.load");
            for k in 0..nai { let a = &mut eng.ai[k]; a.rate = g(&format!("fx.snd.rate_{}", k + 1)); a.gl = g(&format!("fx.snd.gl_{}", k + 1)); a.gr = g(&format!("fx.snd.gr_{}", k + 1)); }
            let buf = eng.mix(1024);
            knee += buf.iter().filter(|x| x.abs() > 0.8).count();
            let sum: f64 = buf.iter().map(|x| x.abs() as f64).sum();
            let (h, _s) = refs[n];
            if fnv(&buf) != h { bad += 1; if bad <= 5 { eprintln!("MISMATCH {name} buffer {}: hash {:x} vs {:x} (sum {sum})", n + 1, fnv(&buf), h); } }
            n += 1;
        }
        eprintln!("{name}: {n} buffers x 1024 frames, {bad} mismatching, {knee} samples above the 0.8 knee");
        assert_eq!(n, refs.len(), "{name}: buffer count");
        assert_eq!(bad, 0, "{name}");
    }
}
