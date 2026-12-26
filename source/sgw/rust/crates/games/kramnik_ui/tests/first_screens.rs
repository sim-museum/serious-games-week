// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_pad::dev::PadEvent;
use iq_sgwplay::pads::SharedPads;
use slint::ComponentHandle;

const BANNED: [&str; 4] = ["More player", "more player", "another player", "+ A player"];

fn words(v: &iq_sgwplay::lobby::LobbyView) -> String {
    let rows: Vec<String> = v.rows.iter().zip(&v.name_states).filter(|(_, s)| **s >= 0).map(|(r, _)| format!("{} {}", r.seat, r.who)).collect();
    let extras: Vec<String> = v.extras.iter().zip(&v.extra_name_states).filter(|(_, s)| **s != -2).map(|(r, _)| format!("{} {}", r.seat, r.who)).collect();
    format!("{} | {} | {} | {:?} | {} | {} | {} | {} | {} | {} | {:?} | {:?}", v.title, v.head, v.mode_words, v.modes, v.hint, v.trouble, v.pad_seen, v.layout_text, v.tell, v.ok_why, rows, extras)
}

#[test]
fn setup_first_then_join_and_host_stay_simple() {
    unsafe {
        iq_common::test_support::scratch_home("kramnik_ui_first_screens");
        std::env::set_var("SGW_SCREENS", "2");
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
    }
    let (w, hh) = (1280u32, 800u32);
    let sw = kramnik_ui::shot::install(w, hh);
    let (win, st) = kramnik_ui::build();
    win.window().set_size(slint::PhysicalSize::new(w, hh));
    win.show().unwrap();
    let dir = std::env::var("KRAMNIK_FIRST_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    let pads = SharedPads::new();
    pads.plug("padA", "Gamepad one");
    pads.plug("padB", "Gamepad two");
    for (mode, file) in [("join", "kramnik_join.png"), ("host", "kramnik_host.png")] {
        {
            let mut a = st.borrow_mut();
            a.pad_source = Box::new(pads.clone());
            a.open_lobby(Some(mode));
            let l = a.lobby.as_mut().unwrap();
            assert!(l.in_setup(), "{mode}: the rows first");
            let v = l.view();
            assert!(v.setup.on && v.modes.is_empty() && v.ok_text == "Next", "{mode}: {v:?}");
            assert_eq!((v.setup.add_here.as_str(), v.setup.add_net.as_str()), ("+ Add another player on this PC (not common)", ""));
            assert_eq!(l.setup_rows().iter().any(|r| r.0 == iq_sgwplay::lobby::RowKind::Net), mode == "host", "{mode}");
            l.set_row_name(0, "Ann");
            if mode == "join" { l.add_here() } else { l.add_net() }
            if mode == "join" {
                l.set_row_name(1, "Bo");
            }
            let v = l.view();
            if mode == "host" {
                assert!(v.setup.add_net.is_empty(), "{mode}: one network row: {:?}", v.setup);
            } else {
                assert_eq!((v.setup.add_here.as_str(), v.setup.add_net.as_str()), ("+ Someone on this PC to watch", ""), "{mode}: both seats taken");
            }
        }
        kramnik_ui::refresh(&win, &st);
        if mode == "join" {
            kramnik_ui::shot::render_png(&sw, w, hh, &dir.join("kramnik_setup.png").to_string_lossy()).unwrap();
        }
        win.invoke_lobby_ok();
        kramnik_ui::refresh(&win, &st);
        {
            let mut a = st.borrow_mut();
            for (p, b) in [("padB", "a"), ("padB", "x"), ("padA", "a"), ("padA", "x")] {
                a.pad_event(PadEvent { pad: p.into(), name: b.into(), repeat: false });
            }
            a.lobby.as_mut().unwrap().set_mode_key(mode);
        }
        kramnik_ui::refresh(&win, &st);
        assert!(win.get_lobby_open(), "{mode}: the lobby is open");
        let v = st.borrow().lobby_view().unwrap();
        assert!(v.setup.back, "{mode}: Join / Host after Next: {}", v.trouble);
        assert!(if mode == "join" { v.join } else { v.host }, "{mode}");
        let all = words(&v);
        for b in BANNED {
            assert!(!all.contains(b), "{b:?} on Kramnik Chess's {mode} screen: {all}");
        }
        assert!(v.extra_name_states.iter().all(|s| *s == -2), "{mode}: every more-player row hidden: {:?}", v.extra_name_states);
        assert!(v.name_states.iter().all(|s| *s < 0), "{mode}: no name box again: {all}");
        kramnik_ui::shot::render_png(&sw, w, hh, &dir.join(file).to_string_lossy()).unwrap();
        st.borrow_mut().close_lobby();
    }
}
