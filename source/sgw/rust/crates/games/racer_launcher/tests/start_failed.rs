// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::process::Command;

use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, DriveState};
use slint::ComponentHandle;

#[test]
fn a_racer_that_cannot_start_says_why_in_the_launcher() {
    let tmp = std::env::temp_dir().join(format!("racer_start_failed_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(tmp.join("data")).unwrap();
    unsafe {
        std::env::set_var("HOME", &tmp);
        std::env::set_var("XDG_CONFIG_HOME", &tmp);
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
        std::env::set_var("SGW_LOG_DIR", tmp.join("logs"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
    }
    let _win = shot::install(1100, 760);
    let world = World::default();
    let d = Drive::load(Store::default(), &world);
    assert_eq!((d.track_key(), d.mode, d.laps), ("watglen", 1, 3));
    let base: BTreeMap<String, String> = [("SGW_ROOT", tmp.join("root")), ("RACER_DATA", tmp.join("data")), ("SGW_RACER_BIN", std::path::PathBuf::from("/bin/sh")), ("HOME", tmp.clone())]
        .into_iter().map(|(k, v)| (k.to_string(), v.to_string_lossy().into_owned())).collect();
    let script = "printf 'waiting\\nasking the host at 192.168.1.5:47700 for its race (12 s)\\n/logs/racer.log\\n' > \"$RACER_START_FILE\"; sleep 1.5; \
                  printf 'failed\\nthe host at 192.168.1.5:47700 did not answer in 900 s\\n/logs/racer.log\\n' > \"$RACER_START_FILE\"; exit 2";
    let spawn: racer_launcher::ui::Spawn = Box::new(move |spec| {
        assert!(spec.env.contains_key("RACER_START_FILE"), "the launcher names a start file");
        assert!(spec.args.windows(2).any(|a| a[0] == "--track" && a[1] == "watglen") && spec.args.windows(2).any(|a| a[0] == "--mode" && a[1] == "race"), "{:?}", spec.args);
        Command::new("sh").args(["-c", script]).env_clear().envs(&spec.env).spawn().map(Some).map_err(|e| e.to_string())
    });
    let app = App::new(d, world, base, tmp.clone(), None, spawn);
    app.win.global::<DriveState>().invoke_start();
    assert!(app.state.borrow().running, "{}", app.state.borrow().status);
    let t = std::time::Instant::now();
    let mut waiting_seen = false;
    while t.elapsed().as_secs() < 10 {
        let said = app.state.borrow_mut().poll_start_note();
        if said && app.state.borrow().status.starts_with("The 3D view opens when the host answers: asking the host at 192.168.1.5:47700") { waiting_seen = true; }
        if app.state.borrow_mut().poll_game() { break; }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let s = app.state.borrow();
    assert!(waiting_seen, "the wait for the host is shown: {}", s.status);
    assert!(!s.running);
    assert_eq!(s.status, "The 3D view could not start: the host at 192.168.1.5:47700 did not answer in 900 s; details in /logs/racer.log");
    assert!(s.start_file.is_none());
    drop(s);

    let app2 = {
        let world = World::default();
        let d = Drive::load(Store::default(), &world);
        let base: BTreeMap<String, String> = [("SGW_ROOT", tmp.join("root")), ("RACER_DATA", tmp.join("data")), ("SGW_RACER_BIN", std::path::PathBuf::from("/bin/sh")), ("HOME", tmp.clone())]
            .into_iter().map(|(k, v)| (k.to_string(), v.to_string_lossy().into_owned())).collect();
        App::new(d, world, base, tmp.clone(), None, Box::new(|spec| Command::new("sh").args(["-c", "exit 101"]).env_clear().envs(&spec.env).spawn().map(Some).map_err(|e| e.to_string())))
    };
    app2.win.global::<DriveState>().invoke_start();
    let t = std::time::Instant::now();
    while t.elapsed().as_secs() < 10 && !app2.state.borrow_mut().poll_game() { std::thread::sleep(std::time::Duration::from_millis(50)); }
    let st = app2.state.borrow().status.clone();
    assert!(st.starts_with("The 3D view could not start: the game ended before its window opened (exit code 101); details in ") && st.ends_with("racer.log"), "{st}");
    let _ = std::fs::remove_dir_all(&tmp);
}
