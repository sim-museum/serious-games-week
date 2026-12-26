// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[inline]
pub fn max(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() { return x + y; }
    if x == y { return if x.is_sign_negative() { y } else { x }; }
    if x > y { x } else { y }
}

#[inline]
pub fn min(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() { return x + y; }
    if x == y { return if x.is_sign_negative() { x } else { y }; }
    if x < y { x } else { y }
}

#[inline]
pub fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    if x > hi { hi } else if x < lo { lo } else { x }
}

#[inline] pub fn abs(x: f64) -> f64 { x.abs() }
#[inline] pub fn signbit(x: f64) -> bool { x.is_sign_negative() }

#[inline]
pub fn nan_sqrt(x: f64) -> f64 { if x < 0.0 { f64::NAN } else { x.sqrt() } }

#[inline] pub fn pow2(x: f64) -> f64 { x * x }
#[inline] pub fn pow3(x: f64) -> f64 { x * x * x }

#[inline]
pub fn bool_mul(x: bool, y: f64) -> f64 { if x { y } else { 0.0f64.copysign(y) } }

pub fn hypot(x: f64, y: f64, fma_branch: bool) -> f64 {
    let (mut ax, mut ay) = (x.abs(), y.abs());
    if ax.is_infinite() || ay.is_infinite() { return f64::INFINITY; }
    let mut axu = ax;
    if ay > ax { std::mem::swap(&mut ax, &mut ay); axu = ax; }
    const EPS: f64 = 2.220446049250313e-16;
    if ay <= ax * (EPS / 2.0).sqrt() { return axu; }
    let fmin = f64::MIN_POSITIVE;
    let mut scale = EPS * fmin.sqrt();
    if ax > (f64::MAX / 2.0).sqrt() {
        ax *= scale; ay *= scale; scale = 1.0 / scale;
    } else if ay < fmin.sqrt() {
        ax /= scale; ay /= scale;
    } else {
        scale = 1.0;
    }
    let mut h;
    if fma_branch {
        h = ax.mul_add(ax, ay * ay).sqrt();
        let hsquared = h * h;
        let axsquared = ax * ax;
        h -= ((-ay).mul_add(ay, hsquared - axsquared) + h.mul_add(h, -hsquared) - ax.mul_add(ax, -axsquared)) / (2.0 * h);
    } else {
        h = (ax * ax + ay * ay).sqrt();
        if h <= 2.0 * ay {
            let delta = h - ay;
            h -= (delta * (delta - 2.0 * (ax - ay)) + ax * (2.0 * delta - ax)) / (2.0 * h);
        } else {
            let delta = h - ax;
            h -= (delta * delta + (ay * (4.0 * delta - ay) + 2.0 * delta * (ax - 2.0 * ay))) / (2.0 * h);
        }
    }
    h * scale * 1.0
}
