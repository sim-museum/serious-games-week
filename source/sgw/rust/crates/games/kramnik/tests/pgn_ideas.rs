// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod pgn_fixture;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use iq_llm::{Backend, Config, Request};
use kramnik::pgn_ideas::{self, Describer, Ideas};
use kramnik::summary::{annotated_pgn, annotated_pgn_with, fmt_eval};
use serde_json::{json, Value};

struct Stub {
    calls: AtomicUsize,
    prompts: Mutex<Vec<String>>,
    fail_on: Vec<usize>,
    answer: Option<String>,
}

impl Stub {
    fn new() -> Stub {
        Stub { calls: AtomicUsize::new(0), prompts: Mutex::new(vec![]), fail_on: vec![], answer: None }
    }
}

impl Describer for Stub {
    fn ask(&self, req: &Request) -> Result<Value, String> {
        let n = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
        self.prompts.lock().unwrap().push(format!("{}\n{}", req.system.clone().unwrap_or_default(), req.prompt));
        if self.fail_on.contains(&n) {
            return Err("The online model did not answer in time.".into());
        }
        if let Some(a) = &self.answer {
            return Ok(json!({ "idea": a }));
        }
        let line = req.prompt.split("The engine's line from the same position: ").nth(1).unwrap_or("");
        let first = line.split_whitespace().nth(1).unwrap_or("").trim_end_matches(['+', '#']);
        Ok(json!({ "idea": format!("The line starts with {first} to bring a piece to an active square, keeping the king safe and the pawns together.") }))
    }
    fn model_id(&self) -> String {
        "stub".into()
    }
    fn writer(&self) -> String {
        "stub model".into()
    }
}

fn never() -> bool {
    false
}

