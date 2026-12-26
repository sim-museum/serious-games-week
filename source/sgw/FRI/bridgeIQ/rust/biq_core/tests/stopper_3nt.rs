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
    let (b, who) = get_bid(&dd, &h, seat, dealer, Vulnerability::EW, &a, &sys);
    assert!(who.starts_with("Native ("), "{who}");
    if b.is_pass {
        "P".into()
    } else if b.is_double {
        "X".into()
    } else {
        let s = ["S", "H", "D", "C", "NT"][b.suit.unwrap() as usize];
        format!("{}{} [{}]", b.level, s, b.explanation)
    }
}

fn is(system: &str, hand: &str, auction: &str, want: &str) {
    let got = call(system, 2, 2, hand, auction);
    assert!(got.starts_with(&format!("{want} ")), "{system} {hand} after {auction}: wanted {want}, got {got}");
}

const B947: &str = "Q.KT862.Q3.AKJ74";
const AUC: &str = "1H P 1S P 2C P 3S P";

#[test]
fn board_947_bids_the_spade_game_not_3nt() {
    is("Precision90M", B947, AUC, "4S");
    is("SAYC", B947, AUC, "4S");
    is("StandardAcol", B947, AUC, "4S");
    let why = call("Precision90M", 2, 2, B947, AUC);
    assert!(why.contains("no stopper in D for 3NT"), "{why}");
}

#[test]
fn a_stopper_in_the_unbid_suit_keeps_3nt() {
    is("Precision90M", "Q.KT862.A3.KJ74", AUC, "3NT");
    is("Precision90M", "Q.KT862.K73.AJ74", AUC, "3NT");
}

#[test]
fn no_major_fit_keeps_3nt_even_unstopped() {
    is("SAYC", B947, "1H P 1S P 2C P 3C P", "3NT");
}
