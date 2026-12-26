// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::cards::{evaluate, evaluate_slow, parse_cards, Card};
use poker::equity::{calc_equity_hidden, calc_equity_perfect, calc_multiway_equity};
use poker::rng::PyRandom;
use serde_json::Value;

fn cards(v: &Value) -> Vec<Card> {
    parse_cards(v.as_str().unwrap()).unwrap()
}

#[test]
fn equity_matches_python() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/poker/equity_corpus.jsonl");
    let text = std::fs::read_to_string(path).unwrap();
    let mut total = [0usize; 3];
    let mut bad = [0usize; 3];
    for line in text.lines() {
        let r: Value = serde_json::from_str(line).unwrap();
        let k = r["k"].as_str().unwrap();
        let mut rng = PyRandom::new(r["seed"].as_u64().unwrap() as u128);
        let it = r["it"].as_i64().unwrap();
        let board = cards(&r["board"]);
        let got: Vec<u64> = match k {
            "h" => {
                let n = r["n"].as_u64().unwrap() as usize;
                vec![calc_equity_hidden(&cards(&r["hero"]), &board, it, n, &mut rng).to_bits()]
            }
            "p" => {
                let vil: Vec<Vec<Card>> = r["vil"].as_array().unwrap().iter().map(cards).collect();
                vec![calc_equity_perfect(&cards(&r["hero"]), &vil, &board, it, &mut rng).to_bits()]
            }
            _ => {
                let hands: Vec<Vec<Card>> = r["hands"].as_array().unwrap().iter().map(cards).collect();
                calc_multiway_equity(&hands, &board, it, &mut rng).iter().map(|x| x.to_bits()).collect()
            }
        };
        let want: Vec<u64> = r["eq"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect();
        let nx = rng.random().to_bits();
        let ki = match k {
            "h" => 0,
            "p" => 1,
            _ => 2,
        };
        total[ki] += 1;
        if got != want || nx != r["nx"].as_u64().unwrap() {
            bad[ki] += 1;
            if bad[ki] <= 3 {
                eprintln!("MISMATCH {line}\n got {got:?} next-matches {}", nx == r["nx"].as_u64().unwrap());
            }
        }
    }
    eprintln!("equity queries compared (hidden, perfect, multiway): {total:?}, mismatches: {bad:?}");
    assert_eq!(bad, [0, 0, 0]);
}

#[test]
fn fast_evaluator_equals_reference() {
    let mut rng = PyRandom::new(99);
    let mut n = 0;
    for _ in 0..300_000 {
        let mut d: Vec<Card> = (0..52).map(Card).collect();
        rng.shuffle(&mut d);
        let k = 5 + (n % 3);
        assert_eq!(evaluate(&d[..k]), evaluate_slow(&d[..k]), "{:?}", &d[..k]);
        n += 1;
    }
    for _ in 0..200_000 {
        let k = 5 + (n % 3);
        let hand: Vec<Card> = {
            let mut d: Vec<Card> = (0..52).map(Card).filter(|c| c.rank() < 5 || c.rank() == 12).collect();
            rng.shuffle(&mut d);
            d.truncate(k);
            d
        };
        assert_eq!(evaluate(&hand), evaluate_slow(&hand), "{:?}", hand);
        n += 1;
    }
}
