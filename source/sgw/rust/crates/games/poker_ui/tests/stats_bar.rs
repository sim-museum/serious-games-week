// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::aids::{eq_segments, BAR_ACTUAL, BAR_RANDOM, BAR_RANGES};
use slint::{ComponentHandle, Model};
use std::collections::VecDeque;

#[test]
fn the_stats_bar_carries_all_three_figures() {
    let s = eq_segments(&[(0.30, BAR_ACTUAL), (0.55, BAR_RANDOM), (0.42, BAR_RANGES)]);
    assert_eq!(s.iter().map(|g| (g.len, g.col, g.h)).collect::<Vec<_>>(), vec![(0.55, BAR_RANDOM, 1.0), (0.42, BAR_RANGES, 1.0), (0.30, BAR_ACTUAL, 1.0)]);
    let s = eq_segments(&[(0.5, BAR_ACTUAL), (0.5, BAR_RANDOM), (0.5, BAR_RANGES)]);
    assert_eq!(s.iter().map(|g| g.h).collect::<Vec<_>>(), vec![1.0, 0.5, 0.25], "equal figures: every colour shows at the end");
    assert_eq!(eq_segments(&[(0.4, BAR_ACTUAL), (0.6, BAR_RANDOM)]).len(), 2, "no range estimate: two parts");

    let home = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("poker_statsbar_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", &home);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let (w, h) = (1800u32, 1400u32);
    let sw = poker_ui::shot::install(w, h);
    let (win, st) = poker_ui::build_seeded(20261210);
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.think_ms = 0;
        a.new_hand();
        let mut calls: VecDeque<String> = std::iter::repeat("c".to_string()).take(80).collect();
        a.play_script(&mut calls);
    }
    poker_ui::sync(&win, &st);
    st.borrow_mut().summary_open = true;
    win.set_summary_stats(true);
    poker_ui::sync(&win, &st);
    let mut three = 0;
    for s in win.get_summary().iter() {
        for r in s.rows.iter() {
            if r.folded == 2 || !(r.active || r.folded == 1) {
                continue;
            }
            let segs: Vec<_> = r.segs.iter().collect();
            let mut want: Vec<(f32, slint::Color)> = vec![(r.bar, BAR_ACTUAL), (r.perceived, BAR_RANDOM)];
            if r.ranges >= 0.0 {
                want.push((r.ranges, BAR_RANGES));
            }
            for (v, c) in &want {
                assert!(segs.iter().any(|g| g.col == *c && (g.len - v).abs() < 1e-6), "{} {}: {v} ({c:?}) not on the bar {segs:?}", s.title, r.name);
            }
            assert_eq!(segs.len(), want.len(), "{} {}", s.title, r.name);
            assert!(segs.windows(2).all(|p| p[0].len >= p[1].len), "longest first");
            three += (segs.len() == 3) as usize;
        }
    }
    assert!(three >= 1, "at least one bar carries all three figures");
    let path = home.join("stats_bar.png");
    poker_ui::shot::render_png(&sw, w, h, path.to_str().unwrap()).unwrap();
    eprintln!("{three} bars with three figures; picture: {}", path.display());
}
