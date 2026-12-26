// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

use iq_sgwplay::seats::{default_plan, Rules};
use racer_launcher::launch::LaunchSpec;
use racer_launcher::model::{Drive, World};
use racer_launcher::padlayer;
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, DriveState, PadState};
use slint::{ComponentHandle, Model};

type Win = Rc<slint::platform::software_renderer::MinimalSoftwareWindow>;
const PAD: &str = "gilrs:7";

fn size() -> (u32, u32) {
    std::env::var("RACER_NAME_SHOT_SIZE").ok().and_then(|s| { let (a, b) = s.split_once('x')?; Some((a.parse().ok()?, b.parse().ok()?)) }).unwrap_or((1100, 760))
}

fn step(app: &App, win: &Win) {
    let (w, h) = size();
    padlayer::tick(&app.state, &app.win);
    shot::render(win, w, h);
}

fn press(app: &App, win: &Win, names: &[&str]) {
    for n in names {
        app.state.borrow().pad.pads.press(PAD, n);
        step(app, win);
        step(app, win);
    }
}

fn focus(app: &App) -> Option<String> {
    app.state.borrow().pad.d.focus.id.clone()
}

fn goto(app: &App, win: &Win, id: &str) {
    for _ in 0..160 {
        match focus(app) {
            Some(c) if c == id => return,
            None => press(app, win, &["down"]),
            Some(_) => press(app, win, &["rb"]),
        }
    }
    panic!("the pad could not reach {id}; focus {:?}", focus(app));
}

#[test]
fn single_player_start_asks_for_a_name_and_a_colour_then_races() {
    let (w, h) = size();
    let root = PathBuf::from(std::env::var("RACER_PAD_SCRATCH").unwrap_or_else(|_| std::env::temp_dir().join("racer_name_entry").to_string_lossy().into_owned())).join(format!("n{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for d in ["cfg", "sim", "game"] {
        std::fs::create_dir_all(root.join(d)).unwrap();
    }
    let real_root = std::env::var("SGW_ROOT").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("sgw"));
    unsafe {
        std::env::set_var("HOME", &root);
        std::env::set_var("XDG_CONFIG_HOME", root.join("cfg"));
        std::env::set_var("SIM_RACING_DIR", root.join("sim"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
    }
    let stub = root.join("racer");
    std::fs::write(&stub, "#!/bin/sh\nexit 0\n").unwrap();
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let sgw_root = root.join("sgwroot");
    std::fs::create_dir_all(&sgw_root).unwrap();
    std::os::unix::fs::symlink(real_root.join("SAT"), sgw_root.join("SAT")).unwrap();
    let base_env: BTreeMap<String, String> = [
        ("SGW_ROOT", sgw_root.to_string_lossy().into_owned()),
        ("SGW_RACER_BIN", stub.to_string_lossy().into_owned()),
        ("RACER_GAME_DIR", root.join("game").to_string_lossy().into_owned()),
        ("SIM_RACING_DIR", root.join("sim").to_string_lossy().into_owned()),
        ("SGW_OFF", "1".into()),
    ].into_iter().map(|(k, v)| (k.to_string(), v)).collect();

    let rules = iq_sgwplay::seats::require_names(Rules { max_here: 2, ..Rules::new("racer", "Sim Racing", &["Car 1", "Car 2", "Car 3", "Car 4"], 47700) });
    let plan = default_plan(&rules);
    let win = shot::install(w, h);
    let seen: Rc<RefCell<Vec<LaunchSpec>>> = Default::default();
    let world = World::default();
    let mut d = Drive::load( { let mut s = Store::default(); s.set("session/track", 0); s.set("session/mode", 0); s }, &world);
    d.apply_plan(&plan.to_json());
    let s2 = seen.clone();
    let app = App::new(d, world, base_env, root.clone(), None, Box::new(move |spec| {
        s2.borrow_mut().push(spec.clone());
        Ok(None)
    }));
    app.state.borrow().pad.pads.plug(PAD, "Test Pad");
    app.win.show().unwrap();
    step(&app, &win);
    step(&app, &win);
    let shots = std::env::var("RACER_SHOT_DIR").ok();
    let save = |name: &str| {
        if let Some(dir) = &shots {
            let mut v = format!("P6\n{w} {h}\n255\n").into_bytes();
            v.extend_from_slice(&shot::render(&win, w, h));
            std::fs::write(format!("{dir}/{name}_{w}x{h}.ppm"), v).unwrap();
        }
    };
    let ds = app.win.global::<DriveState>();

    assert!(ds.get_ask_names(), "the Drive screen asks for the names");
    assert_eq!(ds.get_player_who().iter().map(|s| s.to_string()).collect::<Vec<_>>(), ["Car 1"]);
    assert_eq!(ds.get_player_states().iter().collect::<Vec<i32>>(), [1 | 2 | 4], "Car 1's box is the one to fill: no name, no colour");
    assert_eq!(ds.get_player_given_words().iter().map(|s| s.to_string()).collect::<Vec<_>>(), ["No colour yet"]);
    {
        let s = app.state.borrow();
        let ids: Vec<String> = s.pad.c.visible_points().iter().map(|p| p.id.clone()).collect();
        for id in ["drive:pname:0", "drive:pcolour:0:0", "drive:pcolour:0:6", "drive:key:A", "drive:key:rubout", "drive:start"] {
            assert!(ids.iter().any(|i| i == id), "{id} is on screen for the pad: {ids:?}");
        }
    }
    let why = ds.get_start_why().to_string();
    assert!(why.contains("Car 1") && why.contains("highlighted box") && !why.contains("A player"), "{why}");
    assert!(why.contains("Choose a colour for Car 1") && !why.contains("Click"), "the colour words fit the pad as well: {why}");
    save("names_asked");
    goto(&app, &win, "drive:start");
    press(&app, &win, &["a"]);
    assert!(seen.borrow().is_empty(), "no race without a name");

    for k in ["A", "N", "N"] {
        goto(&app, &win, &format!("drive:key:{k}"));
        press(&app, &win, &["a"]);
    }
    assert_eq!(ds.get_player_names().iter().map(|s| s.to_string()).collect::<Vec<_>>(), ["Ann"]);
    assert!(app.win.global::<PadState>().get_pad_in_use(), "the screen's words name the pad, the controller in use");
    assert!(ds.get_start_why().contains("Choose a colour for Ann"), "{}", ds.get_start_why());
    goto(&app, &win, "drive:pcolour:0:1");
    press(&app, &win, &["a"]);
    assert_eq!(ds.get_player_given_words().iter().map(|s| s.to_string()).collect::<Vec<_>>(), ["Sky blue"]);
    assert_eq!(ds.get_player_colours().iter().take(7).collect::<Vec<i32>>(), [0, 1, 0, 0, 0, 0, 0], "sky blue is ringed");
    assert_eq!(ds.get_start_why(), "", "nothing stops Start now");
    assert!(!ds.get_status().contains("highlighted"), "the refused Start's old words are gone: {}", ds.get_status());
    save("names_filled");
    goto(&app, &win, "drive:start");
    press(&app, &win, &["a"]);
    let seen = seen.borrow();
    assert_eq!(seen.len(), 1, "Start starts the race");
    let a = &seen[0].args;
    let opt = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned();
    assert_eq!(opt("--name").as_deref(), Some("Ann"), "{a:?}");
    assert_eq!(opt("--colour").as_deref(), Some("sky"), "{a:?}");
    assert_eq!(iq_sgwplay::me::colour_of("ann"), "sky", "PO 12-21: Ann's own colour is remembered for next time");
}
