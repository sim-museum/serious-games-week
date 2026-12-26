// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod bridge;
pub mod cameras;
pub mod datapack;
pub mod desktop;
pub mod spawn;
pub mod client;
pub mod doctor;
pub mod help;
pub mod netcheck;
pub mod ports;
pub mod ht_box;
pub mod ht_firmware;
pub mod shot;
pub mod suite_lobby;
pub mod week;
pub mod weekpad;

use slint::ComponentHandle;

pub fn run_shot(path: &str) -> i32 {
    let (w, h) = std::env::var("SGW_SHOT_SIZE")
        .ok()
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .unwrap_or((1120u32, 620u32));
    let sw = shot::install(w, h);
    if let Some(f) = std::env::var("SGW_SHOT_SCALE").ok().and_then(|v| v.parse::<f32>().ok()) {
        sw.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: f });
    }
    let wk = week::Week::new(Box::new(week::ProcessSpawner), std::path::PathBuf::from("sgw"), week::current_root());
    let pads = iq_sgwplay::pads::SharedPads::new();
    let devices = std::env::var("SGW_SHOT_DEVICES").unwrap_or_default();
    for d in devices.split(',').map(str::trim).filter(|d| !d.is_empty()) {
        if let Some((id, desc)) = shot_device(d) {
            pads.plug_desc(id, desc);
        }
    }
    let (menu, _t, ctl) = week::build_menu_with(wk, Box::new(pads.clone()), false);
    ctl.pump();
    if let Some(i) = std::env::var("SGW_SHOT_LOBBY").ok().and_then(|v| week::day_index(&v)) {
        ctl.open_lobby(i);
    }
    if std::env::var_os("SGW_SHOT_LOBBY").is_some() && std::env::var_os("SGW_SHOT_MODE").is_some() {
        ctl.shot_lobby();
    }
    if let Ok(steps) = std::env::var("SGW_SHOT_SETUP") {
        ctl.shot_setup(&steps);
    }
    if let Some(i) = std::env::var("SGW_SHOT_SOLO").ok().and_then(|v| week::day_index(&v)) {
        ctl.open(i);
        ctl.choice_pick(0);
    }
    if let Some((id, _)) = std::env::var("SGW_SHOT_PRESS").ok().and_then(|d| shot_device(&d)) {
        pads.press(id, "a");
        ctl.pump();
    }
    if let Ok(keys) = std::env::var("SGW_SHOT_BOARD") {
        ctl.shot_board(&keys);
    }
    if let Some(i) = std::env::var("SGW_SHOT_CHOICE").ok().and_then(|v| week::day_index(&v)) {
        ctl.open(i);
    }
    if std::env::var_os("SGW_SHOT_ABOUT").is_some() {
        menu.set_about_open(true);
    }
    let tab = std::env::var("SGW_SHOT_SETTINGS").ok().or_else(|| std::env::var_os("SGW_SHOT_HT").map(|_| "ht".into()));
    if let Some(t) = tab {
        menu.set_gs_tab(if t == "ht" { ht_box::HT_TAB } else { 0 });
        menu.set_gs_open(true);
        menu.invoke_gs_opened();
        if let Ok(n) = std::env::var("SGW_SHOT_HT_NOTE") {
            menu.set_ht_note(n.into());
        }
    }
    if std::env::var_os("SGW_SHOT_PAD").is_some() {
        menu.set_pad_hint(week::PAD_HINT.into());
    }
    menu.window().set_size(slint::PhysicalSize::new(w, h));
    menu.show().expect("show");
    let (mut w, mut h) = (w, h);
    if let Some(z) = std::env::var("SGW_SHOT_ZOOM").ok().and_then(|v| v.parse::<f32>().ok()) {
        let mut tz = iq_ui::textzoom::TextZoom::load("week", (1.0, 1.0));
        tz.zoom = z;
        let win = menu.window();
        let logical = win.size().to_logical(win.scale_factor());
        tz.apply(win);
        let f = win.scale_factor();
        (w, h) = ((logical.width * f).round() as u32, (logical.height * f).round() as u32);
        win.set_size(slint::PhysicalSize::new(w, h));
    }
    match shot::render_png(&sw, w, h, path) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("sgw: {e}");
            1
        }
    }
}

pub fn shot_device(name: &str) -> Option<(&'static str, iq_pad::kind::DeviceDesc)> {
    use iq_pad::kind::{DeviceDesc, parse_bitmap};
    Some(match name {
        "pad" => ("gilrs:0", DeviceDesc { name: "Microsoft X-Box 360 pad".into(), vendor: Some(0x045e), product: Some(0x028e), axes: parse_bitmap("3003f", 64), buttons: parse_bitmap("7cdb000000000000 0 0 0 0", 64), sdl_mapping: true }),
        "stick" => ("gilrs:1", DeviceDesc { name: "Logitech Logitech Extreme 3D".into(), vendor: Some(0x046d), product: Some(0xc215), axes: vec![0, 1, 5, 6, 16, 17], buttons: (0x120..0x12c).collect(), sdl_mapping: false }),
        "wheel" => ("gilrs:2", DeviceDesc { name: "Logitech G29 Driving Force Racing Wheel".into(), vendor: Some(0x046d), product: Some(0xc24f), axes: vec![0, 1, 2, 5, 16, 17], buttons: (0x120..0x12f).collect(), sdl_mapping: false }),
        _ => return None,
    })
}

pub fn run_menu() -> i32 {
    if let Ok(p) = std::env::var("SGW_SHOT") {
        return run_shot(&p);
    }
    let exe = std::env::current_exe().unwrap_or_else(|_| "sgw".into());
    let (menu, _timer) = week::build_menu(week::Week::new(Box::new(week::ProcessSpawner), exe, week::current_root()));
    iq_ui::app_id();
    if std::env::var_os("SGW_SMOKE").is_some() {
        let t = slint::Timer::default();
        t.start(slint::TimerMode::SingleShot, std::time::Duration::from_secs(2), || {
            let _ = slint::quit_event_loop();
        });
        menu.run().expect("run");
        println!("sgw: smoke ok");
        return 0;
    }
    menu.run().expect("run");
    let _ = iq_sgwplay::headtracker::stop(&iq_sgwplay::headtracker::Env::from_env());
    0
}
