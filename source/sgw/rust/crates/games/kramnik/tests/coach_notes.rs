// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod llm_fake;
use iq_llm::Config;
use kramnik::coach_notes::*;
use kramnik::summary::*;
use llm_fake::{reply, serve};
use serde_json::{json, Value};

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

#[test]
fn book_table_is_general_and_complete() {
    assert!((15..=25).contains(&BOOKS.len()), "{}", BOOKS.len());
    let mut ids: Vec<&str> = BOOKS.iter().map(|b| b.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), BOOKS.len(), "ids are unique");
    for b in BOOKS {
        let all = format!("{} {} {}", b.concept, b.book, b.topic).to_lowercase();
        for bad in ["page", "chapter", "p.", "ch.", "\"", "\u{201c}"] {
            assert!(!all.contains(bad), "{}: {bad}", b.id);
        }
        assert!(!all.chars().any(|c| c.is_ascii_digit()), "{}: digits", b.id);
        assert!(!b.topic.is_empty() && !b.concept.is_empty());
    }
    for t in ["a book on judging a position by its imbalances", "a book on how club players misjudge positions", "a strategy course for club players", "a book on choosing a move", "a positional chess course", "an endgame reference"] {
        assert!(BOOKS.iter().any(|b| b.book == t), "{t}");
        assert!(kramnik::insight::SOURCES.iter().any(|(_, s)| *s == t), "{t} must be an insight source");
    }
    for t in ["a first course in chess principles", "a tactics course", "a book of games explained move by move"] {
        assert!(BOOKS.iter().any(|b| b.book == t), "{t}");
    }
    assert_eq!(lookup("self_capture").unwrap().book, "the Kramnik Academy (this app)");
    assert_eq!(reference_text("pawn_structure").unwrap(), "a book on judging a position by its imbalances: pawn structure");
    assert!(reference_text("nope").is_none());
}

#[test]
fn citations_are_found() {
    for bad in ["As Silman says on page 112 you must wait.", "See p. 40.", "See p.40 for this.", "(ch. 3) covers it", "In chapter two he explains.", "He wrote \"always look twice before you move a piece\" in the book."] {
        assert!(looks_like_citation(bad), "{bad}");
    }
    for good in ["The queen left the board too early, which cost 5.4 pawns.", "He should step up and check each capture.", "Much better was Nf3.", "Look at the \"hanging\" bishop."] {
        assert!(!looks_like_citation(good), "{good}");
    }
}

#[test]
fn key_moments_and_request() {
    let f = facts();
    assert_eq!(key_moments(&f, Some("white")), vec![5, 6]);
    let b = build_request(&f, &ctx());
    assert_eq!(b.key_plies, vec![5, 6]);
    assert_eq!(b.level, Level::Beginner);
    assert_eq!(b.game_ids, vec!["hanging_pieces", "development", "check_captures"]);
    assert_eq!(b.moments[0].allowed, vec!["hanging_pieces", "development"]);
    let cfg = Config::default();
    let prompt = b.request.prompt(&cfg);
    for need in [
        "Ann, rating 1200, the human player",
        "Ben, rating 1500",
        "beginner",
        "value lost: 5.40 pawns",
        "engine's better move: Nf3",
        "evaluation after: -5.00",
        "class: blunder",
        "phase: opening",
        "themes: capture",
        "turning point",
        "1-0",
        "3. Qxe5",
        "explanation: After 3.Qxe5+ the queen on e5 is attacked once by a knight at the least, and nothing defends it.",
        "explanation: 3...Nge7 blocks the bishop on f8: it has no moves left.",
        "explanation: In the engine's line 3...Nxe5 Black wins a queen",
        "allowed references: hanging_pieces (keeping pieces protected); development (developing the pieces)",
        "allowed references: development (developing the pieces); check_captures (checking captures and threats before moving)",
        "check_captures = before every move check each capture",
        "at most one number",
        "voice of a beginner chess book",
        "what went wrong or what was right",
    ] {
        assert!(prompt.contains(need), "missing {need:?} in\n{prompt}");
    }
    assert!(!prompt.contains("self_capture = "), "{prompt}");
    assert_eq!(Level::of(Some(1399)), Level::Beginner);
    assert_eq!(Level::of(Some(1400)), Level::Intermediate);
    let b2 = build_request(&f, &Context { human_side: Some("black".into()), white_rating: None, black_rating: Some(1800) });
    assert_eq!(b2.level, Level::Intermediate);
    assert!(b2.request.prompt(&cfg).contains("intermediate"));
}

