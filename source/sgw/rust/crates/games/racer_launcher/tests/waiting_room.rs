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
const H: u32 = 720;

fn write_ppm(name: &str, rgb: &[u8]) {
    let Ok(dir) = std::env::var("RACER_SHOT_DIR") else { return };
    let mut v = format!("P6\n{W} {H}\n255\n").into_bytes();
    v.extend_from_slice(rgb);
    std::fs::write(format!("{dir}/{name}.ppm"), v).unwrap();
}

fn scratch(tag: &str) {
    let d = std::env::temp_dir().join(format!("racer_room_{tag}_{}", std::process::id()));
    unsafe { std::env::set_var("SIM_RACING_DIR", d.join("files")) };
}

fn recorder(out: std::rc::Rc<std::cell::RefCell<Vec<Vec<String>>>>) -> racer_launcher::ui::Spawn {
    Box::new(move |spec| {
        let mut a = spec.args.clone();
        if let Some(id) = spec.env.get("JM_NET_ID") { a.push(format!("JM_NET_ID={id}")); }
        out.borrow_mut().push(a);
        Ok(None)
    })
}

fn base() -> BTreeMap<String, String> {
    let d = std::env::temp_dir().join(format!("racer_room_game_{}", std::process::id()));
    [("SGW_ROOT", "/nonexistent-sgw-root".to_string()), ("SGW_RACER_BIN", "/bin/true".into()), ("RACER_GAME_DIR", d.display().to_string()), ("HOME", d.display().to_string())]
        .into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

fn opt<'a>(a: &'a [String], k: &str) -> Option<&'a str> { a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).map(|s| s.as_str()) }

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

fn whos(app: &App) -> Vec<String> {
    app.win.get_room_rows().iter().map(|s| format!("{}|{}|{}|{}", s.who, s.extra, s.badge, s.has_colour)).collect()
}

