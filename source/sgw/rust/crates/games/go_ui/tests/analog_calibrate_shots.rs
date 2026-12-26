// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "support/analog_board.rs"]
mod board;
#[path = "support/analog_cam.rs"]
mod cam;

use board::*;
use cam::*;
use iq_ui::analog_ui::Page;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{PhysicalSize, Rgb8Pixel, SharedPixelBuffer};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

struct ShotPlatform(Rc<MinimalSoftwareWindow>);

impl Platform for ShotPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

thread_local!(static WIN: Rc<MinimalSoftwareWindow> = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer));

fn out() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("analog_calibrate_shots")
}

pub fn home() -> PathBuf {
    out().join("home")
}

pub fn backend() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe {
        iq_common::test_support::isolate_home(&home());
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var(go_ui::analog_live::DEVICES_ENV, "");
        let w = WIN.with(|w| w.clone());
        slint::platform::set_platform(Box::new(ShotPlatform(w))).unwrap();
    });
}

fn shot(name: &str) {
    let (w, h) = (960u32, 720u32);
    let path: &Path = &out().join(format!("{name}.png"));
    WIN.with(|win| {
        win.set_size(PhysicalSize::new(w, h));
        let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(w, h);
        for _ in 0..3 {
            slint::platform::update_timers_and_animations();
            win.request_redraw();
            win.draw_if_needed(|r| {
                r.render(buf.make_mut_slice(), w as usize);
            });
        }
        let img = iq_vision::Rgb { width: w as usize, height: h as usize, data: buf.as_bytes().to_vec() };
        std::fs::write(path, img.to_png()).unwrap();
    });
}

#[test]
fn pictures_of_the_camera_calibrate_and_go_pages() {
    let _ = std::fs::remove_dir_all(out());
    std::fs::create_dir_all(out()).unwrap();
    backend();
    let (t, cam) = open("shots", Feed::Moving);
    shot("1_camera_moving");
    t.table().press("tab:calibrate");
    shot("2_calibrate_moving_warning");
    cam.set(Feed::Noisy);
    for _ in 0..8 {
        t.table().tick();
    }
    let (pw, ph) = ((px(9) * 16 / 9) as f64, px(9) as f64);
    let c = wide_corners();
    t.table().mark(c[0].x / pw, c[0].y / ph);
    t.table().mark(c[1].x / pw, c[1].y / ph);
    shot("3_calibrate_two_corners");
    t.table().mark(c[2].x / pw, c[2].y / ph);
    t.table().mark(c[3].x / pw, c[3].y / ph);
    shot("4_calibrate_four_corners_9x9_lines");
    t.press("othersize");
    shot("5_calibrate_other_board_size");
    t.table().press("accept");
    t.table().show_page(Page::Game);
    t.press("opponent");
    shot("5b_go_ready_against_the_computer");
    t.press("opponent");
    t.press("opponent");
    t.press("start");
    cam.set(Feed::Moving);
    poll_until(&t, Duration::from_millis(400), |_| false);
    t.table().show_page(Page::Game);
    shot("6_go_looking_moving");
    t.set_learn_timeout(Duration::from_millis(100));
    poll_until(&t, Duration::from_secs(5), |t| t.timed_out());
    shot("7_go_timed_out");
    cam.set(Feed::Noisy);
    t.set_learn_timeout(go_ui::analog_live::LEARN_TIMEOUT);
    t.press("relook");
    assert!(poll_until(&t, Duration::from_secs(60), |t| t.playing()), "{}", t.game_page().1);
    shot("8_go_learned");
    t.close();
    eprintln!("pictures in {}", out().display());
}
