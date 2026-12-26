// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use iq_pad::dev::stick_event;
use iq_pad::focus::Point;
use iq_pad::grid::{digit_at, dpad_to, unreachable};
use iq_pad::screen::PadScreen;
use iq_pad::Rect;
use racer_launcher::model::{Drive, World};
use racer_launcher::padlayer::{self, Ctx, Kind, Out, CARD_CLOSE, PAGES};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, PadState};
use slint::{ComponentHandle, Model};

type Win = Rc<slint::platform::software_renderer::MinimalSoftwareWindow>;
const W: u32 = 1100;
const H: u32 = 760;

fn step(app: &App, win: &Win) {
    padlayer::tick(&app.state, &app.win);
    shot::render(win, W, H);
}

fn settle(app: &App, win: &Win) {
    shot::render(win, W, H);
    step(app, win);
    step(app, win);
}

fn press(app: &App, win: &Win, name: &str) {
    app.state.borrow_mut().pad.push(&[name]);
    step(app, win);
    step(app, win);
}

fn grid_press(app: &App, name: &str) {
    app.state.borrow_mut().pad.push(&[name]);
    padlayer::tick(&app.state, &app.win);
    slint::platform::update_timers_and_animations();
}

fn stick(app: &App, x: f32, y: f32) {
    let n = stick_event("", x, y).name;
    grid_press(app, &n);
}

fn show(app: &App, win: &Win, page: &str) {
    app.win.set_page(page.into());
    app.win.global::<PadState>().set_scroll_y(0.0);
    settle(app, win);
}

fn window_rect(app: &App) -> Rect {
    let s = app.state.borrow();
    Rect::new(0, 0, s.pad.c.size.0, s.pad.c.size.1)
}

fn points(app: &App) -> Vec<Point> {
    let mut s = app.state.borrow_mut();
    padlayer::scan_window(&app.win, &mut s.pad.c);
    match s.pad.c.dialog() {
        Some(d) => s.pad.c.dialog_grid_points(&d),
        None => s.pad.c.grid_points_now(),
    }
}

fn grid(app: &App) -> Option<iq_pad::grid::PointGrid> {
    app.state.borrow().pad.d.grid.clone()
}

fn choose(app: &App, id: &str, level2: bool) -> Result<(), String> {
    let w = window_rect(app);
    let pts = points(app);
    let Some(p) = pts.iter().find(|p| p.id == id) else { return Err("not a point now".into()) };
    let (cx, cy) = p.rect.center();
    let cell = digit_at(w, cx, cy);
    grid_press(app, "rs");
    if grid(app).is_none() {
        return Err("R3 did not open the grid".into());
    }
    for b in dpad_to(cell) {
        grid_press(app, b.name());
    }
    if grid(app).map(|g| g.cell) != Some(cell) {
        return Err(format!("the D-pad did not reach cell {cell}: {:?}", grid(app)));
    }
    if level2 {
        grid_press(app, "ls");
        let sub = digit_at(iq_pad::grid::ninth(w, cell), cx, cy);
        for b in dpad_to(sub) {
            grid_press(app, b.name());
        }
        if grid(app).map(|g| (g.path, g.cell)) != Some((vec![cell], sub)) {
            return Err(format!("L3 and the D-pad did not reach part {sub} of cell {cell}: {:?}", grid(app)));
        }
    }
    grid_press(app, "a");
    let here: Vec<String> = grid(app).map(|g| g.current_points(w, &pts).into_iter().map(|p| p.id).collect()).unwrap_or_default();
    for _ in 0..=here.len() {
        let Some(g) = grid(app) else { return Err("the grid closed".into()) };
        if g.chosen(w, &pts).is_some_and(|c| c.id == id) {
            return Ok(());
        }
        grid_press(app, "right");
    }
    let g = grid(app);
    Err(format!("the D-pad did not reach it among {here:?} (rect {:?}, cell {cell}, window {w:?}, grid {g:?}, target {:?})", p.rect, g.as_ref().map(|g| g.target(w))))
}

