// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cmp::Ordering;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Big(Vec<u32>);

impl Big {
    pub fn zero() -> Big {
        Big(vec![])
    }
    pub fn from_u128(mut v: u128) -> Big {
        let mut l = vec![];
        while v != 0 {
            l.push(v as u32);
            v >>= 32;
        }
        Big(l)
    }
    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    fn trim(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }
    pub fn bit_len(&self) -> usize {
        match self.0.last() {
            None => 0,
            Some(&t) => (self.0.len() - 1) * 32 + (32 - t.leading_zeros() as usize),
        }
    }
    pub fn shl(&self, n: usize) -> Big {
        if self.is_zero() {
            return Big::zero();
        }
        let (w, b) = (n / 32, n % 32);
        let mut out = vec![0u32; w];
        let mut carry = 0u32;
        for &x in &self.0 {
            if b == 0 {
                out.push(x);
            } else {
                out.push((x << b) | carry);
                carry = x >> (32 - b);
            }
        }
        if carry != 0 {
            out.push(carry);
        }
        Big(out)
    }
    pub fn shr(&self, n: usize) -> Big {
        let (w, b) = (n / 32, n % 32);
        if w >= self.0.len() {
            return Big::zero();
        }
        let mut out = vec![];
        for i in w..self.0.len() {
            let lo = self.0[i] >> b;
            let hi = if b != 0 && i + 1 < self.0.len() { self.0[i + 1] << (32 - b) } else { 0 };
            out.push(lo | hi);
        }
        let mut r = Big(out);
        r.trim();
        r
    }
    pub fn add(&self, o: &Big) -> Big {
        let n = self.0.len().max(o.0.len());
        let mut out = Vec::with_capacity(n + 1);
        let mut carry = 0u64;
        for i in 0..n {
            let s = *self.0.get(i).unwrap_or(&0) as u64 + *o.0.get(i).unwrap_or(&0) as u64 + carry;
            out.push(s as u32);
            carry = s >> 32;
        }
        if carry != 0 {
            out.push(carry as u32);
        }
        Big(out)
    }
    pub fn sub(&self, o: &Big) -> Big {
        let mut out = Vec::with_capacity(self.0.len());
        let mut borrow = 0i64;
        for i in 0..self.0.len() {
            let mut d = self.0[i] as i64 - *o.0.get(i).unwrap_or(&0) as i64 - borrow;
            if d < 0 {
                d += 1 << 32;
                borrow = 1;
            } else {
                borrow = 0;
            }
            out.push(d as u32);
        }
        let mut r = Big(out);
        r.trim();
        r
    }
    pub fn mul(&self, o: &Big) -> Big {
        if self.is_zero() || o.is_zero() {
            return Big::zero();
        }
        let mut out = vec![0u32; self.0.len() + o.0.len()];
        for (i, &a) in self.0.iter().enumerate() {
            let mut carry = 0u64;
            for (j, &b) in o.0.iter().enumerate() {
                let t = out[i + j] as u64 + a as u64 * b as u64 + carry;
                out[i + j] = t as u32;
                carry = t >> 32;
            }
            let mut k = i + o.0.len();
            while carry != 0 {
                let t = out[k] as u64 + carry;
                out[k] = t as u32;
                carry = t >> 32;
                k += 1;
            }
        }
        let mut r = Big(out);
        r.trim();
        r
    }
    pub fn cmp(&self, o: &Big) -> Ordering {
        if self.0.len() != o.0.len() {
            return self.0.len().cmp(&o.0.len());
        }
        for i in (0..self.0.len()).rev() {
            if self.0[i] != o.0[i] {
                return self.0[i].cmp(&o.0[i]);
            }
        }
        Ordering::Equal
    }
    fn bit(&self, i: usize) -> bool {
        self.0.get(i / 32).is_some_and(|w| (w >> (i % 32)) & 1 == 1)
    }
    pub fn divrem(&self, d: &Big) -> (Big, Big) {
        assert!(!d.is_zero());
        let mut q = vec![0u32; self.0.len()];
        let mut r = Big::zero();
        for i in (0..self.bit_len()).rev() {
            r = r.shl(1);
            if self.bit(i) {
                if r.0.is_empty() {
                    r.0.push(1);
                } else {
                    r.0[0] |= 1;
                }
            }
            if r.cmp(d) != Ordering::Less {
                r = r.sub(d);
                q[i / 32] |= 1 << (i % 32);
            }
        }
        let mut qq = Big(q);
        qq.trim();
        (qq, r)
    }
    pub fn isqrt_rem(&self) -> (Big, Big) {
        let mut rem = self.clone();
        let mut res = Big::zero();
        let bl = self.bit_len();
        if bl == 0 {
            return (res, rem);
        }
        let mut shift = (bl - 1) & !1;
        loop {
            let bit = Big::from_u128(1).shl(shift);
            let t = res.add(&bit);
            if rem.cmp(&t) != Ordering::Less {
                rem = rem.sub(&t);
                res = res.shr(1).add(&bit);
            } else {
                res = res.shr(1);
            }
            if shift == 0 {
                break;
            }
            shift -= 2;
        }
        (res, rem)
    }
    fn to_u128(&self) -> u128 {
        let mut v = 0u128;
        for (i, &x) in self.0.iter().enumerate().take(4) {
            v |= (x as u128) << (32 * i);
        }
        v
    }
}

