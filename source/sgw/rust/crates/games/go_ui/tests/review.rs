// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod fake_llm;
use fake_llm::*;

use go::sgf::{Colour, Move};
use go_ui::{App, MainWindow};
use iq_llm::Config;
use serde_json::{json, Value};
use slint::{ComponentHandle, LogicalSize};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

const PO_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/go_teaching_annotated_7x7.sgf");

fn setup(tag: &str) -> (MainWindow, Rc<RefCell<App>>, PathBuf) {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), Into::into);
    let home = base.join(format!("go_review_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", home.join("config"));
        std::env::set_var("XDG_DATA_HOME", home.join("data"));
        std::env::set_var("SGW_PLAYER_DIR", home.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::remove_var("GO_SGF_DIR");
        std::env::set_var("GO_ANNOTATED_IDEAS", "0");
    }
    static INIT: std::sync::Once = std::sync::Once::new();
    INIT.call_once(i_slint_backend_testing::init_no_event_loop);
    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    go_ui::refresh(&win, &st);
    (win, st, home.join("player").join("Go"))
}

fn key(win: &MainWindow, t: &str, ctrl: bool, shift: bool) {
    win.invoke_key(t.into(), ctrl, false, shift, false, false, false);
}

fn note(win: &MainWindow) -> String {
    win.get_review_note().to_string()
}

fn analyse(a: &mut App, id: usize, lead: f64, pv: &[&str]) {
    let wr = 1.0 / (1.0 + (-lead / 5.0).exp());
    let mut aj = json!({"rootInfo": {"scoreLead": lead, "winrate": wr, "visits": 100},
        "moveInfos": [{"move": pv[0], "pv": pv, "scoreLead": lead, "winrate": wr, "order": 0, "visits": 80}]});
    a.game.tree.set_analysis(id, &mut aj, None, false, false, false).unwrap();
}

