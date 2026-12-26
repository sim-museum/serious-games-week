// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, DriveState};
use slint::ComponentHandle;

fn write_ppm(path: &str, rgb: &[u8]) {
    let mut v = "P6\n1100 760\n255\n".to_string().into_bytes();
    v.extend_from_slice(rgb);
    std::fs::write(path, v).unwrap();
}

#[test]
fn a_joiners_drive_tab_shows_the_hosts_race_greyed_and_who_hosts_it() {
    unsafe { iq_common::test_support::scratch_home_once("racer_netrace_window") };
    unsafe { std::env::set_var("SIM_RACING_DIR", std::env::temp_dir().join(format!("racer_netwin_{}", std::process::id()))) };
    let win = shot::install(1100, 760);
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut host = racer_net::NetLink::open(port, None, &racer_net::Config::default()).unwrap();
    host.settings = "--track monza\n--set 67\n--laps 3\n--ai 6\n--mode race\n--ai-pct 80\n--inc-limit 12\n--inc-max 35\n--field-car Lotus\n--host-name Ann\n--humans 2\n".into();
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.laps = 1; d.ai = 2;
    d.apply_plan(&format!(r#"{{"game":"racer","mode":"join","name":"Bob","colour":"sky","address":"127.0.0.1:{port}","seats":[{{"index":0,"kind":"here","name":"Bob"}}]}}"#));
    let spawn: racer_launcher::ui::Spawn = Box::new(|_| Ok(None));
    let app = App::new(d, w, BTreeMap::new(), std::env::temp_dir(), None, spawn);
    app.win.show().unwrap();
    let g = app.win.global::<DriveState>();
    assert!(g.get_host_set() && g.get_locked());
    let before = g.get_net_info().to_string();
    assert!(before.starts_with("Network race hosted at 127.0.0.1."), "{before}");
    let t = std::time::Instant::now();
    while t.elapsed().as_secs_f64() < 4.0 && g.get_laps() != 3 {
        host.poll(16);
        shot::render(&win, 1100, 760);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let rgb = shot::render(&win, 1100, 760);
    if let Ok(dir) = std::env::var("RACER_SHOT_DIR") { write_ppm(&format!("{dir}/join_drive.ppm"), &rgb); }
    let info = g.get_net_info().to_string();
    assert_eq!((g.get_laps(), g.get_ai(), g.get_track(), g.get_ai_pct()), (3, 6, 4, 80), "{info}");
    assert!(info.starts_with("Network race hosted by Ann: 2 human drivers (you and Ann) + 6 computer cars."), "{info}");
    assert!(!info.contains("LAN"));
    assert!(host.settings_sent >= 1);
}
