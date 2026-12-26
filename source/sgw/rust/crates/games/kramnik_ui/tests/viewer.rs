// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use common::{app_with_engines, wait_for};
use kramnik::viewer::Cursor;

fn cur(a: &kramnik_ui::App) -> Cursor {
    a.dlg.viewer.as_ref().expect("the viewer is open").cur
}

#[test]
fn a_saved_game_opens_in_the_viewer_and_the_player_plays_an_own_line() {
    let (mut a, _dir) = app_with_engines("viewer");
    a.open_viewer_any();
    assert!(!a.viewer_active());
    assert!(a.note.contains("needs a game with moves"), "{}", a.note);
    let pgn = "[Event \"Casual\"]\n[White \"A\"]\n[Black \"B\"]\n\n1. e4 e5 2. Nf3 Nc6 3. Bc4 Nf6 *\n";
    assert_eq!(a.load_pgn_text(pgn), None);
    assert!(a.game.over.is_none() && a.game.history.len() == 6);
    let bar = a.menu_bar();
    let entry = bar.iter().filter_map(|t| t.submenu.as_ref()).flatten().find(|n| n.text.contains("Game viewer")).expect("the menu entry");
    assert!(entry.enabled);
    a.open_viewer_any();
    wait_for(&mut a, 150, "the analysis and the viewer", |a| a.viewer_active());
    assert_eq!(a.dlg.viewer.as_ref().unwrap().v.len(), 6);
    assert_eq!(cur(&a), Cursor::Main(0));
    a.viewer_next();
    assert_eq!(cur(&a), Cursor::Main(1));
    assert_eq!(a.review, Some(1), "the main board keeps pace");
    a.viewer_graph(100.0, 100.0);
    assert_eq!(cur(&a), Cursor::Main(6));
    a.viewer_graph(0.0, 100.0);
    assert_eq!(cur(&a), Cursor::Main(0));
    a.viewer_graph(100.0, 100.0);
    a.viewer_square(51);
    assert_eq!(a.dlg.viewer.as_ref().unwrap().sel, Some(51), "the pawn is picked up");
    a.viewer_square(35);
    assert_eq!(cur(&a), Cursor::Own(1));
    assert_eq!(a.dlg.viewer.as_ref().unwrap().v.own.as_ref().unwrap().texts, vec!["4. d4"]);
    a.viewer_leave();
    assert_eq!(cur(&a), Cursor::Main(6), "one step back to where the line branched");
    a.viewer_square(30);
    assert_eq!(a.dlg.viewer.as_ref().unwrap().sel, None);
    a.viewer_first();
    a.viewer_cursor_toggle();
    assert!(a.viewer_cursor_on());
    assert_eq!(a.dlg.viewer.as_ref().unwrap().cursor, Some(48));
    a.viewer_cursor_pick();
    a.viewer_cursor_step(0, -1);
    a.viewer_cursor_step(0, -1);
    a.viewer_cursor_pick();
    assert_eq!(cur(&a), Cursor::Own(1));
    assert_eq!(a.dlg.viewer.as_ref().unwrap().v.own.as_ref().unwrap().texts, vec!["1. a4"]);
    a.viewer_leave();
    a.viewer_cursor_step(4, 2);
    a.viewer_cursor_pick();
    a.viewer_cursor_step(0, -2);
    a.viewer_cursor_pick();
    assert_eq!(cur(&a), Cursor::Main(1));
    a.viewer_cursor_toggle();
    assert!(!a.viewer_cursor_on());
    a.viewer_next_marked();
    a.viewer_prev_marked();
    assert!(matches!(cur(&a), Cursor::Main(p) if p <= 6));
}

