// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/analog_board.rs"]
mod board;

use board::*;
use iq_ui::analog_ui::Page;
use iq_vision::camera::{Camera, SyntheticCamera};
use iq_vision::Rgb;
use kramnik_ui::analog_live::LiveDeps;
use kramnik_ui::App;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{PhysicalSize, Rgb8Pixel, SharedPixelBuffer};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct ShotPlatform(Rc<MinimalSoftwareWindow>);

impl Platform for ShotPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

thread_local!(static WIN: Rc<MinimalSoftwareWindow> = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer));

fn out() -> PathBuf {
    std::env::var_os("TABLECAM_SHOTS").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("tablecam_shots"))
}

fn home() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("tablecam_shots_home")
}

fn shot(name: &str) {
    let (w, h) = (1200u32, 800u32);
    let path: &Path = &out().join(format!("chess_{name}.png"));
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
        let img = Rgb { width: w as usize, height: h as usize, data: buf.as_bytes().to_vec() };
        std::fs::write(path, img.to_png()).unwrap();
    });
}

fn pump_until(a: &mut App, what: &str, mut done: impl FnMut(&App) -> bool) {
    let end = Instant::now() + Duration::from_secs(120);
    while !done(a) {
        let page = a.analog.as_ref().map(|t| t.game_page().1).unwrap_or_default();
        assert!(Instant::now() < end, "timed out waiting for {what}; the page says: {page}");
        a.pump();
        std::thread::sleep(Duration::from_millis(4));
    }
}

#[test]
fn pictures_of_the_chess_table_camera_pages() {
    let _ = std::fs::remove_dir_all(home());
    std::fs::create_dir_all(out()).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&home());
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_SCREENS", "1");
    }
    WIN.with(|w| slint::platform::set_platform(Box::new(ShotPlatform(w.clone()))).unwrap());
    let dir = home().join("case");
    std::fs::create_dir_all(dir.join("proc")).unwrap();
    let mut real = Real::new();
    let pic = Arc::new(Mutex::new(render(&real.ids, 0, &Spoil::default())));
    let p2 = pic.clone();
    let deps = LiveDeps {
        devices: vec![dir.join("video0")],
        proc_root: dir.join("proc"),
        tracker_home: Some(dir.join("tracker")),
        calibration_path: Some(dir.join("config/sgw/analog_table.toml")),
        pictures_path: Some(dir.join("config/sgw/pictures.toml")),
        game_folder: Some(dir.join("Kramnik Chess")),
        open: Box::new(move |_p: &Path| {
            let p3 = p2.clone();
            Ok(Box::new(SyntheticCamera::new(PX, PX, move |_| Some(p3.lock().unwrap().clone()))) as Box<dyn Camera>)
        }),
        board_mm: 8.0 * SQ,
        camera_height_mm: CAM_H,
        steady_frames: 2,
        read_every: Duration::ZERO,
    };
    let mut a = App::new();
    a.set_data_dir(&dir);
    a.open_analog_with(deps);
    let t = a.analog.clone().unwrap_or_else(|| panic!("the table camera opens: {}", a.note));
    for _ in 0..6 {
        t.table().tick();
    }
    shot("1_camera");
    t.table().press("to-calibrate");
    for c in corners_px() {
        t.table().mark(c.x / PX as f64, c.y / PX as f64);
    }
    shot("2_calibrate_corners");
    t.table().press("accept");
    t.table().press("start");
    assert_eq!(t.table().page(), Page::Game);
    t.press("opponent");
    shot("3_ready_against_the_computer");
    assert!(t.key("g", false, true));
    pump_until(&mut a, "the game to start", |a| a.analog.as_ref().is_some_and(|t| t.playing()));
    let m = a.game.move_from_san("e4").unwrap();
    real.play(&m, false);
    *pic.lock().unwrap() = render(&real.ids, 0, &Spoil::default());
    pump_until(&mut a, "e4 read", |a| !a.game.history.is_empty());
    shot("4_computer_thinking");
    if a.game.history.len() < 2 {
        let m = a.game.move_from_san("e5").unwrap();
        a.play(m);
    }
    pump_until(&mut a, "the prompt", |a| a.analog.as_ref().unwrap().game_page().1.contains("The computer plays"));
    t.table().show_page(Page::Game);
    shot("5_make_the_computers_move");
    t.close();
}
