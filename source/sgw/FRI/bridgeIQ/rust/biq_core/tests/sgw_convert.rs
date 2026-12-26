// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game;
use biq_core::models::*;
use biq_core::sgw::{self, Format, Section, SgwFile};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/sgw/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn board947() -> SgwFile {
    sgw::parse_bdl(&fixture("board947_annotated.bdl")).unwrap()
}

#[test]
fn board_947_reads_from_the_old_file() {
    let f = board947();
    assert_eq!(f.boards.len(), 2);
    assert_eq!(f.scoring, "IMP");
    assert!(f.description.starts_with("Board 947 from the log"));
    assert!(f.conventions[0].system.contains("not named in the old file"), "{}", f.conventions[0].system);
    assert!(f.conventions[0].leads.starts_with("against a suit contract: the ace from ace-king"), "{}", f.conventions[0].leads);
    assert!(f.conventions[1].signals.contains("a high card encourages"));
    let (open, closed) = (&f.boards[0], &f.boards[1]);
    for b in [open, closed] {
        assert_eq!(b.number, 947);
        assert_eq!(b.deal_code, "xiRSEGKC15Lu9Zt");
        assert_eq!((b.dealer, b.vul), (SOUTH, Vulnerability::EW));
        let mut dec = biq_core::pavlicek::number_to_deal(biq_core::pavlicek::parse_deal_number(&b.deal_code).unwrap()).unwrap();
        for h in dec.iter_mut() {
            h.sort_by_key(|c| (c.suit, c.rank));
        }
        assert_eq!(b.hands, dec);
    }
    let c = open.contract.unwrap();
    assert_eq!((c.level, c.suit, c.declarer), (4, SPADES, NORTH));
    assert_eq!((open.tricks.len(), open.declarer_tricks, open.ns_score), (11, Some(12), Some(480)));
    assert_eq!(open.tricks[10].winner, Some(WEST), "trick 11: the dK (marked -) won for the defence");
    assert_eq!(open.room, "");
    let labels: Vec<String> = open.sections[0].paragraphs.iter().map(|p| p.chars().take(12).collect()).collect();
    assert_eq!(open.sections.len(), 1);
    assert_eq!(labels, ["Coach - Boar", "The deal: N/", "Bidding (1♥ ", "Lead: East l", "Play: after "], "{:?}", open.sections[0].paragraphs);
    assert!(open.sections[0].paragraphs[3].starts_with("Lead: East led the ♣6. The double-dummy best lead was the ♦10"));
    let c = closed.contract.unwrap();
    assert_eq!((c.level, c.suit, c.declarer), (3, NOTRUMP, SOUTH));
    assert_eq!((closed.tricks.len(), closed.declarer_tricks, closed.ns_score), (0, Some(8), Some(-50)));
    assert_eq!(closed.room, "Closed");
    assert_eq!(closed.title, "closed room: the computer at all four seats");
    assert_eq!(closed.sections[0].paragraphs.len(), 6, "{:#?}", closed.sections[0].paragraphs);
    assert!(closed.sections[0].paragraphs[3].starts_with("Why not slam? 6♠ makes only"));
}

#[test]
fn board_947_converted_and_round_trips() {
    let f = board947();
    let text = sgw::write_sgw(&f);
    let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("board947.sgw");
    std::fs::write(&out, &text).unwrap();
    println!("board 947 as .sgw: {}", out.display());
    assert!(text.starts_with("DOCTYPE: SGW 0.5\n# How to read this file\n"));
    assert!(text.contains("Contract: 4♠ by North") && text.contains("Contract: 3NT by South"));
    assert!(text.contains("♣A+") && text.contains("Deal code: xiRSEGKC15Lu9Zt") && text.contains("Room: Closed"));
    assert!(text.contains("The last 2 tricks were claimed: declarer 12 in all"));
    assert!(text.contains("Score: North-South +480") && text.contains("Score: North-South -50"));
    assert!(text.contains("North 10") && text.contains("South 15") && text.contains("West 12"), "the hand diagram's points");
    assert_eq!(sgw::parse_sgw(&text).unwrap(), f, ".sgw round trip");
    let pbn = sgw::convert_text(&text, Format::Sgw, Format::Pbn).unwrap();
    assert!(pbn.contains("[Deal \"N:AKJT72.-.7642.QT9 964.QJ943.T85.63 Q.KT862.Q3.AKJ74 853.A75.AKJ9.852\"]"), "{pbn}");
    assert!(pbn.contains("[Play \"E\"]") && pbn.contains("[Score \"NS 480\"]") && pbn.contains("{Commentary: Lead: East led the \\C6."));
    let back = sgw::parse_sgw(&sgw::convert_text(&pbn, Format::Pbn, Format::Sgw).unwrap()).unwrap();
    assert_eq!(back, f, "sgw -> pbn -> sgw");
    let bdl = sgw::convert_text(&text, Format::Sgw, Format::Bdl).unwrap();
    assert!(bdl.starts_with("DOCTYPE: BDL 17.1\n") && bdl.contains("Tricks       :  1  E    c6   cA+  c2   c9"));
    let back = sgw::parse_sgw(&sgw::convert_text(&bdl, Format::Bdl, Format::Sgw).unwrap()).unwrap();
    assert_eq!(back, sgw::held_by(Format::Bdl, &f), "sgw -> bdl -> sgw");
    assert_eq!(sgw::parse_bdl(&bdl).unwrap(), f);
}

