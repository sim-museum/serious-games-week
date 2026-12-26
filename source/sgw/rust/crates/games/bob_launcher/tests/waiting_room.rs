// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use bob_launcher::app::{host_beacon, pad_events, poll_game, refresh, start_game, App, GameCfg, LauncherWindow};
use bob_launcher::model::{Cmd, State};
use bob_launcher::{room, shot};
use iq_sgwplay::seats::Plan;
use slint::{ComponentHandle, Model};

const W: u32 = 1280;
const H: u32 = 720;

fn state(tag: &str, plan: &Plan) -> State {
    let x = std::env::temp_dir().join(format!("bobl_room_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    let xs = x.to_string_lossy().to_string();
    State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), "BOB_PLAYER_DIR" => Some(format!("{xs}/p")), "BOB_DRIVE_C" => Some(format!("{xs}/c")), _ => None }), false, Some(plan.clone()))
}

fn shot(sw: &slint::platform::software_renderer::MinimalSoftwareWindow, name: &str) {
    let rgb = shot::render(sw, W, H);
    if let Ok(d) = std::env::var("BOB_ROOM_SHOT_DIR") {
        shot::write_png(&rgb, W, H, &format!("{d}/{name}.png")).unwrap();
    }
}

fn rows(win: &LauncherWindow) -> Vec<String> {
    win.get_room_rows().iter().map(|r| format!("{}|{}|{}", r.seat, r.who, r.has_colour)).collect()
}

