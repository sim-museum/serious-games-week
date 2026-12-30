// SPDX-License-Identifier: MPL-2.0

pub const CMP_EPSILON: f64 = 0.00001;
pub const PI: f64 = std::f64::consts::PI;
pub const TAU: f64 = std::f64::consts::TAU;
pub const INF: f64 = f64::INFINITY;

#[inline]
pub fn maxf(a: f64, b: f64) -> f64 {
    if a > b { a } else { b }
}
#[inline]
pub fn minf(a: f64, b: f64) -> f64 {
    if a < b { a } else { b }
}
#[inline]
pub fn clampf(x: f64, lo: f64, hi: f64) -> f64 {
    if x < lo { lo } else if x > hi { hi } else { x }
}
#[inline]
pub fn signf(x: f64) -> f64 {
    if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 }
}
#[inline]
pub fn absf(x: f64) -> f64 {
    x.abs()
}
#[inline]
pub fn maxi(a: i64, b: i64) -> i64 {
    if a > b { a } else { b }
}
#[inline]
pub fn mini(a: i64, b: i64) -> i64 {
    if a < b { a } else { b }
}
#[inline]
pub fn clampi(x: i64, lo: i64, hi: i64) -> i64 {
    if x < lo { lo } else if x > hi { hi } else { x }
}
#[inline]
pub fn absi(x: i64) -> i64 {
    x.wrapping_abs()
}
#[inline]
pub fn signi(x: i64) -> i64 {
    if x > 0 { 1 } else if x < 0 { -1 } else { 0 }
}
#[inline]
pub fn lerpf(from: f64, to: f64, w: f64) -> f64 {
    from + (to - from) * w
}
#[inline]
pub fn deg_to_rad(d: f64) -> f64 {
    d * (PI / 180.0)
}
#[inline]
pub fn rad_to_deg(r: f64) -> f64 {
    r * (180.0 / PI)
}
#[inline]
pub fn is_equal_approx(a: f64, b: f64) -> bool {
    if a == b {
        return true;
    }
    let mut tol = CMP_EPSILON * a.abs();
    if tol < CMP_EPSILON {
        tol = CMP_EPSILON;
    }
    (a - b).abs() < tol
}
#[inline]
pub fn is_equal_approx_tol(a: f64, b: f64, tol: f64) -> bool {
    a == b || (a - b).abs() < tol
}
#[inline]
pub fn is_zero_approx(x: f64) -> bool {
    x.abs() < CMP_EPSILON
}
#[inline]
pub fn is_equal_approx_f32(a: f32, b: f32) -> bool {
    if a == b {
        return true;
    }
    let mut tol = (CMP_EPSILON as f32) * a.abs();
    if tol < CMP_EPSILON as f32 {
        tol = CMP_EPSILON as f32;
    }
    (a - b).abs() < tol
}
#[inline]
pub fn is_zero_approx_f32(x: f32) -> bool {
    x.abs() < CMP_EPSILON as f32
}
pub fn smoothstep(from: f64, to: f64, s: f64) -> f64 {
    if is_equal_approx(from, to) {
        if from <= to {
            return if s <= from { 0.0 } else { 1.0 };
        } else {
            return if s <= to { 1.0 } else { 0.0 };
        }
    }
    let s = clampf((s - from) / (to - from), 0.0, 1.0);
    s * s * (3.0 - 2.0 * s)
}
#[inline]
pub fn move_toward(from: f64, to: f64, delta: f64) -> f64 {
    if (to - from).abs() <= delta { to } else { from + signf(to - from) * delta }
}
pub fn wrapf(v: f64, lo: f64, hi: f64) -> f64 {
    let range = hi - lo;
    if is_zero_approx(range) {
        return lo;
    }
    let result = v - (range * ((v - lo) / range).floor());
    if is_equal_approx(result, hi) {
        return lo;
    }
    result
}
pub fn posmod(x: i64, y: i64) -> i64 {
    if y == 0 {
        return 0;
    }
    let mut v = x.wrapping_rem(y);
    if (v < 0 && y > 0) || (v > 0 && y < 0) {
        v += y;
    }
    v
}
#[inline]
pub fn fmod(b: f64, r: f64) -> f64 {
    b % r
}
pub fn fposmod(x: f64, y: f64) -> f64 {
    let mut v = x % y;
    if (v < 0.0 && y > 0.0) || (v > 0.0 && y < 0.0) {
        v += y;
    }
    v
}
#[inline]
pub fn round(x: f64) -> f64 {
    x.round()
}
#[inline]
pub fn roundi(x: f64) -> i64 {
    x.round() as i64
}
#[inline]
pub fn snappedf(v: f64, step: f64) -> f64 {
    if step != 0.0 { (v / step + 0.5).floor() * step } else { v }
}
#[inline]
pub fn int(x: f64) -> i64 {
    x as i64
}