fn files(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

fn pdf_text(p: &Path) -> String {
    let s = iq_report::check::check(&std::fs::read(p).unwrap()).expect("valid pdf");
    (0..s.pages).map(|i| s.page_text(i)).collect()
}

#[test]
fn save_with_annotations_and_replay() {
    replay_of_the_po_annotated_teaching_game();
    two_player_game_saved_from_the_panel_with_the_review_then_replayed();
    a_review_asked_before_saving_goes_into_the_first_files_and_a_teaching_branch_is_a_key_moment();
    the_po_game_saved_again_with_a_review_has_diagrams_and_notes_in_the_pdf();
}

fn replay_of_the_po_annotated_teaching_game() {
    let (win, st, _) = setup("po");
    assert!(st.borrow_mut().replay_file(&PathBuf::from(PO_FILE)));
    go_ui::refresh(&win, &st);
    assert_eq!(win.get_info_tab(), 0);
    assert!(win.get_review_on() && win.get_review_note_on());
    assert!(note(&win).starts_with("Human (Teaching Game) (Black) v AI"), "{}", note(&win));
    assert!(win.get_review_keys());
    assert_eq!(st.borrow().key_moments().len(), 8, "the eight key moments of the file");
    key(&win, "j", false, false);
    assert!(note(&win).starts_with("Move 3: Black E5") && note(&win).contains("Key moment"), "{}", note(&win));
    assert!(st.borrow().status.contains("Key moment 1 of 8"), "{}", st.borrow().status);
    assert_eq!(win.get_review_var(), 1);
    assert_eq!(win.get_review_var_text(), "Engine's line (V)");
    key(&win, "v", false, false);
    assert!(note(&win).starts_with("The engine's line instead of move 3 (Black E5)"), "{}", note(&win));
    assert_eq!(win.get_review_var(), 2);
    assert_eq!(win.get_review_var_text(), "Back to the game (V)");
    st.borrow_mut().nav(1);
    go_ui::refresh(&win, &st);
    assert!(note(&win).starts_with("The engine's line, move 2: White D3"), "{}", note(&win));
    key(&win, "v", false, false);
    assert!(note(&win).starts_with("Move 3: Black E5"), "{}", note(&win));
    st.borrow_mut().nav(1);
    go_ui::refresh(&win, &st);
    assert!(note(&win).starts_with("Move 4: White D3"), "{}", note(&win));
    key(&win, "j", false, true);
    assert!(note(&win).starts_with("Move 3:"), "{}", note(&win));
    key(&win, "j", false, true);
    assert!(st.borrow().status.contains("No earlier key moment"), "{}", st.borrow().status);
    let mut seen = vec![];
    for _ in 0..8 {
        key(&win, "j", false, false);
        let n = note(&win);
        seen.push(n.split(':').next().unwrap_or("").to_string());
    }
    assert_eq!(seen[..4], ["Move 7", "Move 8", "Move 10", "Move 19"], "{seen:?}");
    assert!(st.borrow().status.contains("No later key moment"), "{}", st.borrow().status);
    let before = st.borrow().game.current;
    go_ui::padlayer::run(&win, &st, vec![("p1".into(), "lt".into(), false)]);
    assert_ne!(st.borrow().game.current, before, "LT steps back");
    for label in ["Save with variations (SGF + PDF)", "Open saved game / Replay", "Key moment (J) >", "< Key moment (Shift+J)"] {
        assert!(i_slint_backend_testing::ElementHandle::find_by_accessible_label(&win, label).count() >= 1, "{label}");
    }
    let ids: Vec<String> = go_ui::padlayer::review_points(&win).into_iter().map(|p| p.id).collect();
    assert!(ids.contains(&"rv3".to_string()) && ids.contains(&"rv4".to_string()) && ids.contains(&"rv1".to_string()), "{ids:?}");
    st.borrow_mut().save_annotated(false);
    assert!(st.borrow().status.contains("saved already"), "{}", st.borrow().status);
}

fn two_player_game_saved_from_the_panel_with_the_review_then_replayed() {
    let (win, st, go_dir) = setup("pvp");
    let fake = serve(|p, body, _| {
        if p.ends_with("/models") {
            return (200, models(&["m"]));
        }
        let ids = body["response_format"]["json_schema"]["schema"]["required"].as_array().cloned().unwrap_or_default();
        let mut o = serde_json::Map::new();
        for id in ids {
            let id = id.as_str().unwrap().to_string();
            let v = match id.as_str() {
                "summary" => json!("Black led until move 1 lost three points; White kept the lead."),
                "turning_points" => json!(["Move 1 at K10 gave away the corner.", "The game had no other turning point."]),
                "lessons" => json!(["Take the big corners first."]),
                _ => json!("Practise the opening corners."),
            };
            o.insert(id, v);
        }
        (200, reply(&Value::Object(o).to_string()))
    });
    {
        let mut a = st.borrow_mut();
        a.commentary.config = Some(Config { base_url: fake.base_url.clone(), timeout_secs: 5, ..Config::default() });
        assert!(!a.players[0].ai && !a.players[1].ai);
        analyse(&mut a, 0, 0.0, &["Q16", "D16", "Q4"]);
        for (k, (mv, c, lead)) in [("K10", Colour::B, -3.0), ("D4", Colour::W, -3.2), ("Q16", Colour::B, -2.9)].into_iter().enumerate() {
            let id = a.game.play(Move::from_gtp(mv, c).unwrap(), false).unwrap();
            analyse(&mut a, id, lead, if k == 0 { &["Q16", "D16"] } else { &["C16", "Q4"] });
        }
        let cur = a.game.current;
        a.game.end_states.insert(cur, "W+R".into());
    }
    go_ui::refresh(&win, &st);
    assert!(win.get_game_over() && win.get_review_on(), "the panel and the card show at the end");
    win.invoke_save_game_clicked();
    let names = files(&go_dir);
    assert_eq!(names.len(), 2, "{names:?}");
    let (pdf, sgf) = (go_dir.join(&names[0]), go_dir.join(&names[1]));
    assert!(st.borrow().status.contains(&go_dir.display().to_string()), "{}", st.borrow().status);
    assert!(win.get_review_saved().contains(names[1].as_str()), "{}", win.get_review_saved());
    assert!(!std::fs::read_to_string(&sgf).unwrap().contains("Review by the"));
    win.invoke_commentary_clicked();
    let t0 = Instant::now();
    while st.borrow().commentary_running() {
        assert!(t0.elapsed() < Duration::from_secs(20), "no answer");
        go_ui::tick(&win, &st);
        std::thread::sleep(Duration::from_millis(10));
    }
    let text = std::fs::read_to_string(&sgf).unwrap();
    assert!(text.contains("Review by the local model:\nBlack led until move 1"), "{text}");
    assert!(text.contains("Lesson 1: Take the big corners first.") && text.contains("Practice point: Practise the opening corners."), "{text}");
    assert!(text.contains("Turning point (local model): Move 1 at K10 gave away the corner."), "{text}");
    assert!(text.contains("Turning point: The game had no other turning point."), "a turning point without a move stays at the root: {text}");
    let pdf_t = pdf_text(&pdf);
    assert!(pdf_t.contains("Review by the local model") && pdf_t.contains("Turning point"), "{pdf_t}");
    assert!(st.borrow().status.contains("Added the language model's review"), "{}", st.borrow().status);
    let log = fake.log.lock().unwrap().clone();
    let body = log.iter().find(|(p, _)| p.ends_with("/chat/completions")).map(|(_, b)| b.to_string()).unwrap_or_default();
    assert!(body.contains("SCORE CURVE") && body.contains("1 W+3.0, 2 W+3.2, 3 W+2.9"), "{body}");
    win.invoke_dialog_cancel();
    assert_eq!(win.get_dialog(), 0);
    win.invoke_replay_clicked();
    go_ui::refresh(&win, &st);
    assert_eq!(st.borrow().annot.replaying.as_deref(), Some(sgf.as_path()));
    assert!(note(&win).contains("Review by the local model"), "{}", note(&win));
    key(&win, "j", false, false);
    assert!(note(&win).starts_with("Move 1: Black K10") && note(&win).contains("Turning point (local model)"), "{}", note(&win));
    key(&win, "v", false, false);
    assert!(note(&win).starts_with("The engine's line instead of move 1"), "{}", note(&win));
    win.invoke_replay_clicked();
    assert_eq!(win.get_dialog(), 2, "the Load dialog");
}

fn a_review_asked_before_saving_goes_into_the_first_files_and_a_teaching_branch_is_a_key_moment() {
    let (win, st, go_dir) = setup("first");
    {
        let mut a = st.borrow_mut();
        a.play_at(3, 3);
        a.play_at(15, 15);
        let undone = a.game.current;
        a.nav(-1);
        a.play_at(15, 3);
        a.game.tree.nodes[undone].auto_undo = Some(true);
        let line = a.main_line();
        assert_eq!(line.len(), 3);
        assert_eq!(line[2], a.game.current, "the game goes on with the move played after the undo");
        let review = go::annotated::Review { summary: "Even game.".into(), turning_points: vec!["Move 2 settled it.".into()], lessons: vec![], practice: "Count.".into(), writer: "online model".into() };
        let key = go::annotated::line_key(&a.game.tree, a.game.current);
        a.commentary.review = Some((key, review));
        let cur = a.game.current;
        a.game.end_states.insert(cur, "B+R".into());
    }
    go_ui::refresh(&win, &st);
    let keys = st.borrow().key_moments();
    assert_eq!(keys.len(), 1);
    key(&win, "e", true, false);
    let names = files(&go_dir);
    assert_eq!(names.len(), 2, "{names:?}");
    let text = std::fs::read_to_string(go_dir.join(&names[1])).unwrap();
    assert!(text.contains("Review by the online model:\nEven game.") && text.contains("Turning point (online model): Move 2 settled it."), "{text}");
    assert!(st.borrow().status.starts_with("Saved with the language model's review"), "{}", st.borrow().status);
    assert!(text.contains(";W[pp]C[Move 2: White Q4") && !text.contains("W[pd]"), "the game line, not the undone move: {text}");
    st.borrow_mut().goto(keys[0]);
    go_ui::refresh(&win, &st);
    assert_eq!(win.get_review_var_text(), "Other line (V)");
}

fn lead_after(text: &str, head: &str) -> Option<f64> {
    let rest = &text[text.find(head)? + head.len()..];
    let tok: String = rest.trim_start().chars().take_while(|c| !c.is_whitespace() && *c != ';' && *c != ',').collect();
    let tok = tok.trim_end_matches('.');
    let (side, v) = tok.split_once('+')?;
    let v: f64 = v.parse().ok()?;
    Some(if side == "W" { -v } else { v })
}

fn put_back_the_figures(a: &mut App) {
    let line = a.main_line();
    for (i, &n) in line.iter().enumerate() {
        let t = &a.game.tree;
        let lead = lead_after(&t.node(n).note, "score lead").unwrap_or(0.0);
        let (pv, pv_lead): (Vec<String>, f64) = match line.get(i + 1) {
            Some(&nx) => match t.node(n).children.get(1) {
                Some(&sib) => {
                    let mut pv = vec![];
                    let mut k = Some(sib);
                    while let Some(id) = k {
                        if let Ok(Some(m)) = t.single_move(id) {
                            pv.push(m.gtp());
                        }
                        k = t.node(id).children.first().copied();
                    }
                    (pv, lead_after(&t.node(sib).note, "after the engine's line:").unwrap_or(lead))
                }
                None => (vec![t.single_move(nx).ok().flatten().map(|m| m.gtp()).unwrap_or_default()], lead_after(&t.node(nx).note, "score lead").unwrap_or(lead)),
            },
            None => (vec!["pass".into()], lead),
        };
        let wr = |l: f64| 1.0 / (1.0 + (-l / 2.0).exp());
        let mut aj = json!({"rootInfo": {"scoreLead": lead, "winrate": wr(lead), "visits": 100},
            "moveInfos": [{"move": pv[0], "pv": pv, "scoreLead": pv_lead, "winrate": wr(pv_lead), "order": 0, "visits": 80}]});
        a.game.tree.set_analysis(n, &mut aj, None, false, false, false).unwrap();
    }
}

fn the_po_game_saved_again_with_a_review_has_diagrams_and_notes_in_the_pdf() {
    let (win, st, go_dir) = setup("pdf");
    {
        let mut a = st.borrow_mut();
        assert!(a.replay_file(&PathBuf::from(PO_FILE)));
        put_back_the_figures(&mut a);
        a.annot.replaying = None;
        let review = go::annotated::Review {
            summary: "Black lost the lead at move 3 and won it back when White's move 10 left the lower side weak.".into(),
            turning_points: vec!["Move 3 at E5 let White take the lower side.".into(), "Move 10 at D1 gave Black the lead for good.".into()],
            lessons: vec!["Defend the corner before reaching out.".into(), "Count before the endgame.".into()],
            practice: "Replay moves 3 to 10 and read the cut at D2.".into(),
            writer: "online model".into(),
        };
        let key = go::annotated::line_key(&a.game.tree, a.game.current);
        a.commentary.review = Some((key, review));
        a.save_annotated(false);
    }
    go_ui::refresh(&win, &st);
    let names = files(&go_dir);
    assert_eq!(names.len(), 2, "{names:?} {}", st.borrow().status);
    let pdf = go_dir.join(&names[0]);
    let text = pdf_text(&pdf);
    for want in ["Review by the online model", "Lesson 1: Defend the corner", "Practice point: Replay moves 3 to 10", "Move 3 at E5 let White take the lower side", "The engine's line instead of move 3"] {
        assert!(text.contains(want), "{want}: {text}");
    }
    let s = iq_report::check::check(&std::fs::read(&pdf).unwrap()).unwrap();
    assert!(s.pages >= 3, "{} pages", s.pages);
    let sgf = std::fs::read_to_string(go_dir.join(&names[1])).unwrap();
    assert_eq!(sgf.matches("Move 3: Black E5").count(), 1, "the old comments are not repeated inside the new ones");
    assert!(sgf.contains("Turning point (online model): Move 10 at D1"), "{sgf}");
    if let Some(out) = std::env::var_os("GO_REVIEW_OUT") {
        let _ = std::fs::copy(&pdf, Path::new(&out).join("po_game_with_review.pdf"));
        let _ = std::fs::copy(go_dir.join(&names[1]), Path::new(&out).join("po_game_with_review.sgf"));
    }
}
