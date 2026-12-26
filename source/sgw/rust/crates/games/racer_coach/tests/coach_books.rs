// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_books::Book;
use iq_llm::Config;
use racer_coach::analysis::{analyse, Session};
use racer_coach::coach::*;
use serde_json::json;
use std::path::{Path, PathBuf};

mod common;
use common::session;

fn books_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../data/books")
}
fn racing_book() -> Book {
    Book::load(BOOK_TOPIC, &books_root().join(BOOK_TOPIC)).expect("repo data/books/racing")
}
fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("racer_coach_books_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
fn cfg() -> Config {
    Config { base_url: "http://127.0.0.1:9/v1".into(), ..Config::default() }
}
fn sess() -> Session {
    analyse(&session(&[(40.0, false), (0.0, false), (80.0, false), (0.0, true)]))
}
fn built(s: &Session, book: Option<&Book>, recent: &[String]) -> Built {
    let v = verdicts(s);
    build_with_books(s, &v, transcript(&racer_coach::ld::Meta::default(), s, &v), book, recent, &cfg())
}

#[test]
fn the_topic_folder_is_found_by_env_and_beside_the_binary() {
    let root = books_root().canonicalize().unwrap();
    let env = |k: &str| (k == iq_books::DIR_ENV).then(|| root.display().to_string());
    let d = iq_books::data_dir_with(BOOK_TOPIC, &env, None);
    assert_eq!(d, root.join("racing"));
    let b = Book::load(BOOK_TOPIC, &d).expect("the racing book");
    assert!(b.framework.contains("Racing analysis framework") && !b.reference.is_empty());
    let exe = temp("exe");
    for sub in ["bin/data/books/racing", "share/sgw/books/racing"] {
        let _ = std::fs::remove_dir_all(exe.join("bin/data"));
        let _ = std::fs::remove_dir_all(exe.join("share"));
        std::fs::create_dir_all(exe.join(sub)).unwrap();
        std::fs::write(exe.join(sub).join("framework.md"), "# F\n\n## 1. One\ntext\n").unwrap();
        let found = iq_books::data_dir_with(BOOK_TOPIC, &|_| None, Some(&exe.join("bin")));
        assert!(found.join("framework.md").is_file(), "{sub}: {}", found.display());
        assert!(Book::load(BOOK_TOPIC, &found).is_some());
    }
    assert!(Book::load(BOOK_TOPIC, Path::new("/nonexistent/books/racing")).is_none());
}

#[test]
fn the_racing_culture_file_parses_with_its_rules() {
    let b = racing_book();
    let entries = iq_books::culture::parse(&b.culture);
    println!("racing culture entries: {}", entries.len());
    assert!(entries.len() >= 80, "{}", entries.len());
    assert!(entries.iter().all(|e| !e.tags.is_empty() && !e.name.is_empty()));
    assert!(iq_books::culture::rules_of_use(&b.culture).contains("At most two references"));
}

#[test]
fn no_book_data_gives_the_old_request_byte_for_byte() {
    let s = sess();
    let v = verdicts(&s);
    let t = transcript(&racer_coach::ld::Meta::default(), &s, &v);
    let old = request(&s, &v, t.clone());
    let gone = iq_books::data_dir_with(BOOK_TOPIC, &|k| (k == iq_books::DIR_ENV).then(|| "/nonexistent/books".to_string()), None);
    let book = Book::load(BOOK_TOPIC, &gone);
    assert!(book.is_none());
    let b = build_with_books(&s, &v, t, book.as_ref(), &[], &cfg());
    assert!(b.books.is_none());
    assert_eq!(b.request, old);
    assert_eq!(b.request.prompt(&cfg()), old.prompt(&cfg()));
    assert!(!b.request.prompt(&cfg()).contains("FRAMEWORK"));
}

#[test]
fn framework_and_the_fitting_reference_within_the_cap() {
    let (s, book, cfg) = (sess(), racing_book(), cfg());
    let b = built(&s, Some(&book), &[]);
    let p = b.request.prompt(&cfg);
    let bg = b.books.as_ref().unwrap();
    println!("sections: {:?}\nculture: {:?}\ntags matched: {:?}\nbackground chars: {}, prompt chars: {}", bg.sections, bg.culture_used, bg.tags_matched, bg.text.len(), p.len());
    assert!(p.contains(book.framework.trim()), "the whole framework");
    assert!(bg.cut.is_empty(), "{:?}", bg.cut);
    for h in ["3. The corner: phases, lines and what each phase decides", "4. Braking in detail", "9. Consistency, learning and practice"] {
        assert!(bg.sections.iter().any(|x| x == h), "{h}: {:?}", bg.sections);
    }
    assert!(!bg.sections.iter().any(|x| x.contains("Slip angle")), "no off-track moment, no spin in this session");
    let ref_chars: usize = iq_books::reference::parse(&book.reference).iter().filter(|x| bg.sections.contains(&x.heading)).map(|x| x.text.len() + 2).sum();
    assert!(ref_chars <= iq_books::chars_for_tokens(REFERENCE_CAP_TOKENS), "{ref_chars}");
    assert!(bg.text.len() <= iq_books::max_background_chars(&cfg));
    let (i_ev, i_fw, i_q) = (p.find("Corner 1").unwrap(), p.find("=== FRAMEWORK ===").unwrap(), p.find("QUESTIONS (answer only these").unwrap());
    assert!(i_ev < i_fw && i_fw < i_q);
    assert!(p.contains("Computed: corner 1 loses the most time"));
}

#[test]
fn culture_with_its_rules_and_rotation() {
    let (s, book, cfg) = (sess(), racing_book(), cfg());
    let b = built(&s, Some(&book), &[]);
    let p = b.request.prompt(&cfg);
    let bg = b.books.as_ref().unwrap();
    assert!((1..=2).contains(&bg.culture_used.len()), "{:?}", bg.culture_used);
    assert!(p.contains("=== CULTURE ===") && p.contains("Rules of use") && p.contains("Tie every reference to the facts of this race"));
    let entries = iq_books::culture::parse(&book.culture);
    for n in &bg.culture_used {
        assert!(p.contains(&entries.iter().find(|e| &e.name == n).unwrap().text), "{n}");
    }
    assert!(bg.tags_matched.iter().any(|t| ["braking", "line", "apex", "technique", "consistency", "precision"].contains(&t.as_str())), "{:?}", bg.tags_matched);
    let summary = b.request.questions.iter().find(|q| q.id == "summary").unwrap();
    assert!(summary.text.contains("If an entry of the CULTURE section truly fits this session"));
    let mut recent: Vec<String> = vec![];
    let mut all: Vec<String> = vec![];
    for _ in 0..3 {
        let used = built(&s, Some(&book), &recent).books.unwrap().culture_used;
        assert!(!used.is_empty());
        for n in &used {
            assert!(!all.contains(n), "{n} came again before the others: {all:?}");
        }
        all.extend(used.iter().cloned());
        iq_books::culture::push_recent(&mut recent, &used);
    }
}

#[test]
fn no_fitting_tag_means_no_culture_text() {
    let d = temp("notag");
    let book = racing_book();
    std::fs::write(d.join("framework.md"), &book.framework).unwrap();
    std::fs::write(d.join("reference.md"), &book.reference).unwrap();
    let rules = book.culture.split("\n## 1.").next().unwrap();
    std::fs::write(d.join("culture.md"), format!("{rules}\n## 3. People\n1. **Nobody** -- an entry. Tags: unrelated-tag, nothing. Tie: none.\n")).unwrap();
    let nb = Book::load(BOOK_TOPIC, &d).unwrap();
    let cfg = cfg();
    let b = built(&sess(), Some(&nb), &[]);
    let p = b.request.prompt(&cfg);
    let bg = b.books.unwrap();
    assert!(bg.culture_used.is_empty() && bg.tags_matched.is_empty());
    assert!(p.contains("=== FRAMEWORK ===") && !p.contains("CULTURE") && !p.contains("Rules of use") && !p.contains("Nobody"));
    assert!(!b.request.questions.iter().any(|q| q.text.contains("CULTURE")));
}

#[test]
fn a_cache_hit_asks_no_model() {
    let (s, book) = (sess(), racing_book());
    let cache = iq_books::cache::Cache::at(temp("cache"));
    let answer = json!({"summary": "Lap 2 was the best.", "focus_corner": {"corner": 1, "reason": "lifts earlier"}, "advice": "Brake at 470 m.", "consistency": {"rating": "consistent", "why": "close laps"}});
    let calls = std::cell::Cell::new(0);
    let stub = |_: &iq_llm::AnalysisRequest| -> Result<serde_json::Value, String> { calls.set(calls.get() + 1); Ok(answer.clone()) };
    let b1 = built(&s, Some(&book), &[]);
    let (a1, hit1) = ask_cached(&b1, Some(&cache), stub);
    assert!(!hit1 && a1.is_ok());
    assert_eq!(calls.get(), 1);
    let b2 = built(&s, Some(&book), &b1.books.as_ref().unwrap().culture_used);
    assert_eq!(b1.cache_key, b2.cache_key);
    let (a2, hit2) = ask_cached(&b2, Some(&cache), stub);
    assert!(hit2);
    assert_eq!(calls.get(), 1, "no second model call");
    assert_eq!(a1.unwrap(), a2.unwrap());
    let b3 = built(&s, None, &[]);
    assert_ne!(b3.cache_key, b1.cache_key);
    let (_, hit3) = ask_cached(&b3, Some(&cache), stub);
    assert!(!hit3);
    assert_eq!(calls.get(), 2);
    let fail = |_: &iq_llm::AnalysisRequest| -> Result<serde_json::Value, String> { calls.set(calls.get() + 1); Err("down".into()) };
    let d2 = iq_books::cache::Cache::at(temp("cache_fail"));
    assert!(ask_cached(&b1, Some(&d2), fail).0.is_err());
    assert!(ask_cached(&b1, Some(&d2), fail).0.is_err());
    assert_eq!(calls.get(), 4);
}

#[test]
fn the_check_flags_answers_against_the_computed_facts() {
    let s = sess();
    let v = verdicts(&s);
    let sp = clean_spread(&s).unwrap();
    let band = consistency_band(sp);
    let good = json!({"focus_corner": {"corner": 1, "reason": "x"}, "consistency": {"rating": band, "why": "y"}});
    assert!(check(&good, &s, &v).is_empty(), "{:?} (spread {sp})", check(&good, &s, &v));
    let wrong = if sp > 1.0 { "very consistent" } else { "inconsistent" };
    let bad = json!({"focus_corner": {"corner": 2, "reason": "x"}, "consistency": {"rating": wrong, "why": "y"}});
    let notes = check(&bad, &s, &v);
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert!(notes[0].contains("corner 1") && notes[1].contains(wrong));
    assert_eq!((consistency_band(0.3), consistency_band(1.0), consistency_band(2.0)), ("very consistent", "consistent", "inconsistent"));
    assert!(rating_fits("consistent", 0.1) && rating_fits("inconsistent", 1.3) && !rating_fits("very consistent", 1.0));
}
