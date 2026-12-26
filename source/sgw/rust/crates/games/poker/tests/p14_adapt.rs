// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::rng::PyRandom;
use poker::tom::{adapt_widen, showdown_is_weak, AdaptStat, PlayerIn, Range, TomState, UpdateIn, WindowCtx};
use poker::cards::Card;

fn mass(r: &Range) -> f64 {
    r.iter().map(|(_, v)| v).sum()
}

fn read(fix: bool, stat: Option<AdaptStat>) -> (Range, String) {
    let mut ctx = WindowCtx::default();
    if let Some(s) = stat {
        ctx.adapt.push(("Aggro Angela".into(), s));
    }
    let players = vec![
        PlayerIn { name: "left".into(), style: "human".into(), active: true, stack: 1000, total_invested: 20, hand: vec![] },
        PlayerIn { name: "Aggro Angela".into(), style: "aggressive".into(), active: true, stack: 1000, total_invested: 60, hand: vec![] },
    ];
    let hist: Vec<String> = vec!["Aggro Angela: raises to $60".into()];
    let inp = UpdateIn {
        players: &players,
        street: "Preflop",
        board: &[],
        hero_hand: &["Ah".to_string(), "7d".to_string()],
        action_history: &hist,
        pot: Some(80),
        current_bet: 60,
        hero_bet: 20,
        hero_position: "BB",
        bb_amount: 20,
        street_actions: None,
        window: Some(&ctx),
    };
    let mut st = TomState { adapt_fix: fix, ..TomState::default() };
    let mut rng = PyRandom::new(1);
    let out = st.update_analysis(&inp, &mut rng);
    let tab = out.tabs.iter().find(|t| t.name == "Aggro Angela").unwrap();
    (tab.range.clone(), tab.explanation.clone())
}

fn stat(hands: i64, aggr: i64, shown: i64, bluff: i64) -> AdaptStat {
    AdaptStat { hands, aggr_hands: aggr, shown_aggr: shown, shown_bluff: bluff, shown_strong: shown - bluff }
}

#[test]
fn a_bluffer_widens_and_a_tight_player_stays_tight_over_the_hands() {
    let (old, old_text) = read(false, None);
    assert!(old_text.contains("range tightened toward premium"));
    let mut series = vec![];
    for n in [0, 4, 8, 12] {
        let (r, _) = read(true, Some(stat(n, n * 7 / 10, n / 4, n / 4)));
        series.push(mass(&r));
    }
    assert!(series.windows(2).all(|w| w[1] >= w[0] - 1e-9), "range grows with the evidence: {series:?}");
    assert!(series[3] > mass(&old) * 1.3, "wider than the fixed squeeze: {series:?} vs {}", mass(&old));
    let (tight, why) = read(true, Some(stat(12, 1, 2, 0)));
    assert!(mass(&tight) < mass(&old) * 0.8, "tight stays tight: {} vs {}", mass(&tight), mass(&old));
    assert!(mass(&tight) < series[3] * 0.5);
    assert!(why.contains("seen betting or raising in 1 of 12 hands") && why.contains("range narrowed"), "{why}");
}

#[test]
fn the_pane_says_what_the_read_is_based_on() {
    let (_, why) = read(true, Some(stat(10, 6, 2, 2)));
    assert!(why.contains("seen betting or raising in 6 of 10 hands"), "{why}");
    assert!(why.contains("showed a weak hand 2 times"), "{why}");
    assert!(why.contains("range widened"), "{why}");
    assert!(!why.contains("squeeze=") && !why.contains("premium combos"));
}

#[test]
fn off_is_the_pythons_fixed_squeeze() {
    let (a, ta) = read(false, None);
    let (b, tb) = read(false, Some(stat(12, 12, 4, 4)));
    assert_eq!(ta, tb);
    assert_eq!(a.iter().collect::<Vec<_>>(), b.iter().collect::<Vec<_>>());
}

#[test]
fn widen_factor_direction() {
    assert!(adapt_widen("aggressive", Some(&stat(10, 8, 3, 3))).0 > 1.5);
    assert!(adapt_widen("aggressive", Some(&stat(10, 1, 3, 0))).0 < 0.7);
    assert_eq!(adapt_widen("aggressive", None).0, 1.0);
}

