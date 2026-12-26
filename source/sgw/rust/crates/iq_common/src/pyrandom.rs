// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub fn floor_div(a: i128, b: i128) -> i128 {
    let q = a / b;
    if (a % b != 0) && ((a < 0) != (b < 0)) { q - 1 } else { q }
}

const N: usize = 624;
const M: usize = 397;

#[derive(Clone, Debug)]
pub struct PyRandom {
    mt: [u32; N],
    idx: usize,
    gauss_next: Option<f64>,
}

impl PyRandom {
    pub fn new(seed: u128) -> Self {
        let mut r = PyRandom { mt: [0; N], idx: N + 1, gauss_next: None };
        r.seed(seed);
        r
    }

    pub fn seed(&mut self, seed: u128) {
        let mut key: Vec<u32> = Vec::new();
        let mut s = seed;
        while s != 0 {
            key.push(s as u32);
            s >>= 32;
        }
        if key.is_empty() {
            key.push(0);
        }
        self.init_by_array(&key);
        self.gauss_next = None;
    }

    fn init_genrand(&mut self, s: u32) {
        self.mt[0] = s;
        for i in 1..N {
            self.mt[i] = 1812433253u32
                .wrapping_mul(self.mt[i - 1] ^ (self.mt[i - 1] >> 30))
                .wrapping_add(i as u32);
        }
        self.idx = N;
    }

    fn init_by_array(&mut self, key: &[u32]) {
        self.init_genrand(19650218);
        let (mut i, mut j) = (1usize, 0usize);
        let kl = key.len();
        for _ in 0..N.max(kl) {
            self.mt[i] = (self.mt[i]
                ^ (self.mt[i - 1] ^ (self.mt[i - 1] >> 30)).wrapping_mul(1664525))
            .wrapping_add(key[j])
            .wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= N {
                self.mt[0] = self.mt[N - 1];
                i = 1;
            }
            if j >= kl {
                j = 0;
            }
        }
        for _ in 0..N - 1 {
            self.mt[i] = (self.mt[i]
                ^ (self.mt[i - 1] ^ (self.mt[i - 1] >> 30)).wrapping_mul(1566083941))
            .wrapping_sub(i as u32);
            i += 1;
            if i >= N {
                self.mt[0] = self.mt[N - 1];
                i = 1;
            }
        }
        self.mt[0] = 0x8000_0000;
        self.idx = N;
    }

    pub fn genrand_u32(&mut self) -> u32 {
        const MATRIX_A: u32 = 0x9908_b0df;
        const UPPER: u32 = 0x8000_0000;
        const LOWER: u32 = 0x7fff_ffff;
        if self.idx >= N {
            let mag = |y: u32| if y & 1 != 0 { MATRIX_A } else { 0 };
            for kk in 0..N - M {
                let y = (self.mt[kk] & UPPER) | (self.mt[kk + 1] & LOWER);
                self.mt[kk] = self.mt[kk + M] ^ (y >> 1) ^ mag(y);
            }
            for kk in N - M..N - 1 {
                let y = (self.mt[kk] & UPPER) | (self.mt[kk + 1] & LOWER);
                self.mt[kk] = self.mt[kk + M - N] ^ (y >> 1) ^ mag(y);
            }
            let y = (self.mt[N - 1] & UPPER) | (self.mt[0] & LOWER);
            self.mt[N - 1] = self.mt[M - 1] ^ (y >> 1) ^ mag(y);
            self.idx = 0;
        }
        let mut y = self.mt[self.idx];
        self.idx += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        y
    }

    pub fn random(&mut self) -> f64 {
        let a = (self.genrand_u32() >> 5) as f64;
        let b = (self.genrand_u32() >> 6) as f64;
        (a * 67108864.0 + b) * (1.0 / 9007199254740992.0)
    }

    pub fn getrandbits(&mut self, k: u32) -> u128 {
        if k == 0 {
            return 0;
        }
        if k <= 32 {
            return (self.genrand_u32() >> (32 - k)) as u128;
        }
        let words = (k - 1) / 32 + 1;
        let mut rem = k;
        let mut x: u128 = 0;
        for i in 0..words {
            let mut r = self.genrand_u32();
            if rem < 32 {
                r >>= 32 - rem;
            }
            x |= (r as u128) << (32 * i);
            rem = rem.saturating_sub(32);
        }
        x
    }

    pub fn randbelow(&mut self, n: u64) -> u64 {
        if n == 0 {
            return 0;
        }
        let k = 64 - n.leading_zeros();
        loop {
            let r = self.getrandbits(k) as u64;
            if r < n {
                return r;
            }
        }
    }

    pub fn randrange_step(&mut self, start: i64, stop: i64, step: i64) -> i64 {
        assert!(step != 0, "zero step for randrange()");
        let (istart, istop, istep) = (start as i128, stop as i128, step as i128);
        let width = istop - istart;
        let n = if istep > 0 {
            floor_div(width + istep - 1, istep)
        } else {
            floor_div(width + istep + 1, istep)
        };
        assert!(n > 0, "empty range for randrange()");
        (istart + istep * self.randbelow(n as u64) as i128) as i64
    }

    pub fn randrange(&mut self, start: i64, stop: i64) -> i64 {
        assert!(stop > start, "empty range for randrange()");
        start + self.randbelow((stop as i128 - start as i128) as u64) as i64
    }