#[test]
fn the_engine_plays_both_sides_on_from_the_viewer_and_auto_play_stops() {
    let (mut a, _dir) = app_with_engines("viewer_engine");
    let pgn = "[Event \"Casual\"]\n[White \"A\"]\n[Black \"B\"]\n\n1. e4 e5 2. Nf3 Nc6 *\n";
    assert_eq!(a.load_pgn_text(pgn), None);
    a.open_viewer_any();
    wait_for(&mut a, 150, "the analysis and the viewer", |a| a.viewer_active());
    {
        let s = a.dlg.viewer.as_mut().unwrap();
        s.nodes = 20_000;
        s.pause_ms = 0;
    }
    a.viewer_last();
    a.viewer_engine_move();
    assert!(a.dlg.viewer.as_ref().unwrap().engine_busy());
    wait_for(&mut a, 60, "the engine's move", |a| !a.dlg.viewer.as_ref().unwrap().engine_busy());
    assert_eq!(cur(&a), Cursor::Own(1));
    let s = a.dlg.viewer.as_ref().unwrap();
    assert!(s.status.starts_with("The engine played "), "{}", s.status);
    assert!(!s.v.own.as_ref().unwrap().engine[0].is_empty(), "the move is marked with its score");
    a.viewer_auto_toggle();
    assert!(a.viewer_auto_on());
    wait_for(&mut a, 120, "four more engine moves", |a| matches!(cur(a), Cursor::Own(k) if k >= 5) || !a.viewer_auto_on());
    a.viewer_auto_toggle();
    assert!(!a.viewer_auto_on());
    let Cursor::Own(k) = cur(&a) else { panic!("in the own line: {:?}", cur(&a)) };
    assert!(k >= 5, "auto-play went on: {k}");
    let o = a.dlg.viewer.as_ref().unwrap().v.own.clone().unwrap();
    assert!(o.engine.iter().all(|e| !e.is_empty()), "every move is the engine's: {:?}", o.engine);
    assert!(a.dlg.viewer.as_ref().unwrap().v.position(Cursor::Own(o.ucis.len())).is_some());
    a.viewer_back();
    a.viewer_back();
    assert_eq!(cur(&a), Cursor::Own(k - 2));
    a.viewer_engine_move();
    wait_for(&mut a, 60, "the engine's move", |a| !a.dlg.viewer.as_ref().unwrap().engine_busy());
    assert_eq!(cur(&a), Cursor::Own(k - 1));
    a.viewer_auto_toggle();
    a.viewer_back();
    assert!(!a.viewer_auto_on());
    assert!(!a.dlg.viewer.as_ref().unwrap().engine_busy());
    a.viewer_leave();
    assert_eq!(cur(&a), Cursor::Main(4));
    a.close_viewer();
    assert!(!a.viewer_active());
}

fn fake_llm(content: String) -> (String, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    use std::io::{Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://127.0.0.1:{}/v1", l.local_addr().unwrap().port());
    let log = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
    let lg = log.clone();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            let mut buf = vec![];
            let mut tmp = [0u8; 8192];
            loop {
                let n = s.read(&mut tmp).unwrap_or(0);
                buf.extend_from_slice(&tmp[..n]);
                let text = String::from_utf8_lossy(&buf).to_string();
                if let Some(h) = text.find("\r\n\r\n") {
                    let len = text[..h].lines().find_map(|x| x.to_ascii_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse::<usize>().unwrap())).unwrap_or(0);
                    if buf.len() >= h + 4 + len || n == 0 {
                        lg.lock().unwrap().push(text[h + 4..].to_string());
                        break;
                    }
                }
                if n == 0 {
                    break;
                }
            }
            let body = serde_json::json!({"choices": [{"message": {"role": "assistant", "content": content}, "finish_reason": "stop"}]}).to_string();
            let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        }
    });
    (url, log)
}