fn rich() -> SgwFile {
    let mut f = board947();
    f.conventions[0] = sgw::PairConventions { system: "Precision".into(), leads: sgw::leads_in_words(&Default::default()), signals: sgw::signals_in_words(true, true, false) };
    let b = &mut f.boards[0];
    let call = |s: &str, why: &str| {
        let mut c = sgw::parse_call(s).unwrap();
        c.explanation = why.into();
        c
    };
    b.auction = vec![
        call("1H", "five or more hearts, 11-15 points"),
        game::pass(),
        call("1S", ""),
        game::pass(),
        call("2H*", "six or more hearts, minimum"),
        game::pass(),
        call("4S", "to play"),
        game::pass(),
        game::pass(),
        game::pass(),
    ];
    b.players = ["Computer".into(), "Ann Example".into(), "You".into(), "Computer".into()];
    b.room = "Open".into();
    b.sections.push(Section { label: sgw::ANALYSIS.into(), paragraphs: vec!["The ♠Q at trick 2 cost a trick.".into(), "Plan: draw trumps first.".into()] });
    b.sections.push(Section { label: sgw::VERDICT.into(), paragraphs: vec!["Good game, lucky lead.".into()] });
    b.sections.push(Section { label: sgw::DOUBLE_DUMMY.into(), paragraphs: vec!["North-South make 11 tricks in spades; 3NT fails.".into()] });
    f
}

#[test]
fn auction_players_and_sections_round_trip() {
    let f = rich();
    let text = sgw::write_sgw(&f);
    assert!(text.contains("  West    North   East    South\n  -       -       -       1♥\n  Pass    1♠      Pass    2♥*\n  Pass    4♠      Pass    Pass\n  Pass\n"), "{text}");
    assert!(text.contains("    5. South 2♥ (alert): six or more hearts, minimum"));
    assert!(text.contains("  East player: Ann Example") && text.contains("\nAnalysis\n  The ♠Q at trick 2 cost a trick.\n\n  Plan: draw trumps first.\n"));
    assert_eq!(sgw::parse_sgw(&text).unwrap(), f, ".sgw");
    let pbn = sgw::write_pbn(&f);
    assert!(pbn.contains("[Auction \"S\"]\n1H =1= Pass 1S Pass\n2H! =2= Pass 4S =3= Pass\nPass Pass\n[Note \"1:five or more hearts, 11-15 points\"]"), "{pbn}");
    assert_eq!(sgw::parse_pbn(&pbn).unwrap(), f, "sgw -> pbn -> sgw");
    let bdl = sgw::write_bdl(&f);
    assert!(bdl.contains("Deal-text    :   Board #947 (open room)") && bdl.contains("Commentary   :  Coach - Board 947"));
    assert!(bdl.contains(".            :  Analysis: The sQ at trick 2 cost a trick.\n.            :  Plan: draw trumps first.\n"), "{bdl}");
    assert_eq!(sgw::parse_bdl(&bdl).unwrap(), sgw::held_by(Format::Bdl, &f), "sgw -> bdl -> sgw");
}

#[test]
fn a_game_log_converts_both_ways() {
    let from_bdl = sgw::parse_bdl(&fixture("log-064.bdl")).unwrap();
    let from_pbn = sgw::parse_pbn(&fixture("log-064.pbn")).unwrap();
    assert_eq!(from_bdl.boards.len(), 2);
    assert_eq!(from_pbn.boards.len(), 2);
    for (a, b) in from_bdl.boards.iter().zip(&from_pbn.boards) {
        assert_eq!((a.number, a.dealer, a.vul, &a.hands, a.contract, a.declarer_tricks), (b.number, b.dealer, b.vul, &b.hands, b.contract, b.declarer_tricks));
        assert_eq!(a.deal_code, b.deal_code, "the PBN's deal code is worked out from its deal");
        assert_eq!(a.tricks.len(), 13);
    }
    assert_eq!(from_bdl.boards[0].ns_score, Some(-720));
    let text = sgw::write_sgw(&from_bdl);
    assert!(text.contains("Contract: 4NT by West") && text.contains("Score: North-South -720"));
    for to in [Format::Pbn, Format::Bdl] {
        let back = sgw::parse(&sgw::write(&sgw::parse_sgw(&text).unwrap(), to), to).unwrap();
        assert_eq!(back, sgw::held_by(to, &from_bdl), "via {to:?}");
    }
}

#[test]
fn files_convert_by_extension() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("sgw_files");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("board947_annotated.bdl");
    std::fs::write(&src, fixture("board947_annotated.bdl")).unwrap();
    let out = dir.join("board947_annotated.sgw");
    assert_eq!(sgw::convert_file(&src, &out, false).unwrap(), 2);
    assert!(sgw::convert_file(&src, &out, false).is_err(), "an existing output is not replaced without --force");
    assert!(sgw::convert_file(&src, &src, true).is_err(), "the input is never the output");
    assert_eq!(sgw::convert_file(&out, &dir.join("b.pbn"), false).unwrap(), 2);
    assert_eq!(sgw::read_file(&dir.join("b.pbn")).unwrap(), board947());
}
