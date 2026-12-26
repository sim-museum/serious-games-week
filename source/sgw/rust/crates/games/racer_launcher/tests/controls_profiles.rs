// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use racer_launcher::calib::CalPaths;
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, CalState, PadState};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model};

const W: u32 = 1100;
const H: u32 = 1500;

fn rows(app: &App) -> Vec<(String, String, String, bool)> {
    let m = app.win.global::<CalState>().get_rows();
    (0..m.row_count()).map(|i| { let r = m.row_data(i).unwrap(); (r.label.to_string(), r.value.to_string(), r.act.to_string(), r.busy) }).collect()
}
fn row(app: &App, label: &str) -> usize {
    rows(app).iter().position(|r| r.0.trim() == label).unwrap_or_else(|| panic!("no row {label}: {:?}", rows(app)))
}
fn busy(app: &App, label: &str) -> bool { rows(app)[row(app, label)].3 }
fn tick(app: &App, n: usize) { for _ in 0..n { app.controls_tick(); } }
fn with_lives(app: &App, f: impl FnOnce(&mut Vec<iq_pad::bind::Live>)) { f(&mut app.state.borrow_mut().controls.as_mut().unwrap().lives); }
fn profiles(app: &App) -> Vec<(String, bool, String)> {
    let m = app.win.global::<CalState>().get_saved_profiles();
    (0..m.row_count()).map(|i| { let p = m.row_data(i).unwrap(); (p.name.to_string(), p.last, p.info.to_string()) }).collect()
}
fn prof(app: &App, name: &str) -> i32 { profiles(app).iter().position(|p| p.0 == name).unwrap_or_else(|| panic!("no profile {name}: {:?}", profiles(app))) as i32 }

