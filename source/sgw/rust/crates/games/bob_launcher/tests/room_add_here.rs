// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use bob_launcher::app::{refresh, App, LauncherWindow};
use bob_launcher::model::State;
use bob_launcher::{room, shot};
use iq_sgwplay::seats::Plan;
use slint::ComponentHandle;

const W: u32 = 1280;
const H: u32 = 800;

fn state(plan: &Plan) -> State {
    let x = std::env::temp_dir().join(format!("bobl_addhere_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    let xs = x.to_string_lossy().to_string();
    State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), "BOB_PLAYER_DIR" => Some(format!("{xs}/p")), "BOB_DRIVE_C" => Some(format!("{xs}/c")), _ => None }), false, Some(plan.clone()))
}

#[test]
fn the_host_adds_a_pilot_on_this_pc_in_the_room() {
    let sw = shot::install(W, H);
    let bport = std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    unsafe {
        std::env::set_var("SGW_BEACON_PORT", bport.to_string());
        std::env::set_var("SGW_SCREENS", "2");
    }
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let plan = Plan::from_json(&format!(r#"{{"game":"bob","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","name":"Ann","colour":"orange"}},{{"index":1,"kind":"net","name":""}},{{"index":2,"kind":"net","name":""}}],"address":"","port":{port},"password":"","name":"Ann","extra":[]}}"#)).unwrap();
    let mut a = App::new(state(&plan));
    a.cfg.plan = Some(plan);
    a.room_add = iq_lobby::AddHere { screens: iq_sgwplay::local::monitor_names(), screen_at: 1, any_time: true, ..Default::default() };
    let pads = iq_pad::dev::SharedPads::new();
    pads.plug("pad-bo", "Gamepad");
    a.source = Box::new(pads.clone());
    room::tick(&mut a);
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(W, H));
    win.show().unwrap();
    refresh(&win, &mut a);
    assert!(win.get_room_open());
    assert_eq!(win.get_room_add_text().as_str(), iq_lobby::addhere::LINK, "the quiet link");
    assert!(!win.get_room_add_open(), "collapsed");
    room::add_toggle(&mut a);
    room::add_name(&mut a, "Bo");
    refresh(&win, &mut a);
    assert!(win.get_room_add_open() && win.get_room_add_device().as_str() == "Gamepad", "{}", win.get_room_add_device());
    let rgb = shot::render(&sw, W, H);
    if let Ok(d) = std::env::var("BOB_ROOM_SHOT_DIR") {
        shot::write_png(&rgb, W, H, &format!("{d}/room_flightsim_host_add_open.png")).unwrap();
    }
    room::add_confirm(&mut a);
    room::tick(&mut a);
    refresh(&win, &mut a);
    let p = a.st.plan.as_ref().unwrap();
    let here: Vec<(&str, &str, i64)> = p.here().iter().map(|s| (s.name.as_str(), s.device.as_str(), s.screen)).collect();
    assert_eq!(here, [("Ann", "keyboard", 0), ("Bo", "pad-bo", 1)]);
    assert_eq!(p.seats.iter().filter(|s| s.kind == "net").count(), 1, "one place still open");
    assert!(room::pilots_here(p).iter().any(|(n, c)| n == "Bo" && c.is_some()), "Bo is one of this computer's pilots, in a colour");
    assert!(win.get_room_open(), "the room is built again");
}