#[test]
fn numbers_and_anchors() {
    assert_eq!(count_numbers("White played 2. Qd2, a mistake that lost 1.67 pawns. It fell from +0.46 to -1.21."), 3);
    assert_eq!(count_numbers("After 2.Qd2 the bishop on c1 is shut in; 12...Nf6 and 3.Nxe5+ follow, lost 3 pawns."), 1);
    assert_eq!(count_numbers("The bishop on c1 and the pawn on d5 give 50% of the play."), 1);
    assert_eq!(count_numbers("No digits here, only c4 and Qxe5+."), 0);
    let a = vec!["bishop".to_string(), "c1".to_string(), "half-open".to_string()];
    assert!(uses_anchor("2.Qd2 shuts in the Bishop.", &a));
    assert!(uses_anchor("The half-open file helps.", &a));
    assert!(uses_anchor("The bishop, c1!", &a));
    assert!(!uses_anchor("The engine's better move was c4; bishops are nice.", &a), "whole words only");
}

fn answer() -> Value {
    json!({
        "notes": [
            {"ply": 5, "text": "The queen took a pawn, but the knight on c6 could simply take her back, so White left the queen hanging for nothing.", "ref": "check_captures"},
            {"ply": 6, "text": "Black lost 5.00 pawns, the evaluation went from -0.20 to +3.00.", "ref": "check_captures"},
            {"ply": 6, "text": "Black played Nge7 and the engine did not like it. The better move was Nxe5.", "ref": "check_captures"},
            {"ply": 6, "text": "As Silman writes on page 112, \"always look twice before you move a piece\".", "ref": "piece_activity"},
            {"ply": 6, "text": "Nge7 shut in the bishop and the queen, and Black missed that the white queen could simply be taken.", "ref": "silman_chapter_7"},
            {"ply": 3, "text": "A fine move that the engine liked.", "ref": "development"}
        ],
        "summary": {"text": "You played a quick attack. Then you took a pawn with the queen and left it hanging. Check every capture before you move.", "refs": ["candidate_moves", "invented_book", "check_captures", "hanging_pieces"]}
    })
}

