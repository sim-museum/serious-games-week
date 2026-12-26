// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::dds;
use std::time::Instant;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.below(i + 1));
        }
    }
}

fn pbn(hands: &[Vec<u8>; 4]) -> String {
    let r = b"AKQJT98765432";
    let parts: Vec<String> = hands
        .iter()
        .map(|h| {
            let mut h = h.clone();
            h.sort();
            (0..4).map(|s| h.iter().filter(|&&c| c / 13 == s).map(|&c| r[(c % 13) as usize] as char).collect::<String>()).collect::<Vec<_>>().join(".")
        })
        .collect();
    format!("N:{}", parts.join(" "))
}

fn main() {
    let a: Vec<usize> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let (npos, nsamp, threads) = (*a.first().unwrap_or(&40), *a.get(1).unwrap_or(&64), *a.get(2).unwrap_or(&16));
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let (mut t_seq, mut t_par, mut same, mut cards) = (0.0, 0.0, 0, 0usize);
    for _ in 0..npos {
        let mut deck: Vec<u8> = (0..52).collect();
        rng.shuffle(&mut deck);
        let gone = rng.below(6);
        let mut hands: [Vec<u8>; 4] = std::array::from_fn(|i| deck[i * 13..(i + 1) * 13 - gone].to_vec());
        let on_play = 0usize;
        let mut samples = Vec::new();
        for _ in 0..nsamp {
            let mut pool: Vec<u8> = hands[1..].iter().flatten().copied().collect();
            rng.shuffle(&mut pool);
            let n = hands[1].len();
            hands[1] = pool[..n].to_vec();
            hands[2] = pool[n..2 * n].to_vec();
            hands[3] = pool[2 * n..].to_vec();
            samples.push(pbn(&hands));
        }
        let refs: Vec<&str> = samples.iter().map(|s| s.as_str()).collect();
        let strain = 1 + rng.below(5) as i32;
        let t0 = Instant::now();
        let s = dds::solve(strain, on_play as i32, &[], &refs, 3);
        let t1 = Instant::now();
        let p = dds::solve_parallel(strain, on_play as i32, &[], &refs, 3, threads);
        let t2 = Instant::now();
        t_seq += (t1 - t0).as_secs_f64();
        t_par += (t2 - t1).as_secs_f64();
        cards += s.len();
        if s == p {
            same += 1;
        }
    }
    println!("positions {npos} x {nsamp} samples, {threads} threads: identical {same}/{npos} ({cards} card entries)");
    println!("sequential {t_seq:.2} s, parallel {t_par:.2} s, speed-up {:.1}x", t_seq / t_par);
}