#[test]
fn assign_arms_at_one_click_and_profiles_are_named_listed_and_loaded() {
    unsafe { iq_common::test_support::scratch_home_once("racer_controls_profiles") };
    let root = std::env::temp_dir().join(format!("racer-controls-profiles-{}", std::process::id()));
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
    app.attach_calibration(CalPaths { conf: cal.join("joystick.conf"), profile_dir: cal.join("joystick_profiles"), builtin_dir: cal.join("controller_profiles") }, "", "2026-12-21");
    app.win.set_page("calibrate".into());
    app.win.show().unwrap();
    let shots = std::env::var("RACER_SHOT_DIR").ok();
    let draw = || { shot::render(&win, W, H) };
    let save = |name: &str, scroll: f32| {
        app.sync_now();
        app.win.global::<PadState>().set_scroll_y(-scroll);
        let px = draw();
        if let Some(dir) = &shots {
            let mut v = format!("P6\n{W} {H}\n255\n").into_bytes();
            v.extend_from_slice(&px);
            std::fs::write(format!("{dir}/{name}.ppm"), v).unwrap();
        }
    };
    let g = app.win.global::<CalState>();
    g.invoke_open_panel(true);
    draw();

    let sid = format!("controls:act:{}", row(&app, "Throttle"));
    let (x, y) = { let s = app.state.borrow(); let r = s.pad.c.spots.get(&sid).unwrap_or_else(|| panic!("no spot {sid}")).rect; r.center() };
    let at = LogicalPosition::new(x as f32, y as f32);
    app.win.window().dispatch_event(WindowEvent::PointerMoved { position: at });
    app.win.window().dispatch_event(WindowEvent::PointerPressed { position: at, button: PointerEventButton::Left });
    for v in [0.10, 0.12] { with_lives(&app, |l| l[0].set_axis(0, v)); tick(&app, 1); draw(); }
    app.win.window().dispatch_event(WindowEvent::PointerReleased { position: at, button: PointerEventButton::Left });
    draw();
    assert!(busy(&app, "Throttle"), "one click arms Assign: {:?}", rows(&app)[row(&app, "Throttle")]);
    let r = &rows(&app)[row(&app, "Throttle")];
    assert_eq!(r.2, "Cancel");
    assert!(r.1.starts_with("Press the button or move the control now... 10 s"), "{:?}", r.1);
    save("profiles-1-assign-armed", 0.0);
    tick(&app, 60);
    assert!(busy(&app, "Throttle") && rows(&app)[row(&app, "Throttle")].1.contains("... 8 s"), "{:?}", rows(&app)[row(&app, "Throttle")]);
    g.invoke_row_act(row(&app, "Brake") as i32);
    assert!(busy(&app, "Brake") && !busy(&app, "Throttle"), "{:?}", rows(&app));
    g.invoke_row_act(row(&app, "Brake") as i32);
    assert!(!busy(&app, "Brake"));
    g.invoke_row_act(row(&app, "Throttle") as i32);
    assert!(busy(&app, "Throttle"));
    g.invoke_escape();
    assert!(!busy(&app, "Throttle"));
    g.invoke_row_act(row(&app, "Throttle") as i32);
    tick(&app, 305);
    assert!(!busy(&app, "Throttle"), "{:?}", rows(&app)[row(&app, "Throttle")]);
    with_lives(&app, |l| l[0].set_axis(0, 0.0));
    g.invoke_row_act(row(&app, "Throttle") as i32);
    tick(&app, 8);
    with_lives(&app, |l| l[1].set_axis(9, 1.0));
    tick(&app, 2);
    with_lives(&app, |l| l[1].set_axis(9, -1.0));
    assert!(!busy(&app, "Throttle"));
    assert_eq!(rows(&app)[row(&app, "Throttle")].1, "Pedals: axis 1 (gas)");

    assert!(profiles(&app).is_empty());
    g.invoke_row_act(row(&app, "Save") as i32);
    assert_eq!(g.get_dialog(), 1, "Save opens the name dialog");
    assert!(!cal.join("controls.conf").exists(), "nothing written before the name");
    assert_eq!(g.get_dialog_name().as_str(), "Wheel 2026-12-21");
    save("profiles-2-save-as", 0.0);
    g.set_dialog_name("Gas on the pedals".into());
    g.invoke_dialog_edited("Gas on the pedals".into());
    g.invoke_dialog_ok();
    assert_eq!(g.get_dialog(), 0);
    let b = iq_pad::bind::Binds::load(&cal.join("controls.conf")).expect("controls.conf written");
    assert!(b.map.contains_key("throttle"));
    assert!(cal.join("control_profiles/Gas on the pedals.conf").is_file());
    assert_eq!(profiles(&app), vec![("Gas on the pedals".to_string(), true, "2 controllers".to_string())]);
    g.invoke_row_clear(row(&app, "Clutch") as i32);
    g.invoke_row_act(row(&app, "Save") as i32);
    g.invoke_dialog_ok();
    assert_eq!(profiles(&app).len(), 2);
    assert!(profiles(&app).iter().any(|p| p.0 == "Wheel 2026-12-21" && p.1), "{:?}", profiles(&app));
    g.invoke_profile_load(prof(&app, "Gas on the pedals"));
    assert_ne!(rows(&app)[row(&app, "Clutch")].1, "\u{2014}", "the clutch is back");
    assert!(g.get_profile_note().contains("Loaded \"Gas on the pedals\""), "{}", g.get_profile_note());
    assert!(profiles(&app).iter().any(|p| p.0 == "Gas on the pedals" && p.1));
    g.invoke_profile_rename(prof(&app, "Wheel 2026-12-21"));
    assert_eq!(g.get_dialog(), 2);
    assert_eq!(g.get_dialog_name().as_str(), "Wheel 2026-12-21");
    g.set_dialog_name("No clutch".into());
    g.invoke_dialog_edited("No clutch".into());
    g.invoke_dialog_ok();
    assert!(profiles(&app).iter().any(|p| p.0 == "No clutch") && !profiles(&app).iter().any(|p| p.0 == "Wheel 2026-12-21"), "{:?}", profiles(&app));
    save("profiles-3-list", 0.0);
    g.invoke_profile_delete(prof(&app, "No clutch"));
    assert_eq!(g.get_dialog(), 3);
    assert!(g.get_dialog_text().contains("Delete the profile \"No clutch\"?"));
    save("profiles-4-delete-asks", 0.0);
    g.invoke_dialog_cancel();
    assert_eq!(profiles(&app).len(), 2);
    g.invoke_profile_delete(prof(&app, "No clutch"));
    g.invoke_escape();
    assert_eq!(g.get_dialog(), 0, "Esc closes the question");
    assert_eq!(profiles(&app).len(), 2);
    g.invoke_profile_delete(prof(&app, "No clutch"));
    g.invoke_dialog_ok();
    assert_eq!(profiles(&app).iter().map(|p| p.0.as_str()).collect::<Vec<_>>(), vec!["Gas on the pedals"]);
    let other = std::fs::read_to_string(cal.join("control_profiles/Gas on the pedals.conf")).unwrap().replace("evdev:/by-id/w Test wheel", "evdev:/by-id/x Other wheel");
    std::fs::write(cal.join("control_profiles/Other wheel.conf"), other).unwrap();
    app.sync_now();
    g.invoke_profile_load(prof(&app, "Other wheel"));
    let note = g.get_profile_note().to_string();
    assert!(note.contains("made for another controller and is used with the wheel") && !note.contains("Other wheel\" ") && !note.contains("Test"), "{note}");
    assert!(rows(&app)[row(&app, "Steering")].1.starts_with("Wheel: axis 1"), "{:?}", rows(&app)[row(&app, "Steering")]);
    std::fs::remove_file(cal.join("controls.conf")).unwrap();
    g.invoke_open_panel(false);
    g.invoke_open_panel(true);
    assert!(cal.join("controls.conf").is_file(), "the last profile loaded again");
    assert!(g.get_profile_note().contains("The last profile used, \"Other wheel\", was loaded."), "{}", g.get_profile_note());
    let words = format!("{:?} {:?} {}", rows(&app), profiles(&app).iter().map(|p| &p.2).collect::<Vec<_>>(), g.get_profile_note());
    assert!(!words.contains("Test "), "{words}");
    let _ = std::fs::remove_dir_all(&root);
}
