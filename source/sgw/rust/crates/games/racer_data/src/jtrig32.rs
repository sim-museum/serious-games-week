// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
const S1: f64 = -0.16666666641626524;
const S2: f64 = 0.008333329385889463;
const C0: f64 = -0.499999997251031;
const C1: f64 = 0.04166662332373906;

fn sin_kernel(y: f64) -> f32 {
    let z = y * y;
    let w = z * z;
    let r = z.mul_add(2.718311493989822e-6, -0.00019839334836096632);
    let s = z * y;
    ((y + s * z.mul_add(S2, S1)) + s * w * r) as f32
}
fn cos_kernel(y: f64) -> f32 {
    let y2 = y * y;
    let y4 = y2 * y2;
    let r = y2.mul_add(2.439044879627741e-5, -0.001388676377460993);
    (((1.0 + y2 * C0) + y4 * C1) + (y4 * y2) * r) as f32
}
fn rem_pio2(x: f32) -> (i64, f64) {
    let xd = x as f64;
    assert!(x.abs() < 4.2e8, "Float32 argument too large for the Cody-Waite reduction");
    let fnn = (xd * (2.0 / std::f64::consts::PI)).round_ties_even();
    let r = fnn.mul_add(-(std::f64::consts::PI / 2.0), xd);
    let y = fnn.mul_add(-6.123233995736766e-17, r);
    (fnn as i64, y)
}
pub fn sin32(x: f32) -> f32 {
    let absx = x.abs();
    if absx < std::f32::consts::PI / 4.0 {
        if absx < f32::EPSILON.sqrt() {
            return x;
        }
        return sin_kernel(x as f64);
    }
    if x.is_nan() {
        return x;
    }
    let (n, y) = rem_pio2(x);
    match n & 3 {
        0 => sin_kernel(y),
        1 => cos_kernel(y),
        2 => -sin_kernel(y),
        _ => -cos_kernel(y),
    }
}
pub fn cos32(x: f32) -> f32 {
    let absx = x.abs();
    if absx < std::f32::consts::PI / 4.0 {
        if absx < (f32::EPSILON / 2.0).sqrt() {
            return 1.0;
        }
        return cos_kernel(x as f64);
    }
    if x.is_nan() {
        return x;
    }
    let (n, y) = rem_pio2(x);
    match n & 3 {
        0 => cos_kernel(y),
        1 => -sin_kernel(y),
        2 => -cos_kernel(y),
        _ => sin_kernel(y),
    }
}
