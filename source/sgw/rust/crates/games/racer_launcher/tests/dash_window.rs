// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, DashState};
use racer_telem::stream as wire;
use slint::{ComponentHandle, Model};

#[test]
fn the_telemetry_page_shows_the_stream() {
    let tmp = std::env::temp_dir().join(format!("racer_dash_ui_{}", std::process::id()));
    unsafe {
        std::env::set_var("HOME", &tmp); std::env::set_var("XDG_CONFIG_HOME", &tmp);
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
    }
    let win = shot::install(1100, 760);
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.telemetry = true;
    assert!(!d.rust_unsupported(&w).iter().any(|x| x.contains("Telemetry")), "the Rust racer streams telemetry");
    let app = App::new(d, w, BTreeMap::new(), std::env::temp_dir(), None, Box::new(|_| Ok(None)));
    app.win.show().unwrap();
    app.win.set_page("dash".into());
    let draw = || { let mut rgb = vec![]; for _ in 0..6 { rgb = shot::render(&win, 1100, 760); std::thread::sleep(std::time::Duration::from_millis(60)); } rgb };
    draw();
    let port = app.state.borrow().dash.dash.as_ref().expect("listening once the page is open").port;
    let tx = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    tx.send_to(&wire::schema_packet("monza", "lotus", "x.setup"), ("127.0.0.1", port)).unwrap();
    let names = wire::names();
    for k in 0..200 {
        let mut v = vec![f32::NAN; names.len()];
        let mut put = |n: &str, x: f32| v[names.iter().position(|a| a == n).unwrap()] = x;
        put("t", k as f32 / 25.0); put("speed", 20.0 + k as f32 * 0.2); put("rpm", 5000.0 + 10.0 * k as f32); put("gear", 3.0);
        put("throttle", if k % 50 < 30 { 1.0 } else { 0.0 }); put("brake", if k % 50 >= 40 { 0.8 } else { 0.0 }); put("ay", 9.81 * (k as f32 / 20.0).sin());
        put("laptime", 12.5 + k as f32 / 25.0); put("laps", 1.0);
        tx.send_to(&wire::data_packet(&v), ("127.0.0.1", port)).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(2));
        if k % 10 == 9 { slint::platform::update_timers_and_animations(); }
    }
    std::thread::sleep(std::time::Duration::from_millis(100));
    let rgb = draw();
    let s = app.win.global::<DashState>();
    assert!(s.get_status().contains("monza") && s.get_status().contains("200 samples"), "{}", s.get_status());
    {
        let st = app.state.borrow();
        let m = &st.dash.dash.as_ref().unwrap().model;
        assert_eq!(m.g("gear"), 3.0);
        assert!((m.g("speed") * 3.6 - 215.28).abs() < 0.5, "speed 59.8 m/s = 215 km/h: {}", m.g("speed"));
        assert_eq!(m.n, 200);
    }
    let texts: Vec<String> = { use slint::Model; let l = s.get_scene().labels; (0..l.row_count()).map(|i| l.row_data(i).unwrap().t.to_string()).collect() };
    for want in ["Dash Display", "Temperatures and Pressures", "Sector / Split", "Differential and Brake", "Alarm"] {
        assert!(texts.iter().any(|t| t == want), "panel {want} drawn: {texts:?}");
    }
    assert!(s.get_scene().boxes.row_count() > 40 && s.get_scene().paths.row_count() >= 5, "the panels and the digits");
    let (colours, share) = shot::busyness(&rgb);
    assert!(colours > 12 && share > 0.02, "{colours} {share}");
    if let Ok(dir) = std::env::var("RACER_SHOT_DIR") {
        let mut v = b"P6\n1100 760\n255\n".to_vec();
        v.extend_from_slice(&rgb);
        std::fs::write(format!("{dir}/telemetry_dash.ppm"), v).unwrap();
    }
    let w2 = World::default();
    let mut d2 = Drive::load(Store::default(), &w2);
    d2.telemetry = true;
    assert!(d2.rust_unsupported(&w2).iter().all(|x| !x.contains("Telemetry")));
}
