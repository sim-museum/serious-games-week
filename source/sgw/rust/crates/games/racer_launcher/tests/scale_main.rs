// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::{Store, conf_path};
use racer_launcher::shot;
use racer_launcher::ui::App;
use slint::ComponentHandle;

#[test]
fn the_text_size_steps_persists_and_every_page_is_drawn() {
    let tmp = std::env::temp_dir().join(format!("racer_scale_{}", std::process::id()));
    unsafe {
        std::env::set_var("HOME", &tmp); std::env::set_var("XDG_CONFIG_HOME", &tmp);
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
        std::env::set_var("RACER_TEXT_JULIA", "1");
    }
    assert!(conf_path().starts_with(&tmp), "the conf is under the scratch dir: {:?}", conf_path());
    let (w, h) = (1100u32, 760u32);
    let win = shot::install(w, h);
    let world = World::default();
    let d = Drive::load(Store::default(), &world);
    let app = App::new(d, world, BTreeMap::new(), std::env::temp_dir(), Some(conf_path()), Box::new(|_| Ok(None)));
    app.wire_settings();
    app.win.show().unwrap();
    let draw = || { let mut rgb = vec![]; for _ in 0..6 { rgb = shot::render(&win, w, h); std::thread::sleep(std::time::Duration::from_millis(60)); } rgb };
    let save = |name: &str, rgb: &[u8]| {
        if let Ok(dir) = std::env::var("RACER_SHOT_DIR") {
            let mut v = format!("P6\n{w} {h}\n255\n").into_bytes();
            v.extend_from_slice(rgb);
            std::fs::write(format!("{dir}/{name}.ppm"), v).unwrap();
        }
    };
    assert!((app.win.get_ui_scale() - 1.0).abs() < 1e-6);
    app.win.invoke_text_size(-1);
    app.win.invoke_text_size(-1);
    assert!((app.win.get_ui_scale() - 0.8).abs() < 1e-6 && app.win.get_scale_text() == "80%");
    app.win.invoke_text_size(-1);
    assert!((app.win.get_ui_scale() - 0.8).abs() < 1e-6, "80 % is the floor");
    let conf = std::fs::read_to_string(conf_path()).unwrap();
    assert!(conf.contains("text_scale=0.8"), "kept in the launcher's conf: {conf}");
    let mut shots = vec![];
    for (name, steps, want) in [("80", 0, 0.8), ("100", 2, 1.0), ("140", 4, 1.4)] {
        for _ in 0..steps { app.win.invoke_text_size(1); }
        assert!((app.win.get_ui_scale() - want).abs() < 1e-6, "{name}: {}", app.win.get_ui_scale());
        for page in ["drive", "dash", "settings"] {
            app.win.set_page(page.into());
            let rgb = draw();
            let (colours, share) = shot::busyness(&rgb);
            assert!(colours > 8 && share > 0.02, "{page} at {name}: {colours} {share}");
            save(&format!("scale_{page}_{name}"), &rgb);
            shots.push(rgb);
        }
    }
    for _ in 0..8 { app.win.invoke_text_size(1); }
    assert!((app.win.get_ui_scale() - 1.6).abs() < 1e-6, "160 % is the ceiling");
    app.win.invoke_text_size(0);
    assert!((app.win.get_ui_scale() - 1.0).abs() < 1e-6);
    assert!(shots[0] != shots[3], "the picture follows the text size");
    let _ = std::fs::remove_dir_all(&tmp);
}
