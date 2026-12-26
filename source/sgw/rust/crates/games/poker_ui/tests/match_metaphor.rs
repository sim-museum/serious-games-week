// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;

use iq_llm::Config;
use poker_ui::App;
use serde_json::{json, Value};
use std::path::PathBuf;

fn home() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_metaphor_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
        std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("POKER_NO_OPEN", "1");
        std::env::set_var("POKERIQ_SEED", "5");
    }
    dir
}

fn play(a: &mut App, hands: usize) {
    for _ in 0..hands {
        a.new_hand();
        for _ in 0..2000 {
            if !a.in_hand {
                break;
            }
            if a.confirm.is_some() {
                a.confirm = None;
            }
            if a.hero_turn() {
                if a.snap.to_call(poker_ui::session::HERO) > 20 {
                    a.fold();
                } else {
                    a.primary();
                }
            } else if a.bot_turn() {
                a.bot_go();
            }
        }
        assert!(!a.in_hand, "a hand did not end");
    }
}

fn pdf_text(path: &std::path::Path) -> String {
    let bytes = std::fs::read(path).unwrap();
    let s = iq_report::check::check(&bytes).expect("a valid PDF");
    (0..s.pages).map(|p| s.page_text(p)).collect()
}

fn newest_pdf(dir: &std::path::Path) -> PathBuf {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "pdf")).collect();
    v.sort_by_key(|p| std::fs::metadata(p).unwrap().modified().unwrap());
    v.pop().unwrap()
}

#[test]
fn the_pdf_opens_with_the_checked_sentences_of_the_model() {
    let dir = home();
    i_slint_backend_testing::init_no_event_loop();
    let f = serve(|p, body, _| {
        if p.ends_with("/models") {
            return (200, models(&["m"]));
        }
        let ids = body["response_format"]["json_schema"]["schema"]["required"].as_array().cloned().unwrap_or_default();
        let prompt = body["messages"].to_string();
        let names: Vec<String> = ids
            .iter()
            .filter_map(|id| {
                let id = id.as_str()?;
                let k = prompt.find(&format!("[id: {id}] One sentence about "))? + format!("[id: {id}] One sentence about ").len();
                Some(prompt[k..].split(" (event").next()?.to_string())
            })
            .collect();
        let mut o = serde_json::Map::new();
        for (i, id) in ids.iter().enumerate() {
            let n = names.get(i).cloned().unwrap_or_default();
            let other = names.get((i + 1) % names.len().max(1)).cloned().unwrap_or_default();
            let s = match i {
                0 => format!("{n} is a careful turtle who only comes out of the shell with a good hand."),
                1 => format!("{n} won 300 chips like a bulldozer."),
                2 => format!("{n} copies {other} at every turn."),
                3 => format!("{n} is a clown who throws chips away."),
                _ => format!("{n} is a storm. Then it rains."),
            };
            o.insert(id.as_str().unwrap().to_string(), json!(s));
        }
        (200, reply(&Value::Object(o).to_string()))
    });
    let mut a = App::new(7);
    a.think_ms = 0;
    a.llm.config = Some(Config { base_url: f.base_url.clone(), timeout_secs: 5, ..Config::default() });
    play(&mut a, 3);
    assert!(a.save_match_pdf(), "{}", a.message);
    let pdfdir = dir.join("player").join("Poker");
    let text = pdf_text(&newest_pdf(&pdfdir));
    let stats = poker::match_report::match_stats(&a.match_pdf.rec.hands);
    let first = &stats[0].name;
    assert!(text.contains("The players in one sentence"), "no section");
    assert!(text.contains(&format!("{first} is a careful turtle")), "the good sentence is missing");
    for bad in ["won 300 chips", "copies", "is a clown", "is a storm"] {
        assert!(!text.contains(bad), "a failing sentence was printed: {bad}");
    }
    assert!(text.find("The players in one sentence").unwrap() < text.find("Statistics for the whole match").unwrap());
    let log = f.log.lock().unwrap();
    let asked: Vec<String> = log.iter().filter(|(p, _)| p.ends_with("chat/completions")).map(|(_, b)| b["messages"].to_string()).collect();
    assert!(!asked.is_empty());
    for q in &asked {
        assert!(q.contains("plays a hand before the flop (VPIP)"), "{q}");
        for h in &a.match_pdf.rec.hands {
            for s in &h.seats {
                for c in &s.cards {
                    let c = c.to_string();
                    let named = q.match_indices(c.as_str()).any(|(i, _)| {
                        let b = q.as_bytes();
                        (i == 0 || !b[i - 1].is_ascii_alphanumeric()) && (i + c.len() >= b.len() || !b[i + c.len()].is_ascii_alphanumeric())
                    });
                    assert!(!named, "the card {c} is in the request");
                }
            }
        }
    }
    drop(log);

    let mut b = App::new(8);
    b.think_ms = 0;
    play(&mut b, 2);
    let calls_before = f.log.lock().unwrap().len();
    assert!(b.save_match_pdf(), "{}", b.message);
    let text = pdf_text(&newest_pdf(&pdfdir));
    assert!(!text.contains("The players in one sentence"));
    assert_eq!(f.log.lock().unwrap().len(), calls_before, "a model was asked with none in use");
}
