// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::helptext::{help_blocks, HelpBlock};
use poker::logic::{DecisionJournal, Json, SessionStats};
use poker::pystats::Num;
use poker::trainers::*;
use poker_ui::hub::Block;
use poker_ui::App;
use std::collections::VecDeque;

fn app() -> App {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home("poker_ui_hub_r2");
    });
    unsafe {
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let mut a = App::new(7);
    a.think_ms = 0;
    a.lan_beacon = false;
    a
}

fn doc(a: &mut App, id: usize) -> (Vec<Block>, Vec<(f32, bool)>) {
    a.open_hub(id);
    a.hub_view().unwrap().doc.expect("a page of blocks")
}

fn stats() -> Vec<(String, ClassStat)> {
    let st = |seen, played, won, lost, net: i64| ClassStat { hands_seen: seen, hands_played: played, hands_won: won, hands_lost: lost, net_cash: Num::I(net) };
    vec![("72o".into(), st(9, 4, 0, 4, -80)), ("AKs".into(), st(12, 8, 6, 2, 350)), ("QQ".into(), st(5, 5, 3, 2, 60)), ("T9s".into(), st(7, 0, 0, 0, 0)), ("KJo".into(), st(6, 3, 1, 2, 60))]
}

#[test]
fn hand_class_rows_are_the_text_rows() {
    let s = stats();
    let text = hand_class_table(&s, 20.0);
    let lines: Vec<&str> = text.lines().collect();
    let rows = hand_class_rows(&s, 20.0);
    assert_eq!(lines.len(), rows.len() + 2);
    assert_eq!(lines[0].split_whitespace().collect::<Vec<_>>(), HAND_CLASS_HEAD);
    for (l, r) in lines[2..].iter().zip(&rows) {
        assert_eq!(l.split_whitespace().collect::<Vec<_>>(), r.iter().map(String::as_str).collect::<Vec<_>>());
    }
    assert_eq!(rows.iter().map(|r| r[0].as_str()).collect::<Vec<_>>(), ["AKs", "QQ", "KJo", "T9s", "72o"]);
    assert_eq!(rows[0], ["AKs", "12", "6", "2", "+350", "+218.8"]);
    assert_eq!(rows[3][5], "+0.0");
}

#[test]
fn hand_class_page_has_its_columns() {
    let mut a = app();
    let (blocks, cols) = doc(&mut a, 151);
    assert_eq!(cols.len(), 6);
    assert!(cols[0].0 > 0.0 && !cols[0].1 && cols[5].1, "hand left, figures right");
    assert_eq!(blocks[0].kind, 6);
    assert_eq!(blocks[0].cells, HAND_CLASS_HEAD);
    assert_eq!(blocks.len(), 1);
    let mut script: VecDeque<String> = ["c", "c", "c", "c"].iter().map(|s| s.to_string()).collect();
    a.new_hand();
    a.play_script(&mut script);
    let (blocks, _) = doc(&mut a, 151);
    assert!(blocks.iter().skip(1).all(|b| b.kind == 7 && b.cells.len() == 6));
}

#[test]
fn calibration_page_figures_match_the_text() {
    let mut j = DecisionJournal::default();
    let empty = calibration_facts(&j);
    assert!(empty.is_none());
    assert!(calibration_body(&j).contains(CALIBRATION_EMPTY));
    for (p, r) in [(0.7, 1), (0.4, 0), (0.55, 1), (0.2, 0)] {
        j.record("", vec![("predicted_equity".into(), Json::Float(p)), ("result".into(), Json::Int(r))]);
    }
    let (n, brier, cal) = calibration_facts(&j).unwrap();
    let body = calibration_body(&j);
    assert!(body.contains(&format!("<b>Predictions:</b> {n}<br>")));
    assert!(body.contains(&format!("<b>Calibration score:</b> {brier}<br>")));
    assert!(body.contains(&format!("<b>Calibration:</b> {cal}%")));
    assert_eq!((n.as_str(), brier.as_str(), cal.as_str()), ("4", "0.1231", "50.7"));
}

#[test]
fn calibration_page_without_predictions_says_so() {
    let mut a = app();
    let (blocks, _) = doc(&mut a, 153);
    assert_eq!(blocks.len(), 1);
    assert_eq!((blocks[0].kind, blocks[0].cells[0].as_str()), (5, CALIBRATION_EMPTY));
}

#[test]
fn range_rows_are_the_text_lines() {
    let hist: Vec<String> = ["Alice raises to 60", "Bob folds", "Carol calls 60", "Dan checks", "Eve bets 40", "Frank posts blind"].iter().map(|s| s.to_string()).collect();
    let rows = range_narrowing_rows(&hist);
    let text = range_narrowing(&hist);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(rows.len(), 4);
    assert_eq!(lines.len(), 4);
    for ((act, pct, effect), l) in rows.iter().zip(&lines) {
        assert!(l.contains(&format!("  {act}  →  range ↓ to ~{pct}%")), "{l}");
        assert!(l.contains(effect));
    }
    assert_eq!(rows.iter().map(|r| r.1.as_str()).collect::<Vec<_>>(), ["25.0", "13.8", "13.1", "3.3"]);
    assert_eq!(range_narrowing(&[]), "(no actions in this hand to narrow)");
}

