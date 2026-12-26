// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::game::Player;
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
                    if w.g.current_bet > w.g.players[0].bet_in_round && w.g.board.is_empty() {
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

#[test]
fn the_wording_has_no_free_to_see() {
    assert_eq!(poker::advisor::verdict(0.5, 0.0).1, "nothing to call: check is free");
    assert!(poker::advisor::verdict(0.5, 0.3).1.starts_with("ahead by"));
}

#[test]
fn every_pot_odds_figure_shows_its_sum() {
    for (fixes, shown) in [(Fixes::python(), false), (Fixes::default(), true)] {
        let mut rng = PyRandom::new(21);
        let mut w = table(fixes);
        w.toggle_tom(true, &mut rng);
        to_human(&mut w, &mut rng);
        let tc = w.g.current_bet - w.g.players[0].bet_in_round;
        let sum = format!("${tc} to call -> ${} pot after you call", w.g.pot + tc);
        let out = w.tom_out.as_ref().unwrap();
        let advice = poker::plain::original(&out.advisor_advice);
        assert_eq!(out.pot_odds_label.contains(&sum), shown, "{}", out.pot_odds_label);
        assert_eq!(advice.contains(&sum.replace("->", "-&gt;")), shown, "{advice}");
        assert_eq!(out.implied_odds_label.contains("you might win later"), shown, "{}", out.implied_odds_label);
        if shown {
            let need = tc as f64 / (w.g.pot + tc) as f64 * 100.0;
            assert!(out.pot_odds_label.contains(&format!("need {need:.1}%")), "{}", out.pot_odds_label);
            let behind = w.g.players[1..].iter().filter(|p| p.active).map(|p| p.stack).max().unwrap();
            let later: i64 = out.implied_odds_label.split('$').nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
            assert!(later > 0 && later < behind, "{later} v {behind}");
        }
    }
}

#[test]
fn the_equity_bar_has_both_markers_only_where_it_may() {
    let mut rng = PyRandom::new(21);
    let mut w = table(Fixes::default());
    to_human(&mut w, &mut rng);
    w.toggle_stats(true, &mut rng);
    let rows = w.stats_rows.clone().unwrap();
    for r in &rows {
        assert_eq!(r.thinks.is_some(), r.active && w.g.players.iter().any(|p| p.name == r.name && p.hand.len() >= 2), "{} {:?}", r.name, r.thinks);
        assert!(r.true_eq.is_none());
    }
    assert!(rows[0].price.contains("to call ->"), "{}", rows[0].price);
    w.toggle_god_mode(true);
    w.toggle_stats(true, &mut rng);
    let rows = w.stats_rows.clone().unwrap();
    let mut live = 0;
    for r in &rows {
        if r.active && r.true_eq.is_some() {
            live += 1;
            let th = r.thinks.expect("what they think");
            assert!((0.0..=1.0).contains(&th), "{}", th);
        } else {
            assert!(r.thinks.is_none(), "{} folded", r.name);
        }
    }
    assert!(live >= 3, "{live} players with a bar");
    let mut rng = PyRandom::new(21);
    let mut w = table(Fixes::python());
    to_human(&mut w, &mut rng);
    w.toggle_god_mode(true);
    w.toggle_stats(true, &mut rng);
    assert!(w.stats_rows.unwrap().iter().all(|r| r.thinks.is_none() && r.price.is_empty()));
}
