// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use racer_fx::jlog::*;

#[test]
fn matches_julia_bit_for_bit() {
    let p = out_dir().join("math.ref");
    if !p.exists() { eprintln!("SKIP: no {}", p.display()); return; }
    let (mut n, mut bad) = (0, 0);
    for l in std::fs::read_to_string(&p).unwrap().lines() {
        let mut it = l.split(' ');
        let (f, a, r) = (it.next().unwrap(), u64::from_str_radix(it.next().unwrap(), 16).unwrap(), u64::from_str_radix(it.next().unwrap(), 16).unwrap());
        let got = match f {
            "log" => { let x = f64::from_bits(a); if x < 0.0 { continue; } log(x).to_bits() }
            "exp32" => exp32(f32::from_bits(a as u32)).to_bits() as u64,
            "tanh32" => tanh32(f32::from_bits(a as u32)).to_bits() as u64,
            _ => panic!("{f}"),
        };
        n += 1;
        if got != r { bad += 1; if bad < 8 { eprintln!("MISMATCH {f} {a:x}: rust {got:x} julia {r:x}"); } }
    }
    eprintln!("jlog: {n} values, {bad} mismatches");
    assert!(n > 10000);
    assert_eq!(bad, 0);
}
