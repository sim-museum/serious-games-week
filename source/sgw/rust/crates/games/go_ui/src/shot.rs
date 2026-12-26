// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::rc::Rc;

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{PhysicalSize, PlatformError, Rgb8Pixel, SharedPixelBuffer};

struct ShotPlatform(Rc<MinimalSoftwareWindow>);

impl Platform for ShotPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.0.clone())
    }
}

pub fn install(w: u32, h: u32) -> Rc<MinimalSoftwareWindow> {
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(ShotPlatform(win.clone()))).expect("platform already set");
    win.set_size(PhysicalSize::new(w, h));
    win
}

pub fn render_png(win: &MinimalSoftwareWindow, w: u32, h: u32, path: &str) -> Result<(), String> {
    render_png_crop(win, w, h, path, None)
}

pub fn render_png_crop(win: &MinimalSoftwareWindow, w: u32, h: u32, path: &str, crop: Option<(u32, u32, u32, u32)>) -> Result<(), String> {
    let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(w, h);
    for _ in 0..3 {
        slint::platform::update_timers_and_animations();
        win.draw_if_needed(|r| {
            r.render(buf.make_mut_slice(), w as usize);
        });
    }
    let (cx, cy, cw, ch) = crop.map_or((0, 0, w, h), |(x, y, cw, ch)| (x.min(w - 1), y.min(h - 1), cw.min(w - x.min(w - 1)), ch.min(h - y.min(h - 1))));
    let all = buf.as_bytes();
    let mut data = Vec::with_capacity((cw * ch * 3) as usize);
    for row in cy..cy + ch {
        let start = ((row * w + cx) * 3) as usize;
        data.extend_from_slice(&all[start..start + (cw * 3) as usize]);
    }
    let file = std::fs::File::create(path).map_err(|e| format!("{path}: {e}"))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), cw, ch);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(&data).map_err(|e| e.to_string())?;
    Ok(())
}
