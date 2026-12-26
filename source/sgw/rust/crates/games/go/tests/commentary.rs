// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod fake_llm;
use fake_llm::*;
use go::commentary::{build, error_text, render};
use go::game::Game;
use iq_llm::{Client, Config, LlmError, Queue};
use serde_json::{json, Value};

const THRESHOLDS: [f64; 6] = [12.0, 6.0, 3.0, 1.5, 0.5, 0.0];

fn analysed_game() -> Game {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/go_ui/shots/report_game.sgf")).unwrap();
    Game::from_sgf_bytes(&bytes).unwrap()
}

fn answer_for(body: &Value) -> Value {
    let ids = body["response_format"]["json_schema"]["schema"]["required"].as_array().cloned().unwrap_or_default();
    let mut o = serde_json::Map::new();
    for id in ids {
        let id = id.as_str().unwrap().to_string();
        let v = match id.as_str() {
            "turning_points" => json!(["Move 45 lost the corner."]),
            "lessons" => json!(["Protect the cutting points.", "Count before you invade."]),
            _ => json!("Review your reading of cuts."),
        };
        o.insert(id, v);
    }
    Value::Object(o)
}

#[test]
fn request_carries_the_game_the_moves_and_the_engine_facts() {
    let g = analysed_game();
    let b = build(&g, ("AlphaBlack", "LeeWhite"), Some("W+R"), &THRESHOLDS).expect("a game with moves");
    assert!(b.moves > 20 && b.analysed > 20, "moves {} analysed {}", b.moves, b.analysed);
    assert!(!b.mistakes.is_empty() && b.mistakes.len() <= 5);
    let p = b.request.prompt(&Config::default());
    for want in ["19x19", "komi 7.5", "AlphaBlack", "LeeWhite", "Result: W+R", "Move 1: Black plays", "Move 2: White plays", "points lost by this move", "GAME REPORT (computed by the engine)", "accuracy", "top move", "BIGGEST MISTAKES"] {
        assert!(p.contains(want), "prompt lacks {want:?}");
    }
    let m = &b.mistakes[0];
    let line = format!("- move {}: {} {} lost {:.1} points", m.number, if m.colour == go::sgf::Colour::B { "Black" } else { "White" }, m.coord, m.points_lost);
    assert!(p.contains(&line), "{line}");
    assert!(p.contains(&format!("Move {}: ", m.number)));
    assert!(b.mistakes.windows(2).all(|w| w[0].points_lost >= w[1].points_lost));
    let role = &b.request.system_role;
    assert!(role.contains("ONLY") && role.contains("club player"));
    for id in ["turning_points", "lessons", "practice_point"] {
        assert!(b.request.questions.iter().any(|q| q.id == id), "question {id}");
    }
    assert!(!p.to_lowercase().contains("katago"), "the engine is just 'the engine'");
}

#[test]
fn an_empty_game_builds_nothing_and_an_unanalysed_one_says_so() {
    let empty = Game::new_game(&[], 0).unwrap();
    assert!(build(&empty, ("a", "b"), None, &THRESHOLDS).is_none());
    let mut g = Game::new_game(&[], 0).unwrap();
    g.play(go::sgf::Move::new(Some((3, 3)), go::sgf::Colour::B), false).unwrap();
    let b = build(&g, ("a", "b"), None, &THRESHOLDS).unwrap();
    assert_eq!(b.analysed, 0);
    let p = b.request.prompt(&Config::default());
    assert!(p.contains("has not analysed this game") && p.contains("Result: the game is not finished"));
    assert!(render(&b, &json!({"summary": "s", "turning_points": [], "lessons": [], "practice_point": "p"})).contains("has not analysed"));
}

#[test]
fn a_long_winded_answer_is_clipped_to_whole_sentences() {
    let mut g = Game::new_game(&[], 0).unwrap();
    g.play(go::sgf::Move::new(Some((3, 3)), go::sgf::Colour::B), false).unwrap();
    let b = build(&g, ("a", "b"), None, &THRESHOLDS).unwrap();
    assert!(b.request.system_role.contains("Be brief") && b.request.system_role.contains("sente and gote"));
    let v = json!({
        "summary": "Black led early. White came back at move 120. Then many more words follow here.",
        "turning_points": ["Move 45 lost the corner. It was a big loss.", "Move 80 cut.", "Move 99 died.", "Move 150 was slow."],
        "lessons": ["Protect cutting points. Always.", "Count first.", "A third lesson."],
        "practice_point": "Solve ten life and death problems a day. Then more."
    });
    let t = render(&b, &v);
    assert!(t.starts_with("Black led early. White came back at move 120.\n"), "{t}");
    assert!(t.contains("  - Move 45 lost the corner.\n") && !t.contains("big loss") && !t.contains("Move 150"), "{t}");
    assert!(t.contains("  1. Protect cutting points.\n  2. Count first.\n") && !t.contains("third"), "{t}");
    assert!(t.contains("Practice point: Solve ten life and death problems a day.\n") && !t.contains("Then more"), "{t}");
}

