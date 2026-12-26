// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use racer_launcher::calib::{CalPaths, Calibrator, JoyMap};
use racer_launcher::evdev::DevClass;
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::App;
use slint::{ComponentHandle, Model};

const W: u32 = 1280;
const H: u32 = 720;
const REST: [f64; 4] = [0.0, 1.0, 1.0, 1.0];

fn write_ppm(name: &str, rgb: &[u8]) {
    let Ok(dir) = std::env::var("RACER_SHOT_DIR") else { return };
    let mut v = format!("P6\n{W} {H}\n255\n").into_bytes();
    v.extend_from_slice(rgb);
    std::fs::write(format!("{dir}/{name}.ppm"), v).unwrap();
}

fn scratch(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("racer_tasks_{tag}_{}", std::process::id()));
    unsafe { std::env::set_var("SIM_RACING_DIR", d.join("files")) };
    unsafe { std::env::set_var("XDG_CONFIG_HOME", d.join("cfg")) };
    unsafe { std::env::set_var("SGW_SCREENS", "1") };
    d
}

fn base(d: &std::path::Path) -> BTreeMap<String, String> {
    [("SGW_ROOT", "/nonexistent-sgw-root".to_string()), ("SGW_RACER_BIN", "/bin/true".into()), ("RACER_GAME_DIR", d.join("game").display().to_string()), ("HOME", d.display().to_string())]
        .into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

type Runs = std::rc::Rc<std::cell::RefCell<Vec<(Vec<String>, BTreeMap<String, String>)>>>;

fn recorder(out: Runs) -> racer_launcher::ui::Spawn {
    Box::new(move |spec| { out.borrow_mut().push((spec.args.clone(), spec.env.clone())); Ok(None) })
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

fn rows(app: &App) -> Vec<String> {
    app.win.get_room_rows().iter().map(|s| format!("{}|{}|{}", s.who, s.controller, s.badge)).collect()
}

fn wheel(dir: &std::path::Path, calibrated: bool) -> Calibrator {
    let p = CalPaths { conf: dir.join("cal/joystick.conf"), profile_dir: dir.join("cal/profiles"), builtin_dir: dir.join("cal/builtin") };
    std::fs::create_dir_all(&p.profile_dir).unwrap();
    std::fs::create_dir_all(&p.builtin_dir).unwrap();
    if calibrated {
        JoyMap::class_default_rest(DevClass::Wheel, &REST).unwrap().save(&p.device_file("Test Wheel"), &[("device".into(), "Test Wheel".into())]).unwrap();
    }
    let mut c = Calibrator::new(p, "", "2026-12-14");
    c.joy = racer_launcher::calib::Joy { present: true, name: "Test Wheel".into(), class: DevClass::Wheel, axes: REST.to_vec(), buttons: vec![0; 8] };
    c
}

#[test]
fn guest_side() {
    unsafe { iq_common::test_support::scratch_home_once("racer_room_tasks") };
    let Ok(port) = std::env::var("ROOM_TASKS_PORT") else { return };
    let name = std::env::var("ROOM_TASKS_NAME").unwrap();
    let out = std::env::var("ROOM_TASKS_OUT").unwrap();
    let dir = scratch(&name);
    let win = shot::install(W, H);
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.apply_plan(&format!(r#"{{"game":"racer","mode":"join","name":"{name}","colour":"sky","address":"127.0.0.1:{port}","seats":[{{"index":0,"kind":"here","name":"{name}","colour":"sky"}}]}}"#));
    let runs: Runs = Default::default();
    let app = App::new(d, w, base(&dir), std::env::temp_dir(), None, recorder(runs.clone()));
    app.state.borrow_mut().calib = Some(wheel(&dir, name == "Bo"));
    app.win.show().unwrap();
    let g = &app.win;
    let log = |s: String| { let _ = std::fs::write(format!("{out}.log"), s); };
    let ok = pump(&win, 20.0, &mut || g.get_room_task() == "Task: Race" && rows(&app).len() == 3 && rows(&app).iter().all(|r| !r.split('|').nth(1).unwrap_or("").is_empty()));
    log(format!("task {:?} rows {:?}", g.get_room_task(), rows(&app)));
    assert!(ok, "the host's task and the controllers: {:?} {:?}", g.get_room_task(), rows(&app));
    assert!(g.get_room_task_detail().starts_with("Monza, 4 laps"), "{}", g.get_room_task_detail());
    assert!(!g.get_room_task_choose(), "a guest does not choose the task");
    write_ppm(&format!("guest_{name}_race"), &shot::render(&win, W, H));
    let ready = |g: &racer_launcher::ui::Launcher| g.get_room_start_text() == "Not ready";
    let press_ready = |app: &App, win: &slint::platform::software_renderer::MinimalSoftwareWindow| {
        for _ in 0..3 {
            if ready(&app.win) { return true; }
            app.win.invoke_room_start();
            pump(win, 0.3, &mut || false);
        }
        ready(&app.win)
    };
    assert!(press_ready(&app, &win), "{name} ready: {}", g.get_room_error());
    let ok = pump(&win, 20.0, &mut || g.get_room_task() == "Task: Practice" && !ready(g));
    log(format!("after switch {:?} ready {} err {:?}", g.get_room_task(), ready(g), g.get_room_error()));
    assert!(ok, "the practice, not ready: {:?} {}", g.get_room_task(), g.get_room_start_text());
    assert!(g.get_room_error().contains("The host chose another task: Practice"), "{}", g.get_room_error());
    write_ppm(&format!("guest_{name}_switched"), &shot::render(&win, W, H));
    assert!(press_ready(&app, &win));
    assert!(pump(&win, 30.0, &mut || runs.borrow().len() == 1), "the host's Start starts the practice here: {} / {}", g.get_room_status(), g.get_room_error());
    let first = runs.borrow()[0].0.clone();
    pump(&win, 6.0, &mut || false);
    app.state.borrow_mut().running = false;
    assert!(pump(&win, 30.0, &mut || g.get_page() == "room" && g.get_room_task() == "Task: Race" && !ready(g)), "back in the room, the race, Ready again: {:?} {}", g.get_room_task(), g.get_room_start_text());
    write_ppm(&format!("guest_{name}_back"), &shot::render(&win, W, H));
    assert!(press_ready(&app, &win));
    assert!(pump(&win, 30.0, &mut || runs.borrow().len() == 2), "the race starts here: {} / {}", g.get_room_status(), g.get_room_error());
    let second = runs.borrow()[1].0.clone();
    std::fs::write(&out, format!("{}\n--\n{}", first.join(" "), second.join(" "))).unwrap();
}

#[test]
fn the_host_switches_everyone_between_tasks_in_the_room_and_during_the_game() {
    unsafe { iq_common::test_support::scratch_home_once("racer_room_tasks") };
    if std::env::var("ROOM_TASKS_PORT").is_ok() { return; }
    let dir = scratch("host");
    let bport = std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    unsafe { std::env::set_var("SGW_BEACON_PORT", bport.to_string()) };
    let win = shot::install(W, H);
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.track = 4;
    d.laps = 4;
    d.mode = 1;
    d.qual = false;
    d.apply_plan(&format!(r#"{{"game":"racer","mode":"host","name":"Ann","colour":"orange","port":{port},"seats":[{{"index":0,"kind":"here","name":"Ann","colour":"orange"}},{{"index":1,"kind":"net","name":""}},{{"index":2,"kind":"net","name":""}}]}}"#));
    let runs: Runs = Default::default();
    let app = App::new(d, w, base(&dir), std::env::temp_dir(), None, recorder(runs.clone()));
    app.win.show().unwrap();
    let g = &app.win;
    assert!(pump(&win, 3.0, &mut || g.get_room_task() == "Task: Race"), "{:?}", g.get_room_task());
    assert!(g.get_room_task_choose(), "the host chooses the task");
    let kids: Vec<(String, std::path::PathBuf, std::process::Child)> = ["Bo", "Cy"].iter().map(|n| {
        let out = dir.join(format!("out_{n}"));
        let _ = std::fs::remove_file(&out);
        let kid = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "guest_side", "--nocapture", "--test-threads", "1"])
            .env("ROOM_TASKS_PORT", port.to_string()).env("ROOM_TASKS_NAME", n).env("ROOM_TASKS_OUT", &out).env("SGW_OFF", "1").env("SGW_LLM", "none")
            .env_remove("DISPLAY").env_remove("WAYLAND_DISPLAY")
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped()).spawn().unwrap();
        (n.to_string(), out, kid)
    }).collect();
    let both = |app: &App, want: &str| { let r = rows(app); ["Bo|", "Cy|"].iter().all(|n| r.iter().any(|x| x.starts_with(n) && x.ends_with(want))) };
    assert!(pump(&win, 30.0, &mut || both(&app, "|Ready")), "both guests ready: {:?}", rows(&app));
    let r = rows(&app);
    assert!(r.iter().any(|x| x == "Bo|wheel: calibrated|Ready") && r.iter().any(|x| x == "Cy|wheel: not calibrated|Ready"), "{r:?}");
    assert!(r[0].starts_with("Ann (you, the host)|keyboard|"), "{r:?}");
    assert!(g.get_room_status().contains("Controller not calibrated yet: Cy."), "{}", g.get_room_status());
    write_ppm("host_race_ready", &shot::render(&win, W, H));
    let order: Vec<String> = rows(&app).iter().map(|r| r.split('|').next().unwrap().to_string()).collect();
    g.invoke_room_task_step(-1);
    g.invoke_room_task_step(-1);
    assert_eq!(g.get_room_task(), "Task: Practice");
    assert!(g.get_room_task_detail().starts_with("Monza"), "{}", g.get_room_task_detail());
    assert!(!g.get_room_can_start());
    assert!(pump(&win, 30.0, &mut || both(&app, "|Ready") && g.get_room_can_start()), "both ready again for the practice: {:?}", rows(&app));
    write_ppm("host_practice_ready", &shot::render(&win, W, H));
    g.invoke_room_display();
    assert!(g.get_room_display_open());
    let labels: Vec<String> = g.get_room_display_rows().iter().map(|l| l.label.to_string()).collect();
    assert_eq!(labels, ["Screen", "Window size", "View at the start"]);
    g.invoke_room_display_step(1, 1);
    g.invoke_room_display_step(2, 1);
    write_ppm("host_display", &shot::render(&win, W, H));
    g.invoke_room_display_done();
    assert!(!g.get_room_display_open());
    g.invoke_room_start();
    assert!(pump(&win, 10.0, &mut || runs.borrow().len() == 1), "the host's game: {}", g.get_room_error());
    assert_eq!(opt(&runs.borrow()[0].0, "--mode"), Some("practice"));
    assert_eq!(opt(&runs.borrow()[0].0, "--size"), Some("1280x720"), "the display chosen in the room");
    assert_eq!(runs.borrow()[0].1.get("RACER_START_VIEW").map(String::as_str), Some("cockpit"));
    pump(&win, 3.0, &mut || false);
    app.state.borrow_mut().running = false;
    assert!(pump(&win, 10.0, &mut || g.get_page() == "room" && app.state.borrow().room.as_ref().is_some_and(|r| !r.started())), "the host's room again");
    g.invoke_room_task_step(1);
    g.invoke_room_task_step(1);
    assert_eq!(g.get_room_task(), "Task: Race");
    assert!(pump(&win, 40.0, &mut || both(&app, "|Ready") && g.get_room_can_start()), "both back, ready for the race: {:?} {}", rows(&app), g.get_room_status());
    write_ppm("host_back_race", &shot::render(&win, W, H));
    assert_eq!(rows(&app).iter().map(|r| r.split('|').next().unwrap().to_string()).collect::<Vec<_>>(), order, "each guest back in its own grid slot");
    g.invoke_room_start();
    assert!(pump(&win, 10.0, &mut || runs.borrow().len() == 2), "the race: {}", g.get_room_error());
    assert_eq!(opt(&runs.borrow()[1].0, "--mode"), Some("race"));
    for (n, out, mut kid) in kids {
        let t = Instant::now();
        let st = loop {
            pump(&win, 0.2, &mut || false);
            if let Some(st) = kid.try_wait().unwrap() { break st; }
            assert!(t.elapsed() < Duration::from_secs(60), "{n} did not finish");
        };
        let mut err = String::new();
        use std::io::Read;
        kid.stderr.take().unwrap().read_to_string(&mut err).unwrap();
        assert!(st.success(), "{n}: {}\n{}", std::fs::read_to_string(format!("{}.log", out.display())).unwrap_or_default(), err.lines().filter(|l| l.contains("panicked") || l.contains("assert")).collect::<Vec<_>>().join("\n"));
        let got = std::fs::read_to_string(&out).unwrap();
        let (a, b) = got.split_once("\n--\n").unwrap();
        let (a, b): (Vec<String>, Vec<String>) = (a.split(' ').map(String::from).collect(), b.split(' ').map(String::from).collect());
        assert_eq!((opt(&a, "--join"), opt(&b, "--join")), (Some(format!("127.0.0.1:{port}").as_str()), Some(format!("127.0.0.1:{port}").as_str())), "{n}");
    }
}
