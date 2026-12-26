// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
const PIO4: f64 = 0.7853981633974483;
const PI: f64 = 3.141592653589793;

#[derive(Clone, Copy)]
struct Dbl { hi: f64, lo: f64 }

#[inline(always)]
fn horner(x: f64, c: &[f64]) -> f64 {
    let n = c.len();
    let mut acc = c[n - 1];
    let mut i = n - 1;
    while i > 0 { i -= 1; acc = x.mul_add(acc, c[i]); }
    acc
}

#[inline(always)] fn highword(x: f64) -> u32 { (x.to_bits() >> 32) as u32 }
#[inline(always)] fn poshighword(x: f64) -> u32 { highword(x) & 0x7fff_ffff }

const INV_2PI: [u64; 19] = [
    0x28be_60db_9391_054a,
    0x7f09_d5f4_7d4d_3770,
    0x36d8_a566_4f10_e410,
    0x7f94_58ea_f7ae_f158,
    0x6dc9_1b8e_9093_74b8,
    0x0192_4bba_8274_6487,
    0x3f87_7ac7_2c4a_69cf,
    0xba20_8d7d_4bae_d121,
    0x3a67_1c09_ad17_df90,
    0x4e64_758e_60d4_ce7d,
    0x2721_17e2_ef7e_4a0e,
    0xc7fe_25ff_f781_6603,
    0xfbcb_c462_d682_9b47,
    0xdb4d_9fb3_c9f2_c26d,
    0xd3d1_8fd9_a797_fa8b,
    0x5d49_eeb1_faf9_7c5e,
    0xcf41_ce7d_e294_a4ba,
    0x9afe_d7ec_47e3_5742,
    0x1580_cc11_bf1e_daea,
];

#[inline(always)]
fn cody_waite_2c_pio2(x: f64, fn_: f64, n: i64) -> (i64, Dbl) {
    let pio2_1 = 1.57079632673412561417e+00;
    let pio2_1t = 6.07710050650619224932e-11;
    let z = (-fn_).mul_add(pio2_1, x);
    let y1 = (-fn_).mul_add(pio2_1t, z);
    let y2 = (-fn_).mul_add(pio2_1t, z - y1);
    (n, Dbl { hi: y1, lo: y2 })
}

#[inline(always)]
fn cody_waite_ext_pio2(x: f64, xhp: u32) -> (i64, Dbl) {
    let pio2_1 = 1.57079632673412561417e+00;
    let pio2_1t = 6.07710050650619224932e-11;
    let pio2_2 = 6.07710050630396597660e-11;
    let pio2_2t = 2.02226624879595063154e-21;
    let pio2_3 = 2.02226624871116645580e-21;
    let pio2_3t = 8.47842766036889956997e-32;
    let fn_ = (x * (2.0 / PI)).round_ties_even();
    let mut r = (-fn_).mul_add(pio2_1, x);
    let mut w = fn_ * pio2_1t;
    let j = xhp >> 20;
    let mut y1 = r - w;
    let mut high = highword(y1);
    let mut i = j.wrapping_sub((high >> 20) & 0x7ff);
    if i > 16 {
        let t = r;
        w = fn_ * pio2_2;
        r = t - w;
        w = fn_.mul_add(pio2_2t, -((t - r) - w));
        y1 = r - w;
        high = highword(y1);
        i = j.wrapping_sub((high >> 20) & 0x7ff);
        if i > 49 {
            let t = r;
            w = fn_ * pio2_3;
            r = t - w;
            w = fn_.mul_add(pio2_3t, -((t - r) - w));
            y1 = r - w;
        }
    }
    let y2 = (r - y1) - w;
    (fn_ as i64, Dbl { hi: y1, lo: y2 })
}

#[inline(always)] fn shr128(x: u128, n: i64) -> u128 { if n >= 0 { if n >= 128 { 0 } else { x >> n } } else if -n >= 128 { 0 } else { x << (-n) } }
#[inline(always)] fn shl128(x: u128, n: i64) -> u128 { shr128(x, -n) }

