// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::{ComponentHandle, PhysicalSize};

#[test]
fn content_keeps_above_the_pad_hint_line() {
    let home = std::env::temp_dir().join(format!("go_ui_foot_home_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::remove_var("SGW_PAD_DEBUG");
    }
    let out = std::env::var("GO_FOOT_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| home.join("shots"));
    std::fs::create_dir_all(&out).unwrap();
    let sw = go_ui::shot::install(1913, 1075);
    let (win, st) = go_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.pad_key_shown = true;
        let pads = iq_sgwplay::pads::SharedPads::new();
        pads.plug("pad1", "Gamepad");
        a.pad_list = vec![iq_sgwplay::pads::PadInfo { path: "pad1".into(), name: "Gamepad".into() }];
        a.pad_source = Box::new(pads);
        a.pad_key_last = "LSTICK:0.00:0.00".into();
        a.follow = iq_pad::hints::Follow::fixed(iq_pad::InputKind::Pad);
    }
    go_ui::refresh(&win, &st);
    let key = win.get_pad_key().to_string();
    assert!(key.starts_with("Pad:") && !key.contains("last button"), "{key}");
    for (w, h) in [(1100u32, 600u32), (1280, 720), (1913, 1075), (1920, 1080), (520, 600)] {
        sw.set_size(PhysicalSize::new(w, h));
        go_ui::shot::render_png(&sw, w, h, out.join(format!("go_foot_{w}x{h}.png")).to_str().unwrap()).unwrap();
        let (foot, hh, hf) = (win.get_foot_h(), win.get_hh(), h as f32);
        let tag = format!("{w}x{h}");
        assert!(foot >= 26.0, "{tag}: the hint line takes {foot}");
        assert!((hh + foot - hf).abs() < 0.5, "{tag}: content {hh} + line {foot}");
        assert!(win.get_board_y() + win.get_board_h() + win.get_bar() <= hh + 0.5, "{tag}");
        if w == 520 {
            assert!(foot > 40.0, "{tag}: a narrow window wraps the hint line ({foot})");
        }
    }
    unsafe { std::env::set_var("SGW_PAD_DEBUG", "1") };
    go_ui::refresh(&win, &st);
    assert!(win.get_pad_key().contains("last button: LSTICK"), "{}", win.get_pad_key());
    unsafe { std::env::remove_var("SGW_PAD_DEBUG") };
    st.borrow_mut().pad_key_shown = false;
    go_ui::refresh(&win, &st);
    sw.set_size(PhysicalSize::new(1280, 720));
    go_ui::shot::render_png(&sw, 1280, 720, out.join("go_foot_nopad_1280x720.png").to_str().unwrap()).unwrap();
    assert_eq!(win.get_foot_h(), 0.0);
    assert!((win.get_hh() - 720.0).abs() < 0.5);
}
