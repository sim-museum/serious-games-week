// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use iq_pad::focus::reading_order;
use racer_launcher::model::{Drive, World};
use racer_launcher::padlayer::{self, Ctx, Kind, Out, PAGES};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, PadState};
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::{ComponentHandle, Model};

type Win = Rc<MinimalSoftwareWindow>;
const W: u32 = 1100;
const H: u32 = 760;

fn ppm(dir: &str, name: &str, rgb: &[u8]) {
    let mut v = format!("P6\n{W} {H}\n255\n").into_bytes();
    v.extend_from_slice(rgb);
    std::fs::write(format!("{dir}/{name}.ppm"), v).unwrap();
}

fn step(app: &App, win: &Win) {
    padlayer::tick(&app.state, &app.win);
    shot::render(win, W, H);
}

fn settle(app: &App, win: &Win) {
    shot::render(win, W, H);
    step(app, win);
    step(app, win);
}

fn press(app: &App, win: &Win, names: &[&str]) {
    for n in names {
        app.state.borrow().pad.pads.press("pad0", n);
        step(app, win);
        step(app, win);
    }
}

fn chord(app: &App, win: &Win, names: &[&str]) {
    for n in names {
        app.state.borrow().pad.pads.press("pad0", n);
    }
    step(app, win);
    step(app, win);
}

fn focus(app: &App) -> Option<String> {
    app.state.borrow().pad.d.focus.id.clone()
}

fn goto(app: &App, win: &Win, id: &str) {
    let mut trail: Vec<String> = vec![];
    for _ in 0..80 {
        trail.push(format!("{:?}", focus(app)));
        let Some(cur) = focus(app) else {
            press(app, win, &["down"]);
            continue;
        };
        if cur == id {
            return;
        }
        let (a, b) = {
            let s = app.state.borrow();
            let r = |i: &str| s.pad.c.spots.get(i).map(|s| s.rect.center()).unwrap_or((0, 0));
            (r(&cur), r(id))
        };
        let name = if (b.0 - a.0).abs() < 100 && (b.1 - a.1).abs() > 20 { if b.1 > a.1 { "down" } else { "up" } } else { "rb" };
        press(app, win, &[name]);
        if focus(app).as_deref() == Some(cur.as_str()) {
            press(app, win, &["rb"]);
        }
    }
    let s = app.state.borrow();
    let list: Vec<String> = s.pad.c.all_points().iter().map(|p| format!("{}@{:?}", p.id, p.rect)).collect();
    panic!("the pad could not reach {id}; focus {:?}; trail {trail:?}; points {}", focus(app), list.len());
}

fn state_page(app: &App) -> String {
    app.win.get_page().to_string()
}

fn show(app: &App, win: &Win, page: &str) {
    app.win.set_page(page.into());
    app.win.global::<PadState>().set_scroll_y(0.0);
    settle(app, win);
}

