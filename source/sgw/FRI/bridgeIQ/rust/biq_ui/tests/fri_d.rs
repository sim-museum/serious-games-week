// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/b797.rs"]
mod b797;
use biq_core::game;
use biq_core::models::*;
use biq_ui::paths;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {what}", if ok { "ok  " } else { "FAIL" });
    if !ok {
        fails.push(what.to_string());
    }
}

fn ask(env: &game::Env, st: &game::Settings, snap: &BoardState) -> (String, usize, usize, Card) {
    let hj = Card::from_str("HJ").unwrap();
    let (c, why, rep) = game::card_hint_report(env, st, snap, EAST).unwrap();
    let r = rep.unwrap();
    let nw = r.stats.worlds.iter().filter(|w| w[WEST as usize] & (1u64 << hj.code52()) != 0).count();
    let g2 = r.lines.iter().find(|l| l.card == c).unwrap().goal_layouts;
    (why, nw, g2, c)
}

fn main() {
    biq_ui::testenv::isolate();
    let env = paths::find_env().expect("engine environment");
    let st = game::Settings::default();
    let g = b797::at_trick5(&env);
    let snap = g.snapshot();
    let mut fails: Vec<String> = vec![];

    unsafe { std::env::set_var("BIQ_HINT_SEED", "0") };
    let mut old: Vec<(usize, usize)> = vec![];
    for _ in 0..20 {
        let (_, nw, g2, _) = ask(&env, &st, &snap);
        old.push((nw, g2));
    }
    let (wlo, whi) = (old.iter().map(|x| x.0).min().unwrap(), old.iter().map(|x| x.0).max().unwrap());
    let (blo, bhi) = (old.iter().map(|x| x.1).min().unwrap(), old.iter().map(|x| x.1).max().unwrap());
    println!("switch off, 20 asks: HJ with West {wlo}..{whi} of 500, chosen card beats 3NT in {blo}..{bhi}");
    unsafe { std::env::remove_var("BIQ_HINT_SEED") };

    let (t0, nw0, g0, c0) = ask(&env, &st, &snap);
    println!("{t0}");
    let mut same = 0;
    for _ in 0..10 {
        let (t, nw, g2, c) = ask(&env, &st, &snap);
        same += (t == t0 && nw == nw0 && g2 == g0 && c == c0) as usize;
    }
    check(same == 10, &format!("10 repeat asks of the same position give identical text ({same}/10)"), &mut fails);
    check(t0.contains("% of the layouts consistent with what you have seen, give or take "), "the text gives the share of layouts, with its sampling margin", &mut fails);

    let mut ws = vec![];
    let mut bs = vec![];
    let mut cards = std::collections::BTreeSet::new();
    for k in 0..10 {
        game::set_hint_seed_salt(&format!("seed{k}"));
        let (t, nw, g2, c) = ask(&env, &st, &snap);
        let (t_again, _, _, _) = ask(&env, &st, &snap);
        check(t == t_again, &format!("seed {k}: asked twice, the same text"), &mut fails);
        ws.push(nw as f64 * 100.0 / 500.0);
        bs.push(g2 as f64 * 100.0 / 500.0);
        cards.insert(c.to_str());
        println!("seed {k}: HJ west {nw}/500 north {} chosen {} beats {g2}/500", 500 - nw, c.to_str());
    }
    game::set_hint_seed_salt("");
    let spread = |v: &Vec<f64>| v.iter().cloned().fold(f64::MIN, f64::max) - v.iter().cloned().fold(f64::MAX, f64::min);
    println!("10 seeds: HJ-west spread {:.1} points, beat-count spread {:.1} points", spread(&ws), spread(&bs));
    check(spread(&ws) <= 10.0, "10 seeds: the HJ split varies by at most 10 percentage points (+-5)", &mut fails);
    check(spread(&bs) <= 10.0, "10 seeds: the chosen card's beat-count varies by at most 10 percentage points (+-5)", &mut fails);
    check(cards.len() == 1, &format!("10 seeds: one chosen card {cards:?}"), &mut fails);
    println!("{} failures", fails.len());
    game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
