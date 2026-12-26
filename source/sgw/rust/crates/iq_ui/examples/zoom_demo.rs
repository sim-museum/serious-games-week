// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::ComponentHandle;

fn main() {
    let win = iq_ui::ZoomDemo::new().expect("window");
    let _state = iq_ui::demo::wire(&win);
    win.on_clicked_a(|| println!("button A"));
    win.on_clicked_b(|| println!("button B"));
    win.on_board_clicked(|f, r| println!("board square {f},{r}"));
    if std::env::var_os("SGW_SMOKE").is_some() {
        let t = slint::Timer::default();
        t.start(slint::TimerMode::SingleShot, std::time::Duration::from_secs(2), || {
            let _ = slint::quit_event_loop();
        });
        win.run().expect("run");
        println!("zoom_demo: smoke ok");
        return;
    }
    win.run().expect("run");
}
