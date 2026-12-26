// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_core::play::dd_cards;
use biq_ui::annotate::{card_sym, Facts};
use biq_ui::annotate_pdf::{self, column::{self, check_prose, Column, Kind, Para}};
use iq_report::CardStyle;

fn leave_cleanly() {
    #[cfg(target_os = "linux")]
    {
        static ONCE: std::sync::Once = std::sync::Once::new();
        extern "C" fn quit(code: i32, _: *mut std::ffi::c_void) {
            use std::io::Write;
            let _ = std::io::stdout().flush();
            let _ = std::io::stderr().flush();
            biq_core::game::exit_clean(code);
        }
        unsafe extern "C" {
            fn on_exit(f: extern "C" fn(i32, *mut std::ffi::c_void), arg: *mut std::ffi::c_void) -> i32;
        }
        ONCE.call_once(|| unsafe {
            on_exit(quit, std::ptr::null_mut());
        });
    }
}

fn board(file: &str) -> Facts {
    leave_cleanly();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(file);
    let f = biq_core::sgw::read_file(&path).expect("the fixture reads");
    let open = f.boards.iter().find(|b| b.room.eq_ignore_ascii_case("open")).unwrap_or(&f.boards[0]);
    biq_core::dds::set_background_thread();
    column::facts_from_boards(open, None, &f.scoring)
}

fn pdf_text(f: &Facts, col: &Column) -> String {
    let bytes = annotate_pdf::report_with(f, col).to_bytes();
    let s = iq_report::check::check(&bytes).expect("a valid PDF");
    (0..s.pages).map(|p| s.page_text(p)).collect()
}

#[test]
fn board_74_has_the_two_turning_points_and_the_solver_numbers() {
    let f = board("column_board74.bdl");
    let col = Column::build(&f);
    assert_eq!(col.headline, "3NT: a gift handed back");
    let t: Vec<(usize, Seat, Card)> = col.turns.iter().map(|t| (t.step.trick, t.step.seat, t.step.card)).collect();
    assert_eq!(t, vec![(2, SOUTH, Card::from_str("D2").unwrap()), (5, EAST, Card::from_str("D4").unwrap())]);
    assert!(col.turns.iter().all(|t| t.kind == Kind::Error));
    let hands = [0, 1, 2, 3].map(|s| Some(Hand { cards: f.hands[s].clone() }));
    for t in &col.turns {
        let (seat, cards) = dd_cards::card_tricks(&hands, &f.open.tricks, t.step.idx as i64, None).expect("solved");
        assert_eq!(seat, t.step.seat);
        let marks: Vec<_> = t.deal.marks.iter().filter(|m| m.seat == seat as usize && !m.note.is_empty()).collect();
        assert_eq!(marks.len(), cards.len(), "one number per card that could be played");
        for (c, v) in &cards {
            let m = marks.iter().find(|m| Card::from_str(&m.card.replace("10", "T")) == Some(*c)).expect("marked");
            assert_eq!(m.note, v.to_string(), "{} at trick {}", card_sym(*c), t.step.trick);
            let top = cards.iter().map(|x| x.1).max().unwrap();
            if *v == top {
                assert_eq!(m.style, CardStyle::Best);
            } else if *c == t.step.card {
                assert_eq!(m.style, CardStyle::Played);
            }
        }
        let rows = &t.deal.flow.as_ref().unwrap().rows;
        assert_eq!(rows.len(), 2);
        assert!(rows[0].nodes[0].title.contains(&card_sym(t.step.card)));
        assert_eq!(rows[0].nodes[1].title, format!("{} tricks for declarer", t.step.after));
        assert_eq!(rows[1].nodes[1].title, format!("{} tricks for declarer", t.step.before));
    }
    assert_eq!((col.turns[0].step.before, col.turns[0].step.after, col.turns[1].step.after), (8, 9, 8));
    assert!(col.turns[1].para.text.contains("the \u{2665}Q never takes a trick"), "{}", col.turns[1].para.text);
    let text = pdf_text(&f, &col);
    for want in ["3NT: a gift handed back", "Trick 2: the defence slips", "Trick 5: declarer slips", "The lesson", "The record", "no language model"] {
        assert!(text.contains(want), "{want:?} in the PDF");
    }
}

#[test]
fn board_807_names_the_ten_and_the_plan() {
    let f = board("column_board807.bdl");
    let col = Column::build(&f);
    assert_eq!(col.turns.len(), 1);
    let t = &col.turns[0];
    assert_eq!((t.step.trick, t.step.seat, t.step.card), (5, EAST, Card::from_str("HT").unwrap()));
    assert_eq!((t.step.before, t.step.after), (10, 9));
    assert!(col.setting.text.contains("needs ten tricks") && col.setting.text.contains("4\u{2660} down one"), "{}", col.setting.text);
    assert!(col.lesson.is_some());
}

