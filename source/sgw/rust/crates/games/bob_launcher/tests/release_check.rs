// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use bob_launcher::app::{start_game, App, GameCfg};
use bob_launcher::model::State;
use bob_launcher::{room, shot};
use iq_sgwplay::seats::Plan;

fn state(plan: &Plan) -> State {
    let x = std::env::temp_dir().join(format!("bobl_rel_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    let xs = x.to_string_lossy().to_string();
    State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), "BOB_PLAYER_DIR" => Some(format!("{xs}/p")), "BOB_DRIVE_C" => Some(format!("{xs}/c")), _ => None }), false, Some(plan.clone()))
}

fn hear(j: &mut App, bport: u16, port: u16, release: Option<&str>) -> (bool, String) {
    let tx = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let rel = release.map(|r| format!(r#","release":"{r}""#)).unwrap_or_default();
    let msg = format!(r#"{{"game":"bob","name":"Ann","port":{port},"joined":0,"sgw":1{rel}}}"#);
    let t = Instant::now();
    loop {
        tx.send_to(msg.as_bytes(), ("127.0.0.1", bport)).unwrap();
        std::thread::sleep(Duration::from_millis(30));
        room::tick(j);
        let r = j.room.as_ref().expect("the joiner's room");
        if r.connected || !r.note.is_empty() || t.elapsed() > Duration::from_secs(5) {
            return (r.connected, r.note.clone());
        }
    }
}

#[test]
fn a_joiner_compares_the_hosts_release() {
    let _sw = shot::install(1280, 720);
    let bport = std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    unsafe { std::env::set_var("SGW_BEACON_PORT", bport.to_string()) };
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let join = Plan::from_json(&format!(r#"{{"game":"bob","mode":"join","seats":[{{"index":0,"kind":"here","device":"keyboard","name":"Bob","colour":"sky"}}],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bob","extra":[]}}"#)).unwrap();
    let mut j = App::new(state(&join));
    let x = std::env::temp_dir().join(format!("bobl_rel_join_{}", std::process::id()));
    std::fs::create_dir_all(&x).unwrap();
    let script = x.join("never.sh");
    std::fs::write(&script, "#!/bin/sh\nexit 1\n").unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    j.cfg = GameCfg { launcher: Some(script), plan: Some(join), join_wait: Duration::from_millis(300), join_patience: Duration::from_secs(60), ..GameCfg::default() };
    let l = j.st.mp_launch();
    start_game(&mut j, l);
    room::tick(&mut j);
    let (c, note) = hear(&mut j, bport, port, Some("261213-0900"));
    assert!(c && note.is_empty(), "same computer: {note}");
    unsafe { std::env::set_var("SGW_TEST_REMOTE", "1") };
    let mine = iq_common::release::version();
    let (c, note) = hear(&mut j, bport, port, Some(&mine));
    assert!(c && note.is_empty(), "the same release: {note}");
    let (c, note) = hear(&mut j, bport, port, Some("261213-0900"));
    assert!(!c && note.contains("261213-0900") && note.contains("developer build") && note.contains("All players need the same release"), "{note}");
    j.room.as_mut().unwrap().note.clear();
    let (c, note) = hear(&mut j, bport, port, None);
    assert!(!c && note.contains("no release"), "{note}");
    unsafe { std::env::remove_var("SGW_TEST_REMOTE") };
    room::press(&mut j, "b");
}
