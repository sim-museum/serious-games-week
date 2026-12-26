// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use kramnik::uci_engine::EngineEnv;
use kramnik_ui::{PANE_TEXT_MAX, PANE_TEXT_MIN, PANE_TEXT_VIEW};
use slint::ComponentHandle;
use slint::platform::WindowEvent;

#[test]
fn buttons_keys_and_triggers_size_the_pane_text_and_it_is_kept() {
    let h = common::temp_dir("pane_text_home");
    unsafe { iq_common::test_support::isolate_home(&h) };
    let sw = kramnik_ui::shot::install(1848, 1043);
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("pane_text"));
        a.configure_engines(EngineEnv::new(kramnik_ui::play::find_root()));
        assert_eq!(a.pane_font, 1.0, "normal size at the first run");
        for t in ["e2e4", "e7e5", "g1f3"] {
            assert!(a.play_token(t));
        }
    }
    kramnik_ui::refresh(&win, &st);
    assert_eq!(win.get_pane_font(), 1.0);
    let flow_w = |win: &kramnik_ui::MainWindow| {
        use slint::Model;
        let f = win.get_flow();
        (0..f.row_count()).map(|i| f.row_data(i).unwrap().w).sum::<f32>()
    };
    let w1 = flow_w(&win);
    win.invoke_pane_text(1);
    kramnik_ui::refresh(&win, &st);
    assert!((win.get_pane_font() - 1.15).abs() < 1e-4, "{}", win.get_pane_font());
    assert!(flow_w(&win) > w1 * 1.1, "the move list grows with it");
    let key = |t: &str| {
        win.window().dispatch_event(WindowEvent::KeyPressed { text: t.into() });
        win.window().dispatch_event(WindowEvent::KeyReleased { text: t.into() });
        kramnik_ui::refresh(&win, &st);
    };
    key("+");
    assert!((st.borrow().pane_font - 1.3).abs() < 1e-4, "+: {}", st.borrow().pane_font);
    key("-");
    key("-");
    assert!((st.borrow().pane_font - 1.0).abs() < 1e-4, "-: {}", st.borrow().pane_font);
    let pad = |name: &str| {
        st.borrow_mut().pad_event(iq_sgwplay::pads::PadEvent { pad: "/dev/input/test-pad".into(), name: name.into(), repeat: false });
        kramnik_ui::padnav::run(&win, &st);
        kramnik_ui::refresh(&win, &st);
    };
    pad("rt");
    assert!((st.borrow().pane_font - 1.15).abs() < 1e-4, "RT: {}", st.borrow().pane_font);
    pad("lt");
    pad("lt");
    assert!((st.borrow().pane_font - 0.85).abs() < 1e-4, "LT: {}", st.borrow().pane_font);
    for _ in 0..20 {
        st.borrow_mut().pane_text_step(-1);
    }
    assert_eq!(st.borrow().pane_font, PANE_TEXT_MIN);
    for _ in 0..20 {
        st.borrow_mut().pane_text_step(1);
    }
    assert_eq!(st.borrow().pane_font, PANE_TEXT_MAX);
    st.borrow_mut().pane_text_step(-1);
    let kept = st.borrow().pane_font;
    assert_eq!(iq_ui::textzoom::load_view(PANE_TEXT_VIEW, PANE_TEXT_MIN, PANE_TEXT_MAX), Some(kept));
    assert_eq!(kramnik_ui::App::new().pane_font, kept);
    kramnik_ui::shot::render_png(&sw, 1848, 1043, common::temp_dir("pane_text_shot").join("big.png").to_str().unwrap()).unwrap();
    st.borrow_mut().close_down();
}
