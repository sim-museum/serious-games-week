// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use racer_launcher::evdev::DevClass;
use racer_launcher::calib::{needs_calibration, CalPaths, Calibrator, Ctrl, Joy, JoyMap};
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::App;
use racer_net::{Config, HostState, NetLink};
use slint::ComponentHandle;

const W: u32 = 1280;
const H: u32 = 720;
const REST: [f64; 4] = [0.0, 1.0, 1.0, 1.0];

fn paths(tag: &str) -> CalPaths {
    let d = std::env::temp_dir().join(format!("racer_cal_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("profiles")).unwrap();
    std::fs::create_dir_all(d.join("builtin")).unwrap();
    CalPaths { conf: d.join("joystick.conf"), profile_dir: d.join("profiles"), builtin_dir: d.join("builtin") }
}

fn wheel(axes: &[f64]) -> Joy { Joy { present: true, name: "Test Wheel".into(), class: DevClass::Wheel, axes: axes.to_vec(), buttons: vec![0; 8] } }

fn check(p: &CalPaths, j: &Joy) -> Option<String> {
    let (m, src) = p.resolve_rest(&j.name, "", j.class, &j.axes);
    needs_calibration(j, &m, &src)
}

fn save(p: &CalPaths, m: &JoyMap) { m.save(&p.device_file("Test Wheel"), &[("device".into(), "Test Wheel".into())]).unwrap(); }

#[test]
fn which_controllers_need_calibrating() {
    unsafe { iq_common::test_support::scratch_home_once("racer_room_calibrate") };
    let p = paths("check");
    assert_eq!(check(&p, &Joy::default()), None);
    assert_eq!(check(&p, &wheel(&REST)).as_deref(), Some("\"Test Wheel\" has no saved calibration"));
    let good = JoyMap::class_default_rest(DevClass::Wheel, &REST).unwrap();
    save(&p, &good);
    assert_eq!(check(&p, &wheel(&REST)), None);
    save(&p, &JoyMap { clutch: Ctrl::new(2, 1.0, -1.0), ..good.clone() });
    assert_eq!(check(&p, &wheel(&REST)).as_deref(), Some("its clutch is on the accelerator's axis"));
    save(&p, &JoyMap { throttle: Ctrl::new(2, -1.0, 1.0), ..good.clone() });
    assert!(check(&p, &wheel(&REST)).is_some_and(|w| w.starts_with("its accelerator reads 100%")), "{:?}", check(&p, &wheel(&REST)));
    let pad = Joy { present: true, name: "Test Pad".into(), class: DevClass::Pad, axes: vec![0.0; 6], buttons: vec![0; 11] };
    assert_eq!(check(&p, &pad), None);
}

fn base() -> BTreeMap<String, String> {
    let d = std::env::temp_dir().join(format!("racer_cal_game_{}", std::process::id()));
    [("SGW_ROOT", "/nonexistent-sgw-root".to_string()), ("SGW_RACER_BIN", "/bin/true".into()), ("RACER_GAME_DIR", d.display().to_string()), ("HOME", d.display().to_string())]
        .into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

fn pump(win: &slint::platform::software_renderer::MinimalSoftwareWindow, host: &mut NetLink, secs: f64, until: &mut dyn FnMut() -> bool) -> bool {
    let t = Instant::now();
    while t.elapsed().as_secs_f64() < secs {
        slint::platform::update_timers_and_animations();
        host.poll(64);
        shot::render(win, W, H);
        if until() { return true; }
        std::thread::sleep(Duration::from_millis(40));
    }
    false
}

#[test]
fn a_guest_with_an_uncalibrated_wheel_is_told_and_may_calibrate_from_the_room() {
    unsafe { iq_common::test_support::scratch_home_once("racer_room_calibrate") };
    let d = std::env::temp_dir().join(format!("racer_cal_room_{}", std::process::id()));
    unsafe { std::env::set_var("SIM_RACING_DIR", d.join("files")) };
    let win = shot::install(W, H);
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut host = NetLink::open(port, None, &Config::default()).unwrap();
    host.settings = "--track monza\n--set 67\n--laps 3\n--ai 6\n--mode race\n--host-name Ann\n--humans 2\n".into();
    host.set_state(HostState { go: true, race: false, ..Default::default() });
    let w = World::default();
    let mut dr = Drive::load(Store::default(), &w);
    dr.apply_plan(&format!(r#"{{"game":"racer","mode":"join","name":"Dan","colour":"sky","address":"127.0.0.1:{port}","seats":[{{"index":0,"kind":"here","name":"Dan","colour":"sky"}}]}}"#));
    let runs = std::rc::Rc::new(std::cell::RefCell::new(Vec::<Vec<String>>::new()));
    let rec = runs.clone();
    let app = App::new(dr, w, base(), std::env::temp_dir(), None, Box::new(move |spec| { rec.borrow_mut().push(spec.args.clone()); Ok(None) }));
    let p = paths("room");
    let mut c = Calibrator::new(p.clone(), "", "2026-12-14");
    c.joy = wheel(&REST);
    app.state.borrow_mut().calib = Some(c);
    app.win.show().unwrap();
    let g = &app.win;
    let red = || g.get_room_error().to_string();
    assert!(pump(&win, &mut host, 10.0, &mut || g.get_room_can_start() && red().starts_with("Calibrate your controller:")), "the room says it: {:?} / {:?}", g.get_room_status(), red());
    assert!(red().contains("\"Test Wheel\" has no saved calibration"), "{}", red());
    g.invoke_room_start();
    assert!(red().contains("press Ready again to race as it is"), "{}", red());
    assert_eq!(g.get_room_start_text(), "Ready");
    g.invoke_room_calibrate();
    assert_eq!(g.get_page(), "calibrate");
    g.global::<racer_launcher::ui::DriveState>().invoke_to_room();
    assert_eq!(g.get_page(), "room");
    save(&p, &JoyMap::class_default_rest(DevClass::Wheel, &REST).unwrap());
    assert!(pump(&win, &mut host, 5.0, &mut || !red().starts_with("Calibrate your controller:")), "{}", red());
    g.invoke_room_start();
    assert!(pump(&win, &mut host, 5.0, &mut || runs.borrow().len() == 1), "Ready joins: {}", red());
    pump(&win, &mut host, 0.5, &mut || false);
    app.state.borrow_mut().running = false;
    assert!(pump(&win, &mut host, 10.0, &mut || g.get_page() == "room" && g.get_room_can_start() && g.get_room_start_text() == "Ready"), "back in the room: {:?}", g.get_room_status());
    let good = JoyMap::class_default_rest(DevClass::Wheel, &REST).unwrap();
    save(&p, &JoyMap { clutch: Ctrl::new(3, -1.0, 1.0), ..good });
    g.invoke_room_start();
    assert!(red().contains("its clutch reads 100% (axis 3)") && red().contains("No clutch") && red().contains("press Ready again"), "{}", red());
    assert!(g.get_room_show_no_clutch(), "the room offers No clutch");
    pump(&win, &mut host, 0.5, &mut || false);
    assert_eq!(runs.borrow().len(), 1);
    g.invoke_room_start();
    assert!(pump(&win, &mut host, 5.0, &mut || runs.borrow().len() == 2), "the second press races as it is: {}", red());
}
