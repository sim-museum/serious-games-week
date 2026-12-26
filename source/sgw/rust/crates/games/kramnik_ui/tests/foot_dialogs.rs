// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use kramnik::uci_engine::EngineEnv;
use slint::{ComponentHandle, PhysicalSize};

#[test]
fn boxes_and_bio_keep_above_the_hint_line() {
    let h = std::env::temp_dir().join(format!("kramnik_ui_foot_dlg_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    let out = std::env::var("KRAMNIK_FOOT_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| common::temp_dir("foot_dlg_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let sw = kramnik_ui::shot::install(1100, 600);
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("foot_dlg"));
        a.configure_engines(EngineEnv::new(kramnik_ui::play::find_root()));
        assert!(!a.people.is_empty(), "the opponents of the engine files");
        a.pad_key_shown = true;
        let pads = iq_sgwplay::pads::SharedPads::new();
        pads.plug("pad1", "Gamepad");
        a.pad_list = vec![iq_sgwplay::pads::PadInfo { path: "pad1".into(), name: "Gamepad".into() }];
        a.pad_source = Box::new(pads);
        a.follow = iq_pad::hints::Follow::fixed(iq_pad::InputKind::Pad);
        a.opp = (0..a.people.len()).max_by_key(|&i| a.people[i].style.len()).unwrap();
        a.rated_box = true;
    }
    kramnik_ui::refresh(&win, &st);
    for (w, hgt) in [(1100u32, 600u32), (1280, 720), (1920, 1080)] {
        sw.set_size(PhysicalSize::new(w, hgt));
        kramnik_ui::refresh(&win, &st);
        let tag = format!("{w}x{hgt}");
        let shot = |what: &str| {
            let p = out.join(format!("dlg_{what}_{tag}.png"));
            kramnik_ui::shot::render_png(&sw, w, hgt, p.to_str().unwrap()).unwrap();
        };
        shot("main");
        let blurb = win.get_blurb().to_string();
        assert!(blurb.contains(", rated ") && !blurb.contains(". plays"), "{tag}: {blurb}");
        assert!(win.get_blurb_shift() >= -24.0, "{tag}: bio shift {}", win.get_blurb_shift());
        for (what, open) in [("chooser", 3u8), ("tourney", 7u8)] {
            {
                let mut a = st.borrow_mut();
                if open == 3 {
                    a.open_chooser();
                } else {
                    a.open_new_tournament();
                }
                assert_eq!(a.dialog, open);
            }
            kramnik_ui::refresh(&win, &st);
            shot(what);
            st.borrow_mut().dialog = 0;
            kramnik_ui::refresh(&win, &st);
        }
        assert!(win.get_foot_h() >= 28.0);
    }
}
