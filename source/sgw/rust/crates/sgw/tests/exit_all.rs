// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(target_os = "linux")]
use std::cell::RefCell;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;
use std::time::{Duration, Instant};

use iq_common::procs::Registry;
use iq_sgwplay::pads::SharedPads;
use sgw::week::{Child, ExitReport, LaunchCmd, ProcessSpawner, Spawner, Started, Week, build_menu_with};
use slint::{ComponentHandle, Model};

#[derive(Clone)]
struct StandIn(Rc<RefCell<String>>);

impl Spawner for StandIn {
    fn spawn(&self, _cmd: &LaunchCmd) -> io::Result<Box<dyn Child>> {
        let script = self.0.borrow().clone();
        ProcessSpawner.spawn(&LaunchCmd { program: "sh".into(), args: vec!["-c".into(), script], env: vec![] })
    }
}

fn scratch(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sgw_exit_all_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn members(pgid: u32) -> usize {
    std::fs::read_dir("/proc")
        .unwrap()
        .flatten()
        .filter_map(|e| e.file_name().to_str().and_then(|n| n.parse::<u32>().ok()))
        .filter(|&p| {
            std::fs::read_to_string(format!("/proc/{p}/stat")).ok().is_some_and(|s| {
                let f: Vec<&str> = s[s.rfind(')').unwrap() + 1..].split_whitespace().collect();
                f[0] != "Z" && f[2].parse::<u32>().ok() == Some(pgid)
            })
        })
        .count()
}

fn wait_until(mut f: impl FnMut() -> bool, secs: u64) -> bool {
    let end = Instant::now() + Duration::from_secs(secs);
    while Instant::now() < end {
        if f() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    f()
}

fn ended(c: &mut std::process::Child) -> bool {
    !matches!(c.try_wait(), Ok(None))
}

const MON: usize = 0;
const FRI: usize = 4;

#[test]
fn exit_all_ends_games_and_registered_only() {
    let dir = scratch("week");
    let reg = Registry::at(dir.join("running"));
    let script = Rc::new(RefCell::new("sleep 300 & sleep 300 & wait".to_string()));
    let mut w = Week::new(Box::new(StandIn(script.clone())), PathBuf::from("/opt/fake/sgw"), None).with_registry(reg.clone());
    assert_eq!(w.start(MON), Started::Yes);
    assert_eq!(w.start(FRI), Started::Yes);
    let games: Vec<u32> = reg.live().iter().filter(|e| e.what.starts_with("game:")).map(|e| e.pid).collect();
    assert_eq!(games.len(), 2, "both games are in the registry: {:?}", reg.live());
    assert!(wait_until(|| games.iter().all(|&g| members(g) == 3), 5), "each stand-in game runs with its two children");
    let mut replaylab = Command::new("sleep").arg("300").process_group(0).spawn().unwrap();
    let e = reg.register(replaylab.id(), "replaylab").unwrap();
    assert!(e.group, "it leads its own group: the whole group is signalled");
    let mut bystander = Command::new("sleep").arg("300").spawn().unwrap();
    assert!(w.running(MON) && w.running(FRI) && w.any_running());

    let t0 = Instant::now();
    let r = w.exit_all_wait();
    assert_eq!(r, ExitReport { asked: 3, left: 0 });
    assert_eq!(r.line(), "All games are closed.");
    assert!(t0.elapsed() < Duration::from_secs(3), "SIGTERM was enough: no wait for the grace ({:?})", t0.elapsed());
    assert!(!w.running(MON) && !w.running(FRI) && !w.any_running(), "no tile says a game is running");
    for g in &games {
        assert_eq!(members(*g), 0, "nothing of game {g} is left");
    }
    assert!(wait_until(|| ended(&mut replaylab), 5), "the registered Replay Lab stand-in ended");
    assert!(!ended(&mut bystander), "the process the menu did not start lives on");
    assert!(reg.live().is_empty(), "the registry is empty again");
    assert_eq!(w.exit_all_wait().line(), "No game is running.");
    let _ = bystander.kill();
    let _ = bystander.wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_game_that_ignores_the_request_is_ended_after_the_grace() {
    let dir = scratch("stubborn");
    let reg = Registry::at(dir.join("running"));
    let script = Rc::new(RefCell::new("trap '' TERM; (trap '' TERM; exec sleep 300) & while :; do sleep 1; done".to_string()));
    let mut w = Week::new(Box::new(StandIn(script)), PathBuf::from("/opt/fake/sgw"), None).with_registry(reg.clone());
    assert_eq!(w.start(FRI), Started::Yes);
    let pid = reg.live()[0].pid;
    assert!(wait_until(|| members(pid) >= 2, 5));
    let t0 = Instant::now();
    let r = w.exit_all_wait();
    assert_eq!(r, ExitReport { asked: 1, left: 0 });
    assert!(t0.elapsed() >= iq_common::procs::GRACE, "the kill came after the grace");
    assert_eq!(members(pid), 0);
    assert!(!w.running(FRI));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_game_left_from_an_earlier_menu_is_ended_too() {
    let dir = scratch("earlier");
    let reg = Registry::at(dir.join("running"));
    let mut old = Command::new("sh").args(["-c", "sleep 300 & wait"]).process_group(0).spawn().unwrap();
    reg.register(old.id(), "game:FRI").unwrap();
    assert!(wait_until(|| members(old.id()) == 2, 5));
    let mut w = Week::new(Box::new(StandIn(Rc::new(RefCell::new(String::new())))), PathBuf::from("/opt/fake/sgw"), None).with_registry(reg.clone());
    assert!(!w.any_running());
    assert_eq!(w.exit_all_wait(), ExitReport { asked: 1, left: 0 });
    assert!(wait_until(|| ended(&mut old), 5));
    assert_eq!(members(old.id()), 0, "its child went with it (the group)");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn running_mark_follows_the_real_process() {
    let dir = scratch("mark");
    let reg = Registry::at(dir.join("running"));
    let script = Rc::new(RefCell::new("sleep 0.3".to_string()));
    let mut w = Week::new(Box::new(StandIn(script)), PathBuf::from("/opt/fake/sgw"), None).with_registry(reg.clone());
    assert_eq!(w.start(FRI), Started::Yes);
    assert!(w.running(FRI));
    assert!(wait_until(|| !w.running(FRI), 5), "the tile's mark goes once the program has ended");
    w.forget_ended();
    assert!(reg.live().is_empty(), "its registry entry went with it");
    assert_eq!(w.start(FRI), Started::Yes, "the day starts again");
    let _ = w.exit_all_wait();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_calendar_button_closes_the_games_and_clears_the_marks() {
    i_slint_backend_testing::init_no_event_loop();
    let dir = scratch("button");
    let reg = Registry::at(dir.join("running"));
    let script = Rc::new(RefCell::new("sleep 300 & wait".to_string()));
    let mut w = Week::new(Box::new(StandIn(script)), PathBuf::from("/opt/fake/sgw"), None).with_registry(reg.clone());
    assert_eq!(w.start(MON), Started::Yes);
    assert_eq!(w.start(FRI), Started::Yes);
    let (menu, _t, ctl) = build_menu_with(w, Box::new(SharedPads::new()), false);
    let running = |m: &sgw::week::Menu| m.get_days().iter().filter(|d| d.running).count();
    assert_eq!(running(&menu), 2, "two tiles say Running now");
    menu.invoke_exit_all();
    assert!(
        wait_until(
            || {
                ctl.pump();
                menu.get_status() == "All games are closed."
            },
            10
        ),
        "status: {}",
        menu.get_status()
    );
    assert_eq!(running(&menu), 0, "no tile says a game is running");
    assert!(reg.live().is_empty());
    menu.invoke_exit_all();
    assert_eq!(menu.get_status(), "No game is running.");
    drop(ctl);
    let _ = menu.hide();
    let _ = std::fs::remove_dir_all(&dir);
}
