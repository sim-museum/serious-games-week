// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::ComponentHandle;
use std::time::{Duration, Instant};

fn home() -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_layout1214_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
        std::env::set_var("XDG_DATA_HOME", dir.join(".local/share"));
        std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("POKERIQ_SEED", "13");
    }
    dir
}

#[test]
fn a_table_alone_new_hand_lower_left_and_a_plain_watching_screen() {
    let dir = home();
    let out = std::env::var("POKER_LAYOUT_OUT").map(std::path::PathBuf::from).unwrap_or_else(|_| dir.clone());
    let _ = std::fs::create_dir_all(&out);
    let (w, h) = (1920u32, 1080u32);
    let sw = poker_ui::shot::install(w, h);
    let (win, solo) = poker_ui::build_seeded(40);
    let size = |pw: u32, ph: u32| {
        win.window().set_size(slint::PhysicalSize::new(pw, ph));
        sw.set_size(slint::PhysicalSize::new(pw, ph));
    };
    let shot = |name: &str, pw: u32, ph: u32| {
        let p = out.join(name);
        poker_ui::shot::render_png(&sw, pw, ph, p.to_str().unwrap()).unwrap();
        eprintln!("picture: {}", p.display());
    };
    size(w, h);
    win.show().unwrap();
    solo.borrow_mut().think_ms = 0;
    solo.borrow_mut().new_hand();
    let t0 = Instant::now();
    let mut watched = false;
    while solo.borrow().in_hand {
        assert!(t0.elapsed() < Duration::from_secs(60), "solo stuck");
        let turn = solo.borrow().hero_turn();
        if turn {
            let owe = solo.borrow().snap.to_call(poker_ui::session::HERO) > 0;
            if owe {
                solo.borrow_mut().fold();
            } else {
                solo.borrow_mut().primary();
            }
        }
        if !watched && solo.borrow().spectating() && solo.borrow().in_hand {
            poker_ui::sync(&win, &solo);
            assert!(win.get_spec_nav());
            assert_eq!(win.get_stat_title().as_str(), "", "the out-of-hand line is still there");
            shot("solo_watching_1920.png", w, h);
            size(1200, 800);
            poker_ui::sync(&win, &solo);
            shot("solo_watching_1200.png", 1200, 800);
            size(w, h);
            watched = true;
        }
        if solo.borrow().bot_turn() {
            solo.borrow_mut().bot_go();
        }
    }
    poker_ui::sync(&win, &solo);
    assert!(win.get_new_hand_on());
    assert!(win.get_window_title().as_str() == "Poker", "{}", win.get_window_title());
    shot("solo_between_hands_1920.png", w, h);
    solo.borrow_mut().summary_open = true;
    win.set_summary_stats(true);
    poker_ui::sync(&win, &solo);
    shot("solo_stats_1920.png", w, h);
    size(1200, 800);
    poker_ui::sync(&win, &solo);
    shot("solo_stats_1200.png", 1200, 800);
    win.set_summary_stats(false);
    poker_ui::sync(&win, &solo);
    shot("solo_summary_1200.png", 1200, 800);
    size(w, h);

    solo.borrow_mut().summary_open = true;
    poker_ui::sync(&win, &solo);
    let before = solo.borrow().snap.hand_number;
    win.invoke_summary_new_hand();
    assert!(!solo.borrow().summary_open && !win.get_summary_open());
    assert_eq!(solo.borrow().snap.hand_number, before + 1, "the summary's New Hand dealt");
}
