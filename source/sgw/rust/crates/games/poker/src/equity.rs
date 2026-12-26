// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cards::{evaluate, Card, Deck};
use crate::rng::PyRandom;

fn shuffled_rest(dead: &[bool; 52], rng: &mut PyRandom) -> Deck {
    let mut d = Deck { cards: (0..52).filter(|&i| !dead[i as usize]).map(Card).collect() };
    d.shuffle(rng);
    d
}

fn concat(a: &[Card], b: &[Card]) -> Vec<Card> {
    let mut v = a.to_vec();
    v.extend_from_slice(b);
    v
}

pub fn calc_equity_hidden(
    hero: &[Card],
    board: &[Card],
    iterations: i64,
    num_opponents: usize,
    rng: &mut PyRandom,
) -> f64 {
    if hero.is_empty() {
        return 0.0;
    }
    let mut dead = [false; 52];
    for c in hero.iter().chain(board) {
        dead[c.0 as usize] = true;
    }
    let (mut wins, mut ties) = (0i64, 0i64);
    for _ in 0..iterations {
        let mut deck = shuffled_rest(&dead, rng);
        let need_opps = num_opponents * 2;
        let need_board = 5 - board.len();
        if deck.cards.len() < need_opps + need_board {
            break;
        }
        let opp_hands: Vec<Vec<Card>> = (0..num_opponents).map(|_| deck.deal(2)).collect();
        let full_board = if need_board > 0 { concat(board, &deck.deal(need_board)) } else { board.to_vec() };
        let hero_score = evaluate(&concat(hero, &full_board));
        let best_opp = opp_hands.iter().map(|h| evaluate(&concat(h, &full_board))).max().unwrap();
        if hero_score > best_opp {
            wins += 1;
        } else if hero_score == best_opp {
            ties += 1;
        }
    }
    (wins as f64 + ties as f64 / 2.0) / iterations as f64
}

pub fn calc_equity_perfect(
    hero: &[Card],
    villains: &[Vec<Card>],
    board: &[Card],
    iterations: i64,
    rng: &mut PyRandom,
) -> f64 {
    if hero.is_empty() {
        return 0.0;
    }
    let opp: Vec<&Vec<Card>> = villains.iter().filter(|h| !h.is_empty()).collect();
    let mut dead = [false; 52];
    for c in hero.iter().chain(board).chain(opp.iter().flat_map(|h| h.iter())) {
        dead[c.0 as usize] = true;
    }
    let (mut wins, mut ties) = (0i64, 0i64);
    for _ in 0..iterations {
        let mut deck = shuffled_rest(&dead, rng);
        let need = 5 - board.len();
        let runout = if need > 0 {
            if deck.cards.len() < need {
                break;
            }
            deck.deal(need)
        } else {
            vec![]
        };
        let full_board = concat(board, &runout);
        let hero_score = evaluate(&concat(hero, &full_board)) as i64;
        let mut best_opp = -1i64;
        for v in &opp {
            let s = evaluate(&concat(v, &full_board)) as i64;
            if s > best_opp {
                best_opp = s;
            }
        }
        if hero_score > best_opp {
            wins += 1;
        } else if hero_score == best_opp {
            ties += 1;
        }
    }
    (wins as f64 + ties as f64 / (opp.len() as f64 + 1.0)) / iterations as f64
}

pub fn calc_multiway_equity(hands_in: &[Vec<Card>], board: &[Card], iterations: i64, rng: &mut PyRandom) -> Vec<f64> {
    let hands: Vec<&Vec<Card>> = hands_in.iter().filter(|h| !h.is_empty()).collect();
    if hands.is_empty() {
        return vec![];
    }
    let mut dead = [false; 52];
    for c in hands.iter().flat_map(|h| h.iter()).chain(board) {
        dead[c.0 as usize] = true;
    }
    let mut wins = vec![0i64; hands.len()];
    let mut ties = vec![0f64; hands.len()];
    for _ in 0..iterations {
        let mut deck = shuffled_rest(&dead, rng);
        let need = 5 - board.len();
        let full_board = if need > 0 {
            if deck.cards.len() < need {
                continue;
            }
            concat(board, &deck.deal(need))
        } else {
            board.to_vec()
        };
        let scores: Vec<u32> = hands.iter().map(|h| evaluate(&concat(h, &full_board))).collect();
        let best = *scores.iter().max().unwrap();
        let winners: Vec<usize> = (0..hands.len()).filter(|&i| scores[i] == best).collect();
        if winners.len() == 1 {
            wins[winners[0]] += 1;
        } else {
            for &w in &winners {
                ties[w] += 1.0 / winners.len() as f64;
            }
        }
    }
    (0..hands.len()).map(|i| (wins[i] as f64 + ties[i]) / iterations as f64).collect()
}

pub fn calc_multiway_equity_unknown(hands_in: &[Vec<Card>], unknown: usize, board: &[Card], iterations: i64, rng: &mut PyRandom) -> Vec<f64> {
    let hands: Vec<&Vec<Card>> = hands_in.iter().filter(|h| !h.is_empty()).collect();
    if hands.is_empty() || iterations <= 0 {
        return vec![];
    }
    let mut dead = [false; 52];
    for c in hands.iter().flat_map(|h| h.iter()).chain(board) {
        dead[c.0 as usize] = true;
    }
    let need = 5usize.saturating_sub(board.len());
    let mut wins = vec![0f64; hands.len()];
    let mut done = 0i64;
    for _ in 0..iterations {
        let mut deck = shuffled_rest(&dead, rng);
        if deck.cards.len() < need + 2 * unknown {
            continue;
        }
        let others: Vec<Vec<Card>> = (0..unknown).map(|_| deck.deal(2)).collect();
        let full_board = concat(board, &deck.deal(need));
        let scores: Vec<u32> = hands.iter().map(|h| evaluate(&concat(h, &full_board))).collect();
        let other_scores: Vec<u32> = others.iter().map(|h| evaluate(&concat(h, &full_board))).collect();
        let best = scores.iter().chain(&other_scores).copied().max().unwrap_or(0);
        let n_best = scores.iter().chain(&other_scores).filter(|&&s| s == best).count();
        for (i, &s) in scores.iter().enumerate() {
            if s == best {
                wins[i] += 1.0 / n_best as f64;
            }
        }
        done += 1;
    }
    let n = done.max(1) as f64;
    wins.iter().map(|w| w / n).collect()
}