#[test]
fn the_host_waits_in_the_room_and_a_joiner_sees_the_hosts_settings() {
    let sw = shot::install(W, H);
    let bport = std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    unsafe { std::env::set_var("SGW_BEACON_PORT", bport.to_string()) };
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();

    let plan = Plan::from_json(&format!(r#"{{"game":"bob","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","name":"Ann","colour":"orange"}},{{"index":1,"kind":"net","name":""}}],"address":"","port":{port},"password":"","name":"Ann","extra":[]}}"#)).unwrap();
    let mut a = App::new(state("host", &plan));
    a.cfg.plan = Some(plan);
    assert_eq!(a.st.mp_game(), bob::MpGame::Quick(bob::MP_QUICK_DEFAULT));
    a.st.store.conf.mp_game = "quick:28".into();
    host_beacon(&mut a);
    assert!(a.beacon.is_some(), "the launcher announces the game from the start");
    room::tick(&mut a);
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(W, H));
    win.show().unwrap();
    refresh(&win, &mut a);
    assert!(win.get_room_open(), "a hosting launcher opens on the waiting room");
    assert_eq!(win.get_room_title(), "Combat Flight Sim 1940: waiting room (host)");
    let r = rows(&win);
    assert_eq!(r.len(), 11, "{r:?}");
    assert_eq!(r[0], "RAF 1|Ann (you, the host)|true");
    assert!(r[1].starts_with("RAF 2|free") && r[8].starts_with("Luftwaffe 1|free"), "{r:?}");
    assert!(win.get_room_head().ends_with("Others join at:"), "{}", win.get_room_head());
    assert!(win.get_room_addresses().contains(&format!(":{port}")), "{}", win.get_room_addresses());
    let kind = a.st.mp_settings()[1].clone();
    assert!(kind.contains(", flown together: ") && win.get_room_settings().is_empty(), "{kind}");
    let st = win.get_room_status().to_string();
    assert!(st.starts_with("Listed in the lobbies on this local network") && st.ends_with("1 of 11 seats taken."), "{st}");
    assert!(win.get_room_can_start() && win.get_room_start_text() == "Start Game (Enter)" && win.get_room_leave_text() == "Back (Esc)", "PO 12-17: a keyboard host's buttons name the keys only");
    assert!(!win.get_room_settings().contains("LAN") && !win.get_room_status().contains("LAN") && !win.get_room_head().contains("LAN"));
    shot(&sw, "bob_room_host");
    assert!(win.get_room_pick(), "the host picks a seat too");
    room::seat_clicked(&mut a, 8);
    room::tick(&mut a);
    refresh(&win, &mut a);
    assert_eq!(a.st.mp_side(), 1);
    let r = rows(&win);
    assert!(r[0].starts_with("RAF 1|free") && r[8] == "Luftwaffe 1|Ann (you, the host)|true", "{r:?}");
    room::seat_clicked(&mut a, 0);
    room::tick(&mut a);
    refresh(&win, &mut a);
    assert_eq!((a.st.mp_side(), rows(&win)[0].as_str()), (0, "RAF 1|Ann (you, the host)|true"));
    let hx = std::env::temp_dir().join(format!("bobl_room_host_{}", std::process::id()));
    let script = hx.join("game.sh");
    std::fs::write(&script, format!("#!/bin/sh\nenv > '{}'\n", hx.join("env.txt").display())).unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    a.cfg.launcher = Some(script);
    room::press(&mut a, "a");
    assert!(a.game.is_some() && a.room.is_none(), "Start Game starts the game");
    host_beacon(&mut a);
    assert!(a.beacon.is_none(), "withdrawn while the game runs");
    let t = Instant::now();
    while a.game.is_some() && t.elapsed() < Duration::from_secs(10) {
        poll_game(&win, &mut a);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(a.game.is_none());
    let env = std::fs::read_to_string(hx.join("env.txt")).expect("the game ran");
    assert!(env.lines().any(|l| l == "BOB_MP_ROLE=host"), "with the lobby's plan");
    host_beacon(&mut a);
    room::tick(&mut a);
    assert!(a.beacon.is_some() && a.room.is_some(), "the room opens again for the next game");
    drop(win);

    let join = Plan::from_json(&format!(r#"{{"game":"bob","mode":"join","seats":[{{"index":0,"kind":"here","device":"keyboard","name":"Bob","colour":"sky"}}],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bob","extra":[]}}"#)).unwrap();
    let mut j = App::new(state("join", &join));
    let x = std::env::temp_dir().join(format!("bobl_room_join_{}", std::process::id()));
    let script = x.join("never.sh");
    std::fs::write(&script, "#!/bin/sh\nexit 1\n").unwrap();
    j.cfg = GameCfg { launcher: Some(script), plan: Some(join), join_wait: Duration::from_millis(300), join_patience: Duration::from_secs(60), ..GameCfg::default() };
    host_beacon(&mut j);
    assert!(j.beacon.is_none(), "a joiner announces nothing");
    let l = j.st.mp_launch();
    start_game(&mut j, l);
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(W, H));
    win.show().unwrap();
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(5) && !j.room.as_ref().is_some_and(|r| r.connected && r.me.is_some() && !r.settings.iter().any(|l| l.contains("shown once"))) {
        host_beacon(&mut a);
        room::tick(&mut a);
        room::tick(&mut j);
        std::thread::sleep(Duration::from_millis(50));
    }
    refresh(&win, &mut j);
    assert!(win.get_room_open(), "the joiner waits in the room");
    assert_eq!(win.get_room_title().to_string(), format!("Combat Flight Sim 1940: joining 127.0.0.1:{port}"));
    let r = rows(&win);
    assert_eq!((r[0].as_str(), r[1].as_str(), r.len()), ("RAF 1|Ann (host)|false", "RAF 2|Bob (you)|true", 11), "{r:?}");
    let set = win.get_room_settings().to_string();
    assert!(set.starts_with("Set by the host:\nDifficulty: my aircraft can be hit") && !set.contains("Game: Host a game"), "the host's settings: {set}");
    assert_eq!(win.get_room_status().to_string(), format!("Your seat: RAF 2. Waiting for the host to start. {}", room::SEAT_LIST));
    assert!(win.get_room_pick(), "a joiner clicks a free seat");
    room::seat_clicked(&mut j, 8);
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(5) && !(j.room.as_ref().is_some_and(|r| r.me == Some(8)) && a.room.as_ref().is_some_and(|r| r.who[8].as_ref().is_some_and(|m| m.name == "Bob"))) {
        room::tick(&mut a);
        room::tick(&mut j);
        std::thread::sleep(Duration::from_millis(30));
    }
    refresh(&win, &mut j);
    assert!(rows(&win)[8].starts_with("Luftwaffe 1|Bob (you)"), "{:?}", rows(&win));
    assert!(a.room.as_ref().unwrap().who[1].is_none(), "RAF 2 is free again");
    assert_eq!(*j.cfg.room_side.lock().unwrap(), Some(1));
    room::seat_clicked(&mut j, 0);
    assert!(j.room_guest_net.as_ref().unwrap().want == Some(8), "a held seat is not asked for");
    assert!(win.get_room_start_text().is_empty() && win.get_room_leave_text() == "Leave (Esc)", "a joiner has no Start");
    shot(&sw, "bob_room_guest");
    room::press(&mut j, "b");
    assert!(matches!(j.st.cmd, Some(Cmd::Quit)), "{:?}", j.st.cmd);
    let t = Instant::now();
    while j.game.is_some() && t.elapsed() < Duration::from_secs(10) {
        poll_game(&win, &mut j);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(j.game.is_none() && j.room.is_none(), "the wait stopped");
    assert_eq!(j.st.note, room::LEFT);
    refresh(&win, &mut j);
    assert!(!win.get_room_open());
    room::press(&mut a, "b");
    assert!(a.room.is_none() && a.room_shut && matches!(a.st.cmd, Some(Cmd::Quit)), "{:?}", a.st.cmd);
    a.beacon = None;
}

#[test]
fn a_refused_password_is_asked_again_in_the_joiners_room() {
    let _sw = shot::install(W, H);
    let x = std::env::temp_dir().join(format!("bobl_pwengine_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    let script = x.join("engine.sh");
    let ran = x.join("ran.txt");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\nif [ \"$BOB_NET_PASSWORD\" = fish ]; then echo joined > '{}'; exit 0; fi\necho '[dplay] {}' >&2\nexec sleep 30\n",
            ran.display(),
            iq_sgwplay::joinauth::WRONG
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    let join = Plan::from_json(r#"{"game":"bob","mode":"join","seats":[{"index":0,"kind":"here","device":"keyboard","name":"Bob","colour":"sky"}],"address":"127.0.0.1:47624","port":0,"password":"shark","name":"Bob","extra":[]}"#).unwrap();
    let mut j = App::new(state("pw", &join));
    j.cfg = GameCfg { launcher: Some(script), plan: Some(join), join_wait: Duration::ZERO, ..GameCfg::default() };
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(W, H));
    let l = j.st.mp_launch();
    let t0 = Instant::now();
    start_game(&mut j, l);
    while j.game.is_some() && t0.elapsed() < Duration::from_secs(20) {
        poll_game(&win, &mut j);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(j.game.is_none() && t0.elapsed() < Duration::from_secs(20), "the refused engine is ended at once");
    room::tick(&mut j);
    refresh(&win, &mut j);
    assert!(win.get_room_open() && win.get_room_ask_password(), "the room asks for the password: {:?} {:?} {}", j.room_password, j.room.as_ref().map(|r| r.view()), j.st.note);
    assert_eq!(win.get_room_password_why().as_str(), iq_sgwplay::joinauth::WRONG);
    room::password_retry(&mut j, "fish");
    let t = Instant::now();
    while j.game.is_some() && t.elapsed() < Duration::from_secs(10) {
        poll_game(&win, &mut j);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(std::fs::read_to_string(&ran).unwrap_or_default().trim(), "joined", "Try again joins with the password typed");
    assert!(j.room_password.is_none());
}
