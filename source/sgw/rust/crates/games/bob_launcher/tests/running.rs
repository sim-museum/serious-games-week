// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use bob_launcher::app::{pad_events, poll_game, refresh, App, GameCfg, LauncherWindow};
use bob_launcher::model::{Cmd, Screen, State};
use slint::{ComponentHandle, Model};

fn scratch(tag: &str) -> PathBuf {
    let x = std::env::temp_dir().join(format!("bobl_run_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    x
}

fn app(x: &Path, game: &str) -> App {
    let xs = x.to_string_lossy().to_string();
    let st = State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), "BOB_PLAYER_DIR" => Some(format!("{xs}/p")), "BOB_DRIVE_C" => Some(format!("{xs}/c")), _ => None }), false, None);
    let script = x.join("game.sh");
    std::fs::write(&script, format!("#!/bin/sh\nenv > '{}'\n{game}\n", x.join("env.txt").display())).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut a = App::new(st);
    a.cfg = GameCfg { launcher: Some(script), ..GameCfg::default() };
    a
}

#[test]
fn the_window_hides_while_the_game_runs_and_ends_with_its_code() {
    i_slint_backend_testing::init_no_event_loop();
    let x = scratch("end");
    let mut a = app(&x, "sleep 2\nexit 0");
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(1200, 800));
    win.show().unwrap();
    a.st.set_screen(Screen::Campaign);
    refresh(&win, &mut a);
    a.st.use_point("row:c_raf");
    a.st.use_point("row:c_period:0");
    let Some(Cmd::Start(l)) = a.st.cmd.clone() else { panic!("the campaign's period starts the game") };
    let t0 = Instant::now();
    pad_events(&win, &mut a, vec![]);
    assert!(a.game.is_some(), "the game runs on its own thread");
    assert_eq!(a.st.screen, Screen::Running);
    assert!(!win.window().is_visible(), "no launcher window while the game runs");
    let mut polls = 0;
    while !poll_game(&win, &mut a) {
        polls += 1;
        assert!(t0.elapsed() < Duration::from_secs(15), "the game's end is seen");
        std::thread::sleep(Duration::from_millis(40));
    }
    assert!(polls > 10, "the window kept running ({polls} polls) while the game ran");
    assert!(t0.elapsed() >= Duration::from_secs(2));
    assert_eq!(a.exit, Some(0), "the game's code is the launcher's");
    let env = std::fs::read_to_string(x.join("env.txt")).unwrap();
    for (k, v) in &l.env {
        assert!(env.lines().any(|line| line == format!("{k}={v}")), "{k}={v} reaches the game");
    }
    let _ = std::fs::remove_dir_all(&x);
}

#[test]
fn pads_are_the_games_and_the_launcher_comes_back_with_the_end() {
    i_slint_backend_testing::init_no_event_loop();
    let x = scratch("stop");
    let mut a = app(&x, "exec sleep 30");
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(1200, 800));
    refresh(&win, &mut a);
    a.st.use_point("btn:start");
    pad_events(&win, &mut a, vec![]);
    assert_eq!(a.st.screen, Screen::Running);
    let t0 = Instant::now();
    while a.game.as_ref().unwrap().watch.pids().is_empty() {
        assert!(t0.elapsed() < Duration::from_secs(5), "the game started");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!win.window().is_visible(), "no launcher window while the game runs");
    a.st.note.clear();
    pad_events(&win, &mut a, vec![iq_pad::dev::PadEvent { pad: String::new(), name: "a".into(), repeat: false }]);
    assert_eq!(a.st.running.as_ref().map(|r| r.stopping), Some(false), "the pad's A did not stop the game");
    if a.st.stop_asked() {
        a.game.as_ref().unwrap().watch.stop();
    }
    while !poll_game(&win, &mut a) && a.game.is_some() {
        assert!(t0.elapsed() < Duration::from_secs(10), "Stop ended it, not its own 30 s");
        std::thread::sleep(Duration::from_millis(40));
    }
    assert_eq!(a.exit, None, "a stopped game comes back here");
    assert_eq!((a.st.screen, a.st.note.as_str()), (Screen::Quick, "The game was stopped."));
    assert_eq!(win.get_tabs().row_count(), 5);
    assert_eq!(win.get_info().as_str(), "The game was stopped.");
    assert!(win.window().is_visible(), "the launcher is back");
    let mut b = app(&x, "exit 7");
    refresh(&win, &mut b);
    b.st.use_point("btn:start");
    pad_events(&win, &mut b, vec![]);
    let t1 = Instant::now();
    while !poll_game(&win, &mut b) && b.game.is_some() {
        assert!(t1.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(40));
    }
    assert_eq!(b.exit, None, "a failure comes back here");
    assert_eq!(win.get_info().as_str(), "The game stopped with an error (exit code 7).");
    assert!(win.window().is_visible());
    let _ = std::fs::remove_dir_all(&x);
}
