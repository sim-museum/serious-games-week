// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, DriveState};
use slint::{ComponentHandle, Model};

#[test]
fn the_window_renders_and_edits_reach_the_model() {
    unsafe { iq_common::test_support::scratch_home_once("racer_window") };
    unsafe { std::env::set_var("SIM_RACING_DIR", std::env::temp_dir().join(format!("racer_simdir_{}", std::process::id()))) };
    let win = shot::install(1100, 760);
    drive_tab_and_about(&win);
    garage_page(&win);
    other_pages(&win);
}

fn drive_tab_and_about(win: &std::rc::Rc<slint::platform::software_renderer::MinimalSoftwareWindow>) {
    let w = World::default();
    let d = Drive::load( { let mut s = Store::default(); s.set("session/track", 0); s.set("session/mode", 0); s }, &w);
    let seen: std::rc::Rc<std::cell::RefCell<Vec<_>>> = Default::default();
    let s2 = seen.clone();
    let spawn: racer_launcher::ui::Spawn = Box::new(move |spec| {
        s2.borrow_mut().push(spec.clone());
        Ok(None)
    });
    let app = App::new(d, w, BTreeMap::from([("RACER_ENGINE".to_string(), "julia".to_string())]), std::env::temp_dir(), None, spawn);
    app.win.show().unwrap();

    let rgb = shot::render(win, 1100, 760);
    let (colours, share) = shot::busyness(&rgb);
    assert!(colours > 20 && share > 0.03, "drive page looks blank: {colours} colours, {share:.3} drawn");
    let drive_pic = rgb.clone();
    if let Ok(dir) = std::env::var("RACER_SHOT_DIR") {
        write_ppm(&format!("{dir}/drive.ppm"), &rgb);
    }

    let g = app.win.global::<DriveState>();
    g.set_track(1);
    g.invoke_int_edited("track".into(), 1);
    g.set_mode(1);
    g.invoke_int_edited("mode".into(), 1);
    assert_eq!(app.state.borrow().drive.track, 0, "race cannot be on the skidpad");
    assert_eq!(g.get_track(), 0);
    g.invoke_start();
    assert_eq!(seen.borrow().len(), 1);
    assert_eq!(seen.borrow()[0].env["JM_MODE"], "race");
    assert!(g.get_running());

    app.win.set_page("about".into());
    let rgb = shot::render(win, 1100, 760);
    assert_ne!(rgb, drive_pic, "the About page replaced the Drive page");
    let (colours, share) = shot::busyness(&rgb);
    assert!(colours > 10 && share > 0.005, "about page looks blank: {colours} colours, {share:.3}");
    if let Ok(dir) = std::env::var("RACER_SHOT_DIR") {
        write_ppm(&format!("{dir}/about.ppm"), &rgb);
    }
}

fn write_ppm(path: &str, rgb: &[u8]) {
    let mut v = format!("P6\n1100 760\n255\n").into_bytes();
    v.extend_from_slice(rgb);
    std::fs::write(path, v).unwrap();
}


