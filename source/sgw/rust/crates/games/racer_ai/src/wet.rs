// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
const LAW3: (f64, f64) = (0.935, 109.0);
const LAW6: (f64, f64) = (0.895, 73.0);
const LAW7: (f64, f64) = (0.9, 48.0);
pub const PACE: [f64; 6] = [0.976, 0.953, 0.925, 0.894, 0.862, 0.845];
pub const MUX: [f64; 6] = [0.93, 0.86, 0.8, 0.8, 0.8, 0.8];

fn law(l: u8, v: f64) -> f64 {
    if l == 1 { return 1.0; }
    let (a, v0) = match l { 3 => LAW3, 6 => LAW6, _ => LAW7 };
    a / (1.0 + racer_phys::jmath::expo::pow(v / v0, 4.0))
}
pub fn wet_mu(level: u8, v: f64) -> f64 {
    let a = v.abs();
    match level {
        1 => 1.0,
        2 => 0.5 * (1.0 + law(3, a)),
        4 => 0.5 * (law(3, a) + law(6, a)),
        5 => 0.25 * law(3, a) + 0.75 * law(6, a),
        l => law(l, a),
    }
}
pub fn wet_pace(level: u8) -> f64 { if level < 2 { 1.0 } else { PACE[level as usize - 2] } }
pub fn wet_mux(level: u8) -> f64 { if level < 2 { 1.0 } else { MUX[level as usize - 2] } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_documented_levels() {
        for (v, w) in [(30.0, 0.87), (40.0, 0.82), (60.0, 0.61), (85.0, 0.32)] { assert!((wet_mu(6, v) - w).abs() < 0.01, "6 @ {v}: {}", wet_mu(6, v)); }
        for (v, w) in [(30.0, 0.93), (40.0, 0.92), (60.0, 0.86), (85.0, 0.68)] { assert!((wet_mu(3, v) - w).abs() < 0.01, "3 @ {v}: {}", wet_mu(3, v)); }
        assert_eq!(wet_mu(1, 50.0), 1.0);
        assert_eq!((wet_pace(4), wet_mux(4), wet_pace(1)), (0.925, 0.8, 1.0));
        assert_eq!(wet_mu(4, 40.0), 0.5 * (wet_mu(3, 40.0) + wet_mu(6, 40.0)));
    }
}
