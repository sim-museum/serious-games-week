// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;

use iq_pad::grid::{digit_at, unreachable};
use iq_pad::screen::PadScreen;
use iq_sgwplay::pads::SharedPads;
use sgw::week::{Child, Ctl, LaunchCmd, Menu, Spawner, Week, build_menu_with};
use slint::{ComponentHandle, Model};

struct FakeChild(Rc<RefCell<bool>>);
impl Child for FakeChild {
    fn running(&mut self) -> bool {
        *self.0.borrow()
    }
}
#[derive(Clone, Default)]
struct Fake {
    alive: Rc<RefCell<bool>>,
}
impl Spawner for Fake {
    fn spawn(&self, _cmd: &LaunchCmd) -> io::Result<Box<dyn Child>> {
        *self.alive.borrow_mut() = true;
        Ok(Box::new(FakeChild(self.alive.clone())))
    }
}

struct Bed {
    pads: SharedPads,
    menu: Menu,
    ctl: Ctl,
    _t: slint::Timer,
}

fn bed(home: &PathBuf) -> Bed {
    std::fs::create_dir_all(home).unwrap();
    unsafe { iq_common::test_support::isolate_home(home) };
    if std::env::var_os("SGW_GRID_SHOT_CHILD").is_none() {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(i_slint_backend_testing::init_no_event_loop);
    }
    let pads = SharedPads::new();
    let week = Week::new(Box::new(Fake::default()), PathBuf::from("/fake/path/sgw"), Some(PathBuf::from("/fake/suite")));
    let (menu, t, ctl) = build_menu_with(week, Box::new(pads.clone()), false);
    menu.show().unwrap();
    pads.plug("/dev/pad1", "Pad One");
    ctl.pump();
    Bed { pads, menu, ctl, _t: t }
}

impl Bed {
    fn press(&self, name: &str) {
        self.pads.press("/dev/pad1", name);
        self.ctl.pump_at(std::time::Instant::now() + std::time::Duration::from_secs(5));
    }
    fn stick(&self, x: f32, y: f32) {
        self.pads.stick("/dev/pad1", x, y);
        self.ctl.pump_at(std::time::Instant::now() + std::time::Duration::from_secs(5));
    }
    fn dpad(&self, v: Vec<iq_pad::dev::Button>) {
        for b in v {
            self.press(b.name());
        }
    }
    fn window(&self) -> iq_pad::Rect {
        let s = self.menu.window().size().to_logical(self.menu.window().scale_factor());
        iq_pad::Rect::new(0, 0, s.width as i32, s.height as i32)
    }
    fn points(&self) -> Vec<iq_pad::focus::Point> {
        let g = sgw::weekpad::WeekPad { menu: &self.menu };
        match g.dialog() {
            Some(d) => g.dialog_grid_points(&d),
            None => g.grid_points(),
        }
    }
    fn hint(&self) -> String {
        self.menu.get_pad_hint().to_string()
    }
    fn click(&self, label: &str, level2: bool) -> bool {
        let w = self.window();
        let Some(p) = self.points().into_iter().find(|p| p.label.starts_with(label)) else { return false };
        let (cx, cy) = p.rect.center();
        let cell = digit_at(w, cx, cy);
        self.press("rs");
        self.dpad(iq_pad::grid::dpad_to(cell));
        if !self.hint().contains(&format!("Square {cell}")) {
            return false;
        }
        if level2 {
            self.press("ls");
            let sub = digit_at(iq_pad::grid::ninth(w, cell), cx, cy);
            self.dpad(iq_pad::grid::dpad_to(sub));
            if !self.hint().contains(&format!("Square {cell} > {sub}")) {
                return false;
            }
        }
        self.press("a");
        for _ in 0..80 {
            if self.hint().contains(&format!(": {}", p.label)) {
                self.press("a");
                return !self.hint().contains("A: click");
            }
            self.press("right");
        }
        false
    }
}