fn ldexp(m: f64, e: i64) -> f64 {
    let mut m = m;
    let mut e = e;
    while e > 1000 {
        m *= 2f64.powi(1000);
        e -= 1000;
    }
    while e < -1000 {
        m *= 2f64.powi(-1000);
        e += 1000;
    }
    m * 2f64.powi(e as i32)
}

fn round_to_f64(x: &Big, sticky: bool, exp2: i64) -> f64 {
    let bl = x.bit_len();
    if bl == 0 {
        return 0.0;
    }
    if bl <= 53 {
        return ldexp(x.to_u128() as f64, exp2);
    }
    let drop = bl - 53;
    let mant = x.shr(drop);
    let low = x.sub(&mant.shl(drop));
    let half = Big::from_u128(1).shl(drop - 1);
    let up = match low.cmp(&half) {
        Ordering::Greater => true,
        Ordering::Equal => sticky || (mant.to_u128() & 1 == 1),
        Ordering::Less => false,
    };
    let mut m = mant.to_u128();
    if up {
        m += 1;
    }
    ldexp(m as f64, exp2 + drop as i64)
}

pub fn ratio_to_f64(n: &Big, d: &Big) -> f64 {
    if n.is_zero() {
        return 0.0;
    }
    let k = 66 - (n.bit_len() as i64 - d.bit_len() as i64);
    let (num, den) = if k >= 0 { (n.shl(k as usize), d.clone()) } else { (n.clone(), d.shl((-k) as usize)) };
    let (q, r) = num.divrem(&den);
    round_to_f64(&q, !r.is_zero(), -k)
}

pub fn sqrt_ratio_to_f64(n: &Big, d: &Big) -> f64 {
    if n.is_zero() {
        return 0.0;
    }
    let diff = n.bit_len() as i64 - d.bit_len() as i64;
    let k = (136 - diff + 1).div_euclid(2);
    let (num, den) = if k >= 0 { (n.shl(2 * k as usize), d.clone()) } else { (n.clone(), d.shl(2 * (-k) as usize)) };
    let (m, r) = num.divrem(&den);
    let (x, srem) = m.isqrt_rem();
    round_to_f64(&x, !(r.is_zero() && srem.is_zero()), -k)
}

fn decompose(x: f64) -> (bool, u64, i32) {
    let bits = x.to_bits();
    let neg = bits >> 63 == 1;
    let exp = ((bits >> 52) & 0x7ff) as i32;
    let frac = bits & ((1u64 << 52) - 1);
    if exp == 0 {
        (neg, frac, -1074)
    } else {
        (neg, frac | (1u64 << 52), exp - 1075)
    }
}

struct Signed {
    neg: bool,
    mag: Big,
}

fn s_add(a: &Signed, b: &Signed) -> Signed {
    if a.neg == b.neg {
        return Signed { neg: a.neg, mag: a.mag.add(&b.mag) };
    }
    match a.mag.cmp(&b.mag) {
        Ordering::Less => Signed { neg: b.neg, mag: b.mag.sub(&a.mag) },
        _ => Signed { neg: a.neg, mag: a.mag.sub(&b.mag) },
    }
}

