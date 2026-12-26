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

fn vul_of(v: &str) -> Vulnerability {
    match v {
        "NS" => Vulnerability::NS,
        "EW" => Vulnerability::EW,
        "Both" | "All" => Vulnerability::Both,
        _ => Vulnerability::None,
    }
}

fn call_v(system: &str, dealer: Seat, seat: Seat, vul: &str, hand: &str, auction: &str) -> String {
    bid_sim::set_enabled(false);
    let dd = data_dir();
    let sys = get_system(&dd.join("systems"), system);
    let a: Vec<Bid> = auction.split_whitespace().map(|s| bid_from_str(s).unwrap()).collect();
    let h = Hand::from_pbn(hand).unwrap();
    let (b, who) = get_bid(&dd, &h, seat, dealer, vul_of(vul), &a, &sys);
    assert!(who.starts_with("Native ("), "{who}");
    if b.is_pass {
        format!("P [{}]", b.explanation)
    } else if b.is_double {
        format!("X [{}]", b.explanation)
    } else if b.is_redouble {
        format!("XX [{}]", b.explanation)
    } else {
        let s = ["S", "H", "D", "C", "NT"][b.suit.unwrap() as usize];
        format!("{}{} [{}]", b.level, s, b.explanation)
    }
}

fn call_sw(on: bool, system: &str, dealer: Seat, seat: Seat, hand: &str, auction: &str) -> String {
    biq_core::fixes::set_bid_24r2_thread(Some(on));
    let got = call_v(system, dealer, seat, "None", hand, auction);
    biq_core::fixes::set_bid_24r2_thread(None);
    got
}

const N: Seat = 0;
const E: Seat = 1;
const S: Seat = 2;
const W: Seat = 3;

fn case(system: &str, dealer: Seat, seat: Seat, hand: &str, auction: &str, on: &str, why: &str, off: &str) {
    let got = call_sw(true, system, dealer, seat, hand, auction);
    assert!(got.starts_with(&format!("{on} [")), "{system} {hand} after {auction}: wanted {on}, got {got}");
    assert!(got.contains(why), "{system} {hand} after {auction}: reason lacks {why:?}: {got}");
    let old = call_sw(false, system, dealer, seat, hand, auction);
    assert!(old.starts_with(&format!("{off} [")), "{system} {hand} after {auction} (switch off): wanted {off}, got {old}");
}

#[test]
fn compete_opener_short_in_their_suit_doubles_rather_than_sell_out() {
    case("SAYC", N, N, "5.AKJ96.QJ84.Q93", "1H P 2H P P 2S P P", "X", "do not sell out", "P");
}

#[test]
fn compete_raiser_with_four_trumps_bids_three() {
    case("SAYC", N, S, "J53.K984.Q842.53", "1H P 2H 2S P P", "3H", "law of total tricks", "P");
    case("SAYC", N, S, "J5.K984.Q8642.53", "1H P 2H 2S P P", "3H", "nine trumps", "P");
}

#[test]
fn compete_three_trumps_or_four_card_major_system_still_pass() {
    case("SAYC", N, S, "J53.K98.Q8642.53", "1H P 2H 2S P P", "P", "", "P");
    case("StandardAcol", N, S, "J53.K984.Q842.53", "1H P 2H 2S P P", "P", "", "P");
}

#[test]
fn compete_opener_with_six_trumps_competes() {
    case("SAYC", N, N, "5.AQJ976.K84.Q93", "1H P 2H P P 2S P P", "3H", "law of total tricks", "3H");
}

#[test]
fn compete_preemptive_raise_of_the_overcall() {
    case("SAYC", W, S, "K984.7.Q9842.J53", "1H 1S 2H", "3S", "preemptive jump raise", "2S");
    case("SAYC", W, S, "K98.7.Q98432.J53", "1H 1S 2H", "2S", "", "2S");
}

#[test]
fn compete_balancing_double_over_one_level() {
    case("SAYC", E, N, "K954.7.AJ84.Q953", "1H P P", "X", "pass-out seat", "P");
    case("SAYC", E, N, "K954.7.J842.Q953", "1H P P", "P", "", "P");
    case("SAYC", E, N, "K954.75.AJ84.Q95", "1H P P", "P", "", "P");
    case("StandardAcol", S, E, "764.Q962.-.KQJT53", "1D P P", "P", "", "P");
}

#[test]
fn compete_balancing_over_their_fit_at_the_two_level() {
    case("SAYC", W, N, "74.KJ84.AQ85.J95", "1S P 2S P P", "X", "do not sell out", "P");
    case("SAYC", W, N, "74.KJ84.Q985.J95", "1S P 2S P P", "P", "", "P");
}

#[test]
fn compete_three_level_unchanged() {
    case("SAYC", N, N, "AQJ976.5.KJ4.983", "1S 2H 2S 3H", "3S", "", "3S");
    case("SAYC", N, N, "AQJ97.54.KJ4.983", "1S 2H 2S 3H", "P", "", "P");
}

