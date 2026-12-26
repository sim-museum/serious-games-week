// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use bob_launcher::app::{host_beacon, refresh, start_game, App, GameCfg, LauncherWindow};
use bob_launcher::model::State;
use bob_launcher::{room, shot};
use iq_sgwplay::seats::Plan;
use slint::{ComponentHandle, Model};

const W: u32 = 1280;
const H: u32 = 720;

fn state(tag: &str, plan: &Plan) -> State {
    let x = std::env::temp_dir().join(format!("bobl_task_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    let xs = x.to_string_lossy().to_string();
    let mut st = State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), "BOB_PLAYER_DIR" => Some(format!("{xs}/p")), "BOB_DRIVE_C" => Some(format!("{xs}/c")), _ => None }), false, Some(plan.clone()));
    st.joys.clear();
    st
}

fn shot(sw: &slint::platform::software_renderer::MinimalSoftwareWindow, name: &str) {
    let rgb = shot::render(sw, W, H);
    if let Ok(d) = std::env::var("BOB_ROOM_SHOT_DIR") {
        shot::write_png(&rgb, W, H, &format!("{d}/{name}.png")).unwrap();
    }
}

#[test]
fn the_task_band_follows_the_hosts_choice_in_every_room() {
    let sw = shot::install(W, H);
    let bport = std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    unsafe { std::env::set_var("SGW_BEACON_PORT", bport.to_string()) };
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let plan = Plan::from_json(&format!(r#"{{"game":"bob","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","name":"Ann","colour":"orange"}},{{"index":1,"kind":"net","name":""}}],"address":"","port":{port},"password":"","name":"Ann","extra":[]}}"#)).unwrap();
    let mut a = App::new(state("host", &plan));
    a.cfg.plan = Some(plan);
    host_beacon(&mut a);
    room::tick(&mut a);
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(W, H));
    win.show().unwrap();
    refresh(&win, &mut a);
    let first = win.get_room_task().to_string();
    assert!(first.starts_with("Task: Quick mission: Historic: August 18th"), "{first}");
    let detail = win.get_room_task_detail().to_string();
    assert!(detail.starts_with("RAF Spitfire, Hurricane; Luftwaffe Bf 109, Ju 87.") && detail.contains("many may take the same side"), "{detail}");
    assert!(win.get_room_task_choose(), "the host chooses the task");
    assert_eq!(win.get_room_rows().row_data(0).unwrap().controller, "keyboard");
    shot(&sw, "bob_room_task_host");
    let join = Plan::from_json(&format!(r#"{{"game":"bob","mode":"join","seats":[{{"index":0,"kind":"here","device":"keyboard","name":"Bob","colour":"sky"}}],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bob","extra":[]}}"#)).unwrap();
    let mut j = App::new(state("join", &join));
    let x = std::env::temp_dir().join(format!("bobl_task_joinx_{}", std::process::id()));
    std::fs::create_dir_all(&x).unwrap();
    let script = x.join("never.sh");
    std::fs::write(&script, "#!/bin/sh\nexit 1\n").unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    j.cfg = GameCfg { launcher: Some(script), plan: Some(join), join_wait: Duration::from_millis(300), join_patience: Duration::from_secs(60), ..GameCfg::default() };
    let l = j.st.mp_launch();
    start_game(&mut j, l);
    let jt = |j: &App| j.room.as_ref().map(|r| r.view().task).unwrap_or_default();
    let pump = |a: &mut App, j: &mut App, want: &str| {
        let t = Instant::now();
        while t.elapsed() < Duration::from_secs(8) && jt(j) != want {
            host_beacon(a);
            room::tick(a);
            room::tick(j);
            std::thread::sleep(Duration::from_millis(50));
        }
    };
    pump(&mut a, &mut j, &first);
    assert_eq!(jt(&j), first, "the joiner's band says the host's task");
    assert!(!j.room.as_ref().unwrap().view().task_choose);
    let seats_before = a.room.as_ref().unwrap().seats.clone();
    room::step_task(&mut a, 1);
    room::tick(&mut a);
    refresh(&win, &mut a);
    let next = win.get_room_task().to_string();
    assert_ne!(next, first);
    pump(&mut a, &mut j, &next);
    assert_eq!(jt(&j), next, "the joiner hears the new task");
    let err = j.room.as_ref().unwrap().view().error;
    assert!(err.starts_with("The host chose another task"), "{err}");
    eprintln!("{first} -> {next}; seats {seats_before:?} -> {:?}", a.room.as_ref().unwrap().seats);
    refresh(&win, &mut a);
    assert_eq!(win.get_room_rows().row_data(0).unwrap().who, "Ann (you, the host)", "the host keeps its seat in the new seat list");
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(8) && !a.room.as_ref().unwrap().who.iter().any(|m| m.as_ref().is_some_and(|m| m.name == "Bob")) {
        host_beacon(&mut a);
        room::tick(&mut a);
        room::tick(&mut j);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(a.room.as_ref().unwrap().who.iter().any(|m| m.as_ref().is_some_and(|m| m.name == "Bob")), "the joiner has a seat of the new mission");
    refresh(&win, &mut a);
    shot(&sw, "bob_room_task_host_next");
    room::display(&mut a, "open", 0, 0);
    refresh(&win, &mut a);
    assert!(win.get_room_display_open());
    let labels: Vec<String> = win.get_room_display_rows().iter().map(|l| l.label.to_string()).collect();
    assert_eq!(labels, ["Screen", "Window size"]);
    if a.room.as_ref().unwrap().display.as_ref().unwrap().display.full {
        room::display(&mut a, "step", 0, 1);
    }
    while a.room.as_ref().unwrap().display.as_ref().unwrap().display.size != Some((1600, 900)) {
        room::display(&mut a, "step", 1, 1);
    }
    refresh(&win, &mut a);
    shot(&sw, "bob_room_display");
    room::display(&mut a, "done", 0, 0);
    assert_eq!((a.st.store.prefs.get("gfx_fullscreen"), a.st.store.prefs.get("gfx_resolution")), ("0", "1600x900"));
    room::press(&mut j, "b");
    a.beacon = None;
}
