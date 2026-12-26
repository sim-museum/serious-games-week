// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::charts::scene_of;
use racer_launcher::dashmodel::DashModel;
use racer_launcher::dashview::View;
use racer_launcher::shot;
use racer_launcher::ui::{DashState, DashWindow};
use slint::ComponentHandle;

#[test]
fn the_telemetry_window_follows_the_text_size() {
    let (w, h) = (1024u32, 800u32);
    let win = shot::install(w, h);
    let dw = DashWindow::new().unwrap();
    dw.show().unwrap();
    let m = DashModel::new();
    let (p, _) = View::new(&m, 1024.0, 768.0, true).paint();
    let g = dw.global::<DashState>();
    g.set_scene(scene_of(&p));
    g.set_status("nurburgring \u{b7} lotus \u{b7} 0 samples \u{b7} the session ended".into());
    let mut last = vec![];
    for (name, s) in [("80", 0.8f32), ("100", 1.0), ("140", 1.4)] {
        dw.set_ui_scale(s);
        let rgb = shot::render(&win, w, h);
        assert!(shot::busyness(&rgb).0 > 60, "{name}");
        assert!(rgb != last, "the status line changes size");
        if let Ok(dir) = std::env::var("RACER_SHOT_DIR") {
            let mut v = format!("P6\n{w} {h}\n255\n").into_bytes();
            v.extend_from_slice(&rgb);
            std::fs::write(format!("{dir}/scale_dashwin_{name}.ppm"), v).unwrap();
        }
        last = rgb;
    }
}
