// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::game::Player;
use poker::hero_outs::Role;
use poker::rng::PyRandom;
use poker::window::{Fixes, Need, Window};

fn table(fixes: Fixes) -> Window {
    let mut ps = vec![Player::new("Hero (You)", "human")];
    for (n, st) in poker::bots::DEFAULT_BOT_LINEUP {
        ps.push(Player::new(n, st));
    }
    let mut w = Window::new(ps);
    w.fixes = fixes;
    w.engine_bots = false;
    w.randomize_bots_enabled = false;
    w
}

fn to_human(w: &mut Window, rng: &mut PyRandom) {
    for _ in 0..60 {
        w.start_hand(rng);
        for _ in 0..50 {
            match w.need() {
                Need::Human => {
                    let to_call = w.g.current_bet - w.g.players[0].bet_in_round;
                    if to_call > 0 && w.g.board.is_empty() {
                        return;
                    }
                    w.apply_human_action(rng, 'f', 0);
                }
                Need::Bot(_) => {
                    w.bot_step(rng);
                }
                Need::NextCard => w.next_card(rng),
                _ => break,
            }
        }
    }
    panic!("no such spot");
}

fn call_ev_by_hand(w: &Window, eq: f64) -> f64 {
    let to_call = (w.g.current_bet - w.g.players[0].bet_in_round) as f64;
    eq * (w.g.pot as f64 + to_call) - to_call
}

#[test]
fn button_ev_is_the_hand_calculation_and_follows_the_panel() {
    let mut rng = PyRandom::new(21);
    let mut w = table(Fixes::default());
    w.toggle_tom(true, &mut rng);
    to_human(&mut w, &mut rng);
    let eq = w.tom.last_hero_equity_vs_ranges.expect("the panel has an equity");
    let ev = w.ev_badges[2].expect("call badge");
    assert!((ev - call_ev_by_hand(&w, eq)).abs() < 1e-9, "call EV {ev} v hand {}", call_ev_by_hand(&w, eq));
    assert_eq!(w.ev_badges[0], Some(0.0));
    let note = &w.ev_basis_text[2];
    assert!(note.contains("pot after you call") && note.contains("Not counted") && note.contains("behind"), "{note}");
    let mut w = table(Fixes::default());
    to_human(&mut w, &mut rng);
    assert!(w.ev_basis_text[2].contains("random hands"));
    w.toggle_tom(true, &mut rng);
    let eq = w.tom.last_hero_equity_vs_ranges.unwrap();
    assert!((w.ev_badges[2].unwrap() - call_ev_by_hand(&w, eq)).abs() < 1e-9);
    assert!(w.ev_basis_text[2].contains("estimated ranges"));
}

#[test]
fn the_python_counts_assumed_later_winnings_in_the_call() {
    let mut rng = PyRandom::new(21);
    let mut w = table(Fixes::python());
    w.toggle_tom(true, &mut rng);
    to_human(&mut w, &mut rng);
    let eq = w.tom.last_hero_equity_vs_ranges.unwrap();
    let ev = w.ev_badges[2].unwrap();
    assert!(ev > call_ev_by_hand(&w, eq) + 5.0, "{ev} vs {}", call_ev_by_hand(&w, eq));
    assert!(w.ev_basis_text[2].is_empty());
}

#[test]
fn a_folded_pane_says_folded_and_no_second_equity() {
    for (fixes, fixed) in [(Fixes::python(), false), (Fixes::default(), true)] {
        let mut rng = PyRandom::new(21);
        let mut w = table(fixes);
        w.toggle_tom(true, &mut rng);
        to_human(&mut w, &mut rng);
        let out = w.tom_out.as_ref().unwrap();
        let folded: Vec<_> = out.tabs.iter().filter(|t| t.notation.starts_with("[FOLDED]")).collect();
        assert!(!folded.is_empty(), "somebody folded before the person acted");
        for t in &folded {
            assert_eq!(t.explanation.contains("Action: folded"), fixed, "{}", t.explanation);
            assert_eq!(t.explanation.contains("called preflop"), !fixed, "{}", t.explanation);
        }
        let pct = out.equity_label.rsplit(' ').next().unwrap().to_string();
        let text = poker::plain::original(&out.advisor_advice);
        if fixed {
            assert!(text.contains(&pct), "{pct} not in {text}");
        }
        let dead = w.tom.hero_view.as_ref().unwrap().roles.iter().filter(|(_, r)| *r == Role::Dead).count();
        assert_eq!(dead == 0, fixed, "{dead} dead cells");
    }
}

#[test]
fn utg_is_the_seat_after_the_big_blind_even_when_it_folds() {
    for (fixes, fixed) in [(Fixes::python(), false), (Fixes::default(), true)] {
        let mut rng = PyRandom::new(3);
        let mut w = table(fixes);
        w.start_hand(&mut rng);
        w.g.dealer_idx = 2;
        assert_eq!(w.hero_position(), "MP");
        w.g.players[5].active = false;
        assert_eq!(w.hero_position(), if fixed { "MP" } else { "UTG" }, "fixes {fixes:?}");
    }
}
