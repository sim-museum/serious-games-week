// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::cards::{evaluate, handtype, parse_cards};

#[test]
fn evaluator_matches_eval7() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/poker/eval_corpus.txt");
    let text = std::fs::read_to_string(path).unwrap();
    let (mut total, mut bad) = (0usize, 0usize);
    for line in text.lines() {
        let mut it = line.splitn(3, ' ');
        let cards = parse_cards(it.next().unwrap()).unwrap();
        let want: u32 = it.next().unwrap().parse().unwrap();
        let want_t = it.next().unwrap();
        let got = evaluate(&cards);
        total += 1;
        if got != want || handtype(got) != want_t {
            bad += 1;
            if bad < 10 {
                eprintln!("MISMATCH {line}: got {got} {}", handtype(got));
            }
        }
    }
    eprintln!("evaluator comparisons: {total}, mismatches: {bad}");
    assert_eq!(bad, 0);
}
