// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod fake_llm;
use fake_llm::*;

use go_ui::{App, MainWindow};
use i_slint_backend_testing::ElementHandle;
use iq_llm::Config;
use serde_json::{json, Value};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, Model};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const BUTTON: &str = "Language-model commentary on this game";

fn scratch() {
    let dir = std::path::PathBuf::from("/home/user/sgw/out").join(format!("go_ui_commentary_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
    }
}

fn setup() -> (MainWindow, Rc<RefCell<App>>) {
    scratch();
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    (win, st)
}

fn answer_for(body: &Value) -> Value {
    let ids = body["response_format"]["json_schema"]["schema"]["required"].as_array().cloned().unwrap_or_default();
    let mut o = serde_json::Map::new();
    for id in ids {
        let id = id.as_str().unwrap().to_string();
        let v = match id.as_str() {
            "turning_points" => json!(["Move 3 was the turning point."]),
            "lessons" => json!(["Keep your groups connected."]),
            _ => json!("Practise reading cuts."),
        };
        o.insert(id, v);
    }
    Value::Object(o)
}

fn server() -> Fake {
    serve(|p, body, _| {
        if p.ends_with("/models") {
            return (200, models(&["m"]));
        }
        sleep_ms(200);
        (200, reply(&answer_for(body).to_string()))
    })
}

fn cfg(url: &str) -> Config {
    Config { base_url: url.into(), timeout_secs: 5, ..Config::default() }
}

fn menu_entry(win: &MainWindow) -> (bool, String) {
    let m = win.get_menu();
    let e = (0..m.row_count()).filter_map(|i| m.row_data(i)).find(|e| e.id == go_ui::C_COMMENTARY as i32).expect("the commentary menu item");
    (e.enabled, e.text.to_string())
}

fn play_to_the_end(win: &MainWindow, st: &Rc<RefCell<App>>) {
    {
        let mut a = st.borrow_mut();
        assert!(a.play_at(3, 3));
        assert!(a.play_at(15, 15));
        assert!(a.play_at(15, 3));
        a.pass();
        a.pass();
    }
    go_ui::refresh(win, st);
}

fn click_text(win: &MainWindow, text: &str) {
    let el = ElementHandle::find_by_accessible_label(win, text).next().unwrap_or_else(|| panic!("no element {text:?}"));
    let (p, s) = (el.absolute_position(), el.size());
    let pos = LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: pos });
    win.window().dispatch_event(WindowEvent::PointerPressed { position: pos, button: PointerEventButton::Left });
    win.window().dispatch_event(WindowEvent::PointerReleased { position: pos, button: PointerEventButton::Left });
}