#[test]
fn the_fake_server_receives_the_moves_and_facts_and_its_answer_is_rendered() {
    let f = serve(|p, body, _| {
        if p.ends_with("/models") {
            return (200, models(&["m"]));
        }
        (200, reply(&answer_for(body).to_string()))
    });
    let cfg = Config { base_url: f.base_url.clone(), timeout_secs: 5, ..Config::default() };
    let g = analysed_game();
    let b = build(&g, ("B", "W"), Some("W+R"), &THRESHOLDS).unwrap();
    let q = Queue::new(Client::new(cfg.clone()));
    let v = q.submit(b.request.clone()).wait().expect("answer");
    let log = f.log.lock().unwrap();
    let chat = log.iter().find(|(p, _)| p.ends_with("chat/completions")).expect("a chat request");
    let sent: String = chat.1["messages"].as_array().unwrap().iter().map(|m| m["content"].as_str().unwrap().to_string()).collect::<Vec<_>>().join("\n");
    assert!(sent.contains("Move 3: Black plays") && sent.contains("BIGGEST MISTAKES") && sent.contains("points lost by this move"));
    let text = render(&b, &v);
    assert!(text.contains("Turning points") && text.contains("Move 45 lost the corner.") && text.contains("Lessons") && text.contains("1. Protect") && text.contains("Practice point: Review"));
}

#[test]
fn a_dead_server_gives_a_plain_message() {
    let cfg = Config { base_url: "http://127.0.0.1:9/v1".into(), timeout_secs: 2, ..Config::default() };
    let g = analysed_game();
    let b = build(&g, ("B", "W"), None, &THRESHOLDS).unwrap();
    let e = Queue::new(Client::new(cfg.clone())).submit(b.request).wait().unwrap_err();
    let t = error_text(&e, &cfg);
    assert!(t.contains("No local language model is running") && t.contains("127.0.0.1:9"), "{t}");
    assert!(error_text(&LlmError::Timeout, &cfg).contains("did not answer in time"));
}

