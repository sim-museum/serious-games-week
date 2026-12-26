// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use bob_screens::app::{refresh, App, ScreenWindow, AIDS_USED};
use bob_screens::proto::{sample, ScreenData};
use bob_screens::shot;
use slint::{ComponentHandle, Model};

#[test]
fn no_live_strip_in_flight_and_the_debrief_lists_the_aids_used() {
    let (w, h) = (1200, 800);
    let sw = shot::install(w, h);
    let x = std::env::temp_dir().join(format!("bobs_aids_{}", std::process::id()));
    std::fs::create_dir_all(&x).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&x);
        std::env::set_var("XDG_CONFIG_HOME", &x);
    }
    let strip = bob_screens::launch::aid_strip_path(&x.join("sgw-bob-screens-1.sock"));
    std::fs::write(&strip, "Host\t150,150,150\t\t0\nBob\t90,170,235\t\t0\nCy\t60,170,90\t\t0\nreport\tBob: padlock in 41 of 300 seconds (14%)\nreport\tCy: not told (an older version) throughout (300 seconds)\n").unwrap();
    let win = ScreenWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().unwrap();
    let mut a = App::new(-1);
    a.aid_strip = Some(strip.clone());
    a.show(1, ScreenData::parse("orders", &sample("orders").unwrap()).unwrap());
    refresh(&win, &mut a);
    assert_eq!(win.get_aid_rows().row_count(), 0, "no live aids strip while the flight runs (PO 12-20)");
    let rgb = shot::render(&sw, w, h);
    if let Ok(d) = std::env::var("AIDS_SHOT_DIR") {
        shot::write_png(&rgb, w, h, &format!("{d}/flight_screens_no_live_aids.png")).unwrap();
    }
    a.show(2, ScreenData::parse("debrief", &sample("debrief").unwrap()).unwrap());
    refresh(&win, &mut a);
    assert_eq!(win.get_aid_title(), AIDS_USED);
    let rows: Vec<String> = win.get_aid_rows().iter().map(|r| format!("{}: {}", r.name, r.text)).collect();
    assert_eq!(rows, ["Bob: padlock in 41 of 300 seconds (14%)", "Cy: not told (an older version) throughout (300 seconds)"]);
    assert_eq!(win.get_aid_rows().row_data(0).unwrap().colour, slint::Color::from_rgb_u8(90, 170, 235));
    let rgb = shot::render(&sw, w, h);
    if let Ok(d) = std::env::var("AIDS_SHOT_DIR") {
        shot::write_png(&rgb, w, h, &format!("{d}/flight_screens_debrief_aids_used.png")).unwrap();
    }
    let mut b = App::new(-1);
    b.show(1, ScreenData::parse("orders", &sample("orders").unwrap()).unwrap());
    refresh(&win, &mut b);
    assert_eq!(win.get_aid_rows().row_count(), 0);
    b.show(2, ScreenData::parse("debrief", &sample("debrief").unwrap()).unwrap());
    refresh(&win, &mut b);
    assert_eq!(win.get_aid_rows().row_count(), 0);
    let _ = std::fs::remove_dir_all(&x);
}