fn fromfraction(f: i128) -> (f64, f64) {
    if f == 0 { return (0.0, 0.0); }
    let s: u64 = ((f < 0) as u64) << 63;
    let x: u128 = f.unsigned_abs();
    let n1 = (128 - x.leading_zeros()) as i64;
    let m1 = (shr128(x, n1 - 26) as u64) << 27;
    let d1 = ((n1 - 128 + 1021) as u64) << 52;
    let z1 = f64::from_bits(s | d1.wrapping_add(m1));
    let x2 = x.wrapping_sub(shl128(m1 as u128, n1 - 53));
    if x2 == 0 { return (z1, 0.0); }
    let n2 = (128 - x2.leading_zeros()) as i64;
    let m2 = shr128(x2, n2 - 53) as u64;
    let d2 = ((n2 - 128 + 1021) as u64) << 52;
    let z2 = f64::from_bits(s | d2.wrapping_add(m2));
    (z1, z2)
}

fn paynehanek(x: f64) -> (i64, Dbl) {
    let u = x.to_bits();
    let xm = (u & 0x000f_ffff_ffff_ffff) | (1u64 << 52);
    let raw_exponent = ((u & 0x7ff0_0000_0000_0000) >> 52) as i64;
    let k = raw_exponent - 1023 - 52;
    let idx = k >> 6;
    let shift = k - (idx << 6);
    let g = |i: i64| INV_2PI[(i - 1) as usize];
    let (a1, a2, a3);
    if shift == 0 {
        a1 = g(idx + 1); a2 = g(idx + 2); a3 = g(idx + 3);
    } else {
        let s = shift as u32;
        a1 = (if idx < 0 { 0 } else { g(idx + 1) << s }) | (g(idx + 2) >> (64 - s));
        a2 = (g(idx + 2) << s) | (g(idx + 3) >> (64 - s));
        a3 = (g(idx + 3) << s) | (g(idx + 4) >> (64 - s));
    }
    let w1 = ((xm.wrapping_mul(a1)) as u128) << 64;
    let w2 = (xm as u128) * (a2 as u128);
    let w3 = ((xm as u128) * (a3 as u128)) >> 64;
    let mut w = w1.wrapping_add(w2).wrapping_add(w3);
    if x.is_sign_negative() { w = w.wrapping_neg(); }
    let q = ((((w >> 125) as i64) + 1) >> 1) as i64;
    let f = (w << 2) as i128;
    let (z_hi, z_lo) = fromfraction(f);
    let pio2 = 1.5707963267948966;
    let pio2_hi = 1.5707963407039642;
    let pio2_lo = -1.3909067614167116e-8;
    let y_hi = (z_hi + z_lo) * pio2;
    let y_lo = (((z_hi * pio2_hi - y_hi) + z_hi * pio2_lo) + z_lo * pio2_hi) + z_lo * pio2_lo;
    (q, Dbl { hi: y_hi, lo: y_lo })
}

#[inline(always)]
fn rem_pio2_kernel(x: f64) -> (i64, Dbl) {
    let xhp = poshighword(x);
    if xhp <= 0x400f6a7a {
        if (xhp & 0xfffff) == 0x921fb { return cody_waite_ext_pio2(x, xhp); }
        if xhp <= 0x4002d97c {
            return if x > 0.0 { cody_waite_2c_pio2(x, 1.0, 1) } else { cody_waite_2c_pio2(x, -1.0, -1) };
        } else {
            return if x > 0.0 { cody_waite_2c_pio2(x, 2.0, 2) } else { cody_waite_2c_pio2(x, -2.0, -2) };
        }
    }
    if xhp <= 0x401c463b {
        if xhp <= 0x4015fdbc {
            if xhp == 0x4012d97c { return cody_waite_ext_pio2(x, xhp); }
            return if x > 0.0 { cody_waite_2c_pio2(x, 3.0, 3) } else { cody_waite_2c_pio2(x, -3.0, -3) };
        } else {
            if xhp == 0x401921fb { return cody_waite_ext_pio2(x, xhp); }
            return if x > 0.0 { cody_waite_2c_pio2(x, 4.0, 4) } else { cody_waite_2c_pio2(x, -4.0, -4) };
        }
    }
    if xhp < 0x413921fb { return cody_waite_ext_pio2(x, xhp); }
    paynehanek(x)
}

