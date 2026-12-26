// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod fake_llm;
use fake_llm::*;

use iq_llm::Config;
use serde_json::json;
use slint::{ComponentHandle, Model};
use std::time::{Duration, Instant};

#[test]
fn katago_makes_the_lines_and_the_model_only_describes_them() {
    let dir = std::env::temp_dir().join(format!("go_ui_lines_{}", std::process::id()));
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
    }
    go_ui::refresh(&win, &st);
    let m = win.get_menu();
    assert!((0..m.row_count()).filter_map(|i| m.row_data(i)).any(|e| e.id == go_ui::C_LINES as i32 && e.text.contains("Explain the engine's lines")));
    let mut a = st.borrow_mut();
    a.ask_lines();
    assert!(a.commentary.text.contains("has not analysed this position yet"), "{}", a.commentary.text);
    let id = a.game.current;
    let mut aj = json!({"rootInfo": {"scoreLead": 6.5, "winrate": 0.4, "visits": 100},
        "moveInfos": [
            {"move": "Q16", "pv": ["Q16", "D4", "Q4"], "scoreLead": 6.0, "winrate": 0.4, "order": 0, "visits": 50},
            {"move": "D16", "pv": ["D16", "Q4"], "scoreLead": 5.8, "winrate": 0.4, "order": 1, "visits": 30}]});
    a.game.tree.set_analysis(id, &mut aj, None, false, false, false).unwrap();
    let fake = serve(|p, _body, _| {
        if p.ends_with("/models") {
            return (200, models(&["m"]));
        }
        let ans = json!({"lines": [
            {"line": 1, "purpose": "Black takes a corner at Q16 and White answers in another corner at D4."},
            {"line": 2, "purpose": "Black should play K10 instead."}]});
        (200, reply(&ans.to_string()))
    });
    a.commentary.config = Some(Config { base_url: fake.base_url.clone(), model: Some("m".into()), timeout_secs: 5, ..Config::default() });
    a.ask_lines();
    assert_eq!(a.dialog, 7, "the lines show in the commentary window");
    assert!(a.commentary.text.contains("Line 1 (B+6.0): B Q16 W D4 B Q4\nBlack starts in the upper right corner at Q16."), "{}", a.commentary.text);
    assert!(a.lines_running());
    let end = Instant::now() + Duration::from_secs(20);
    while a.lines_running() {
        assert!(Instant::now() < end, "no answer");
        a.poll_commentary();
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(a.commentary.purposes[0].as_deref(), Some("Black takes a corner at Q16 and White answers in another corner at D4."));
    assert_eq!(a.commentary.purposes[1], None, "a point outside the line and a judgement are dropped");
    let t = a.commentary.text.clone();
    assert!(t.contains("Line 2 (B+5.8): B D16 W Q4\nBlack starts in the upper left corner at D16.") && t.contains("(computed)"), "{t}");
    assert!(!t.contains("K10"), "{t}");
    let body = fake.log.lock().unwrap().iter().map(|(_, b)| b.to_string()).collect::<Vec<_>>().join("\n");
    assert!(body.contains("Line 1: B Q16 W D4 B Q4") && body.contains("Do not suggest other moves"), "{body}");
}
