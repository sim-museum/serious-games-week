// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use bob_launcher::app::{host_beacon, refresh, start_game, App, GameCfg, LauncherWindow};
use bob_launcher::model::State;
use bob_launcher::{aids, room, shot};
use iq_sgwplay::seats::Plan;
use slint::ComponentHandle;

const W: u32 = 1280;
const H: u32 = 720;

fn state(tag: &str, plan: &Plan) -> State {
    let x = std::env::temp_dir().join(format!("bobl_aids_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    let xs = x.to_string_lossy().to_string();
    State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), "BOB_PLAYER_DIR" => Some(format!("{xs}/p")), "BOB_DRIVE_C" => Some(format!("{xs}/c")), _ => None }), false, Some(plan.clone()))
}

fn shot(sw: &slint::platform::software_renderer::MinimalSoftwareWindow, name: &str) {
    let rgb = shot::render(sw, W, H);
    if let Ok(d) = std::env::var("AIDS_SHOT_DIR") {
        shot::write_png(&rgb, W, H, &format!("{d}/{name}.png")).unwrap();
    }
}

fn env_has(env: &[(String, String)], k: &str, v: &str) -> bool {
    env.iter().any(|e| e.0 == k && (v.is_empty() || e.1 == v))
}

#[test]
fn the_host_turns_aids_off_and_the_joiner_and_both_games_have_the_rule() {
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
    assert_eq!(win.get_room_aids_rule(), 1, "aids allowed by default");
    assert!(a.st.mp_settings().iter().any(|l| l == aids::ALLOWED_LINE));
    let l = a.st.mp_launch();
    assert!(env_has(&l.env, "BOB_AIDS_FILE", "") && !env_has(&l.env, "BOB_AIDS_OFF", ""), "{:?}", l.env);
    a.st.aids_off = true;
    room::tick(&mut a);
    refresh(&win, &mut a);
    assert_eq!(win.get_room_aids_rule(), 2);
    assert!(a.st.mp_settings().iter().any(|l| l == aids::RULE_LINE));
    assert!(env_has(&a.st.mp_launch().env, "BOB_AIDS_OFF", "1"));
    shot(&sw, "flight_room_host_aids_off");
    drop(win);

    let join = Plan::from_json(&format!(r#"{{"game":"bob","mode":"join","seats":[{{"index":0,"kind":"here","device":"keyboard","name":"Bob","colour":"sky"}}],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bob","extra":[]}}"#)).unwrap();
    let mut j = App::new(state("join", &join));
    let x = std::env::temp_dir().join(format!("bobl_aids_never_{}", std::process::id()));
    std::fs::create_dir_all(&x).unwrap();
    let script = x.join("never.sh");
    std::fs::write(&script, "#!/bin/sh\nexit 1\n").unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    j.cfg = GameCfg { launcher: Some(script), plan: Some(join), join_wait: Duration::from_millis(300), join_patience: Duration::from_secs(60), ..GameCfg::default() };
    assert!(!j.st.aids_off);
    let l = j.st.mp_launch();
    start_game(&mut j, l);
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(W, H));
    win.show().unwrap();
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(8) && !j.st.aids_off {
        host_beacon(&mut a);
        room::tick(&mut a);
        room::tick(&mut j);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(j.st.aids_off, "the joiner hears the host's rule");
    refresh(&win, &mut j);
    assert_eq!(win.get_room_aids_rule(), 2, "the joiner's box: the host's rule");
    assert!(!win.get_room_settings().contains("Aids:"), "the box says it: {}", win.get_room_settings());
    assert!(env_has(&j.st.mp_launch().env, "BOB_AIDS_OFF", "1"), "the joiner's game too");
    shot(&sw, "flight_room_guest_aids_off");
    let _ = std::fs::remove_dir_all(&x);
}
