// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::rc::Rc;

use racer_launcher::calib::{CalPaths, Joy, STEPS};
use racer_launcher::model::{Drive, World};
use racer_launcher::padlayer;
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, CalState};
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::platform::WindowEvent;
use slint::{ComponentHandle, SharedString};

const W: u32 = 1100;
const H: u32 = 900;

fn joy() -> Joy {
    Joy { present: true, name: "Test stick".into(), class: iq_pad::evdev::DevClass::Stick, axes: vec![0.0; 4], buttons: vec![0; 12] }
}
fn step_key(app: &App) -> &'static str { STEPS[app.state.borrow().calib.as_ref().unwrap().step] }
fn draw(app: &App, win: &Rc<MinimalSoftwareWindow>) -> Vec<u8> {
    let mut rgb = vec![];
    for _ in 0..3 { app.sync_now(); rgb = shot::render(win, W, H); padlayer::tick(&app.state, &app.win); }
    rgb
}
fn to_the_end(app: &App, win: &Rc<MinimalSoftwareWindow>) {
    {
        let mut s = app.state.borrow_mut();
        let c = s.calib.as_mut().unwrap();
        c.frame(&joy());
        assert!(c.start_wizard());
        for _ in 0..STEPS.len() { if STEPS[c.step] == "done" { break; } c.skip_this(); }
        assert_eq!(STEPS[c.step], "done");
    }
    draw(app, win);
}
fn key(app: &App, t: &str) {
    let text: SharedString = t.into();
    app.win.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    app.win.window().dispatch_event(WindowEvent::KeyReleased { text });
}

#[test]
fn restart_calibration_after_the_end_by_key_mouse_and_pad() {
    let root = std::env::temp_dir().join(format!("racer-calib-restart-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("cal")).unwrap();
    unsafe {
        std::env::set_var("HOME", &root);
        std::env::set_var("XDG_CONFIG_HOME", root.join("cfg"));
        std::env::set_var("SIM_RACING_DIR", root.join("sim"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
    }
    let shots = std::env::var("RACER_SHOT_DIR").ok();
    let save = |name: &str, rgb: &[u8]| if let Some(d) = &shots {
        let mut v = format!("P6\n{W} {H}\n255\n").into_bytes();
        v.extend_from_slice(rgb);
        std::fs::write(format!("{d}/{name}.ppm"), v).unwrap();
    };
    let win = shot::install(W, H);
    let w = World::default();
    let d = Drive::load(Store::default(), &w);
    let app = App::new(d, w, BTreeMap::new(), root.clone(), None, Box::new(|_| Ok(None)));
    let cal = root.join("cal");
    app.attach_calibration(CalPaths { conf: cal.join("joystick.conf"), profile_dir: cal.join("joystick_profiles"), builtin_dir: cal.join("controller_profiles") }, "", "2026-12-15");
    app.state.borrow().pad.pads.plug("pad0", "Test pad");
    app.win.set_page("calibrate".into());
    app.win.show().unwrap();
    app.win.window().dispatch_event(WindowEvent::WindowActiveChanged(true));
    let g = app.win.global::<CalState>();
    draw(&app, &win);
    assert!(!g.get_done(), "no Restart before the wizard has run");
    let spots = |app: &App| app.state.borrow().pad.c.spots.keys().cloned().collect::<Vec<_>>();
    assert!(spots(&app).iter().any(|s| s == "calibrate:start-wizard") && !spots(&app).iter().any(|s| s == "calibrate:restart"));

    to_the_end(&app, &win);
    assert!(g.get_done());
    let rgb = draw(&app, &win);
    save("calib_restart_done", &rgb);
    assert!(spots(&app).iter().any(|s| s == "calibrate:restart"), "the button is there: {:?}", spots(&app));
    assert!(!spots(&app).iter().any(|s| s == "calibrate:start-wizard"), "in place of Start wizard");
    g.invoke_restart();
    assert_eq!(step_key(&app), "rest", "restarted from the first step");
    assert!(!g.get_done());
    save("calib_restart_after", &draw(&app, &win));

    to_the_end(&app, &win);
    key(&app, "r");
    assert_eq!(step_key(&app), "rest", "R restarts");

    to_the_end(&app, &win);
    let mut reached = false;
    for _ in 0..40 {
        let cur = app.state.borrow().pad.d.focus.id.clone();
        if cur.as_deref() == Some("calibrate:restart") { reached = true; break; }
        app.state.borrow().pad.pads.press("pad0", if cur.is_none() { "down" } else { "rb" });
        for _ in 0..2 { padlayer::tick(&app.state, &app.win); shot::render(&win, W, H); }
    }
    assert!(reached, "the pad reaches Restart calibration (focus {:?})", app.state.borrow().pad.d.focus.id);
    save("calib_restart_pad_focus", &shot::render(&win, W, H));
    app.state.borrow().pad.pads.press("pad0", "a");
    for _ in 0..2 { padlayer::tick(&app.state, &app.win); shot::render(&win, W, H); }
    assert_eq!(step_key(&app), "rest", "A on Restart calibration restarts");
    let _ = std::fs::remove_dir_all(&root);
}