#[test]
fn joiner_side() {
    unsafe { iq_common::test_support::scratch_home_once("racer_waiting_room") };
    let Ok(port) = std::env::var("ROOM_TEST_PORT") else { return };
    let addr = std::env::var("ROOM_TEST_ADDR").unwrap_or_else(|_| format!("127.0.0.1:{port}"));
    scratch("joiner");
    let win = shot::install(W, H);
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.track = 2;
    d.laps = 9;
    d.apply_plan(&format!(r#"{{"game":"racer","mode":"join","name":"Bob","colour":"orange","address":"{addr}","seats":[{{"index":0,"kind":"here","name":"Bob","colour":"orange"}}]}}"#));
    let runs = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let app = App::new(d, w, base(), std::env::temp_dir(), None, recorder(runs.clone()));
    app.win.show().unwrap();
    assert_eq!(app.win.get_page(), "room", "a joiner's launcher opens on the waiting room");
    let g = &app.win;
    assert!(pump(&win, 10.0, &mut || g.get_room_can_start() && g.get_room_start_text() == "Ready"), "the host answers: {}", g.get_room_status());
    assert!(pump(&win, 3.0, &mut || g.get_room_settings().lines().any(|l| l == "Track: Monza")), "the host's track is shown");
    assert!(pump(&win, 3.0, &mut || g.get_room_status().contains("Orange is already Ann's (they joined first), so you drive in Red, the nearest free colour.")), "{}", g.get_room_status());
    let ds = g.global::<racer_launcher::ui::DriveState>();
    assert!(pump(&win, 5.0, &mut || { let c = ds.get_cars(); c.row_data(0).is_some_and(|t| t.ends_with(" (taken)")) && ds.get_car() == 1 }), "the next car after the host's: {:?} chosen {}", ds.get_cars().iter().collect::<Vec<_>>(), ds.get_car());
    assert!(g.get_room_error().is_empty(), "{}", g.get_room_error());
    let cars = ds.get_cars();
    let other = (2..cars.row_count()).find(|i| !cars.row_data(*i).unwrap().ends_with(" (taken)")).unwrap();
    ds.invoke_int_edited("car".into(), other as i32);
    assert!(pump(&win, 5.0, &mut || ds.get_car() == other as i32 && g.get_room_error().is_empty()), "another free car: {}", g.get_room_error());
    g.invoke_room_seat(2);
    assert!(pump(&win, 5.0, &mut || g.get_room_rows().row_data(2).is_some_and(|r| r.who == "Bob (you)")), "grid 3: {:?}", g.get_room_rows().iter().map(|r| r.who.to_string()).collect::<Vec<_>>());
    let rgb = shot::render(&win, W, H);
    write_ppm("room_guest", &rgb);
    g.invoke_room_start();
    assert!(pump(&win, 3.0, &mut || g.get_room_status().contains("You are ready")));
    let rgb = shot::render(&win, W, H);
    write_ppm("room_guest_ready", &rgb);
    assert!(pump(&win, 20.0, &mut || !runs.borrow().is_empty()), "the host's Start starts this game too: {} / {}", g.get_room_status(), g.get_room_error());
    let args = runs.borrow()[0].clone();
    std::fs::write(std::env::var("ROOM_TEST_OUT").unwrap(), args.join("\n")).unwrap();
}

#[test]
fn the_host_starts_when_the_joiner_is_ready_and_both_race_the_hosts_track() {
    unsafe { iq_common::test_support::scratch_home_once("racer_waiting_room") };
    if std::env::var("ROOM_TEST_PORT").is_ok() { return; }
    scratch("host");
    let bport = std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    unsafe { std::env::set_var("SGW_BEACON_PORT", bport.to_string()) };
    let mut browser = iq_sgwplay::browser::Browser::on_port(Some("racer"), bport);
    assert!(browser.error.is_empty(), "{}", browser.error);
    let win = shot::install(W, H);
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.track = 4;
    d.laps = 4;
    d.mode = 1;
    d.apply_plan(&format!(r#"{{"game":"racer","mode":"host","name":"Ann","colour":"orange","port":{port},"seats":[{{"index":0,"kind":"here","name":"Ann","colour":"orange"}},{{"index":1,"kind":"net","name":""}},{{"index":2,"kind":"net","name":""}}]}}"#));
    let runs = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let app = App::new(d, w, base(), std::env::temp_dir(), None, recorder(runs.clone()));
    app.win.show().unwrap();
    assert_eq!(app.win.get_page(), "room", "the host's launcher opens on the waiting room, not on the Drive screen");
    let g = &app.win;
    assert!(pump(&win, 3.0, &mut || whos(&app).len() == 3), "three grid slots: {:?}", whos(&app));
    assert_eq!(whos(&app)[0].split('|').next(), Some("Ann (you, the host)"));
    assert!(whos(&app)[1].starts_with("open: nobody yet"), "{:?}", whos(&app));
    assert!(!g.get_room_can_start() && g.get_room_title() == "Sim Racing: waiting room (host)" && g.get_room_status() == "Waiting for players to join...");
    assert!(g.get_room_addresses().contains(&format!(":{port}")), "{}", g.get_room_addresses());
    let rgb = shot::render(&win, W, H);
    write_ppm("room_host_empty", &rgb);
    let t = Instant::now();
    let mut found = None;
    while found.is_none() && t.elapsed() < Duration::from_secs(3) {
        slint::platform::update_timers_and_animations();
        browser.poll(Instant::now());
        found = browser.games().into_iter().find(|g| g.port == port as i64);
        std::thread::sleep(Duration::from_millis(50));
    }
    let found = found.expect("the joiner's lobby lists the host's race within 3 s");
    assert_eq!((found.game.as_str(), found.name.as_str(), found.title.as_str(), found.free), ("racer", "Ann", "Sim Racing", Some(2)), "{found:?}");
    eprintln!("listed: {}", found.line());

    let out = std::env::temp_dir().join(format!("racer_room_out_{}", std::process::id()));
    let _ = std::fs::remove_file(&out);
    let mut kid = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "joiner_side", "--nocapture", "--test-threads", "1"])
        .env("ROOM_TEST_PORT", port.to_string()).env("ROOM_TEST_ADDR", format!("{}:{}", found.address, found.port)).env("ROOM_TEST_OUT", &out).env("SGW_OFF", "1")
        .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    let listed = pump(&win, 15.0, &mut || whos(&app).iter().any(|s| s.starts_with("Bob|")));
    assert!(listed, "the joiner is listed: {:?}", whos(&app));
    let bob = whos(&app).into_iter().find(|s| s.starts_with("Bob|")).unwrap();
    assert!(bob.ends_with("|Not ready|true"), "{bob}");
    let seats = g.get_room_rows();
    let b = seats.iter().find(|s| s.who == "Bob").unwrap();
    assert_eq!((b.colour.red(), b.colour.green(), b.colour.blue()), { let c = iq_sgwplay::seats::colour_rgb("red").unwrap(); (c.0, c.1, c.2) }, "PO 12-21 (satcolour-1221): orange was the host's: Bob gets the nearest free colour, red");
    assert!(!g.get_room_can_start(), "Bob has not pressed Ready");
    assert!(pump(&win, 10.0, &mut || g.get_room_rows().row_data(2).is_some_and(|r| r.who == "Bob" && !r.extra.is_empty() && r.extra != "no car yet")), "Bob at grid 3 with a car: {:?}", whos(&app));
    assert_ne!(g.get_room_rows().row_data(2).unwrap().extra, g.get_room_rows().row_data(0).unwrap().extra, "two cars");
    g.invoke_room_start();
    assert!(runs.borrow().is_empty());
    let rgb = shot::render(&win, W, H);
    write_ppm("room_host_joined", &rgb);
    assert!(pump(&win, 15.0, &mut || g.get_room_can_start()), "Bob presses Ready: {:?} {}", whos(&app), g.get_room_status());
    let rgb = shot::render(&win, W, H);
    write_ppm("room_host_ready", &rgb);
    g.invoke_room_start();
    assert!(g.get_room_error().contains("Grid 2 still open"), "{}", g.get_room_error());
    g.invoke_room_start();
    assert!(pump(&win, 10.0, &mut || !runs.borrow().is_empty()), "{} / {}", g.get_room_status(), g.get_room_error());
    let host = runs.borrow()[0].clone();
    assert_eq!(opt(&host, "--host"), Some(port.to_string().as_str()), "{host:?}");
    assert_eq!((opt(&host, "--track"), opt(&host, "--laps")), (Some("monza"), Some("4")), "{host:?}");
    let t = Instant::now();
    while kid.try_wait().unwrap().is_none() && t.elapsed() < Duration::from_secs(30) { std::thread::sleep(Duration::from_millis(100)); }
    let o = kid.wait_with_output().unwrap();
    assert!(o.status.success(), "joiner:\n{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let joiner: Vec<String> = std::fs::read_to_string(&out).expect("the joiner started").lines().map(String::from).collect();
    assert_eq!(opt(&joiner, "--join"), Some(format!("{}:{port}", found.address).as_str()), "the address the list gave: {joiner:?}");
    browser.poll(Instant::now());
    std::thread::sleep(Duration::from_millis(1500));
    let mut b2 = iq_sgwplay::browser::Browser::on_port(Some("racer"), bport);
    std::thread::sleep(Duration::from_millis(1500));
    b2.poll(Instant::now());
    assert!(b2.games().iter().all(|g| g.port != port as i64), "withdrawn once the race started: {:?}", b2.games().iter().map(|g| g.line()).collect::<Vec<_>>());
    assert_eq!((opt(&joiner, "--track"), opt(&joiner, "--laps")), (Some("monza"), Some("4")), "the host's race, not the joiner's saved one: {joiner:?}");
    assert_eq!(opt(&joiner, "--colour"), Some("red"), "the colour the host gave: {joiner:?}");
    assert!(joiner.iter().any(|a| a == "JM_NET_ID=3"), "the joiner's game asks for grid 3 as its car id: {joiner:?}");
    let _ = std::fs::remove_file(&out);
}
