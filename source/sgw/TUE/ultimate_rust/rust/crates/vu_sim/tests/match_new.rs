// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_sim::match_::Match;

const RNG: [i64; 7] = [
    -8174580415059541533,
    -6301082294291842496,
    -5562907941999534112,
    -1688920355014569718,
    -4824733589707225728,
    340583192939393464,
    -212571650429952950,
];
const SPEED: [u64; 14] = [
    4619150396492496240, 4619709282389485159, 4619315977214689805, 4619172276732549922, 4619261128999482425,
    4619563920402468045, 4619069023940100751, 4619290745379726820, 4619090424465593467, 4619585792201300378,
    4619618018291183780, 4619295699758183612, 4619092111526062981, 4619676734644132250,
];

#[test]
fn init_state_matches_godot() {
    let m = Match::new_no_start(5, -1);
    let got = [
        m.rng.get_state(),
        m.body_rng.get_state(),
        m.pull_rng.get_state(),
        m.pose_rng.get_state(),
        m.poach_rng.get_state(),
        m.box_rng.get_state(),
        m.deflect_rng.get_state(),
    ];
    for k in 0..7 {
        assert_eq!(got[k] as i64, RNG[k], "rng {k}");
    }
    assert_eq!(m.pl.len(), 14);
    for k in 0..14 {
        assert_eq!(m.pl[k].speed.to_bits(), SPEED[k], "speed {k}");
    }
    assert_eq!(m.teams[1][3], 10);
}

#[test]
fn new_runs_start_point() {
    let m = Match::new(5, -1);
    assert_eq!(m.phase, vu_sim::match_::Phase::LINE_UP);
}
