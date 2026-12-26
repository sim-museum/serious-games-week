// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use i_slint_backend_testing::ElementHandle;
use iq_pad::dev::PadEvent;
use iq_sgwplay::pads::PadInfo;
use slint::{ComponentHandle, Model};

const BANNED: [&str; 4] = ["More player", "more player", "another player", "+ A player"];

fn words(v: &iq_sgwplay::lobby::LobbyView) -> String {
    let rows: Vec<String> = v.rows.iter().zip(&v.name_states).filter(|(_, s)| **s != -2).map(|(r, _)| format!("{} {}", r.seat, r.who)).collect();
    let extras: Vec<String> = v.extras.iter().zip(&v.extra_name_states).filter(|(_, s)| **s != -2).map(|(r, _)| format!("{} {}", r.seat, r.who)).collect();
    format!("{} | {} | {} | {:?} | {} | {} | {} | {} | {} | {} | {:?} | {:?}", v.title, v.head, v.mode_words, v.modes, v.hint, v.trouble, v.pad_seen, v.layout_text, v.tell, v.ok_why, rows, extras)
}

fn buttons_fit(win: &poker_ui::MainWindow, labels: &[&str], what: &str) {
    let size = win.window().size().to_logical(win.window().scale_factor());
    let mut seen = 0;
    for l in labels {
        for e in ElementHandle::find_by_accessible_label(win, l).filter(|e| e.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::Button)) {
            let (p, s) = (e.absolute_position(), e.size());
            if s.width < 1.0 || s.height < 1.0 {
                continue;
            }
            seen += 1;
            assert!(p.x >= 0.0 && p.y >= 0.0 && p.x + s.width <= size.width + 0.5 && p.y + s.height <= size.height + 0.5, "{what}: {l} at ({}, {}) {}x{} is cut off in {}x{}", p.x, p.y, s.width, s.height, size.width, size.height);
        }
    }
    assert!(seen > 0, "{what}: none of {labels:?} shown");
}

#[test]
fn poker_setup_then_join_and_host_stay_simple() {
    unsafe {
        iq_common::test_support::scratch_home("poker_ui_first_screens");
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_SCREENS", "2");
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
    }
    let (w, hh) = (1280u32, 800u32);
    let sw = poker_ui::shot::install(w, hh);
    let (win, st) = poker_ui::build_seeded(7);
    win.window().set_size(slint::PhysicalSize::new(w, hh));
    win.show().unwrap();
    let dir = std::env::var("POKER_FIRST_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    {
        let mut a = st.borrow_mut();
        a.lan_beacon = false;
        let pads = iq_sgwplay::pads::SharedPads::new();
        pads.plug("padA", "Gamepad one");
        pads.plug("padB", "Gamepad two");
        a.pad_source = Box::new(pads);
        a.pad_list = vec![PadInfo { path: "padA".into(), name: "Gamepad one".into() }, PadInfo { path: "padB".into(), name: "Gamepad two".into() }];
        a.open_lobby(Some("host"));
    }
    poker_ui::sync(&win, &st);
    assert!(win.get_lobby_open());
    let s = win.get_lobby_setup();
    assert!(s.on && s.add_here == "+ Add another player on this PC (not common)" && s.add_net.is_empty());
    assert_eq!(win.get_lobby().ok_text, "Next");
    win.invoke_lobby_setup_act("name".into(), 0, 0, "Ann".into());
    win.invoke_lobby_setup_act("add-here".into(), -1, 0, "".into());
    win.invoke_lobby_setup_act("name".into(), 1, 0, "Bo".into());
    win.invoke_lobby_setup_act("add-net".into(), -1, 0, "".into());
    win.invoke_lobby_setup_act("net".into(), 2, 1, "".into());
    poker_ui::sync(&win, &st);
    if !win.get_lobby().ok_enabled {
        win.invoke_lobby_layout(1);
        poker_ui::sync(&win, &st);
    }
    assert!(win.get_lobby().ok_enabled, "{}", win.get_lobby().trouble);
    assert_eq!(win.get_lobby_setup().rows.iter().map(|r| r.label.to_string()).collect::<Vec<_>>(), ["You", "Player 2", "Network"]);
    assert_eq!(win.get_lobby_setup().rows.row_data(2).unwrap().count, "up to 2 players");
    poker_ui::shot::render_png(&sw, w, hh, &dir.join("poker_setup.png").to_string_lossy()).unwrap();
    buttons_fit(&win, &["Next", "Cancel", "Remove Player 2", "Remove Network", "+ Add another player on this PC (not common)"], "the rows");
    win.invoke_lobby_ok();
    st.borrow_mut().lobby.as_mut().unwrap().set_mode_key("join");
    poker_ui::sync(&win, &st);
    {
        let mut a = st.borrow_mut();
        for (p, b) in [("padB", "a"), ("padB", "x"), ("padA", "a"), ("padB", "south")] {
            a.pad_event(PadEvent { pad: p.into(), name: b.into(), repeat: false });
        }
    }
    poker_ui::sync(&win, &st);
    let v = st.borrow().lobby_view().unwrap();
    assert!(v.join, "the Join screen: {}", v.trouble);
    assert_eq!(v.setup.summary, "Joining together from this PC: Ann (you), Bo.");
    let all = words(&v);
    for b in BANNED {
        assert!(!all.contains(b), "{b:?} on Poker's Join screen: {all}");
    }
    assert!(v.extra_name_states.iter().all(|s| *s == -2) && v.name_states.iter().all(|s| *s < 0), "no name boxes again");
    poker_ui::shot::render_png(&sw, w, hh, &dir.join("poker_join.png").to_string_lossy()).unwrap();
    buttons_fit(&win, &["Back", "Join", "Cancel"], "Join");
    st.borrow_mut().lobby.as_mut().unwrap().set_mode_key("host");
    poker_ui::sync(&win, &st);
    let v = st.borrow().lobby_view().unwrap();
    assert!(v.host && v.ok_text == "Open the lobby");
    let all = words(&v);
    for b in BANNED {
        assert!(!all.contains(b), "{b:?} on Poker's Host screen: {all}");
    }
    poker_ui::shot::render_png(&sw, w, hh, &dir.join("poker_host.png").to_string_lossy()).unwrap();
    buttons_fit(&win, &["Back", "Open the lobby", "Cancel"], "Host");
}
