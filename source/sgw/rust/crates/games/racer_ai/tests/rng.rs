// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::rng::{Mt, Xoshiro};
#[test]
fn generators_match_julia() {
    let p = std::env::var("RACER_RNG_REF").unwrap_or_else(|_| "/home/user/sgw/out/r3-ai/rng_ref.txt".into());
    let Ok(t) = std::fs::read_to_string(&p) else { eprintln!("no reference at {p}: skipped"); return };
    for l in t.lines() {
        let (k, rest) = l.split_once(' ').unwrap(); let v: Vec<u64> = rest.split(' ').map(|x| x.parse().unwrap()).collect();
        match k {
            "mt" => { let mut m = Mt::from_seed(1967); for (n, w) in v.iter().enumerate() { assert_eq!(m.rand().to_bits(), *w, "mt draw {n}"); } }
            "mn" => { let mut m = Mt::from_seed(1967); for (n, w) in v.iter().enumerate() { assert_eq!(m.randn().to_bits(), *w, "randn draw {n}"); } }
            "xo" => { let mut x = Xoshiro::from_seed(1967); for (n, w) in v.iter().enumerate() { assert_eq!(x.rand().to_bits(), *w, "xoshiro draw {n}"); } }
            "xi" => { let mut x = Xoshiro::from_seed(1967); for (n, w) in v.iter().enumerate() { assert_eq!(x.rand_range(3) as u64, *w, "range draw {n}"); } }
            "xs" => { assert_eq!(Xoshiro::from_seed(1967).s.to_vec(), v); }
            _ => {}
        }
    }
}
