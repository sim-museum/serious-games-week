// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use bob_launcher::app::start_screens_with;
use iq_sgwplay::seats::{Plan, Seat};

fn stub(dir: &Path) {
    std::fs::create_dir_all(dir).unwrap();
    let p = dir.join("bob_screens");
    std::fs::write(&p, "#!/bin/sh\necho \"$@\" > \"$(dirname \"$0\")/args.txt\"\nwhile [ \"$1\" != --sock ]; do shift; done\ntouch \"$2\"\nexec sleep 30\n").unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn serial() -> std::sync::MutexGuard<'static, ()> { SERIAL.lock().unwrap_or_else(|e| e.into_inner()) }

fn pid_alive(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

#[test]
fn the_screens_start_on_a_runtime_socket_and_the_game_is_told_where_and_which_monitor() {
    let _serial = serial();
    let d = std::env::temp_dir().join(format!("bobl_screens_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let bin = d.join("bin");
    stub(&bin);
    let run = d.join("run");
    std::fs::create_dir_all(&run).unwrap();
    let run_s = run.display().to_string();
    let get = move |k: &str| match k { "XDG_RUNTIME_DIR" => Some(run_s.clone()), "SGW_SCREENS" => Some("1".to_string()), _ => None };
    let plan = Plan::new("bob", "local", vec![Seat::with(0, "here", "", 1)]);
    let (s, env) = start_screens_with(&bin.join("bob_launcher"), &get, Some(&plan)).expect("started");
    let sock = run.join(format!("sgw-bob-screens-{}.sock", std::process::id()));
    assert_eq!(s.sock, sock);
    assert!(env.contains(&("BOB_SCREENS_SOCK".to_string(), sock.display().to_string())), "{env:?}");
    assert!(env.contains(&("BOB_SCREENS_SCREEN".to_string(), "1".to_string())), "the seat's monitor goes to the game too");
    let args = std::fs::read_to_string(bin.join("args.txt")).unwrap();
    assert_eq!(args.trim(), format!("--sock {} --once --screen 1", sock.display()), "the screens process command");
    let pid = s.child.id();
    assert!(pid_alive(pid));
    s.stop();
    let run_s2 = run.display().to_string();
    let get2 = move |k: &str| match k { "XDG_RUNTIME_DIR" => Some(run_s2.clone()), "SGW_SCREENS" => Some("2".to_string()), _ => None };
    let (s2, _) = start_screens_with(&bin.join("bob_launcher"), &get2, Some(&plan)).expect("started");
    let args = std::fs::read_to_string(bin.join("args.txt")).unwrap();
    assert_eq!(args.trim(), format!("--sock {} --once --screen 1 --menu-screen 0", sock.display()));
    s2.stop();
    assert!(!sock.exists(), "the socket is removed");
    assert!(!pid_alive(pid), "the screens process is stopped");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn bob_screens_0_and_a_missing_program_leave_the_game_on_its_own_screens() {
    let _serial = serial();
    let d = std::env::temp_dir().join(format!("bobl_screens_off_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    stub(&d.join("bin"));
    assert!(start_screens_with(&d.join("bin/bob_launcher"), &|k| (k == "BOB_SCREENS").then(|| "0".to_string()), None).is_none(), "BOB_SCREENS=0");
    assert!(start_screens_with(&d.join("nowhere/bob_launcher"), &|_| None, None).is_none(), "no program next to the launcher");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn each_pilots_screens_obey_that_pilots_pad() {
    let _serial = serial();
    use bob_launcher::app::pilot_pads;
    let one = Plan::new("bob", "local", vec![Seat::with(0, "here", "gilrs:0", 0)]);
    assert!(pilot_pads(Some(&one)).is_empty());
    let two = Plan::new("bob", "local", vec![Seat::with(0, "here", "gilrs:0", 0), Seat::with(1, "here", "evdev:/dev/input/by-id/stick", 1)]);
    assert_eq!(pilot_pads(Some(&two)), ["gilrs:0", "evdev:/dev/input/by-id/stick"]);
    assert_eq!(bob_screens::launch::pad_args(Some("gilrs:0")), ["--pad", "gilrs:0"]);
    assert!(bob_screens::launch::pad_args(None).is_empty());
    let dir = std::env::temp_dir().join(format!("bob_screens_pad_{}", std::process::id()));
    stub(&dir);
    let rt = dir.join("rt");
    std::fs::create_dir_all(&rt).unwrap();
    let env = |k: &str| match k {
        "XDG_RUNTIME_DIR" => Some(rt.display().to_string()),
        "SGW_SCREENS" => Some("2".into()),
        _ => None,
    };
    let (s, _) = start_screens_with(&dir.join("bob_launcher"), &env, Some(&two)).expect("started");
    let args = std::fs::read_to_string(dir.join("args.txt")).unwrap_or_default();
    s.stop();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(args.contains("--pad gilrs:0"), "{args}");
}