const DS1: f64 = -1.66666666666666324348e-01;
const DS2: f64 = 8.33333333332248946124e-03;
const DS3: f64 = -1.98412698298579493134e-04;
const DS4: f64 = 2.75573137070700676789e-06;
const DS5: f64 = -2.50507602534068634195e-08;
const DS6: f64 = 1.58969099521155010221e-10;
const DC1: f64 = 4.16666666666666019037e-02;
const DC2: f64 = -1.38888888888741095749e-03;
const DC3: f64 = 2.48015872894767294178e-05;
const DC4: f64 = -2.75573143513906633035e-07;
const DC5: f64 = 2.08757232129817482790e-09;
const DC6: f64 = -1.13596475577881948265e-11;

#[inline(always)]
fn sin_kernel_d(y: Dbl) -> f64 {
    let y2 = y.hi * y.hi;
    let y4 = y2 * y2;
    let r = horner(y2, &[DS2, DS3, DS4]) + (y2 * y4) * horner(y2, &[DS5, DS6]);
    let y3 = y2 * y.hi;
    y.hi - ((y2 * (0.5 * y.lo - y3 * r) - y.lo) - y3 * DS1)
}
#[inline(always)]
fn sin_kernel(y: f64) -> f64 {
    let y2 = y * y;
    let y4 = y2 * y2;
    let r = horner(y2, &[DS2, DS3, DS4]) + (y2 * y4) * horner(y2, &[DS5, DS6]);
    let y3 = y2 * y;
    y + y3 * (DS1 + y2 * r)
}
#[inline(always)]
fn cos_kernel_d(y: Dbl) -> f64 {
    let y2 = y.hi * y.hi;
    let y4 = y2 * y2;
    let r = y2 * horner(y2, &[DC1, DC2, DC3]) + (y4 * y4) * horner(y2, &[DC4, DC5, DC6]);
    let half_y2 = 0.5 * y2;
    let w = 1.0 - half_y2;
    w + (((1.0 - w) - half_y2) + (y2 * r - y.hi * y.lo))
}
#[inline(always)]
fn cos_kernel(y: f64) -> f64 {
    let y2 = y * y;
    let y4 = y2 * y2;
    let r = y2 * horner(y2, &[DC1, DC2, DC3]) + (y4 * y4) * horner(y2, &[DC4, DC5, DC6]);
    let half_y2 = 0.5 * y2;
    let w = 1.0 - half_y2;
    w + (((1.0 - w) - half_y2) + (y2 * r))
}

fn tan_kernel_d(y: Dbl, k: i64) -> f64 {
    let kf = k as f64;
    let mut yhi = y.hi;
    let mut ylo = y.lo;
    if yhi.abs() >= 0.6744 {
        if yhi < 0.0 { yhi = -yhi; ylo = -ylo; }
        yhi = (PIO4 - yhi) + (3.06161699786838301793e-17 - ylo);
        ylo = 0.0;
    }
    let y2 = yhi * yhi;
    let y4 = y2 * y2;
    let r = horner(y4, &[
        1.33333333333201242699e-01, 2.18694882948595424599e-02, 3.59207910759131235356e-03,
        5.88041240820264096874e-04, 7.81794442939557092300e-05, -1.85586374855275456654e-05]);
    let v = y2 * horner(y4, &[
        5.39682539762260521377e-02, 8.86323982359930005737e-03, 1.45620945432529025516e-03,
        2.46463134818469906812e-04, 7.14072491382608190305e-05, 2.59073051863633712884e-05]);
    let y3 = y2 * yhi;
    let mut r = ylo + y2 * (y3 * (r + v) + ylo);
    r += 3.33333333333334091986e-01 * y3;
    let px = yhi + r;
    if y.hi.abs() >= 0.6744 {
        let sgn = if y.hi.is_sign_negative() { -1.0 } else { 1.0 };
        return sgn * (kf - 2.0 * (yhi - ((px * px) / (kf + px) - r)));
    }
    if k == 1 {
        px
    } else {
        let px0 = f64::from_bits((px.to_bits() >> 32) << 32);
        let v = r - (px0 - yhi);
        let a = -1.0 / px;
        let t = f64::from_bits((a.to_bits() >> 32) << 32);
        let s = 1.0 + t * px0;
        t + a * (s + t * v)
    }
}