#[test]
fn the_week_menu_and_its_lobby_are_reached_by_the_grid() {
    let base = match std::env::var_os("SGW_TEST_HOME") {
        Some(h) => PathBuf::from(h),
        None => PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sgw_pointgrid_{}", std::process::id())),
    };
    let b = bed(&base.join("a"));
    assert!(b.hint().contains(iq_pad::grid::HINT_OPEN), "{}", b.hint());
    b.press("rs");
    assert!(b.hint().contains("D-pad: choose square") && b.hint().contains("Square 5"), "{}", b.hint());
    b.press("b");
    assert!(b.hint().contains(iq_pad::grid::HINT_OPEN) && !b.hint().contains("D-pad: choose square"), "B right after R3 ends pick mode");
    let pts = b.points();
    let labels: Vec<&str> = pts.iter().map(|p| p.label.as_str()).collect();
    assert!(pts.len() >= 8, "{labels:?}");
    for want in ["About", "Global settings"] {
        assert!(labels.iter().any(|l| l.starts_with(want)), "{want} in {labels:?}");
    }
    let bad = unreachable(&pts, b.window());
    assert!(bad.is_empty(), "unreachable {bad:?}");
    b.press("rs");
    for (x, y) in [(-1.0, -1.0), (1.0, 0.0), (0.0, 1.0), (0.0, 0.0)] {
        b.stick(x, y);
        assert!(b.hint().contains("Square 5"), "stick ({x},{y}): {}", b.hint());
    }
    let mut at = 5u8;
    for d in [7u8, 9, 1, 3, 8, 2, 4, 6] {
        b.dpad(iq_pad::grid::dpad_path(at, d));
        at = d;
        assert!(b.hint().contains(&format!("Square {d}")), "{d}: {}", b.hint());
        let m = b.menu.get_pad_rings();
        let chosen = (0..m.row_count()).filter_map(|i| m.row_data(i)).find(|r| r.kind == 3).expect("a chosen cell");
        assert_eq!(chosen.label.as_str(), d.to_string());
    }
    b.press("right");
    assert!(b.hint().contains("Square 4"), "the D-pad wraps from 6 to 4: {}", b.hint());
    b.press("b");
    assert!(b.click("About", false), "level 1 reached About");
    assert!(b.menu.get_about_open(), "A clicked About");
    let pts = b.points();
    assert!(pts.iter().any(|p| p.label == "Close"), "the box's Close is a point");
    assert!(unreachable(&pts, b.window()).is_empty());
    assert!(b.click("Close", true), "level 2 reached Close");
    assert!(!b.menu.get_about_open(), "A clicked Close");
    let b = bed(&base.join("b"));
    let day = b.points().into_iter().find(|p| p.label.contains("Kramnik")).expect("Wednesday's tile");
    iq_ui::pointscan::click_id(b.menu.window(), &day.id);
    b.ctl.pump();
    assert!(b.menu.get_choice_open(), "the single / multiplayer question");
    let pts = b.points();
    assert!(pts.iter().any(|p| p.label.contains("Multiplayer")), "{:?}", pts.iter().map(|p| &p.label).collect::<Vec<_>>());
    assert!(unreachable(&pts, b.window()).is_empty());
    assert!(b.click("Multiplayer", true), "level 2 reached Multiplayer");
    b.ctl.pump_at(std::time::Instant::now() + std::time::Duration::from_secs(5));
    assert!(b.menu.get_lobby_open(), "the lobby opened");
    let pts = b.points();
    assert!(pts.len() >= 3, "{:?}", pts.iter().map(|p| &p.label).collect::<Vec<_>>());
    assert!(unreachable(&pts, b.window()).is_empty(), "the lobby's points");
    b.press("rs");
    assert!(b.hint().contains("D-pad: choose square"));
    b.press("b");
    assert!(b.menu.get_lobby_open() && !b.hint().contains("D-pad: choose square"));
    assert!(b.click("Cancel", false) || b.click("Cancel", true), "the grid reached the lobby's Cancel");
    assert!(!b.menu.get_lobby_open(), "A clicked Cancel");
}

#[test]
fn pictures_of_the_grid_at_both_levels_and_traversing() {
    use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
    if std::env::var_os("SGW_GRID_SHOT_CHILD").is_none() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "pictures_of_the_grid_at_both_levels_and_traversing", "--test-threads=1"])
            .env("SGW_GRID_SHOT_CHILD", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        return;
    }
    struct One(Rc<MinimalSoftwareWindow>);
    impl slint::platform::Platform for One {
        fn create_window_adapter(&self) -> Result<Rc<dyn slint::platform::WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }
    let sw = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(One(sw.clone()))).unwrap();
    sw.set_size(slint::PhysicalSize::new(1280, 800));
    let dir = PathBuf::from("/home/user/sgw/out/pickdpad-1217/shots");
    std::fs::create_dir_all(&dir).unwrap();
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sgw_pointgrid_shots_{}", std::process::id()));
    let b = bed(&home);
    b.menu.window().set_size(slint::PhysicalSize::new(1280, 800));
    b.ctl.pump();
    let shot = |name: &str| {
        b.ctl.pump();
        let p = dir.join(name);
        sgw::shot::render_png(&sw, 1280, 800, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };
    let w = b.window();
    let pt = b.points().into_iter().find(|p| p.label.starts_with("Wednesday")).or_else(|| b.points().into_iter().find(|p| p.label.starts_with("About"))).expect("a tile");
    let (cx, cy) = pt.rect.center();
    let cell = digit_at(w, cx, cy);
    b.press("rs");
    b.dpad(iq_pad::grid::dpad_to(cell));
    assert!(b.hint().contains(&format!("Square {cell}")), "{}", b.hint());
    shot("week_1_grid.png");
    b.press("ls");
    let sub = digit_at(iq_pad::grid::ninth(w, cell), cx, cy);
    b.dpad(iq_pad::grid::dpad_to(sub));
    assert!(b.hint().contains(&format!("Square {cell} > {sub}")), "{}", b.hint());
    shot("week_2_finer.png");
    b.press("a");
    b.press("right");
    assert!(b.hint().contains("D-pad: choose point"), "{}", b.hint());
    shot("week_3_traverse.png");
}
