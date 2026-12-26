// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_phys::drive::WHEELS;

pub const NAMES: [&str; 4] = ["lotwlf", "lotwrf", "lotwlr", "lotwrr"];

pub fn walltear() -> (f64, f64) {
    static V: std::sync::OnceLock<(f64, f64)> = std::sync::OnceLock::new();
    *V.get_or_init(|| {
        let e = std::env::var("JM_WALLTEAR").unwrap_or_else(|_| "18,30".into());
        if e == "0" { return (0.0, 0.0); }
        let v: Vec<f64> = e.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if v.len() == 2 { (v[0], v[1]) } else { (18.0, 30.0) }
    })
}

pub fn wheel_tear() -> (f64, f64) {
    static V: std::sync::OnceLock<(f64, f64)> = std::sync::OnceLock::new();
    *V.get_or_init(|| {
        let e = std::env::var("JM_WHEEL_TEAR").unwrap_or_else(|_| "10.0,0.25".into());
        if e == "0" { return (f64::INFINITY, f64::INFINITY); }
        let v: Vec<f64> = e.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        if v.len() == 2 { (v[0], v[1]) } else { (10.0, 0.25) }
    })
}

pub fn rule_on() -> bool { std::env::var("JM_WHEELOFF_RULE").map_or(true, |v| v != "0") }

pub fn wall_tears(x: f64, z: f64, th: f64, v: f64, nx: f64, nz: f64, off: &[bool; 4]) -> Vec<usize> {
    let _ = (x, z);
    let (c, s) = (th.cos(), th.sin());
    let wt = walltear();
    let vclose = (v * (c * nx + s * nz)).abs();
    let lead = |i: usize| { let (bx, by) = WHEELS[i]; (bx * c - by * s) * (-nx) + (bx * s + by * c) * (-nz) };
    let leads: Vec<f64> = (0..4).map(|i| if off[i] { f64::NEG_INFINITY } else { lead(i) }).collect();
    let lmax = leads.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let nlead = leads.iter().filter(|&&l| l > lmax - 0.3).count();
    let vneed = if nlead == 1 { wt.0 } else { wt.1 };
    if !(vclose > vneed) { return Vec::new(); }
    (0..4).filter(|&i| !off[i] && leads[i] > 0.35 && !(wt.0 > 0.0 && leads[i] < lmax - 0.3)).collect()
}

pub fn solid_tears(x: f64, z: f64, th: f64, v: f64, off: &[bool; 4], near: &dyn Fn(f64, f64) -> Vec<(f64, f64)>) -> Vec<usize> {
    let (c, s) = (th.cos(), th.sin());
    let wt = walltear();
    (0..4).filter(|&i| {
        if off[i] { return false; }
        let (bx, by) = WHEELS[i];
        let (wx, wz) = (x + bx * c - by * s, z + bx * s + by * c);
        near(wx, wz).iter().any(|&(nx, nz)| (v * (c * nx + s * nz)).abs() > wt.0)
    }).collect()
}

