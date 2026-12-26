// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use racer_launcher::calib::CalPaths;
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, CalState, PadState};
use slint::{ComponentHandle, Model};

const W: u32 = 1100;
const H: u32 = 1500;

fn rows(app: &App) -> Vec<(String, String, String)> {
    let m = app.win.global::<CalState>().get_rows();
    (0..m.row_count()).map(|i| { let r = m.row_data(i).unwrap(); (r.label.to_string(), r.value.to_string(), r.act.to_string()) }).collect()
}
fn row(app: &App, label: &str) -> usize {
    rows(app).iter().position(|r| r.0.trim() == label).unwrap_or_else(|| panic!("no row {label}: {:?}", rows(app)))
}
fn tick(app: &App, n: usize) {
    for _ in 0..n { app.controls_tick(); }
}
fn with_lives(app: &App, f: impl FnOnce(&mut Vec<iq_pad::bind::Live>)) {
    f(&mut app.state.borrow_mut().controls.as_mut().unwrap().lives);
}

#[test]
fn assign_any_command_to_any_controller_and_save() {
    unsafe { iq_common::test_support::scratch_home_once("racer_controls_assign") };
    let root = std::env::temp_dir().join(format!("racer-controls-assign-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("cal")).unwrap();
    let ev = root.join("none.ev");
    std::fs::write(&ev, b"").unwrap();
    let list = root.join("pads.txt");
    std::fs::write(&list, format!("evdev:/by-id/w\tTest wheel\t{0}\twheel\nevdev:/by-id/p\tTest pedals\t{0}\tpedals\nevdev:/by-id/s\tTest shifter\t{0}\tshifter\n", ev.display())).unwrap();
    unsafe {
        std::env::set_var("RACER_TEST_PADS", &list);
        std::env::set_var("XDG_CONFIG_HOME", root.join("cfg"));
        std::env::set_var("SIM_RACING_DIR", root.join("sim"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
    }
    let win = shot::install(W, H);
    let w = World::default();
    let d = Drive::load(Store::default(), &w);
    let app = App::new(d, w, BTreeMap::new(), root.clone(), None, Box::new(|_| Ok(None)));
    let cal = root.join("cal");
    app.attach_calibration(CalPaths { conf: cal.join("joystick.conf"), profile_dir: cal.join("joystick_profiles"), builtin_dir: cal.join("controller_profiles") }, "", "2026-12-14");
    app.win.set_page("calibrate".into());
    app.win.show().unwrap();
    let shots = std::env::var("RACER_SHOT_DIR").ok();
    let save = |name: &str, scroll: f32| {
        app.sync_now();
        app.win.global::<PadState>().set_scroll_y(-scroll);
        if let Some(dir) = &shots {
            let mut v = format!("P6\n{W} {H}\n255\n").into_bytes();
            v.extend_from_slice(&shot::render(&win, W, H));
            std::fs::write(format!("{dir}/{name}.ppm"), v).unwrap();
        }
    };
    let g = app.win.global::<CalState>();
    assert!(!g.get_panel_open(), "the wizard's way first");
    save("racing-1-wizard-way", 0.0);
    g.invoke_open_panel(true);
    assert!(g.get_panel_open());
    let r = rows(&app);
    for l in ["Steering", "Throttle", "Brake", "Clutch", "Shift up", "Shift down", "Change view", "Pause", "Instant replay (after the race)", "Wheel", "Pedals", "Shifter / buttons", "Save", "Cancel", "Restore defaults"] {
        assert!(r.iter().any(|x| x.0.trim() == l), "a row {l}: {r:?}");
    }
    assert!(!r.iter().any(|x| x.0.contains("Test ")), "no device's own (product) name on screen");
    assert!(r[row(&app, "Steering")].1.starts_with("Wheel: axis 1"), "{:?}", r[row(&app, "Steering")]);

    g.invoke_row_act(row(&app, "Throttle") as i32);
    tick(&app, 8);
    with_lives(&app, |l| l[1].set_axis(9, 1.0));
    tick(&app, 2);
    assert_eq!(rows(&app)[row(&app, "Throttle")].1, "Pedals: axis 1 (gas)");
    with_lives(&app, |l| l[1].set_axis(9, -1.0));
    g.invoke_row_act(row(&app, "Brake") as i32);
    tick(&app, 8);
    with_lives(&app, |l| l[1].set_axis(10, 1.0));
    tick(&app, 2);
    with_lives(&app, |l| l[1].set_axis(10, -1.0));
    for (cmd, b) in [("Shift up", 0u16), ("Shift down", 1)] {
        g.invoke_row_act(row(&app, cmd) as i32);
        tick(&app, 8);
        with_lives(&app, |l| l[2].set_button(0x120 + b, true));
        tick(&app, 2);
        with_lives(&app, |l| l[2].set_button(0x120 + b, false));
    }
    assert_eq!(rows(&app)[row(&app, "Shift down")].1, "Shifter / buttons: button 2");
    g.invoke_row_adjust(row(&app, "Change view") as i32, -1);
    assert_eq!(rows(&app)[row(&app, "Change view")].1, "Shifter / buttons: button 8");
    g.invoke_row_clear(row(&app, "Clutch") as i32);
    assert_eq!(rows(&app)[row(&app, "Clutch")].1, "\u{2014}");
    with_lives(&app, |l| { l[0].set_axis(0, 0.5); l[1].set_axis(9, 0.0); l[2].set_button(0x121, true); });
    tick(&app, 1);
    save("racing-2-assign-screen", 0.0);
    g.invoke_row_act(row(&app, "axis 1 (X)") as i32);
    g.invoke_row_act(row(&app, "Calibrate") as i32);
    for v in [-0.9, 0.95, 0.02] { with_lives(&app, |l| l[0].set_axis(0, v)); tick(&app, 1); }
    save("racing-3-calibrating-an-axis", 500.0);
    g.invoke_row_act(row(&app, "Calibrate") as i32);
    g.invoke_row_adjust(row(&app, "Dead zone") as i32, 2);
    let c = rows(&app)[row(&app, "Calibrate")].1.clone();
    assert_eq!(c, "min -0.90  centre +0.02  max +0.95", "{c}");
    assert_eq!(rows(&app)[row(&app, "Dead zone")].1, "2 %", "steering starts with none");
    save("racing-4-axis-calibrated", 500.0);
    g.invoke_row_act(row(&app, "Save") as i32);
    g.invoke_dialog_ok();
    let conf = cal.join("controls.conf");
    let b = iq_pad::bind::Binds::load(&conf).expect("saved");
    assert_eq!(b.devs.len(), 3, "{}", std::fs::read_to_string(&conf).unwrap());
    assert!(b.map.contains_key("steer") && b.map.contains_key("throttle") && b.map.contains_key("shift_up") && !b.map.contains_key("clutch"));
    assert!(g.get_using_text().contains("the assigned controls"), "{}", g.get_using_text());
    g.invoke_row_clear(row(&app, "Steering") as i32);
    g.invoke_row_act(row(&app, "Cancel") as i32);
    assert!(rows(&app)[row(&app, "Steering")].1.starts_with("Wheel: axis 1"));
    g.invoke_row_act(row(&app, "Restore defaults") as i32);
    assert!(rows(&app)[row(&app, "Throttle")].1.starts_with("Wheel:"), "{:?}", rows(&app)[row(&app, "Throttle")]);
    g.invoke_row_act(row(&app, "Cancel") as i32);

    with_lives(&app, |l| l[0].set_axis(0, 0.0));
    g.invoke_row_act(row(&app, "Wizard: set the commands one after the other") as i32);
    tick(&app, 8);
    save("racing-5-wizard-step", 0.0);
    with_lives(&app, |l| l[0].set_axis(0, 0.9));
    tick(&app, 2);
    assert!(rows(&app)[0].0.starts_with("Step 2 of"), "{:?}", rows(&app)[0]);
    g.invoke_row_act(row(&app, "Skip this one") as i32);
    g.invoke_row_act(row(&app, "Back") as i32);
    assert!(rows(&app)[0].0.starts_with("Step 2 of"));
    while rows(&app).iter().any(|r| r.0 == "Skip this one") { g.invoke_row_act(row(&app, "Skip this one") as i32); }
    let r = rows(&app);
    assert!(r[0].0.starts_with("Done: 1 set,"), "{:?}", r[0]);
    assert!(r[row(&app, "Throttle")].1.ends_with("(skipped)") && r[row(&app, "Throttle")].1.starts_with("Pedals"), "a skipped command keeps what it had: {:?}", r[row(&app, "Throttle")]);
    save("racing-6-wizard-summary", 0.0);
    g.invoke_row_act(row(&app, "Cancel") as i32);
    g.invoke_open_panel(false);
    assert!(!g.get_panel_open());
    let _ = std::fs::remove_dir_all(&root);
}
