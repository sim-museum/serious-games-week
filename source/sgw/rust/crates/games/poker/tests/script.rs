// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::game::Player;
use poker::rng::PyRandom;
use poker::script::STEPS;
use poker::window::{Need, Window};

fn table() -> Window {
    let mut ps = vec![Player::new("Hero (You)", "human")];
    for (n, st) in poker::bots::DEFAULT_BOT_LINEUP {
        ps.push(Player::new(n, st));
    }
    let mut w = Window::new(ps);
    w.engine_bots = false;
    w.randomize_bots_enabled = false;
    w
}

fn check_script(w: &Window, street: &str) {
    let out = w.tom_out.as_ref().expect("Theory of Mind output");
    let s = &out.decision_script;
    let mut at = 0;
    for (i, t) in STEPS.iter().enumerate() {
        let tag = format!("{}. {t}", i + 1);
        let p = s[at..].find(&tag).unwrap_or_else(|| panic!("{street}: step {tag:?} missing or out of order in:\n{s}"));
        at += p + tag.len();
    }
    assert!(s.contains(" big blinds"), "{s}");
    assert!(s.contains(&format!("tier ")), "{s}");
    assert!(s.contains("Your options: "), "{s}");
    let n = s.split("<br>").count();
    assert_eq!(n, STEPS.len() + 1, "one line per step and the heading");
    eprintln!("{street}: {} steps, {} characters\n{}", STEPS.len(), s.len(), s.replace("<br>", "\n"));
}

#[test]
fn the_script_has_every_step_before_and_after_the_flop() {
    let mut rng = PyRandom::new(7);
    let mut w = table();
    w.toggle_tom(true, &mut rng);
    let (mut pre, mut post) = (false, false);
    for _ in 0..80 {
        w.start_hand(&mut rng);
        for _ in 0..80 {
            match w.need() {
                Need::Human => {
                    if w.g.board.is_empty() {
                        check_script(&w, "Preflop");
                        assert!(w.tom_out.as_ref().unwrap().decision_script.contains("No board yet"));
                        pre = true;
                    } else {
                        check_script(&w, "after the flop");
                        let s = &w.tom_out.as_ref().unwrap().decision_script;
                        assert!(s.contains("Quick count") || s.contains("The last card is out"), "{s}");
                        post = true;
                    }
                    w.apply_human_action(&mut rng, 'c', 0);
                }
                Need::Bot(_) => {
                    w.bot_step(&mut rng);
                }
                Need::NextCard => w.next_card(&mut rng),
                _ => break,
            }
        }
        if pre && post {
            break;
        }
    }
    assert!(pre && post, "pre-flop {pre}, after the flop {post}");
}

#[test]
fn the_script_is_for_the_street_of_the_decision_only() {
    let mut rng = PyRandom::new(11);
    let mut w = table();
    w.toggle_tom(true, &mut rng);
    let mut streets_seen: Vec<usize> = vec![];
    for _ in 0..80 {
        w.start_hand(&mut rng);
        for _ in 0..200 {
            match w.need() {
                Need::Human => {
                    let n = w.g.board.len();
                    let s = w.tom_out.as_ref().unwrap().decision_script.clone();
                    let head = s.split("<br>").next().unwrap().to_string();
                    let (title, other) = match n {
                        0 => ("Before the flop", ["On the flop", "On the turn", "On the river"]),
                        3 => ("On the flop", ["Before the flop", "On the turn", "On the river"]),
                        4 => ("On the turn", ["Before the flop", "On the flop", "On the river"]),
                        _ => ("On the river", ["Before the flop", "On the flop", "On the turn"]),
                    };
                    assert!(head.contains(&format!("{title}: the standard script for this decision")), "{n} cards: {head}");
                    for o in other {
                        assert!(!head.contains(o), "{n} cards: {head}");
                    }
                    assert_eq!(s.matches("1. How are the opponents playing?").count(), 1, "one script: {s}");
                    let step7 = s.split("<br>").find(|l| l.contains("7. Your hand")).unwrap();
                    let step11 = s.split("<br>").find(|l| l.contains("11. Reasons to bet or raise")).unwrap();
                    if n == 0 {
                        assert!(step7.contains("Should you play these two cards?"), "{step7}");
                        assert!(step11.contains("Before the flop:"), "{step11}");
                    } else {
                        assert!(!step7.contains("Should you play these two cards?"), "{step7}");
                        assert!(step7.contains("before the flop)"), "the starting tier only as a fact: {step7}");
                        assert!(!step11.contains("After the flop") && !step11.contains("Before the flop"), "{step11}");
                        assert!(step11.contains(&title[..title.len()]), "{step11}");
                        assert!(!step7.contains("(deal a hand)"), "{step7}");
                    }
                    if n == 5 {
                        assert!(step7.contains("Now: Best now: "), "the river names the made hand: {step7}");
                    }
                    if !streets_seen.contains(&n) {
                        streets_seen.push(n);
                    }
                    w.apply_human_action(&mut rng, 'c', 0);
                }
                Need::Bot(_) => {
                    w.bot_step(&mut rng);
                }
                Need::NextCard => w.next_card(&mut rng),
                _ => break,
            }
        }
        if [0, 3, 4, 5].iter().all(|n| streets_seen.contains(n)) {
            return;
        }
    }
    panic!("not every street was reached: {streets_seen:?}");
}