pub fn solid_normal(x: f64, z: f64, th: f64, v: f64, i: usize, near: &dyn Fn(f64, f64) -> Vec<(f64, f64)>) -> (f64, f64) {
    let (c, s) = (th.cos(), th.sin());
    let (wx, wz) = corner_xz(x, z, th, i);
    near(wx, wz).into_iter().find(|&(nx, nz)| (v * (c * nx + s * nz)).abs() > walltear().0).unwrap_or((0.0, 0.0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loose { pub p: [f64; 3], pub v: [f64; 3], pub spin: f64, pub rate: f64, pub corner: usize }

pub const LOOSE_R: f64 = 0.33;
const HUB_R: f64 = 0.31;

pub fn wheel_rest() -> f64 {
    static V: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *V.get_or_init(|| std::env::var("JM_WHEEL_REST").ok().and_then(|v| v.parse().ok()).unwrap_or(0.35))
}

pub fn corner_xz(x: f64, z: f64, th: f64, i: usize) -> (f64, f64) {
    let (c, s) = (th.cos(), th.sin());
    let (bx, by) = WHEELS[i];
    (x + bx * c - by * s, z + bx * s + by * c)
}

pub fn off_wall(x: f64, z: f64, th: f64, v: f64, nx: f64, nz: f64, i: usize) -> Loose {
    let (wx, wz) = corner_xz(x, z, th, i);
    let (vwx, vwz) = (v * th.cos(), v * th.sin());
    let vn = vwx * nx + vwz * nz;
    let (tgx, tgz) = (vwx - vn * nx, vwz - vn * nz);
    let outn = vn.abs() * wheel_rest();
    Loose { p: [wx, LOOSE_R, wz], v: [tgx * 0.7 + nx * outn, 2.5 + 0.10 * v.abs(), tgz * 0.7 + nz * outn], spin: 0.0, rate: v / HUB_R, corner: i }
}

pub fn off_solid(x: f64, z: f64, th: f64, v: f64, nx: f64, nz: f64, i: usize) -> Loose {
    let (wx, wz) = corner_xz(x, z, th, i);
    Loose { p: [wx, LOOSE_R, wz], v: [v * th.cos() + nx * 3.5, 3.0 + 0.15 * v.abs(), v * th.sin() + nz * 3.5], spin: 0.0, rate: v / HUB_R, corner: i }
}

pub fn step_loose(w: &mut [Loose], dt: f64, gz: &dyn Fn(f64, f64) -> f64) {
    for l in w.iter_mut() {
        l.v[1] -= 9.81 * dt;
        for k in 0..3 { l.p[k] += l.v[k] * dt; }
        let g = gz(l.p[0], l.p[2]) + LOOSE_R;
        if l.p[1] <= g {
            l.p[1] = g;
            l.v[1] = -l.v[1] * 0.35;
            l.v[0] *= 0.86; l.v[2] *= 0.86;
            if l.v[1].abs() < 0.4 { l.v[1] = 0.0; }
        }
        l.spin += l.rate * dt;
        l.rate *= 1.0 - 0.25 * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_wheel_leading_tears_at_18_and_square_on_at_30() {
        let none = [false; 4];
        assert!(wall_tears(0.0, 0.0, 0.0, 25.0, -1.0, 0.0, &none).is_empty(), "square on at 25 m/s: nothing");
        assert_eq!(wall_tears(0.0, 0.0, 0.0, 31.0, -1.0, 0.0, &none), vec![0, 1], "square on at 31 m/s: both fronts");
        let a: f64 = 30f64.to_radians();
        let (nx, nz) = (-a.cos(), -a.sin());
        let v = 19.0 / a.cos();
        assert_eq!(wall_tears(0.0, 0.0, 0.0, v, nx, nz, &none), vec![0], "one wheel leading at 19 m/s closing: the left front");
        assert!(wall_tears(0.0, 0.0, 0.0, 17.0 / a.cos(), nx, nz, &none).is_empty(), "at 17: kept");
        assert!(wall_tears(0.0, 0.0, 0.0, v, nx, nz, &[true, false, false, false]).iter().all(|&i| i != 0), "a wheel gone stays gone");
    }

    #[test]
    fn a_loose_wheel_bounces_off_the_wall_and_settles() {
        let mut w = [off_wall(0.0, 0.0, 0.0, 25.0, -1.0, 0.0, 0)];
        assert!((w[0].v[0] + 25.0 * 0.35).abs() < 1e-9 && (w[0].v[1] - 5.0).abs() < 1e-9, "back off the wall at 0.35 x, up at 2.5 + 0.1 v: {:?}", w[0].v);
        let mut top: f64 = 0.0;
        for _ in 0..600 { step_loose(&mut w, 1.0 / 60.0, &|_, _| 0.0); top = top.max(w[0].p[1]); }
        assert!(top > 1.0, "it flies: top {top}");
        assert!((w[0].p[1] - LOOSE_R).abs() < 1e-9 && w[0].v[1] == 0.0, "at rest on the ground after 10 s: {:?}", w[0]);
        assert!(w[0].p[0] < -1.0, "it ended up back from the wall: {:?}", w[0].p);
    }
}
