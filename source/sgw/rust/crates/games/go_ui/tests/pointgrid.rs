// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use go_ui::{App, MainWindow, refresh};
use iq_sgwplay::pads::SharedPads;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn scratch(tag: &str) -> PathBuf {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    let d = base.join(format!("go_pointgrid_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

thread_local! {
    static SW: RefCell<Option<Rc<slint::platform::software_renderer::MinimalSoftwareWindow>>> = const { RefCell::new(None) };
}

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
    pads: SharedPads,
}

impl Rig {
    fn new(tag: &str) -> Rig {
        let home = scratch(tag);
        unsafe {
            iq_common::test_support::isolate_home(&home);
            std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
            std::env::set_var("SGW_SCREENS", "1");
            std::env::set_var("SGW_OFF", "1");
            std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        }
        if std::env::var_os("GO_GRID_SHOT_CHILD").is_some() {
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
        let (win, st) = go_ui::build();
        win.window().set_size(LogicalSize::new(1600.0, 960.0));
        win.show().unwrap();
        win.invoke_focus_host();
        let pads = SharedPads::new();
        pads.plug("p1", "Pad one");
        {
            let mut a = st.borrow_mut();
            a.engine_allowed = false;
            a.cfg.path = None;
            a.sgf_dir = Some(home.display().to_string());
            a.pad_source = Box::new(pads.clone());
        }
        Rig { win, st, pads }
    }
    fn pad(&self, name: &str) {
        self.pads.press("p1", name);
        self.st.borrow_mut().pump_pads(Instant::now());
        go_ui::padnav::run(&self.win, &self.st);
        refresh(&self.win, &self.st);
    }
    fn key(&self, k: Key) {
        let t: slint::SharedString = String::from(char::from(k)).into();
        self.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        self.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    }
    fn menu_to(&self, id: usize) {
        for _ in 0..80 {
            let sel = self.win.get_menu_sel();
            if sel >= 0 && self.win.get_menu().row_data(sel as usize).is_some_and(|e| e.id as usize == id) {
                return;
            }
            self.pad("down");
        }
        panic!("the pad never reached menu entry {id}");
    }
}

fn last_move(r: &Rig) -> Option<(i32, i32)> {
    let a = r.st.borrow();
    a.game.tree.single_move(a.game.current).ok().flatten().and_then(|m| m.coords)
}

fn depth(r: &Rig) -> i64 {
    let a = r.st.borrow();
    a.game.tree.depth(a.game.current).unwrap() as i64
}


use iq_pad::focus::Point;
use iq_pad::grid::{digit_at, unreachable, PointGrid};
use iq_pad::screen::PadScreen;

impl Rig {
    fn stick(&self, x: f32, y: f32) {
        self.pads.stick("p1", x, y);
        self.st.borrow_mut().pump_pads(Instant::now());
        go_ui::padnav::run(&self.win, &self.st);
        refresh(&self.win, &self.st);
    }
    fn dpad(&self, v: Vec<iq_pad::dev::Button>) {
        for b in v {
            self.pad(b.name());
        }
    }
    fn grid(&self) -> Option<PointGrid> {
        self.st.borrow().pads.iter().find(|(p, _)| p == "p1").and_then(|(_, d)| d.grid.clone())
    }
    fn hint(&self) -> String {
        self.st.borrow().pad_grid_hint.clone()
    }
    fn window(&self) -> iq_pad::Rect {
        let s = self.win.window().size().to_logical(self.win.window().scale_factor());
        iq_pad::Rect::new(0, 0, s.width as i32, s.height as i32)
    }
    fn points(&self) -> Vec<Point> {
        let g = go_ui::padlayer::GoPad { win: &self.win, st: &self.st, by: None, guest: false, aids: true, path: "p1".into() };
        match g.dialog() {
            Some(d) => g.dialog_grid_points(&d),
            None => g.grid_points(),
        }
    }
    fn click(&self, label: &str, level2: bool) -> bool {
        let w = self.window();
        let Some(p) = self.points().into_iter().find(|p| p.label == label) else { return false };
        let (cx, cy) = p.rect.center();
        let cell = digit_at(w, cx, cy);
        self.pad("rs");
        self.dpad(iq_pad::grid::dpad_to(cell));
        if self.grid().map(|g| g.cell) != Some(cell) {
            return false;
        }
        if level2 {
            self.pad("ls");
            let sub = digit_at(iq_pad::grid::ninth(w, cell), cx, cy);
            self.dpad(iq_pad::grid::dpad_to(sub));
            if self.grid().map(|g| (g.path, g.cell)) != Some((vec![cell], sub)) {
                return false;
            }
        }
        self.pad("a");
        for _ in 0..400 {
            if self.hint().contains(&format!(": {label}.")) {
                self.pad("a");
                return self.grid().is_none();
            }
            self.pad("right");
        }
        false
    }
}

#[test]
fn the_hint_line_offers_r3_and_shows_the_grid_keys_while_open() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("gridhint");
    r.st.borrow_mut().pad_key_shown = true;
    r.pad("up");
    assert!(r.win.get_pad_key().contains(iq_pad::grid::HINT_OPEN), "{}", r.win.get_pad_key());
    r.pad("rs");
    assert!(r.win.get_pad_key().contains("D-pad: choose square") && r.win.get_pad_key().contains("Square 5"), "{}", r.win.get_pad_key());
    r.pad("b");
    assert!(r.win.get_pad_key().contains(iq_pad::grid::HINT_OPEN) && !r.win.get_pad_key().contains("D-pad: choose square"));
}

#[test]
fn the_board_the_bars_and_the_tabs_are_all_points_and_reachable() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("gridall");
    let pts = r.points();
    assert_eq!(pts.iter().filter(|p| p.id.starts_with('p') && p.id.contains('_')).count(), 19 * 19, "every intersection");
    for want in ["Pass", "Resign"] {
        assert!(pts.iter().any(|p| p.label == want), "{want} is clickable with the mouse");
    }
    let bad = unreachable(&pts, r.window());
    assert!(bad.is_empty(), "unreachable {bad:?}");
}

#[test]
fn the_dpad_moves_to_each_of_the_nine_squares_and_the_ring_follows_but_the_stick_never_does() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("gridnine");
    r.pad("rs");
    for (x, y) in [(-1.0, -1.0), (1.0, 0.0), (0.0, 1.0), (0.0, 0.0)] {
        r.stick(x, y);
        assert_eq!(r.grid().unwrap().cell, 5, "stick ({x},{y})");
    }
    for d in 1..=9u8 {
        let from = r.grid().unwrap().cell;
        r.dpad(iq_pad::grid::dpad_path(from, d));
        assert_eq!(r.grid().unwrap().cell, d);
        let m = r.win.get_pad_rings();
        let chosen = (0..m.row_count()).filter_map(|i| m.row_data(i)).find(|g| g.kind == 3).expect("a chosen cell");
        assert_eq!(chosen.label.as_str(), d.to_string());
    }
    r.pad("right");
    assert_eq!(r.grid().unwrap().cell, 7);
    r.pad("ls");
    assert_eq!(r.grid().unwrap().level(), 2);
    r.stick(1.0, 1.0);
    assert_eq!(r.grid().unwrap().cell, 5);
}

