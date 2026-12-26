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

fn write_png(name: &str, rgb: &[u8]) {
    let Ok(dir) = std::env::var("AIDS_SHOT_DIR") else { return };
    let file = std::fs::File::create(format!("{dir}/{name}.png")).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), W, H);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(rgb).unwrap();
}

fn scratch(tag: &str) {
    let d = std::env::temp_dir().join(format!("racer_roomaids_{tag}_{}", std::process::id()));
    unsafe { std::env::set_var("SIM_RACING_DIR", d.join("files")) };
}

fn recorder(out: std::rc::Rc<std::cell::RefCell<Vec<Vec<String>>>>) -> racer_launcher::ui::Spawn {
    Box::new(move |spec| { out.borrow_mut().push(spec.args.clone()); Ok(None) })
}

fn base() -> BTreeMap<String, String> {
    let d = std::env::temp_dir().join(format!("racer_roomaids_game_{}", std::process::id()));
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


#[test]
fn aids_joiner_side() {
    unsafe { iq_common::test_support::scratch_home_once("racer_room_aids") };
    let Ok(port) = std::env::var("AIDS_ROOM_PORT") else { return };
    scratch("joiner");
    let win = shot::install(W, H);
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.apply_plan(&format!(r#"{{"game":"racer","mode":"join","name":"Bob","colour":"orange","address":"127.0.0.1:{port}","seats":[{{"index":0,"kind":"here","name":"Bob","colour":"orange"}}]}}"#));
    let runs = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let app = App::new(d, w, base(), std::env::temp_dir(), None, recorder(runs.clone()));
    app.win.show().unwrap();
    let g = &app.win;
    assert!(pump(&win, 10.0, &mut || g.get_room_can_start() && g.get_room_start_text() == "Ready"), "the host answers: {}", g.get_room_status());
    assert!(pump(&win, 5.0, &mut || app.state.borrow().room_aid_names.iter().any(|e| e.0 == "Bob" && e.1.as_deref() == Some("auto_gears"))), "{:?}", app.state.borrow().room_aid_names);
    assert_eq!(g.get_room_aids_rule(), 1);
    std::fs::write(format!("{}.allowed", std::env::var("AIDS_ROOM_OUT").unwrap()), "").unwrap();
    assert!(pump(&win, 15.0, &mut || g.get_room_aids_rule() == 2), "the host's rule");
    assert!(app.state.borrow().drive.aids_off);
    g.invoke_room_aids_toggled(false);
    assert_eq!(g.get_room_aids_rule(), 2, "a joiner cannot change the host's rule");
    write_png("racing_room_guest_aids_off", &shot::render(&win, W, H));
    g.invoke_room_start();
    assert!(pump(&win, 20.0, &mut || !runs.borrow().is_empty()), "the host's Start starts this game too: {}", g.get_room_status());
    std::fs::write(std::env::var("AIDS_ROOM_OUT").unwrap(), runs.borrow()[0].join("\n")).unwrap();
}

#[test]
fn the_room_shows_each_drivers_aids_and_the_hosts_rule_reaches_the_joiner_and_both_games() {
    unsafe { iq_common::test_support::scratch_home_once("racer_room_aids") };
    if std::env::var("AIDS_ROOM_PORT").is_ok() { return; }
    scratch("host");
    let bport = std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    unsafe { std::env::set_var("SGW_BEACON_PORT", bport.to_string()) };
    let win = shot::install(W, H);
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.mode = 1;
    d.apply_plan(&format!(r#"{{"game":"racer","mode":"host","name":"Ann","colour":"sky","port":{port},"seats":[{{"index":0,"kind":"here","name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","name":""}}]}}"#));
    let runs = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let app = App::new(d, w, base(), std::env::temp_dir(), None, recorder(runs.clone()));
    app.win.show().unwrap();
    let g = &app.win;
    assert_eq!(g.get_room_aids_rule(), 1, "aids allowed by default");
    let out = std::env::temp_dir().join(format!("racer_roomaids_out_{}", std::process::id()));
    let _ = std::fs::remove_file(&out);
    let _ = std::fs::remove_file(format!("{}.allowed", out.display()));
    let mut kid = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "aids_joiner_side", "--nocapture", "--test-threads", "1"])
        .env("AIDS_ROOM_PORT", port.to_string()).env("AIDS_ROOM_OUT", &out).env("SGW_OFF", "1").env("SGW_LLM", "none").env("SGW_BEACON_PORT", bport.to_string())
        .stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    let rows = |app: &App| app.win.get_room_rows().iter().map(|r| r.who.to_string()).collect::<Vec<_>>();
    assert!(pump(&win, 15.0, &mut || app.state.borrow().room_aid_names.iter().any(|e| e.0 == "Bob" && e.1.as_deref() == Some("auto_gears"))), "{:?} {:?}", rows(&app), app.state.borrow().room_aid_names);
    write_png("racing_room_host_aids", &shot::render(&win, W, H));
    let seen = std::path::PathBuf::from(format!("{}.allowed", out.display()));
    assert!(pump(&win, 15.0, &mut || seen.exists()), "Bob's window saw the aids allowed");
    g.invoke_room_aids_toggled(true);
    assert!(pump(&win, 3.0, &mut || g.get_room_aids_rule() == 2), "the box");
    write_png("racing_room_host_aids_off", &shot::render(&win, W, H));
    if !pump(&win, 15.0, &mut || g.get_room_can_start()) {
        let _ = kid.kill();
        let o = kid.wait_with_output().unwrap();
        panic!("Bob presses Ready: {}\njoiner:\n{}\n{}", g.get_room_status(), String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    }
    g.invoke_room_start();
    assert!(pump(&win, 10.0, &mut || !runs.borrow().is_empty()), "{} / {}", g.get_room_status(), g.get_room_error());
    assert!(runs.borrow()[0].iter().any(|a| a == "--aids-off"), "the host's game: {:?}", runs.borrow()[0]);
    let t = Instant::now();
    while kid.try_wait().unwrap().is_none() && t.elapsed() < Duration::from_secs(30) { std::thread::sleep(Duration::from_millis(100)); }
    let o = kid.wait_with_output().unwrap();
    assert!(o.status.success(), "joiner:\n{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    let joiner = std::fs::read_to_string(&out).expect("the joiner started");
    assert!(joiner.lines().any(|a| a == "--aids-off"), "the joiner's game: {joiner}");
    let _ = std::fs::remove_file(&out);
}
