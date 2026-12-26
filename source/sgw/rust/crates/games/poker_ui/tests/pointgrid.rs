// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use iq_sgwplay::pads::SharedPads;
use poker_ui::{App, MainWindow};
use slint::{ComponentHandle, LogicalSize, Model};

fn scratch(tag: &str) -> PathBuf {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    let d = base.join(format!("poker_padnav_{tag}_{}", std::process::id()));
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
            std::env::set_var("XDG_CONFIG_HOME", &home);
            std::env::set_var("SGW_OFF", "1");
            std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        }
        if std::env::var_os("POKER_GRID_SHOT_CHILD").is_some() {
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
        let (win, st) = poker_ui::build_seeded(20261201);
        win.window().set_size(LogicalSize::new(1800.0, 1000.0));
        win.show().unwrap();
        let pads = SharedPads::new();
        pads.plug("p1", "Pad one");
        {
            let mut a = st.borrow_mut();
            a.pad_source = Box::new(pads.clone());
            a.files_dir = Some(home);
        }
        st.borrow_mut().pump_pads(Instant::now());
        poker_ui::sync(&win, &st);
        Rig { win, st, pads }
    }
    fn pad(&self, name: &str) {
        self.pads.press("p1", name);
        self.st.borrow_mut().pump_pads(Instant::now());
        poker_ui::padnav::run(&self.win, &self.st);
    }
    fn key(&self, text: &str) {
        let t: slint::SharedString = text.into();
        self.win.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: t.clone() });
        self.win.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: t });
    }
    fn tick(&self) {
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(100));
        slint::platform::update_timers_and_animations();
    }
    fn to_hero(&self) {
        self.key("n");
        for _ in 0..400 {
            if self.st.borrow().hero_turn() {
                return;
            }
            self.tick();
        }
        panic!("the hero never got a turn");
    }
}


use iq_pad::focus::Point;