fn exact_sums(data: &[f64]) -> (Signed, Big, i32) {
    let parts: Vec<(bool, u64, i32)> = data.iter().map(|&x| decompose(x)).collect();
    let e_min = parts.iter().filter(|p| p.1 != 0).map(|p| p.2).min().unwrap_or(0);
    let mut sx = Signed { neg: false, mag: Big::zero() };
    let mut sxx = Big::zero();
    for &(neg, m, e) in &parts {
        if m == 0 {
            continue;
        }
        let mag = Big::from_u128(m as u128).shl((e - e_min) as usize);
        sxx = sxx.add(&mag.mul(&mag));
        sx = s_add(&sx, &Signed { neg, mag });
    }
    (sx, sxx, e_min)
}

pub fn mean(data: &[f64]) -> f64 {
    let (sx, _, e) = exact_sums(data);
    let v = ratio_to_f64(&sx.mag, &Big::from_u128(data.len() as u128));
    let v = ldexp(v, e as i64);
    if sx.neg && v != 0.0 { -v } else { v }
}

fn std_generic(data: &[f64], ddof: usize) -> f64 {
    let n = data.len() as u128;
    let (sx, sxx, e) = exact_sums(data);
    let a = Big::from_u128(n).mul(&sxx).sub(&sx.mag.mul(&sx.mag));
    let d = if ddof == 0 { Big::from_u128(n).mul(&Big::from_u128(n)) } else { Big::from_u128(n).mul(&Big::from_u128(n - 1)) };
    ldexp(sqrt_ratio_to_f64(&a, &d), e as i64)
}

pub fn pstdev(data: &[f64]) -> f64 {
    std_generic(data, 0)
}
pub fn stdev(data: &[f64]) -> f64 {
    std_generic(data, 1)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Num {
    I(i64),
    F(f64),
}
impl Num {
    pub fn as_f64(self) -> f64 {
        match self {
            Num::I(i) => i as f64,
            Num::F(f) => f,
        }
    }
}

pub fn py_sum(items: &[Num]) -> f64 {
    let mut i_result: i64 = 0;
    let mut idx = 0;
    while idx < items.len() {
        match items[idx] {
            Num::I(v) => match i_result.checked_add(v) {
                Some(s) => {
                    i_result = s;
                    idx += 1;
                }
                None => break,
            },
            Num::F(_) => break,
        }
    }
    if idx == items.len() {
        return i_result as f64;
    }
    let mut f_result = i_result as f64;
    let mut c = 0.0f64;
    for it in &items[idx..] {
        let x = it.as_f64();
        let t = f_result + x;
        if f_result.abs() >= x.abs() {
            c += (f_result - t) + x;
        } else {
            c += (x - t) + f_result;
        }
        f_result = t;
    }
    if c != 0.0 && c.is_finite() {
        f_result += c;
    }
    f_result
}

pub fn float_repr(x: f64) -> String {
    if x.is_nan() {
        return "nan".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "inf".into() } else { "-inf".into() };
    }
    if x == 0.0 {
        return if x.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    let s = format!("{:e}", x.abs());
    let (mant, exp) = s.split_once('e').unwrap();
    let exp: i32 = exp.parse().unwrap();
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let nd = digits.len() as i32;
    let sign = if x < 0.0 { "-" } else { "" };
    if (-4..16).contains(&exp) {
        if exp >= 0 {
            if nd <= exp + 1 {
                format!("{sign}{}{}.0", digits, "0".repeat((exp + 1 - nd) as usize))
            } else {
                format!("{sign}{}.{}", &digits[..(exp + 1) as usize], &digits[(exp + 1) as usize..])
            }
        } else {
            format!("{sign}0.{}{}", "0".repeat((-exp - 1) as usize), digits)
        }
    } else {
        let m = if nd == 1 { digits.clone() } else { format!("{}.{}", &digits[..1], &digits[1..]) };
        format!("{sign}{m}e{}{:02}", if exp < 0 { "-" } else { "+" }, exp.abs())
    }
}

unsafe extern "C" {
    fn pow(x: f64, y: f64) -> f64;
}

pub fn c_pow(x: f64, y: f64) -> f64 {
    unsafe { pow(x, std::hint::black_box(y)) }
}
