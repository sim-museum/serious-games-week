// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::game::Player;
use poker::rng::PyRandom;
use poker::window::{contested_pot, Need, Start, Window};

fn table(stacks: &[i64]) -> Window {
    let players: Vec<Player> = (0..stacks.len()).map(|i| Player::new(&format!("P{i}"), if i == 0 { "human" } else { "network_human" })).collect();
    let mut w = Window::new(players);
    w.engine_bots = false;
    w.network_seats = (1..stacks.len()).collect();
    for (i, s) in stacks.iter().enumerate() {
        w.g.players[i].stack = *s;
    }
    w
}

type Policy = dyn Fn(usize, i64, usize, i64) -> &'static str;

fn play_hand(w: &mut Window, rng: &mut PyRandom, policy: &Policy) -> bool {
    if w.start_hand(rng) != Start::Dealt {
        return false;
    }
    let hand = w.g.hand_number;
    for _ in 0..500 {
        let street = w.g.street_idx;
        match w.need() {
            Need::Human => {
                let p = &w.g.players[0];
                let to_call = (w.g.current_bet - p.bet_in_round).max(0);
                match policy(0, hand, street, to_call) {
                    "fold" if to_call > 0 => w.apply_human_action(rng, 'f', 0),
                    "all-in" | "raise" if p.stack > to_call => {
                        let all = p.bet_in_round + p.stack;
                        w.apply_human_action(rng, 'r', all)
                    }
                    _ => w.apply_human_action(rng, 'c', 0),
                }
            }
            Need::Bot(seat) => {
                let p = &w.g.players[seat];
                let to_call = (w.g.current_bet - p.bet_in_round).max(0);
                let a = match policy(seat, hand, street, to_call) {
                    "fold" if to_call > 0 => "fold",
                    "fold" | "check" | "call" => {
                        if to_call > 0 {
                            "call"
                        } else {
                            "check"
                        }
                    }
                    "raise" => "raise",
                    a => a,
                };
                let amt = if a == "raise" { (to_call + 2 * w.g.bb_amount()) as f64 } else { 0.0 };
                assert!(w.apply_network_action(rng, a, amt), "seat {seat} was not awaited");
            }
            Need::NextCard => w.next_card(rng),
            _ => return true,
        }
    }
    panic!("a hand did not end");
}

fn check_hand(w: &Window, before: &[i64], what: &str) {
    let after: Vec<i64> = w.g.players.iter().map(|p| p.stack).collect();
    let inv: Vec<i64> = w.g.players.iter().map(|p| p.total_invested).collect();
    assert_eq!(after.iter().sum::<i64>(), before.iter().sum::<i64>(), "{what}: chips made or lost: {before:?} -> {after:?}");
    for i in 0..inv.len() {
        let matched_by_others = (0..inv.len()).filter(|&j| j != i).map(|j| inv[j]).max().unwrap_or(0);
        let loss = before[i] - after[i];
        assert!(loss <= inv[i].min(matched_by_others), "{what}: P{i} lost ${loss}, more than anyone matched (put in ${}, the most another put in ${matched_by_others}): {:?}", inv[i], w.last_pot_breakdown);
        let gain = after[i] - before[i];
        let can_win: i64 = (0..inv.len()).filter(|&j| j != i).map(|j| inv[j].min(inv[i])).sum();
        assert!(gain <= can_win, "{what}: P{i} won ${gain}, more than the ${can_win} of others' chips it matched: {:?}", w.last_pot_breakdown);
    }
    let pots: i64 = w.last_pot_breakdown.iter().map(|p| p.amount).sum();
    assert_eq!(pots, inv.iter().sum::<i64>(), "{what}: the pots are not every chip put in: {:?}", w.last_pot_breakdown);
    let refunds: i64 = w.last_pot_breakdown.iter().filter(|p| p.uncalled).map(|p| p.amount).sum();
    assert_eq!(contested_pot(&w.last_pot_breakdown), pots - refunds);
}