    pub fn randint(&mut self, a: i64, b: i64) -> i64 {
        self.randrange(a, b + 1)
    }

    pub fn choice<'a, T>(&mut self, seq: &'a [T]) -> &'a T {
        assert!(!seq.is_empty(), "cannot choose from an empty sequence");
        &seq[self.randbelow(seq.len() as u64) as usize]
    }

    pub fn shuffle<T>(&mut self, x: &mut [T]) {
        for i in (1..x.len()).rev() {
            let j = self.randbelow(i as u64 + 1) as usize;
            x.swap(i, j);
        }
    }

    pub fn sample<T: Clone>(&mut self, population: &[T], k: usize) -> Vec<T> {
        let n = population.len();
        assert!(k <= n, "Sample larger than population or is negative");
        let mut setsize: u64 = 21;
        if k > 5 {
            let x = ((k * 3) as f64).ln() / 4f64.ln();
            setsize += 4u64.pow(x.ceil() as u32);
        }
        let mut result = Vec::with_capacity(k);
        if (n as u64) <= setsize {
            let mut pool: Vec<T> = population.to_vec();
            for i in 0..k {
                let j = self.randbelow((n - i) as u64) as usize;
                result.push(pool[j].clone());
                pool[j] = pool[n - i - 1].clone();
            }
        } else {
            let mut selected = std::collections::HashSet::new();
            for _ in 0..k {
                let mut j = self.randbelow(n as u64) as usize;
                while selected.contains(&j) {
                    j = self.randbelow(n as u64) as usize;
                }
                selected.insert(j);
                result.push(population[j].clone());
            }
        }
        result
    }

    pub fn uniform(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.random()
    }

    pub fn gauss(&mut self, mu: f64, sigma: f64) -> f64 {
        let z = match self.gauss_next.take() {
            Some(z) => z,
            None => {
                let x2pi = self.random() * std::f64::consts::TAU;
                let g2rad = (-2.0 * (1.0 - self.random()).ln()).sqrt();
                self.gauss_next = Some(x2pi.sin() * g2rad);
                x2pi.cos() * g2rad
            }
        };
        mu + z * sigma
    }

    pub fn choices<'a, T>(&mut self, population: &'a [T], k: usize) -> Vec<&'a T> {
        assert!(!population.is_empty(), "Cannot choose from an empty sequence");
        let n = population.len() as f64;
        (0..k).map(|_| &population[(self.random() * n) as usize]).collect()
    }

    pub fn choices_weighted<'a, T>(&mut self, population: &'a [T], weights: &[f64], k: usize) -> Vec<&'a T> {
        assert_eq!(population.len(), weights.len(), "The number of weights does not match the population");
        let mut cum = Vec::with_capacity(weights.len());
        let mut acc = 0.0f64;
        for (i, w) in weights.iter().enumerate() {
            acc = if i == 0 { *w } else { acc + w };
            cum.push(acc);
        }
        let total = *cum.last().expect("empty population");
        let hi = cum.len() - 1;
        (0..k)
            .map(|_| {
                let x = self.random() * total;
                let (mut lo, mut h) = (0usize, hi);
                while lo < h {
                    let mid = (lo + h) / 2;
                    if x < cum[mid] {
                        h = mid;
                    } else {
                        lo = mid + 1;
                    }
                }
                &population[lo]
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_cpython_values() {
        let mut r = PyRandom::new(12345);
        assert_eq!(
            [r.random(), r.random(), r.random()],
            [0.41661987254534116, 0.010169169457068361, 0.8252065092537432]
        );
        let mut r = PyRandom::new((1u128 << 70) + 5);
        assert_eq!(r.getrandbits(40), 427206651051);
        assert_eq!(r.getrandbits(100), 425329132329034612765604518161);
        assert_eq!(r.randrange_step(10, 1000, 7), 612);
        assert_eq!(r.randint(-5, 5), -5);
        let mut r = PyRandom::new(7);
        let mut x: Vec<i32> = (0..10).collect();
        r.shuffle(&mut x);
        assert_eq!(x, [8, 3, 1, 4, 7, 0, 9, 6, 2, 5]);
        let pop: Vec<i32> = (0..100).collect();
        assert_eq!(r.sample(&pop, 8), [64, 27, 4, 11, 55, 53, 8, 30]);
        let pop: Vec<i32> = (0..30).collect();
        assert_eq!(r.sample(&pop, 3), [2, 17, 13]);
        assert_eq!(r.uniform(2.0, 5.0), 2.1773315182369677);
        assert_eq!(r.gauss(0.0, 1.0), -2.2249434239689014);
        assert_eq!(r.gauss(0.0, 1.0), -0.9703585588416066);
        let mut r = PyRandom::new(99);
        let pop: Vec<i32> = (0..5).collect();
        let got: Vec<i32> = r.choices(&pop, 6).into_iter().copied().collect();
        assert_eq!(got, [2, 1, 0, 1, 3, 1]);
        let got: String = r.choices_weighted(&['a', 'b', 'c'], &[1.0, 2.0, 3.5], 5).into_iter().collect();
        assert_eq!(got, "bcccc");
        assert_eq!(*r.choice(&[1, 2, 3]), 2);
        assert_eq!(r.random(), 0.7222256110103135);
    }
}
