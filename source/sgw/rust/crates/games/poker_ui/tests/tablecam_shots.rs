// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/analog_synth.rs"]
mod synth;

use iq_vision::camera::{Camera, SyntheticCamera};
use iq_vision::Rgb;
use poker_ui::analog::Spot;
use poker_ui::analog_live::{AnalogPoker, LiveDeps};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{PhysicalSize, Rgb8Pixel, SharedPixelBuffer};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use synth::*;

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
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("tablecam_shots_poker_home")
}

fn shot(name: &str) {
    let (w, h) = (1200u32, 800u32);
    let path: &Path = &out().join(format!("poker_{name}.png"));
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

fn showdown_without(seat: usize) -> Rgb {
    let items: Vec<_> = truth_spots()
        .into_iter()
        .filter(|(s, _)| !matches!(s, Spot::Seat(k, _) if *k == seat))
        .map(|(s, card)| {
            let (p, a) = place(s);
            item(card, p, a)
        })
        .collect();
    render(&items, 77)
}

#[test]
fn pictures_of_the_poker_table_camera_pages() {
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
    learn_rows().save(&dir.join("config/sgw/card_deck")).unwrap();
    let pic = Arc::new(Mutex::new(render(&[], 1)));
    let p2 = pic.clone();
    let deps = LiveDeps {
        devices: vec![dir.join("video0")],
        proc_root: dir.join("proc"),
        tracker_home: Some(dir.join("tracker")),
        calibration_path: Some(dir.join("config/sgw/analog_table.toml")),
        pictures_path: Some(dir.join("config/sgw/pictures.toml")),
        deck_dir: Some(dir.join("config/sgw/card_deck")),
        game_folder: Some(dir.join("Poker")),
        open: Box::new(move |_p: &Path| {
            let p3 = p2.clone();
            let (w, h) = {
                let g = p3.lock().unwrap();
                (g.width, g.height)
            };
            Ok(Box::new(SyntheticCamera::new(w, h, move |_| Some(p3.lock().unwrap().clone()))) as Box<dyn Camera>)
        }),
        llm: None,
        steady_frames: 2,
        seed: 11,
    };
    let t = AnalogPoker::open(deps).expect("opens");
    t.table().press("to-calibrate");
    for c in &view().corners_px {
        t.table().mark(c.x / PX as f64, c.y / PX as f64);
    }
    t.table().press("accept");
    t.press("fewer");
    t.press("fewer");
    t.table().show_page(iq_ui::analog_ui::Page::Game);
    shot("1_ready_lay_your_cards_down");
    *pic.lock().unwrap() = showdown_without(2);
    t.press("read");
    let end = Instant::now() + Duration::from_secs(120);
    while t.showdown().is_none() || t.asking().is_some() {
        assert!(Instant::now() < end, "the read: {}", t.game_page().1);
        if let Some(sp) = t.asking() {
            let card = truth_spots().into_iter().find(|(s, _)| *s == sp).map(|(_, c)| c).unwrap();
            t.press(&format!("card:{}", card.0));
        }
        t.poll();
        std::thread::sleep(Duration::from_millis(5));
    }
    let text = t.game_page().1;
    assert!(text.contains("Player at seat 3: please lay your two cards face up in your zone."), "{text}");
    t.table().show_page(iq_ui::analog_ui::Page::Game);
    shot("2_showdown_seat_3_asked");
    t.press("done");
    t.table().show_page(iq_ui::analog_ui::Page::Game);
    shot("3_betting_no_analysis_yet");
    t.close();
}
