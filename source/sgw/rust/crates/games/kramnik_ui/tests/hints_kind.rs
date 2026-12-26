// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use i_slint_backend_testing::ElementQuery;
use iq_pad::hints::terms;
use iq_pad::InputKind;
use iq_sgwplay::controls::Controls;
use iq_sgwplay::pads::SharedPads;
use slint::ComponentHandle;

fn drawn_texts(win: &kramnik_ui::MainWindow) -> String {
    ElementQuery::from_root(win)
        .match_descendants()
        .match_accessible_role(i_slint_backend_testing::AccessibleRole::Text)
        .find_all()
        .into_iter()
        .filter(|e| e.size().width > 0.0 && e.size().height > 0.0)
        .filter_map(|e| e.accessible_label().map(|s| s.to_string()))
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn each_player_reads_their_own_controller() {
    unsafe {
        iq_common::test_support::scratch_home("kramnik_ui_hints_kind");
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
    }
    let (w, h) = (1280u32, 800u32);
    let sw = kramnik_ui::shot::install(w, h);
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    let dir = std::env::var("HINTS_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join("hints_kind"));
    std::fs::create_dir_all(&dir).unwrap();
    let pads = SharedPads::new();
    pads.plug("padA", "Gamepad one");
    st.borrow_mut().pad_source = Box::new(pads.clone());
    st.borrow_mut().pad_list = vec![iq_pad::PadInfo { path: "padA".into(), name: "Gamepad one".into() }];
    for (kind, choice) in [(InputKind::KeyboardMouse, Controls::Keyboard), (InputKind::Pad, Controls::Pad), (InputKind::KeyboardMouse, Controls::Auto)] {
        st.borrow_mut().choose_controls(choice);
        st.borrow_mut().pad_list = vec![iq_pad::PadInfo { path: "padA".into(), name: "Gamepad one".into() }];
        kramnik_ui::refresh(&win, &st);
        let tag = if kind.is_pad() { "pad" } else { "keyboard" };
        assert_eq!(st.borrow().pad_prompts(), kind.is_pad(), "{choice:?}: a pad plugged in but {tag} chosen (automatic: not touched yet)");
        if choice != Controls::Auto {
            kramnik_ui::shot::render_png(&sw, w, h, &dir.join(format!("kramnik_board_{tag}.png")).to_string_lossy()).unwrap();
        }
        let screen = drawn_texts(&win);
        assert!(!screen.is_empty(), "the window's texts are read");
        terms::assert_for(kind, "the board window", &screen);
        {
            let a = st.borrow();
            terms::assert_for(kind, "the controls card", &a.card_text());
            terms::assert_for(kind, "the pad line", &a.pad_key_text());
        }
        st.borrow_mut().card_open = true;
        st.borrow_mut().help_sync(&win);
        {
            let mut a = st.borrow_mut();
            a.help.set_page(1);
            let v = a.help.view();
            let want: &[iq_help::Device] = if kind.is_pad() { &[iq_help::Device::Pad] } else { &[iq_help::Device::Keyboard, iq_help::Device::Mouse] };
            assert!(v.devices.iter().all(|d| want.contains(d)), "{choice:?}: the help's tabs {:?}", v.devices);
            terms::assert_for(kind, "the help's keys", &v.hint);
            if kind.is_pad() {
                let text: String = v.map.legend.iter().map(|r| format!("{}  {}\n", r.keys, r.action)).collect();
                terms::assert_for(kind, "the help's pad commands", &text);
            }
        }
        if choice != Controls::Auto {
            kramnik_ui::refresh(&win, &st);
            kramnik_ui::shot::render_png(&sw, w, h, &dir.join(format!("kramnik_help_commands_{tag}.png")).to_string_lossy()).unwrap();
        }
        st.borrow_mut().card_open = false;
        st.borrow_mut().help_sync(&win);
        let v = kramnik_ui::netplay::room_for_test(kind.is_pad()).view();
        for t in [&v.head, &v.status, &v.start_text, &v.leave_text, &v.display_keys] {
            terms::assert_for(kind, "the waiting room", t);
        }
    }
    st.borrow_mut().pad_event(iq_pad::dev::PadEvent { pad: "padA".into(), name: "down".into(), repeat: false });
    assert!(st.borrow().pad_prompts(), "automatic: the pad was the last touched");

    st.borrow_mut().choose_controls(Controls::Keyboard);
    pads.press("padA", "a");
    st.borrow_mut().pump_pads(std::time::Instant::now());
    assert_eq!(st.borrow().controls, Controls::Pad, "a pad press switched the setting");
    assert!(st.borrow().pad_prompts());
    terms::assert_for(InputKind::Pad, "the card after the switch", &st.borrow().card_text());
    let k: slint::SharedString = "x".into();
    win.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: k.clone() });
    win.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: k });
    assert_eq!(st.borrow().controls, Controls::Keyboard, "a key switched it back");
    terms::assert_for(InputKind::KeyboardMouse, "the card after the key", &st.borrow().card_text());
    st.borrow_mut().controls_strict = true;
    pads.press("padA", "a");
    st.borrow_mut().pump_pads(std::time::Instant::now());
    assert_eq!(st.borrow().controls, Controls::Keyboard, "strict: the pad changes nothing");
    assert!(!st.borrow().pad_prompts());
}
