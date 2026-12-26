// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

use racer_launcher::model::{Drive, World};
use racer_launcher::padlayer;
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::{App, PadState};
use slint::ComponentHandle;

#[test]
fn start_is_in_view_on_the_drive_screen_without_scrolling() {
    let tmp = std::path::PathBuf::from(std::env::var("RACER_PAD_SCRATCH").unwrap_or_else(|_| std::env::temp_dir().join("racer_start_scratch").to_string_lossy().into_owned())).join(format!("{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("HOME", &tmp); std::env::set_var("XDG_CONFIG_HOME", &tmp);
        std::env::set_var("SIM_RACING_DIR", tmp.join("sr"));
        std::env::set_var("JM_TELEMETRY_PORT", "0");
    }
    let (w, h) = (1100u32, 760u32);
    let win = shot::install(w, h);
    let world = World::default();
    let d = Drive::load(Store::default(), &world);
    let app = App::new(d, world, BTreeMap::new(), tmp.clone(), None, Box::new(|_| Ok(None)));
    app.win.show().unwrap();
    for scale in [1.0f32, 1.5] {
        app.win.set_ui_scale(scale);
        app.win.set_page("drive".into());
        app.win.global::<PadState>().set_scroll_y(0.0);
        for _ in 0..3 {
            shot::render(&win, w, h);
            padlayer::tick(&app.state, &app.win);
        }
        let rgb = shot::render(&win, w, h);
        if let Ok(dir) = std::env::var("RACER_SHOT_DIR") {
            let mut v = format!("P6\n{w} {h}\n255\n").into_bytes();
            v.extend_from_slice(&rgb);
            std::fs::write(format!("{dir}/drive_{}.ppm", (scale * 100.0) as u32), v).unwrap();
        }
        let s = app.state.borrow();
        let bar_top = s.pad.c.top;
        for id in ["drive:start", "drive:stop"] {
            let r = s.pad.c.spots[id].rect;
            assert!(r.x >= 0 && r.y >= bar_top && r.x + r.w <= s.pad.c.size.0 && r.y + r.h <= s.pad.c.size.1 - app.win.get_bottom_bar_height().round() as i32, "{id} fully inside the window at {scale}: {r:?} size {:?}", s.pad.c.size);
        }
        assert_eq!(app.win.global::<PadState>().get_scroll_y(), 0.0, "no scrolling needed at {scale}");
        let r = s.pad.c.spots["drive:start"].rect;
        assert!(s.pad.c.visible_points().iter().any(|p| p.id == "drive:start"), "Start is a visible pad point at {scale}: {r:?}");
    }
}