#[test]
fn a_flawless_board_gets_its_key_decision() {
    let f0 = board("column_board807.bdl");
    let p = column::Play::of(&f0, &f0.open).unwrap();
    let st = column::steps(&p);
    let line = column::line_tricks(&p, 0, st[0].best()[0]);
    assert_eq!(line.len(), 13);
    let mut f = f0.clone();
    f.open.declarer_tricks = line.iter().filter(|t| t.winner.is_some_and(|w| seat_is_ns(w) == seat_is_ns(EAST))).count() as i64;
    f.open.tricks = line;
    let col = Column::build(&f);
    assert_eq!(col.turns.len(), 1, "one key decision");
    let t = &col.turns[0];
    assert_eq!(t.kind, Kind::Key);
    assert_eq!(t.step.before, t.step.after, "the card found was a best card");
    assert!(t.step.options.iter().any(|o| o.1 < t.step.options.iter().map(|x| x.1).max().unwrap()), "and another card would have cost");
    assert!(t.para.text.contains("found the"), "{}", t.para.text);
    assert!(t.heading.contains("the key decision"));
}

fn para(text: &str, facts: &[&str]) -> Para {
    Para { id: "p".into(), text: text.into(), facts: facts.iter().map(|s| s.to_string()).collect(), by_model: false, sentences: 3 }
}

#[test]
fn the_prose_check_refuses_what_the_facts_do_not_say() {
    let p = para("Trick 5, declarer on lead. Declarer led the \u{2665}10. Double dummy that cost a trick: declarer's ten tricks became nine, and 4\u{2660} went from making to failing.", &[]);
    assert!(check_prose("At trick 5 declarer led the \u{2665}10, and the ten tricks that were there became nine: 4\u{2660} now failed.", &p).is_ok());
    assert!(check_prose("Declarer led the \u{2665}10 instead of the \u{2663}A at trick 5.", &p).unwrap_err().contains("cards"));
    assert!(check_prose("At trick 6 declarer led the \u{2665}10.", &p).unwrap_err().contains("numbers"));
    assert!(check_prose("Declarer led the \u{2665}10 at trick 5 and missed a squeeze.", &p).unwrap_err().contains("techniques"));
    assert!(check_prose("As Morgan Smith would say, declarer led the \u{2665}10 at trick 5.", &p).is_err());
    assert!(check_prose("Trick 5. Declarer led the \u{2665}10. It cost a trick. Ten became nine.", &p).unwrap_err().contains("sentences"));
    assert!(check_prose("Declarer led the ace of clubs at trick 5.", &p).unwrap_err().contains("cards"));
}

#[test]
fn the_model_writes_only_what_passes_and_the_pdf_says_so() {
    let f = board("column_board807.bdl");
    let mut col = Column::build(&f);
    let n = col.paras().len();
    let setting = col.setting.text.clone();
    let point = col.turns[0].para.text.clone();
    let lesson = col.lesson.as_ref().unwrap().text.clone();
    let answer = serde_json::json!({"paragraphs": [
        {"id": "setting", "text": "East played 4\u{2660} and needed ten tricks after the \u{2666}K lead; the \u{2663}A was the key."},
        {"id": "point1", "text": "As Morgan said, the \u{2665}10 at trick 5 cost a trick."},
        {"id": "lesson", "text": lesson.clone()}
    ]});
    let asked = std::cell::Cell::new(0);
    let got = col.with_model(&f, "test stub", &|req| {
        asked.set(asked.get() + 1);
        assert!(req.prompt.contains("Paragraph \"setting\"") && req.prompt.contains(&point));
        Ok(answer.clone())
    });
    assert_eq!((asked.get(), got), (1, 1));
    assert_eq!(col.setting.text, setting, "the invented card is refused");
    assert_eq!(col.turns[0].para.text, point, "the name is refused");
    assert!(col.lesson.as_ref().unwrap().by_model);
    assert!(col.byline().contains(&format!("test stub wrote 1 of the {n} paragraphs")), "{}", col.byline());
    assert!(pdf_text(&f, &col).contains("test stub wrote 1 of the"));
    let mut col2 = Column::build(&f);
    assert_eq!(col2.with_model(&f, "test stub", &|_| Err("down".into())), 0);
    assert!(col2.writer.is_none() && col2.byline().contains("no language model"));
}

#[test]
fn with_no_model_set_nothing_is_asked() {
    let f = board("column_board807.bdl");
    let stub = biq_ui::fake_llm::serve(vec!["{\"paragraphs\": []}".into()], 0);
    let env = |k: &str| match k {
        "IQ_LLM_BASE_URL" => Some(stub.base_url.clone()),
        "SGW_LLM" => Some("none".to_string()),
        _ => None,
    };
    let cfg = iq_llm::Config::load_with(env);
    let col = biq_ui::annotate_ui::column_of(&f, Some(&cfg));
    assert!(col.writer.is_none());
    assert_eq!(stub.chats.load(std::sync::atomic::Ordering::SeqCst), 0, "no request with the setting none");
    let env = |k: &str| match k {
        "IQ_LLM_BASE_URL" => Some(stub.base_url.clone()),
        "SGW_LLM" => Some("local".to_string()),
        _ => None,
    };
    let cfg = iq_llm::Config::load_with(env);
    let col = biq_ui::annotate_ui::column_of(&f, Some(&cfg));
    assert_eq!(stub.chats.load(std::sync::atomic::Ordering::SeqCst), 1, "one request");
    assert!(col.writer.is_none() && col.paras().iter().all(|p| !p.by_model));
}
