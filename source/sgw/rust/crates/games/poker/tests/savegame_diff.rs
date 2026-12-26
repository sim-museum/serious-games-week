// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::game::{Player, STARTING_STACK};
use poker::savegame::*;
use poker::window::Window;
use serde_json::{Map, Value};
use std::process::{Command, Stdio};

const KEYS: [&str; 18] = [
    "hands", "pokerIQ_save_version", "saved_at", "players", "board", "pot", "dealer_idx", "current_bet", "street_idx",
    "current_player_idx", "last_raiser", "last_raise_size", "raises_this_round", "hand_number", "blind_level", "at_showdown",
    "action_log", "action_history",
];

fn corpus() -> Vec<Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/poker/save_corpus.jsonl");
    std::fs::read_to_string(path).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn window_for(seed: u64) -> Window {
    let mut rng = poker::rng::PyRandom::new(seed as u128);
    let mut players = vec![Player::new("Hero (You)", "human")];
    for (n, s) in poker::bots::make_random_bot_lineup(&mut rng) {
        players.push(Player::new(n, s));
    }
    Window::new(players)
}

fn blank() -> Window {
    window_for(0)
}

fn without_history(v: &Value) -> Value {
    let mut m: Map<String, Value> = v.as_object().unwrap().clone();
    m.shift_remove("hand_history");
    Value::Object(m)
}

#[test]
fn saves_round_trip_and_format() {
    let (mut n, mut bad, mut fmt) = (0, 0, 0);
    for r in corpus().iter().filter(|r| r["k"] == "save") {
        n += 1;
        let payload = &r["payload"];
        let mut w = window_for(r["seed"].as_u64().unwrap());
        let hands = apply(&mut w, payload).expect("loads");
        let built = build(&w, &hands, payload["saved_at"].as_str().unwrap());
        let keys: Vec<&String> = built.as_object().unwrap().keys().collect();
        let want_keys: Vec<&String> = payload.as_object().unwrap().keys().collect();
        if keys != want_keys || without_history(&built) != without_history(payload) {
            bad += 1;
            eprintln!("MISMATCH round trip {} {}: first differing key {:?}; keys {keys:?} vs {want_keys:?}", r["seed"], r["tag"], KEYS.iter().find(|k| built[**k] != payload[**k]));
        }
        if dumps_indent2(payload) != r["text"].as_str().unwrap() {
            fmt += 1;
            eprintln!("MISMATCH indent-2 text {} {}", r["seed"], r["tag"]);
        }
    }
    eprintln!("saves: {n} round trips, {bad} mismatches, {fmt} text mismatches");
    assert!(n >= 30);
    assert_eq!(bad + fmt, 0);
}

#[test]
fn buy_more_chips_matches_python() {
    let (mut n, mut bad) = (0, 0);
    for r in corpus().iter().filter(|r| r["k"] == "buy") {
        n += 1;
        let mut w = blank();
        w.g.players[0].name = "Hero (You)".into();
        w.g.players[0].stack = r["before"]["stack"].as_i64().unwrap();
        w.g.blind_level = r["before"]["blind_level"].as_u64().unwrap() as usize;
        w.hand_in_progress = r["before"]["in_progress"].as_bool().unwrap();
        w.g.starting_stacks = if r["after"]["start"].is_null() { vec![] } else { vec![0; 6] };
        let amount = r["amount"].as_i64().unwrap();
        let msgs = r["msgs"].as_array().unwrap();
        let mut ok = true;
        if w.hand_in_progress {
            ok &= msgs.len() == 1 && msgs[0][1] == BUY_WAIT && r["asked"].as_array().unwrap().is_empty();
            ok &= buy_chips(&mut w, amount).is_none();
        } else {
            let (suggested, prompt) = buy_prompt(w.g.players[0].stack, w.g.blind_level);
            let a = &r["asked"][0];
            ok &= a["value"].as_i64() == Some(suggested) && a["label"].as_str() == Some(prompt.as_str());
            let got = buy_chips(&mut w, amount);
            if amount > 0 {
                ok &= got.as_deref() == msgs[0][1].as_str();
            } else {
                ok &= got.is_none() && msgs.is_empty();
            }
        }
        ok &= w.g.players[0].stack == r["after"]["stack"].as_i64().unwrap();
        if !r["after"]["start"].is_null() && amount > 0 {
            ok &= w.g.starting_stacks[0] == r["after"]["start"].as_i64().unwrap() || w.hand_in_progress;
        }
        if !ok {
            bad += 1;
            eprintln!("MISMATCH buy {} {}", r["seed"], r["tag"]);
        }
    }
    eprintln!("buy more chips: {n} cases, {bad} mismatches (default stack {STARTING_STACK})");
    assert!(n >= 30);
    assert_eq!(bad, 0);
}

#[test]
fn a_save_written_here_loads_in_the_python_window_like_the_original() {
    let py = "/home/user/sgw/MON/pokerIQ/venv/bin/python";
    if !std::path::Path::new(py).exists() {
        eprintln!("SKIP: no Python venv");
        return;
    }
    let dir = std::env::temp_dir().join(format!("psave_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut files_a = vec![];
    let mut files_b = vec![];
    for (i, r) in corpus().iter().filter(|r| r["k"] == "save").enumerate().step_by(3) {
        let payload = &r["payload"];
        let mut w = window_for(r["seed"].as_u64().unwrap());
        let hands = apply(&mut w, payload).unwrap();
        let ours = build(&w, &hands, payload["saved_at"].as_str().unwrap());
        let (a, b) = (dir.join(format!("orig{i}.json")), dir.join(format!("rust{i}.json")));
        std::fs::write(&a, dumps_indent2(payload)).unwrap();
        std::fs::write(&b, dumps_indent2(&ours)).unwrap();
        files_a.push(a);
        files_b.push(b);
    }
    let run = |files: &[std::path::PathBuf]| -> Vec<Value> {
        let out = Command::new(py)
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/poker_ui/py_load_check.py"))
            .args(files)
            .env("SGW_OFF", "1")
            .env("QT_QPA_PLATFORM", "offscreen")
            .env("HOME", &dir)
            .env("XDG_CONFIG_HOME", &dir)
            .stderr(Stdio::null())
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).lines().filter(|l| l.starts_with('{')).map(|l| serde_json::from_str(l).unwrap()).collect()
    };
    let (a, b) = (run(&files_a), run(&files_b));
    eprintln!("python loads of {} saves: original vs written here: {} differ", a.len(), a.iter().zip(b.iter()).filter(|(x, y)| x != y).count());
    assert_eq!(a.len(), files_a.len());
    for (i, (x, y)) in a.iter().zip(b.iter()).enumerate() {
        if x != y {
            let k: Vec<&String> = x.as_object().unwrap().keys().filter(|k| x[k.as_str()] != y[k.as_str()]).collect();
            eprintln!("python load #{i} differs in {k:?}");
            for key in k.iter().take(2) {
                eprintln!("  {key}: {} vs {}", x[key.as_str()], y[key.as_str()]);
            }
        }
    }
    assert_eq!(a, b);
}
