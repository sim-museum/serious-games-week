// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::advisor::{best_action, build_card_advice, AdviceEv, Ctx, SetupSource};
use poker::game::Player;
use poker::pystats::Num;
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

fn action_word(text: &str) -> String {
    let i = text.find("ACTION:").expect("an ACTION line");
    let rest = &text[i + 7..];
    let rest = rest.trim_start_matches(|c: char| c == '<' || c == '/' || c == 'b' || c == '>' || c.is_whitespace());
    rest.chars().take_while(|c| c.is_ascii_alphabetic() || *c == '-').collect::<String>().to_uppercase()
}

fn class(word: &str) -> char {
    match word {
        "FOLD" => 'f',
        "CALL" | "CHECK" => 'c',
        _ => 'r',
    }
}

#[allow(clippy::too_many_arguments)]
fn ctx(hand: &[&str], street: &str, to_call: i64, pot: i64, current_bet: i64, stack: i64, opps: i64, eq: f64, ev: Option<AdviceEv>, pos: &str) -> Ctx {
    Ctx {
        hero_hand: Some(hand.iter().map(|s| s.to_string()).collect()),
        street: Some(street.into()),
        equity: Some(eq),
        pot: Some(Num::I(pot)),
        pot_odds: Some(if to_call > 0 { to_call as f64 / (pot + to_call) as f64 } else { 0.0 }),
        to_call: Some(Num::I(to_call)),
        num_opponents: Some(opps),
        hero_stack: Some(Num::I(stack)),
        hero_position: Some(pos.into()),
        current_bet: Some(Num::I(current_bet)),
        bb_amount: Some(Num::I(2)),
        ev,
        ..Ctx::default()
    }
}

fn ev_for(pot: i64, current_bet: i64, bet_in_round: i64, board_n: usize, stack: i64, opps: usize, eq: f64) -> AdviceEv {
    let spot = poker::logic::EvSpot { pot, current_bet, bet_in_round, board_n, hero_stack: stack, opp_stacks: vec![200; opps], bb: 2.0 };
    let to_call = (current_bet - bet_in_round).max(0);
    let amt = poker::logic::badge_raise_amount(2.0, pot as f64);
    AdviceEv {
        can_check: to_call <= 0,
        call: poker::logic::spot_action_ev(&spot, 'c', 0.0, eq, 0.0),
        raise: (stack > to_call).then(|| poker::logic::spot_action_ev(&spot, 'r', amt, eq, 0.0)),
    }
}

fn key_of(hand: &[&str]) -> String {
    poker::advisor::hand_to_range_notation(&hand.iter().map(|s| s.to_string()).collect::<Vec<_>>()).unwrap()
}

