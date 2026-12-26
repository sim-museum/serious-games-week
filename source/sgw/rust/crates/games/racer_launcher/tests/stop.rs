// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::process::Command;

use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::App;

fn alive(pid: u32) -> bool {
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(s) => !s.rsplit(')').next().unwrap_or("").trim_start().starts_with('Z'),
        Err(_) => false,
    }
}

#[test]
fn stop_ends_the_game_and_an_exit_is_noticed() {
    unsafe { iq_common::test_support::scratch_home_once("racer_stop") };
    unsafe { std::env::set_var("SIM_RACING_DIR", std::env::temp_dir().join(format!("racer_simdir_stop_{}", std::process::id()))) };
    let _win = shot::install(800, 600);
    let w = World::default();
    let d = Drive::load(Store::default(), &w);
    let spawn: racer_launcher::ui::Spawn = Box::new(|_spec| Ok(None));
    let app = App::new(d, w, BTreeMap::from([("RACER_ENGINE".to_string(), "julia".to_string())]), std::env::temp_dir(), None, spawn);

    let child = Command::new("sleep").arg("60").spawn().unwrap();
    let pid = child.id();
    {
        let mut s = app.state.borrow_mut();
        s.child = Some(child);
        s.running = true;
    }
    assert!(alive(pid), "the stand-in game runs");
    app.state.borrow_mut().stop_game();
    assert!(!alive(pid), "Stop ended the game (no process, no zombie)");
    assert!(app.state.borrow().child.is_none());

    let child = Command::new("true").spawn().unwrap();
    let pid = child.id();
    {
        let mut s = app.state.borrow_mut();
        s.child = Some(child);
        s.running = true;
    }
    let mut seen = false;
    for _ in 0..100 {
        if app.state.borrow_mut().poll_game() {
            seen = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(seen, "the exit was noticed");
    assert!(!app.state.borrow().running);
    assert!(!alive(pid), "the exited game was reaped");
}
