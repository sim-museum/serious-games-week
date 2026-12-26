// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, DriveState};
use slint::ComponentHandle;

fn plan(mode: &str, me: &str, extra: &str) -> String {
    format!(r#"{{"game":"racer","mode":"{mode}","name":"{me}","colour":"orange",{extra}"seats":[{{"index":0,"kind":"here","name":"{me}","colour":"orange"}},{{"index":1,"kind":"net","name":""}}]}}"#)
}

#[test]
fn the_host_waits_for_its_joiner_and_the_joiner_sees_the_race_before_it_starts() {
    unsafe { iq_common::test_support::scratch_home_once("racer_netrace_waiting_room") };
    unsafe { std::env::set_var("SIM_RACING_DIR", std::env::temp_dir().join(format!("racer_waitroom_{}", std::process::id()))) };
    let win = shot::install(1100, 760);
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.laps = 7; d.track = 2; d.ai = 4;
    d.apply_plan(&plan("host", "Ann", &format!(r#""port":{port},"#)));
    let spawn: racer_launcher::ui::Spawn = Box::new(|_| Ok(None));
    let app = App::new(d, w.clone(), BTreeMap::new(), std::env::temp_dir(), None, spawn);
    app.win.show().unwrap();
    let g = app.win.global::<DriveState>();
    let pump = |until: &mut dyn FnMut() -> bool| { let t = std::time::Instant::now(); while t.elapsed().as_secs_f64() < 5.0 && !until() { shot::render(&win, 1100, 760); std::thread::sleep(std::time::Duration::from_millis(50)); } };
    pump(&mut || app.state.borrow().host_lobby.is_some());
    assert!(g.get_net_info().to_string().contains("Nobody has joined yet."), "{}", g.get_net_info());
    g.invoke_start();
    let s = g.get_status().to_string();
    assert!(s.starts_with("Not everyone is ready: nobody has joined yet. Press Start again"), "{s}");
    assert!(!app.state.borrow().running);

    let mut jd = Drive::load(Store::default(), &w);
    jd.apply_plan(&format!(r#"{{"game":"racer","mode":"join","name":"Jonas","colour":"sky","address":"127.0.0.1:{port}","seats":[{{"index":0,"kind":"here","name":"Jonas"}}]}}"#));
    let mut probe = racer_net::SettingsProbe::open("127.0.0.1", port, &racer_net::Config::default()).unwrap().with_name("Jonas");
    let mut got = None;
    pump(&mut || { if got.is_none() { if let Some(Ok(t)) = probe.tick() { got = Some(t); } } got.is_some() && g.get_net_info().to_string().contains("Jonas") });
    let text = got.expect("the host's launcher answered");
    jd.apply_host_race(&w, &text);
    assert_eq!((jd.track, jd.laps, jd.ai), (2, 7, 4), "{text}");
    assert!(jd.net_summary(&w).starts_with("Network race hosted by Ann: 2 human drivers"), "{}", jd.net_summary(&w));
    let info = g.get_net_info().to_string();
    assert!(info.contains("Joined, not started yet: Jonas."), "{info}");
    app.state.borrow_mut().drive.track = 4;
    let mut again = None;
    pump(&mut || { if let Some(Ok(t)) = probe.tick() { if t.contains("--track monza") { again = Some(t); } } again.is_some() });
    assert!(again.is_some(), "the joiner sees the host's new track");

    app.state.borrow_mut().start_anyway = None;
    g.invoke_start();
    let s = g.get_status().to_string();
    assert!(s.starts_with("Not everyone is ready: Jonas has not pressed Start yet."), "{s}");
    g.invoke_start();
    let s = g.get_status().to_string();
    assert!(!s.starts_with("Not everyone is ready"), "the second press goes ahead: {s}");
}

#[test]
fn a_joiner_does_not_start_before_it_has_the_hosts_race() {
    unsafe { iq_common::test_support::scratch_home_once("racer_netrace_waiting_room") };
    unsafe { std::env::set_var("SIM_RACING_DIR", std::env::temp_dir().join(format!("racer_waitroom_j_{}", std::process::id()))) };
    let win = shot::install(1100, 760);
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.apply_plan(&format!(r#"{{"game":"racer","mode":"join","name":"Jonas","colour":"sky","address":"127.0.0.1:{port}","seats":[{{"index":0,"kind":"here","name":"Jonas"}}]}}"#));
    let n = std::rc::Rc::new(std::cell::Cell::new(0));
    let n2 = n.clone();
    let spawn: racer_launcher::ui::Spawn = Box::new(move |_| { n2.set(n2.get() + 1); Ok(None) });
    let app = App::new(d, w, BTreeMap::new(), std::env::temp_dir(), None, spawn);
    app.win.show().unwrap();
    shot::render(&win, 1100, 760);
    let g = app.win.global::<DriveState>();
    assert!(g.get_net_info().to_string().contains("Waiting for the host's track and race settings"), "{}", g.get_net_info());
    g.invoke_start();
    assert!(g.get_status().to_string().starts_with("Waiting for the host's race from 127.0.0.1"), "{}", g.get_status());
    assert_eq!(n.get(), 0);
}
