// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::time::{Duration, Instant};

use kramnik::uci_engine::EngineEnv;
use slint::ComponentHandle;

#[test]
fn pictures_of_saving_the_viewer_lines() {
    let h = common::temp_dir("viewer_shot_home");
    unsafe { iq_common::test_support::isolate_home(&h) };
    let (w, hh) = (1280u32, 720u32);
    let sw = kramnik_ui::shot::install(w, hh);
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    let dir = std::env::var("VIEWER_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("viewer_shot"));
        let marked = "[Event \"x\"]\n\n1. e4 {[%eval +0.30]} e5 2. Qh5 $2 {[%eval -1.67]} ( {Better line, score +0.68} 2. Nf3 ) Nc6 *\n";
        assert_eq!(a.load_pgn_text(marked), None);
        a.open_save_pgn();
        assert!(a.save_lines_offer && a.save_lines);
    }
    kramnik_ui::refresh(&win, &st);
    let p = dir.join("chess_save_pgn_lines_tick.png");
    kramnik_ui::shot::render_png(&sw, w, hh, &p.to_string_lossy()).unwrap();
    st.borrow_mut().fb_close();
    {
        let mut a = st.borrow_mut();
        a.configure_engines(EngineEnv::new(kramnik_ui::play::find_root()));
        let pgn = "[Event \"Casual\"]\n[White \"A\"]\n[Black \"B\"]\n\n1. e4 e5 2. Qh5 Nc6 3. Bc4 Nf6 4. Qxf7# 1-0\n";
        assert_eq!(a.load_pgn_text(pgn), None);
        a.open_viewer_any();
    }
    let end = Instant::now() + Duration::from_secs(150);
    while !st.borrow().viewer_active() {
        assert!(Instant::now() < end, "the analysis");
        kramnik_ui::pump_ui(&win, &st);
        std::thread::sleep(Duration::from_millis(15));
    }
    {
        let mut a = st.borrow_mut();
        a.viewer_pick(3);
        a.viewer_square(14);
        a.viewer_square(22);
        a.dlg.viewer.as_mut().unwrap().nodes = 20_000;
        a.viewer_engine_move();
    }
    let end = Instant::now() + Duration::from_secs(60);
    while st.borrow().dlg.viewer.as_ref().unwrap().engine_busy() {
        assert!(Instant::now() < end, "the engine's move");
        kramnik_ui::pump_ui(&win, &st);
        std::thread::sleep(Duration::from_millis(15));
    }
    st.borrow_mut().set_viewer_strength(1);
    let shot = |name: &str| {
        let p = dir.join(name);
        let img = kramnik_ui::viewer::with_viewer_window(|vw| {
            vw.window().set_size(slint::PhysicalSize::new(w - 1, hh));
            vw.window().set_size(slint::PhysicalSize::new(w, hh));
            vw.window().dispatch_event(slint::platform::WindowEvent::Resized { size: slint::LogicalSize::new(w as f32, hh as f32) });
            vw.window().take_snapshot().expect("snapshot")
        })
        .expect("the viewer window");
        let file = std::fs::File::create(&p).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.width(), img.height());
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(img.as_bytes()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000, "{name}");
    };
    kramnik_ui::refresh(&win, &st);
    shot("chess_viewer_save_button.png");
    st.borrow_mut().viewer_save();
    kramnik_ui::refresh(&win, &st);
    assert!(st.borrow().fb_in_viewer && st.borrow().save_lines);
    shot("chess_viewer_save_browser.png");
    let text = st.borrow().save_pgn_lines_text().unwrap();
    std::fs::write(dir.join("chess_viewer_lines.pgn"), &text).unwrap();
    {
        let mut a = st.borrow_mut();
        a.fb_close();
        a.close_viewer();
        a.load_pgn_text("[Event \"x\"]\n\n1. d4 d5 *\n");
        assert_eq!(a.load_pgn_text(&text), None);
        a.open_viewer_any();
        assert!(a.viewer_active(), "opens at once on the saved lines");
        a.viewer_pick_own();
    }
    kramnik_ui::refresh(&win, &st);
    shot("chess_viewer_loaded.png");
    st.borrow_mut().close_viewer();
}
