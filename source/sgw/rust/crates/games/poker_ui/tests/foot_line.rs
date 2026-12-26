// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::{ComponentHandle, PhysicalSize};

#[test]
fn foot_h_follows_the_hint_line() {
    let home = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("poker_foot_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let out = std::env::var("POKER_FOOT_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| home.join("shots"));
    std::fs::create_dir_all(&out).unwrap();
    let sw = poker_ui::shot::install(1913, 1075);
    let (win, st) = poker_ui::build_seeded(20261211);
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.think_ms = 0;
        a.new_hand();
    }
    poker_ui::sync(&win, &st);
    assert_eq!(win.get_foot_h(), 0.0, "no pad: no line");
    let hint = format!("Pad:  D-pad  choose     A  act     B  back     Start  menus     {}", iq_pad::grid::HINT_OPEN);
    for (w, h) in [(1100u32, 600u32), (1280, 720), (1913, 1075), (480, 600)] {
        sw.set_size(PhysicalSize::new(w, h));
        poker_ui::shot::render_png(&sw, w, h, out.join(format!("poker_foot_{w}x{h}.png")).to_str().unwrap()).unwrap();
        win.set_pad_hint(hint.as_str().into());
        let foot = win.get_foot_h();
        assert!(foot >= 28.0, "{w}x{h}: the hint line takes {foot}");
        if w == 480 {
            assert!(foot > 40.0, "{w}x{h}: a narrow window wraps the hint line ({foot})");
        }
    }
}