#[test]
fn showdown_strength() {
    let c = |s: &str| Card::parse(s).unwrap();
    let board = [c("Kd"), c("7s"), c("2c"), c("9h"), c("4d")];
    assert_eq!(showdown_is_weak(&[c("Qh"), c("Jd")], &board), Some(true));
    assert_eq!(showdown_is_weak(&[c("7h"), c("3d")], &board), Some(true));
    assert_eq!(showdown_is_weak(&[c("Kh"), c("3d")], &board), Some(false));
    assert_eq!(showdown_is_weak(&[c("Ah"), c("Ad")], &board), Some(false));
    assert_eq!(showdown_is_weak(&[c("Ah"), c("Ad")], &[]), None);
}

#[test]
fn over_forty_hands_the_window_learns_who_bets_often() {
    use poker::game::Player;
    use poker::window::{Need, Start, Window};
    let mut rng = PyRandom::new(11);
    let mut ps = vec![Player::new("left", "human")];
    for (n, st) in poker::bots::DEFAULT_BOT_LINEUP {
        ps.push(Player::new(n, st));
    }
    let mut w = Window::new(ps);
    w.engine_bots = false;
    let mut dealt = 0;
    for _ in 0..40 {
        match w.start_hand(&mut rng) {
            Start::Dealt => dealt += 1,
            _ => break,
        }
        for _ in 0..400 {
            match w.need() {
                Need::Human => w.apply_human_action(&mut rng, 'f', 0),
                Need::Bot(_) => {
                    w.bot_step(&mut rng);
                }
                Need::NextCard => w.next_card(&mut rng),
                _ => break,
            }
        }
    }
    assert!(dealt >= 30, "{dealt} hands dealt");
    let get = |n: &str| w.ctx.adapt.iter().find(|(m, _)| m == n).map(|(_, s)| s.clone()).unwrap();
    let (angela, tim) = (get("Aggro Angela"), get("Tight Tim"));
    eprintln!("Angela {angela:?}\nTim {tim:?}");
    assert!(angela.hands >= 25 && tim.hands >= 25);
    assert!(angela.aggr_hands > tim.aggr_hands, "Angela bets in more hands than Tim");
    assert!(angela.shown_aggr + tim.shown_aggr > 0, "some hand was shown after betting");
    let wa = adapt_widen("aggressive", Some(&angela)).0;
    let wt = adapt_widen("tight", Some(&tim)).0;
    assert!(wa > wt, "Angela's range scale {wa:.2} against Tim's {wt:.2}");
}

#[test]
fn the_persons_stats_row_has_the_equity_against_the_ranges() {
    use poker::game::Player;
    use poker::window::{Fixes, Need, Window};
    for fix in [true, false] {
        let mut rng = PyRandom::new(5);
        let mut ps = vec![Player::new("left", "human")];
        for (n, st) in poker::bots::DEFAULT_BOT_LINEUP {
            ps.push(Player::new(n, st));
        }
        let mut w = Window::new(ps);
        w.engine_bots = false;
        w.fixes = if fix { Fixes::default() } else { Fixes::python() };
        w.start_hand(&mut rng);
        for _ in 0..200 {
            match w.need() {
                Need::Human => w.apply_human_action(&mut rng, 'c', 0),
                Need::Bot(_) => {
                    w.bot_step(&mut rng);
                }
                Need::NextCard => w.next_card(&mut rng),
                _ => break,
            }
        }
        let rows: Vec<_> = w.street_stats.iter().flat_map(|(_, r)| r.iter()).filter(|r| r.hero && r.true_eq.is_some()).collect();
        assert!(!rows.is_empty());
        let bots: Vec<_> = w.street_stats.iter().flat_map(|(_, r)| r.iter()).filter(|r| !r.hero && r.true_eq.is_some() && r.active).collect();
        if fix {
            assert!(bots.iter().any(|r| r.range_eq.is_some_and(|e| (0.0..=1.0).contains(&e))), "a bot's row has its own ranges equity");
        } else {
            assert!(bots.iter().all(|r| r.range_eq.is_none()));
        }
        if fix {
            assert!(rows.iter().any(|r| r.range_eq.is_some_and(|e| (0.0..=1.0).contains(&e))), "ranges equity present");
        } else {
            assert!(rows.iter().all(|r| r.range_eq.is_none()));
        }
    }
}