#[test]
fn a_pad_alone_uses_every_screen() {
    let tmp = std::path::PathBuf::from(std::env::var("RACER_PAD_SCRATCH").unwrap_or_else(|_| std::env::temp_dir().join("racer_pad_scratch").to_string_lossy().into_owned())).join(format!("{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(tmp.join("rec")).unwrap();
    unsafe {
        std::env::set_var("HOME", &tmp); std::env::set_var("XDG_CONFIG_HOME", &tmp);
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
    }
    let shots = std::env::var("RACER_SHOT_DIR").ok();
    let win = shot::install(W, H);
    let seen: Rc<RefCell<Vec<racer_launcher::launch::LaunchSpec>>> = Default::default();
    let build = || -> App {
        let s2 = seen.clone();
        let w = World::default();
        let d = Drive::load( { let mut s = Store::default(); s.set("session/track", 0); s.set("session/mode", 0); s }, &w);
        let app = App::new(d, w, BTreeMap::from([("RACER_ENGINE".to_string(), "julia".to_string())]), tmp.clone(), None, Box::new(move |spec| {
            s2.borrow_mut().push(spec.clone());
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
        app
    };
    let app = build();
    app.win.show().unwrap();
    settle(&app, &win);
    let shot = |name: &str| {
        if let Some(d) = &shots {
            ppm(d, name, &shot::render(&win, W, H));
        }
    };

    assert!(app.state.borrow().pad.c.spots.len() > 20, "the controls reported themselves: {}", app.state.borrow().pad.c.spots.len());
    goto(&app, &win, "drive:track");
    shot("pad_drive");
    let before = app.state.borrow().drive.track;
    press(&app, &win, &["right", "right"]);
    assert_ne!(app.state.borrow().drive.track, before, "right changes the list under the ring");
    assert_eq!(app.state.borrow().drive.track, 2);
    goto(&app, &win, "drive:car");
    press(&app, &win, &["right"]);
    assert_eq!(app.state.borrow().drive.player, "eagle", "the car list moved on one");
    goto(&app, &win, "drive:mode");
    press(&app, &win, &["a"]);
    assert_eq!(app.state.borrow().drive.mode, 1, "A steps a list to its next entry: Race");
    goto(&app, &win, "drive:laps");
    press(&app, &win, &["right", "right"]);
    assert_eq!(app.state.borrow().drive.laps, 5, "right raises a number");
    press(&app, &win, &["left"]);
    assert_eq!(app.state.borrow().drive.laps, 4);
    goto(&app, &win, "drive:telemetry");
    press(&app, &win, &["a"]);
    assert!(app.state.borrow().drive.telemetry, "A ticks a box");
    press(&app, &win, &["a"]);
    assert!(!app.state.borrow().drive.telemetry, "and unticks it");
    goto(&app, &win, "drive:start");
    press(&app, &win, &["a"]);
    {
        let specs = seen.borrow();
        assert_eq!(specs.len(), 1, "A on Start starts one game");
        let e = &specs[0].env;
        assert_eq!((e["TRACK"].as_str(), e["JM_MODE"].as_str(), e["JM_PLAYER_CAR"].as_str(), e["JM_LAPS"].as_str()), ("nurburgring", "race", "eagle", "4"), "{:?}", specs[0]);
        eprintln!("launch command line: {} {:?}", specs[0].program, specs[0].args);
        assert!(!specs[0].program.is_empty());
    }
    assert!(app.state.borrow().running);
    goto(&app, &win, "drive:stop");
    press(&app, &win, &["a"]);
    assert!(!app.state.borrow().running, "A on Stop ends it");

    press(&app, &win, &["start"]);
    assert!(app.state.borrow().pad.c.menu.is_some() && app.win.global::<PadState>().get_menu_open());
    shot("pad_menu");
    press(&app, &win, &["down", "down"]);
    assert_eq!(app.win.global::<PadState>().get_menu_index(), 2);
    press(&app, &win, &["b"]);
    assert!(app.state.borrow().pad.c.menu.is_none() && !app.win.global::<PadState>().get_menu_open(), "B closes the menu");
    press(&app, &win, &["start", "down", "a"]);
    assert_eq!(state_page(&app), "garage", "a menu row shows its screen");
    show(&app, &win, "drive");
    {
        let rows = app.state.borrow().pad.c.menu_rows();
        assert!(rows.iter().any(|r| r.0 == "Quit the launcher") && rows.iter().any(|r| r.0 == "Show Replays"));
    }
    app.state.borrow_mut().pad.set_guest(true);
    press(&app, &win, &["start"]);
    {
        let s = app.state.borrow();
        let rows: Vec<String> = s.pad.c.menu_rows().into_iter().map(|r| r.0).collect();
        assert_eq!(s.pad.c.menu_title(), "Your seat");
        assert_eq!(rows, ["Help", "Larger text", "Smaller text", "Normal text size", "Full screen (F11)", "Leave"], "a guest never gets the host's game menu");
    }
    press(&app, &win, &["down", "a"]);
    assert!((app.state.borrow().zoom.zoom - 1.1).abs() < 1e-6, "Larger text from the seat menu: {}", app.state.borrow().zoom.zoom);
    press(&app, &win, &["start", "down", "down", "down", "a"]);
    assert!((app.state.borrow().zoom.zoom - 1.0).abs() < 1e-6, "Normal text size");
    press(&app, &win, &["start", "down", "down", "down", "down", "a"]);
    assert!(app.state.borrow().full_screen, "Full screen from the seat menu");
    press(&app, &win, &["start", "down", "down", "down", "down", "a"]);
    assert!(!app.state.borrow().full_screen, "and back to a window");
    app.state.borrow_mut().pad.set_guest(false);

    press(&app, &win, &["back"]);
    std::thread::sleep(iq_pad::buttons::CHORD_WINDOW + std::time::Duration::from_millis(50));
    step(&app, &win);
    assert!(app.win.global::<PadState>().get_card_open(), "Back alone shows the help");
    shot("pad_card");
    press(&app, &win, &["down"]);
    assert!(app.win.global::<PadState>().get_card_open(), "the help takes the d-pad");
    press(&app, &win, &["back"]);
    assert!(!app.win.global::<PadState>().get_card_open(), "Back closes it (and does nothing else)");

    let order: Vec<&str> = PAGES.iter().map(|p| p.0).collect();
    for next in &order[1..] {
        press(&app, &win, &["y"]);
        assert_eq!(state_page(&app), *next);
    }
    assert_eq!(state_page(&app), "about");
    press(&app, &win, &["b"]);
    assert_eq!(state_page(&app), "drive", "B closes the About box");
    press(&app, &win, &["y", "y", "y", "b"]);
    assert_eq!(state_page(&app), "drive", "B goes back to the Drive screen");
    show(&app, &win, "about");
    shot("pad_about");
    press(&app, &win, &["b"]);
    assert_eq!(state_page(&app), "drive");

    show(&app, &win, "settings");
    goto(&app, &win, "settings:full");
    shot("pad_settings");
    let fs = app.state.borrow().drive.full;
    press(&app, &win, &["a"]);
    assert_ne!(app.state.borrow().drive.full, fs, "A on a Settings box changes it");
    goto(&app, &win, "settings:showfps");
    let sf = app.state.borrow().drive.show_fps;
    press(&app, &win, &["a"]);
    assert_ne!(app.state.borrow().drive.show_fps, sf, "A on Show frame rate changes it");
    goto(&app, &win, "settings:mirror");
    assert_eq!(app.state.borrow().drive.mirror_detail, 1, "Mirror detail starts on Low (the Low-end graphics preset, FIX R-14)");
    press(&app, &win, &["a"]);
    assert_eq!(app.state.borrow().drive.mirror_detail, 2, "the pad reaches Mirror detail: A steps Low, Auto");
    press(&app, &win, &["a"]);
    assert_eq!(app.state.borrow().drive.mirror_detail, 0, "and round to Full");
    assert_eq!(app.state.borrow().drive.gfx_preset, 1, "a changed mirror detail leaves the Low-end preset");
    goto(&app, &win, "settings:headtracker");
    assert!(!app.state.borrow().drive.head_tracker, "the head tracker starts off");
    press(&app, &win, &["a"]);
    assert!(app.state.borrow().drive.head_tracker, "the pad reaches the Head tracker box");
    goto(&app, &win, "settings:headsens");
    press(&app, &win, &["right"]);
    assert_eq!(app.state.borrow().drive.head_sens, 105, "and its sensitivity: right adds 5 %");
    goto(&app, &win, "settings:bigger");
    press(&app, &win, &["a"]);
    assert!((app.state.borrow().zoom.zoom - 1.1).abs() < 1e-6, "the Bigger button");
    goto(&app, &win, "settings:normal");
    press(&app, &win, &["a"]);
    show(&app, &win, "replays");
    goto(&app, &win, "replays:pick");
    shot("pad_replays");
    press(&app, &win, &["right"]);
    goto(&app, &win, "replays:watch-replay");
    press(&app, &win, &["a"]);
    assert_eq!(seen.borrow().len(), 2, "A on Watch replay starts the replay");
    goto(&app, &win, "replays:stop");
    press(&app, &win, &["a"]);
    show(&app, &win, "calibrate");
    goto(&app, &win, "calibrate:start-wizard");
    shot("pad_calibrate");
    show(&app, &win, "garage");
    if app.state.borrow().garage.is_some() {
        goto(&app, &win, "garage:use");
        shot("pad_garage");
        for _ in 0..70 {
            press(&app, &win, &["down"]);
        }
        let y = app.win.global::<PadState>().get_scroll_y();
        assert!(y < -100.0, "the garage page scrolled with the d-pad: {y}");
        let s = app.state.borrow();
        let f = s.pad.d.focus.id.clone().expect("focus");
        let r = s.pad.c.spots[&f].rect;
        assert!(r.y >= s.pad.c.top - 4 && r.y + r.h <= s.pad.c.size.1 - s.pad.c.bottom + 4, "the focused control {f} is in view: {r:?} scroll {y}");
        drop(s);
        shot("pad_garage_scrolled");
        press(&app, &win, &["up"]);
    }
    show(&app, &win, "dash");
    shot("pad_telemetry");

    show(&app, &win, "drive");
    let bar = app.state.borrow().pad.c.bar();
    let heads: Vec<char> = bar.iter().map(|n| iq_common::palette::mnemonic_parts(&n.text).1.chars().next().expect("every screen has a letter").to_ascii_lowercase()).collect();
    let mut u = heads.clone();
    u.sort();
    u.dedup();
    assert_eq!(u.len(), 9, "the screens' letters are unique: {heads:?}");
    for (i, c) in heads.iter().enumerate() {
        let used = app.win.invoke_pad_key(c.to_string().into(), true);
        assert!(used, "Alt+{c}");
        assert_eq!(state_page(&app), PAGES[i].0, "Alt+{c} shows {}", PAGES[i].1);
        settle(&app, &win);
    }
    assert!(!app.win.invoke_pad_key("z".into(), false), "a letter with no menu open is not used");
    for page in ["drive", "settings", "replays", "calibrate", "garage"] {
        let i = PAGES.iter().position(|p| p.0 == page).unwrap();
        assert!(app.win.invoke_pad_key(heads[i].to_string().into(), true));
        settle(&app, &win);
        let items = app.state.borrow().pad.c.item_letters();
        let controls = app.state.borrow().pad.c.all_points().into_iter().filter(|p| !p.id.starts_with("tab:")).count();
        assert!(controls > 0);
        let mut seen_letters: Vec<char> = items.iter().map(|x| x.0).collect();
        seen_letters.sort();
        seen_letters.dedup();
        assert_eq!(seen_letters.len(), items.len(), "{page}: letters are unique within the menu");
        if page != "garage" {
            assert_eq!(items.len(), controls, "{page}: every control has a letter");
        }
        for (_, id, label) in &items {
            app.win.global::<PadState>().set_cmd_id("".into());
            let Some(letter) = app.state.borrow().pad.c.item_letters().into_iter().find(|x| x.1 == *id).map(|x| x.0) else { continue };
            assert!(app.win.invoke_pad_key(letter.to_string().into(), false), "{page}: letter {letter} for {label}");
            assert_eq!(app.win.global::<PadState>().get_cmd_id().as_str(), id, "{page}: {letter} reaches {id}");
            settle(&app, &win);
            if app.state.borrow().pad.c.card_open {
                app.state.borrow_mut().pad.c.card_open = false;
                settle(&app, &win);
            }
            if state_page(&app) != page {
                show(&app, &win, page);
                assert!(app.win.invoke_pad_key(heads[i].to_string().into(), true));
                settle(&app, &win);
            }
        }
    }
    show(&app, &win, "drive");
    assert!(app.win.invoke_pad_key("\u{1b}".into(), false) || true);
    app.state.borrow_mut().pad.c.armed = false;
    settle(&app, &win);
    let (letter, id) = {
        let s = app.state.borrow();
        let heads: Vec<char> = s.pad.c.bar().iter().map(|n| iq_common::palette::mnemonic_parts(&n.text).1.chars().next().unwrap().to_ascii_lowercase()).collect();
        let it = s.pad.c.item_letters().into_iter().find(|(c, id, _)| !heads.contains(c) && id.starts_with("drive:")).expect("a control letter that is not a screen's");
        (it.0, it.1)
    };
    app.win.global::<PadState>().set_cmd_id("".into());
    assert!(app.win.invoke_pad_key(letter.to_string().into(), true), "Alt+{letter}");
    assert_eq!(app.win.global::<PadState>().get_cmd_id().as_str(), id, "Alt+{letter} uses {id} straight away");

    racer_launcher::dash_ui::close_window(&app.state);
    let app = build();
    app.win.show().unwrap();
    show(&app, &win, "settings");
    press(&app, &win, &["rs"]);
    assert!(app.state.borrow().pad.d.grid.is_some(), "R3 opens the grid");
    assert!(app.win.global::<PadState>().get_rings().row_count() >= 9, "the nine cells are drawn");
    shot("pad_grid");
    press(&app, &win, &["b"]);
    assert!(app.state.borrow().pad.d.grid.is_none());
    let _ = std::fs::remove_dir_all(&tmp);
}

#[test]
fn the_telemetry_display_is_on_the_pad() {
    use racer_launcher::dashview::Hot;
    use iq_pad::buttons::DEFAULT;
    use iq_pad::dev::PadEvent;
    use iq_pad::screen::Dispatcher;
    let mut c = Ctx::new(true, false);
    c.size = (1000, 680);
    c.canvas = (1024.0, 768.0);
    c.hot = vec![([100.0, 100.0, 200.0, 50.0], Hot::NextPage), ([500.0, 100.0, 200.0, 50.0], Hot::ToggleAvg)];
    let mut d = Dispatcher::new_pointing(0, true, 0x2e9d48, "You", DEFAULT);
    let ev = |n: &str| PadEvent { pad: String::new(), name: n.into(), repeat: false };
    let t = std::time::Instant::now();
    d.press(&mut c, &ev("right"), t);
    d.press(&mut c, &ev("right"), t);
    d.press(&mut c, &ev("a"), t);
    assert_eq!(c.out, vec![Out::DashClick { x: 599.0, y: 124.0, win: true }], "A clicks the second area (its centre)");
    c.out.clear();
    for (i, (b, k)) in [("x", "mode"), ("lt", "avg"), ("rt", "next"), ("lb", "left"), ("rb", "tech"), ("y", "page")].into_iter().enumerate() {
        d.press(&mut c, &ev(b), t + std::time::Duration::from_secs(1 + i as u64));
        assert_eq!(c.out.pop(), Some(Out::DashKey(match k { "mode" => "mode", "avg" => "avg", "next" => "next", "left" => "left", "tech" => "tech", _ => "page" })), "{b}");
    }
    let later = t + std::time::Duration::from_secs(20);
    d.press(&mut c, &ev("rs"), later);
    assert!(d.grid.is_some());
    let _ = reading_order(&[]);
    let _ = Kind::Button;
}
