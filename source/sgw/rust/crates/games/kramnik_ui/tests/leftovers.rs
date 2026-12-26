// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;

use kramnik::cmbook::Comment;
use kramnik_ui::dialogs::{html_markdown, rich};
use kramnik_ui::legacy::{migrate_at, qsettings_path_at};
use kramnik_ui::{App, MainWindow, refresh};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize};

fn sq(name: &str) -> usize {
    let b = name.as_bytes();
    (7 - (b[1] - b'1') as usize) * 8 + (b[0] - b'a') as usize
}

fn window() -> (MainWindow, std::rc::Rc<std::cell::RefCell<App>>) {
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    (win, st)
}

fn temp(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("kramnik_ui_leftovers_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

const PROMO_FEN: &str = "7k/4P3/8/8/8/8/8/4K3 w - - 0 1";

#[test]
fn dragging_a_pawn_onto_the_last_rank_asks_what_it_becomes_2d() {
    hermetic_home();
    let (win, st) = window();
    st.borrow_mut().set_fen(PROMO_FEN).unwrap();
    refresh(&win, &st);
    let s = win.get_sq();
    let at = |name: &str| {
        let (c, r) = ((sq(name) & 7) as f32, (sq(name) >> 3) as f32);
        LogicalPosition::new(win.get_board_ox() + (c + 0.5) * s, win.get_board_oy() + (r + 0.5) * s)
    };
    let w = win.window();
    let (from, to) = (at("e7"), at("e8"));
    w.dispatch_event(WindowEvent::PointerMoved { position: from });
    w.dispatch_event(WindowEvent::PointerPressed { position: from, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerMoved { position: to });
    w.dispatch_event(WindowEvent::PointerReleased { position: to, button: PointerEventButton::Left });
    assert!(win.get_promo_open(), "the promotion choice is open after the drop");
    assert_eq!(st.borrow().pending.len(), 4);
    win.invoke_promo_chosen(0);
    assert_eq!(st.borrow().game.history.len(), 1);
    assert!(st.borrow().game.history[0].san.starts_with("e8=Q"), "{}", st.borrow().game.history[0].san);
}

#[test]
fn dragging_a_pawn_onto_the_last_rank_asks_what_it_becomes_3d() {
    hermetic_home();
    let (win, st) = window();
    {
        let mut a = st.borrow_mut();
        a.set_fen(PROMO_FEN).unwrap();
        a.set_board_style(true);
    }
    refresh(&win, &st);
    let (bw, bh) = (win.get_board_w(), win.get_board_h());
    let (x0, y0) = st.borrow().scene.pixel_of(sq("e7"), 0.3, bw, bh);
    let (x1, y1) = st.borrow().scene.pixel_of(sq("e8"), 0.35, bw, bh);
    {
        let mut a = st.borrow_mut();
        a.pointer3d(0, 0, x0, y0, bw, bh);
        for k in 1..=4 {
            let f = k as f32 / 4.0;
            a.pointer3d(2, 2, x0 + (x1 - x0) * f, y0 + (y1 - y0) * f, bw, bh);
        }
        a.pointer3d(1, 0, x1, y1, bw, bh);
        assert_eq!(a.pending.len(), 4, "the choice of piece is waiting");
        let m = a.pending[0];
        a.try_move(m);
        assert!(a.game.history[0].san.starts_with("e8=Q"), "{}", a.game.history[0].san);
    }
}

#[test]
fn data_saved_under_the_former_name_moves_once() {
    hermetic_home();
    let home = temp("legacy");
    let old_data = home.join(".local/share/chessIQ");
    std::fs::create_dir_all(&old_data).unwrap();
    std::fs::write(old_data.join("profile.json"), "{}").unwrap();
    std::fs::create_dir_all(home.join(".config/chessiq")).unwrap();
    std::fs::write(home.join(".config/chessiq/bookmem.json"), "{\"a\": 1}").unwrap();
    let moved = migrate_at(&home, false);
    assert_eq!(moved.len(), 2);
    assert!(home.join(".local/share/kramnikChess/profile.json").exists());
    assert!(!old_data.exists());
    assert_eq!(std::fs::read_to_string(home.join(".config/kramnikChess/bookmem.json")).unwrap(), "{\"a\": 1}");
    assert!(migrate_at(&home, false).is_empty());
    std::fs::create_dir_all(&old_data).unwrap();
    std::fs::write(old_data.join("profile.json"), "{\"old\": 1}").unwrap();
    assert!(migrate_at(&home, false).is_empty(), "the new folder exists: the old one is left alone");
    assert_eq!(std::fs::read_to_string(home.join(".local/share/kramnikChess/profile.json")).unwrap(), "{}");
    let home2 = temp("legacy2");
    std::fs::create_dir_all(home2.join(".local/share/chessIQ")).unwrap();
    assert!(migrate_at(&home2, true).is_empty());
    assert!(home2.join(".local/share/chessIQ").exists());
    assert_eq!(qsettings_path_at(&home), home.join("sim-museum/chessIQ.conf"));
}

#[test]
fn the_mentors_comment_shows_in_the_game_column() {
    hermetic_home();
    let (win, st) = window();
    let mut map = HashMap::new();
    map.insert("e4".to_string(), Comment { eco: "B00".into(), name: "King's Pawn".into(), text: "Takes the centre and opens lines for the queen and bishop.".into(), squares: vec![], arrows: vec![] });
    st.borrow_mut().mentor.set(map);
    refresh(&win, &st);
    assert!(!win.get_mentor_on(), "no comment on the empty board");
    assert!(st.borrow_mut().play_token("e2e4"));
    refresh(&win, &st);
    assert_eq!(st.borrow().mentor_html(1), "<b>Mentor: B00 King's Pawn</b>: Takes the centre and opens lines for the queen and bishop.");
    assert!(win.get_mentor_on());
    assert!(st.borrow_mut().play_token("e7e5"));
    refresh(&win, &st);
    assert!(!win.get_mentor_on(), "no comment for 1.e4 e5 in this book");
}

#[test]
fn lesson_html_becomes_markdown_for_rich_text() {
    hermetic_home();
    let md = html_markdown("<h2>Why it matters</h2><p>You may take <b>your own</b> pieces &amp; that is <i>legal</i> * here.</p><ol><li>one</li><li>two</li></ol>");
    assert_eq!(md, "**Why it matters**\n\nYou may take **your own** pieces & that is *legal* \\* here.\n\n1. one\n2. two");
    assert!(slint::StyledText::from_markdown(&md).is_ok());
    let _ = rich("<b>x</b>");
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
