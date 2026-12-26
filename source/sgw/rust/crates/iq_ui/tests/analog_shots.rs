// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_ui::analog::*;
use iq_ui::analog_ui::{AnalogTable, AnalogTableOptions, Page};
use iq_vision::calib::Surface;
use iq_vision::camera::PictureCamera;
use iq_vision::cards::CardId;
use iq_vision::synth::{Item, Scene, View};
use iq_vision::{Camera, Pt, Rgb};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, PhysicalSize, Rgb8Pixel, SharedPixelBuffer};
use std::path::Path;
use std::rc::Rc;

struct ShotPlatform(Rc<MinimalSoftwareWindow>);

impl Platform for ShotPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

fn shot(win: &MinimalSoftwareWindow, w: u32, h: u32, path: &Path) -> Rgb {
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
    img
}

fn table_picture() -> Rgb {
    let mut s = Scene::new(480.0, 480.0);
    for (k, c) in CardId::all().step_by(13).take(3).enumerate() {
        s.items.push(Item::Card { card: c, centre: Pt::new(150.0 + 90.0 * k as f64, 240.0), angle: 0.1 * k as f64 });
    }
    let mut r = s.render(&View::tilted(640, 480, 40.0, 0.12), 1.0);
    r.data.iter_mut().for_each(|v| *v = (*v as u16 * 9 / 10) as u8);
    r
}

#[test]
fn every_page_draws() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("analog_shots");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    unsafe {
        std::env::set_var("HOME", out.join("home"));
        std::env::set_var("XDG_CONFIG_HOME", out.join("home/.config"));
    }
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(ShotPlatform(win.clone()))).unwrap();
    let proc_root = out.join("proc");
    std::fs::create_dir_all(&proc_root).unwrap();
    std::fs::create_dir_all(out.join("game")).unwrap();
    let o = AnalogTableOptions {
        game_folder: Some(out.join("game")),
        home: Some(out.join("home")),
        surface: Surface::CardTable { north: 0 },
        width_mm: 480.0,
        height_mm: 480.0,
        camera_height_mm: 700.0,
        devices: vec![out.join("video0"), out.join("video2")],
        proc_root,
        tracker_home: Some(out.join("tracker")),
        calibration_path: Some(out.join("config/sgw/analog_table.toml")),
        pictures_path: Some(out.join("config/sgw/pictures.toml")),
        pages: Page::ALL.to_vec(),
    };
    let opener: Opener = Box::new(|p: &Path| Ok(Box::new(PictureCamera::new(&p.display().to_string(), vec![table_picture()], true)) as Box<dyn Camera>));
    let t = AnalogTable::new(o, opener).unwrap();
    t.win.show().unwrap();
    let (w, h) = (960, 680);
    let mut sizes = Vec::new();
    let mut take = |name: &str, t: &AnalogTable, w: u32, h: u32| {
        let img = shot(&win, w, h, &out.join(format!("{name}.png")));
        let mut seen = std::collections::HashSet::new();
        for px in img.data.chunks(3).step_by(97) {
            seen.insert((px[0], px[1], px[2]));
        }
        assert!(seen.len() > 2, "{name} is blank");
        sizes.push((name.to_string(), t.page()));
    };
    take("1_camera_empty", &t, w, h);
    t.pick(0).unwrap();
    for _ in 0..7 {
        t.tick();
    }
    take("2_camera_live", &t, w, h);
    t.press("to-calibrate");
    take("3_calibrate_start", &t, w, h);
    for c in View::tilted(640, 480, 40.0, 0.12).corners_px {
        t.mark(c.x / 640.0, c.y / 480.0);
    }
    take("4_calibrate_done", &t, w, h);
    t.press("clear");
    for (x, y) in [(0.1, 0.1), (0.9, 0.9), (0.9, 0.1), (0.1, 0.9)] {
        t.mark(x, y);
    }
    take("5_calibrate_error", &t, w, h);
    t.show_page(Page::PictureReading);
    take("6_picture_reading", &t, w, h);
    t.set_corrections(
        "Trick 4",
        vec![
            CorrectionRow::new("First card", "seven of spades", false),
            CorrectionRow::new("Second card", "king of spades", true),
            CorrectionRow::new("Third card", "two of spades", false),
            CorrectionRow::new("Fourth card", "nine of spades", false),
        ],
    );
    t.show_page(Page::Corrections);
    take("7_corrections", &t, w, h);
    t.show_page(Page::StickerSheet);
    take("8_sticker_sheet", &t, w, h);
    t.press("sheet");
    take("9_sticker_browser", &t, w, h);
    t.browser("cancel", 0, "");
    win.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: 1.5 });
    t.show_page(Page::Calibrate);
    take("10_calibrate_text_1_5", &t, (w as f32 * 1.5) as u32, (h as f32 * 1.5) as u32);
    t.show_page(Page::Camera);
    take("11_camera_text_1_5", &t, (w as f32 * 1.5) as u32, (h as f32 * 1.5) as u32);
    assert_eq!(sizes.len(), 11);
    eprintln!("pictures in {}", out.display());
}
