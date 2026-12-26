// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::game::Game;
use crate::rng::PyRandom;

fn int(x: f64) -> i64 {
    x as i64
}

pub fn simple_bot(g: &mut Game, seat: usize, rng: &mut PyRandom) -> (char, i64) {
    let p = &g.players[seat];
    let pot = g.pot;
    let to_call = (g.current_bet - p.bet_in_round).max(0);
    let bb = g.bb_amount();
    match p.style.as_str() {
        "station" => ('c', 0),
        "rand" => {
            let k = *rng.choice(&['f', 'c', 'c', 'r']);
            if k == 'r' {
                ('r', rng.randint(bb, 3 * pot + 1))
            } else {
                (k, 0)
            }
        }
        "nit" => {
            let r = rng.random();
            if to_call == 0 {
                return if r < 0.1 { ('r', bb.max(int(pot as f64 * 0.5))) } else { ('c', 0) };
            }
            if r < 0.6 {
                return ('f', 0);
            }
            if r > 0.95 {
                return ('r', to_call + int(pot as f64 * rng.uniform(0.5, 0.75)));
            }
            ('c', 0)
        }
        "maniac" => {
            let r = rng.random();
            if r < 0.2 {
                return ('r', to_call + int(pot as f64 * rng.uniform(0.6, 1.1)));
            }
            if r < 0.3 && to_call > 0 {
                return ('f', 0);
            }
            ('c', 0)
        }
        "shover" => {
            let r = rng.random();
            if r < 0.03 {
                return ('r', p.stack);
            }
            if to_call > 0 && r < 0.4 {
                return ('f', 0);
            }
            ('c', 0)
        }
        s => panic!("unknown style {s}"),
    }
}
