// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]
use crate::board::*;
use go_ui::analog_live::{AnalogGo, GameView, LiveDeps, StartSpec};
use iq_vision::camera::{Camera, CameraError, CameraInfo, Control, ControlError, Frame, PixelFormat};
use iq_vision::Rgb;
use slint::ComponentHandle;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Feed {
    Steady,
    Noisy,
    Moving,
    Dark,
    Nothing,
}

#[derive(Clone)]
pub struct FakeCam {
    pub pic: Arc<Mutex<Rgb>>,
    pub feed: Arc<Mutex<Feed>>,
    pub seq: Arc<Mutex<u64>>,
}

impl FakeCam {
    pub fn set(&self, f: Feed) {
        *self.feed.lock().unwrap() = f;
    }
    pub fn show(&self, pic: Rgb) {
        *self.pic.lock().unwrap() = pic;
    }
}

impl Camera for FakeCam {
    fn info(&self) -> CameraInfo {
        let p = self.pic.lock().unwrap();
        CameraInfo { source: "fake".into(), width: p.width, height: p.height, format: PixelFormat::Rgb }
    }
    fn grab(&mut self) -> Result<Frame, CameraError> {
        let mut s = self.seq.lock().unwrap();
        *s += 1;
        let mut p = self.pic.lock().unwrap().clone();
        match *self.feed.lock().unwrap() {
            Feed::Nothing => return Err(CameraError::Timeout),
            Feed::Steady => {}
            Feed::Noisy => {
                let mut r = *s;
                for v in p.data.iter_mut() {
                    r = r.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    *v = (*v as i32 + ((r >> 33) % 17) as i32 - 8).clamp(0, 255) as u8;
                }
            }
            Feed::Moving => {
                let x0 = (*s as usize * 97) % p.width;
                for y in 0..p.height {
                    for x in x0..(x0 + 120).min(p.width) {
                        let i = (y * p.width + x) * 3;
                        p.data[i..i + 3].copy_from_slice(&[230, 200, 170]);
                    }
                }
            }
            Feed::Dark => p.data.iter_mut().for_each(|v| *v /= 12),
        }
        Ok(Frame { width: p.width, height: p.height, format: PixelFormat::Rgb, data: p.data, sequence: *s })
    }
    fn set_control(&mut self, _control: Control, _value: i32) -> Result<(), ControlError> {
        Err(ControlError::NotOffered)
    }
}

pub fn dx() -> usize {
    (px(9) * 16 / 9 - px(9)) / 2
}

pub fn wide(sp: &Spoil) -> Rgb {
    let b = Real::new(9).render(sp);
    let (w, h) = (b.width * 16 / 9, b.height);
    let mut p = Rgb { width: w, height: h, data: vec![40; w * h * 3] };
    for y in 0..h {
        let s = y * b.width * 3;
        let d = (y * w + dx()) * 3;
        p.data[d..d + b.width * 3].copy_from_slice(&b.data[s..s + b.width * 3]);
    }
    p
}

pub fn wide_corners() -> [iq_vision::Pt; 4] {
    corners_px(9).map(|c| iq_vision::Pt::new(c.x + dx() as f64, c.y))
}

pub fn scratch(tag: &str) -> PathBuf {
    let d = crate::home().join("cases").join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub fn open(tag: &str, feed: Feed) -> (AnalogGo, FakeCam) {
    crate::backend();
    let dir = scratch(tag);
    let proc_root = dir.join("proc");
    std::fs::create_dir_all(&proc_root).unwrap();
    let cam = FakeCam { pic: Arc::new(Mutex::new(wide(&Spoil::default()))), feed: Arc::new(Mutex::new(feed)), seq: Arc::new(Mutex::new(0)) };
    let c2 = cam.clone();
    let deps = LiveDeps {
        devices: vec![dir.join("video0")],
        proc_root,
        tracker_home: Some(dir.join("tracker")),
        calibration_path: Some(dir.join("config/sgw/analog_table.toml")),
        pictures_path: Some(dir.join("config/sgw/pictures.toml")),
        open: Box::new(move |_p: &Path| Ok(Box::new(c2.clone()) as Box<dyn Camera>)),
        camera_height_mm: CAM_H,
        steady_frames: 6,
        read_every: Duration::ZERO,
    };
    let t = AnalogGo::open(deps, spec()).unwrap_or_else(|e| panic!("opens: {e}"));
    t.table().win.window().set_size(slint::LogicalSize::new(960.0, 720.0));
    for _ in 0..8 {
        t.table().tick();
    }
    (t, cam)
}

pub fn spec() -> StartSpec {
    StartSpec { size: 9, komi: "6.5".into(), handicap: 0, rules: "japanese".into(), computer: None }
}

pub fn calibrated(tag: &str, feed: Feed) -> (AnalogGo, FakeCam) {
    let (t, cam) = open(tag, feed);
    t.table().press("to-calibrate");
    let (pw, ph) = ((px(9) * 16 / 9) as f64, px(9) as f64);
    for c in wide_corners() {
        t.table().mark(c.x / pw, c.y / ph);
    }
    t.table().press("accept");
    assert!(t.calibrated(), "{:?}", t.table().calib_result());
    t.press("start");
    assert!(t.starting());
    (t, cam)
}

pub fn poll_until(t: &AnalogGo, limit: Duration, mut done: impl FnMut(&AnalogGo) -> bool) -> bool {
    let game = spec().game().unwrap();
    let end = std::time::Instant::now() + limit;
    while std::time::Instant::now() < end {
        t.table().tick();
        t.poll(&game, GameView::default());
        if done(t) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