pub fn sin(x: f64) -> f64 {
    let absx = x.abs();
    if absx < PIO4 {
        if absx < 1.4901161193847656e-8 { return x; }
        return sin_kernel(x);
    } else if x.is_nan() { return x; }
    else if x.is_infinite() { return f64::NAN; }
    let (n, y) = rem_pio2_kernel(x);
    match n & 3 {
        0 => sin_kernel_d(y),
        1 => cos_kernel_d(y),
        2 => -sin_kernel_d(y),
        _ => -cos_kernel_d(y),
    }
}

pub fn cos(x: f64) -> f64 {
    let absx = x.abs();
    if absx < PIO4 {
        if absx < (f64::EPSILON / 2.0).sqrt() { return 1.0; }
        return cos_kernel(x);
    } else if x.is_nan() { return x; }
    else if x.is_infinite() { return f64::NAN; }
    let (n, y) = rem_pio2_kernel(x);
    match n & 3 {
        0 => cos_kernel_d(y),
        1 => -sin_kernel_d(y),
        2 => -cos_kernel_d(y),
        _ => sin_kernel_d(y),
    }
}

pub fn tan(x: f64) -> f64 {
    let absx = x.abs();
    if absx < PIO4 {
        if absx < f64::EPSILON.sqrt() / 2.0 { return x; }
        return tan_kernel_d(Dbl { hi: x, lo: 0.0 }, 1);
    } else if x.is_nan() { return x; }
    else if x.is_infinite() { return f64::NAN; }
    let (n, y) = rem_pio2_kernel(x);
    if n & 1 == 0 { tan_kernel_d(y, 1) } else { tan_kernel_d(y, -1) }
}

#[inline(always)]
fn atan_pq(x: f64) -> (f64, f64) {
    let x2 = x * x;
    let x4 = x2 * x2;
    let p = x2 * horner(x4, &[
        3.33333333333329318027e-01, 1.42857142725034663711e-01, 9.09088713343650656196e-02,
        6.66107313738753120669e-02, 4.97687799461593236017e-02, 1.62858201153657823623e-02]);
    let q = x4 * horner(x4, &[
        -1.99999999998764832476e-01, -1.11111104054623557880e-01, -7.69187620504482999495e-02,
        -5.83357013379057348645e-02, -3.65315727442169155270e-02]);
    (p, q)
}

pub fn atan(x: f64) -> f64 {
    let absx = x.abs();
    if absx >= 73786976294838206464.0 { return (1.5707963267948966f64).copysign(x); }
    if absx < 7.0 / 16.0 {
        if absx < 7.450580596923828e-9 { return x; }
        let (p, q) = atan_pq(x);
        return x - x * (p + q);
    }
    if x.is_nan() { return x; }
    let xsign = if x.is_sign_negative() { -1.0 } else { 1.0 };
    let (hi, lo, xr);
    if absx < 19.0 / 16.0 {
        if absx < 11.0 / 16.0 {
            hi = 4.63647609000806093515e-01; lo = 2.26987774529616870924e-17;
            xr = (2.0 * absx - 1.0) / (2.0 + absx);
        } else {
            hi = 7.85398163397448278999e-01; lo = 3.06161699786838301793e-17;
            xr = (absx - 1.0) / (absx + 1.0);
        }
    } else if absx < 39.0 / 16.0 {
        hi = 9.82793723247329054082e-01; lo = 1.39033110312309984516e-17;
        xr = (absx - 1.5) / (1.0 + 1.5 * absx);
    } else {
        hi = 1.57079632679489655800e+00; lo = 6.12323399573676603587e-17;
        xr = -1.0 / absx;
    }
    let (p, q) = atan_pq(xr);
    let z = hi - ((xr * (p + q) - lo) - xr);
    z.copysign(xsign)
}