fn garage_page(win: &std::rc::Rc<slint::platform::software_renderer::MinimalSoftwareWindow>) {
    use racer_launcher::garage::{Choice, Garage, GarageData, RacerMath};
    use racer_launcher::ui::GarageState;
    let dir = std::env::temp_dir().join(format!("racer_garage_ui_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe { std::env::set_var("HOME", &dir); std::env::set_var("XDG_CONFIG_HOME", &dir); std::env::set_var("SIM_RACING_DIR", dir.join("juliaRacer")) };
    let data = GarageData::load(std::path::Path::new("/home/user/sgw/SAT/jrpkg/juliaRacer/JuliaMotorMTK/src")).expect("garage data");
    let mut w = World::default();
    w.refresh_saved();
    let d = Drive::load({ let mut s = Store::default(); s.set("session/track", 0); s.set("session/mode", 0); s }, &w);
    let app = App::new(d, w, BTreeMap::from([("RACER_ENGINE".to_string(), "julia".to_string())]), std::env::temp_dir(), None, Box::new(|_| Ok(None)));
    app.attach_garage(Garage::new(std::rc::Rc::new(data), std::rc::Rc::new(RacerMath::shipped()), Choice { base: "default".into(), named: None, name: None }));
    app.win.show().unwrap();
    app.win.set_page("garage".into());
    let g = app.win.global::<GarageState>();
    assert!(g.get_rows().row_count() > 20, "the knob list is shown");
    let rgb = shot::render(win, 1100, 760);
    let (colours, share) = shot::busyness(&rgb);
    assert!(colours > 10 && share > 0.02, "garage page looks blank: {colours} colours, {share:.3}");
    if let Ok(dir) = std::env::var("RACER_SHOT_DIR") {
        write_ppm(&format!("{dir}/garage.ppm"), &rgb);
    }
    assert!(!g.get_modified());
    g.invoke_text_edit("spring".into(), 0, "27".into());
    assert!(g.get_modified());
    assert_eq!(app.state.borrow().garage.as_ref().unwrap().k["spring"].flist()[0], 27.0);
    assert!(dir.join("juliaRacer/garage/current_default.toml").exists());
    g.invoke_option_edit("final_drive".into(), 2);
    g.invoke_option_edit("gear3".into(), 1);
    g.set_save_name("Test".into());
    g.invoke_save();
    let st = app.state.borrow();
    assert_eq!(st.drive.setup_key.as_deref(), Some("saved:Test - Zandvoort"));
    assert!(st.world.saved.iter().any(|s| s.name == "Test - Zandvoort"));
    drop(st);
    assert_eq!(app.win.global::<racer_launcher::ui::DriveState>().get_setup(), 2);
    g.invoke_reset();
    let _ = std::fs::remove_dir_all(&dir);
}


fn other_pages(win: &std::rc::Rc<slint::platform::software_renderer::MinimalSoftwareWindow>) {
    use racer_launcher::calib::{CalPaths, Joy};
    use racer_launcher::ui::{CalState, ReplayState, SettingsState};
    let dir = std::env::temp_dir().join(format!("racer_pages_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let rec = dir.join("rec");
    std::fs::create_dir_all(&rec).unwrap();
    for (k, n) in ["replay_monza 2ai 2026-11-30 21-15-59.jmr", "replay_spa 0ai 2026-12-01 09-00-00.jmr"].iter().enumerate() {
        std::fs::write(rec.join(n), "x").unwrap();
        let t = std::time::SystemTime::now() - std::time::Duration::from_secs(3600 * (2 - k as u64));
        std::fs::File::options().write(true).open(rec.join(n)).unwrap().set_modified(t).unwrap();
    }
    let seen: std::rc::Rc<std::cell::RefCell<Vec<_>>> = Default::default();
    let s2 = seen.clone();
    let w = World::default();
    let d = Drive::load(Store::default(), &w);
    let app = App::new(d, w, BTreeMap::from([("RACER_ENGINE".to_string(), "julia".to_string())]), dir.clone(), None, Box::new(move |spec| {
        s2.borrow_mut().push(spec.clone());
        Ok(None)
    }));
    app.win.show().unwrap();
    app.attach_replays(&rec);
    app.win.set_page("replays".into());
    let r = app.win.global::<ReplayState>();
    assert_eq!(r.get_labels().row_count(), 2);
    let picture = |name: &str| {
        let rgb = shot::render(win, 1100, 760);
        let (colours, share) = shot::busyness(&rgb);
        assert!(colours > 10 && share > 0.01, "{name} page looks blank");
        if let Ok(dir) = std::env::var("RACER_SHOT_DIR") {
            write_ppm(&format!("{dir}/{name}.ppm"), &rgb);
        }
    };
    picture("replays");
    r.invoke_watch();
    assert_eq!(seen.borrow().len(), 1);
    assert!(seen.borrow()[0].env["JM_REPLAY"].ends_with("replay_spa 0ai 2026-12-01 09-00-00.jmr"), "the newest recording plays first");
    assert_eq!(seen.borrow()[0].env["JM_AI"], "0");
    assert!(r.get_progress_visible() && !r.get_watch_enabled() && r.get_stop_enabled());
    r.invoke_watch();
    assert_eq!(seen.borrow().len(), 1, "no second start while one runs");
    r.invoke_stop();
    assert!(r.get_watch_enabled());
    let paths = CalPaths { conf: dir.join("joystick.conf"), profile_dir: dir.join("joystick_profiles"), builtin_dir: dir.join("controller_profiles") };
    app.attach_calibration(paths.clone(), "", "2026-12-01");
    app.win.set_page("calibrate".into());
    let c = app.win.global::<CalState>();
    let frame = |axes: [f64; 3]| Joy { present: true, name: "Test Wheel".into(), axes: axes.to_vec(), buttons: vec![0, 0, 0], ..Default::default() };
    app.feed_joy(&frame([0.0, 1.0, 1.0]));
    assert!(c.get_device_text().contains("3 axes"));
    c.invoke_start();
    assert!(c.get_instruction().starts_with("Step 1"));
    for _ in 0..3 {
        app.feed_joy(&frame([0.0, 1.0, 1.0]));
    }
    c.invoke_capture();
    assert!(c.get_instruction().starts_with("Step 2"));
    for v in [-0.8, 0.8, 0.0] {
        app.feed_joy(&frame([v, 1.0, 1.0]));
    }
    app.feed_joy(&frame([0.0, -1.0, 1.0]));
    app.feed_joy(&frame([0.0, 1.0, 1.0]));
    c.invoke_capture();
    assert!(c.get_instruction().starts_with("Step 3"), "{}", c.get_message());
    picture("calibrate");
    c.invoke_save();
    assert!(!paths.conf.exists(), "no joystick.conf from a wizard at step 3");
    assert!(c.get_message().starts_with("Not saved"), "{}", c.get_message());
    app.state.borrow_mut().calib.as_mut().unwrap().step = racer_launcher::calib::STEPS.len() - 1;
    c.invoke_save();
    assert!(paths.conf.exists(), "Save writes joystick.conf");
    app.win.set_page("settings".into());
    let s = app.win.global::<SettingsState>();
    s.invoke_text_size(1);
    assert!((app.state.borrow().zoom.zoom - 1.1).abs() < 1e-6);
    s.invoke_text_size(0);
    assert!((app.state.borrow().zoom.zoom - 1.0).abs() < 1e-6);
    picture("settings");
    let _ = std::fs::remove_dir_all(&dir);
}
