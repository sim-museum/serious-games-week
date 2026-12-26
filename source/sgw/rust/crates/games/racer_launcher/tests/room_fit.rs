// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use i_slint_backend_testing::ElementHandle;
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::App;
use slint::platform::WindowEvent;
use slint::{ComponentHandle, PhysicalSize};

fn write_png(name: &str, rgb: &[u8], w: u32, h: u32) {
    let Ok(dir) = std::env::var("ROOM_FIT_SHOTS") else { return };
    let file = std::fs::File::create(format!("{dir}/{name}.png")).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(rgb).unwrap();
}

#[test]
fn the_rooms_buttons_are_in_sight_at_every_size() {
    unsafe { iq_common::test_support::scratch_home_once("racer_room_fit") };
    let d = std::env::temp_dir().join(format!("racer_roomfit_{}", std::process::id()));
    unsafe { std::env::set_var("SIM_RACING_DIR", d.join("files")) };
    let base: BTreeMap<String, String> = [("SGW_ROOT", "/nonexistent-sgw-root".to_string()), ("SGW_RACER_BIN", "/bin/true".into()), ("RACER_GAME_DIR", d.display().to_string()), ("HOME", d.display().to_string())]
        .into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    let bport = std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    unsafe { std::env::set_var("SGW_BEACON_PORT", bport.to_string()) };
    let win = shot::install(800, 600);
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let w = World::default();
    let mut drive = Drive::load(Store::default(), &w);
    let nets: Vec<String> = (1..8).map(|k| format!(r#"{{"index":{k},"kind":"net","name":""}}"#)).collect();
    drive.apply_plan(&format!(r#"{{"game":"racer","mode":"host","name":"Ann","colour":"orange","port":{port},"seats":[{{"index":0,"kind":"here","name":"Ann","colour":"orange"}},{}]}}"#, nets.join(",")));
    let app = App::new(drive, w, base, std::env::temp_dir(), None, Box::new(|_| Ok(None)));
    app.win.show().unwrap();
    let rows = |a: &App| slint::Model::row_count(&app_rows(a));
    fn app_rows(a: &App) -> slint::ModelRc<racer_launcher::ui::RoomRow> { a.win.get_room_rows() }
    let t = Instant::now();
    while rows(&app) < 8 && t.elapsed() < Duration::from_secs(5) {
        slint::platform::update_timers_and_animations();
        shot::render(&win, 800, 600);
        std::thread::sleep(Duration::from_millis(40));
    }
    assert_eq!(rows(&app), 8, "a row per grid slot");
    assert_eq!(app.win.get_page(), "room");
    let mut h = racer_net::room::Hello { id: 77, drivers: vec![racer_net::room::Driver { name: "Cy".into(), ..Default::default() }], ..Default::default() };
    h.watch = true;
    let mut cy = racer_net::room::RoomProbe::open("127.0.0.1", port, &racer_net::Config::default(), h).unwrap();
    let watching = |a: &App| slint::Model::iter(&app_rows(a)).any(|r| r.seat.as_str() == "Watching" && r.who.contains("Cy"));
    let t = Instant::now();
    while !watching(&app) && t.elapsed() < Duration::from_secs(6) {
        cy.tick();
        slint::platform::update_timers_and_animations();
        shot::render(&win, 800, 600);
        std::thread::sleep(Duration::from_millis(40));
    }
    assert!(watching(&app), "the watcher's row: {:?}", slint::Model::iter(&app_rows(&app)).map(|r| (r.seat.to_string(), r.who.to_string())).collect::<Vec<_>>());
    assert_eq!(rows(&app), 9, "eight grid slots and the watcher's row");
    assert_eq!(app.win.get_room_watch_rule(), 1, "the host's Watchers allowed box, ticked");
    let labels = ["Race settings", "Calibrate controller", "Start Game", "Cancel"];
    for (pw, ph, scale) in [(800u32, 600u32, 1.0f32), (840, 520, 1.0), (1280, 720, 1.0), (1280, 720, 1.5), (1600, 1200, 1.0)] {
        win.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: scale });
        win.set_size(PhysicalSize::new(pw, ph));
        let mut rgb = vec![];
        for _ in 0..4 {
            cy.tick();
            slint::platform::update_timers_and_animations();
            rgb = shot::render(&win, pw, ph);
            std::thread::sleep(Duration::from_millis(30));
        }
        let name = format!("room_fit_{pw}x{ph}{}", if scale > 1.0 { "_large" } else { "" });
        write_png(&name, &rgb, pw, ph);
        let (lw, lh) = (pw as f32 / scale, ph as f32 / scale);
        let boxes: Vec<(&str, f32, f32, f32, f32)> = labels.iter().map(|l| {
            let e = ElementHandle::find_by_accessible_label(&app.win, l).next().unwrap_or_else(|| panic!("{name}: no button {l}"));
            let (p, s) = (e.absolute_position(), e.size());
            (*l, p.x, p.y, s.width, s.height)
        }).collect();
        for (l, x, y, bw, bh) in &boxes {
            assert!(*x >= 0.0 && *y >= 0.0 && x + bw <= lw + 0.5 && y + bh <= lh + 0.5, "{name}: {l} inside the {lw}x{lh} window: {boxes:?}");
            assert!(*bh >= 20.0 && *bw >= 40.0, "{name}: {l} drawn whole: {boxes:?}");
        }
        let y0 = boxes[0].2;
        assert!(boxes.iter().all(|b| (b.2 - y0).abs() < 0.5), "{name}: one row: {boxes:?}");
    }
}