type Spot = (Vec<&'static str>, &'static str, i64, i64, i64, usize, i64, usize, f64, &'static str);

#[test]
fn advice_is_the_argmax_of_the_badges_in_scripted_spots() {
    let spots: Vec<Spot> = vec![
        (vec!["Qc", "6c"], "Preflop", 3, 2, 0, 0, 200, 5, 0.185, "UTG"),
        (vec!["Qc", "6c"], "Preflop", 3, 2, 0, 0, 200, 5, 0.185, "BTN"),
        (vec!["7h", "2d"], "Preflop", 3, 2, 0, 0, 200, 2, 0.30, "BTN"),
        (vec!["Ks", "Jd"], "Preflop", 3, 2, 0, 0, 200, 2, 0.52, "CO"),
        (vec!["Ac", "Qh"], "Flop", 12, 0, 0, 3, 190, 1, 0.55, "BTN"),
        (vec!["9c", "8c"], "Flop", 12, 0, 0, 3, 190, 1, 0.38, "BTN"),
        (vec!["6s", "4d"], "Flop", 12, 0, 0, 3, 190, 1, 0.12, "BTN"),
        (vec!["As", "Kd"], "Preflop", 3, 2, 0, 0, 24, 2, 0.60, "CO"),
        (vec!["8s", "8d"], "Preflop", 3, 2, 0, 0, 14, 3, 0.35, "MP"),
        (vec!["Jc", "Td"], "Turn", 160, 40, 0, 4, 120, 2, 0.30, "BTN"),
        (vec!["Ah", "Ad"], "Turn", 160, 40, 0, 4, 120, 2, 0.85, "BTN"),
        (vec!["5h", "5d"], "Preflop", 9, 8, 0, 0, 200, 2, 0.30, "CO"),
    ];
    for (hand, street, pot, cb, bir, bn, stack, opps, eq, pos) in spots {
        let to_call = (cb - bir).max(0);
        let ev = ev_for(pot, cb, bir, bn, stack, opps, eq);
        let c = ctx(&hand, street, to_call, pot, cb, stack, opps as i64, eq, Some(ev), pos);
        let key = key_of(&hand);
        let text = build_card_advice(&c, &key, 2.0, &SetupSource { history: None });
        let word = action_word(&text);
        assert_eq!(class(&word), best_action(&ev), "{hand:?} {street} {pos}: advice {word} v EVs {ev:?}\n{text}");
        let mut c2 = c.clone();
        c2.ev = None;
        assert!(build_card_advice(&c2, &key, 2.0, &SetupSource { history: None }).contains("ACTION:"));
    }
}

#[test]
fn a_negative_raise_is_not_advised_and_the_text_says_why() {
    let eq = 0.185;
    let ev = ev_for(3, 2, 0, 0, 200, 5, eq);
    assert!(ev.raise.unwrap() < 0.0 && ev.call < 0.0, "{ev:?}");
    let c = ctx(&["Qc", "6c"], "Preflop", 2, 3, 2, 200, 5, eq, Some(ev), "BTN");
    let text = build_card_advice(&c, "Q6s", 2.0, &SetupSource { history: None });
    assert_eq!(action_word(&text), "FOLD", "{text}");
    assert!(text.contains("Folding ($0.0) is worth"), "{text}");
    let ev = AdviceEv { can_check: false, call: 1.5, raise: Some(0.4) };
    let c = ctx(&["Ac", "Qh"], "Preflop", 2, 3, 2, 200, 2, 0.5, Some(ev), "CO");
    let text = build_card_advice(&c, "AQo", 2.0, &SetupSource { history: None });
    assert_eq!(action_word(&text), "CALL", "{text}");
    assert!(text.contains("Calling is worth $1.1 more than raising here"), "{text}");
    let mut c = c;
    c.ev = None;
    let text = build_card_advice(&c, "AQo", 2.0, &SetupSource { history: None });
    assert!(!text.contains("worth"), "{text}");
}

fn to_call_now(w: &Window) -> i64 {
    (w.g.current_bet - w.g.players[0].bet_in_round).max(0)
}

#[test]
fn panel_advice_matches_the_real_badges_hand_after_hand() {
    let mut rng = PyRandom::new(5);
    let mut w = table(Fixes::default());
    w.toggle_tom(true, &mut rng);
    let mut checked = 0;
    for _ in 0..12 {
        w.tom_visible = true;
        if w.start_hand(&mut rng) != poker::window::Start::Dealt {
            w.reset_game();
            continue;
        }
        for _ in 0..80 {
            match w.need() {
                Need::Human => {
                    let b = w.ev_badges;
                    let text = w.tom_out.as_ref().map(|o| o.advisor_advice.clone()).unwrap_or_default();
                    if text.contains("ACTION:") {
                        let h = &w.g.players[0];
                        let to_call = (w.g.current_bet - h.bet_in_round).max(0);
                        let mid = if to_call > 0 { 2 } else { 1 };
                        let ev = AdviceEv { can_check: to_call <= 0, call: b[mid].unwrap_or(0.0), raise: b[3] };
                        let word = action_word(&text);
                        assert_eq!(class(&word), best_action(&ev), "advice {word} v badges {b:?}\n{text}");
                        checked += 1;
                    }
                    let act = if to_call_now(&w) < 30 { 'c' } else { 'f' };
                    w.apply_human_action(&mut rng, act, 0);
                }
                Need::Bot(_) => {
                    w.bot_step(&mut rng);
                }
                Need::NextCard => w.next_card(&mut rng),
                _ => break,
            }
        }
    }
    assert!(checked >= 8, "only {checked} decisions checked");
}

#[test]
fn the_python_advice_is_the_tiers_with_the_switch_off() {
    let mut rng = PyRandom::new(5);
    let mut w = table(Fixes::python());
    w.toggle_tom(true, &mut rng);
    for _ in 0..10 {
        w.start_hand(&mut rng);
        for _ in 0..40 {
            match w.need() {
                Need::Bot(_) => {
                    w.bot_step(&mut rng);
                }
                _ => break,
            }
        }
        let text = w.tom_out.as_ref().map(|o| o.advisor_advice.clone()).unwrap_or_default();
        assert!(!text.contains("The usual rule of thumb"), "{text}");
    }
}

#[test]
fn set_mining_rule_is_kept() {
    let ev = AdviceEv { can_check: false, call: -1.0, raise: Some(-5.0) };
    let c = ctx(&["5h", "5d"], "Preflop", 6, 9, 6, 200, 2, 0.2, Some(ev), "MP");
    let text = build_card_advice(&c, "55", 2.0, &SetupSource { history: None });
    assert_eq!(action_word(&text), "CALL", "{text}");
    assert!(text.contains("counts none of the later winnings"), "{text}");
}