pub fn atan2(y: f64, x: f64) -> f64 {
    const PI_LO: f64 = 1.2246467991473531772E-16;
    if x.is_nan() | y.is_nan() { return if x.is_nan() { x } else { y }; }
    if x == 1.0 { return atan(y); }
    let mut m: i32 = 2 * (x.is_sign_negative() as i32) + (y.is_sign_negative() as i32);
    if y == 0.0 {
        return match m { 0 | 1 => y, 2 => PI, _ => -PI };
    } else if x == 0.0 {
        return (PI / 2.0).copysign(if y.is_sign_negative() { -1.0 } else { 1.0 });
    }
    if x.is_infinite() {
        if y.is_infinite() {
            return match m { 0 => PI / 4.0, 1 => -PI / 4.0, 2 => 3.0 * PI / 4.0, _ => -3.0 * PI / 4.0 };
        } else {
            return match m { 0 => 0.0, 1 => -0.0, 2 => PI, _ => -PI };
        }
    }
    if y.is_infinite() { return (PI / 2.0).copysign(y); }
    let ypw = poshighword(y);
    let xpw = poshighword(x);
    let k = (ypw.wrapping_sub(xpw) as i32) >> 20;
    let z;
    if k > 60 {
        z = PI / 2.0 + 0.5 * PI_LO;
        m &= 1;
    } else if x < 0.0 && k < -60 {
        z = 0.0;
    } else {
        z = atan((y / x).abs());
    }
    match m {
        0 => z,
        1 => -z,
        2 => PI - (z - PI_LO),
        _ => (z - PI_LO) - PI,
    }
}

#[inline] pub fn nan_sin(x: f64) -> f64 { if x.is_infinite() { f64::NAN } else { sin(x) } }
#[inline] pub fn nan_cos(x: f64) -> f64 { if x.is_infinite() { f64::NAN } else { cos(x) } }
#[inline] pub fn nan_tan(x: f64) -> f64 { if x.is_infinite() { f64::NAN } else { tan(x) } }

#[unsafe(no_mangle)] pub extern "C" fn rp_sin(x: f64) -> f64 { sin(x) }
#[unsafe(no_mangle)] pub extern "C" fn rp_cos(x: f64) -> f64 { cos(x) }
#[unsafe(no_mangle)] pub extern "C" fn rp_tan(x: f64) -> f64 { tan(x) }
#[unsafe(no_mangle)] pub extern "C" fn rp_atan(x: f64) -> f64 { atan(x) }
#[unsafe(no_mangle)] pub extern "C" fn rp_atan2(y: f64, x: f64) -> f64 { atan2(y, x) }
#[unsafe(no_mangle)] pub extern "C" fn rp_nan_sin(x: f64) -> f64 { nan_sin(x) }
#[unsafe(no_mangle)] pub extern "C" fn rp_nan_cos(x: f64) -> f64 { nan_cos(x) }
#[unsafe(no_mangle)] pub extern "C" fn rp_nan_tan(x: f64) -> f64 { nan_tan(x) }

