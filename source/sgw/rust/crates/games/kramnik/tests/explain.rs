// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::explain::{explain, Fact};
use kramnik::kansas_core::find;
use kramnik::rules::*;
use kramnik::from_fen;

fn ucis(s: &str) -> Vec<String> {
    s.split_whitespace().map(String::from).collect()
}

fn on_fen(fen: &str, mv: &str, best: &str, reply: &str) -> Vec<Fact> {
    let (b, turn, ep, _h, full) = from_fen(fen).unwrap();
    let m = find(&b, turn, ep, mv).unwrap_or_else(|| panic!("illegal {mv}"));
    explain(&b, turn, ep, &m, full, &ucis(best), &ucis(reply))
}

fn kind<'a>(fs: &'a [Fact], k: &str) -> &'a Fact {
    fs.iter().find(|f| f.kind == k).unwrap_or_else(|| panic!("no {k} fact in {fs:#?}"))
}

#[test]
fn queen_move_blocks_the_bishop() {
    let (mut b, mut turn, mut ep) = (init_board(), Color::W, None);
    for u in ["d2d4", "d7d5"] {
        let m = find(&b, turn, ep, u).unwrap();
        b = apply_move(&b, &m);
        ep = ep_after(&m);
        turn = turn.opp();
    }
    let m = find(&b, turn, ep, "d1d2").unwrap();
    let fs = explain(&b, turn, ep, &m, 2, &ucis("c2c4 e7e6"), &[]);
    let f = kind(&fs, "blocked");
    assert!(f.text.contains("blocks the bishop on c1"), "{}", f.text);
    assert!(f.text.starts_with("2.Qd2 "), "{}", f.text);
    assert_eq!(f.concept, "development");
    assert!(f.anchors.contains(&"bishop".to_string()) && f.anchors.contains(&"c1".to_string()));
    let u = kind(&fs, "undeveloped");
    assert!(u.text.contains("the bishop on c1") && u.text.contains("the knight on b1") && u.text.contains("still stand on the first rank, while the queen has already moved"), "{}", u.text);
    let p = kind(&fs, "pawn-break");
    assert!(p.text.contains("pawn break 2.c4") && p.text.contains("pawn on d5"), "{}", p.text);
    assert!(p.anchors.contains(&"d5".to_string()), "{:?}", p.anchors);
    assert!(!p.anchors.contains(&"c4".to_string()), "the engine's own move is no anchor: {:?}", p.anchors);
    assert_eq!(p.concept, "centre");
}

#[test]
fn a_hanging_piece_and_what_the_line_wins() {
    let fs = on_fen("4k3/8/8/8/4p3/8/8/4K1N1 w - - 0 1", "g1f3", "e1e2", "e4f3 e1f2");
    let f = kind(&fs, "hanging");
    assert!(f.text.contains("the knight on f3 is attacked once by a pawn at the least, and nothing defends it"), "{}", f.text);
    assert!(f.text.contains("Black wins a knight"), "{}", f.text);
    assert!(f.text.contains("Black is ahead by material worth one pawn"), "{}", f.text);
    assert_eq!(f.concept, "hanging_pieces");
    assert!(f.anchors.contains(&"knight".to_string()) && f.anchors.contains(&"pawn".to_string()));
    let fs = on_fen("4k3/8/8/8/r7/8/8/4K1N1 w - - 0 1", "g1f3", "g1f3", "a4a1");
    assert!(!fs.iter().any(|f| f.kind == "hanging"), "{fs:#?}");
}

#[test]
fn a_pawn_break_in_the_line() {
    let fs = on_fen("4k3/8/8/3p4/8/8/2P5/4K3 w - - 0 1", "e1d1", "c2c4 e8d8", "");
    let p = kind(&fs, "pawn-break");
    assert!(p.text.starts_with("The engine's line 1.c4 Kd8 has the pawn break 1.c4"), "{}", p.text);
    assert!(p.text.contains("strikes at the pawn on d5"), "{}", p.text);
    assert_eq!(p.concept, "centre");
    let fs = on_fen("4k3/8/8/8/8/8/2P5/4K3 w - - 0 1", "e1d1", "c2c4", "");
    assert!(!fs.iter().any(|f| f.kind == "pawn-break"));
    let fs = on_fen("4k3/8/8/3p4/8/8/2P5/4K3 w - - 0 1", "c2c4", "c2c4", "");
    assert!(kind(&fs, "pawn-break").text.starts_with("1.c4 is a pawn break"));
}

#[test]
fn an_exposed_king_file() {
    let fs = on_fen("6k1/5ppp/7P/8/8/8/8/Q3K2R b - - 0 1", "g7h6", "h7h6", "");
    let f = kind(&fs, "king");
    assert!(f.text.contains("the black king on g8 has the open g-file beside it"), "{}", f.text);
    assert!(f.text.contains("one White piece aims at the squares around it, and nothing guards them"), "{}", f.text);
    assert_eq!(f.concept, "king_safety");
    assert!(f.anchors.contains(&"g8".to_string()));
    let fs = on_fen("6k1/5ppp/8/8/8/8/8/Q3K2R b - - 0 1", "h7h6", "h7h6", "");
    assert!(!fs.iter().any(|f| f.kind == "king"), "{fs:#?}");
    let fs = on_fen("3qk3/8/8/8/8/8/5PPP/3QK3 w - - 0 1", "f2f4", "g2g3", "");
    assert!(kind(&fs, "king").text.contains("the open diagonal e1-h4") || kind(&fs, "king").text.contains("open diagonal"), "{}", kind(&fs, "king").text);
}

#[test]
fn a_self_capture_that_opens_a_file() {
    let fs = on_fen("4k3/8/8/8/2P5/N7/8/R3K3 w - - 0 1", "a3c4", "a3c4", "");
    let f = kind(&fs, "self-capture");
    assert!(f.text.contains("captures its own pawn on c4"), "{}", f.text);
    assert!(f.text.contains("it opens the a-file for the rook on a1"), "{}", f.text);
    assert_eq!(f.concept, "self_capture");
    assert!(f.anchors.contains(&"rook".to_string()) && f.anchors.contains(&"self-capture".to_string()));
    let fs = on_fen("4k3/8/8/8/8/8/P7/N3K3 w - - 0 1", "a1c2", "a1c2", "");
    assert!(fs.iter().all(|f| f.kind != "self-capture"), "c2 is empty: not a self-capture");
}

#[test]
fn material_at_the_end_of_the_line() {
    let fs = on_fen("4k3/8/8/8/3q4/8/8/3RK3 w - - 0 1", "e1f1", "d1d4 e8e7", "");
    let f = kind(&fs, "material");
    assert!(f.text.contains("White wins a queen") && f.text.contains("at the end of the line White is ahead by material worth five pawns"), "{}", f.text);
    assert_eq!(f.concept, "check_captures");
    for f in &fs {
        let loose = f.text.split_whitespace().any(|t| t.trim_matches(|c: char| !c.is_alphanumeric()).chars().all(|c| c.is_ascii_digit()) && !t.trim_matches(|c: char| !c.is_alphanumeric()).is_empty());
        assert!(!loose, "{}", f.text);
    }
}
