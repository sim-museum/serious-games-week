// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/b797.rs"]
mod b797;

use biq_core::game::{self, Game, Phase, Settings};
use biq_core::hint_why::HintReport;
use biq_core::models::*;
use biq_ui::paths;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {what}", if ok { "ok  " } else { "FAIL" });
    if !ok {
        fails.push(what.to_string());
    }
}

fn recount(r: &HintReport) -> Vec<(Card, usize)> {
    let st = &r.stats;
    st.cards.iter().enumerate().map(|(ci, &c)| (Card::from_code52(c), (0..st.worlds.len()).filter(|&i| st.tricks[ci][i] as i64 >= r.need).count())).collect()
}

fn main() {
    biq_ui::testenv::isolate();
    let env = paths::find_env().expect("engine environment");
    let st = Settings::default();
    let mut fails: Vec<String> = vec![];

    let g = b797::at_trick5(&env);
    let snap = g.snapshot();
    let (c, why, rep) = game::card_hint_report(&env, &st, &snap, EAST).expect("a hint");
    let r = rep.expect("the Monte-Carlo defence ran: a report");
    println!("hint {} -- {why}", c.to_str());
    for l in &r.lines {
        println!("{:>4} beats in {:>2}/{} avg {:.2} imps {:+.2}", l.card.to_str(), l.goal_layouts, r.n, l.avg_tricks, l.imps);
    }
    let h2 = Card::from_str("H2").unwrap();
    let hj = Card::from_str("HJ").unwrap();
    check(c == h2 && r.card == h2, "the Hint on board 797 is H2", &mut fails);
    check(r.need == 1 && r.n == 500 && r.defending, "East needs 1 more trick to beat 3NT, over 500 sampled layouts (the Hint samples 500, the computer 60)", &mut fails);
    let mut tricks = g.board.tricks.clone();
    tricks.push(Trick { cards: vec![Card::from_str("D7").unwrap()], leader: EAST, winner: None });
    let (seat, all) = biq_core::play::dd_cards::card_tricks(&g.original.clone().map(|c| Some(Hand { cards: c })), &tricks, 16, Some(NOTRUMP)).expect("the true layout solves");
    check(seat == EAST && all.len() == 9 && all.iter().all(|(_, t)| *t == 4), "all hands known: every lead leaves East-West 4 tricks, North-South 9 (H2 gives no tenth trick, nothing beats 3NT)", &mut fails);
    let st2 = &r.stats;
    let ci = st2.cards.iter().position(|&x| x == h2.code52()).unwrap();
    let west_has: Vec<bool> = st2.worlds.iter().map(|w| w[WEST as usize] & (1u64 << hj.code52()) != 0).collect();
    let north_has: Vec<bool> = st2.worlds.iter().map(|w| w[NORTH as usize] & (1u64 << hj.code52()) != 0).collect();
    check((0..500).all(|i| west_has[i] != north_has[i]), "in every layout the last heart (HJ) is with West or with North, never elsewhere", &mut fails);
    let (nw, nn) = (west_has.iter().filter(|x| **x).count(), north_has.iter().filter(|x| **x).count());
    let w_beat = (0..500).filter(|&i| west_has[i] && st2.tricks[ci][i] >= 1).count();
    let n_beat = (0..500).filter(|&i| north_has[i] && st2.tricks[ci][i] >= 1).count();
    println!("HJ with West in {nw} layouts (H2 beats 3NT in {w_beat}), with North in {nn} (H2 beats it in {n_beat})");
    check(w_beat == nw && nw > 10 && nn > 10, "H2 beats 3NT in every layout where West holds the HJ (a real share of the layouts)", &mut fails);
    let best_other = r.lines.iter().filter(|l| l.card != h2).map(|l| l.goal_layouts).max().unwrap();
    let h2_goal = r.lines.iter().find(|l| l.card == h2).unwrap().goal_layouts;
    check(h2_goal > best_other, &format!("H2 beats 3NT in more layouts ({h2_goal}) than any other card ({best_other})"), &mut fails);
    let re = recount(&r);
    check(r.lines.iter().all(|l| re.iter().find(|(c, _)| *c == l.card).map(|(_, n)| *n) == Some(l.goal_layouts)), "every card's count in the report equals the count recomputed from the raw layouts", &mut fails);
    check(why == r.text, "the hint's reason is the report's text", &mut fails);
    check(r.text.contains(&format!("\u{2665}2 beats 3NT in {h2_goal} of 500 sampled layouts")) && r.text.contains("needs 1 more trick"), &format!("text: the count and what East needs: {}", r.text), &mut fails);
    let k = r.key.as_ref();
    check(k.map(|k| k.card == hj).unwrap_or(false), "text: the card that decides it is the HJ", &mut fails);
    if let Some(k) = k {
        let wcase = k.cases.iter().find(|c| c.holder == WEST).unwrap();
        let ncase = k.cases.iter().find(|c| c.holder == NORTH).unwrap();
        check(wcase.layouts == nw && wcase.goal_layouts == w_beat && ncase.layouts == nn && ncase.goal_layouts == n_beat, "text: the HJ counts per holder equal the recomputed ones", &mut fails);
        check(r.text.contains(&format!("West (your partner) holds it in {nw} layouts, and \u{2665}2 beats 3NT in {w_beat} of them")) && r.text.contains(&format!("North (declarer) holds it in {nn} layouts, and \u{2665}2 beats 3NT in {n_beat} of them")), "text: West (your partner) and North (declarer) with their counts", &mut fails);
    }
    check(r.text.contains("Basis: 500 layouts"), "text: says what it is based on", &mut fails);
    println!("{}", r.text);
    let mut engine_cards = std::collections::BTreeSet::new();
    let mut hint_cards = std::collections::BTreeSet::new();
    let mut asks_h2 = 0;
    for _ in 0..6 {
        let (hc, _, rep) = game::card_hint_report(&env, &st, &snap, EAST).unwrap();
        let rep = rep.unwrap();
        engine_cards.insert(rep.engine_card.to_str());
        hint_cards.insert(hc.to_str());
        asks_h2 += (hc == h2) as usize;
        println!("ask: engine {} hint {} (beats 3NT in {} of 500)", rep.engine_card.to_str(), hc.to_str(), rep.lines.iter().find(|l| l.card == hc).unwrap().goal_layouts);
    }
    println!("engine cards over the asks: {engine_cards:?}; hint cards: {hint_cards:?}");
    let n_h2 = asks_h2;
    check(n_h2 >= 5, &format!("the Hint is H2 in {n_h2} of 6 asks, whichever near-equal card the plain search happened to prefer"), &mut fails);

    let mut asked = 0;
    let mut changed = 0;
    for board in [3i64, 7, 12, 19, 26, 41, 58] {
        let mut g = Game::new_board(&env, board).expect("board");
        let mut guard = 0;
        while g.phase != Phase::Done && guard < 120 {
            guard += 1;
            if g.phase == Phase::Play && g.board.tricks.len() >= 3 && g.board.tricks.len() <= 9 && g.board.current_trick.as_ref().map(|t| t.cards.len()).unwrap_or(0) == 0 {
                let seat = g.to_act;
                let snap = g.snapshot();
                if let Some((c, why, Some(r))) = game::card_hint_report(&env, &st, &snap, seat) {
                    asked += 1;
                    let re = recount(&r);
                    let ok_counts = r.lines.iter().all(|l| re.iter().find(|(c, _)| *c == l.card).map(|(_, n)| *n) == Some(l.goal_layouts));
                    let top = r.lines.iter().map(|l| l.imps).fold(f64::MIN, f64::max);
                    let mine = r.lines.iter().find(|l| l.card == c).map(|l| l.imps).unwrap_or(f64::MIN);
                    let ok_card = mine >= top - 0.15 - 1e-9;
                    let ok_changed = !r.changed || mine >= r.lines.iter().find(|l| l.card == r.engine_card).map(|l| l.imps).unwrap_or(f64::MAX) + 0.15 - 1e-9;
                    let ok_text = why == r.text && r.text.contains("Basis:") && r.text.contains(&format!("{}", r.n)) && (r.need <= 0 || r.text.contains("more trick"));
                    if r.changed {
                        changed += 1;
                        println!("board {board} trick {}: the hint {} replaced {}\n{}", g.board.tricks.len() + 1, c.to_str(), r.engine_card.to_str(), r.text);
                    }
                    if !(ok_counts && ok_card && ok_changed && ok_text) {
                        check(false, &format!("board {board} trick {} seat {}: counts {ok_counts} card {ok_card} changed {ok_changed} text {ok_text}: {}", g.board.tricks.len() + 1, seat_to_char(seat), r.text), &mut fails);
                    }
                }
            }
            if g.step_computer(&env, &st).is_err() {
                break;
            }
        }
    }
    check(asked >= 15, &format!("other boards: {asked} Hints asked at defenders and declarers, every report consistent ({changed} changed the engine's card)"), &mut fails);
    println!("{} failures", fails.len());
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
