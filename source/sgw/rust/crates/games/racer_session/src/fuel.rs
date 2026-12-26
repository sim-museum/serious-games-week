// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const KG_PER_L: f64 = 0.75;
const RPM: [f64; 5] = [4000.0, 5000.0, 6000.0, 7000.0, 8000.0];
const PEDAL: [f64; 5] = [0.0, 0.3, 0.55, 0.8, 1.0];
const KGH: [[f64; 5]; 5] = [[1.7, 2.0, 2.2, 2.3, 2.6], [8.9, 10.5, 12.4, 11.8, 10.6], [22.0, 27.2, 30.8, 33.1, 32.0], [38.6, 48.4, 56.3, 64.7, 65.4], [44.8, 57.5, 67.5, 75.7, 77.9]];
const RHO_REF: f64 = 1.097;

fn interp1(xs: &[f64; 5], x: f64) -> (usize, f64) {
    if x <= xs[0] { return (0, 0.0); }
    if x >= xs[4] { return (3, 1.0); }
    let i = (0..5).rev().find(|&k| xs[k] <= x).unwrap();
    (i, (x - xs[i]) / (xs[i + 1] - xs[i]))
}
pub fn rate_kgh(thr: f64, rpm: f64, rho: f64) -> f64 {
    let (i, fi) = interp1(&PEDAL, thr.clamp(0.0, 1.0)); let (j, fj) = interp1(&RPM, rpm);
    let a = KGH[i][j] * (1.0 - fj) + KGH[i][j + 1] * fj; let b = KGH[i + 1][j] * (1.0 - fj) + KGH[i + 1][j + 1] * fj;
    (a * (1.0 - fi) + b * fi) * (rho / RHO_REF)
}

#[derive(Clone, Debug)]
pub struct Fuel { pub start_l: f64, pub litres: f64, pub mass_t: f64, pub rho: f64 }
impl Fuel {
    pub fn new(start_l: f64, rho: f64) -> Fuel { Fuel { start_l, litres: start_l, mass_t: 0.0, rho } }
    pub fn burn(&mut self, thr: f64, rpm: f64, dt: f64, t: f64) -> (Option<f64>, bool) {
        self.litres = (self.litres - rate_kgh(thr, rpm, self.rho) / 3600.0 * (if dt > 1e-4 { dt } else { 1.0 / 60.0 }) / KG_PER_L).max(0.0);
        let w = if t - self.mass_t >= 0.5 { self.mass_t = t; Some((self.start_l - self.litres) * KG_PER_L) } else { None };
        (w, self.litres <= 0.0)
    }
    pub fn refill(&mut self) { self.litres = self.start_l; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_burn_table() {
        assert_eq!(rate_kgh(1.0, 8000.0, RHO_REF), 77.9);
        assert_eq!(rate_kgh(0.0, 3000.0, RHO_REF), 1.7);
        let mid = rate_kgh(0.3, 4500.0, RHO_REF); assert!((mid - 9.7).abs() < 1e-12);
        assert!((rate_kgh(1.0, 8000.0, 2.0 * RHO_REF) - 155.8).abs() < 1e-9);
    }
    #[test]
    fn burns_and_refills() {
        let mut f = Fuel::new(10.0, RHO_REF);
        let (w, e) = f.burn(1.0, 8000.0, 1.0, 0.6);
        assert!(!e && (f.litres - (10.0 - 77.9 / 3600.0 / 0.75)).abs() < 1e-12);
        assert!((w.unwrap() - (10.0 - f.litres) * 0.75).abs() < 1e-12);
        assert!(f.burn(1.0, 8000.0, 1.0, 0.7).0.is_none());
        f.refill(); assert_eq!(f.litres, 10.0);
        let mut e = Fuel::new(0.001, RHO_REF); assert!(e.burn(1.0, 8000.0, 1.0, 1.0).1);
    }
}
