// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::analysis::{self, Mode};
use poker::cards::Card;
use poker::game::Player;
use poker::rng::PyRandom;
use poker::window::{Need, Start, Window};
use serde_json::json;

fn c(s: &str) -> Card {
    Card::parse(s).unwrap()
}

fn shove_hand(raise_level_fix: bool) -> Window {
    scripted(Script { fix: raise_level_fix, ..Script::default() })
}

struct Script {
    fix: bool,
    hero_stack: i64,
    fiona_raises: usize,
    steve_raises: usize,
    flop_shove: bool,
}
impl Default for Script {
    fn default() -> Script {
        Script { fix: true, hero_stack: 200, fiona_raises: 3, steve_raises: 2, flop_shove: true }
    }
}

fn scripted(sc: Script) -> Window {
    let raise_level_fix = sc.fix;
    let mut rng = PyRandom::new(7);
    let mut hero = Player::new("left", "human");
    hero.stack = sc.hero_stack;
    let mut w = Window::new(vec![hero, Player::new("Fluid Fiona", "tom"), Player::new("Sharkey Steve", "shark")]);
    w.engine_bots = false;
    w.network_seats = vec![1, 2];
    w.fixes.tom_raise_level = raise_level_fix;
    assert_eq!(w.start_hand(&mut rng), Start::Dealt);
    w.g.players[0].hand = vec![c("5d"), c("8h")];
    w.g.players[1].hand = vec![c("Ah"), c("Ac")];
    w.g.players[2].hand = vec![c("Kh"), c("Ts")];
    let fixed = [c("3d"), c("8s"), c("9h"), c("Ks"), c("As")];
    let mut rest: Vec<Card> = w.g.deck.cards.iter().copied().filter(|x| !fixed.contains(x) && !w.g.players.iter().any(|p| p.hand.contains(x))).collect();
    let mut deck = fixed.to_vec();
    deck.append(&mut rest);
    w.g.deck.cards = deck;
    let (mut fiona_pre, mut steve_pre) = (0, 0);
    for _ in 0..100 {
        match w.need() {
            Need::Human => w.apply_human_action(&mut rng, 'c', 0),
            Need::Bot(1) => {
                if w.g.board.is_empty() {
                    fiona_pre += 1;
                    if fiona_pre <= sc.fiona_raises {
                        let amt = [3.0, 10.0, 22.0][fiona_pre - 1];
                        assert!(w.apply_network_action(&mut rng, "raise", amt));
                    } else {
                        assert!(w.apply_network_action(&mut rng, "call", 0.0));
                    }
                } else if w.g.board.len() == 3 && sc.flop_shove {
                    assert!(w.apply_network_action(&mut rng, "all-in", 0.0));
                } else {
                    assert!(w.apply_network_action(&mut rng, "check", 0.0));
                }
            }
            Need::Bot(2) => {
                if w.g.board.is_empty() && steve_pre < sc.steve_raises && w.g.current_bet > w.g.players[2].bet_in_round {
                    steve_pre += 1;
                    let amt = (w.g.current_bet - w.g.players[2].bet_in_round + 4) as f64;
                    assert!(w.apply_network_action(&mut rng, "raise", amt));
                } else if w.g.board.is_empty() {
                    assert!(w.apply_network_action(&mut rng, "call", 0.0));
                } else if w.g.current_bet > w.g.players[2].bet_in_round {
                    assert!(w.apply_network_action(&mut rng, "fold", 0.0));
                } else {
                    assert!(w.apply_network_action(&mut rng, "check", 0.0));
                }
            }
            Need::NextCard => w.next_card(&mut rng),
            _ => break,
        }
    }
    assert_eq!(w.need(), Need::HandOver, "the scripted hand ends");
    w
}

#[test]
fn calling_the_shove_with_second_pair_against_aces_is_a_mistake() {
    let w = shove_hand(true);
    let hist = w.action_history.join(" | ");
    assert!(!w.decision_ranges.is_empty(), "no ranges recorded: {hist}");
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    let flop: Vec<_> = b.decisions.iter().filter(|d| d.street == "Flop").collect();
    let d = flop.last().unwrap_or_else(|| panic!("no flop decision: {hist}"));
    let v = &d.verdict;
    eprintln!("{hist}\n{} | {} | {}", d.action, v.line(), v.basis);
    assert_eq!(v.taken, "call", "{}", d.action);
    assert!(v.basis.contains("Fluid Fiona"), "equity basis: {}", v.basis);
    assert!(v.equity < 0.30, "equity against Fiona's map {:.0}%", v.equity * 100.0);
    assert!(v.need.unwrap() > 0.30, "price {:?}", v.need);
    assert_eq!(v.computed_rating(), Some("mistake"), "{}", v.line());
    let a = v.actual.expect("actual-cards result in review mode");
    assert!((0.10..0.30).contains(&a), "actual {a}");
    let mut answers = json!({"biggest_mistake": {"event": 0, "what": ""}, "practice_point": ""});
    for x in &b.decisions {
        answers[&x.qid] = json!({"best_action": "call", "rating": "good", "reason": "strong equity"});
    }
    let text = analysis::render(&b, &answers);
    eprintln!("{text}");
    let at = text.find(&format!("Flop - decision {}: {}", b.decisions.iter().position(|x| x.qid == d.qid).unwrap() + 1, d.action)).expect("the flop decision");
    let block: Vec<&str> = text[at..].lines().take(4).collect();
    assert_eq!(block[1], "  Mistake (the price decides): second pair (8s), 19% equity vs Fluid Fiona's premium range; pot odds need 38% (18 points short).", "{text}");
    let rec = w.decision_ranges.iter().filter(|r| w.events.get(r.event).is_some_and(|e| matches!(e, poker::window::Ev::Act { street: 1, .. }))).last().unwrap();
    let fiona = rec.ranges.iter().find(|r| r.name == "Fluid Fiona").unwrap();
    assert!(fiona.map.get("AA").unwrap_or(0.0) > 0.0, "the map: {:?}", fiona.map);
    let again = poker::tom::equity_vs_maps(&w.g.players[0].hand, &[fiona.map.clone()], &[c("3d"), c("8s"), c("9h")], 1500, &mut PyRandom::new(1));
    assert!((again - rec.equity.unwrap()).abs() < 0.04, "the verdict's equity {} is the map's {again}", rec.equity.unwrap());
    assert!(block[2].starts_with("  Coach: strong equity"), "{text}");
    assert!(!text.contains("Hindsight"), "{text}");
    for gone in ["SPR", "5-bet", "trust the computed facts", "margin", "the model said"] {
        assert!(!text.contains(gone), "{gone:?} in {text}");
    }
}

