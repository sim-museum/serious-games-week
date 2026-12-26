// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::bid_sim;
use biq_core::bidder::nb_top::get_bid;
use biq_core::bidder::reason_text::bid_from_str;
use biq_core::bidding_systems::get_system;
use biq_core::models::*;
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    if let Some(v) = std::env::var_os("BIQ_DATA_DIR") {
        return PathBuf::from(v);
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../bridgeIQ/backend/data")
}

fn call(system: &str, dealer: Seat, seat: Seat, hand: &str, auction: &str) -> String {
    bid_sim::set_enabled(false);
    let dd = data_dir();
    let sys = get_system(&dd.join("systems"), system);
    let a: Vec<Bid> = auction.split_whitespace().map(|s| bid_from_str(s).unwrap()).collect();
    let h = Hand::from_pbn(hand).unwrap();
    let (b, who) = get_bid(&dd, &h, seat, dealer, Vulnerability::NS, &a, &sys);
    assert!(who.starts_with("Native ("), "{who}");
    if b.is_pass {
        format!("P [{}]", b.explanation)
    } else if b.is_double {
        format!("X [{}]", b.explanation)
    } else {
        let s = ["S", "H", "D", "C", "NT"][b.suit.unwrap() as usize];
        format!("{}{} [{}]", b.level, s, b.explanation)
    }
}

fn is(system: &str, dealer: Seat, seat: Seat, hand: &str, auction: &str, want: &str) {
    let got = call(system, dealer, seat, hand, auction);
    assert!(got.starts_with(&format!("{want} ")), "{system} {hand} after {auction}: wanted {want}, got {got}");
}

const N: Seat = 0;
const S: Seat = 2;
const W: Seat = 3;

#[test]
fn board_19_balances_over_their_weak_two() {
    is("SAYC", W, N, "Q983.9.AT432.A84", "P P 2H P P", "X");
    let why = call("SAYC", W, N, "Q983.9.AT432.A84", "P P 2H P P");
    assert!(why.contains("Balancing"), "{why}");
}

#[test]
fn balancing_with_a_five_card_suit() {
    is("SAYC", W, N, "KJ874.92.Q73.K84", "P P 2H P P", "2S");
}

#[test]
fn direct_seat_is_unchanged() {
    let got = call("SAYC", W, N, "Q983.9.AT432.A84", "P 2H");
    assert!(!got.contains("Balancing"), "{got}");
    is("SAYC", W, N, "Q983.9.T5432.J84", "P P 2H P P", "P");
}

#[test]
fn board_95_reads_truscott_2nt_as_a_raise() {
    is("SAYC", S, S, "Q943.AK4.A94.J76", "1C X 2NT P", "3C");
    is("SAYC", S, S, "Q943.AK4.AK4.J76", "1C X 2NT P", "3NT");
}

const E: Seat = 1;

#[test]
fn board_66_overcalls_2c_with_a_good_five_card_suit() {
    is("SAYC", E, N, "A4.73.AT75.AQT98", "P P 1H", "2C");
}

#[test]
fn a_poor_five_card_suit_still_needs_more() {
    let got = call("SAYC", E, N, "A4.73.KT75.KJ985", "P P 1H");
    assert!(!got.starts_with("2C "), "{got}");
}

#[test]
fn natural_2nt_over_an_overcall_is_unchanged() {
    is("SAYC", S, S, "Q943.AK4.A94.J76", "1C 1H 2NT P", "3NT");
}
