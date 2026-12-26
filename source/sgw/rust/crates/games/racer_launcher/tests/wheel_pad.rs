// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use racer_launcher::calib::{CalPaths, Joy};
use racer_launcher::model::{Drive, World};
use racer_launcher::padlayer;
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, DriveState};
use slint::ComponentHandle;

const W: u32 = 1100;
const H: u32 = 760;
const WHEEL: &str = "evdev:/dev/input/by-id/usb-test-wheel-event-joystick";

fn step(app: &App, win: &Rc<slint::platform::software_renderer::MinimalSoftwareWindow>) {
    padlayer::tick(&app.state, &app.win);
    shot::render(win, W, H);
}

#[test]
fn a_wheel_paddle_does_not_reach_the_launcher_while_its_game_runs() {
    let tmp = std::env::temp_dir().join(format!("racer_wheel_pad_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("HOME", &tmp); std::env::set_var("XDG_CONFIG_HOME", &tmp);
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
    }
    let win = shot::install(W, H);
    let started: Rc<RefCell<usize>> = Default::default();
    let s2 = started.clone();
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.telemetry = false;
    let app = App::new(d, w, BTreeMap::from([("RACER_ENGINE".to_string(), "julia".to_string())]), tmp.clone(), None, Box::new(move |_spec| {
        *s2.borrow_mut() += 1;
        std::process::Command::new("sleep").arg("60").spawn().map(Some).map_err(|e| e.to_string())
    }));
    app.attach_calibration(CalPaths { conf: tmp.join("joystick.conf"), profile_dir: tmp.join("jp"), builtin_dir: tmp.join("cp") }, "", "2026-12-04");
    app.state.borrow().pad.pads.plug(WHEEL, "Test wheel");
    app.win.show().unwrap();
    for _ in 0..3 {
        step(&app, &win);
    }
    let press = |names: &[&str]| {
        for n in names {
            app.state.borrow().pad.pads.press(WHEEL, n);
            step(&app, &win);
            step(&app, &win);
        }
    };
    let focus = || app.state.borrow().pad.d.focus.id.clone();

    app.state.borrow_mut().pad.d.focus.id = Some("drive:telemetry".into());
    press(&["a"]);
    assert!(app.state.borrow().drive.telemetry, "A uses the focused control while no game runs");
    press(&["a"]);
    assert!(!app.state.borrow().drive.telemetry);

    app.win.global::<DriveState>().invoke_start();
    step(&app, &win);
    step(&app, &win);
    assert_eq!(*started.borrow(), 1);
    assert!(app.state.borrow().running);
    let pid = app.state.borrow().child.as_ref().map(|c| c.id()).expect("the game's process");
    assert!(padlayer::pads_muted(&app.state.borrow()));

    app.state.borrow_mut().pad.d.focus.id = Some("drive:stop".into());
    press(&["a", "b", "x", "y", "lb", "rb", "lt", "rt", "back", "start", "a", "left", "right", "up", "down", "a", "back", "a"]);
    {
        let mut s = app.state.borrow_mut();
        assert_eq!(s.child.as_ref().map(|c| c.id()), Some(pid), "the game was not stopped");
        assert!(matches!(s.child.as_mut().unwrap().try_wait(), Ok(None)), "the game's process is still running");
        assert!(s.running, "the launcher still has its game running");
        assert_eq!(s.pad.c.menu, None, "Start did not open the menu");
        assert!(!s.pad.c.card_open, "Back did not open the card");
        assert!(!s.pad.quit);
        assert_eq!(*started.borrow(), 1, "nothing started a second game");
    }
    assert_eq!(focus().as_deref(), Some("drive:stop"), "the ring did not move");
    assert_eq!(app.win.get_page().as_str(), "drive");

    app.win.global::<DriveState>().invoke_stop();
    step(&app, &win);
    assert!(app.state.borrow().child.is_none());
    assert!(!padlayer::pads_muted(&app.state.borrow()));
    app.state.borrow_mut().pad.d.focus.id = Some("drive:telemetry".into());
    press(&["a"]);
    assert!(app.state.borrow().drive.telemetry, "after the game, A uses the focused control again");
    press(&["a"]);

    let joy = Joy { present: true, name: "Test wheel".into(), axes: vec![0.0, 1.0, 1.0, 1.0], buttons: vec![0; 13], ..Default::default() };
    app.feed_joy(&joy);
    assert!(app.state.borrow_mut().calib.as_mut().unwrap().start_wizard());
    assert!(padlayer::pads_muted(&app.state.borrow()));
    app.state.borrow_mut().pad.d.focus.id = Some("drive:telemetry".into());
    press(&["a", "b", "down", "start"]);
    {
        let s = app.state.borrow();
        assert!(!s.drive.telemetry, "A did not use a control while the wizard reads the wheel");
        assert_eq!(s.pad.c.menu, None);
        assert_eq!(s.pad.d.focus.id.as_deref(), Some("drive:telemetry"));
    }
    app.state.borrow_mut().calib.as_mut().unwrap().step = racer_launcher::calib::STEPS.len() - 1;
    assert!(!padlayer::pads_muted(&app.state.borrow()));
    press(&["a"]);
    assert!(app.state.borrow().drive.telemetry, "at Done the pad uses the controls again");
    let _ = std::fs::remove_dir_all(&tmp);
}
