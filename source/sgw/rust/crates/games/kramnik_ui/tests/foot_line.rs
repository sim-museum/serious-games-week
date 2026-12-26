// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use kramnik::{Color, Kind};
use kramnik_ui::flag_fall_draw;
use slint::{ComponentHandle, PhysicalSize};

const SIZES: [(u32, u32); 5] = [(1100, 600), (1280, 720), (1600, 960), (1913, 1075), (1920, 1080)];

#[test]
fn content_keeps_above_the_pad_hint_line_and_the_result_message_wraps() {
    let h = std::env::temp_dir().join(format!("kramnik_ui_foot_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    unsafe { std::env::remove_var("SGW_PAD_DEBUG") };
    let out = std::env::var("KRAMNIK_FOOT_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| common::temp_dir("foot_shots"));
    std::fs::create_dir_all(&out).unwrap();

    let sw = kramnik_ui::shot::install(1913, 1075);
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("foot"));
        let (board, turn, ep, _, _) = kramnik::fen::from_fen("8/8/8/8/2QK4/k7/8/8 w - - 0 60").unwrap();
        a.game.board = board;
        a.game.turn = turn;
        a.game.ep = ep;
        a.pad_key_shown = true;
        a.controls = iq_sgwplay::controls::Controls::Pad;
        a.pad_key_last = "LSTICK:0.00:0.00".into();
        let now = a.now_ms();
        a.flag_fell(0, now);
        assert_eq!(a.game.over, Some(kramnik::game::Over::Draw { reason: flag_fall_draw(Color::B, None) }));
    }
    kramnik_ui::refresh(&win, &st);
    assert_eq!(win.get_status_line().as_str(), "Draw: White's time ran out, but Black cannot checkmate with only a king.");
    let key = win.get_pad_key().to_string();
    assert!(key.starts_with("Pad:") && !key.contains("last button") && !key.contains("LSTICK"), "{key}");

    for (w, hgt) in SIZES {
        sw.set_size(PhysicalSize::new(w, hgt));
        let path = out.join(format!("foot_{w}x{hgt}.png"));
        kramnik_ui::shot::render_png(&sw, w, hgt, path.to_str().unwrap()).unwrap();
        let (wf, hf) = (w as f32, hgt as f32);
        let foot = win.get_foot_h();
        let menu = win.get_menu_height();
        let tag = format!("{w}x{hgt}");
        assert!(foot >= 28.0, "{tag}: the hint line takes {foot}");
        assert!((menu + win.get_hh() + foot - hf).abs() < 0.5, "{tag}: menu {menu} + content {} + line {foot}", win.get_hh());
        let bottom = hf - foot;
        assert!(menu + win.get_board_y() + win.get_board_h() <= bottom + 0.5, "{tag}: board ends at {}", menu + win.get_board_y() + win.get_board_h());
        assert!(win.get_board_oy() + 8.0 * win.get_sq() <= bottom, "{tag}: the squares end at {}", win.get_board_oy() + 8.0 * win.get_sq());
        assert!(menu + win.get_col_top() + win.get_col_h() <= bottom + 0.5, "{tag}: the columns end at {}", menu + win.get_col_top() + win.get_col_h());
        let fits = win.get_status_fits();
        let th = win.get_status_text_h();
        assert!(th >= 20.0, "{tag}: status text height {th}");
        if !fits {
            assert!(th > 40.0, "{tag}: a status too wide for {} px wraps to two lines or more ({th})", win.get_wa_w());
            assert!(84.0 + win.get_status_extra() >= th + 6.0, "{tag}: the status box {} holds its text {th}", 84.0 + win.get_status_extra());
        }
        eprintln!("{tag}: foot {foot} hh {} wa {} status fits {fits} text h {th} extra {}", win.get_hh(), win.get_wa_w(), win.get_status_extra());
        let _ = wf;
    }
    sw.set_size(PhysicalSize::new(760, 600));
    kramnik_ui::shot::render_png(&sw, 760, 600, out.join("foot_760x600.png").to_str().unwrap()).unwrap();
    let foot = win.get_foot_h();
    assert!(foot > 40.0, "760 px: the hint line wraps ({foot})");
    assert!((win.get_menu_height() + win.get_hh() + foot - 600.0).abs() < 0.5);

    unsafe { std::env::set_var("SGW_PAD_DEBUG", "1") };
    kramnik_ui::refresh(&win, &st);
    assert!(win.get_pad_key().contains("last button: LSTICK"), "{}", win.get_pad_key());
    unsafe { std::env::remove_var("SGW_PAD_DEBUG") };
    st.borrow_mut().pad_key_shown = false;
    kramnik_ui::refresh(&win, &st);
    sw.set_size(PhysicalSize::new(1280, 720));
    kramnik_ui::shot::render_png(&sw, 1280, 720, out.join("foot_nopad_1280x720.png").to_str().unwrap()).unwrap();
    assert_eq!(win.get_foot_h(), 0.0);
    assert!((win.get_menu_height() + win.get_hh() - 720.0).abs() < 0.5);
}

#[test]
fn flag_fall_draw_words() {
    assert_eq!(flag_fall_draw(Color::B, None), "White's time ran out, but Black cannot checkmate with only a king.");
    assert_eq!(flag_fall_draw(Color::W, Some(Kind::N)), "Black's time ran out, but White cannot checkmate with only a king and a knight.");
    assert_eq!(flag_fall_draw(Color::B, Some(Kind::B)), "White's time ran out, but Black cannot checkmate with only a king and a bishop.");
}
