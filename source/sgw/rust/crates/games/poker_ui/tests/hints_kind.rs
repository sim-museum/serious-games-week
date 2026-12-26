// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::rc::Rc;

use i_slint_backend_testing::{ElementHandle, ElementQuery};
use iq_pad::hints::terms;
use iq_pad::InputKind;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, PhysicalSize};

struct One(Rc<MinimalSoftwareWindow>);

impl Platform for One {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn drawn_texts(win: &poker_ui::MainWindow) -> Vec<String> {
    ElementQuery::from_root(win)
        .match_descendants()
        .match_accessible_role(i_slint_backend_testing::AccessibleRole::Text)
        .find_all()
        .into_iter()
        .filter(|e: &ElementHandle| e.size().width > 0.0 && e.size().height > 0.0)
        .filter_map(|e| e.accessible_label().map(|s| s.to_string()))
        .filter(|s| !s.trim().is_empty())
        .collect()
}

#[test]
fn each_player_reads_their_own_controller() {
    let home = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("poker_hints_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let (w, h) = (1280u32, 800u32);
    let sw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(One(sw.clone()))).unwrap();
    sw.set_size(PhysicalSize::new(w, h));
    let (win, st) = poker_ui::build_seeded(20261217);
    win.window().set_size(PhysicalSize::new(w, h));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.think_ms = 0;
        a.new_hand();
        for _ in 0..200 {
            if a.hero_turn() {
                break;
            }
            a.bot_go();
        }
        assert!(a.hero_turn(), "the hero's turn");
        a.pad_list = vec![iq_pad::PadInfo { path: "p1".into(), name: "Pad one".into() }];
    }
    let dir = std::env::var("HINTS_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| home.join("shots"));
    std::fs::create_dir_all(&dir).unwrap();
    for kind in [InputKind::KeyboardMouse, InputKind::Pad] {
        st.borrow_mut().pad_last = kind.is_pad();
        poker_ui::sync(&win, &st);
        poker_ui::padlayer::run(&win, &st, Vec::new());
        poker_ui::sync(&win, &st);
        let tag = if kind.is_pad() { "pad" } else { "keyboard" };
        poker_ui::shot::render_png(&sw, w, h, &dir.join(format!("poker_table_{tag}.png")).to_string_lossy()).unwrap();
        let screen = drawn_texts(&win).join("\n");
        assert!(screen.contains("Fold") && screen.contains("Pot"), "the table's texts are read: {screen}");
        terms::assert_for(kind, "the table", &screen);
        let keys: Vec<String> = poker_ui::act_key_labels(kind.is_pad()).to_vec();
        terms::assert_for(kind, "the action buttons' keys", &keys.join("  "));
        terms::assert_for(kind, "the pad line", win.get_pad_hint().as_str());
        if !kind.is_pad() {
            assert_eq!(win.get_pad_hint().as_str(), "", "a keyboard player has no pad line");
        }
        terms::assert_for(kind, "the controls card", &st.borrow().controls_text());
        st.borrow_mut().card_open = true;
        st.borrow_mut().help_sync(&win);
        {
            let mut a = st.borrow_mut();
            a.help.set_page(1);
            let v = a.help.view();
            let want: &[iq_help::Device] = if kind.is_pad() { &[iq_help::Device::Pad] } else { &[iq_help::Device::Keyboard, iq_help::Device::Mouse] };
            assert_eq!(v.devices, want, "{kind:?}");
            terms::assert_for(kind, "the help's keys", &v.hint);
            if kind.is_pad() {
                let m = &v.map;
                let text: String = m.legend.iter().map(|r| format!("{}  {}\n", r.keys, r.action)).collect();
                terms::assert_for(kind, "the help's pad commands", &text);
            }
        }
        poker_ui::sync(&win, &st);
        poker_ui::shot::render_png(&sw, w, h, &dir.join(format!("poker_help_commands_{tag}.png")).to_string_lossy()).unwrap();
        st.borrow_mut().card_open = false;
        st.borrow_mut().help_sync(&win);
        let r = poker_ui::room::room_for_test(kind.is_pad());
        let v = r.view();
        for t in [&v.head, &v.status, &v.start_text, &v.leave_text, &v.display_keys] {
            terms::assert_for(kind, "the waiting room", t);
        }
        for row in &v.rows {
            terms::assert_for(kind, "a waiting room row", &row.who);
        }
    }
}
