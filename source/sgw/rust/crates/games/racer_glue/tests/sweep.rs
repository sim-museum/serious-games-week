// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_glue::contact;

fn bits(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }

#[test]
fn contact_law_random_sweep_matches_julia() {
    let p = std::env::var("RACER_GLUE_CC").unwrap_or_else(|_| "/home/user/sgw/out/r3-glue/cc_random.bin".into());
    let Ok(b) = std::fs::read(&p) else { eprintln!("{p}: absent, skipped"); return };
    let v: Vec<f64> = b.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
    racer_glue::set_hypot_fma(true);
    let (mut n, mut hit, mut bad, mut tread, mut cdbad) = (0u64, 0u64, 0u64, 0u64, 0u64);
    for c in v.chunks_exact(22) {
        n += 1;
        let r = contact::car_contact_impulse(c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8], c[9], c[10], c[11], c[12] != 0.0);
        match (r, c[13] != 0.0) {
            (None, false) => {}
            (Some(o), true) => { hit += 1; if o[4] != 0.0 { tread += 1; } if !o.iter().zip(&c[14..21]).all(|(a, b)| bits(*a, *b)) { bad += 1; if bad < 6 { eprintln!("case {n}: {:?} vs {:?}", o, &c[14..21]); } } }
            _ => { bad += 1; if bad < 6 { eprintln!("case {n}: presence differs ({:?} vs {})", r, c[13]); } }
        }
        let (dx, dz) = (c[6] - c[0], c[7] - c[1]); let d = racer_glue::hypot(dx, dz);
        let cd = if d < 1e-3 { f64::NAN } else { contact::contact_d(dx, dz, d, c[2], c[10]) };
        if !bits(cd, c[21]) { cdbad += 1; }
    }
    eprintln!("random sweep: {n} cases, {hit} with an impulse ({tread} with a tread heave), {bad} impulse mismatches, {cdbad} contact_d mismatches");
    assert_eq!(bad + cdbad, 0);
}
