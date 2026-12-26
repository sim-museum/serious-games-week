// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use iq_pad::screen::PadScreen;
use iq_sgwplay::lobby::{LobbyModel, Outcome};
use iq_sgwplay::pads::PadInfo;
use iq_sgwplay::seats::{default_plan, Plan, Rules};
use racer_launcher::launch::LaunchSpec;
use racer_launcher::model::{Drive, World};
use racer_launcher::padlayer;
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, PadState};
use slint::ComponentHandle;

type Win = Rc<slint::platform::software_renderer::MinimalSoftwareWindow>;
const W: u32 = 1100;
const H: u32 = 760;
const STICK_A: &str = "evdev:/dev/input/by-id/usb-Same_Stick_A-event-joystick";
const STICK_B: &str = "evdev:/dev/input/by-id/usb-Same_Stick_B-event-joystick";

fn racer_rules() -> Rules {
    iq_sgwplay::seats::require_names(Rules { max_here: 2, ..Rules::new("racer", "Sim Racing", &["Car 1", "Car 2", "Car 3", "Car 4"], 47700) })
}

fn step(app: &App, win: &Win) {
    padlayer::tick(&app.state, &app.win);
    shot::render(win, W, H);
}

fn press(app: &App, win: &Win, pad: &str, names: &[&str]) {
    for n in names {
        app.state.borrow().pad.pads.press(pad, n);
        step(app, win);
        step(app, win);
    }
}

fn focus(app: &App) -> Option<String> {
    app.state.borrow().pad.d.focus.id.clone()
}

fn goto(app: &App, win: &Win, pad: &str, id: &str) {
    for _ in 0..80 {
        let Some(cur) = focus(app) else {
            press(app, win, pad, &["down"]);
            continue;
        };
        if cur == id {
            return;
        }
        let (a, b) = {
            let s = app.state.borrow();
            let r = |i: &str| s.pad.c.spots.get(i).map(|s| s.rect.center()).unwrap_or((0, 0));
            (r(&cur), r(id))
        };
        let name = if (b.0 - a.0).abs() < 100 && (b.1 - a.1).abs() > 20 { if b.1 > a.1 { "down" } else { "up" } } else { "rb" };
        press(app, win, pad, &[name]);
        if focus(app).as_deref() == Some(cur.as_str()) {
            press(app, win, pad, &["rb"]);
        }
    }
    panic!("{pad} could not reach {id}; focus {:?}", focus(app));
}

fn opt<'a>(a: &'a [String], k: &str) -> Option<&'a str> {
    a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).map(|s| s.as_str())
}

fn lobby_by_sticks() -> Plan {
    let pads = vec![PadInfo { path: STICK_A.into(), name: "Same Stick".into() }, PadInfo { path: STICK_B.into(), name: "Same Stick".into() }];
    let rules = racer_rules();
    let mut m = LobbyModel::new(rules.clone(), Some(default_plan(&rules)), "", pads, 2);
    assert_eq!(m.pad_pressed(STICK_A, "trigger", false), Outcome::None);
    assert_eq!(m.pad_pressed(STICK_B, "trigger", false), Outcome::None);
    let devs: Vec<String> = m.plan.here().iter().map(|s| s.device.clone()).collect();
    assert!(devs.contains(&STICK_A.to_string()) && devs.contains(&STICK_B.to_string()), "each stick took a seat: {devs:?}");
    assert!(m.plan.here().iter().all(|s| s.device != iq_sgwplay::seats::KEYBOARD), "no keyboard seat left: {:?}", m.plan.seats);
    assert!(m.accept().is_err(), "no names, no colours: no start");
    let idx: Vec<usize> = m.plan.seats.iter().enumerate().filter(|(_, s)| s.kind == "here").map(|(i, _)| i).collect();
    m.set_name(idx[0], "Ann"); m.set_name(idx[1], "Bo");
    assert!(m.accept().is_err(), "names but no colours: no start");
    m.set_colour(idx[0], 0); m.set_colour(idx[1], 1);
    let out = m.pad_pressed(STICK_B, "start", false);
    if out != Outcome::Accept {
        panic!("the second stick could not start the lobby: {:?}; seats {:?}", m.accept().err(), m.plan.seats);
    }
    let plan = m.accepted.clone().expect("the accepted plan");
    let here = plan.here();
    assert_eq!(here.len(), 2, "two players here, no keyboard seat: {:?}", plan.seats);
    assert!(here.iter().all(|s| s.device != iq_sgwplay::seats::KEYBOARD));
    assert_ne!(here[0].screen, here[1].screen, "a monitor each: {:?}", plan.seats);
    plan
}

