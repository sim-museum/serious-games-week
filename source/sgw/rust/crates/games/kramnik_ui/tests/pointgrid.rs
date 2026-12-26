// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use iq_sgwplay::pads::SharedPads;
use kramnik_ui::{App, MainWindow, refresh};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

thread_local! {
    static SW: RefCell<Option<Rc<slint::platform::software_renderer::MinimalSoftwareWindow>>> = const { RefCell::new(None) };
}

fn window(pads: &SharedPads) -> (MainWindow, Rc<RefCell<App>>) {
    let h = std::env::temp_dir().join(format!("kramnik_ui_pointgrid_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    let _ = std::fs::remove_file(h.join(".config/sgw/lobby_kramnikchess.json"));
    if std::env::var_os("KRAMNIK_GRID_SHOT_CHILD").is_some() {
        use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
        struct One(Rc<MinimalSoftwareWindow>);
        impl slint::platform::Platform for One {
            fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
                Ok(self.0.clone())
            }
        }
        let sw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        slint::platform::set_platform(Box::new(One(sw.clone()))).unwrap();
        sw.set_size(slint::PhysicalSize::new(1280, 800));
        SW.with(|c| *c.borrow_mut() = Some(sw));
    } else {
        i_slint_backend_testing::init_no_event_loop();
    }
    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        let d = std::env::temp_dir().join(format!("kramnik_ui_pointgrid_data_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        a.set_data_dir(&d);
        a.configure_engines(kramnik::uci_engine::EngineEnv::new(kramnik_ui::play::find_root()));
        a.pad_source = Box::new(pads.clone());
    }
    refresh(&win, &st);
    (win, st)
}

fn press(pads: &SharedPads, win: &MainWindow, st: &Rc<RefCell<App>>, name: &str) {
    pads.press("p1", name);
    st.borrow_mut().pump_pads(Instant::now());
    kramnik_ui::padnav::run(win, st);
    refresh(win, st);
}

fn pad() -> SharedPads {
    let pads = SharedPads::new();
    pads.plug("p1", "Pad one");
    pads
}

fn key(win: &MainWindow, k: Key) {
    let t: slint::SharedString = String::from(char::from(k)).into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}


fn sq(name: &str) -> usize {
    let b = name.as_bytes();
    (7 - (b[1] - b'1') as usize) * 8 + (b[0] - b'a') as usize
}

use iq_pad::focus::Point;
use iq_pad::grid::{digit_at, unreachable, PointGrid};
use iq_pad::screen::PadScreen;
use slint::Model;

fn stick(pads: &SharedPads, win: &MainWindow, st: &Rc<RefCell<App>>, x: f32, y: f32) {
    pads.stick("p1", x, y);
    st.borrow_mut().pump_pads(Instant::now());
    kramnik_ui::padnav::run(win, st);
    refresh(win, st);
}

fn dpad(pads: &SharedPads, win: &MainWindow, st: &Rc<RefCell<App>>, v: Vec<iq_pad::dev::Button>) {
    for b in v {
        press(pads, win, st, b.name());
    }
}

fn grid(st: &Rc<RefCell<App>>) -> Option<PointGrid> {
    st.borrow().pads.iter().find(|(p, _)| p == "p1").and_then(|(_, d)| d.grid.clone())
}

fn window_rect(win: &MainWindow) -> iq_pad::Rect {
    let s = win.window().size().to_logical(win.window().scale_factor());
    iq_pad::Rect::new(0, 0, s.width as i32, s.height as i32)
}

fn points(win: &MainWindow, st: &Rc<RefCell<App>>) -> Vec<Point> {
    let g = kramnik_ui::padlayer::KramnikPad { win, st, by: None, guest: false, path: "p1".into() };
    match g.dialog() {
        Some(d) => g.dialog_grid_points(&d),
        None => g.grid_points(),
    }
}

fn click(pads: &SharedPads, win: &MainWindow, st: &Rc<RefCell<App>>, label: &str, level2: bool) -> bool {
    let w = window_rect(win);
    let Some(p) = points(win, st).into_iter().find(|p| p.label.starts_with(label)) else { return false };
    let (cx, cy) = p.rect.center();
    let cell = digit_at(w, cx, cy);
    press(pads, win, st, "rs");
    dpad(pads, win, st, iq_pad::grid::dpad_to(cell));
    if grid(st).map(|g| g.cell) != Some(cell) {
        return false;
    }
    if level2 {
        press(pads, win, st, "ls");
        let sub = digit_at(iq_pad::grid::ninth(w, cell), cx, cy);
        dpad(pads, win, st, iq_pad::grid::dpad_to(sub));
        if grid(st).map(|g| (g.path, g.cell)) != Some((vec![cell], sub)) {
            return false;
        }
    }
    press(pads, win, st, "a");
    for _ in 0..80 {
        if st.borrow().pad_grid_hint.contains(&format!(": {}", p.label)) {
            press(pads, win, st, "a");
            return grid(st).is_none();
        }
        press(pads, win, st, "right");
    }
    false
}

#[test]
fn the_hint_line_offers_r3_and_shows_the_grid_keys_while_open() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    st.borrow_mut().pad_key_shown = true;
    press(&pads, &win, &st, "up");
    assert!(win.get_pad_key().contains(iq_pad::grid::HINT_OPEN), "{}", win.get_pad_key());
    press(&pads, &win, &st, "rs");
    assert!(win.get_pad_key().contains("D-pad: choose square") && win.get_pad_key().contains("Square 5"), "{}", win.get_pad_key());
    press(&pads, &win, &st, "b");
    assert!(win.get_pad_key().contains(iq_pad::grid::HINT_OPEN) && !win.get_pad_key().contains("D-pad: choose square"));
}

#[test]
fn the_board_the_buttons_and_the_menu_are_all_points_and_reachable() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    let pts = points(&win, &st);
    assert!(pts.iter().filter(|p| p.id.starts_with("sq")).count() == 64, "the 64 squares");
    let off = win.get_menu_height().round() as i32;
    for mut c in kramnik_ui::padlayer::command_points(&win, false) {
        c.rect.y += off;
        assert!(pts.iter().any(|p| p.rect == c.rect || (p.rect.center() == c.rect.center())), "{} is a point", c.label);
    }
    let bad = unreachable(&pts, window_rect(&win));
    assert!(bad.is_empty(), "unreachable {bad:?}");
}