#[test]
fn the_engine_makes_the_lines_and_the_model_only_describes_them() {
    let (mut a, _dir) = app_with_engines("viewer_explain");
    let pgn = "[Event \"Casual\"]\n[White \"A\"]\n[Black \"B\"]\n\n1. e4 e5 2. Nf3 Nc6 *\n";
    assert_eq!(a.load_pgn_text(pgn), None);
    a.open_viewer_any();
    wait_for(&mut a, 150, "the analysis and the viewer", |a| a.viewer_active());
    a.dlg.viewer.as_mut().unwrap().nodes = 20_000;
    let answer = serde_json::json!({"lines": [
        {"line": 1, "purpose": "It brings another piece into play and adds pressure in the centre."},
        {"line": 2, "purpose": "White should play Qh5 instead."}
    ]});
    let (url, log) = fake_llm(answer.to_string());
    a.dlg.llm = Some(iq_llm::Config { base_url: url, model: Some("stub".into()), timeout_secs: 20, ..iq_llm::Config::default() });
    a.viewer_last();
    a.viewer_explain();
    let done = |a: &kramnik_ui::App| a.dlg.viewer.as_ref().unwrap().explain.as_ref().is_some_and(|e| !e.waiting());
    wait_for(&mut a, 60, "the lines and their descriptions", done);
    let ex = a.dlg.viewer.as_ref().unwrap().explain.as_ref().unwrap();
    assert_eq!(ex.at, Cursor::Main(4));
    assert!(ex.lines.len() >= 2, "{:?}", ex.lines.len());
    assert!(ex.lines[0].texts[0].starts_with("3. "), "{:?}", ex.lines[0].texts);
    assert_eq!(ex.purposes[0].as_deref(), Some("It brings another piece into play and adds pressure in the centre."));
    assert_eq!(ex.purposes[1], None, "a move outside the line and a judgement are dropped");
    let text = ex.text();
    assert!(text.contains("Line 1 (") && text.contains("(computed)"), "{text}");
    assert!(!text.contains("Qh5"), "{text}");
    let body = log.lock().unwrap().join("\n");
    assert!(body.contains("Line 1: 3. ") && body.contains("Move 1, 3. "), "{body}");
    assert!(body.contains("Do not suggest other moves"), "{body}");
    a.viewer_back();
    a.viewer_next();
    assert!(a.dlg.viewer.as_ref().unwrap().explain.as_ref().is_some_and(|e| e.at == Cursor::Main(4)));
    a.dlg.llm = Some(iq_llm::Config { base_url: "http://127.0.0.1:9/v1".into(), model: Some("stub".into()), timeout_secs: 5, ..iq_llm::Config::default() });
    a.viewer_first();
    a.viewer_explain();
    wait_for(&mut a, 60, "the lines without a model", |a| a.dlg.viewer.as_ref().unwrap().explain.as_ref().is_some_and(|e| e.at == Cursor::Main(0) && !e.waiting()));
    let ex = a.dlg.viewer.as_ref().unwrap().explain.as_ref().unwrap();
    assert_eq!(ex.at, Cursor::Main(0));
    assert!(ex.purposes.iter().all(|p| p.is_none()));
    let text = ex.text();
    assert!(text.contains("starts with") && !text.contains("(computed)"), "{text}");
    assert!(text.contains("No local language model is running"), "{text}");
}

#[test]
fn the_engine_plays_the_only_good_self_capture_and_the_pgn_keeps_it() {
    let (mut a, _dir) = app_with_engines("viewer_selfcap");
    a.set_fen("N6k/6pp/8/6B1/4B3/5p2/7q/R3K3 w - - 0 1").unwrap();
    for t in ["g5h6", "h2g2"] {
        assert!(a.play_token(t), "{t}");
    }
    a.open_viewer_any();
    wait_for(&mut a, 150, "the analysis and the viewer", |a| a.viewer_active());
    {
        let s = a.dlg.viewer.as_mut().unwrap();
        s.nodes = 20_000;
        s.pause_ms = 0;
    }
    a.viewer_last();
    a.viewer_engine_move();
    wait_for(&mut a, 60, "the engine's move", |a| !a.dlg.viewer.as_ref().unwrap().engine_busy());
    assert_eq!(cur(&a), Cursor::Own(1));
    let o = a.dlg.viewer.as_ref().unwrap().v.own.clone().unwrap();
    assert_eq!(o.ucis, vec!["a1a8"], "the self-capture");
    assert_eq!(o.texts, vec!["2. Rxa8#"]);
    assert_eq!(o.selfcaps, vec![true]);
    assert_eq!(o.engine, vec!["+M1"]);
    assert!(a.dlg.viewer.as_ref().unwrap().status.contains("Rxa8#"), "{}", a.dlg.viewer.as_ref().unwrap().status);
    let text = a.save_pgn_text();
    assert!(text.contains("[FEN \"N6k/6pp/8/6B1/4B3/5p2/7q/R3K3 w - - 0 1\"]"), "{text}");
    assert!(text.contains("( {Own line} 1... Qg2 2. Rxa8# {engine +M1} )"), "{text}");
    a.close_viewer();
    assert_eq!(a.save_pgn_text(), text);
    a.set_fen("N6k/6pp/8/6B1/4B3/5p2/7q/R3K3 w - - 0 1").unwrap();
    assert!(a.play_token("g5h6") && a.play_token("h2g2"));
    assert!(a.kept_line_fits().is_some(), "the same game: the line still fits");
    a.load_pgn_text("[Event \"x\"]\n\n1. e4 e5 *\n");
    assert!(a.kept_line_fits().is_none() && !a.save_pgn_text().contains('('));
    assert_eq!(a.load_pgn_text(&text), None);
    assert_eq!(a.game.history.len(), 2);
    assert!(a.kept_line_fits().is_some());
    a.open_viewer_any();
    wait_for(&mut a, 150, "the analysis and the viewer", |a| a.viewer_active());
    let s = a.dlg.viewer.as_ref().unwrap();
    assert_eq!(s.v.own.as_ref(), Some(&o), "the own line is back, the engine's move marked");
    a.close_viewer();
}