#[test]
fn all_ins_side_pots_and_uncalled_excess_pay_right() {
    let (mut hands, mut uncalled_seen, mut side_pots_seen, mut splits_seen, mut fold_after_put) = (0, 0, 0, 0, 0);
    let policy = |seat: usize, hand: i64, street: usize, _to_call: i64| -> &'static str {
        match (seat as i64 + hand + street as i64) % 5 {
            0 => "all-in",
            1 | 2 => "call",
            3 => if street == 0 { "call" } else { "fold" },
            _ => "raise",
        }
    };
    for seed in 0..30u128 {
        let mut rng = PyRandom::new(9000 + seed);
        let stacks: Vec<i64> = (0..6).map(|i| [37, 412, 95, 260, 18, 640][(i + seed as usize) % 6]).collect();
        let mut w = table(&stacks);
        for _ in 0..8 {
            let before: Vec<i64> = w.g.players.iter().map(|p| p.stack).collect();
            if !play_hand(&mut w, &mut rng, &policy) {
                break;
            }
            hands += 1;
            check_hand(&w, &before, &format!("seed {seed} hand {}", w.g.hand_number));
            uncalled_seen += w.last_pot_breakdown.iter().filter(|p| p.uncalled).count();
            side_pots_seen += (w.last_pot_breakdown.iter().filter(|p| !p.uncalled).count() > 1) as usize;
            splits_seen += w.last_pot_breakdown.iter().any(|p| p.winners.len() > 1 && !p.uncalled) as usize;
            fold_after_put += w.g.players.iter().any(|p| !p.active && p.total_invested > 0) as usize;
        }
    }
    eprintln!("{hands} hands: {uncalled_seen} uncalled refunds, {side_pots_seen} hands with side pots, {splits_seen} split pots, {fold_after_put} with chips of a folded player");
    assert!(hands >= 60, "only {hands} hands");
    assert!(uncalled_seen >= 5 && side_pots_seen >= 5 && fold_after_put >= 5, "the cases were not reached");
}

#[test]
fn an_uncalled_shove_goes_back_and_is_not_part_of_the_pot_won() {
    let mut rng = PyRandom::new(4);
    let mut w = table(&[182, 473, 200, 200]);
    let before: Vec<i64> = w.g.players.iter().map(|p| p.stack).collect();
    let policy = |seat: usize, _h: i64, _s: usize, _c: i64| -> &'static str {
        match seat {
            0 => "call",
            1 => "all-in",
            _ => "fold",
        }
    };
    assert!(play_hand(&mut w, &mut rng, &policy));
    check_hand(&w, &before, "hand 4");
    let inv: Vec<i64> = w.g.players.iter().map(|p| p.total_invested).collect();
    assert_eq!(inv[0], 182);
    assert_eq!(inv[1], 473);
    let refund = w.last_pot_breakdown.iter().find(|p| p.uncalled).expect("no uncalled refund");
    assert_eq!((refund.amount, refund.winners.clone()), (291, vec!["P1".to_string()]));
    let blinds: i64 = inv[2] + inv[3];
    assert_eq!(contested_pot(&w.last_pot_breakdown), 364 + blinds);
    let after: Vec<i64> = w.g.players.iter().map(|p| p.stack).collect();
    let p1_net = after[1] - before[1];
    assert!(p1_net == -182 || p1_net == 182 + blinds || after[0] + after[1] == before[0] + before[1] + blinds, "{before:?} -> {after:?}");
    assert!(after[1] >= 291, "the deeper player's unmatched $291 was not returned: {after:?}");
    eprintln!("put in {inv:?}; pots {:?}; stacks {before:?} -> {after:?}", w.last_pot_breakdown);
}

#[test]
fn nobody_bets_into_players_who_are_all_in() {
    let mut rng = PyRandom::new(11);
    let mut w = table(&[100, 900, 300]);
    let policy = |seat: usize, _h: i64, street: usize, _c: i64| -> &'static str {
        match (seat, street) {
            (0, _) => "all-in",
            (1, 0) => "call",
            (1, _) => "raise",
            _ => "all-in",
        }
    };
    let before: Vec<i64> = w.g.players.iter().map(|p| p.stack).collect();
    assert!(play_hand(&mut w, &mut rng, &policy));
    check_hand(&w, &before, "all in");
    let after_flop_bets = w.events.iter().filter(|e| matches!(e, poker::window::Ev::Act { street, .. } if *street >= 1)).count();
    assert_eq!(after_flop_bets, 0, "a player was asked to act after the flop with everyone else all in: {:?}", w.events);
}