#[test]
fn the_dpad_moves_to_each_of_the_nine_squares_and_the_ring_follows_but_the_stick_never_does() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    press(&pads, &win, &st, "rs");
    for (x, y) in [(-1.0, -1.0), (1.0, 0.0), (0.0, 1.0), (0.0, 0.0)] {
        stick(&pads, &win, &st, x, y);
        assert_eq!(grid(&st).unwrap().cell, 5, "stick ({x},{y})");
    }
    for d in 1..=9u8 {
        let from = grid(&st).unwrap().cell;
        dpad(&pads, &win, &st, iq_pad::grid::dpad_path(from, d));
        assert_eq!(grid(&st).unwrap().cell, d);
        let m = win.get_pad_rings();
        let chosen = (0..m.row_count()).filter_map(|i| m.row_data(i)).find(|r| r.kind == 3).expect("a chosen cell");
        assert_eq!(chosen.label.as_str(), d.to_string());
    }
    press(&pads, &win, &st, "right");
    assert_eq!(grid(&st).unwrap().cell, 7);
    press(&pads, &win, &st, "ls");
    assert_eq!(grid(&st).unwrap().level(), 2);
    stick(&pads, &win, &st, 1.0, 1.0);
    assert_eq!(grid(&st).unwrap().cell, 5);
}

#[test]
fn a_virtual_pad_clicks_flip_and_a_square_at_both_levels() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    let before = st.borrow().orient;
    assert!(click(&pads, &win, &st, "Flip", false), "level 1 reached Flip");
    assert_ne!(st.borrow().orient, before);
    assert!(click(&pads, &win, &st, "Flip", true), "level 2 reached Flip");
    assert_eq!(st.borrow().orient, before);
    let e2 = format!("{},{}", 4, 6);
    let _ = e2;
    let p = points(&win, &st).into_iter().find(|p| p.id == format!("sq{}", sq("e2"))).unwrap();
    let w = window_rect(&win);
    let (cx, cy) = p.rect.center();
    let cell = digit_at(w, cx, cy);
    press(&pads, &win, &st, "rs");
    dpad(&pads, &win, &st, iq_pad::grid::dpad_to(cell));
    press(&pads, &win, &st, "a");
    for _ in 0..80 {
        if grid(&st).and_then(|g| g.chosen(w, &points(&win, &st))).is_some_and(|c| c.id == p.id) {
            break;
        }
        press(&pads, &win, &st, "right");
    }
    press(&pads, &win, &st, "a");
    assert_eq!(st.borrow().selected, Some(sq("e2")), "the grid picked the pawn up");
}

#[test]
fn every_dialog_and_box_is_reachable() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    let check = |what: &str, st: &Rc<RefCell<App>>, win: &MainWindow| {
        let pts = points(win, st);
        assert!(pts.len() >= 2, "{what}: {} points", pts.len());
        let bad = unreachable(&pts, window_rect(win));
        assert!(bad.is_empty(), "{what}: unreachable {bad:?}");
    };
    press(&pads, &win, &st, "start");
    check("game menu", &st, &win);
    press(&pads, &win, &st, "b");
    win.invoke_choose_opponent();
    refresh(&win, &st);
    check("opponent chooser", &st, &win);
    assert!(points(&win, &st).len() >= 4);
    press(&pads, &win, &st, "b");
    st.borrow_mut().open_lobby(Some("local"));
    refresh(&win, &st);
    assert!(win.get_lobby_open());
    check("lobby", &st, &win);
    press(&pads, &win, &st, "rs");
    assert!(grid(&st).is_some());
    press(&pads, &win, &st, "b");
    assert!(grid(&st).is_none() && win.get_lobby_open());
    let first = points(&win, &st).into_iter().find(|p| !p.label.is_empty() && p.label.chars().count() < 20).expect("a named control").label;
    assert!(click(&pads, &win, &st, &first, false), "level 1 reached {first}");
    refresh(&win, &st);
    if win.get_lobby_open() {
        assert!(click(&pads, &win, &st, &first, true), "level 2 reached {first}");
    }
}

