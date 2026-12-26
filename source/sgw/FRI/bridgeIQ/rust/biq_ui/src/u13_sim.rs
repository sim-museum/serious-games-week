// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_core::scoring::calculate_contract_score;
use std::sync::atomic::{AtomicBool, Ordering};

pub const CANDIDATES: [&str; 16] = ["PASS", "1C", "1D", "1H", "1S", "1NT", "2C", "2D", "2H", "2S", "2NT", "3C", "3D", "3H", "3S", "3NT"];

pub fn bid_of(s: &str) -> Bid {
    if s == "PASS" {
        return biq_core::game::pass();
    }
    let level = s[..1].parse::<i64>().unwrap_or(1);
    let suit = if s.ends_with("NT") { NOTRUMP } else { suit_from_char(s.chars().nth(1).unwrap_or('N')).unwrap_or(NOTRUMP) };
    biq_core::game::level_bid(level, suit)
}

pub fn score_to_imp(diff: f64) -> f64 {
    const T: [(f64, f64); 24] = [
        (10.0, 0.0), (40.0, 1.0), (80.0, 2.0), (120.0, 3.0), (160.0, 4.0), (210.0, 5.0), (260.0, 6.0), (310.0, 7.0), (360.0, 8.0), (420.0, 9.0), (490.0, 10.0), (590.0, 11.0),
        (740.0, 12.0), (890.0, 13.0), (1090.0, 14.0), (1290.0, 15.0), (1490.0, 16.0), (1740.0, 17.0), (1990.0, 18.0), (2240.0, 19.0), (2490.0, 20.0), (2990.0, 21.0), (3490.0, 22.0), (3990.0, 23.0),
    ];
    let sign = if diff >= 0.0 { 1.0 } else { -1.0 };
    let a = diff.abs();
    for (t, i) in T {
        if a <= t {
            return sign * i;
        }
    }
    sign * 24.0
}

#[derive(Clone, Debug, PartialEq)]
pub struct SimResult {
    pub bid: String,
    pub avg_score: f64,
    pub avg_imp: f64,
    pub avg_mp: f64,
    pub avg_tricks: f64,
    pub samples: usize,
}

pub fn sample_deals(known: &[Card], seat: Seat, n: usize) -> Vec<[Vec<Card>; 4]> {
    let known_codes: Vec<u8> = known.iter().map(|c| c.code52()).collect();
    let rest: Vec<u8> = (0..52u8).filter(|c| !known_codes.contains(c)).collect();
    (0..n)
        .map(|k| {
            let mut v = rest.clone();
            let mut x = (k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(0xD1B5_4A32_D192_ED03);
            let mut next = || {
                x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
                let mut z = x;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                z ^ (z >> 31)
            };
            for i in (1..v.len()).rev() {
                let j = (next() % (i as u64 + 1)) as usize;
                v.swap(i, j);
            }
            let mut hands: [Vec<Card>; 4] = Default::default();
            hands[seat as usize] = known.to_vec();
            let mut at = 0;
            for s in 0..4u8 {
                if s == seat {
                    continue;
                }
                hands[s as usize] = v[at * 13..(at + 1) * 13].iter().map(|c| Card::from_code52(*c)).collect();
                at += 1;
            }
            hands
        })
        .collect()
}

pub fn settle(auction: &[Bid], call: &Bid, dealer: Seat, seat: Seat) -> Option<(Contract, bool)> {
    let mut a = auction.to_vec();
    a.push(call.clone());
    let (c, _) = crate::u13_lin::derive_contract(&a, dealer)?;
    Some((c, seat_is_ns(c.declarer) == seat_is_ns(seat)))
}

pub fn run(
    samples: &[[Vec<Card>; 4]],
    seat: Seat,
    dealer: Seat,
    vul: Vulnerability,
    auction: &[Bid],
    candidates: &[Bid],
    names: &[String],
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(usize, usize),
) -> Vec<SimResult> {
    let contracts: Vec<Option<(Contract, bool)>> = candidates.iter().map(|b| settle(auction, b, dealer, seat)).collect();
    let mut data: Vec<(Vec<f64>, Vec<f64>)> = candidates.iter().map(|_| (vec![], vec![])).collect();
    let chunk = 10;
    let mut done = 0;
    'all: for part in samples.chunks(chunk) {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        let pbns: Vec<String> = part.iter().map(crate::after::deal_pbn).collect();
        let refs: Vec<&str> = pbns.iter().map(|s| s.as_str()).collect();
        let tables = match biq_core::dds::solve_dd_tables(&refs, [true; 5]) {
            Ok(t) => t,
            Err(_) => break 'all,
        };
        for table in &tables {
            for (ci, c) in contracts.iter().enumerate() {
                match c {
                    None => {
                        data[ci].0.push(0.0);
                        data[ci].1.push(0.0);
                    }
                    Some((con, ours)) => {
                        let tricks = table[con.declarer as usize][con.suit as usize].unwrap_or(0);
                        let score = calculate_contract_score(con, tricks, vul.is_vulnerable(con.declarer)) as f64;
                        data[ci].0.push(if *ours { score } else { -score });
                        data[ci].1.push(tricks as f64);
                    }
                }
            }
        }
        done += part.len();
        progress(done, samples.len());
    }
    let mut results: Vec<SimResult> = vec![];
    for (ci, (sc, tr)) in data.iter().enumerate() {
        if sc.is_empty() {
            continue;
        }
        results.push(SimResult { bid: names[ci].clone(), avg_score: sc.iter().sum::<f64>() / sc.len() as f64, avg_imp: 0.0, avg_mp: 0.0, avg_tricks: tr.iter().sum::<f64>() / tr.len() as f64, samples: sc.len() });
    }
    if results.len() > 1 {
        let baseline = results.iter().map(|r| r.avg_score).sum::<f64>() / results.len() as f64;
        for r in results.iter_mut() {
            r.avg_imp = score_to_imp(r.avg_score - baseline);
        }
    }
    if !results.is_empty() {
        let mut order: Vec<usize> = (0..results.len()).collect();
        order.sort_by(|a, b| results[*a].avg_score.partial_cmp(&results[*b].avg_score).unwrap_or(std::cmp::Ordering::Equal));
        let n = order.len();
        for (rank, i) in order.into_iter().enumerate() {
            results[i].avg_mp = if n > 1 { (rank as f64 / (n - 1).max(1) as f64) * 100.0 } else { 50.0 };
        }
    }
    results
}