#[test]
fn fake_server_only_valid_things_come_through() {
    let f = facts();
    let fake = serve(move |path, _body, _i| if path.ends_with("models") { (200, llm_fake::models(&["fake"])) } else { (200, reply(&answer().to_string())) });
    let cfg = Config { base_url: fake.base_url.clone(), ..Config::default() };
    let (built, out) = ask_blocking(&cfg, &f, &ctx());
    assert!(out.error.is_none(), "{:?}", out.error);
    let notes = out.notes.unwrap();
    assert_eq!(built.key_plies, vec![5, 6]);
    assert_eq!(notes.notes.len(), 2, "{:?}", notes.notes);
    assert_eq!((notes.notes[0].ply, notes.notes[0].reference.as_deref()), (5, Some("hanging_pieces")));
    assert_eq!((notes.notes[1].ply, notes.notes[1].reference.as_deref()), (6, Some("development")));
    assert!(notes.notes[1].text.starts_with("Nge7 shut in"));
    let s = notes.summary.as_ref().unwrap();
    assert_eq!(s.refs, vec!["check_captures", "hanging_pieces"]);
    assert_eq!(reference_sentence("development").unwrap(), "This is the development principle: see a first course in chess principles, on developing the pieces.");
    assert_eq!(reference_sentence("self_capture").unwrap(), "This is the self-capture principle: see the Kramnik Academy (this app), on the self-capture rule.");
    assert!(reference_sentence("nope").is_none());
    let shown = notes.window_text(&f);
    assert!(shown.contains("3. Qxe5+   Blunder (+0.40 to -5.00, it lost 5.40 pawns)"), "{shown}");
    assert!(shown.contains("      The queen took a pawn, but the knight on c6 could simply take her back, so White left the queen hanging for nothing.\n      This is the hanging pieces principle: see a book of games explained move by move, on keeping pieces protected."), "{shown}");
    assert!(shown.contains("      This is the development principle: see a first course in chess principles, on developing the pieces."), "{shown}");
    assert!(shown.contains("This is the check captures principle: see a book on choosing a move, on checking captures and threats before moving."), "{shown}");
    assert!(!shown.contains("silman_chapter_7") && !shown.contains("112") && !shown.contains("Silman"), "{shown}");
    let t = &out.transcript;
    for need in [
        "explanation: After 3.Qxe5+ the queen on e5",
        "=== ANSWER (as received) ===",
        "silman_chapter_7",
        "note dropped: ply 6 has more than one number (3)",
        "note dropped: ply 6 restates the numbers and uses no word of the explanation facts or the concept",
        "note dropped: ply 6 cites a page, a chapter or a quotation",
        "note dropped: ply 3 is not a key moment",
        "reference replaced: ply 5 gave \"check_captures\", which is not allowed for this moment; used \"hanging_pieces\"",
        "reference replaced: ply 6 gave \"silman_chapter_7\", which is not allowed for this moment; used \"development\"",
        "reference dropped: summary ref \"candidate_moves\"",
        "reference dropped: summary ref \"invented_book\"",
    ] {
        assert!(t.contains(need), "missing {need:?} in\n{t}");
    }
    let log = fake.log.lock().unwrap();
    let chat: Vec<_> = log.iter().filter(|(p, _)| p.ends_with("chat/completions")).collect();
    assert_eq!(chat.len(), 1);
    let sent = chat[0].1.to_string();
    assert!(sent.contains("value lost: 5.40 pawns") && sent.contains("the queen on e5 is attacked once by a knight"), "{sent}");

    let mut f2 = f.clone();
    f2.coach = Some(notes);
    let pgn = annotated_pgn(&f2).replace('\n', " ");
    assert!(pgn.contains("{ Engine summary"), "{pgn}");
    assert!(pgn.contains("{ Coach: You played a quick attack."), "{pgn}");
    assert!(pgn.contains("This is the check captures principle: see a book on choosing a move, on checking captures and threats before moving. This is the hanging pieces principle:"), "{pgn}");
    assert!(pgn.contains("so White left the queen hanging for nothing. This is the hanging pieces principle: see a book of games explained move by move, on keeping pieces protected. }"), "{pgn}");
    assert!(pgn.contains("Qxe5+?? { [%eval -5.00]"), "{pgn}");
    assert!(!pgn.contains("it lost"), "{pgn}");
    let j: Value = serde_json::from_str(&facts_json(&f2)).unwrap();
    assert_eq!(j["coach"]["notes"][0]["ref"], "hanging_pieces");
    assert_eq!(j["coach"]["notes"].as_array().unwrap().len(), 2);
    assert!(j["coach"]["summary"]["text"].as_str().unwrap().starts_with("You played"));
    let x = &j["moves"][4]["explain"][0];
    assert_eq!(x["kind"], "hanging");
    assert_eq!(x["concept"], "hanging_pieces");
    assert!(x["text"].as_str().unwrap().contains("the queen on e5"));
    assert!(x["anchors"].as_array().unwrap().iter().any(|a| a == "queen"));
    assert!(j["moves"][0].get("explain").is_none());
    let j0: Value = serde_json::from_str(&facts_json(&f)).unwrap();
    assert!(j0.get("coach").is_none());
}