fn deg2rad_ext(x: f64) -> Dbl {
    let (m, m_hi, m_lo) = (0.017453292519943295, 0.01745329238474369, 1.3519960527851425e-10);
    let u = 134217729.0 * x;
    let x_hi = u - (u - x);
    let x_lo = x - x_hi;
    let y_hi = m * x;
    let y_lo = x_hi * m_lo + (x_lo * m_hi + ((x_hi * m_hi - y_hi) + x_lo * m_lo));
    Dbl { hi: y_hi, lo: y_lo }
}

pub fn sind(x: f64) -> f64 {
    if x.is_infinite() { return f64::NAN; }
    if x.is_nan() { return x; }
    let rx = (x % 360.0).copysign(x);
    let arx = rx.abs();
    if rx == 0.0 { rx }
    else if arx < 45.0 { sin_kernel_d(deg2rad_ext(rx)) }
    else if arx <= 135.0 { cos_kernel_d(deg2rad_ext(90.0 - arx)).copysign(rx) }
    else if arx == 180.0 { 0.0f64.copysign(rx) }
    else if arx < 225.0 { sin_kernel_d(deg2rad_ext((180.0 - arx) * rx.signum())) }
    else if arx <= 315.0 { -cos_kernel_d(deg2rad_ext(270.0 - arx)).copysign(rx) }
    else { sin_kernel_d(deg2rad_ext(rx - 360f64.copysign(rx))) }
}

pub fn cosd(x: f64) -> f64 {
    if x.is_infinite() { return f64::NAN; }
    if x.is_nan() { return x; }
    let rx = (x % 360.0).abs();
    if rx <= 45.0 { cos_kernel_d(deg2rad_ext(rx)) }
    else if rx < 135.0 { sin_kernel_d(deg2rad_ext(90.0 - rx)) }
    else if rx <= 225.0 { -cos_kernel_d(deg2rad_ext(180.0 - rx)) }
    else if rx < 315.0 { sin_kernel_d(deg2rad_ext(rx - 270.0)) }
    else { cos_kernel_d(deg2rad_ext(360.0 - rx)) }
}

pub fn tand(x: f64) -> f64 { sind(x) / cosd(x) }
pub fn cotd(x: f64) -> f64 { 1.0 / tand(x) }

#[cfg(test)]
mod degree_tests {
    use super::*;
    const JULIA: [(f64, f64, f64, f64); 15] = [
        (30.0, 1.732050807568877, 0.5, 0.8660254037844386), (35.0, 1.4281480067421146, 0.573576436351046, 0.8191520442889918),
        (40.0, 1.19175359259421, 0.6427876096865394, 0.766044443118978), (45.0, 1.0, 0.7071067811865476, 0.7071067811865476),
        (50.0, 0.8390996311772801, 0.766044443118978, 0.6427876096865394), (55.0, 0.7002075382097097, 0.8191520442889918, 0.573576436351046),
        (60.0, 0.5773502691896258, 0.8660254037844386, 0.5), (65.0, 0.4663076581549986, 0.9063077870366499, 0.42261826174069944),
        (70.0, 0.36397023426620234, 0.9396926207859084, 0.3420201433256687), (75.0, 0.2679491924311227, 0.9659258262890683, 0.25881904510252074),
        (80.0, 0.17632698070846498, 0.984807753012208, 0.17364817766693036), (85.0, 0.08748866352592401, 0.9961946980917455, 0.08715574274765818),
        (130.0, -0.8390996311772801, 0.766044443118978, -0.6427876096865394), (200.0, 2.7474774194546225, -0.3420201433256687, -0.9396926207859084),
        (300.0, -0.5773502691896258, -0.8660254037844386, 0.5),
    ];
    #[test]
    fn the_degree_functions_are_julias_to_the_bit() {
        for (x, ct, s, c) in JULIA {
            assert_eq!(sind(x).to_bits(), s.to_bits(), "sind({x})");
            assert_eq!(cosd(x).to_bits(), c.to_bits(), "cosd({x})");
            assert_eq!(cotd(x).to_bits(), ct.to_bits(), "cotd({x})");
        }
    }
}
