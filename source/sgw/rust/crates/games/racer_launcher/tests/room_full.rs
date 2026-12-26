// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::App;
use racer_net::room;
use slint::{ComponentHandle, Model};

const W: u32 = 1280;
const H: u32 = 720;

fn scratch(tag: &str) {
    let d = std::env::temp_dir().join(format!("racer_full_{tag}_{}", std::process::id()));
    unsafe { std::env::set_var("SIM_RACING_DIR", d.join("files")) };
}

fn base() -> BTreeMap<String, String> {
    let d = std::env::temp_dir().join(format!("racer_full_game_{}", std::process::id()));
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

fn whos(app: &App) -> Vec<String> { app.win.get_room_rows().iter().map(|s| s.who.to_string()).collect() }

fn nothing() -> racer_launcher::ui::Spawn { Box::new(|_| Ok(None)) }

#[test]
fn second_guest() {
    unsafe { iq_common::test_support::scratch_home_once("racer_room_full") };
    let Ok(port) = std::env::var("ROOM_FULL_PORT") else { return };
    scratch("guest");
    let win = shot::install(W, H);
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.apply_plan(&format!(r#"{{"game":"racer","mode":"join","name":"Cy","colour":"violet","address":"127.0.0.1:{port}","seats":[{{"index":0,"kind":"here","name":"Cy","colour":"violet"}}]}}"#));
    let app = App::new(d, w, base(), std::env::temp_dir(), None, nothing());
    app.win.show().unwrap();
    let g = &app.win;
    let full = pump(&win, 10.0, &mut || racer_net::is_lobby_full(&g.get_room_error()));
    println!("guest: full {full} error {:?} status {:?}", g.get_room_error().to_string(), g.get_room_status().to_string());
    assert!(full, "the lobby is full: {:?} / {:?}", g.get_room_error(), whos(&app));
    assert!(!whos(&app).iter().any(|w| w == "Cy (you)"));
    let _ = std::fs::write(std::env::var("ROOM_FULL_OUT").unwrap(), "full\n");
    let inn = pump(&win, 20.0, &mut || whos(&app).iter().any(|w| w == "Cy (you)") && g.get_room_error().is_empty());
    assert!(inn, "a place freed: Cy is in: {:?} / {:?}", whos(&app), g.get_room_error());
    let _ = std::fs::write(std::env::var("ROOM_FULL_OUT").unwrap(), "full\nin\n");
}

#[test]
fn one_place_two_guests_the_second_waits_for_a_free_place() {
    unsafe { iq_common::test_support::scratch_home_once("racer_room_full") };
    if std::env::var("ROOM_FULL_PORT").is_ok() { return; }
    scratch("host");
    let bport = std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    unsafe { std::env::set_var("SGW_BEACON_PORT", bport.to_string()) };
    let mut browser = iq_sgwplay::browser::Browser::on_port(Some("racer"), bport);
    let win = shot::install(W, H);
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.apply_plan(&format!(r#"{{"game":"racer","mode":"host","name":"Ann","colour":"orange","port":{port},"seats":[{{"index":0,"kind":"here","name":"Ann","colour":"orange"}},{{"index":1,"kind":"net","name":""}}]}}"#));
    let app = App::new(d, w, base(), std::env::temp_dir(), None, nothing());
    app.win.show().unwrap();
    let g = &app.win;
    assert!(pump(&win, 3.0, &mut || whos(&app).len() == 2), "two grid slots: {:?}", whos(&app));
    let hello = room::Hello { id: 5, drivers: vec![room::Driver { name: "Bo".into(), colour: "sky".into(), car: String::new(), slot: 0, ctl: String::new() }], ..Default::default() };
    let mut bo = room::RoomProbe::open("127.0.0.1", port, &racer_net::Config::default(), hello).unwrap();
    assert!(pump(&win, 10.0, &mut || { bo.tick(); whos(&app).iter().any(|w| w == "Bo") }), "Bo is in: {:?}", whos(&app));
    let t = Instant::now();
    let mut line = String::new();
    while !line.contains(" · full · ") && t.elapsed() < Duration::from_secs(4) {
        slint::platform::update_timers_and_animations();
        bo.tick();
        browser.poll(Instant::now());
        if let Some(f) = browser.games().into_iter().find(|g| g.port == port as i64) { line = f.line(); }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(line.contains(" · full · "), "listed full: {line:?}");
    let out = std::env::temp_dir().join(format!("racer_full_out_{}", std::process::id()));
    let _ = std::fs::remove_file(&out);
    let mut kid = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "second_guest", "--nocapture", "--test-threads", "1"])
        .env("ROOM_FULL_PORT", port.to_string()).env("ROOM_FULL_OUT", &out).env("SGW_OFF", "1").env("SGW_LLM", "none")
        .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    let told = pump(&win, 20.0, &mut || { bo.tick(); std::fs::read_to_string(&out).is_ok_and(|s| s.starts_with("full")) });
    assert!(told, "the second guest is told the lobby is full");
    assert!(pump(&win, 3.0, &mut || { bo.tick(); g.get_room_error().contains("Cy could not join: the lobby is full") }), "the host's room says who: {:?}", g.get_room_error());
    assert_eq!(whos(&app).len(), 2, "still the host and one guest: {:?}", whos(&app));
    bo.leave();
    let inn = pump(&win, 20.0, &mut || whos(&app).iter().any(|w| w == "Cy"));
    assert!(inn, "Cy takes the place Bo left: {:?}", whos(&app));
    let t = Instant::now();
    while kid.try_wait().unwrap().is_none() && t.elapsed() < Duration::from_secs(30) {
        slint::platform::update_timers_and_animations();
        std::thread::sleep(Duration::from_millis(100));
    }
    let o = kid.wait_with_output().unwrap();
    assert!(o.status.success(), "guest:\n{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "full\nin\n");
    let _ = std::fs::remove_file(&out);
}