#[test]
fn tom_raise_level_old_and_new() {
    let flop_basis = |w: &Window| {
        let b = analysis::build(w, 0, Mode::Review).unwrap();
        let d = b.decisions.iter().filter(|d| d.street == "Flop").last().unwrap().verdict.clone();
        (d.basis.clone(), d.equity)
    };
    let (old, old_eq) = flop_basis(&shove_hand(false));
    let (new, new_eq) = flop_basis(&shove_hand(true));
    assert!(old.contains("opened/raised preflop"), "{old}");
    assert!(new.contains("5-bet+ preflop"), "{new}");
    assert!(new_eq < old_eq, "the 5-bet range is stronger: {new_eq} vs {old_eq}");
}

#[test]
fn implied_odds_cap_the_computed_rating_with_deep_stacks() {
    use poker::analysis::Verdict;
    let draw = Verdict::compute("call", 35, 65, 1000, 0.32);
    assert_eq!((draw.need.unwrap() * 100.0).round(), 35.0);
    assert!(!draw.decides);
    assert_eq!(draw.computed_rating(), None);
    let t = draw.plain("good").join(" ");
    assert!(t.starts_with("Good.") && !t.contains("Dubious") && !t.contains("computed"), "{t}");
    let deep = Verdict::compute("call", 35, 65, 1000, 0.20);
    assert_eq!(deep.computed_rating(), Some("dubious"));
    let t = deep.plain("good").join(" ");
    assert!(t.starts_with("Dubious.") && t.contains("implied odds") && !t.contains("the price decides"), "{t}");
    assert!(deep.brief("good")[0].starts_with("Dubious (deep stacks leave implied odds): your hand, 20% equity vs random hands; pot odds need 35% (15 points short)."), "{:?}", deep.brief("good"));
    assert_eq!(deep.clone().on_river(true).computed_rating(), Some("mistake"));
    assert_eq!(Verdict::compute("call", 35, 65, 35, 0.20).computed_rating(), Some("mistake"));
    assert_eq!(Verdict::compute("call", 35, 65, 120, 0.20).computed_rating(), Some("mistake"));
    assert!(Verdict::compute("call", 35, 65, 120, 0.20).plain("good")[0].starts_with("Mistake: the price decides this one."));
    assert!(Verdict::compute("call", 35, 65, 120, 0.20).brief("good")[0].starts_with("Mistake (the price decides):"));
}

#[test]
fn a_short_call_needs_its_own_price() {
    use poker::analysis::{effective_call, Verdict};
    assert_eq!(effective_call(500, 700, 100), (100, 300));
    let v = Verdict::compute("call", 500, 700, 100, 0.30);
    assert_eq!((v.need.unwrap() * 100.0).round(), 25.0);
    assert!(v.decides, "an all-in call");
    let w = scripted(Script { hero_stack: 80, ..Script::default() });
    let b = analysis::build(&w, 0, Mode::Review).unwrap();
    let d = b.decisions.iter().filter(|d| d.street == "Flop").last().expect("a flop decision");
    let text = b.request.transcript.render();
    let fact = text.lines().filter(|l| l.contains("pot odds: call $") && l.contains("goes back")).last().unwrap_or_else(|| panic!("no capped pot-odds fact in {text}"));
    eprintln!("{} | {fact}", d.action);
    let call: i64 = d.action.trim_start_matches("calls $").split(|c: char| !c.is_ascii_digit()).next().unwrap().parse().unwrap();
    assert!(fact.contains(&format!("call ${call} (all the player has")), "{fact} vs {}", d.action);
    let need = d.verdict.need.unwrap();
    let pot_eff: i64 = fact.split(" into $").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
    assert!((need - call as f64 / (pot_eff + call) as f64).abs() < 1e-9);
}

#[test]
fn calling_a_reraise_after_raising_narrows_the_range() {
    let steve_at_flop = |fix: bool| {
        let w = scripted(Script { fix, fiona_raises: 2, steve_raises: 1, flop_shove: false, ..Script::default() });
        let hist = w.action_history.join(" | ");
        let d = w.decision_ranges.iter().filter(|d| w.events.get(d.event).is_some_and(|e| matches!(e, poker::window::Ev::Act { street: 1, .. }))).last().unwrap_or_else(|| panic!("no flop decision: {hist}"));
        let r = d.ranges.iter().find(|r| r.name == "Sharkey Steve").unwrap_or_else(|| panic!("no range for Steve: {hist}"));
        (r.action.clone(), hist)
    };
    let (new, hist) = steve_at_flop(true);
    assert!(hist.contains("Sharkey Steve: Calls"), "{hist}");
    assert!(new.starts_with("4-bet"), "{new}: {hist}");
    let (old, _) = steve_at_flop(false);
    assert!(old.starts_with("3-bet"), "{old}");
}
