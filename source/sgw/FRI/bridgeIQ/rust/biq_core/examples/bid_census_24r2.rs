// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::bid_sim;
use biq_core::bidder::nb_top::get_bid;
use biq_core::bidding_systems::get_system;
use biq_core::game::bid_to_str;
use biq_core::models::*;
use std::io::Write;
use std::path::PathBuf;

fn splitmix(x: &mut u64) -> u64 {
    *x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n: u64 = a[1].parse().unwrap();
    let out = &a[2];
    let dd = PathBuf::from(&a[3]);
    bid_sim::set_enabled(false);
    let names = ["SAYC", "Precision90M", "StandardAcol", "TwoOverOne"];
    let systems: Vec<_> = names.iter().map(|s| get_system(&dd.join("systems"), s)).collect();
    let vuls = [Vulnerability::None, Vulnerability::NS, Vulnerability::EW, Vulnerability::Both];
    let mut f = std::fs::File::create(out).unwrap();
    for id in 0..n {
        let mut rng = 0x24_2024_u64 ^ id.wrapping_mul(0x1000_0001);
        let mut deck: Vec<u8> = (0..52).collect();
        for i in (1..52).rev() {
            let j = (splitmix(&mut rng) % (i as u64 + 1)) as usize;
            deck.swap(i, j);
        }
        let hands: Vec<Hand> = (0..4).map(|s| Hand { cards: deck[s * 13..s * 13 + 13].iter().map(|&c| Card::from_code52(c)).collect() }).collect();
        let si = (id % 4) as usize;
        let sys = &systems[si];
        let dealer = (id % 4) as Seat;
        let vul = vuls[((id / 4 + id) % 4) as usize];
        let mut auction: Vec<Bid> = Vec::new();
        let mut seat = dealer;
        let mut errs = 0;
        loop {
            let (b, who) = get_bid(&dd, &hands[seat as usize], seat, dealer, vul, &auction, sys);
            if !who.starts_with("Native (") {
                errs += 1;
            }
            auction.push(b);
            let k = auction.len();
            let all_pass = auction.iter().all(|b| b.is_pass);
            if (all_pass && k == 4) || (!all_pass && k >= 4 && auction[k - 3..].iter().all(|b| b.is_pass)) || k > 60 {
                break;
            }
            seat = (seat + 1) % 4;
        }
        let calls: Vec<String> = auction.iter().map(bid_to_str).collect();
        let why: Vec<String> = auction.iter().map(|b| b.explanation.replace('\t', " ")).collect();
        let pbn: Vec<String> = hands.iter().map(|h| h.to_pbn()).collect();
        writeln!(f, "{id}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{}", names[si], "NESW".chars().nth(dealer as usize).unwrap(), vul, calls.join(" "), errs, pbn.join(" "), why.join(" || ")).unwrap();
    }
}
