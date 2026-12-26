// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use racer_launcher::model::{Drive, World};
use racer_launcher::padlayer;
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, PadState};
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, SharedString};

fn key(app: &App, text: SharedString) {
    app.win.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    app.win.window().dispatch_event(WindowEvent::KeyReleased { text });
}

fn ctrl(app: &App, text: &str) {
    let c: SharedString = Key::Control.into();
    app.win.window().dispatch_event(WindowEvent::KeyPressed { text: c.clone() });
    key(app, text.into());
    app.win.window().dispatch_event(WindowEvent::KeyReleased { text: c });
}

fn zoom(app: &App) -> f32 {
    app.state.borrow().zoom.zoom
}

fn settle(app: &App, win: &MinimalSoftwareWindow, (w, h): (u32, u32)) -> Vec<u8> {
    let mut rgb = vec![];
    for _ in 0..4 {
        rgb = shot::render(win, w, h);
        padlayer::tick(&app.state, &app.win);
    }
    rgb
}

fn every_screen(app: &App, win: &MinimalSoftwareWindow, wh: (u32, u32), name: &str) {
    for (page, _) in padlayer::PAGES {
        app.win.set_page(page.into());
        app.win.global::<PadState>().set_scroll_y(0.0);
        let rgb = settle(app, win, wh);
        if let Ok(dir) = std::env::var("RACER_TEXTZOOM_SHOTS") {
            let mut v = format!("P6\n{} {}\n255\n", wh.0, wh.1).into_bytes();
            v.extend_from_slice(&rgb);
            std::fs::write(format!("{dir}/{name}_{page}.ppm"), v).unwrap();
        }
        let (colours, share) = shot::busyness(&rgb);
        assert!(colours > 8 && share > if page == "about" { 0.01 } else { 0.02 }, "{page} at {name}: {colours} {share}");
        {
            let s = app.state.borrow();
            let wide: Vec<String> = s.pad.c.spots.iter().filter(|(id, r)| id.starts_with(&format!("{page}:")) && r.rect.x + r.rect.w > s.pad.c.size.0).map(|(id, r)| format!("{id} {:?}", r.rect)).collect();
            if !wide.is_empty() {
                eprintln!("textzoom: {page} at {name}: past the right edge ({} wide): {wide:?}", s.pad.c.size.0);
            }
            assert!(!(page == "drive" || page == "settings") || wide.is_empty(), "{page} at {name} runs past the right edge: {wide:?}");
        }
        if page == "drive" {
            let s = app.state.borrow();
            let bottom = app.win.get_bottom_bar_height().round() as i32;
            for id in ["drive:start", "drive:stop"] {
                let r = s.pad.c.spots[id].rect;
                assert!(r.x >= 0 && r.y >= s.pad.c.top && r.x + r.w <= s.pad.c.size.0 && r.y + r.h <= s.pad.c.size.1 - bottom, "{id} inside the window at {name}: {r:?} size {:?}", s.pad.c.size);
            }
            assert_eq!(app.win.global::<PadState>().get_scroll_y(), 0.0, "no scrolling for Start at {name}");
        }
    }
    app.win.set_page("drive".into());
}

#[test]
fn ctrl_keys_step_and_keep_the_text_size_and_f11_toggles_full_screen() {
    let tmp = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("racer_textzoom_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("HOME", &tmp); std::env::set_var("XDG_CONFIG_HOME", &tmp);
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
        std::env::remove_var("RACER_TEXT_JULIA");
    }
    let saved = tmp.join("sgw/text_size_racer");
    let mut old = Store::default();
    old.set("ui/text_scale", "1.2");
    assert!((racer_launcher::ui::load_zoom(&old).zoom - 1.25).abs() < 1e-6);
    assert!((racer_launcher::ui::load_zoom(&Store::default()).zoom - 1.0).abs() < 1e-6);

    let small = (1100u32, 760u32);
    let win = shot::install(small.0, small.1);
    let world = World::default();
    let d = Drive::load(Store::default(), &world);
    let app = App::new(d, world, BTreeMap::new(), tmp.clone(), None, Box::new(|_| Ok(None)));
    app.win.show().unwrap();
    app.win.window().dispatch_event(WindowEvent::WindowActiveChanged(true));
    settle(&app, &win, small);
    let base = app.win.window().scale_factor();
    assert!((zoom(&app) - 1.0).abs() < 1e-6);

    ctrl(&app, "=");
    assert!((zoom(&app) - 1.1).abs() < 1e-6, "Ctrl+=: {}", zoom(&app));
    assert!((app.win.window().scale_factor() - base * 1.1).abs() < 1e-3);
    assert_eq!(std::fs::read_to_string(&saved).unwrap().trim(), "1.1");
    ctrl(&app, "+");
    assert!((zoom(&app) - 1.25).abs() < 1e-6, "Ctrl++: {}", zoom(&app));
    ctrl(&app, "+");
    assert!((zoom(&app) - 1.25).abs() < 1e-6, "{}", zoom(&app));
    assert!(app.state.borrow().status.contains("Make the window bigger"), "{}", app.state.borrow().status);
    assert!(app.win.get_scale_text() == "125%", "{}", app.win.get_scale_text());
    every_screen(&app, &win, small, "largest_1100x760");
    app.win.set_page("about".into());
    settle(&app, &win, small);
    ctrl(&app, "0");
    assert!((zoom(&app) - 1.0).abs() < 1e-6, "Ctrl+0 over the About box: {}", zoom(&app));
    assert!((app.win.window().scale_factor() - base).abs() < 1e-3, "scale {} base {base}", app.win.window().scale_factor());
    assert!(!app.state.borrow().status.contains("Make the window bigger"), "the refused step's note goes with the next change");
    app.win.set_page("drive".into());
    settle(&app, &win, small);
    every_screen(&app, &win, small, "default_1100x760");
    for _ in 0..3 {
        ctrl(&app, "-");
    }
    assert!((zoom(&app) - 0.8).abs() < 1e-6, "Ctrl+- stops at the smallest: {}", zoom(&app));
    assert!(app.state.borrow().status.contains("smallest"), "{}", app.state.borrow().status);
    assert_eq!(std::fs::read_to_string(&saved).unwrap().trim(), "0.8");
    every_screen(&app, &win, small, "smallest_1100x760");
    assert!((racer_launcher::ui::load_zoom(&old).zoom - 0.8).abs() < 1e-6);
    key(&app, "+".into());
    assert!((zoom(&app) - 0.8).abs() < 1e-6);

    let big = (1920u32, 1080u32);
    win.set_size(slint::PhysicalSize::new(big.0, big.1));
    settle(&app, &win, big);
    for _ in 0..8 {
        ctrl(&app, "+");
    }
    assert!((zoom(&app) - 2.0).abs() < 1e-6, "x2 in 1920 x 1080: {}", zoom(&app));
    every_screen(&app, &win, big, "largest_1920x1080");
    ctrl(&app, "0");
    assert_eq!(std::fs::read_to_string(&saved).unwrap().trim(), "1");

    assert!(!app.state.borrow().full_screen);
    key(&app, Key::F11.into());
    assert!(app.state.borrow().full_screen && app.win.window().is_fullscreen(), "F11 puts the launcher full screen");
    key(&app, Key::F11.into());
    assert!(!app.state.borrow().full_screen && !app.win.window().is_fullscreen(), "F11 again: a window");
    let _ = std::fs::remove_dir_all(&tmp);
}