pub fn table_lines(results: &[SimResult]) -> Vec<String> {
    let mut v: Vec<&SimResult> = results.iter().collect();
    v.sort_by(|a, b| b.avg_imp.partial_cmp(&a.avg_imp).unwrap_or(std::cmp::Ordering::Equal));
    let mut out = vec![format!("{:<6} {:>10} {:>8} {:>8} {:>10}", "Bid", "Avg Score", "Avg IMP", "Avg MP%", "Avg Tricks")];
    for r in v {
        out.push(format!("{:<6} {:>10.1} {:>8.2} {:>7.1}% {:>10.2}", r.bid, r.avg_score, r.avg_imp, r.avg_mp, r.avg_tricks));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imp_thresholds_are_pyqts() {
        assert_eq!(score_to_imp(10.0), 0.0);
        assert_eq!(score_to_imp(10.5), 1.0);
        assert_eq!(score_to_imp(-40.0), -1.0);
        assert_eq!(score_to_imp(4000.0), 24.0);
        assert_eq!(score_to_imp(-5000.0), -24.0);
    }

    #[test]
    fn samples_keep_the_known_hand_and_deal_everything() {
        let known: Vec<Card> = (0..13).map(|r| Card::new(SPADES, r)).collect();
        for d in sample_deals(&known, SOUTH, 3) {
            assert_eq!(d[SOUTH as usize], known);
            let mut all: Vec<u8> = d.iter().flatten().map(|c| c.code52()).collect();
            all.sort();
            all.dedup();
            assert_eq!(all.len(), 52);
            assert!(d.iter().all(|h| h.len() == 13));
        }
        assert_ne!(sample_deals(&known, SOUTH, 2)[0], sample_deals(&known, SOUTH, 2)[1]);
    }

    #[test]
    fn a_pass_of_the_opponents_contract_is_scored_for_the_opponents() {
        let a = vec![biq_core::game::level_bid(1, SPADES), biq_core::game::pass()];
        let (c, ours) = settle(&a, &biq_core::game::pass(), NORTH, SOUTH).unwrap();
        assert_eq!((c.declarer, ours), (NORTH, true));
        let b = vec![biq_core::game::level_bid(1, HEARTS)];
        let (c, ours) = settle(&b, &biq_core::game::pass(), EAST, SOUTH).unwrap();
        assert_eq!((c.declarer, ours), (EAST, false));
        assert!(settle(&[], &biq_core::game::pass(), NORTH, SOUTH).is_none());
    }
}