fn book() -> Option<iq_books::Book> {
    iq_books::Book::load("chess", &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../data/books/chess"))
}

fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("kramnik_pgn_ideas_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}

#[test]
fn key_moments_are_the_largest_losses_with_a_line() {
    let f = pgn_fixture::po_game();
    let k = pgn_ideas::key_moments(&f, 8);
    assert_eq!(k.len(), 8);
    assert!(k.windows(2).all(|w| w[0] < w[1]), "game order: {k:?}");
    let mut losses: Vec<i32> = f.moves.iter().filter(|m| m.recommended.is_some()).map(|m| m.loss).collect();
    losses.sort_unstable_by(|a, b| b.cmp(a));
    let least = losses[7];
    for p in &k {
        let m = &f.moves[p - 1];
        assert!(m.recommended.is_some() && m.loss >= least, "{p}: {}", m.loss);
    }
    assert_eq!(pgn_ideas::key_moments(&f, 3).len(), 3);
    assert!(pgn_ideas::key_moments(&f, 0).is_empty());
}

#[test]
fn the_request_holds_the_position_the_move_the_line_and_the_rules() {
    let f = pgn_fixture::po_game();
    let b = book();
    assert!(b.is_some(), "the chess book is in rust/data/books/chess");
    let m = pgn_ideas::moment(&f, 6, b.as_ref()).unwrap();
    let p = &m.request.prompt;
    assert!(p.contains(&format!("Position before the move (FEN): {}", f.moves[5].fen_before)), "{p}");
    assert!(p.contains("Move played in the game: 3... a6"), "{p}");
    assert!(p.contains("The engine's score went from -0.30 to +0.28"), "{p}");
    assert!(p.contains("The engine's line from the same position: 3... Nd4 4. Nxd4 exd4 5. Bd3 Qe7 6. c3 (engine score -0.30)"), "{p}");
    assert!(p.contains("Facts of the engine's line"), "{p}");
    assert!(p.contains("BACKGROUND FROM CHESS BOOKS"), "the book sections that fit");
    assert!(p.contains("Opening errors at club level"), "an opening moment gets the opening section");
    assert!(!p.contains("=== CULTURE ==="), "no culture entries: this text names no people");
    let sys = m.request.system.as_deref().unwrap();
    assert!(sys.contains("You only describe the engine's line: you never choose, suggest or compare moves"));
    assert!(sys.contains("do not name any person or book"));
    let k = f.moves.iter().position(|x| x.san == "Bxf4" && x.side == "black").unwrap() + 1;
    let m = pgn_ideas::moment(&f, k, b.as_ref()).unwrap();
    assert!(m.request.prompt.contains("Self-capture variant: what is known"), "{}", m.request.prompt);
    assert!(m.request.prompt.contains("a self-capture"), "the line's facts name the self-capture");
    assert_ne!(pgn_ideas::cache_key(&m, b.as_ref(), "stub"), pgn_ideas::cache_key(&m, None, "stub"));
}

#[test]
fn stub_explanations_go_into_the_variations_and_the_prose_is_gone() {
    let f = pgn_fixture::po_game();
    let stub = Stub::new();
    let mut seen = vec![];
    let out = pgn_ideas::explain(&f, &stub, book().as_ref(), None, 8, &never, &mut |d, n, _| seen.push((d, n)));
    assert_eq!((out.total, out.asked, out.failed, out.ideas.len()), (8, 8, 0, 8), "{out:?}");
    assert_eq!(seen.last(), Some(&(8, 8)));
    let pgn = annotated_pgn_with(&f, &out.ideas);
    let flat = pgn.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(pgn.contains("[Annotator \"Kramnik Chess analysis engine; explanations of the engine's lines written by the stub model\"]"), "{pgn}");
    assert!(flat.contains("21. Bf4?? { [%eval -3.88] } (21. Rd2 { The line starts with Rd2 to bring a piece to an active square, keeping the king safe and the pawns together. } 21... c5 22. Rg1 b4 23. axb4 cxb4 { [%eval -0.23] })"), "{flat}");
    assert!(flat.contains("4... Nge7? { [%eval +0.52] } (4... h5 5. d3 d6 6. h3 Nf6 7. Ke2 { [%eval -0.66] })"), "{flat}");
    for gone in ["Inaccuracy, it lost", "Mistake, it lost", "Blunder, it lost", "Better was", " to +0.28."] {
        assert!(!flat.contains(gone), "{gone}");
    }
    assert!(flat.contains("3... a6?! { [%eval +0.28] } (3... Nd4"), "{flat}");
    assert!(!flat.contains("M4134"), "a won ending is no mate");
    assert!(flat.contains("{ Engine line, as text because it holds a self-capture (legal only in Kramnik Chess), score -3.88: 21... Bxh5+ 22. Kxe4 Re8+ 23. Kxf5 Bxf4 24. Kxf4. The line starts with Bxh5"), "{flat}");
    for p in stub.prompts.lock().unwrap().iter() {
        assert!(p.contains("FEN") && p.contains("Move played in the game") && p.contains("You only describe the engine's line"));
    }
}

#[test]
fn answers_that_break_the_rules_are_dropped() {
    let f = pgn_fixture::po_game();
    for bad in ["Black should play h5 instead.", "The line keeps a small advantage of +0.3 for Black.", "The knight goes to e2 and then to b4 later."] {
        let stub = Stub { answer: Some(bad.into()), ..Stub::new() };
        let out = pgn_ideas::explain(&f, &stub, None, None, 2, &never, &mut |_, _, _| {});
        assert!(out.ideas.is_empty(), "{bad}: {:?}", out.ideas);
        assert_eq!(out.failed, 2);
        assert_eq!(out.ideas.writer, None, "no writer without text");
    }
}

#[test]
fn the_cache_means_no_second_call() {
    let f = pgn_fixture::po_game();
    let cache = iq_books::cache::Cache::at(scratch("cache"));
    let a = Stub::new();
    let one = pgn_ideas::explain(&f, &a, book().as_ref(), Some(&cache), 8, &never, &mut |_, _, _| {});
    assert_eq!((one.asked, one.from_cache), (8, 0));
    let b = Stub::new();
    let two = pgn_ideas::explain(&f, &b, book().as_ref(), Some(&cache), 8, &never, &mut |_, _, _| {});
    assert_eq!((two.asked, two.from_cache), (0, 8), "a re-save asks nothing");
    assert_eq!(b.calls.load(Ordering::SeqCst), 0);
    assert_eq!(one.ideas, two.ideas);
    let _ = std::fs::remove_dir_all(&cache.dir);
}

#[test]
fn a_failed_moment_has_no_text_and_the_others_do() {
    let f = pgn_fixture::po_game();
    let stub = Stub { fail_on: vec![2], ..Stub::new() };
    let out = pgn_ideas::explain(&f, &stub, None, None, 8, &never, &mut |_, _, _| {});
    assert_eq!((out.ideas.len(), out.failed, out.asked), (7, 1, 8));
    let k = pgn_ideas::key_moments(&f, 8);
    assert!(out.ideas.get(k[1]).is_none() && out.ideas.get(k[0]).is_some());
    assert!(annotated_pgn_with(&f, &out.ideas).trim_end().ends_with("1/2-1/2"));
}

#[test]
fn cancel_stops_before_the_next_moment() {
    let f = pgn_fixture::po_game();
    let stub = Stub::new();
    let done = AtomicUsize::new(0);
    let cancel = || done.load(Ordering::SeqCst) >= 2;
    let out = pgn_ideas::explain(&f, &stub, None, None, 8, &cancel, &mut |d, _, _| done.store(d, Ordering::SeqCst));
    assert!(out.cancelled);
    assert_eq!((out.ideas.len(), out.asked), (2, 2));
}

#[test]
fn only_the_online_setting_is_ever_asked() {
    let cfg = |b: Backend| Config { key_dir: None, key_env: None, ..Config::default() }.with_backend(b);
    assert!(pgn_ideas::describer_for(&cfg(Backend::Local)).is_none(), "the local model is never called (PO 12-10)");
    assert!(pgn_ideas::describer_for(&cfg(Backend::None)).is_none(), "none: no text");
    let d = pgn_ideas::describer_for(&cfg(Backend::Online)).expect("online");
    assert_eq!(d.writer(), "online model");
    assert!(d.model_id().starts_with("online:"));
    assert_eq!(pgn_ideas::timeout().as_secs(), pgn_ideas::DEFAULT_TIMEOUT_SECS);
}

#[test]
fn without_a_model_the_pgn_keeps_the_lines_and_the_tags() {
    let f = pgn_fixture::po_game();
    let plain = annotated_pgn(&f);
    assert_eq!(plain, annotated_pgn_with(&f, &Ideas::default()));
    let flat = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("3... a6?! { [%eval +0.28] } (3... Nd4 4. Nxd4 exd4 5. Bd3 Qe7 6. c3 { [%eval -0.30] })"), "{flat}");
    assert!(!flat.contains("it lost") && !flat.contains("Better was"));
    assert!(!plain.contains("explanations of the engine's lines"));
}

#[test]
fn a_won_ending_is_no_mate() {
    assert_eq!(fmt_eval(5866), "+58.66");
    assert_eq!(fmt_eval(-5866), "-58.66");
    assert_eq!(fmt_eval(9993), "+M7");
    assert_eq!(fmt_eval(-9996), "-M4");
}

#[test]
fn the_po_answers_of_12_14_are_kept() {
    let f = pgn_fixture::po_game_1214();
    let key = pgn_ideas::key_moments(&f, pgn_ideas::DEFAULT_MAX);
    let v: Value = serde_json::from_str(&std::fs::read_to_string(pgn_fixture::corpus("po_game_1214_ideas.json")).unwrap()).unwrap();
    let answers = v["answers"].as_array().unwrap();
    let plies: Vec<usize> = answers.iter().map(|a| a["ply"].as_u64().unwrap() as usize).collect();
    assert_eq!(key, plies, "the eight key moments are the ones answered");
    let mut kept = 0;
    for a in answers {
        let ply = a["ply"].as_u64().unwrap() as usize;
        let m = pgn_ideas::moment(&f, ply, None).unwrap();
        let text = a["idea"].as_str().unwrap();
        let r = iq_llm::purpose::check_report(text, &m.brief, &kramnik::line_purpose::looks_like_move);
        println!("ply {ply} ({} chars): {r:?}\n  line {:?}", text.len(), m.line.texts);
        if let Ok(t) = &r {
            kept += 1;
            assert!(t.chars().count() <= iq_llm::purpose::MAX_CHARS && !t.contains("...") && !t.chars().next().unwrap().is_ascii_digit(), "{t}");
            assert_eq!(pgn_ideas::accept(&json!({ "idea": text }), &m).as_deref(), Some(t.as_str()));
        }
    }
    println!("kept {kept} of {}", answers.len());
    assert!(kept >= 7, "kept {kept} of {}", answers.len());
}

#[test]
fn the_status_line_tells_the_truth_and_the_prompt_asks_for_brevity() {
    use pgn_ideas::done_text;
    assert_eq!(done_text(0, 8, 8, 0, "in x"), "No explanations were added: the language model did not answer (8 of 8 engine lines). Saved in x");
    let t = done_text(0, 8, 0, 8, "in x");
    assert!(t.starts_with("No explanations were added: the language model answered 8 of 8 engine lines, but none of the answers could be used"), "{t}");
    assert_eq!(done_text(6, 8, 1, 1, "in x"), "6 of 8 engine lines explained; 1 without an answer from the language model; 1 answer could not be used. Saved in x");
    assert_eq!(done_text(8, 8, 0, 0, "in x"), "8 of 8 engine lines explained. Saved in x");
    let f = pgn_fixture::po_game_1214();
    struct Two(AtomicUsize);
    impl Describer for Two {
        fn ask(&self, _req: &Request) -> Result<Value, String> {
            match self.0.fetch_add(1, Ordering::SeqCst) {
                0 => Err("timeout".into()),
                1 => Ok(json!({"idea": "This is the best move."})),
                _ => Ok(json!({"idea": "The line brings a piece into play."})),
            }
        }
        fn model_id(&self) -> String {
            "two".into()
        }
        fn writer(&self) -> String {
            "stub".into()
        }
    }
    let out = pgn_ideas::explain(&f, &Two(AtomicUsize::new(0)), None, None, 8, &never, &mut |_, _, _| {});
    assert_eq!((out.ideas.len(), out.no_answer, out.unusable, out.failed), (6, 1, 1, 2));
    let m = pgn_ideas::moment(&f, 16, None).unwrap();
    assert!(m.request.prompt.contains(iq_llm::purpose::ASK_LENGTH), "{}", m.request.prompt);
}