#[test]
fn range_page_has_heading_intro_and_table() {
    let mut a = app();
    let (blocks, cols) = doc(&mut a, 154);
    assert_eq!(blocks[0].cells[0], "Range-narrowing walkthrough — refine villain's range");
    assert!(blocks[1].cells[0].starts_with("Below is each meaningful action"));
    assert_eq!(blocks[2].cells[1], "(no actions in this hand to narrow)");
    assert!(cols.is_empty() || cols.len() == 4);
    a.new_hand();
    let mut script: VecDeque<String> = ["r10"].iter().map(|s| s.to_string()).collect();
    a.play_script(&mut script);
    let (blocks, cols) = doc(&mut a, 154);
    assert_eq!(cols.len(), 4);
    let head = blocks.iter().position(|b| b.kind == 6).expect("a table head after a raise");
    assert_eq!(blocks[head].cells, ["#", "Action", "Range after", "Effect"]);
    let rows: Vec<&Block> = blocks.iter().filter(|b| b.kind == 7).collect();
    assert!(!rows.is_empty());
    assert_eq!(rows[0].cells[0], "1");
    assert!(rows[0].cells[2].starts_with('~') && rows[0].cells[2].ends_with('%'));
}

#[test]
fn tilt_page_sections() {
    let mut st = SessionStats::new(0, 0.0, 0.0);
    let (score, msg, times) = tilt_parts(&st);
    assert_eq!(score, "0");
    assert_eq!(msg, "Need 12+ decisions for a baseline.");
    assert!(times.is_empty());
    for d in [2.1, 2.4, 1.8, 2.2, 2.0, 2.3, 1.9, 2.1, 5.8, 6.4, 7.1, 6.9, 7.4] {
        st.record_decision_time(d);
    }
    let (score, msg, times) = tilt_parts(&st);
    let text = tilt_text(&st);
    assert!(text.starts_with(&format!("Tilt score: {score}/100\n\n{msg}\n\n")));
    let quoted: Vec<String> = times.iter().map(|t| format!("'{t}'")).collect();
    assert!(text.ends_with(&format!("[{}]", quoted.join(", "))));
    assert_eq!(times.len(), 12);
    assert_eq!(times[0], "2.4s");
}

#[test]
fn tilt_page_title_has_no_chapter_and_the_blocks_are_there() {
    let mut a = app();
    a.open_hub(155);
    let v = a.hub_view().unwrap();
    assert_eq!(v.title, "Tilt Anatomy");
    let blocks = v.doc.unwrap().0;
    assert_eq!(blocks[0].cells, ["Tilt score", "0/100"]);
    assert_eq!(blocks[1].cells[1], "Need 12+ decisions for a baseline.");
    assert_eq!(blocks[2].cells[0], "Decision-time series, last 12");
}

#[test]
fn help_page_has_structure() {
    let blocks = help_blocks();
    assert_eq!(blocks[0], HelpBlock::Title("PokerIQ - Help".into()));
    let heads: Vec<&str> = blocks.iter().filter_map(|b| if let HelpBlock::Heading(h) = b { Some(h.as_str()) } else { None }).collect();
    assert_eq!(heads.len(), 7);
    assert!(heads[0].contains("Game Modes") && heads[1].contains("Keys") && heads[2].contains("Theory of Mind View"));
    let k = blocks.iter().position(|b| matches!(b, HelpBlock::Heading(h) if h.contains("Keys"))).unwrap();
    let next = blocks[k + 1..].iter().position(|b| matches!(b, HelpBlock::Heading(_))).unwrap() + k + 1;
    let rows: Vec<(&str, &str)> = blocks[k + 1..next].iter().filter_map(|b| if let HelpBlock::Row(a, d) = b { Some((a.as_str(), d.as_str())) } else { None }).collect();
    for (key, what) in [
        ("F", "fold"),
        ("C", "call"),
        ("R / B", "raise or bet"),
        ("Space", "check if free, else call"),
        ("Numpad 1-9 or F1-F9", "magnify that ninth of the window (on Theory of Mind: that pane); the same key, Esc or numpad Enter returns"),
        ("Ctrl+N", "new hand"),
        ("Ctrl+K", "command palette: every menu command, by typing part of its name"),
        ("?", "this help"),
    ] {
        assert!(rows.contains(&(key, what)), "missing {key:?}: {rows:?}");
    }
    assert!(rows.len() >= 15);
    for b in &blocks {
        let all = format!("{b:?}");
        assert!(!all.contains("<b>") && !all.contains("<li>") && !all.contains("&amp;"), "{all}");
    }
    let plain = poker::helptext::help_plain();
    for h in &heads {
        assert!(plain.contains(h), "{h}");
    }
}

#[test]
fn help_page_in_the_hub() {
    let mut a = app();
    let v = {
        a.open_hub(130);
        a.hub_view().unwrap()
    };
    assert_eq!(v.title, "Help - Poker");
    let (blocks, cols) = v.doc.unwrap();
    assert_eq!(cols.len(), 2);
    assert!(blocks.iter().any(|b| b.kind == 3 && b.cells == ["Ctrl+N", "new hand"]) || blocks.iter().any(|b| b.kind == 3 && b.cells[0].starts_with("Ctrl+1")));
    assert!(blocks.iter().filter(|b| b.kind == 1).count() == 8);
    assert!(blocks.iter().any(|b| b.kind == 1 && b.cells == ["All commands and their keys"]));
}