#[test]
fn a_restatement_only_answer_keeps_no_note() {
    let f = facts();
    let restate = json!({"notes": [
        {"ply": 5, "text": "White played 3. Qxe5, a blunder that lost 5.40 pawns. The evaluation dropped from +0.40 to -5.00. The engine's better move was Nf3.", "ref": "hanging_pieces"},
        {"ply": 6, "text": "Black played Nge7 and the engine's better move was Nxe5.", "ref": "development"}
    ], "summary": {"text": "A short game.", "refs": []}});
    let built = build_request(&f, &ctx());
    let (notes, dropped) = validate(&built, &restate);
    assert!(notes.notes.is_empty(), "{:?}", notes.notes);
    assert_eq!(dropped.iter().filter(|d| d.starts_with("note dropped: ply")).count(), 2, "{dropped:?}");
    assert!(dropped[0].contains("more than one number"), "{dropped:?}");
    assert!(dropped[1].contains("restates the numbers"), "{dropped:?}");
    let ok = json!({"notes": [{"ply": 5, "text": "The queen is hanging and nothing protects it."}]});
    let (notes, dropped) = validate(&built, &ok);
    assert_eq!(notes.notes[0].reference.as_deref(), Some("hanging_pieces"));
    assert!(dropped.iter().any(|d| d.starts_with("reference added: ply 5")), "{dropped:?}");
}

#[test]
fn dead_port_gives_the_plain_message_and_leaves_the_summary_alone() {
    let f = facts();
    let (head, text, pgn, json) = (head_text(&f), readable_text(&f), annotated_pgn(&f), facts_json(&f));
    let cfg = Config { base_url: "http://127.0.0.1:9/v1".into(), timeout_secs: 5, ..Config::default() };
    let t0 = std::time::Instant::now();
    let (_b, out) = ask_blocking(&cfg, &f, &ctx());
    assert!(t0.elapsed().as_secs() < 5, "{:?}", t0.elapsed());
    assert!(out.notes.is_none());
    assert_eq!(out.error.as_deref(), Some("The coach is not available: No local language model is running (http://127.0.0.1:9/v1)."));
    assert!(out.transcript.contains("=== NO ANSWER ==="));
    assert_eq!((head, text, pgn, json), (head_text(&f), readable_text(&f), annotated_pgn(&f), facts_json(&f)));
}

#[test]
fn long_notes_are_clipped_to_whole_sentences() {
    let f = facts();
    let built = build_request(&f, &ctx());
    assert!(built.request.system_role.contains("Be brief") && built.request.system_role.contains("king safety"));
    assert!(built.request.questions.iter().any(|q| q.text.contains("1 or 2 short sentences")));
    let a = json!({
        "notes": [{"ply": 5, "text": "The queen took a pawn, but the knight on c6 could take her back. White left the queen hanging. Always check every capture of the opponent first. More words here.", "ref": "hanging_pieces"}],
        "summary": {"text": "You attacked early. The queen was left hanging. Check every capture. Then also this. And that.", "refs": []}
    });
    let (notes, dropped) = validate(&built, &a);
    assert_eq!(notes.notes[0].text, "The queen took a pawn, but the knight on c6 could take her back. White left the queen hanging.");
    assert_eq!(notes.summary.as_ref().unwrap().text, "You attacked early. The queen was left hanging. Check every capture.");
    assert!(dropped.iter().any(|d| d.starts_with("note shortened: ply 5")) && dropped.iter().any(|d| d.starts_with("summary shortened")), "{dropped:?}");
}

#[test]
fn a_move_number_does_not_end_a_sentence() {
    let f = facts();
    let built = build_request(&f, &ctx());
    let a = json!({"notes": [{"ply": 5, "text": "After 3. Qxe5 the queen is hanging and nothing protects it. The knight takes it. More.", "ref": "hanging_pieces"}]});
    let (notes, _) = validate(&built, &a);
    assert_eq!(notes.notes[0].text, "After 3. Qxe5 the queen is hanging and nothing protects it. The knight takes it.");
}