#[test]
fn pictures_of_the_grid_at_both_levels_and_traversing() {
    if std::env::var_os("KRAMNIK_GRID_SHOT_CHILD").is_none() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "pictures_of_the_grid_at_both_levels_and_traversing", "--test-threads=1"])
            .env("KRAMNIK_GRID_SHOT_CHILD", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        return;
    }
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::path::PathBuf::from("/home/user/sgw/out/pickdpad-1217/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let pads = pad();
    let (win, st) = window(&pads);
    let sw = SW.with(|c| c.borrow().clone()).unwrap();
    win.window().set_size(slint::PhysicalSize::new(1280, 800));
    refresh(&win, &st);
    let shot = |name: &str| {
        refresh(&win, &st);
        let p = dir.join(name);
        kramnik_ui::shot::render_png(&sw, 1280, 800, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };
    let w = window_rect(&win);
    let pt = points(&win, &st).into_iter().find(|p| p.id == format!("sq{}", sq("e2"))).expect("the e2 square");
    let (cx, cy) = pt.rect.center();
    let cell = digit_at(w, cx, cy);
    press(&pads, &win, &st, "rs");
    dpad(&pads, &win, &st, iq_pad::grid::dpad_to(cell));
    assert_eq!(grid(&st).unwrap().cell, cell);
    shot("kramnik_1_grid.png");
    press(&pads, &win, &st, "ls");
    let sub = digit_at(iq_pad::grid::ninth(w, cell), cx, cy);
    dpad(&pads, &win, &st, iq_pad::grid::dpad_to(sub));
    assert_eq!(grid(&st).unwrap().level(), 2);
    shot("kramnik_2_finer.png");
    press(&pads, &win, &st, "a");
    press(&pads, &win, &st, "right");
    assert!(st.borrow().pad_grid_hint.contains("D-pad: choose point"), "{}", st.borrow().pad_grid_hint);
    shot("kramnik_3_traverse.png");
}

#[test]
fn the_ring_marks_each_menu_heading_while_traversing() {
    if std::env::var_os("KRAMNIK_GRID_SHOT_CHILD").is_none() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "the_ring_marks_each_menu_heading_while_traversing", "--test-threads=1"])
            .env("KRAMNIK_GRID_SHOT_CHILD", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        return;
    }
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    let sw = SW.with(|c| c.borrow().clone()).unwrap();
    win.window().set_size(slint::PhysicalSize::new(1280, 800));
    refresh(&win, &st);
    let menu_h = win.get_menu_height();
    let w = window_rect(&win);
    let heads: Vec<Point> = points(&win, &st).into_iter().filter(|p| (p.rect.y as f32) < menu_h).collect();
    assert!(heads.len() >= 5, "the menu headings are points: {heads:?}");
    for (k, p) in heads.iter().enumerate() {
        let (cx, cy) = p.rect.center();
        press(&pads, &win, &st, "rs");
        dpad(&pads, &win, &st, iq_pad::grid::dpad_to(digit_at(w, cx, cy)));
        press(&pads, &win, &st, "a");
        for _ in 0..80 {
            if st.borrow().pad_grid_hint.contains(&format!(": {}", p.label)) {
                break;
            }
            press(&pads, &win, &st, "right");
        }
        assert!(st.borrow().pad_grid_hint.contains(&format!(": {}", p.label)), "{} not reached: {}", p.label, st.borrow().pad_grid_hint);
        let rings = win.get_pad_rings();
        let rings: Vec<_> = (0..slint::Model::row_count(&rings)).filter_map(|i| slint::Model::row_data(&rings, i)).collect();
        let g = rings.iter().find(|g| g.kind != 2 && g.kind != 3 && (g.x - p.rect.x as f32).abs() < 1.0 && (g.y - p.rect.y as f32).abs() < 1.0);
        let g = g.unwrap_or_else(|| panic!("no ring on {} {:?}: {:?}", p.label, p.rect, rings.iter().map(|g| (g.kind, g.x, g.y, g.w, g.h)).collect::<Vec<_>>()));
        assert!(g.y < menu_h && g.y + g.h <= menu_h + 1.0, "{}: the ring lies on the menu bar: {} + {}", p.label, g.y, g.h);
        if k == 0 {
            if let Some(f) = std::env::var_os("KRAMNIK_MENU_RING_SHOT") {
                refresh(&win, &st);
                kramnik_ui::shot::render_png(&sw, 1280, 800, &f.to_string_lossy()).unwrap();
            }
        }
        for _ in 0..4 {
            if grid(&st).is_none() {
                break;
            }
            press(&pads, &win, &st, "b");
        }
    }
    assert!(!win.get_zoomed());
}
