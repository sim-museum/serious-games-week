// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tape { pub f: Vec<f64>, pub i: Vec<i64>, pub pos: usize, pub posi: usize }
impl Tape {
    pub fn rand(&mut self) -> f64 { let v = *self.f.get(self.pos).expect("random-draw tape exhausted"); self.pos += 1; v }
    pub fn rand_range(&mut self, n: u64) -> i64 { assert_eq!(n, 3, "the trace records the 1:3 draws only"); let v = *self.i.get(self.posi).expect("integer-draw tape exhausted"); self.posi += 1; v }
}

use sha2::{Digest, Sha256};

pub fn hash_seed(seed: i64) -> [u8; 32] {
    let mut s = seed as u64; let mut h = Sha256::new();
    loop { h.update(((s & 0xffff_ffff) as u32).to_le_bytes()); s >>= 32; if s == 0 { break; } }
    h.finalize().into()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Xoshiro { pub s: [u64; 4] }
impl Xoshiro {
    pub fn from_seed(seed: i64) -> Xoshiro {
        let h = hash_seed(seed); let mut s = [0u64; 4];
        for (k, w) in s.iter_mut().enumerate() { *w = u64::from_le_bytes(h[8 * k..8 * k + 8].try_into().unwrap()); }
        Xoshiro { s }
    }
    pub fn next_u64(&mut self) -> u64 {
        let [s0, s1, s2, s3] = self.s;
        let res = s0.wrapping_add(s3).rotate_left(23).wrapping_add(s0);
        let t = s1 << 17;
        let s2 = s2 ^ s0; let s3 = s3 ^ s1; let s1 = s1 ^ s2; let s0 = s0 ^ s3; let s2 = s2 ^ t;
        self.s = [s0, s1, s2, s3.rotate_left(45)];
        res
    }
    pub fn rand(&mut self) -> f64 { (self.next_u64() >> 11) as f64 * (1.0 / 9007199254740992.0) }
    pub fn rand_range(&mut self, n: u64) -> i64 {
        let s = n as u128; let mut m = self.next_u64() as u128 * s; let mut l = m as u64 as u128;
        if l < s { let t = ((0u64.wrapping_sub(n)) % n) as u128; while l < t { m = self.next_u64() as u128 * s; l = m as u64 as u128; } }
        (m >> 64) as i64 + 1
    }
}

#[derive(Clone, Debug)]
pub struct Mt { st: [[u64; 2]; 192], vals: [u64; 382], idx: usize }
const N: usize = 191; const POS1: usize = 117; const SL1: u32 = 19; const SR: u32 = 12;
const MSK: [u64; 2] = [0x000ffafffffffb3f, 0x000ffdfffc90fffd];
const FIX: [u64; 2] = [0x90014964b32f4329, 0x3b8d12ac548a7c7a];
const PCV: [u64; 2] = [0x3d84e1ac0dc82880, 1];
const LOW: u64 = 0x000fffffffffffff; const HIGH: u64 = 0x3ff0000000000000;

fn recur(a: [u64; 2], b: [u64; 2], lung: &mut [u64; 2]) -> [u64; 2] {
    let (t0, t1) = (a[0], a[1]); let (l0, l1) = (lung[0], lung[1]);
    lung[0] = (t0 << SL1) ^ (l1 >> 32) ^ (l1 << 32) ^ b[0];
    lung[1] = (t1 << SL1) ^ (l0 >> 32) ^ (l0 << 32) ^ b[1];
    [(lung[0] >> SR) ^ (lung[0] & MSK[0]) ^ t0, (lung[1] >> SR) ^ (lung[1] & MSK[1]) ^ t1]
}
fn f1(x: u32) -> u32 { (x ^ (x >> 27)).wrapping_mul(1664525) }
fn f2(x: u32) -> u32 { (x ^ (x >> 27)).wrapping_mul(1566083941) }

impl Mt {
    pub fn from_seed(seed: i64) -> Mt {
        let h = hash_seed(seed);
        let key: Vec<u32> = h.chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
        let size = (N + 1) * 4; let lag = 11usize; let mid = (size - lag) / 2;
        let mut p = vec![0x8b8b8b8bu32; size];
        let kl = key.len(); let mut count = if kl + 1 > size { kl + 1 } else { size };
        let mut r = f1(p[0] ^ p[mid] ^ p[size - 1]);
        p[mid] = p[mid].wrapping_add(r); r = r.wrapping_add(kl as u32);
        p[(mid + lag) % size] = p[(mid + lag) % size].wrapping_add(r); p[0] = r; count -= 1;
        let (mut i, mut j) = (1usize, 0usize);
        while j < count && j < kl {
            let r = f1(p[i] ^ p[(i + mid) % size] ^ p[(i + size - 1) % size]);
            p[(i + mid) % size] = p[(i + mid) % size].wrapping_add(r);
            let r = r.wrapping_add(key[j]).wrapping_add(i as u32);
            p[(i + mid + lag) % size] = p[(i + mid + lag) % size].wrapping_add(r); p[i] = r; i = (i + 1) % size; j += 1;
        }
        while j < count {
            let r = f1(p[i] ^ p[(i + mid) % size] ^ p[(i + size - 1) % size]);
            p[(i + mid) % size] = p[(i + mid) % size].wrapping_add(r);
            let r = r.wrapping_add(i as u32);
            p[(i + mid + lag) % size] = p[(i + mid + lag) % size].wrapping_add(r); p[i] = r; i = (i + 1) % size; j += 1;
        }
        for _ in 0..size {
            let r = f2(p[i].wrapping_add(p[(i + mid) % size]).wrapping_add(p[(i + size - 1) % size]));
            p[(i + mid) % size] ^= r; let r = r.wrapping_sub(i as u32);
            p[(i + mid + lag) % size] ^= r; p[i] = r; i = (i + 1) % size;
        }
        let mut st = [[0u64; 2]; 192];
        for (k, w) in st.iter_mut().enumerate() { for h in 0..2 { w[h] = p[4 * k + 2 * h] as u64 | ((p[4 * k + 2 * h + 1] as u64) << 32); } }
        for w in st.iter_mut().take(N) { w[0] = (w[0] & LOW) | HIGH; w[1] = (w[1] & LOW) | HIGH; }
        let t = [st[N][0] ^ FIX[0], st[N][1] ^ FIX[1]];
        let mut inner = (t[0] & PCV[0]) ^ (t[1] & PCV[1]);
        for s in [32, 16, 8, 4, 2, 1] { inner ^= inner >> s; }
        if inner & 1 == 0 { st[N][1] ^= 1; }
        Mt { st, vals: [0; 382], idx: 382 }
    }
    fn refill(&mut self) {
        let size = 191usize;
        let mut lung = self.st[N]; let mut arr = [[0u64; 2]; 191];
        let mut i = 0;
        while i < N - POS1 { arr[i] = recur(self.st[i], self.st[i + POS1], &mut lung); i += 1; }
        while i < N { arr[i] = recur(self.st[i], arr[i + POS1 - N], &mut lung); i += 1; }
        for j in 0..(2 * N - size) { self.st[j] = arr[j + size - N]; }
        self.st[N] = lung;
        for (k, w) in arr.iter().enumerate() { self.vals[2 * k] = w[0]; self.vals[2 * k + 1] = w[1]; }
        self.idx = 0;
    }
    pub fn rand(&mut self) -> f64 {
        if self.idx == 382 { self.refill(); }
        let v = f64::from_bits(self.vals[self.idx]); self.idx += 1; v - 1.0
    }
    fn raw52(&mut self) -> u64 {
        if self.idx == 382 { self.refill(); }
        let v = self.vals[self.idx]; self.idx += 1; v & LOW
    }
    pub fn randn(&mut self) -> f64 {
        use crate::zig_tables::{FI, KI, WI};
        const R: f64 = 3.6541528853610087963519472518;
        let r = self.raw52();
        let rabs = (r >> 1) as i64; let idx = (rabs & 0xFF) as usize;
        let x = (if r & 1 == 1 { -rabs } else { rabs }) as f64 * f64::from_bits(WI[idx]);
        if (rabs as u64) < KI[idx] { return x; }
        if idx == 0 {
            loop {
                let xx = -(1.0 / R) * (-self.rand()).ln_1p();
                let yy = -(-self.rand()).ln_1p();
                if yy + yy > xx * xx { return if (rabs >> 8) & 1 == 1 { -R - xx } else { R + xx }; }
            }
        }
        let (f0, f1) = (f64::from_bits(FI[idx - 1]), f64::from_bits(FI[idx]));
        if (f0 - f1) * self.rand() + f1 < racer_phys::jmath::expo::exp(-0.5 * x * x) { x } else { self.randn() }
    }
}