fn click(app: &App, win: &Win, id: &str, level2: bool) -> Result<(), String> {
    app.win.global::<PadState>().set_cmd_id("".into());
    app.state.borrow_mut().pad.last_click = None;
    choose(app, id, level2)?;
    press(app, win, "a");
    if grid(app).is_some() {
        return Err("A left the grid open".into());
    }
    let s = app.state.borrow();
    let hot = || {
        let p = s.pad.c.all_points().into_iter().find(|p| p.id == id)?;
        let (cx, cy) = p.rect.center();
        Some(format!("hot@{cx},{}", cy - s.pad.c.top))
    };
    let ok = if id.starts_with("ui:") {
        s.pad.last_click.as_deref() == Some(id)
    } else if id.starts_with("hot:") {
        s.pad.last_click.is_some() && s.pad.last_click == hot()
    } else { app.win.global::<PadState>().get_cmd_id().as_str() == id || id == CARD_CLOSE };
    if ok { Ok(()) } else { Err(format!("A clicked {:?} / command {}", s.pad.last_click, app.win.global::<PadState>().get_cmd_id())) }
}

#[test]
fn the_point_grid_reaches_and_clicks_everything_and_every_button_has_a_letter() {
    let tmp = std::path::PathBuf::from(std::env::var("RACER_PAD_SCRATCH").unwrap_or_else(|_| std::env::temp_dir().join("racer_pointgrid").to_string_lossy().into_owned())).join(format!("{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(tmp.join("rec")).unwrap();
    unsafe {
        std::env::set_var("HOME", &tmp);
        std::env::set_var("XDG_CONFIG_HOME", tmp.join("config"));
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
    }
    let win = shot::install(W, H);
    let started: Rc<RefCell<usize>> = Default::default();
    let build = || -> App {
        let s2 = started.clone();
        let w = World::default();
        let d = Drive::load(Store::default(), &w);
        let app = App::new(d, w, BTreeMap::from([("RACER_ENGINE".to_string(), "julia".to_string())]), tmp.clone(), None, Box::new(move |_spec| {
            *s2.borrow_mut() += 1;
            Ok(None)
        }));
        for n in ["replay_monza 2ai 2026-11-30 21-15-59.jmr", "replay_spa 0ai 2026-12-01 09-00-00.jmr"] {
            std::fs::write(tmp.join("rec").join(n), "x").unwrap();
        }
        app.attach_replays(&tmp.join("rec"));
        app.attach_calibration(racer_launcher::calib::CalPaths { conf: tmp.join("joystick.conf"), profile_dir: tmp.join("jp"), builtin_dir: tmp.join("cp") }, "", "2026-12-04");
        if let Ok(data) = racer_launcher::garage::GarageData::load(std::path::Path::new("/home/user/sgw/SAT/jrpkg/juliaRacer/JuliaMotorMTK/src")) {
            app.attach_garage(racer_launcher::garage::Garage::new(Rc::new(data), Rc::new(racer_launcher::garage::RacerMath::shipped()), racer_launcher::garage::Choice { base: "default".into(), named: None, name: None }));
        }
        app.state.borrow().pad.pads.plug("pad0", "Test pad");
        app.state.borrow_mut().pad.c.follow = iq_pad::hints::Follow::fixed(iq_pad::InputKind::Pad);
        app.win.show().unwrap();
        app
    };
    let mut app = build();
    settle(&app, &win);
    app.state.borrow_mut().pad.c.follow = iq_pad::hints::Follow::fixed(iq_pad::InputKind::KeyboardMouse);
    settle(&app, &win);
    iq_pad::hints::terms::assert_for(iq_pad::InputKind::KeyboardMouse, "the keys line", app.win.global::<PadState>().get_hint().as_str());
    app.state.borrow_mut().pad.c.follow = iq_pad::hints::Follow::fixed(iq_pad::InputKind::Pad);
    settle(&app, &win);
    iq_pad::hints::terms::assert_for(iq_pad::InputKind::Pad, "the pad line", app.win.global::<PadState>().get_hint().as_str());

    assert!(app.win.global::<PadState>().get_hint().contains(iq_pad::grid::HINT_OPEN), "{}", app.win.global::<PadState>().get_hint());
    press(&app, &win, "rs");
    let h = app.win.global::<PadState>().get_hint().to_string();
    assert!(h.contains("D-pad: choose square") && h.contains("Square 5") && !h.contains("stick"), "{h}");
    assert!(app.win.global::<PadState>().get_rings().row_count() >= 9, "nine cells drawn (and the chosen point)");
    let (colours, share) = shot::busyness(&shot::render(&win, W, H));
    assert!(colours > 8 && share > 0.02, "the grid's window is drawn: {colours} colours, {share:.3}");
    press(&app, &win, "rs");
    assert!(grid(&app).is_none(), "R3 closes the grid");
    assert!(app.win.global::<PadState>().get_hint().contains(iq_pad::grid::HINT_OPEN));
    press(&app, &win, "rs");
    press(&app, &win, "ls");
    assert_eq!(grid(&app).map(|g| g.depth()), Some(1));
    press(&app, &win, "b");
    assert_eq!(grid(&app).map(|g| g.depth()), Some(0));
    press(&app, &win, "b");
    assert!(grid(&app).is_none());
    assert_eq!(app.win.get_page(), "drive", "B closed the grid and did nothing else");

    {
        let pts = points(&app);
        let w = window_rect(&app);
        let p = pts.iter().find(|p| { let (x, y) = p.rect.center(); digit_at(w, x, y) != 5 }).or(pts.first()).expect("a point on Drive");
        let (cx, cy) = p.rect.center();
        let cell = digit_at(w, cx, cy);
        grid_press(&app, "rs");
        stick(&app, 1.0, 0.0);
        stick(&app, 0.0, 1.0);
        stick(&app, 0.0, 0.0);
        assert_eq!(grid(&app).map(|g| g.cell), Some(5), "the stick moved nothing");
        for b in dpad_to(cell) {
            grid_press(&app, b.name());
        }
        assert_eq!(grid(&app).map(|g| g.cell), Some(cell), "the D-pad moved it");
        let dir = std::path::PathBuf::from("/home/user/sgw/out/pickdpad-1217/shots");
        std::fs::create_dir_all(&dir).unwrap();
        let save = |name: &str| {
            let rgb = shot::render(&win, W, H);
            let f = std::fs::File::create(dir.join(name)).unwrap();
            let mut e = png::Encoder::new(std::io::BufWriter::new(f), W, H);
            e.set_color(png::ColorType::Rgb);
            e.set_depth(png::BitDepth::Eight);
            e.write_header().unwrap().write_image_data(&rgb).unwrap();
        };
        step(&app, &win);
        save("racer_launcher_1_grid.png");
        grid_press(&app, "ls");
        let sub = digit_at(iq_pad::grid::ninth(w, cell), cx, cy);
        for b in dpad_to(sub) {
            grid_press(&app, b.name());
        }
        assert_eq!(grid(&app).map(|g| g.level()), Some(2));
        step(&app, &win);
        save("racer_launcher_2_finer.png");
        grid_press(&app, "ls");
        assert_eq!(grid(&app).map(|g| g.level()), Some(2), "L3 at level 2 does nothing");
        grid_press(&app, "b");
        grid_press(&app, "a");
        grid_press(&app, "right");
        assert!(grid(&app).is_some_and(|g| g.entered), "traversing");
        step(&app, &win);
        save("racer_launcher_3_traverse.png");
        grid_press(&app, "rs");
        grid_press(&app, "rs");
        assert!(grid(&app).is_none() || { grid_press(&app, "rs"); grid(&app).is_none() });
    }

    let mut counts: Vec<(String, usize)> = vec![];
    let only = std::env::var("RACER_GRID_PAGES").unwrap_or_default();
    for (page, _) in PAGES.iter().filter(|p| p.0 != "about" && (only.is_empty() || only.split(',').any(|o| o == p.0))) {
        show(&app, &win, page);
        let pts = points(&app);
        let w = window_rect(&app);
        let bad = unreachable(&pts, w);
        assert!(bad.is_empty(), "{page}: unreachable {bad:?}");
        {
            let s = app.state.borrow();
            for p in s.pad.c.visible_points() {
                assert!(pts.iter().any(|q| q.id == p.id), "{page}: {} ({}) is a grid point", p.id, p.label);
            }
        }
        for t in ["tab:drive", "tab:about", "launcher:smaller", "launcher:bigger"] {
            assert!(pts.iter().any(|q| q.id == t), "{page}: the top bar's {t}");
        }
        eprintln!("{page}: {} points: {:?}", pts.len(), pts.iter().map(|p| format!("{}={}", p.id, p.label)).collect::<Vec<_>>());
        counts.push((page.to_string(), pts.len()));
        let mut gone = vec![];
        for (k, p) in pts.iter().enumerate() {
            if !points(&app).iter().any(|q| q.id == p.id) {
                gone.push(p.id.clone());
                continue;
            }
            let level2 = k % 3 == 0;
            if let Err(e) = click(&app, &win, &p.id, level2) {
                panic!("{page}: the grid did not click {} ({}) at level {}: {e}", p.id, p.label, if level2 { 2 } else { 1 });
            }
            let reopen = app.state.borrow().dash.window.is_some();
            if reopen {
                racer_launcher::dash_ui::close_window(&app.state);
                app = build();
            }
            {
                let mut s = app.state.borrow_mut();
                s.text_step(0);
                s.pad.c.menu = None;
                s.pad.c.card_open = false;
                s.pad.quit = false;
            }
            if reopen || app.win.get_page() != *page {
                show(&app, &win, page);
            } else {
                settle(&app, &win);
            }
        }
        assert!(gone.len() * 4 <= pts.len(), "{page}: too many points went away after earlier clicks: {gone:?}");
    }
    if only.is_empty() || only.split(',').any(|o| o == "drive") {
        assert!(*started.borrow() >= 1, "the grid's click on Start started a game");
    }

    show(&app, &win, "about");
    let pts = points(&app);
    eprintln!("about: {} points: {:?}", pts.len(), pts.iter().map(|p| format!("{}={}", p.id, p.label)).collect::<Vec<_>>());
    assert!(unreachable(&pts, window_rect(&app)).is_empty());
    let close = pts.iter().find(|p| p.label == "Close").expect("the About box's Close button is a grid point").id.clone();
    for p in pts.iter().filter(|p| p.id != close) {
        choose(&app, &p.id, false).unwrap_or_else(|e| panic!("about: the grid did not reach {}: {e}", p.label));
        grid_press(&app, "b");
        assert!(grid(&app).is_some_and(|g| !g.entered), "one B: back one step");
        grid_press(&app, "b");
        assert!(grid(&app).is_none() && app.win.get_page() == "about");
    }
    click(&app, &win, &close, true).expect("about: the grid clicked Close");
    settle(&app, &win);
    assert_eq!(app.win.get_page(), "drive", "Close shut the About box");
    counts.push(("about".into(), pts.len()));

    for guest in [false, true] {
        app.state.borrow_mut().pad.set_guest(guest);
        let rows: Vec<String> = app.state.borrow().pad.c.menu_rows().into_iter().map(|r| r.0).collect();
        for (i, row) in rows.iter().enumerate() {
            show(&app, &win, "drive");
            press(&app, &win, "start");
            assert!(app.win.global::<PadState>().get_menu_open());
            let pts = points(&app);
            if i == 0 {
                eprintln!("menu (guest {guest}): {} points: {:?}", pts.len(), pts.iter().map(|p| p.label.clone()).collect::<Vec<_>>());
                assert_eq!(pts.len(), rows.len(), "only the menu's rows are points while it is open: {pts:?}");
                assert!(unreachable(&pts, window_rect(&app)).is_empty());
                counts.push((format!("{} menu", if guest { "seat" } else { "host" }), pts.len()));
            }
            let p = pts.iter().find(|p| p.label == *row).unwrap_or_else(|| panic!("menu row {row} is a point: {pts:?}"));
            let (zoom, full) = (app.state.borrow().zoom.zoom, app.state.borrow().full_screen);
            click(&app, &win, &p.id, i % 2 == 1).unwrap_or_else(|e| panic!("the grid did not click menu row {row}: {e}"));
            step(&app, &win);
            let s = app.state.borrow();
            assert!(s.pad.c.menu.is_none(), "{row}: the menu closed");
            match row.as_str() {
                r if r.starts_with("Show ") => assert_eq!(PAGES.iter().find(|p| p.0 == app.win.get_page().as_str()).unwrap().1, &r[5..]),
                "Help" => assert!(s.pad.c.card_open),
                "Larger text" => assert!(s.zoom.zoom > zoom),
                "Smaller text" => assert!(s.zoom.zoom < zoom),
                "Normal text size" => assert!((s.zoom.zoom - 1.0).abs() < 1e-6),
                "Full screen (F11)" => assert_ne!(s.full_screen, full),
                "Quit the launcher" | "Leave" => assert!(s.pad.quit),
                other => panic!("an unknown menu row {other}"),
            }
            drop(s);
            let mut s = app.state.borrow_mut();
            s.pad.quit = false;
            s.pad.c.card_open = false;
            s.text_step(0);
            if s.full_screen {
                s.toggle_full_screen(false);
            }
        }
    }
    app.state.borrow_mut().pad.set_guest(false);

    show(&app, &win, "drive");
    app.state.borrow_mut().pad.c.card_open = true;
    settle(&app, &win);
    assert!(app.win.global::<PadState>().get_card_open() && app.state.borrow().help.help.open);
    press(&app, &win, "rs");
    assert!(grid(&app).is_none(), "R3 over the help opens no grid");
    press(&app, &win, "back");
    assert!(!app.state.borrow().pad.c.card_open && !app.win.global::<PadState>().get_card_open(), "Back closed the help");
    let _ = CARD_CLOSE;
    counts.push(("help".into(), 0));

    app.state.borrow().pad.pads.plug("evdev:js0", "Test stick");
    app.state.borrow().pad.pads.press("evdev:js0", "rs");
    step(&app, &win);
    step(&app, &win);
    assert!(grid(&app).is_some_and(|g| g.stepped), "R3 opens the stepped grid on a joystick");
    app.state.borrow().pad.pads.press("evdev:js0", "b");
    step(&app, &win);
    step(&app, &win);
    assert!(grid(&app).is_none());

    let bar = app.state.borrow().pad.c.bar();
    let mut heads: Vec<char> = bar.iter().map(|n| iq_common::palette::mnemonic_parts(&n.text).1.chars().next().expect("a screen letter").to_ascii_lowercase()).collect();
    heads.sort();
    heads.dedup();
    assert_eq!(heads.len(), PAGES.len(), "the screens' letters are unique");
    for (page, _) in PAGES.iter().filter(|p| p.0 != "about") {
        show(&app, &win, page);
        let s = app.state.borrow();
        let items = s.pad.c.item_letters();
        let mut l: Vec<char> = items.iter().map(|x| x.0).collect();
        l.sort();
        l.dedup();
        assert_eq!(l.len(), items.len(), "{page}: letters unique: {items:?}");
        let buttons: Vec<String> = s.pad.c.all_points().into_iter().filter(|p| !p.id.starts_with("tab:") && s.pad.c.spots.get(&p.id).is_some_and(|r| r.kind == Kind::Button)).map(|p| p.id).collect();
        for b in &buttons {
            assert!(items.iter().any(|x| x.1 == *b), "{page}: button {b} has a letter: {items:?}");
        }
        eprintln!("{page}: {} letters, {} buttons", items.len(), buttons.len());
    }
    eprintln!("POINTS PER SCREEN {counts:?}");
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn the_telemetry_window_grid_clicks_its_areas() {
    use iq_pad::buttons::DEFAULT;
    use iq_pad::dev::PadEvent;
    use iq_pad::screen::Dispatcher;
    use racer_launcher::dashview::Hot;
    let mut c = Ctx::new(true, false);
    c.size = (1000, 680);
    c.canvas = (1024.0, 768.0);
    c.hot = vec![([100.0, 100.0, 200.0, 50.0], Hot::NextPage), ([500.0, 100.0, 200.0, 50.0], Hot::ToggleAvg), ([800.0, 600.0, 150.0, 60.0], Hot::NextTech)];
    let mut d = Dispatcher::new_pointing(0, true, 0x2e9d48, "You", DEFAULT);
    let ev = |n: &str| PadEvent { pad: String::new(), name: n.into(), repeat: false };
    let t = std::time::Instant::now();
    c.pad_on = true;
    c.follow = iq_pad::hints::Follow::fixed(iq_pad::InputKind::Pad);
    assert!(c.hint().contains(iq_pad::grid::HINT_OPEN), "{}", c.hint());
    let pts = c.grid_points();
    assert_eq!(pts.len(), 3);
    assert!(unreachable(&pts, Rect::new(0, 0, 1000, 680)).is_empty());
    for p in &pts {
        let (cx, cy) = p.rect.center();
        d.press(&mut c, &ev("rs"), t);
        let cell = digit_at(Rect::new(0, 0, 1000, 680), cx, cy);
        d.press(&mut c, &stick_event("", 1.0, -1.0), t);
        d.press(&mut c, &stick_event("", 0.0, 0.0), t);
        assert_eq!(d.grid.as_ref().unwrap().cell, 5);
        for b in dpad_to(cell) {
            d.press(&mut c, &ev(b.name()), t);
        }
        assert_eq!(d.grid.as_ref().unwrap().cell, cell);
        d.press(&mut c, &ev("a"), t);
        for _ in 0..10 {
            if d.grid.as_ref().unwrap().chosen(Rect::new(0, 0, 1000, 680), &pts).is_some_and(|q| q.id == p.id) {
                break;
            }
            d.press(&mut c, &ev("right"), t);
        }
        c.out.clear();
        d.press(&mut c, &ev("a"), t);
        assert!(d.grid.is_none());
        assert_eq!(c.out, vec![Out::DashClick { x: cx as f64, y: cy as f64, win: true }], "the grid clicked {}", p.label);
    }
}

#[test]
fn the_hint_says_press_r3_only_with_a_pad() {
    for w in [false, true] {
        let mut c = Ctx::new(w, false);
        assert!(!c.hint().contains("R3"), "{}", c.hint());
        c.pad_on = true;
        iq_pad::hints::terms::assert_for(iq_pad::InputKind::KeyboardMouse, "the keys line", &c.hint());
        c.follow = iq_pad::hints::Follow::fixed(iq_pad::InputKind::Pad);
        iq_pad::hints::terms::assert_for(iq_pad::InputKind::Pad, "the pad line", &c.hint());
        assert!(c.hint().contains(iq_pad::grid::HINT_OPEN) && !c.hint().contains("Both sticks"), "{}", c.hint());
    }
}
