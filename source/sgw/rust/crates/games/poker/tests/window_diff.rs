// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::bots::make_random_bot_lineup;
use poker::game::Player;
use poker::rng::PyRandom;
use poker::window::{Ev, Need, Start, Window};
use serde_json::Value;

type Pots = Vec<(String, i64, Vec<String>, bool)>;

fn ev_of(e: &Value) -> Option<Ev> {
    let a = e.as_array().unwrap();
    match a[0].as_str().unwrap() {
        "act" => Some(Ev::Act {
            seat: a[1].as_u64().unwrap() as usize,
            action: a[2].as_str().unwrap().chars().next().unwrap(),
            amount: a[3].as_i64().unwrap(),
            pot: a[4].as_i64().unwrap(),
            stack: a[5].as_i64().unwrap(),
            to_call: a[6].as_i64().unwrap(),
            street: a[7].as_u64().unwrap() as usize,
        }),
        "street_end" => Some(Ev::StreetEnd { street: a[1].as_u64().unwrap() as usize, pot: a[2].as_i64().unwrap() }),
        "next_card" => Some(Ev::NextCard),
        _ => None,
    }
}

fn peek(rng: &PyRandom) -> f64 {
    let mut r = rng.clone();
    r.random()
}

fn stacks(w: &Window) -> Vec<i64> {
    w.g.players.iter().map(|p| p.stack).collect()
}

fn strs(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

fn ints(v: &Value) -> Vec<i64> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect()
}

fn first_diff<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    a.iter().zip(b.iter()).position(|(x, y)| x != y).unwrap_or(a.len().min(b.len()))
}

fn apply_toggles(w: &mut Window, rng: &mut PyRandom, ts: &Value) {
    let Some(list) = ts.as_array() else { return };
    for t in list {
        if t[0] == "mode" {
            w.set_range_mode(t[1].as_str().unwrap(), rng);
            continue;
        }
        let v = t[1].as_bool().unwrap();
        match t[0].as_str().unwrap() {
            "god" => w.toggle_god_mode(v),
            "stats" => w.toggle_stats(v, rng),
            "tom" => w.toggle_tom(v, rng),
            "vis" => w.tom.use_visible_cards_only = v,
            other => panic!("toggle {other}"),
        }
    }
}

fn ord_sum(t: &str) -> u64 {
    t.chars().map(|c| c as u64).sum::<u64>() % 1000003
}

#[test]
fn window_flow_matches_python() {
    let path = std::env::var("WINDOW_CORPUS")
        .unwrap_or_else(|_| format!("{}/../../../tools/poker/window_corpus.jsonl", env!("CARGO_MANIFEST_DIR")));
    run_corpus(&path, 1000);
}

#[test]
fn window_aids_match_python() {
    let path = format!("{}/../../../tools/poker/window_corpus_aids.jsonl", env!("CARGO_MANIFEST_DIR"));
    run_corpus(&path, 500);
}

#[test]
fn window_tom_matches_python() {
    let path = format!("{}/../../../tools/poker/window_corpus_tom.jsonl", env!("CARGO_MANIFEST_DIR"));
    run_corpus(&path, 500);
}

#[test]
fn window_bot_pool_matches_python() {
    let path = format!("{}/../../../tools/poker/window_corpus_pool.jsonl", env!("CARGO_MANIFEST_DIR"));
    run_corpus(&path, 300);
}

#[test]
fn window_session_log_matches_python() {
    poker::textmode::pin_now(Some([2026, 11, 30, 12, 0, 0]));
    let dir = format!("{}/../../../tools/poker/window_log_corpus", env!("CARGO_MANIFEST_DIR"));
    let mut total = 0;
    for seed in [1, 2, 3] {
        run_corpus_log(&format!("{dir}/seed{seed}.jsonl"), 40, Some(format!("{dir}/seed{seed}.log")));
        total += 1;
    }
    assert_eq!(total, 3);
    poker::textmode::pin_now(None);
}

fn run_corpus(path: &str, min_hands: usize) {
    run_corpus_log(path, min_hands, None)
}

fn check_log(w: &mut Window, want: &str, seed: u64) -> usize {
    w.log_session_summary();
    let got = w.take_log();
    if got == want {
        return 0;
    }
    let (g, wl): (Vec<&str>, Vec<&str>) = (got.lines().collect(), want.lines().collect());
    let i = first_diff(&g, &wl);
    eprintln!(
        "LOG MISMATCH seed {seed}: line {} rust {:?} python {:?} (lines {} {}, bytes {} {})",
        i + 1,
        g.get(i),
        wl.get(i),
        g.len(),
        wl.len(),
        got.len(),
        want.len()
    );
    g.iter().zip(wl.iter()).filter(|(a, b)| a != b).count() + g.len().abs_diff(wl.len())
}

