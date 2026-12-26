// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod llm_fake;
use iq_books::Book;
use iq_llm::Config;
use kramnik::coach_notes::*;
use kramnik::summary::*;
use llm_fake::{reply, serve};
use serde_json::json;
use std::path::PathBuf;

fn ps(eval: i32, best: Option<&str>, pv: &[&str]) -> PosSearch {
    PosSearch { eval, best: best.map(String::from), pv: pv.iter().map(|s| s.to_string()).collect() }
}

fn facts() -> Facts {
    let moves: Vec<String> = "e2e4 e7e5 d1h5 b8c6 h5e5 g8e7".split(' ').map(String::from).collect();
    let searches = vec![
        ps(30, Some("e2e4"), &["e2e4", "e7e5"]),
        ps(25, Some("e7e5"), &["e7e5"]),
        ps(30, Some("g1f3"), &["g1f3", "b8c6", "f1c4"]),
        ps(-20, Some("b8c6"), &["b8c6"]),
        ps(40, Some("g1f3"), &["g1f3", "g8f6"]),
        ps(-500, Some("c6e5"), &["c6e5"]),
        ps(300, Some("c6e5"), &["c6e5"]),
    ];
    let meta = Meta { white: "Ann".into(), black: "Ben".into(), result: "1-0".into(), site: "test".into(), date: "2026.12.01".into() };
    build_facts(&meta, &moves, &searches, &[], 1234).unwrap()
}
fn ctx() -> Context {
    Context { human_side: Some("white".into()), white_rating: Some(1200), black_rating: Some(1500) }
}
fn chess_book() -> Book {
    Book::load(BOOK_TOPIC, &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../data/books/chess")).expect("repo data/books/chess")
}
fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("kramnik_books_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn cfg() -> Config {
    Config { base_url: "http://127.0.0.1:9/v1".into(), ..Config::default() }
}

#[test]
fn the_prompt_holds_the_framework_the_fitting_sections_and_culture() {
    let (f, book, cfg) = (facts(), chess_book(), cfg());
    let b = build_with_books(&f, &ctx(), Some(&book), &[], &cfg);
    let p = b.request.prompt(&cfg);
    assert!(p.contains(book.framework.trim()), "the whole framework");
    let bg = b.books.as_ref().unwrap();
    println!("sections: {:?}\nculture: {:?}\ntags matched: {:?}\nbackground chars: {}\nhead:\n{}", bg.sections, bg.culture_used, bg.tags_matched, bg.text.len(), &bg.text[..bg.text.find("## 2.").unwrap_or(600)]);
    assert!(bg.cut.is_empty(), "{:?}", bg.cut);
    for s in ["E. Tactics and blunder-check", "L. Opening errors at club level", "A. Reading engine numbers"] {
        assert!(bg.sections.iter().any(|x| x == s), "{s}: {:?}", bg.sections);
    }
    let ref_chars: usize = iq_books::reference::parse(&book.reference).iter().filter(|s| bg.sections.contains(&s.heading)).map(|s| s.text.len() + 2).sum();
    assert!(ref_chars <= iq_books::chars_for_tokens(REFERENCE_CAP_TOKENS), "{ref_chars}");
    assert!(!bg.sections.iter().any(|x| x.contains("Self-capture")), "no self-capture in this game");
    assert!((1..=2).contains(&bg.culture_used.len()), "{:?}", bg.culture_used);
    assert!(p.contains("=== CULTURE ===") && p.contains("Rules of use") && p.contains("Tie every reference to the actual situation"));
    let entries = iq_books::culture::parse(&book.culture);
    for n in &bg.culture_used {
        let e = entries.iter().find(|e| &e.name == n).unwrap();
        assert!(p.contains(&e.text), "{n}");
    }
    assert!(bg.tags_matched.iter().any(|t| ["calculation", "accuracy", "opening"].contains(&t.as_str())), "{:?}", bg.tags_matched);
    let (i_fw, i_q) = (p.find("=== FRAMEWORK ===").unwrap(), p.find("QUESTIONS (answer only these").unwrap());
    assert!(p.find("EVENTS (numbered").unwrap() < i_fw && i_fw < i_q);
    assert!(b.request.questions[1].text.contains("If an entry of the CULTURE section truly fits"));
    assert!(!b.request.questions[0].text.contains("CULTURE"), "the notes stay without culture");
}

#[test]
fn culture_choice_rotates_across_calls() {
    let (f, book, cfg) = (facts(), chess_book(), cfg());
    let mut recent: Vec<String> = vec![];
    let mut all: Vec<String> = vec![];
    for _ in 0..3 {
        let b = build_with_books(&f, &ctx(), Some(&book), &recent, &cfg);
        let used = b.books.unwrap().culture_used;
        assert!(!used.is_empty());
        for n in &used {
            assert!(!all.contains(n), "{n} came again before the others: {all:?}");
        }
        all.extend(used.iter().cloned());
        iq_books::culture::push_recent(&mut recent, &used);
    }
    let b = build_with_books(&f, &ctx(), Some(&book), &[], &cfg);
    note_used(&b);
    let r = iq_books::culture::recent(BOOK_TOPIC);
    assert!(b.books.unwrap().culture_used.iter().all(|n| r.contains(n)), "{r:?}");
}

#[test]
fn the_cache_answers_a_repeat_without_a_model_call() {
    let answer = json!({"notes": [{"ply": 5, "text": "The queen took a pawn and was left hanging, the knight could take her.", "ref": "hanging_pieces"}], "summary": {"text": "Check every capture before you move.", "refs": []}});
    let a2 = answer.clone();
    let fake = serve(move |path, _b, _i| if path.ends_with("models") { (200, llm_fake::models(&["fake"])) } else { (200, reply(&a2.to_string())) });
    let cfg = Config { base_url: fake.base_url.clone(), ..Config::default() };
    let cache = iq_books::cache::Cache::at(temp("cache"));
    let (f, book) = (facts(), chess_book());
    let chats = || fake.log.lock().unwrap().iter().filter(|(p, _)| p.ends_with("chat/completions")).count();
    let b1 = build_with_books(&f, &ctx(), Some(&book), &[], &cfg);
    let (o1, hit1) = ask_cached(&cfg, &b1, Some(&cache));
    assert!(!hit1 && o1.error.is_none(), "{:?}", o1.error);
    assert_eq!(chats(), 1);
    let b2 = build_with_books(&f, &ctx(), Some(&book), &b1.books.as_ref().unwrap().culture_used, &cfg);
    assert_eq!(b1.cache_key, b2.cache_key);
    let (o2, hit2) = ask_cached(&cfg, &b2, Some(&cache));
    assert!(hit2);
    assert_eq!(chats(), 1, "no second model call");
    assert_eq!(o1.notes, o2.notes);
    let b3 = build_with_books(&f, &ctx(), None, &[], &cfg);
    assert_ne!(b3.cache_key, b1.cache_key);
    let (_, hit3) = ask_cached(&cfg, &b3, Some(&cache));
    assert!(!hit3);
    assert_eq!(chats(), 2);
}

#[test]
fn no_book_data_gives_the_old_prompt_and_still_works() {
    let (f, cfg) = (facts(), cfg());
    let gone = iq_books::data_dir_with(BOOK_TOPIC, &|k| (k == "SGW_BOOKS_DIR").then(|| "/nonexistent/books".to_string()), None);
    let book = Book::load(BOOK_TOPIC, &gone);
    assert!(book.is_none());
    let b = build_with_books(&f, &ctx(), book.as_ref(), &[], &cfg);
    let plain = build_request(&f, &ctx());
    assert!(b.books.is_none());
    assert_eq!(b.request.prompt(&cfg), plain.request.prompt(&cfg));
    assert_eq!(b.request.questions, plain.request.questions);
    assert!(!b.request.prompt(&cfg).contains("FRAMEWORK"));
    let fake = serve(|path, _b, _i| {
        if path.ends_with("models") {
            (200, llm_fake::models(&["fake"]))
        } else {
            (200, reply(&json!({"notes": [], "summary": {"text": "Keep your pieces protected.", "refs": []}}).to_string()))
        }
    });
    let cfg = Config { base_url: fake.base_url.clone(), ..Config::default() };
    let b = build_with_books(&f, &ctx(), None, &[], &cfg);
    let (o, _) = ask_cached(&cfg, &b, None);
    assert!(o.error.is_none() && o.notes.unwrap().summary.is_some());
}

#[test]
fn no_fitting_tag_means_no_culture_text() {
    let d = temp("notag");
    let book = chess_book();
    std::fs::write(d.join("framework.md"), &book.framework).unwrap();
    std::fs::write(d.join("reference.md"), &book.reference).unwrap();
    let rules = book.culture.split("\n## 1.").next().unwrap();
    std::fs::write(d.join("culture.md"), format!("{rules}\n## 3. People\n1. **Nobody** -- an entry. `tags: unrelated-tag, nothing`. Tie: none.\n")).unwrap();
    let nb = Book::load(BOOK_TOPIC, &d).unwrap();
    let cfg = cfg();
    let b = build_with_books(&facts(), &ctx(), Some(&nb), &[], &cfg);
    let p = b.request.prompt(&cfg);
    let bg = b.books.unwrap();
    assert!(bg.culture_used.is_empty() && bg.tags_matched.is_empty());
    assert!(p.contains("=== FRAMEWORK ===") && !p.contains("CULTURE") && !p.contains("Rules of use") && !p.contains("Nobody"));
    assert!(b.request.questions[1].text.contains("Never name or quote a book"), "the summary keeps the no-names rule");
}
