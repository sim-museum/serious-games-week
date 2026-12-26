// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::rc::Rc;

use iq_pad::screen::PadScreen;
use racer_launcher::model::{Drive, World};
use racer_launcher::padlayer;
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

fn press(app: &App, win: &Win, names: &[&str]) {
    for n in names {
        app.state.borrow().pad.pads.press("pad0", n);
        step(app, win);
        step(app, win);
    }
}

fn open_about(app: &App, win: &Win) {
    app.win.set_page("about".into());
    shot::render(win, W, H);
    step(app, win);
    step(app, win);
}

fn labels(app: &App) -> Vec<String> {
    app.state.borrow().pad.c.dialog().map(|d| d.points.iter().map(|p| p.label.clone()).collect()).unwrap_or_default()
}

#[test]
fn the_about_box_is_reached_pressed_and_closed_by_pad_alone() {
    let tmp = std::path::PathBuf::from(std::env::var("RACER_PAD_SCRATCH").unwrap_or_else(|_| std::env::temp_dir().join("racer_dialog_pad").to_string_lossy().into_owned())).join(format!("{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("HOME", &tmp); std::env::set_var("XDG_CONFIG_HOME", &tmp);
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
    }
    let win = shot::install(W, H);
    let w = World::default();
    let d = Drive::load(Store::default(), &w);
    let app = App::new(d, w, BTreeMap::from([("RACER_ENGINE".to_string(), "julia".to_string())]), tmp.clone(), None, Box::new(|_| Ok(None)));
    app.state.borrow().pad.pads.plug("pad0", "Test pad");
    app.win.show().unwrap();
    step(&app, &win);

    assert!(labels(&app).is_empty());

    open_about(&app, &win);
    let l = labels(&app);
    assert!(l.iter().any(|x| x == "Close"), "{l:?}");
    assert!(!l.iter().any(|x| x == "Garage" || x == "Settings"), "controls behind the box leak in: {l:?}");
    let rings = app.state.borrow().pad.d.dialog_rings(&app.state.borrow().pad.c);
    assert_eq!(rings.len(), 1, "a ring on the box's first control");
    assert!(app.state.borrow().pad.d.rings(&app.state.borrow().pad.c).is_empty(), "no ring on the window behind");

    for _ in 0..l.len() {
        let on_close = {
            let s = app.state.borrow();
            let r = s.pad.d.dialog_rings(&s.pad.c);
            r.first().is_some_and(|r| r.label == "Close")
        };
        if on_close {
            break;
        }
        press(&app, &win, &["rb"]);
    }
    press(&app, &win, &["a"]);
    assert_eq!(app.win.get_page(), "drive", "A on Close closes the box");

    open_about(&app, &win);
    press(&app, &win, &["b"]);
    assert_eq!(app.win.get_page(), "drive", "B closes the box");

    open_about(&app, &win);
    press(&app, &win, &["rt", "lt"]);
    assert_eq!(app.win.get_page(), "about");
    assert!(labels(&app).iter().any(|x| x == "Close"));
    press(&app, &win, &["b"]);
    assert!(labels(&app).is_empty());
    press(&app, &win, &["y"]);
    assert_eq!(app.win.get_page(), "garage", "Y steps screens again once the box is shut");
    press(&app, &win, &["down"]);
    assert!(app.state.borrow().pad.d.focus.id.is_some(), "the pad focuses a control of the main screen again");
    let _ = app.win.global::<PadState>().get_rings().row_count();
}

#[test]
fn the_hint_bar_says_how_to_open_the_point_grid() {
    for win in [false, true] {
        let mut c = padlayer::Ctx::new(win, false);
        assert!(!c.hint().contains("R3"), "no pad: no pick mode hint: {}", c.hint());
        c.pad_on = true;
        c.follow = iq_pad::hints::Follow::fixed(iq_pad::InputKind::Pad);
        let h = c.hint();
        assert!(h.contains(iq_pad::grid::HINT_OPEN) && !h.contains("Back, then A"), "{h}");
    }
}