#[test]
fn a_virtual_pad_passes_and_plays_a_point_at_both_levels() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("gridclick");
    let d0 = depth(&r);
    assert!(r.click("Pass", false), "level 1 reached Pass");
    assert_eq!(depth(&r), d0 + 1, "and A passed");
    assert!(r.click("Pass", true), "level 2 reached Pass");
    assert_eq!(depth(&r), d0 + 2);
    assert!(r.click("3,3", true), "level 2 reached the 3,3 point");
    assert_eq!(last_move(&r), Some((3, 3)));
    assert!(r.click("15,15", false), "level 1 reached the 15,15 point");
}

#[test]
fn every_box_the_menu_and_the_lobby_is_reachable() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let r = Rig::new("gridbox");
    let check = |what: &str, r: &Rig| {
        let pts = r.points();
        assert!(pts.len() >= 2, "{what}: {} points", pts.len());
        let bad = unreachable(&pts, r.window());
        assert!(bad.is_empty(), "{what}: unreachable {bad:?}");
    };
    r.st.borrow_mut().dialog = 3;
    refresh(&r.win, &r.st);
    check("new game box", &r);
    let labels: Vec<String> = r.points().into_iter().map(|p| p.label).collect();
    for want in ["9", "13", "19", "OK", "Cancel"] {
        assert!(labels.contains(&want.to_string()), "{want} is clickable: {labels:?}");
    }
    r.st.borrow_mut().dialog = 0;
    refresh(&r.win, &r.st);
    r.pad("start");
    check("game menu", &r);
    r.pad("b");
    r.st.borrow_mut().open_lobby(Some("local"));
    refresh(&r.win, &r.st);
    assert!(r.win.get_lobby_open());
    check("lobby", &r);
    r.pad("rs");
    assert!(r.grid().is_some());
    r.pad("b");
    assert!(r.grid().is_none() && r.win.get_lobby_open());
    let first = r.points().into_iter().find(|p| !p.label.is_empty() && p.label.chars().count() < 20).expect("a named control").label;
    assert!(r.click(&first, false), "level 1 reached {first}");
    refresh(&r.win, &r.st);
    if r.win.get_lobby_open() {
        assert!(r.click(&first, true), "level 2 reached {first}");
    }
}

#[test]
fn pictures_of_the_grid_at_both_levels_and_traversing() {
    if std::env::var_os("GO_GRID_SHOT_CHILD").is_none() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "pictures_of_the_grid_at_both_levels_and_traversing", "--test-threads=1"])
            .env("GO_GRID_SHOT_CHILD", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        return;
    }
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = PathBuf::from("/home/user/sgw/out/pickdpad-1217/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let r = Rig::new("shots");
    let sw = SW.with(|c| c.borrow().clone()).unwrap();
    r.win.window().set_size(slint::PhysicalSize::new(1280, 800));
    refresh(&r.win, &r.st);
    let shot = |name: &str| {
        refresh(&r.win, &r.st);
        let p = dir.join(name);
        go_ui::shot::render_png(&sw, 1280, 800, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };
    let window = r.window();
    let pt = r.points().into_iter().find(|p| p.id.starts_with('p') && p.id.contains('_') && p.label == "10,10").expect("an intersection");
    let (cx, cy) = pt.rect.center();
    let cell = digit_at(window, cx, cy);
    r.pad("rs");
    r.dpad(iq_pad::grid::dpad_to(cell));
    assert_eq!(r.grid().unwrap().cell, cell);
    shot("go_1_grid.png");
    r.pad("ls");
    let sub = digit_at(iq_pad::grid::ninth(window, cell), cx, cy);
    r.dpad(iq_pad::grid::dpad_to(sub));
    assert_eq!(r.grid().unwrap().level(), 2);
    shot("go_2_finer.png");
    r.pad("a");
    r.pad("right");
    assert!(r.hint().contains("D-pad: choose point"), "{}", r.hint());
    shot("go_3_traverse.png");
}
