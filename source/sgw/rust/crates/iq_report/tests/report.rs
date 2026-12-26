// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_report::check::check;
use iq_report::{Diagram, GoMark, MarkStyle, Meta, PageSize, Report, Stone};

fn go_example() -> Report {
    let stones = vec![(15, 15, Stone::Black), (3, 3, Stone::White), (16, 3, Stone::Black), (2, 15, Stone::White), (13, 16, Stone::Black)];
    let mut r = Report::new(
        Meta::new("Go game: Zoë Müller v Computer")
            .row("Black", "Zoë Müller (human)")
            .row("White", "Computer (strength 5 kyu)")
            .row("Result", "W+R")
            .row("Board", "19x19, Japanese rules, komi 6.5, handicap 0")
            .creator("Serious Games Week Go"),
    )
    .add_heading("The moves")
    .add_move_text("1. B Q16  2. W D4  3. B R4  4. W C16");
    for i in 0..30 {
        r = r.add_comment(format!("Comment {i}: a long comment that wraps over the line more than once, so that the layout has to break the pages; Shūsaku and “quotes” – dashes."));
    }
    for k in 0..5 {
        let d = Diagram::Go {
            size: 19,
            stones: stones.clone(),
            last: Some((13, 16)),
            marks: vec![
                GoMark { x: 16, y: 15, label: "A".into(), style: MarkStyle::Better },
                GoMark { x: 16, y: 16, label: "2".into(), style: MarkStyle::Line(Stone::White) },
                GoMark { x: 15, y: 15, label: "x".into(), style: MarkStyle::Text },
            ],
        };
        r = r.add_diagram(d, format!("Diagram {k}. Move 5 (B O17) lost 4.2 points. The engine's line: 1 B R16 2 W R17 ... Why: the line keeps the corner and the side together.\nSecond paragraph of the caption that is long enough to run past the height of the board and go under it at the full width of the page, so the layout is exercised."));
    }
    r
}

fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("iq_report_test_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

#[test]
fn go_report_parses_back_and_keeps_diagrams_whole() {
    let r = go_example();
    assert_eq!(r.diagrams(), 5);
    let bytes = r.to_bytes();
    let s = check(&bytes).expect("valid pdf");
    assert!(s.pages >= 3, "pages {}", s.pages);
    assert!(s.media.iter().all(|&(w, h)| (w - 595.28).abs() < 0.01 && (h - 841.89).abs() < 0.01));
    let all: String = (0..s.pages).map(|p| s.page_text(p)).collect();
    assert!(all.contains("Zo\u{eb} M\u{fc}ller"), "Latin-1 names kept");
    assert!(all.contains("Shusaku"), "other letters transliterated");
    assert!(all.contains(&format!("Page 1 of {}", s.pages)) && all.contains(&format!("Page {} of {}", s.pages, s.pages)));
    let mut boards = 0;
    for p in 0..s.pages {
        let c = &s.contents[p];
        let n = c.matches("0.93 0.8 0.55 rg").count();
        let caps = s.page_text(p).matches("Diagram ").count();
        assert_eq!(n, caps, "page {p}: every diagram has its caption on its page");
        boards += n;
    }
    assert_eq!(boards, 5);
    let path = scratch("go.pdf");
    r.write(&path).unwrap();
    external_checks(&path);
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir(path.parent().unwrap());
}

#[test]
fn chess_report_and_letter_paper() {
    let r = Report::new(Meta::new("Chess game").row("White", "A").row("Black", "B").row("Time control", "15+10").page(PageSize::Letter))
        .add_move_text("1. e4 e5 2. Nf3 Nc6 3. Bb5")
        .add_diagram(
            Diagram::Chess {
                fen: "r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R b KQkq - 3 3".into(),
                last_move: Some(("f1".into(), "b5".into())),
                arrow: Some(("a7".into(), "a6".into())),
                flipped: false,
            },
            "After 3. Bb5. The engine's move: a6.",
        )
        .add_diagram(
            Diagram::Chess { fen: "8/8/8/8/8/8/8/K6k w - - 0 1".into(), last_move: None, arrow: Some(("a1".into(), "b2".into())), flipped: true },
            "Flipped board.",
        );
    let bytes = r.to_bytes();
    let s = check(&bytes).expect("valid pdf");
    assert_eq!(s.pages, 1);
    assert_eq!(s.media[0], (612.0, 792.0));
    let t = s.page_text(0);
    for want in ["After 3. Bb5", "K", "Q", "N", "a", "h", "8"] {
        assert!(t.contains(want), "{want}");
    }
    let path = scratch("chess.pdf");
    r.write(&path).unwrap();
    external_checks(&path);
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir(path.parent().unwrap());
}

#[test]
fn the_checker_finds_broken_files() {
    let good = go_example().to_bytes();
    assert!(check(&good).is_ok());
    let mut bad = good.clone();
    let x = bad.windows(18).position(|w| w == b"0000000015 00000 n").unwrap();
    bad[x + 9] = b'6';
    assert!(check(&bad).unwrap_err().contains("does not point"));
    let i = good.windows(8).position(|w| w == b"/Length ").unwrap() + 8;
    let mut bad = good.clone();
    bad[i] = if bad[i] == b'1' { b'2' } else { b'1' };
    assert!(check(&bad).is_err());
    assert!(check(b"not a pdf").is_err());
}

#[test]
fn wrapping_keeps_lines_inside_the_width() {
    use iq_report::pdf::{text_width, Font};
    let lines = iq_report::wrap("one two three four five six seven eight nine ten eleven twelve", Font::Regular, 10.0, 80.0);
    assert!(lines.len() > 2);
    assert!(lines.iter().all(|l| text_width(Font::Regular, 10.0, l) <= 80.0));
    assert_eq!(iq_report::wrap("a\nb", Font::Regular, 10.0, 200.0), vec!["a", "b"]);
}

fn external_checks(path: &std::path::Path) {
    for (tool, args) in [("pdfinfo", vec![]), ("mutool", vec!["info"])] {
        let Ok(out) = std::process::Command::new(tool).args(&args).arg(path).output() else { continue };
        let err = String::from_utf8_lossy(&out.stderr).to_lowercase();
        assert!(out.status.success(), "{tool}: {err}");
        assert!(!err.contains("error") && !err.contains("warning"), "{tool}: {err}");
    }
}

fn bridge_example() -> Report {
    let deal = Diagram::Bridge {
        hands: ["AK7.T72.J974.AK9".into(), "J82.J854.KT8.Q87".into(), "Q643.AQ63.Q2.T65".into(), "T95.K9.A653.J432".into()],
        names: ["North".into(), "East".into(), "South (you)".into(), "West".into()],
        table: Default::default(),
        played: None,
        better: vec![],
        left: vec!["Board 7".into(), "Dealer W, Vul All".into()],
        right: vec!["3NT by N".into()],
    };
    let moment = Diagram::Bridge {
        hands: ["AK7.T7.J974.AK9".into(), "J82.J85.KT8.Q87".into(), "Q643.A63.Q2.T65".into(), "T95.9.A653.J432".into()],
        names: ["North".into(), "East".into(), "South (you)".into(), "West".into()],
        table: ["".into(), "H4".into(), "HQ".into(), "HK".into()],
        played: Some(2),
        better: vec!["HA".into(), "H3".into()],
        left: vec!["Trick 4".into()],
        right: vec!["Played \u{2665}Q".into()],
    };
    Report::new(Meta::new("Bridge board 7 \u{2665}").row("North", "Computer").row("Contract", "3NT by N, 8 tricks").creator("Serious Games Week Bridge"))
        .add_heading("The deal")
        .add_diagram(deal, "The four hands as dealt.")
        .add_heading("The auction")
        .add_table(
            vec!["West".into(), "North".into(), "East".into(), "South".into()],
            vec![vec!["Pass".into(), "1NT".into(), "Pass".into(), "2\u{2663}".into()], vec!["Pass".into(), "2\u{2666}".into(), "Pass".into(), "3NT".into()]],
        )
        .add_comment("2\u{2663}: Stayman, asking for a four-card major.")
        .add_diagram(moment, "Trick 4: South covered with the \u{2665}Q. Double dummy: \u{2665}A or \u{2665}3 (cost 2 tricks).")
}

#[test]
fn bridge_report_with_suits_hands_and_a_table() {
    let r = bridge_example();
    assert_eq!(r.diagrams(), 2);
    let bytes = r.to_bytes();
    let s = check(&bytes).expect("valid pdf");
    let all: String = (0..s.pages).map(|p| s.page_text(p)).collect();
    for want in ["West", "North", "1NT", "3NT", "Pass", "Stayman", "Trick 4", "South (you)", "Dealer W, Vul All", "10", "J"] {
        assert!(all.contains(want), "{want} in {all}");
    }
    assert!(!all.contains('?'), "{all}");
    let c: String = s.contents.join("\n");
    assert!(c.contains("0.82 0.08 0.08 rg"), "red suits drawn");
    assert!(c.contains(" c\n"), "curves drawn");
    assert!(c.contains("0.13 0.45 0.25 rg"));
    assert!(c.contains("0.85 0.1 0.1 RG"));
    let path = scratch("bridge.pdf");
    r.write(&path).unwrap();
    external_checks(&path);
    if let Ok(keep) = std::env::var("IQ_REPORT_KEEP") {
        let _ = std::fs::copy(&path, keep);
    }
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir(path.parent().unwrap());
}

#[test]
fn a_long_table_goes_on_to_the_next_page_with_its_header() {
    let rows: Vec<Vec<String>> = (1..=120).map(|i| vec![i.to_string(), format!("row {i} with a long text that wraps in its column when the page is narrow enough to need it")]).collect();
    let r = Report::new(Meta::new("Table")).add_table(vec!["No".into(), "Text".into()], rows);
    let s = check(&r.to_bytes()).expect("valid pdf");
    assert!(s.pages >= 2);
    for p in 0..s.pages {
        assert!(s.page_text(p).contains("Text"), "the header on page {p}");
    }
    assert!(s.page_text(s.pages - 1).contains("row 120"));
}
