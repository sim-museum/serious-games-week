// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::tlog::T_LOG64;

fn logb_proc2(f: f64) -> f64 {
    let g = 1.0 / (2.0 + f);
    let u = 2.0 * f * g;
    let v = u * u;
    let h = v.mul_add(v.mul_add(v.mul_add(0.0004348877777076146, 0.0022321399879194482), 0.012500000003771751), 0.08333333333333179);
    let q = u * v * h;
    let inner = (-u).mul_add(f, 2.0 * (f - u)).mul_add(g, q);
    1.0f64.mul_add(u, 0.0f64.mul_add(u, 1.0 * inner))
}

fn logb_proc1(y: f64, mf: f64, big_f: f64, f: f64) -> f64 {
    let jp = ((128.0 * big_f) as i64 - 127) as usize;
    let (hi, lo) = T_LOG64[jp - 1];
    let l_hi = mf * 0.6931471805601177 + hi;
    let l_lo = mf * -1.7239444525614835e-13 + lo;
    let u = (2.0 * f) / (y + big_f);
    let v = u * u;
    let h = v.mul_add(0.012500053168098584, 0.08333333333303913);
    let q = u * v * h;
    1.0f64.mul_add(l_hi, 1.0f64.mul_add(u + (q + l_lo), 0.0 * l_hi))
}

pub fn log(x: f64) -> f64 {
    if x > 0.0 {
        if x == f64::INFINITY { return x; }
        if 0.9394130628134757 < x && x < 1.0644944589178595 { return logb_proc2(x - 1.0); }
        let mut x = x;
        let mut xu = x.to_bits();
        let mut m = ((xu >> 52) & 0x07ff) as i64;
        if m == 0 {
            x *= 1.8014398509481984e16;
            xu = x.to_bits();
            m = ((xu >> 52) & 0x07ff) as i64 - 54;
        }
        m -= 1023;
        let y = f64::from_bits((xu & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
        let mf = m as f64;
        let big_f = (y + 3.5184372088832e13) - 3.5184372088832e13;
        let f = y - big_f;
        logb_proc1(y, mf, big_f, f)
    } else if x == 0.0 { f64::NEG_INFINITY } else { f64::NAN }
}

pub fn exp32(x: f32) -> f32 {
    let n_float = (x * 1.442695f32).round_ties_even();
    let n = n_float as i32;
    let mut r = n_float.mul_add(-0.69314575f32, x);
    r = n_float.mul_add(-1.4286068e-6f32, r);
    let c = [1.0f32, 1.0, 0.5, 0.16666667, 0.041666217, 0.008333249, 0.001394858, 0.00019924171];
    let mut p = c[7];
    for i in (0..7).rev() { p = r.mul_add(p, c[i]); }
    let mut small = p;
    let mut power = n.wrapping_add(127);
    if x > 88.72284f32 { return f32::INFINITY; }
    if x < -103.97208f32 { return 0.0; }
    if x <= -87.33655f32 { power += 24; small *= f32::from_bits(0x33800000); }
    if n == 128 { power -= 1; small *= 2.0; }
    small * f32::from_bits((power << 23) as u32)
}

pub fn tanh32(x: f32) -> f32 {
    let abs2x = (2.0 * x).abs();
    if abs2x >= 18.0 { return 1.0f32.copysign(x); }
    if abs2x <= 1.3862944f32 {
        let z = x * x;
        let c = [1.0f32, -0.3333312, 0.13328037, -0.05350336, 0.019975215, -0.0050525228];
        let mut p = c[5];
        for i in (0..5).rev() { p = z.mul_add(p, c[i]); }
        return x * p;
    }
    let k = exp32(abs2x);
    (1.0 - 2.0 / (k + 1.0)).copysign(x)
}
