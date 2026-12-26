// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use i_slint_backend_testing::ElementHandle;
use kramnik::{Color, Mode};
use kramnik_ui::{App, MainWindow};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model};

fn fits(win: &MainWindow, e: &ElementHandle, what: &str, tag: &str) {
    let (p, z) = (e.absolute_position(), e.size());
    let s = win.window().size().to_logical(win.window().scale_factor());
    assert!(z.width > 1.0 && z.height > 1.0, "{tag}: {what} has no size");
    assert!(p.x >= -0.5 && p.y >= -0.5 && p.x + z.width <= s.width + 0.5 && p.y + z.height <= s.height + 0.5, "{tag}: {what} at {p:?} {z:?} is off the window {s:?}");
}

fn whole_px(v: f32, scale: f32, tag: &str) {
    let p = v * scale;
    assert!((p - p.round()).abs() < 1e-3, "{tag}: offset {v} is not on a whole pixel at {scale}");
}

#[test]
fn the_window_fits_the_column_scrolls_and_the_watcher_sees_a_watchers_window() {
    let h = common::temp_dir("layout1221_home");
    unsafe { iq_common::test_support::isolate_home(&h) };
    let sw = kramnik_ui::shot::install(1920, 1080);
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("layout1221"));
        a.preset = 1;
        assert!(a.start_hosting("Ann", 0, Color::W, "", Some("127.0.0.1")));
    }
    let port = st.borrow().net_port();
    let mk = |name: &str, watch: bool| {
        let g = Rc::new(RefCell::new(App::new()));
        g.borrow_mut().set_data_dir(&common::temp_dir("layout1221_g"));
        if watch { g.borrow_mut().start_watching(name, "127.0.0.1", port, "") } else { g.borrow_mut().start_joining(name, "127.0.0.1", port, "") }
        g
    };
    let bo = mk("Bo", false);
    let step = |others: &[&Rc<RefCell<App>>], what: &str, until: &dyn Fn() -> bool| {
        let end = Instant::now() + Duration::from_secs(10);
        while !until() {
            assert!(Instant::now() < end, "timed out: {what}");
            kramnik_ui::pump_ui(&win, &st);
            for o in others {
                o.borrow_mut().pump();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    step(&[&bo], "Bo in the room", &|| bo.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_some()));
    st.borrow_mut().room_ready();
    bo.borrow_mut().room_ready();
    let in_game = |a: &Rc<RefCell<App>>| a.borrow().game.mode == Mode::Net && a.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_none());
    step(&[&bo], "the game", &|| in_game(&st) && in_game(&bo));
    let cy = mk("Cy", true);
    let all = [&bo, &cy];
    step(&all, "Cy watches", &|| cy.borrow().watching() && in_game(&cy));
    for (i, san) in ["e4", "c5", "Nf3", "d6", "d4", "cxd4", "Nxd4", "Nf6", "Nc3", "a6"].iter().enumerate() {
        let mover = if i % 2 == 0 { st.clone() } else { bo.clone() };
        let m = mover.borrow().game.move_from_san(san).unwrap();
        mover.borrow_mut().play(m);
        step(&all, "the moves", &|| cy.borrow().game.history.len() == i + 1 && st.borrow().game.history.len() == i + 1);
    }
    for (who, line) in [(&bo, "good luck, Ann"), (&cy, "hello from the watchers' bench"), (&bo, "the newest line")] {
        assert!(who.borrow_mut().send_chat(line));
    }
    step(&all, "the lines", &|| st.borrow().chat_text().contains("the newest line") && cy.borrow().chat_text().contains("the newest line"));
    cy.borrow_mut().set_aid("eval", true);
    step(&all, "Cy's aids", &|| cy.borrow().aids_line().contains("evaluation"));
    for _ in 0..20 {
        step(&all, "a while", &|| true);
    }
    for a in [&st, &bo] {
        let line = a.borrow().aids_line();
        assert!(line.starts_with("Your aids (only you see them): ") && !line.contains("evaluation"), "a player's own line only: {line}");
    }
    kramnik_ui::refresh(&win, &st);
    assert_eq!(win.get_aid_rows().row_count(), 0, "no live line of anyone's aids during the game");
    assert!(!win.get_aids_line().contains("evaluation"), "{}", win.get_aids_line());

    let dir = std::env::var("LAYOUT_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    let ww = win.window();
    let cases: [(&str, u32, u32, f32); 9] = [
        ("1366x768_100", 1366, 768, 1.0),
        ("1366x768_125", 1366, 768, 1.25),
        ("1366x768_150", 1366, 768, 1.5),
        ("1920x1080_100", 1920, 1080, 1.0),
        ("1920x1080_125", 1920, 1080, 1.25),
        ("1920x1080_150", 1920, 1080, 1.5),
        ("1280x720_100", 1280, 720, 1.0),
        ("1280x720_125", 1280, 720, 1.25),
        ("1920x1080_text140", 1920, 1080, 1.4),
    ];
    for (name, sw_w, sw_h, scale) in cases {
        let reserve = (iq_ui::monitor::FIT_RESERVE_H * scale).round() as u32;
        let (_, _, pw, ph) = iq_ui::monitor::fit_rect((0, 0, 3200, 2000), (0, 0, sw_w, sw_h), reserve);
        sw.set_size(slint::PhysicalSize::new(pw, ph));
        ww.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: scale });
        ww.dispatch_event(WindowEvent::Resized { size: slint::PhysicalSize::new(pw, ph).to_logical(scale) });
        for (who, app) in [("player", &st), ("watcher", &cy)] {
            let tag = format!("{name} {who}");
            win.set_col_scroll(0.0);
            kramnik_ui::refresh(&win, app);
            let logical = ww.size().to_logical(scale);
            kramnik_ui::shot::render_png(&sw, pw, ph, &dir.join(format!("chess_layout_{name}_{who}.png")).to_string_lossy()).unwrap();
            assert!(logical.width >= 840.0 - 0.5 && logical.height >= 400.0 - 0.5, "{tag}: the window {logical:?} is below its smallest layout");
            assert!(win.get_wb_x() + win.get_wb_w() <= logical.width + 0.5, "{tag}: the analysis column ends at {}", win.get_wb_x() + win.get_wb_w());
            assert!(win.get_menu_height() + win.get_col_top() + win.get_col_h() <= logical.height - win.get_foot_h() + 0.5, "{tag}: the columns' foot");
            assert!(win.get_sq() * 8.0 >= 150.0, "{tag}: the board {}", win.get_sq() * 8.0);
            assert!(win.get_chat_open());
            let field = ElementHandle::find_by_element_type_name(&win, "TextInput").next().expect("the chat field");
            fits(&win, &field, "the chat field", &tag);
            let send = ElementHandle::find_by_accessible_label(&win, "Send (Enter)").next().expect("Send");
            fits(&win, &send, "Send (Enter)", &tag);
            assert!(win.get_chat_h() >= 150.0 - 0.5, "{tag}: the chat box {}", win.get_chat_h());
            let modes: Vec<String> = win.get_modes().iter().map(|m| m.to_string()).collect();
            assert_eq!(modes, ["Network game"], "{tag}");
            if who == "watcher" {
                assert!(win.get_watcher(), "{tag}");
                for (b, what) in [(win.get_r_new(), "New Game"), (win.get_r_undo(), "Undo"), (win.get_r_draw(), "Offer draw"), (win.get_r_resign(), "Resign"), (win.get_r_load(), "Load PGN")] {
                    assert!(b.w == 0.0, "{tag}: {what} is a watcher's control");
                }
                assert!(!win.get_can_end());
                for (b, what) in [(win.get_r_flip(), "Flip"), (win.get_r_save(), "Save PGN"), (win.get_r_stop(), "Stop watching")] {
                    assert!(b.w > 20.0 && b.x >= 0.0 && b.x + b.w <= logical.width + 0.5, "{tag}: {what} {b:?}");
                }
                assert_eq!(win.get_blurb().as_str(), "", "{tag}: no computer opponent's line");
            } else {
                assert!(!win.get_watcher(), "{tag}");
                assert_eq!(win.get_r_stop().w, 0.0, "{tag}");
            }
            let (max, view, content) = (win.get_col_max(), win.get_col_view_h(), win.get_col_content_h());
            if max <= 0.5 {
                assert!(content <= view + 0.5, "{tag}");
                continue;
            }
            let key = |k: Key| {
                ww.dispatch_event(WindowEvent::KeyPressed { text: k.into() });
                ww.dispatch_event(WindowEvent::KeyReleased { text: k.into() });
            };
            key(Key::End);
            let end = win.get_col_scroll();
            assert!(end > 0.0 && end <= max + 1e-3 && max - end < 1.0 / scale + 1e-3, "{tag}: End {end} of {max}");
            whole_px(end, scale, &tag);
            key(Key::Home);
            assert_eq!(win.get_col_scroll(), 0.0, "{tag}: Home");
            key(Key::PageDown);
            let pg = win.get_col_scroll();
            assert!(pg > 0.0 && pg <= view, "{tag}: Page Down {pg}");
            whole_px(pg, scale, &tag);
            key(Key::PageUp);
            assert_eq!(win.get_col_scroll(), 0.0, "{tag}: Page Up");
            key(Key::PageDown);
            assert_eq!(win.get_col_scroll(), pg, "{tag}: the same page again (no drift)");
            key(Key::Home);
            let over = LogicalPosition::new(win.get_sw_x() + 40.0, win.get_menu_height() + win.get_col_top() + 20.0);
            ww.dispatch_event(WindowEvent::PointerMoved { position: over });
            ww.dispatch_event(WindowEvent::PointerScrolled { position: over, delta_x: 0.0, delta_y: -60.0 });
            let wh = win.get_col_scroll();
            assert!((wh - 60.0f32.min(max)).abs() <= 1.0, "{tag}: a wheel notch: {wh}");
            whole_px(wh, scale, &tag);
            let (bx, by, bh) = (win.get_sw_x() + win.get_wa_w() + 1.0 + 6.0, win.get_menu_height() + win.get_col_top(), view);
            let thumb_h = bh.min((bh * view / content).max(32.0));
            let thumb_y = |off: f32| by + (bh - thumb_h) * (off / max).clamp(0.0, 1.0);
            ww.dispatch_event(WindowEvent::PointerScrolled { position: LogicalPosition::new(bx, by + 4.0), delta_x: 0.0, delta_y: 60.0 });
            assert_eq!(win.get_col_scroll(), 0.0, "{tag}: the wheel over the bar");
            let below = LogicalPosition::new(bx, (thumb_y(0.0) + thumb_h + by + bh) / 2.0);
            if below.y > thumb_y(0.0) + thumb_h + 2.0 {
                ww.dispatch_event(WindowEvent::PointerPressed { position: below, button: PointerEventButton::Left });
                ww.dispatch_event(WindowEvent::PointerReleased { position: below, button: PointerEventButton::Left });
                assert_eq!(win.get_col_scroll(), pg, "{tag}: a click on the track");
                key(Key::Home);
            }
            let grab = LogicalPosition::new(bx, thumb_y(0.0) + thumb_h / 2.0);
            ww.dispatch_event(WindowEvent::PointerPressed { position: grab, button: PointerEventButton::Left });
            for k in 1..=4 {
                ww.dispatch_event(WindowEvent::PointerMoved { position: LogicalPosition::new(bx, grab.y + k as f32 * bh / 3.0) });
            }
            ww.dispatch_event(WindowEvent::PointerReleased { position: LogicalPosition::new(bx, grab.y + bh), button: PointerEventButton::Left });
            assert_eq!(win.get_col_scroll(), end, "{tag}: dragged to the end");
            kramnik_ui::refresh(&win, app);
            assert_eq!(win.get_col_scroll(), end, "{tag}: a redraw keeps the offset (no back and forth)");
            kramnik_ui::shot::render_png(&sw, pw, ph, &dir.join(format!("chess_layout_{name}_{who}_end.png")).to_string_lossy()).unwrap();
            key(Key::Home);
        }
    }
    cy.borrow_mut().leave_network();
    assert!(!cy.borrow().watching() && cy.borrow().net.is_none());
    for a in [&st, &bo, &cy] {
        a.borrow_mut().leave_quietly();
    }
}
