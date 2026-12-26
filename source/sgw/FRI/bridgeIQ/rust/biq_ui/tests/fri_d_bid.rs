// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::bid_sim;
use biq_core::bidding_systems::get_system;
use biq_core::models::*;
use biq_ui::{flowtree, paths};

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}
fn deal(r: &mut Lcg) -> [Hand; 4] {
    let mut deck: Vec<u8> = (0..52).collect();
    for i in (1..52).rev() {
        let j = (r.next() % (i as u64 + 1)) as usize;
        deck.swap(i, j);
    }
    std::array::from_fn(|s| Hand { cards: deck[s * 13..s * 13 + 13].iter().map(|c| Card::from_code52(*c)).collect() })
}

fn main() {
    biq_ui::testenv::isolate();
    let env = paths::find_env().expect("env");
    let names = ["SAYC", "TwoOverOne", "Precision90M", "StandardAcol", "StandardFrench", "Rival"];
    let mut rng = Lcg(0xF1_0C_4A27);
    bid_sim::set_enabled(false);
    for a in 0..=154usize {
        let hands = deal(&mut rng);
        let sys = get_system(&env.sys_dir, names[a % names.len()]);
        let dealer = (a % 4) as Seat;
        let vul = [Vulnerability::None, Vulnerability::NS, Vulnerability::EW, Vulnerability::Both][a / 4 % 4];
        let mut auction: Vec<Bid> = vec![];
        while auction.len() < 44 {
            let seat = ((dealer as usize + auction.len()) % 4) as Seat;
            let b = flowtree::rule_call(&env.data_dir, &hands[seat as usize], seat, dealer, vul, &auction, &sys).expect("rule call");
            auction.push(b);
            let n = auction.len();
            let passes = auction.iter().rev().take_while(|b| b.is_pass).count();
            if (n >= 4 && passes == 3 && auction.iter().any(|b| !b.is_pass)) || passes == 4 {
                break;
            }
        }
        let k = auction.len();
        let i = (rng.next() as usize) % k;
        let _j = (i + 1 + (rng.next() as usize) % k.max(2).saturating_sub(1).max(1)) % k;
        if a == 154 {
            let idx = 5usize;
            let seat = ((dealer as usize + idx) % 4) as Seat;
            println!("auction 154: dealer {dealer} seat {seat} hand {} auction len {}", hands[seat as usize].cards.iter().map(|c| c.to_str()).collect::<Vec<_>>().join(" "), k);
            let mut counts = std::collections::BTreeMap::new();
            for _ in 0..40 {
                let b = flowtree::rule_call(&env.data_dir, &hands[seat as usize], seat, dealer, vul, &auction[..idx], &sys).unwrap();
                *counts.entry(flowtree::call_name(&b)).or_insert(0) += 1;
            }
            println!("quiet, 40 asks: {counts:?}");
            let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
            let st2 = stop.clone();
            let (dd, sd, h2) = (env.data_dir.clone(), env.sys_dir.clone(), hands[0].clone());
            let th = std::thread::spawn(move || {
                let other = get_system(&sd, "SAYC");
                while !st2.load(std::sync::atomic::Ordering::SeqCst) {
                    let _ = flowtree::rule_call(&dd, &h2, 0, 0, Vulnerability::None, &[], &other);
                }
            });
            let mut counts = std::collections::BTreeMap::new();
            for _ in 0..40 {
                let b = flowtree::rule_call(&env.data_dir, &hands[seat as usize], seat, dealer, vul, &auction[..idx], &sys).unwrap();
                *counts.entry(flowtree::call_name(&b)).or_insert(0) += 1;
            }
            println!("with a competing SAYC thread, 40 asks: {counts:?}");
            stop.store(true, std::sync::atomic::Ordering::SeqCst);
            th.join().unwrap();
            let off = std::env::var("BIQ_RS_FIXES_OFF").unwrap_or_default().contains("BIDDER_THREAD_SYSTEM") || std::env::var("BIQ_RS_FIXES").map(|v| v == "0").unwrap_or(false);
            if off {
                println!("fix BIDDER_THREAD_SYSTEM off: the race shows ({} different calls)", counts.len());
            } else {
                let ok = counts.len() == 1;
                println!("{} the position asked 40 times beside a thread bidding SAYC gives one call {counts:?}", if ok { "ok  " } else { "FAIL" });
                biq_core::game::exit_clean(if ok { 0 } else { 1 });
            }
        }
    }
    biq_core::game::exit_clean(0);
}