#[test]
fn slam_two_keycards_missing_stops_in_five() {
    case("SAYC", N, N, "KQJ97.A4.KQJ.KQ3", "1S P 3S P 4NT P 5D P", "5S", "two keycards are missing", "6S");
    case("SAYC", N, N, "AQJ97.A4.KQJ.KQ3", "1S P 3S P 4NT P 5D P", "5S", "two keycards are missing", "6S");
}

#[test]
fn slam_two_keycards_missing_after_jacoby() {
    case("SAYC", N, S, "A3.KQ84.AK5.KJ84", "1H P 2NT P 4H P 4NT P 5C P", "5H", "two keycards are missing", "6H");
    case("SAYC", N, S, "A3.KQ84.KQ5.KJ84", "1H P 2NT P 4H P 4NT P 5D P", "5H", "two keycards are missing", "6H");
}

#[test]
fn slam_one_keycard_missing_still_bids_six() {
    case("SAYC", N, N, "KQJ97.A4.KQJ.KQ3", "1S P 3S P 4NT P 5H P", "6S", "", "6S");
    case("StandardAcol", N, N, "KQJ97.A4.AQJ.KQ3", "1S P 3S P 4NT P 5C P", "5S", "", "5S");
}

#[test]
fn slam_void_makes_a_control_bid_not_game() {
    case("SAYC", N, N, "AKJ976.AQ94.-.K93", "1S P 3S P", "4D", "control bid", "4S");
    case("StandardAcol", N, N, "AKJ976.AQ94.-.K93", "1S P 3S P", "4D", "void", "4S");
    case("SAYC", N, N, "AKJ976.AQ94.5.K9", "1S P 3S P", "4S", "", "4S");
}

#[test]
fn slam_partner_answers_the_control_bid() {
    case("SAYC", N, S, "K53.A984.A5.KJ84", "1S P 3S P 4D P", "4H", "", "4H");
    case("SAYC", N, S, "K53.Q984.Q5.KJ84", "1S P 3S P 4D P", "4S", "", "4S");
}

#[test]
fn major_v_nt_flat_hand_passes_3nt() {
    case("SAYC", N, N, "KQ4.A98.KJ5.Q987", "1NT P 2H P 2S P 3NT P", "P", "4-3-3-3", "4S");
    case("SAYC", N, N, "KQ4.A98.K95.Q987", "1NT P 2H P 2S P 3NT P", "P", "no ruffing value", "4S");
    case("Precision90M", N, N, "KQ4.A98.KJ5.Q987", "1NT P 2H P 2S P 3NT P", "P", "4-3-3-3", "4S");
    case("SAYC", N, N, "K84.AJ9.KQ4.AQ93", "2NT P 3H P 3S P 3NT P", "P", "4-3-3-3", "4S");
}

#[test]
fn major_v_nt_doubleton_bids_the_major() {
    case("SAYC", N, N, "KQ4.A9.KJ52.Q975", "1NT P 2H P 2S P 3NT P", "4S", "", "4S");
    case("SAYC", N, N, "K84.AJ.KQ54.AQ93", "2NT P 3H P 3S P 3NT P", "4S", "", "4S");
}

#[test]
fn major_v_nt_game_after_the_single_raise() {
    case("SAYC", N, S, "KQ84.Q5.K84.A932", "1H P 1S P 2S P", "4S", "game opposite partner's raise", "2NT");
    case("SAYC", N, S, "KJ84.Q53.AQ7.K94", "1H P 1S P 2S P", "4S", "game opposite partner's raise", "2NT");
    case("Precision90M", N, S, "KQ84.Q5.K84.A932", "1H P 1S P 2S P", "4S", "game opposite partner's raise", "2NT");
    case("SAYC", N, S, "KJ84.Q53.Q97.K94", "1H P 1S P 2S P", "2NT", "", "2NT");
}

#[test]
fn major_v_nt_three_card_support_after_two_over_one() {
    case("SAYC", N, S, "KQ4.Q7.AJ84.K953", "1S P 2D P 2S P", "4S", "three-card support", "2NT");
    case("SAYC", N, S, "KQ4.Q75.AJ84.K53", "1S P 2D P 2S P", "4S", "", "2NT");
}

#[test]
fn major_v_nt_board_947_unchanged() {
    case("SAYC", S, S, "Q.KT862.Q3.AKJ74", "1H P 1S P 2C P 3S P", "4S", "", "4S");
}

#[test]
#[ignore]
fn probe() {
    let Some(f) = std::env::var_os("BIQ_PROBE") else { return };
    for line in std::fs::read_to_string(f).unwrap().lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let p: Vec<&str> = l.split('|').map(|s| s.trim()).collect();
        let seat = |s: &str| "NESW".find(s).unwrap() as Seat;
        let got = call_v(p[0], seat(p[1]), seat(p[2]), p[3], p[4], p[5]);
        println!("PROBE {l}\n   -> {got}");
    }
}
