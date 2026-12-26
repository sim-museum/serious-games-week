// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_sim::match_::consts::DT;
use vu_sim::match_::{Match, Phase};

fn drift(secs: f64) -> f64 {
    let mut m = Match::new(5, 0);
    m.async_ai = false;
    m.one_player = true;
    m.own_want = true;
    let mut worst = 0.0f64;
    let mut at: Option<(usize, vu_gd::Vec3)> = None;
    for _ in 0..(secs / DT) as usize {
        m.step(DT);
        let Some(p) = m.own_of(0) else { continue };
        let busy = m.holder == Some(p) || m.dive_by == Some(p) || m.pl[p].air > 0.0 || (m.phase != Phase::HOLD && m.phase != Phase::FLIGHT);
        if busy {
            at = None;
            continue;
        }
        match at {
            Some((q, s)) if q == p => {
                let d = m.pl[p].pos - s;
                worst = worst.max(((d.x * d.x + d.z * d.z) as f64).sqrt());
            }
            _ => at = Some((p, m.pl[p].pos)),
        }
    }
    worst
}

#[test]
fn the_computer_does_not_move_the_players_own_player() {
    vu_sim::fixes::set("own_player_stays", false);
    let off = drift(60.0);
    vu_sim::fixes::set("own_player_stays", true);
    let on = drift(60.0);
    vu_sim::fixes::set("own_player_stays", false);
    eprintln!("drift: fixed {on:.2} m, original {off:.2} m");
    assert!(on < 0.3, "she stayed (drifted {on:.2} m)");
    assert!(off > 1.0, "the original moved her (drifted {off:.2} m): the test measures something");
}
