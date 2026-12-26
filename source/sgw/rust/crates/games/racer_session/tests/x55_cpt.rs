// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::x55::{CpTyre, X55};
use std::path::PathBuf;

fn stem() -> PathBuf {
    std::env::var("RACER_X55_TRACE").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw/out/r3-loop/j/r3"))
}
fn f64s(p: &std::path::Path) -> Option<Vec<f64>> {
    let b = std::fs::read(p).ok()?;
    Some(b.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect())
}

#[test]
fn tyre_temperatures_match_julia() {
    let Some(d) = f64s(&stem().with_extension("cpt")) else { eprintln!("no cpt trace, skipped"); return };
    let fig = racer_build::xply::fig("55s6");
    let (t0, pc, cam) = (d[0], [d[1], d[2], d[3], d[4]], [d[5], d[6], d[7], d[8]]);
    let law = fig.law55.unwrap();
    assert_eq!(t0, racer_session::x55::T0);
    for p in pc { assert_eq!(p.to_bits(), (152.0f64 / 6.894757).to_bits()); }
    assert_eq!([cam[0].to_bits(), cam[2].to_bits()], [(-0.4f64).to_radians().to_bits(), (-0.5f64).to_radians().to_bits()]);
    let mut tyres: Vec<CpTyre> = (0..4).map(|i| CpTyre::new(&fig.tyres[i], law, pc[i], t0).unwrap()).collect();
    let rec = 3 + 24 + 4 * 9;
    let n = (d.len() - 9) / rec;
    assert!(n > 100, "{n} records");
    let (mut bad, mut first) = (0usize, None);
    for k in 0..n {
        let r = &d[9 + k * rec..9 + (k + 1) * rec];
        let (v, dt0) = (r[1], r[2]);
        let a = &r[3..27];
        let (dt, vv) = (dt0.min(0.1), v.abs().max(1.0));
        for i in 0..4 {
            let al = a[i].clamp(-1.4, 1.4);
            let vsx = a[4 + i] * vv; let vy = racer_phys::jmath::trig::tan(al) * vv;
            tyres[i].step(i + 1, a[16 + i], a[20 + i], a[12 + i], a[8 + i], vsx, vy, vv + vsx, v.abs(), dt, cam[i]);
            let j = &r[27 + 9 * i..27 + 9 * (i + 1)];
            let mine = [tyres[i].ts[0], tyres[i].ts[1], tyres[i].ts[2], tyres[i].tc[0], tyres[i].tc[1], tyres[i].tc[2], tyres[i].grip, tyres[i].kp, tyres[i].phot];
            if mine.iter().zip(j).any(|(x, y)| x.to_bits() != y.to_bits()) { bad += 1; first.get_or_insert((k, i, mine, j.to_vec())); }
        }
    }
    eprintln!("{n} frames x 4 tyres compared, {bad} differ");
    assert_eq!(bad, 0, "first difference {first:?}");
    let _ = X55::pedal(0.0);
}

#[test]
fn drum_brake_matches_julia() {
    let Some(d) = f64s(&stem().with_extension("brk")) else { eprintln!("no brake trace, skipped"); return };
    let mut x = X55::new(racer_build::xply::fig("55s6"), [22.0; 4], [0.0; 4]).unwrap();
    x.brake_t = std::env::var("RACER_X55_BRAKE_T0").ok().and_then(|v| v.parse().ok()).unwrap_or(500.0);
    let n = d.len() / 5;
    assert!(n > 100, "{n} calls");
    let (mut bad, mut first, mut peak) = (0usize, None, 20.0f64);
    for k in 0..n {
        let r = &d[5 * k..5 * k + 5];
        let out = x.brake(r[0], r[1], r[2]);
        peak = peak.max(x.brake_t);
        if x.brake_t.to_bits() != r[3].to_bits() || out.to_bits() != r[4].to_bits() { bad += 1; first.get_or_insert((k, r.to_vec(), x.brake_t, out)); }
    }
    eprintln!("{n} brake calls, {bad} differ, peak {peak:.1} C");
    assert_eq!(bad, 0, "first difference {first:?}");
}