fn go_book() -> iq_books::Book {
    iq_books::Book::load("go", &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../data/books/go")).expect("repo data/books/go")
}
fn books_temp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("go_books_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn local_cfg() -> Config {
    Config { base_url: "http://127.0.0.1:9/v1".into(), ..Config::default() }
}
const NAMES: (&str, &str) = ("Black player", "White player");

#[test]
fn books_the_prompt_holds_framework_sections_and_culture() {
    let (g, book, cfg) = (analysed_game(), go_book(), local_cfg());
    let b = go::commentary::build_with_books(&g, NAMES, Some("W+R"), &THRESHOLDS, Some(&book), &[], &cfg).unwrap();
    let p = b.request.prompt(&cfg);
    assert!(p.contains(book.framework.trim()), "the whole framework");
    let bg = b.books.as_ref().unwrap();
    println!("sections: {:?}\nculture: {:?}\ntags: {:?}\nchars: {}", bg.sections, bg.culture_used, bg.tags_matched, bg.text.len());
    assert!(bg.cut.is_empty(), "{:?}", bg.cut);
    assert!(bg.sections.iter().any(|s| s.starts_with("12. Using engine evaluation")), "{:?}", bg.sections);
    let ref_chars: usize = iq_books::reference::parse(&book.reference).iter().filter(|s| bg.sections.contains(&s.heading)).map(|s| s.text.len() + 2).sum();
    assert!(ref_chars <= iq_books::chars_for_tokens(go::commentary::REFERENCE_CAP_TOKENS), "{ref_chars}");
    assert!((1..=2).contains(&bg.culture_used.len()), "{:?}", bg.culture_used);
    assert!(p.contains("=== CULTURE ===") && p.contains("Rules of use") && p.contains("Tie every reference to the actual situation"));
    assert!(b.request.questions.iter().find(|q| q.id == "practice_point").unwrap().text.contains("CULTURE section"));
    assert!(p.find("=== FRAMEWORK ===").unwrap() < p.find("QUESTIONS (answer only these").unwrap());
}

#[test]
fn books_culture_choice_rotates_across_calls() {
    let (g, book, cfg) = (analysed_game(), go_book(), local_cfg());
    let mut recent: Vec<String> = vec![];
    let mut all: Vec<String> = vec![];
    for _ in 0..3 {
        let b = go::commentary::build_with_books(&g, NAMES, Some("W+R"), &THRESHOLDS, Some(&book), &recent, &cfg).unwrap();
        let used = b.books.unwrap().culture_used;
        assert!(!used.is_empty());
        for n in &used {
            assert!(!all.contains(n), "{n} came again before the others: {all:?}");
        }
        all.extend(used.iter().cloned());
        iq_books::culture::push_recent(&mut recent, &used);
    }
}

#[test]
fn books_cache_answers_a_repeat_without_a_model_call() {
    let f = serve(|p, body, _| if p.ends_with("/models") { (200, models(&["m"])) } else { (200, reply(&answer_for(body).to_string())) });
    let cfg = Config { base_url: f.base_url.clone(), timeout_secs: 5, ..Config::default() };
    let (g, book, cache) = (analysed_game(), go_book(), iq_books::cache::Cache::at(books_temp("cache")));
    let client = Client::new(cfg.clone());
    let chats = || f.log.lock().unwrap().iter().filter(|(p, _)| p.ends_with("chat/completions")).count();
    let b1 = go::commentary::build_with_books(&g, NAMES, Some("W+R"), &THRESHOLDS, Some(&book), &[], &cfg).unwrap();
    let (r1, hit1) = iq_books::cache::ask_cached(Some(&cache), &b1.cache_key, || client.analyze(&b1.request));
    assert!(!hit1 && r1.is_ok());
    let b2 = go::commentary::build_with_books(&g, NAMES, Some("W+R"), &THRESHOLDS, Some(&book), &b1.books.as_ref().unwrap().culture_used, &cfg).unwrap();
    assert_eq!(b1.cache_key, b2.cache_key);
    let (r2, hit2) = iq_books::cache::ask_cached(Some(&cache), &b2.cache_key, || client.analyze(&b2.request));
    assert!(hit2);
    assert_eq!(r1.unwrap(), r2.unwrap());
    assert_eq!(chats(), 1, "no second model call");
}

#[test]
fn books_missing_data_gives_the_old_prompt() {
    let (g, cfg) = (analysed_game(), local_cfg());
    let gone = iq_books::data_dir_with("go", &|k| (k == "SGW_BOOKS_DIR").then(|| "/nonexistent/books".to_string()), None);
    assert!(iq_books::Book::load("go", &gone).is_none());
    let b = go::commentary::build_with_books(&g, NAMES, Some("W+R"), &THRESHOLDS, None, &[], &cfg).unwrap();
    let plain = build(&g, NAMES, Some("W+R"), &THRESHOLDS).unwrap();
    assert!(b.books.is_none());
    assert_eq!(b.request.prompt(&cfg), plain.request.prompt(&cfg));
    assert_eq!(b.request.questions, plain.request.questions);
}

#[test]
fn books_no_fitting_tag_gives_no_culture_text() {
    let d = books_temp("notag");
    let book = go_book();
    std::fs::write(d.join("framework.md"), &book.framework).unwrap();
    std::fs::write(d.join("reference.md"), &book.reference).unwrap();
    let rules = book.culture.split("\n## 1.").next().unwrap();
    std::fs::write(d.join("culture.md"), format!("{rules}\n## 3. People\n1. **Nobody**, an entry. tags: unrelated-tag, nothing. Tie: none.\n")).unwrap();
    let nb = iq_books::Book::load("go", &d).unwrap();
    let cfg = local_cfg();
    let b = go::commentary::build_with_books(&analysed_game(), NAMES, Some("W+R"), &THRESHOLDS, Some(&nb), &[], &cfg).unwrap();
    let p = b.request.prompt(&cfg);
    assert!(b.books.unwrap().culture_used.is_empty());
    assert!(p.contains("=== FRAMEWORK ===") && !p.contains("CULTURE") && !p.contains("Rules of use") && !p.contains("Nobody"));
}
