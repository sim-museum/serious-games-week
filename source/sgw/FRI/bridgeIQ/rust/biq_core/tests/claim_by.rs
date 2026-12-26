// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_core::play::engine::Engine;

fn board(n: &str, e: &str, s: &str, w: &str, leader: Seat, declarer_tricks: i64, defense_tricks: i64) -> BoardState {
    let h = |p: &str| Some(Hand::from_pbn(p).unwrap());
    BoardState {
        board_number: 1,
        dealer: NORTH,
        vulnerability: None,
        hands: [h(n), h(e), h(s), h(w)],
        auction: vec![],
        contract: Some(Contract { level: 3, suit: NOTRUMP, doubled: false, redoubled: false, declarer: SOUTH }),
        tricks: vec![Trick { cards: vec![], leader, winner: Some(leader) }],
        current_trick: None,
        declarer_tricks,
        defense_tricks,
    }
}

#[test]
fn claim_by_the_side_not_on_lead() {
    let e = Engine::new("", "", None, false);
    let b = board("A.A.-.-", "3.3.-.-", "K.K.-.-", "2.2.-.-", WEST, 8, 3);
    let ns = e.can_claim_by(&b, true).expect("NS take both tricks");
    assert_eq!((ns.claimer_side, ns.declarer_side_tricks, ns.defense_side_tricks), ("NS", 10, 3));
    assert!(e.can_claim_by(&b, false).is_none(), "EW cannot claim what they cannot win");
    let b = board("2.2.-.-", "A.A.-.-", "3.3.-.-", "K.K.-.-", NORTH, 8, 3);
    let ew = e.can_claim_by(&b, false).expect("EW take both tricks although North is on lead");
    assert_eq!((ew.claimer_side, ew.declarer_side_tricks, ew.defense_side_tricks), ("EW", 8, 5));
    assert!(e.can_claim_by(&b, true).is_none());
    assert!(e.can_claim_remaining(&b).is_none());
    println!("claim_by: ok");
    biq_core::game::exit_clean(0);
}