fn run_corpus_log(path: &str, min_hands: usize, log: Option<String>) {
    let want_log = log.map(|p| poker::plain::plain(&std::fs::read_to_string(p).unwrap()));
    let mut log_bad = 0usize;
    let mut cur_seed = 0u64;
    let text = std::fs::read_to_string(path).unwrap();
    let mut rng = PyRandom::new(0);
    let mut w = Window::new(vec![]);
    let (mut hands, mut bad, mut seeds, mut acts, mut livelocks) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut skip_seed = false;
    let mut pool_checks = 0usize;
    for (ln, line) in text.lines().enumerate() {
        let r: Value = poker::plain::plain_value(serde_json::from_str(line).unwrap());
        if let Some(seed) = r.get("seed") {
            if let Some(want) = &want_log {
                if seeds > 0 {
                    log_bad += check_log(&mut w, want, cur_seed);
                }
            }
            cur_seed = seed.as_u64().unwrap();
            seeds += 1;
            skip_seed = false;
            rng = PyRandom::new(seed.as_u64().unwrap() as u128);
            let mut players = vec![Player::new("Hero (You)", "human")];
            for (n, s) in make_random_bot_lineup(&mut rng) {
                players.push(Player::new(n, s));
            }
            w = Window::new(players);
            w.fixes = poker::window::Fixes::python();
            if want_log.is_some() {
                w.enable_log();
            }
            w.engine_bots = false;
            w.tom.use_visible_cards_only = seed.as_u64().unwrap() % 2 == 0;
            if r.get("unlock").and_then(Value::as_bool) == Some(true) {
                w.beat_defaults_unlocked = true;
                if let Some(p) = r["prefs"].as_object() {
                    for (k, v) in p {
                        w.bot_preferences[k.parse::<usize>().unwrap()] = v.as_str().unwrap().to_string();
                    }
                }
                w.apply_bot_preferences();
            }
            let got: Vec<(String, String)> = w.g.players.iter().map(|p| (p.name.clone(), p.style.clone())).collect();
            let want: Vec<(String, String)> = r["lineup"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| (x[0].as_str().unwrap().to_string(), x[1].as_str().unwrap().to_string()))
                .collect();
            assert_eq!(got, want, "lineup of seed {seed}");
            continue;
        }
        if skip_seed {
            continue;
        }
        hands += 1;
        let tag = format!("line {} (hand {})", ln + 1, r["n"]);
        let mut problems: Vec<String> = vec![];
        let kind = r["k"].as_str().unwrap();
        let want_stacks = ints(&r["stacks"]);
        if kind == "livelock" {
            let before = ints(&r["stacks_before"]);
            if stacks(&w) != before {
                problems.push(format!("state before: stacks {:?} vs {before:?}", stacks(&w)));
            }
        }
        if kind == "reset" {
            let s = w.start_hand(&mut rng);
            if s != Start::HeroBusted {
                problems.push(format!("expected HeroBusted, got {s:?}"));
            }
            w.reset_game();
            if stacks(&w) != want_stacks {
                problems.push(format!("reset stacks {:?} vs {:?}", stacks(&w), want_stacks));
            }
        } else {
            let before = ints(&r["stacks_before"]);
            if stacks(&w) != before || w.g.dealer_idx != r["dealer_before"].as_u64().unwrap() as usize {
                problems.push(format!(
                    "state before: stacks {:?} dealer {} vs {:?} {}",
                    stacks(&w),
                    w.g.dealer_idx,
                    before,
                    r["dealer_before"]
                ));
            }
            w.tom_trace.clear();
            w.eq_trace.clear();
            if let Some(pre) = r.get("pre") {
                apply_toggles(&mut w, &mut rng, pre);
            }
            let pre_eq = w.eq_trace.clone();
            let s = w.start_hand(&mut rng);
            if s != Start::Dealt {
                problems.push(format!("expected Dealt, got {s:?}"));
            } else {
                if let Some(l) = r.get("lineup") {
                    let got: Vec<Vec<String>> = w.g.players.iter().map(|p| vec![p.name.clone(), p.style.clone()]).collect();
                    let want: Vec<Vec<String>> = l.as_array().unwrap().iter().map(strs).collect();
                    if got != want {
                        problems.push(format!("lineup {got:?} vs {want:?}"));
                    }
                    pool_checks += 1;
                }
                let hole: Vec<Vec<String>> =
                    w.g.players.iter().map(|p| p.hand.iter().map(|c| c.to_string()).collect()).collect();
                let want_hole: Vec<Vec<String>> = r["hole"].as_array().unwrap().iter().map(strs).collect();
                if hole != want_hole {
                    problems.push(format!("hole {hole:?} vs {want_hole:?}"));
                }
                let evs = r["events"].as_array().unwrap();
                let mut heroes: Vec<(char, i64, Value)> = evs
                    .iter()
                    .filter(|e| e[0] == "hero")
                    .map(|e| (e[1].as_str().unwrap().chars().next().unwrap(), e[2].as_i64().unwrap(), e.get(3).cloned().unwrap_or(Value::Null)))
                    .collect();
                heroes.reverse();
                let limit = if kind == "livelock" { Some(evs.iter().filter_map(ev_of).count()) } else { None };
                let mut guard = 0;
                loop {
                    guard += 1;
                    if limit.is_some_and(|n| w.events.len() >= n) {
                        break;
                    }
                    if guard > 2000 {
                        problems.push("loop guard".into());
                        break;
                    }
                    match w.need() {
                        Need::Human => match heroes.pop() {
                            Some((a, amt, ts)) => {
                                apply_toggles(&mut w, &mut rng, &ts);
                                w.apply_human_action(&mut rng, a, amt)
                            }
                            None => {
                                problems.push("hero asked more often than recorded".into());
                                break;
                            }
                        },
                        Need::Bot(_) => {
                            w.bot_step(&mut rng);
                        }
                        Need::NextCard => w.next_card(&mut rng),
                        Need::HandOver => break,
                        Need::None => {
                            problems.push("need None".into());
                            break;
                        }
                    }
                }
                if !heroes.is_empty() && limit.is_none() {
                    problems.push(format!("{} recorded hero actions unused", heroes.len()));
                }
                let want_ev: Vec<Ev> = evs.iter().filter_map(ev_of).collect();
                acts += want_ev.len();
                if w.events != want_ev {
                    let i = first_diff(&w.events, &want_ev);
                    problems.push(format!(
                        "events differ at #{i}: rust {:?} python {:?} (lens {} {})",
                        w.events.get(i),
                        want_ev.get(i),
                        w.events.len(),
                        want_ev.len()
                    ));
                }
                let want_eq: Vec<(char, i64, usize)> = r["eq"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|e| {
                        (e[0].as_str().unwrap().chars().next().unwrap(), e[1].as_i64().unwrap(), e[2].as_u64().unwrap() as usize)
                    })
                    .collect();
                let got_eq: Vec<(char, i64, usize)> = pre_eq.iter().chain(w.eq_trace.iter()).copied().collect();
                if got_eq != want_eq {
                    let i = first_diff(&got_eq, &want_eq);
                    problems.push(format!(
                        "equity calls differ at #{i}: rust {:?} python {:?} (lens {} {})",
                        got_eq.get(i),
                        want_eq.get(i),
                        got_eq.len(),
                        want_eq.len()
                    ));
                }
                if limit.is_some() {
                    skip_seed = true;
                    let want_next: f64 = r["rng"].as_str().unwrap().parse().unwrap();
                    if peek(&rng).to_bits() != want_next.to_bits() {
                        problems.push(format!("rng next {} vs {}", peek(&rng), want_next));
                    }
                    livelocks += 1;
                    if !problems.is_empty() {
                        bad += 1;
                        eprintln!("MISMATCH {tag}: {}", problems.join(" | "));
                    }
                    continue;
                }
                let board: Vec<String> = w.g.board.iter().map(|c| c.to_string()).collect();
                if board != strs(&r["board"]) {
                    problems.push(format!("board {board:?} vs {}", r["board"]));
                }
                let pots: Pots = w
                    .last_pot_breakdown
                    .iter()
                    .map(|p| (p.label.clone(), p.amount, p.winners.clone(), p.uncalled))
                    .collect();
                let want_pots: Pots = r["pots"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| (p[0].as_str().unwrap().to_string(), p[1].as_i64().unwrap(), strs(&p[2]), p[3].as_bool().unwrap()))
                    .collect();
                if pots != want_pots {
                    problems.push(format!("pots {pots:?} vs {want_pots:?}"));
                }
                if stacks(&w) != want_stacks {
                    problems.push(format!("stacks {:?} vs {:?}", stacks(&w), want_stacks));
                }
                if w.g.blind_level != r["blind_level"].as_u64().unwrap() as usize {
                    problems.push(format!("blind level {} vs {}", w.g.blind_level, r["blind_level"]));
                }
                if w.spectating != r["spect"].as_bool().unwrap() {
                    problems.push("spectating flag".into());
                }
                match r.get("game_over") {
                    Some(name) => {
                        let who = w.game_over.map(|i| w.g.players[i].name.clone());
                        if who.as_deref() != name.as_str() {
                            problems.push(format!("game over {who:?} vs {name}"));
                        }
                        w.reset_game();
                    }
                    None => {
                        if w.game_over.is_some() {
                            problems.push("unexpected game over".into());
                        }
                    }
                }
                if r.get("tomcalls").is_some() {
                    for (k, got, want) in [
                        ("god", w.god_mode, r["god"].as_bool().unwrap()),
                        ("stats", w.show_stats, r["stats"].as_bool().unwrap()),
                        ("tom visible", w.tom_visible, r["tom"].as_bool().unwrap()),
                        ("use_visible_cards_only", w.tom.use_visible_cards_only, r["vis"].as_bool().unwrap()),
                    ] {
                        if got != want {
                            problems.push(format!("{k}: rust {got} python {want}"));
                        }
                    }
                    let want_calls: Vec<(String, usize, u64)> = r["tomcalls"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|c| (c[0].as_str().unwrap().to_string(), c[1].as_u64().unwrap() as usize, c[2].as_u64().unwrap()))
                        .collect();
                    if w.tom_trace != want_calls {
                        let i = first_diff(&w.tom_trace, &want_calls);
                        problems.push(format!(
                            "ToM analyses differ at #{i}: rust {:?} python {:?} (lens {} {})",
                            w.tom_trace.get(i),
                            want_calls.get(i),
                            w.tom_trace.len(),
                            want_calls.len()
                        ));
                    }
                    let ah = &r["ah"];
                    let got_ah = (w.action_history.len() as u64, ord_sum(&w.action_history.join("\n")));
                    if got_ah != (ah[0].as_u64().unwrap(), ah[1].as_u64().unwrap()) {
                        problems.push(format!("action_history {got_ah:?} vs {ah}"));
                    }
                    let mut got169: std::collections::BTreeMap<String, std::collections::BTreeMap<String, Vec<i64>>> =
                        Default::default();
                    for (n, h) in &w.ctx.history.players {
                        let e = got169.entry(n.clone()).or_default();
                        for (k, c) in h {
                            e.insert(k.clone(), vec![c.seen, c.played, c.raised, c.called, c.folded, c.won, c.lost, c.net_cash]);
                        }
                    }
                    let want169: std::collections::BTreeMap<String, std::collections::BTreeMap<String, Vec<i64>>> =
                        serde_json::from_value(r["h169"].clone()).unwrap();
                    if got169 != want169 {
                        problems.push("169-grid session history differs".into());
                    }
                    let a = &r["acts"];
                    let got_acts = (
                        w.ctx.hero_aggressive_acts,
                        w.ctx.hero_passive_acts,
                        w.ctx.hero_realized_sum.to_bits(),
                        w.ctx.hero_raw_equity_sum.to_bits(),
                        w.ctx.hero_equity_n,
                    );
                    let want_acts = (
                        a[0].as_i64().unwrap(),
                        a[1].as_i64().unwrap(),
                        a[2].to_string().parse::<f64>().unwrap().to_bits(),
                        a[3].to_string().parse::<f64>().unwrap().to_bits(),
                        a[4].as_i64().unwrap(),
                    );
                    if got_acts != want_acts {
                        problems.push(format!("hero counters {got_acts:?} vs {want_acts:?}"));
                    }
                }
                if w.g.dealer_idx != r["dealer"].as_u64().unwrap() as usize {
                    problems.push(format!("dealer {} vs {}", w.g.dealer_idx, r["dealer"]));
                }
                if r.get("hero_won_game").is_some() {
                    w.randomize_bots_enabled = false;
                }
            }
        }
        let want_next: f64 = r["rng"].as_str().unwrap().parse().unwrap();
        if peek(&rng).to_bits() != want_next.to_bits() {
            problems.push(format!("rng next {} vs {}", peek(&rng), want_next));
        }
        if !problems.is_empty() {
            bad += 1;
            if bad <= 8 {
                eprintln!("MISMATCH {tag}: {}", problems.join(" | "));
            }
            skip_seed = true;
        }
    }
    if let Some(want) = &want_log {
        log_bad += check_log(&mut w, want, cur_seed);
        eprintln!("session log: {} bytes, {log_bad} differing lines", want.len());
    }
    assert_eq!(log_bad, 0, "session log differs from the Python window's");
    eprintln!("window corpus: {seeds} seeds, {hands} hands, {acts} trace entries, {livelocks} livelock records, {pool_checks} lineups, {bad} bad");
    assert!(hands >= min_hands, "corpus too small: {hands} hands");
    assert_eq!(bad, 0);
}