fn wait_for(win: &MainWindow, st: &Rc<RefCell<App>>, f: impl Fn(&str) -> bool) -> String {
    let t0 = Instant::now();
    loop {
        go_ui::tick(win, st);
        let t = win.get_dialog_text().to_string();
        if f(&t) {
            return t;
        }
        assert!(t0.elapsed() < Duration::from_secs(30), "no such text; now {t:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn chat_prompts(f: &Fake) -> Vec<String> {
    f.log
        .lock()
        .unwrap()
        .iter()
        .filter(|(p, _)| p.ends_with("chat/completions"))
        .map(|(_, b)| b["messages"].as_array().unwrap().iter().map(|m| m["content"].as_str().unwrap().to_string()).collect::<Vec<_>>().join("\n"))
        .collect()
}

#[test]
fn game_over_button_starts_a_request_with_the_moves_and_shows_the_answer() {
    let f = server();
    let (win, st) = setup();
    st.borrow_mut().commentary.config = Some(cfg(&f.base_url));
    assert!(!win.get_game_over(), "no panel before the game ends");
    play_to_the_end(&win, &st);
    assert!(win.get_game_over(), "the game-over panel is up");
    assert!(win.get_game_over_text().starts_with("Game over"));
    assert!(win.get_commentary_help().contains("language model"), "help line: {}", win.get_commentary_help());
    click_text(&win, BUTTON);
    assert_eq!(win.get_dialog(), 7, "the commentary window opens");
    assert!(win.get_dialog_text().starts_with("Asking the local language model..."), "{}", win.get_dialog_text());
    assert!(st.borrow().commentary_running(), "the window stays responsive: the request runs on a worker");
    let t = wait_for(&win, &st, |t| t.contains("Practice point"));
    assert!(t.contains("Move 3 was the turning point.") && t.contains("Keep your groups connected.") && t.contains("Practise reading cuts."), "{t}");
    assert_eq!(st.borrow().commentary.requests, 1);
    let sent = chat_prompts(&f);
    assert_eq!(sent.len(), 1);
    for want in ["19x19", "Move 1: Black plays D4", "Move 2: White plays Q16", "Move 3: Black plays Q4", "Move 4: White passes", "Move 5: Black passes", "Result:", "has not analysed"] {
        assert!(sent[0].contains(want), "request lacks {want:?}:\n{}", sent[0]);
    }
    assert!(!sent[0].to_lowercase().contains("katago"));
    win.invoke_dialog_cancel();
    assert_eq!(win.get_dialog(), 0);
}

#[test]
fn menu_item_is_disabled_without_moves_and_starts_a_request_with_them() {
    let f = server();
    let (win, st) = setup();
    st.borrow_mut().commentary.config = Some(cfg(&f.base_url));
    let (enabled, text) = menu_entry(&win);
    assert!(!enabled, "no moves: disabled");
    assert!(text.contains("commentary"), "{text}");
    win.invoke_menu_activated(go_ui::C_COMMENTARY as i32);
    assert_eq!(win.get_dialog(), 0, "disabled: nothing opens");
    assert_eq!(st.borrow().commentary.requests, 0);
    {
        let mut a = st.borrow_mut();
        a.play_at(3, 3);
        a.play_at(15, 15);
    }
    go_ui::refresh(&win, &st);
    assert!(menu_entry(&win).0, "with moves: enabled");
    assert!(!win.get_game_over(), "an unfinished game has no game-over panel, the menu item still works");
    win.invoke_menu_activated(go_ui::C_COMMENTARY as i32);
    assert_eq!(win.get_dialog(), 7);
    assert_eq!(st.borrow().commentary.requests, 1);
    let t = wait_for(&win, &st, |t| t.contains("Practice point"));
    assert!(t.contains("Turning points") && t.contains("Lessons"), "{t}");
    let sent = chat_prompts(&f);
    assert!(sent[0].contains("Move 2: White plays Q16") && sent[0].contains("the game is not finished"), "{}", sent[0]);
    win.invoke_dialog_cancel();
    assert_eq!(win.get_dialog(), 0);
}

#[test]
fn the_report_has_a_commentary_button_too() {
    let f = server();
    let (win, st) = setup();
    st.borrow_mut().commentary.config = Some(cfg(&f.base_url));
    play_to_the_end(&win, &st);
    win.invoke_menu_activated(go_ui::C_REPORT as i32);
    assert_eq!(win.get_dialog(), 6);
    let rows = win.get_form_rows();
    let i = (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().label.as_str() == BUTTON).expect("the report's commentary button");
    let help = (0..rows.row_count()).any(|i| rows.row_data(i).unwrap().label.contains("local language model"));
    assert!(help, "the report explains the button");
    win.invoke_form_action(i as i32 * 8);
    assert_eq!(win.get_dialog(), 7);
    assert_eq!(st.borrow().commentary.requests, 1);
    wait_for(&win, &st, |t| t.contains("Practice point"));
}

#[test]
fn a_dead_server_shows_a_clear_message_and_does_not_panic() {
    let (win, st) = setup();
    st.borrow_mut().commentary.config = Some(cfg("http://127.0.0.1:9/v1"));
    play_to_the_end(&win, &st);
    click_text(&win, BUTTON);
    assert_eq!(win.get_dialog(), 7);
    let t = wait_for(&win, &st, |t| t.contains("No local language model is running"));
    assert!(t.contains("127.0.0.1:9") && !t.contains("Asking"), "{t}");
    assert!(!st.borrow().commentary_running());
    win.invoke_dialog_cancel();
    assert_eq!(win.get_dialog(), 0);
    win.invoke_menu_activated(go_ui::C_COMMENTARY as i32);
    assert_eq!(st.borrow().commentary.requests, 2);
    wait_for(&win, &st, |t| t.contains("No local language model is running"));
}

#[test]
fn the_commentary_names_the_suite_wide_model_and_none_sends_nothing() {
    let (win, st) = setup();
    let cfg = Config::load_with(|k| if k == "SGW_LLM" { None } else { std::env::var(k).ok() });
    assert!(cfg.backend_from_setting);
    st.borrow_mut().commentary.config = Some(cfg);
    play_to_the_end(&win, &st);
    for (b, words) in [(iq_llm::Backend::Online, "Asks the online model to review"), (iq_llm::Backend::Local, "Asks the local language model on this PC"), (iq_llm::Backend::None, "No language model is in use")] {
        Config::save_backend(b).unwrap();
        go_ui::refresh(&win, &st);
        assert!(win.get_game_over());
        assert_eq!(st.borrow().commentary_backend(), b);
        let help = win.get_commentary_help().to_string();
        assert!(help.starts_with(words), "{b:?}: {help}");
        assert_eq!(help, go_ui::commentary_ui::help(b));
        st.borrow_mut().open_form(go_ui::forms::FormId::Report);
        let note = st.borrow().form.as_ref().unwrap().rows.iter().any(|r| r.text.starts_with(words) || r.label.starts_with(words));
        assert!(note, "{b:?}: the report says it too");
        st.borrow_mut().close_form();
    }
    go_ui::refresh(&win, &st);
    click_text(&win, BUTTON);
    assert_eq!(st.borrow().commentary.requests, 0, "nothing is sent");
    assert_eq!(win.get_dialog_text().as_str(), go_ui::commentary_ui::NONE);
}
