// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::App;
use slint::{ComponentHandle, Model};

const W: u32 = 1280;
const H: u32 = 800;

fn base() -> BTreeMap<String, String> {
    let d = std::env::temp_dir().join(format!("racer_addhere_game_{}", std::process::id()));
    [("SGW_ROOT", "/nonexistent-sgw-root".to_string()), ("SGW_RACER_BIN", "/bin/true".into()), ("RACER_GAME_DIR", d.display().to_string()), ("HOME", d.display().to_string())]
        .into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

fn pump(win: &slint::platform::software_renderer::MinimalSoftwareWindow, secs: f64, until: &mut dyn FnMut() -> bool) -> bool {
    let t = Instant::now();
    while t.elapsed().as_secs_f64() < secs {
        slint::platform::update_timers_and_animations();
        shot::render(win, W, H);
        if until() { return true; }
        std::thread::sleep(Duration::from_millis(40));
    }
    false
}

fn save(win: &slint::platform::software_renderer::MinimalSoftwareWindow, name: &str) {
    let Ok(dir) = std::env::var("HOSTJOIN_SHOTS") else { return };
    let rgb = shot::render(win, W, H);
    let f = std::fs::File::create(std::path::Path::new(&dir).join(name)).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), W, H);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&rgb).unwrap();
}

fn whos(app: &App) -> Vec<String> { app.win.get_room_rows().iter().map(|s| s.who.to_string()).collect() }

#[test]
fn the_host_adds_a_driver_on_this_pc_in_the_room() {
    unsafe { iq_common::test_support::scratch_home_once("racer_room_add_here") };
    let d = std::env::temp_dir().join(format!("racer_addhere_{}", std::process::id()));
    unsafe {
        std::env::set_var("SIM_RACING_DIR", d.join("files"));
        std::env::set_var("SGW_SCREENS", "2");
        let bport = std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
        std::env::set_var("SGW_BEACON_PORT", bport.to_string());
    }
    let win = shot::install(W, H);
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.apply_plan(&format!(r#"{{"game":"racer","mode":"host","name":"Ann","colour":"orange","port":{port},"seats":[{{"index":0,"kind":"here","device":"keyboard","name":"Ann","colour":"orange"}},{{"index":1,"kind":"net","name":""}},{{"index":2,"kind":"net","name":""}}]}}"#));
    let app = App::new(d, w, base(), std::env::temp_dir(), None, Box::new(|_| Ok(None)));
    app.win.show().unwrap();
    assert!(pump(&win, 3.0, &mut || whos(&app).len() == 3), "three grid slots: {:?}", whos(&app));
    assert_eq!(app.win.get_room_add_text().as_str(), iq_lobby::addhere::LINK, "the quiet link");
    assert!(!app.win.get_room_add_open());
    save(&win, "room_racing_host_link.png");
    app.state.borrow().pad.pads.plug("pad-bo", "Gamepad");
    app.win.invoke_room_add_toggle();
    assert!(pump(&win, 1.0, &mut || app.win.get_room_add_open()));
    assert_eq!(app.win.get_room_add_device().as_str(), "Gamepad");
    assert!(app.win.get_room_add_screen().starts_with("Monitor 2"), "{}", app.win.get_room_add_screen());
    app.win.invoke_room_add_name_edited("Bo".into());
    save(&win, "room_racing_host_add_open.png");
    app.win.invoke_room_add_confirm();
    assert!(pump(&win, 5.0, &mut || whos(&app).iter().any(|w| w.starts_with("Bo"))), "Bo in the one list: {:?}", whos(&app));
    save(&win, "room_racing_host_added.png");
    assert!(app.win.get_room_can_start(), "two drivers here: Start Game without a joiner");
    let st = app.state.borrow();
    let plan = iq_sgwplay::seats::Plan::from_json(&st.drive.plan.as_ref().unwrap().raw).unwrap();
    let here: Vec<(&str, &str, i64)> = plan.here().iter().map(|s| (s.name.as_str(), s.device.as_str(), s.screen)).collect();
    assert_eq!(here, [("Ann", "keyboard", 0), ("Bo", "pad-bo", 1)], "Bo drives here, on monitor 2");
    assert_eq!(plan.seats.iter().filter(|s| s.kind == "net").count(), 1, "one place still open for the network");
    assert!(!plan.seats[1].colour.is_empty() && plan.seats[1].colour != "orange", "Bo has a colour of his own");
    assert_eq!(st.drive.plan.as_ref().unwrap().local.len(), 2, "two windows here when the race starts");
}
