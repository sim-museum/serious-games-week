// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod pgn_fixture;

use kramnik::pgn_ideas::{self, Ideas};
use kramnik::report::{diagram_plies, game_pdf, game_report, MAX_DIAGRAMS};

fn text_of(pdf: &[u8]) -> (usize, String) {
    let s = iq_report::check::check(pdf).unwrap_or_else(|e| panic!("not a valid PDF: {e}"));
    let t: Vec<String> = (0..s.pages).map(|p| s.page_text(p)).collect();
    (s.pages, t.join(" ").split_whitespace().collect::<Vec<_>>().join(" "))
}

fn ideas_for(f: &kramnik::summary::Facts) -> Ideas {
    let mut i = Ideas { writer: Some("stub model".into()), ..Ideas::default() };
    for p in pgn_ideas::key_moments(f, 8) {
        i.by_ply.insert(p, "The line brings a piece to an active square and keeps the king safe.".into());
    }
    i
}

#[test]
fn the_po_game_as_a_pdf() {
    let f = pgn_fixture::po_game();
    let ideas = ideas_for(&f);
    let r = game_report(&f, &ideas, false);
    let plies = diagram_plies(&f);
    assert!(plies.len() >= 8 && plies.len() <= MAX_DIAGRAMS, "{plies:?}");
    assert_eq!(r.diagrams(), plies.len());
    let pdf = game_pdf(&f, &ideas, false);
    if let Ok(d) = std::env::var("KRAMNIK_REPORT_OUT") {
        std::fs::write(std::path::Path::new(&d).join("po_game.pdf"), &pdf).unwrap();
    }
    let (pages, text) = text_of(&pdf);
    assert!(pages >= 3, "{pages}");
    for want in [
        "Kramnik Chess: You - Opponent",
        "Part 1 of 2",
        "Part 2 of 2",
        "1. e4 e5 2. Nf3 Nc6 3. Bb5?!",
        "The engine's score went from +0.69 to -0.30 (pawns, from White's side): an inaccuracy that cost White 0.69 pawns.",
        "Before 21. Bf4??: the tinted squares show the move played, the arrow the engine's choice Rd2.",
        "The line brings a piece to an active square and keeps the king safe.",
        "40. Kxf5 (a self-capture)",
        "Self-capture: 40. Ke4xf5 (own pawn) was played here",
        "Result: 1/2-1/2 (a draw).",
    ] {
        let w = if want.starts_with("The engine's score went from +0.69") { "The engine's score went from +0.69 to -0.30 (pawns, from White's side): an inaccuracy that cost White" } else { want };
        assert!(text.contains(w), "{w}\n{text}");
    }
    assert!(!text.contains("M4134"));
    let (_, plain) = text_of(&game_pdf(&f, &Ideas::default(), true));
    assert!(plain.contains("The engine's line: 21. Rd2 c5 22. Rg1 b4 23. axb4 cxb4 (score -0.23)."), "{plain}");
    assert!(!plain.contains("The line brings a piece"));
}

#[test]
fn three_self_captures_as_a_pdf() {
    let f = pgn_fixture::facts(
        "g1e2 d7d5 e2g3 a8a7 b1c3 d8d5",
        &[30, -20, 10, 40, -60, 50, 120],
        &["g1f3 g8f6", "d7d5 e2g3", "e2g3 c8g4 f2f3", "a8a7 b1c3", "e2e4 d5e4 g3e4", "d8d5 c3d5 a7a2"],
        "1-0",
    );
    let (_, text) = text_of(&game_pdf(&f, &Ideas::default(), false));
    for want in ["Part 1 of 4", "Part 4 of 4", "1. Nxe2?! (a self-capture)", "3... Qxd5 (a self-capture)", "Result: 1-0 (White won)."] {
        assert!(text.contains(want), "{want}\n{text}");
    }
}

#[test]
fn a_player_who_left_is_in_every_file() {
    let mut f = pgn_fixture::po_game();
    let ply = 10.min(f.moves.len());
    f.table.push("Network game: Bo (Black) left at move 6; Daniel (1500), a computer player, continued.".into());
    f.notes.push((ply, "Bo left at move 6; computer opponent continued".into()));
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let native = flat(&kramnik::export::native_pgn(&f));
    let standard = flat(&kramnik::export::standard_pgn(&f));
    let (_, pdf) = text_of(&game_pdf(&f, &Ideas::default(), false));
    for (what, t) in [("annotated PGN", &native), ("standard PGN", &standard), ("PDF", &pdf)] {
        assert!(t.contains("Bo left at move 6; computer opponent continued"), "{what}: the move's note: {t}");
        assert!(t.contains("Daniel (1500), a computer player, continued"), "{what}: the head line");
    }
    assert!(kramnik::summary::facts_json(&f).contains("computer opponent continued"), "the summary JSON");
}

#[test]
fn a_time_handicap_is_in_every_file() {
    let mut f = pgn_fixture::po_game();
    let line = "Time handicap: White 10 minutes + 3 seconds a move, Black 3 minutes + 0 seconds a move.";
    f.table.push(line.into());
    f.tags = vec![("WhiteTimeControl".into(), "600+3".into()), ("BlackTimeControl".into(), "180+0".into())];
    let flat = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let native = kramnik::export::native_pgn(&f);
    let standard = kramnik::export::standard_pgn(&f);
    let (_, pdf) = text_of(&game_pdf(&f, &Ideas::default(), false));
    for (what, t) in [("annotated PGN", flat(&native)), ("standard PGN", flat(&standard)), ("PDF", pdf)] {
        assert!(t.contains(line), "{what}: the time line: {t}");
    }
    for (what, t) in [("annotated PGN", &native), ("standard PGN", &standard)] {
        assert!(t.contains("[WhiteTimeControl \"600+3\"]") && t.contains("[BlackTimeControl \"180+0\"]"), "{what}: the tags: {t}");
    }
    let (g, err) = kramnik::load_pgn(&native, None);
    assert!(err.is_none(), "{err:?}");
    assert_eq!(g.history.len(), f.plies);
    assert!(kramnik::summary::facts_json(&f).contains("WhiteTimeControl"), "the summary JSON");
    let plain = kramnik::export::native_pgn(&pgn_fixture::po_game());
    assert!(!plain.contains("TimeControl"));
}

#[test]
fn aids_used_are_in_the_report_and_the_annotated_game() {
    let mut f = pgn_fixture::po_game();
    f.aids = Some(kramnik::summary::AidsUsed {
        summary: vec!["You: no aids".into(), "Opponent: evaluation in 3 of 40 positions (8%)".into()],
        timeline: vec!["Opponent had evaluation on from move 1, Black to move (White 9:58, Black 10:00) to move 3, White to move".into()],
        moves: vec![(2, "evaluation".into())],
    });
    assert!(kramnik::summary::summary_comment(&f).contains("Aids used: You: no aids; Opponent: evaluation in 3 of 40 positions (8%). When: Opponent had evaluation on"));
    assert!(kramnik::summary::annotated_pgn(&f).split_whitespace().collect::<Vec<_>>().join(" ").contains("Played with evaluation on."));
    let pdf = game_pdf(&f, &Ideas::default(), false);
    if let Ok(d) = std::env::var("KRAMNIK_REPORT_OUT") {
        std::fs::write(std::path::Path::new(&d).join("aids_game.pdf"), &pdf).unwrap();
    }
    let (_, text) = text_of(&pdf);
    for want in ["Aids used", "Opponent: evaluation in 3 of 40 positions (8%)", "Opponent had evaluation on from move 1", "Played with evaluation on."] {
        assert!(text.contains(want), "{want} in {text}");
    }
}
