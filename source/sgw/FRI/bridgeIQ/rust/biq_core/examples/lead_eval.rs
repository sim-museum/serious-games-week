// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::bid_sim as bs;
use biq_core::game::*;
use biq_core::models::*;
use biq_core::play::declarer_search as ds;
use biq_core::play::{lead_sim, nopeek};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

fn deal(seed: u64, n: u64) -> [Hand; 4] {
    let mut r = Lcg(seed.wrapping_mul(0x9E3779B97F4A7C15) ^ n.wrapping_mul(0xD1B54A32D192ED03) | 1);
    for _ in 0..8 {
        r.next();
    }
    let mut deck: Vec<u8> = (0..52).collect();
    for i in (1..52).rev() {
        let j = (r.next() % (i as u64 + 1)) as usize;
        deck.swap(i, j);
    }
    std::array::from_fn(|s| Hand { cards: deck[s * 13..s * 13 + 13].iter().map(|c| Card::from_code52(*c)).collect() })
}

fn apply_arm(spec: &str) {
    let mut it = spec.split(',');
    let kind = it.next().unwrap_or("rule");
    lead_sim::settings_mut(|s| {
        s.enabled = kind == "sim";
        s.n_samples = 48;
        s.sig = false;
        s.sig_margin = 0.5;
        s.sig_t = 2.0;
        s.budget = 8.0;
        s.learned = "sample".into();
        for kv in it {
            if let Some((k, v)) = kv.split_once('=') {
                match k {
                    "n" => s.n_samples = v.parse().unwrap(),
                    "sig" => s.sig = v == "1",
                    "margin" => s.sig_margin = v.parse().unwrap(),
                    "t" => s.sig_t = v.parse().unwrap(),
                    "budget" => s.budget = v.parse().unwrap(),
                    "learned" => s.learned = v.into(),
                    other => panic!("unknown arm key {other}"),
                }
            }
        }
    });
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (sys, data, system) = (&a[1], &a[2], &a[3]);
    let seed: u64 = a[4].parse().unwrap();
    let first: u64 = a[5].parse().unwrap();
    let count: u64 = a[6].parse().unwrap();
    let arms: Vec<String> = a[7..].to_vec();
    ds::set_paths(data, sys);
    let env = Env { sys_dir: sys.into(), data_dir: data.into() };
    let mut st = Settings::default();
    st.prefs.native_bidding_system = Some(system.clone());
    st.sim_bidding = false;
    st.apply_process();
    st.begin_play(&env);
    println!("# system {system} seed {seed} deals {first}..{} arms {arms:?}", first + count - 1);
    for n in first..first + count {
        let hands = deal(seed, n);
        let dealer = (n % 4) as Seat;
        let vul = [Vulnerability::None, Vulnerability::NS, Vulnerability::EW, Vulnerability::Both][(n / 4 % 4) as usize];
        let mut b = BoardState { board_number: n as i64, dealer, vulnerability: Some(vul), ..Default::default() };
        for s in 0..4 {
            b.hands[s] = Some(hands[s].clone());
        }
        st.begin_auction(&env);
        while !auction_over(&b.auction) && b.auction.len() < 60 {
            let seat = ((dealer as usize + b.auction.len()) % 4) as Seat;
            let (bid, _) = computer_call(&env, &st, &b, seat);
            b.auction.push(bid);
        }
        let Some(c) = determine_contract(&b.auction, dealer) else { continue };
        b.contract = Some(c);
        st.begin_play(&env);
        let leader = ((c.declarer as usize + 1) % 4) as Seat;
        let mut full: bs::Layout = Default::default();
        for s in 0..4 {
            full[s] = hands[s].cards.iter().map(bs::_code).collect();
        }
        let pbn = bs::_pbn(&full);
        let res = biq_core::dds::solve(c.suit as i32 + 1, leader as i32, &[], &[pbn.as_str()], 3);
        let dbl: i64 = if c.redoubled { 2 } else if c.doubled { 1 } else { 0 };
        let vul_d = bs::_side_vul(vul, c.declarer);
        for arm in &arms {
            apply_arm(arm);
            ds::seed_global((seed ^ n) as u128);
            let rb = nopeek::redact(&b, leader, &[]);
            let card = nopeek::_opening_lead(&rb, leader, &mut nopeek::Explain::off()).ok();
            let Some(card) = card else { continue };
            let code = bs::_code(&card);
            let Some((_, t)) = res.iter().find(|(k, _)| *k == code) else { continue };
            let Some(&t) = t.first() else { continue };
            let score = bs::duplicate_score(c.level as i64, c.suit, 13 - t as i64, vul_d, dbl);
            println!("{n}\t{arm}\t{}\t{}\t{}\t{}", card.to_str(), score, t, c.to_str());
        }
    }
    exit_clean(0);
}
