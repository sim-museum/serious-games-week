// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{clamp, rng::Mt};

pub struct Entry { pub pace: f64, pub talent: f64 }

pub struct Built { pub pace: Vec<f64>, pub gridq: Vec<f64> }

pub fn build(mt: &mut Mt, cars: &[Entry], form: f64, spread_k: f64, qnoise: f64, spread: bool) -> Built {
    let mut pace: Vec<f64> = cars.iter().map(|c| c.pace).collect();
    for p in pace.iter_mut() { *p *= 1.0 + form * clamp(mt.randn(), -2.0, 2.0); }
    let mut gridq = vec![];
    if spread {
        let pq = pace.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let q: Vec<f64> = cars.iter().zip(&pace)
            .map(|(c, p)| (0.9 + 0.1 * c.talent / 100.0) * (1.0 - spread_k * (1.0 - p / pq)) * (1.0 + qnoise * clamp(mt.randn(), -2.0, 2.0))).collect();
        let m = q.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        gridq = q.iter().map(|x| x / m).collect();
    }
    Built { pace, gridq }
}

pub fn advance(mt: &mut Mt, n_cars: usize, spread: bool) {
    for _ in 0..n_cars { mt.randn(); }
    if spread { for _ in 0..n_cars { mt.randn(); } }
}