impl Rig {
    fn stick(&self, x: f32, y: f32) {
        self.pads.stick("p1", x, y);
        self.st.borrow_mut().pump_pads(Instant::now());
        poker_ui::padnav::run(&self.win, &self.st);
    }
    fn dpad(&self, v: Vec<iq_pad::dev::Button>) {
        for b in v {
            self.pad(b.name());
        }
    }
    fn hint(&self) -> String {
        self.win.get_pad_hint().to_string()
    }
    fn grid(&self) -> Option<iq_pad::grid::PointGrid> {
        self.st.borrow().pad.as_ref().and_then(|d| d.grid.clone())
    }
    fn window(&self) -> iq_pad::Rect {
        let s = self.win.window().size().to_logical(self.win.window().scale_factor());
        iq_pad::Rect::new(0, 0, s.width as i32, s.height as i32)
    }
    fn points(&self) -> Vec<Point> {
        use iq_pad::screen::PadScreen;
        let g = poker_ui::padlayer::PokerPad { win: &self.win, st: &self.st };
        match g.dialog() {
            Some(d) => g.dialog_grid_points(&d),
            None => g.grid_points(),
        }
    }
    fn click(&self, label: &str, level2: bool) -> bool {
        use iq_pad::grid::digit_at;
        let window = self.window();
        let Some(p) = self.points().into_iter().find(|p| p.label.starts_with(label)) else { return false };
        let (cx, cy) = p.rect.center();
        let cell = digit_at(window, cx, cy);
        self.pad("rs");
        self.dpad(iq_pad::grid::dpad_to(cell));
        if self.grid().map(|g| g.cell) != Some(cell) {
            return false;
        }
        if level2 {
            self.pad("ls");
            let sub = digit_at(iq_pad::grid::ninth(window, cell), cx, cy);
            self.dpad(iq_pad::grid::dpad_to(sub));
            if self.grid().map(|g| (g.path, g.cell)) != Some((vec![cell], sub)) {
                return false;
            }
        }
        self.pad("a");
        for _ in 0..60 {
            if self.hint().contains(&format!(": {}", p.label)) {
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
    let r = Rig::new("hint");
    r.to_hero();
    assert_eq!(r.hint(), "");
    r.st.borrow_mut().pad_last = true;
    poker_ui::padlayer::run(&r.win, &r.st, Vec::new());
    assert_eq!(r.hint(), iq_pad::grid::HINT_OPEN);
    r.pad("rs");
    assert!(r.hint().contains("D-pad: choose square") && r.hint().contains("Square 5"), "{}", r.hint());
    r.pad("b");
    assert_eq!(r.hint(), iq_pad::grid::HINT_OPEN, "B right after R3 ends pick mode");
}

#[test]
fn the_grid_covers_the_whole_window_menu_bar_included() {
    let r = Rig::new("whole");
    r.to_hero();
    let pts = r.points();
    let labels: Vec<&str> = pts.iter().map(|p| p.label.as_str()).collect();
    for want in ["File", "Network", "Bots", "View", "Help", "Train", "Review", "God Mode", "Theory of Mind", "Prefs", "Hand Summary", "New Hand", "Fold", "Raise"] {
        assert!(labels.contains(&want), "{want} is clickable with the mouse: {labels:?}");
    }
    r.pad("rs");
    r.dpad(iq_pad::grid::dpad_to(7));
    assert_eq!(r.grid().unwrap().cell, 7);
    r.pad("a");
    assert!(r.hint().contains("File"), "{}", r.hint());
}

#[test]
fn the_dpad_moves_to_each_of_the_nine_squares_and_the_ring_follows_but_the_stick_never_does() {
    let r = Rig::new("nine");
    r.to_hero();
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
        let chosen = (0..m.row_count()).filter_map(|i| m.row_data(i)).find(|x| x.kind == 3).expect("a chosen cell");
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
fn a_virtual_pad_clicks_god_mode_at_level_one_and_at_level_two() {
    let r = Rig::new("click");
    r.to_hero();
    let before = r.st.borrow().god_on();
    assert!(r.click("God Mode", false), "level 1 reached God Mode");
    assert_ne!(r.st.borrow().god_on(), before, "and A clicked it");
    assert!(r.click("God Mode", true), "level 2 reached God Mode");
    assert_eq!(r.st.borrow().god_on(), before);
}

#[test]
fn every_clickable_point_of_each_screen_is_reachable_at_both_levels() {
    let r = Rig::new("reach");
    r.to_hero();
    let check = |what: &str, r: &Rig| {
        let pts = r.points();
        assert!(pts.len() >= 2, "{what}: {} points", pts.len());
        let bad = iq_pad::grid::unreachable(&pts, r.window());
        assert!(bad.is_empty(), "{what}: unreachable {bad:?}");
    };
    check("table", &r);
    r.pad("x");
    r.tick();
    check("raise box", &r);
    r.pad("b");
    r.pad("start");
    r.tick();
    check("game menu", &r);
    r.pad("b");
    r.win.invoke_open_prefs();
    r.tick();
    check("preferences", &r);
    let labels: Vec<String> = r.points().into_iter().map(|p| p.label).collect();
    assert!(labels.iter().any(|l| l == "Save") && labels.iter().any(|l| l == "Cancel"), "{labels:?}");
}

#[test]
fn the_lobby_is_reached_by_the_grid_too() {
    let r = Rig::new("lobby");
    r.st.borrow_mut().open_lobby(Some("local"));
    poker_ui::sync(&r.win, &r.st);
    r.tick();
    assert!(r.win.get_lobby_open());
    let pts = r.points();
    assert!(pts.len() >= 3, "the lobby's controls: {:?}", pts.iter().map(|p| &p.label).collect::<Vec<_>>());
    let bad = iq_pad::grid::unreachable(&pts, r.window());
    assert!(bad.is_empty(), "unreachable {bad:?}");
    r.pad("rs");
    assert!(r.grid().is_some());
    r.pad("b");
    assert!(r.grid().is_none() && r.win.get_lobby_open());
    let first = pts.iter().find(|p| !p.label.is_empty() && p.label.chars().count() < 20).expect("a named control").label.clone();
    assert!(r.click(&first, false), "level 1 reached {first}");
    r.tick();
    if r.win.get_lobby_open() {
        assert!(r.click(&first, true), "level 2 reached {first}");
    }
}

#[test]
fn pictures_of_the_grid_at_both_levels_and_traversing() {
    if std::env::var_os("POKER_GRID_SHOT_CHILD").is_none() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "pictures_of_the_grid_at_both_levels_and_traversing", "--test-threads=1"])
            .env("POKER_GRID_SHOT_CHILD", "1")
            .envs(std::env::var("POKER_GRID_SHOT_DIR").ok().map(|d| ("POKER_GRID_SHOT_DIR", d)))
            .output()
            .unwrap();
        assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        return;
    }
    let dir = std::env::var("POKER_GRID_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::PathBuf::from("/home/user/sgw/out/pickdpad-1217/shots"));
    std::fs::create_dir_all(&dir).unwrap();
    let r = Rig::new("shots");
    let sw = SW.with(|c| c.borrow().clone()).unwrap();
    r.win.window().set_size(slint::PhysicalSize::new(1280, 800));
    r.to_hero();
    let shot = |name: &str| {
        poker_ui::sync(&r.win, &r.st);
        let p = dir.join(name);
        poker_ui::shot::render_png(&sw, 1280, 800, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };
    let window = r.window();
    let god = r.points().into_iter().find(|p| p.label.starts_with("God Mode")).expect("God Mode");
    let (cx, cy) = god.rect.center();
    let cell = iq_pad::grid::digit_at(window, cx, cy);
    r.pad("rs");
    r.dpad(iq_pad::grid::dpad_to(cell));
    assert_eq!(r.grid().unwrap().cell, cell);
    shot("poker_1_grid.png");
    r.pad("ls");
    let sub = iq_pad::grid::digit_at(iq_pad::grid::ninth(window, cell), cx, cy);
    r.dpad(iq_pad::grid::dpad_to(sub));
    assert_eq!(r.grid().unwrap().level(), 2);
    shot("poker_2_finer.png");
    r.pad("a");
    r.pad("right");
    assert!(r.hint().contains("D-pad: choose point"), "{}", r.hint());
    shot("poker_3_traverse.png");
    r.leave_grid();
    let net = r.traverse_to("Network").expect("Network");
    shot("poker_4_traverse_menu.png");
    let rings = r.win.get_pad_rings();
    let ring = (0..rings.row_count()).filter_map(|i| rings.row_data(i)).find(|g| g.kind != 2 && g.kind != 3 && (g.x - net.rect.x as f32).abs() < 1.0).expect("the ring on Network");
    let c = ring.colour;
    let dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(dir.join("poker_4_traverse_menu.png")).unwrap()));
    let mut rd = dec.read_info().unwrap();
    let mut buf = vec![0; rd.output_buffer_size().unwrap()];
    let info = rd.next_frame(&mut buf).unwrap();
    let px = |x: u32, y: u32| {
        let i = ((y * info.width + x) * 3) as usize;
        (buf[i], buf[i + 1], buf[i + 2])
    };
    let menu_h = r.win.get_menu_height() as u32;
    let mut hits = 0;
    for y in 0..menu_h {
        for x in (ring.x as u32)..((ring.x + ring.w) as u32).min(info.width) {
            let (pr, pg, pb) = px(x, y);
            if (pr as i32 - c.red() as i32).abs() < 12 && (pg as i32 - c.green() as i32).abs() < 12 && (pb as i32 - c.blue() as i32).abs() < 12 {
                hits += 1;
            }
        }
    }
    assert!(hits > 60, "the ring's colour on the menu bar around Network: {hits} pixels");
}

impl Rig {
    fn traverse_to(&self, label: &str) -> Option<Point> {
        use iq_pad::grid::digit_at;
        let p = self.points().into_iter().find(|p| p.label.starts_with(label))?;
        let (cx, cy) = p.rect.center();
        let cell = digit_at(self.window(), cx, cy);
        self.pad("rs");
        self.dpad(iq_pad::grid::dpad_to(cell));
        self.pad("a");
        for _ in 0..60 {
            if self.hint().contains(&format!(": {}", p.label)) {
                return Some(p);
            }
            self.pad("right");
        }
        None
    }
    fn leave_grid(&self) {
        for _ in 0..4 {
            if self.grid().is_none() {
                return;
            }
            self.pad("b");
        }
    }
}

#[test]
fn the_ring_marks_each_menu_heading_while_traversing() {
    let r = Rig::new("menuring");
    r.to_hero();
    let menu_h = r.win.get_menu_height();
    for label in ["File", "Network", "Bots", "View", "Help", "Train", "Review"] {
        let p = r.traverse_to(label).unwrap_or_else(|| panic!("{label} not reached: {}", r.hint()));
        assert!((p.rect.y as f32) < menu_h, "{label} is in the menu bar: {:?}", p.rect);
        let rings = r.win.get_pad_rings();
        let rings: Vec<_> = (0..rings.row_count()).filter_map(|i| rings.row_data(i)).collect();
        let on = rings.iter().find(|g| g.kind != 2 && g.kind != 3 && (g.x - p.rect.x as f32).abs() < 1.0 && (g.y - p.rect.y as f32).abs() < 1.0);
        let g = on.unwrap_or_else(|| panic!("no ring on {label} {:?}: {:?}", p.rect, rings.iter().map(|g| (g.kind, g.x, g.y, g.w, g.h)).collect::<Vec<_>>()));
        assert!(g.y < menu_h && g.y + g.h <= menu_h + 1.0, "{label}: the ring lies on the menu bar: {} + {}", g.y, g.h);
        r.leave_grid();
    }
    assert!(!r.win.get_zoomed());
}
