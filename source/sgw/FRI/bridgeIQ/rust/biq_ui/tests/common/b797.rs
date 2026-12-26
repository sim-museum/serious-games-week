// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]
use biq_core::bidder::reason_text::bid_from_str;
use biq_core::game::{self, Env, Game, Phase};
use biq_core::models::*;

pub const DEAL: &str = "N:56QK.56TJ.JK.8KA 49.28QK.2378A.69 78JA.37.456TQ.5J 23T.49A.9.2347TQ";

pub fn board797() -> Game {
    let hands: Vec<Hand> = DEAL[2..].split(' ').map(|p| Hand::from_pbn(p).unwrap()).collect();
    let board = BoardState {
        board_number: 797,
        dealer: NORTH,
        vulnerability: Some(Vulnerability::Both),
        hands: [0, 1, 2, 3].map(|s: usize| Some(hands[s].clone())),
        ..Default::default()
    };
    Game::from_board(board)
}

pub fn at_trick5(env: &Env) -> Game {
    let mut g = board797();
    for c in ["1C", "P", "2D", "P", "2N", "P", "3N", "P", "P", "P"] {
        g.call(bid_from_str(c).unwrap()).unwrap();
    }
    assert_eq!(g.phase, Phase::Play);
    let score = game::engine_score(env);
    for c in "DA D4 D9 DJ  H8 H3 HA H5  H4 HT HQ H7  HK D5 H9 H6".split_whitespace() {
        g.play(Card::from_str(c).unwrap(), &score).unwrap_or_else(|e| panic!("{c}: {e}"));
    }
    assert_eq!(g.to_act, EAST);
    g
}
