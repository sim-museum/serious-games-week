// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::cards::parse_cards;
use poker::game::Player;
use poker::rng::PyRandom;
use poker::window::Window;

fn world(own: &[&str; 2], others: &[&str]) -> Window {
    let mut ps = vec![Player::new("Hero (You)", "human")];
    for (n, st) in poker::bots::DEFAULT_BOT_LINEUP {
        ps.push(Player::new(n, st));
    }
    let mut w = Window::new(ps);
    w.engine_bots = false;
    w.randomize_bots_enabled = false;
    let mut rng = PyRandom::new(5);
    w.start_hand(&mut rng);
    w.show_stats = true;
    let set = |w: &mut Window, seat: usize, s: &str| w.g.players[seat].hand = parse_cards(&s.replace(' ', "")).unwrap();
    set(&mut w, 1, &format!("{} {}", own[0], own[1]));
    set(&mut w, 0, "Qs Qd");
    for (k, h) in others.iter().enumerate() {
        set(&mut w, 2 + k, h);
    }
    w.g.board = parse_cards("2c7dTs").unwrap();
    w.g.street_idx = 1;
    w
}

#[test]
fn a_players_belief_reads_only_their_own_cards() {
    let a = world(&["Ah", "Kh"], &["3s 3h", "9c 8c", "Jd Jc", "4h 5h"]);
    let b = world(&["Ah", "Kh"], &["Tc Th", "As Ad", "6d 6s", "Kc Qc"]);
    for seat in [0usize, 1] {
        let (pa, pb) = (a.perceived_of(seat), b.perceived_of(seat));
        assert!(pa.is_some(), "seat {seat} has a belief");
        assert_eq!(pa, pb, "seat {seat}: the others' cards changed the figure");
    }
    let c = world(&["9s", "4d"], &["3s 3h", "9c 8c", "Jd Jc", "4h 5h"]);
    assert_ne!(a.perceived_of(1), c.perceived_of(1), "own cards matter");
    assert!(a.perceived_of(1).unwrap() > c.perceived_of(1).unwrap(), "AK is believed stronger than 94");
    let mut d = world(&["Ah", "Kh"], &["3s 3h", "9c 8c", "Jd Jc", "4h 5h"]);
    d.g.players[1].active = false;
    assert_eq!(d.perceived_of(1), None);
}