fn racer_next_to_test() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("SGW_RACER_BIN").map(PathBuf::from).filter(|p| p.is_file()) {
        return Some(p);
    }
    std::env::current_exe().ok()?.ancestors().skip(1).map(|a| a.join("racer")).find(|p| p.is_file())
}

#[test]
fn two_players_two_sticks_two_windows_from_the_week_menu() {
    unsafe { iq_common::test_support::scratch_home_once("racer_couch_seats") };
    let root = PathBuf::from(std::env::var("RACER_PAD_SCRATCH").unwrap_or_else(|_| std::env::temp_dir().join("racer_couch_seats").to_string_lossy().into_owned())).join(format!("couch{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for d in ["cfg", "sim", "game", "cache"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    unsafe {
        std::env::set_var("SGW_CHILD", "1");
        std::env::set_var("XDG_CONFIG_HOME", root.join("cfg"));
        std::env::set_var("SIM_RACING_DIR", root.join("sim"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
    }
    let plan = lobby_by_sticks();
    unsafe { std::env::remove_var("SGW_CHILD") };

    let real = racer_next_to_test();
    let bin = real.clone().unwrap_or_else(|| {
        let stub = root.join("racer");
        std::fs::write(&stub, "#!/bin/sh\nexit 0\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
        stub
    });
    let real_root = std::env::var("SGW_ROOT").map(PathBuf::from).unwrap_or_else(|_| iq_common::test_support::home_before_scratch().join("sgw"));
    let sgw_root = root.join("sgwroot");
    std::fs::create_dir_all(&sgw_root).unwrap();
    std::os::unix::fs::symlink(real_root.join("SAT"), sgw_root.join("SAT")).unwrap();
    let base_env: BTreeMap<String, String> = [
        ("SGW_ROOT", sgw_root.to_string_lossy().into_owned()),
        ("SGW_RACER_BIN", bin.to_string_lossy().into_owned()),
        ("RACER_GAME_DIR", root.join("game").to_string_lossy().into_owned()),
        ("SIM_RACING_DIR", root.join("sim").to_string_lossy().into_owned()),
        ("SGW_OFF", "1".into()),
    ].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    let win = shot::install(W, H);
    let seen: Rc<RefCell<Vec<LaunchSpec>>> = Default::default();
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.apply_plan(&plan.to_json());
    assert_eq!(d.couch_seats(), 2, "the launcher reads two seats here from the plan");
    let cars: Vec<String> = d.cars(&w).into_iter().map(|c| c.1).collect();
    let s2 = seen.clone();
    let app = App::new(d, w.clone(), base_env, root.clone(), None, Box::new(move |spec| {
        s2.borrow_mut().push(spec.clone());
        Ok(None)
    }));
    app.state.borrow().pad.pads.plug(STICK_A, "Same Stick");
    app.state.borrow().pad.pads.plug(STICK_B, "Same Stick");
    app.win.show().unwrap();
    shot::render(&win, W, H);
    step(&app, &win);
    step(&app, &win);
    let shots = std::env::var("RACER_SHOT_DIR").ok();
    let save = |name: &str| {
        if let Some(dir) = &shots {
            let mut v = format!("P6\n{W} {H}\n255\n").into_bytes();
            v.extend_from_slice(&shot::render(&win, W, H));
            std::fs::write(format!("{dir}/{name}.ppm"), v).unwrap();
        }
    };

    goto(&app, &win, STICK_B, "drive:car2");
    save("couch_car2");
    press(&app, &win, STICK_B, &["right"]);
    let car2 = app.state.borrow().drive.seat_car(&w, 1);
    assert_eq!(car2, cars[1], "the second stick moved its seat's car on one");
    goto(&app, &win, STICK_A, "drive:car");
    press(&app, &win, STICK_A, &["right", "right"]);
    assert_eq!(app.state.borrow().drive.player, cars[2]);
    assert_eq!(app.state.borrow().drive.seat_car(&w, 1), car2, "seat 2 keeps its own car");
    assert_eq!(app.win.global::<racer_launcher::ui::DriveState>().get_car2(), 1, "the field shows seat 2's car");
    for _ in 0..padlayer::PAGES.len() {
        if app.win.get_page() == "about" {
            break;
        }
        press(&app, &win, STICK_B, &["y"]);
    }
    assert_eq!(app.win.get_page(), "about", "the second stick opened About");
    let labels: Vec<String> = app.state.borrow().pad.c.dialog().map(|d| d.points.iter().map(|p| p.label.clone()).collect()).unwrap_or_default();
    assert!(labels.iter().any(|l| l == "Close"), "the About box's controls are the second stick's points: {labels:?}");
    save("couch_about");
    press(&app, &win, STICK_B, &["b"]);
    assert_ne!(app.win.get_page(), "about", "B on the second stick closed About");
    app.state.borrow_mut().drive.ai = 1;
    app.win.set_page("drive".into());
    app.win.global::<PadState>().set_scroll_y(0.0);
    step(&app, &win);
    step(&app, &win);
    goto(&app, &win, STICK_B, "drive:start");
    press(&app, &win, STICK_B, &["a"]);
    let specs = seen.borrow().clone();
    assert_eq!(specs.len(), 2, "A on Start (second stick) starts a racer per seat: {:?}", app.state.borrow().status);
    let seat_of = |dev: &str| plan.here().into_iter().find(|s| s.device == dev).cloned().unwrap();
    let (sa, sb) = (seat_of(STICK_A), seat_of(STICK_B));
    let (first, second) = if sa.index < sb.index { (&sa, &sb) } else { (&sb, &sa) };
    let (h, j) = (&specs[0].args, &specs[1].args);
    assert_eq!((opt(h, "--device"), opt(j, "--device")), (Some(first.device.as_str()), Some(second.device.as_str())), "each racer reads its seat's stick");
    assert_eq!((opt(h, "--monitor"), opt(j, "--monitor")), (Some(first.screen.to_string().as_str()), Some(second.screen.to_string().as_str())));
    assert!(opt(h, "--host").is_some() && opt(j, "--join").is_some_and(|a| a.starts_with("127.0.0.1:")), "seat 1 hosts, seat 2 joins on this computer");
    assert_ne!(opt(h, "--car"), opt(j, "--car"), "each seat drives the car it picked: {h:?} / {j:?}");
    assert_eq!((opt(h, "--seat"), opt(j, "--seat")), (Some("1"), Some("2")), "each racer knows its seat (its calibration, no other seat's stick)");
    let (n1, n2) = (opt(h, "--name").unwrap().to_string(), opt(j, "--name").unwrap().to_string());
    assert_eq!((n1.as_str(), n2.as_str()), (first.name.as_str(), second.name.as_str()), "{h:?} / {j:?}");
    assert_eq!((opt(h, "--colour"), opt(j, "--colour")), (Some(first.colour.as_str()), Some(second.colour.as_str())), "{h:?} / {j:?}");
    assert_ne!(opt(h, "--colour"), opt(j, "--colour"));
    assert!(opt(h, "--seat-colours").is_some_and(|c| c.split(',').count() == 2), "{h:?}");

    if std::env::var("RACER_COUCH_CAGE").ok().as_deref() != Some("1") {
        eprintln!("couch windows run SKIPPED: set RACER_COUCH_CAGE=1 (headless cage, two outputs)");
        return;
    }
    assert!(real.is_some(), "the windows run needs the racer built (cargo test -p racer --test couch -p racer_launcher --test couch_seats, or SGW_RACER_BIN)");
    cage_run(&root, &specs, &[first.device.clone(), second.device.clone()]);
}

fn cage_run(root: &Path, specs: &[LaunchSpec], devs: &[String]) {
    use racer_launcher::evdev::{event_bytes, EV_ABS, EV_SYN};
    let out = std::env::var("RACER_COUCH_OUT").map(PathBuf::from).unwrap_or_else(|_| root.join("out"));
    std::fs::create_dir_all(&out).unwrap();
    let mut list = String::new();
    for (k, (dev, xy)) in devs.iter().zip([0, 1023]).enumerate() {
        let f = root.join(format!("stick{}.events", k + 1));
        let mut b = Vec::new();
        for (t, c, v) in [(EV_ABS, 0, xy), (EV_ABS, 1, xy), (EV_SYN, 0, 0)] {
            b.extend_from_slice(&event_bytes(t, c, v));
        }
        std::fs::write(&f, b).unwrap();
        list.push_str(&format!("{dev}\tSame Stick\t{}\n", f.display()));
    }
    let pads = root.join("pads.txt");
    std::fs::write(&pads, list).unwrap();
    let q = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
    let mut sh = String::from("#!/bin/sh\n");
    for (k, s) in specs.iter().enumerate() {
        let n = k + 1;
        let _ = std::fs::remove_file(out.join(format!("seat{n}.png")));
        let mut env: Vec<String> = s.env.iter().map(|(a, b)| format!("{a}={}", q(b))).collect();
        for (a, b) in [
            ("RACER_TEST_PADS", pads.to_string_lossy().into_owned()),
            ("RACER_WINDOW_SHOT", out.join(format!("seat{n}.png")).to_string_lossy().into_owned()),
            ("RACER_WINDOW_SHOT_AFTER", "30".into()),
            ("RACER_WINDOW_SHOT_EXIT", "1".into()),
            ("RACER_VIEW_CACHE", root.join("cache").to_string_lossy().into_owned()),
            ("RACER_START_VIEW", "cockpit".into()),
            ("RACER_SEAT_LATE_FULLSCREEN", "1".into()),
            ("SGW_OFF", "1".into()),
        ] {
            env.push(format!("{a}={}", q(&b)));
        }
        let args: Vec<String> = s.args.iter().map(|a| q(a)).collect();
        sh.push_str(&format!("(cd {} && env {} {} {} > {} 2>&1) &\n", q(&s.cwd.to_string_lossy()), env.join(" "), q(&s.program), args.join(" "), q(&out.join(format!("seat{n}.log")).to_string_lossy())));
        if k == 0 {
            sh.push_str("sleep 3\n");
        }
    }
    sh.push_str("wait\n");
    let script = root.join("seats.sh");
    std::fs::write(&script, sh).unwrap();
    let status = std::process::Command::new("timeout")
        .args(["240", "cage", "--", "sh"]).arg(&script)
        .env_remove("WAYLAND_DISPLAY").env_remove("DISPLAY").env_remove("SGW_CHILD")
        .env("WLR_BACKENDS", "headless").env("WLR_RENDERER", "gles2").env("WLR_HEADLESS_OUTPUTS", "2")
        .stdout(std::fs::File::create(out.join("cage.log")).unwrap()).stderr(std::fs::File::create(out.join("cage.err")).unwrap())
        .status().expect("cage");
    let logs: Vec<String> = (1..=2).map(|n| std::fs::read_to_string(out.join(format!("seat{n}.log"))).unwrap_or_default()).collect();
    let tail = |l: &str| l.lines().filter(|x| x.starts_with("racer")).collect::<Vec<_>>().join("\n");
    assert!(status.success(), "cage: {status}\nseat 1:\n{}\nseat 2:\n{}", tail(&logs[0]), tail(&logs[1]));
    let mut bad: Vec<String> = vec![];
    let (mut asked, mut outputs, mut shot_sizes) = (vec![], vec![], vec![]);
    for (k, l) in logs.iter().enumerate() {
        let n = k + 1;
        match l.lines().find(|x| x.starts_with("racer: seat monitor ")).map(|x| x.split(": ").nth(2).unwrap_or("").split(" at ").next().unwrap_or("").to_string()) {
            Some(a) if !a.is_empty() && !a.starts_with("no monitors") => asked.push(a),
            _ => bad.push(format!("seat {n}: the game picked no output")),
        }
        let on = l.lines().find(|x| x.contains("is on output ")).map(|x| x.split("is on output ").nth(1).unwrap().to_string());
        match &on {
            Some(o) => outputs.push(o.split(',').next().unwrap().to_string()),
            None => bad.push(format!("seat {n}: the window system named no output for the window")),
        }
        match std::fs::read(out.join(format!("seat{n}.png"))) {
            Ok(png) if png.len() > 24 => {
                let dim = |o: usize| u32::from_be_bytes(png[o..o + 4].try_into().unwrap());
                let size = format!("{}x{}", dim(16), dim(20));
                shot_sizes.push((dim(16), dim(20)));
                eprintln!("seat {n}: window shot {} ({size}, {} bytes)", out.join(format!("seat{n}.png")).display(), png.len());
                if let Some(o) = &on { if !o.ends_with(&size) { bad.push(format!("seat {n}: shot {size} is not the window ({o})")); } }
                if png.len() < 50_000 { bad.push(format!("seat {n}: the shot is not a drawn frame ({} bytes)", png.len())); }
            }
            _ => bad.push(format!("seat {n}: no window shot")),
        }
        if !l.contains(&format!("this seat drives with {}", devs[k])) { bad.push(format!("seat {n} did not open its own stick")); }
        match l.lines().find(|x| x.contains("input at the window shot")) {
            Some(inp) => {
                let num = |key: &str| inp.split(key).nth(1).and_then(|r| r.split_whitespace().next()).and_then(|v| v.parse::<f64>().ok()).unwrap_or(f64::NAN);
                let (st, th, br) = (num("steer "), num("throttle "), num("brake "));
                eprintln!("seat {n}: {inp}");
                let ok = if k == 0 { st > 0.9 && th > br } else { st < -0.9 && br > th };
                if !ok { bad.push(format!("seat {n}'s car did not take its own stick: {inp}")); }
            }
            None => bad.push(format!("seat {n}: no input line")),
        }
    }
    eprintln!("couch windows run: the game asked for outputs {asked:?}; the window system put the windows on {outputs:?}");
    if asked.len() == 2 && asked[0] == asked[1] { bad.push(format!("both seats asked for one output: {asked:?}")); }
    let spans = shot_sizes.len() == 2 && shot_sizes.iter().all(|&(w, h)| w as f64 > 3.0 * h as f64);
    if outputs.len() == 2 && outputs[0] == outputs[1] {
        if spans {
            eprintln!("couch windows run: NOT PROVEN here: this window system put each window over both outputs ({shot_sizes:?}), so which output a window is on needs a desktop with two monitors");
        } else {
            bad.push(format!("both windows are on one output: {outputs:?}"));
        }
    }
    assert!(bad.is_empty(), "{}\nseat 1:\n{}\nseat 2:\n{}", bad.join("\n"), tail(&logs[0]), tail(&logs[1]));
    eprintln!("couch windows run: shots {} and {}", out.join("seat1.png").display(), out.join("seat2.png").display());
}

#[test]
fn each_seat_calibrates_from_its_own_controller() {
    unsafe { iq_common::test_support::scratch_home_once("racer_couch_seats") };
    use racer_launcher::calib::{CalPaths, JoyMap};
    use racer_launcher::evdev::DevClass;
    let dir = PathBuf::from(std::env::var("RACER_PAD_SCRATCH").unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().into_owned())).join(format!("couch_cal{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let p = CalPaths { conf: dir.join("joystick.conf"), profile_dir: dir.join("joystick_profiles"), builtin_dir: dir.join("controller_profiles") };
    let src = |p: &CalPaths, name: &str| p.resolve_rest(name, "", DevClass::Stick, &[0.0, 0.0]).1;
    JoyMap::default().save(&p.conf, &[("mode".into(), "profile".into()), ("label".into(), "Seat one's wheel".into())]).unwrap();
    assert!(src(&p.for_seat(1, "Some Stick"), "Some Stick").starts_with("saved profile"), "seat 1 keeps the launcher's profile");
    let s2 = src(&p.for_seat(2, "Other Stick"), "Other Stick");
    assert!(!s2.contains("saved profile") && !s2.contains("joystick.conf"), "seat 2 does not take seat 1's profile: {s2}");
    JoyMap::default().save(&p.conf, &[("device".into(), "Other Stick".into())]).unwrap();
    let own = src(&p.for_seat(2, "Other Stick"), "Other Stick");
    assert!(own == "joystick.conf" || own.contains("calibration of \"Other Stick\""), "the conf made on seat 2's own stick is its: {own}");
    let _ = std::fs::remove_dir_all(&dir);
}
