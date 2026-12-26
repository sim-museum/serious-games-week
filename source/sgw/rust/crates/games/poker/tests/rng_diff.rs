// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::rng::PyRandom;
use serde_json::Value;

fn u64s(v: &Value) -> Vec<u64> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect()
}
fn i64s(v: &Value) -> Vec<i64> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect()
}

#[test]
fn rng_matches_cpython() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/poker/rng_corpus.jsonl");
    let text = std::fs::read_to_string(path).unwrap();
    let (mut total, mut bad) = (0usize, 0usize);
    let mut check = |name: &str, seed: &str, i: usize, ok: bool| {
        total += 1;
        if !ok {
            bad += 1;
            if bad < 10 {
                eprintln!("MISMATCH {name} seed {seed} index {i}");
            }
        }
    };
    for line in text.lines() {
        let rec: Value = serde_json::from_str(line).unwrap();
        let seed_s = rec["seed"].as_str().unwrap();
        let seed: u128 = seed_s.parse().unwrap();
        let mut r = PyRandom::new(seed);

        for (i, e) in u64s(&rec["random"]).iter().enumerate() {
            check("random", seed_s, i, r.random().to_bits() == *e);
        }
        r.seed(seed);
        let exp = u64s(&rec["getrandbits"]);
        let mut i = 0;
        for k in [1u32, 5, 17, 32, 33, 64] {
            for _ in 0..10000 / 6 {
                check("getrandbits", seed_s, i, r.getrandbits(k) as u64 == exp[i]);
                i += 1;
            }
        }
        r.seed(seed);
        let exp = u64s(&rec["randbelow"]);
        i = 0;
        for n in [1u64, 2, 3, 7, 52, 1000, (1 << 31) + 5, (1 << 40) + 3] {
            for _ in 0..10000 / 8 {
                check("randbelow", seed_s, i, r.randbelow(n) == exp[i]);
                i += 1;
            }
        }
        r.seed(seed);
        let exp = i64s(&rec["randint"]);
        i = 0;
        for (a, b) in [(1i64, 6i64), (-5, 5), (0, 1 << 33), (10, 10)] {
            for _ in 0..10000 / 4 {
                check("randint", seed_s, i, r.randint(a, b) == exp[i]);
                i += 1;
            }
        }
        r.seed(seed);
        let exp = i64s(&rec["randrange"]);
        i = 0;
        for _ in 0..2500 {
            check("randrange1", seed_s, i, r.randrange(0, 10) == exp[i]);
            i += 1;
        }
        for _ in 0..2500 {
            check("randrange2", seed_s, i, r.randrange(3, 100) == exp[i]);
            i += 1;
        }
        for _ in 0..2500 {
            check("randrange3", seed_s, i, r.randrange_step(0, 100, 7) == exp[i]);
            i += 1;
        }
        for _ in 0..2500 {
            check("randrange4", seed_s, i, r.randrange_step(50, 0, -3) == exp[i]);
            i += 1;
        }
        r.seed(seed);
        let seq: Vec<i64> = (0..52).map(|x| x * 3).collect();
        for (i, e) in i64s(&rec["choice"]).iter().enumerate() {
            check("choice", seed_s, i, r.choice(&seq) == e);
        }
        r.seed(seed);
        let exp = rec["shuffle"].as_array().unwrap();
        i = 0;
        for n in [2usize, 3, 10, 52] {
            for _ in 0..10000 / 4 / n + 1 {
                let mut x: Vec<i64> = (0..n as i64).collect();
                r.shuffle(&mut x);
                check("shuffle", seed_s, i, x == i64s(&exp[i]));
                i += 1;
            }
        }
        r.seed(seed);
        let exp = rec["sample"].as_array().unwrap();
        i = 0;
        for (n, k) in [(52usize, 7usize), (10, 3), (30, 25), (100, 5), (1000, 4), (5, 5)] {
            let pop: Vec<i64> = (0..n as i64).collect();
            for _ in 0..200 {
                check("sample", seed_s, i, r.sample(&pop, k) == i64s(&exp[i]));
                i += 1;
            }
        }
        r.seed(seed);
        let exp = u64s(&rec["uniform"]);
        i = 0;
        for (a, b) in [(0.9, 1.1), (-3.0, 7.5)] {
            for _ in 0..5000 {
                check("uniform", seed_s, i, r.uniform(a, b).to_bits() == exp[i]);
                i += 1;
            }
        }
        r.seed(seed);
        let exp = u64s(&rec["gauss"]);
        i = 0;
        for (mu, s) in [(0.0, 1.0), (5.0, 2.5)] {
            for _ in 0..5000 {
                check("gauss", seed_s, i, r.gauss(mu, s).to_bits() == exp[i]);
                i += 1;
            }
        }
        r.seed(seed);
        let exp = u64s(&rec["mixed"]);
        for i in 0..10000 {
            let v = match i % 4 {
                0 => r.random().to_bits(),
                1 => r.getrandbits(7) as u64,
                2 => r.randint(0, 51) as u64,
                _ => r.uniform(0.5, 0.75).to_bits(),
            };
            check("mixed", seed_s, i, v == exp[i]);
        }
    }
    eprintln!("rng comparisons: {total}, mismatches: {bad}");
    assert_eq!(bad, 0);
}
