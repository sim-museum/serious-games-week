// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_common::aids::{AidBoard, AidDef, decode};
use iq_ui::{AidBadge, AidStripRow, AidsDemo};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, Model, PhysicalSize, Rgb8Pixel, SharedPixelBuffer};
use std::path::PathBuf;
use std::rc::Rc;

struct ShotPlatform(Rc<MinimalSoftwareWindow>);

impl Platform for ShotPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.0.clone())
    }
}

const DEFS: [AidDef; 3] = [AidDef { id: "moves", label: "suggested moves" }, AidDef { id: "eval", label: "evaluation" }, AidDef { id: "coach", label: "coach" }];

#[test]
fn aid_parts_draw() {
    let out = std::env::var("AIDS_SHOTS").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("aids_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let win = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(ShotPlatform(win.clone()))).unwrap();
    let mut b = AidBoard::new(&DEFS);
    b.set_seat("me", "Ann", [0xe0, 0x3a, 0x3a]);
    b.set_seat("p2", "Bob", [0x3a, 0x7b, 0xf0]);
    b.set_seat("p3", "Cleo", [0x2e, 0xb8, 0x4a]);
    b.set_seat("p4", "Dev", [0xf0, 0xc8, 0x20]);
    b.tell("me", Some(decode("eval")));
    b.tell("p2", Some(decode("moves,eval")));
    b.tell("p3", Some(decode("")));
    let ui = AidsDemo::new().unwrap();
    let badges = iq_ui::aid_badges!(&b, "me", AidBadge);
    assert_eq!(badges.row_count(), 3, "Bob's two and Dev's not-told; not Ann's own");
    ui.set_badges(badges);
    ui.set_rows(iq_ui::aid_strip!(&b, "me", AidStripRow));
    ui.show().unwrap();
    for (fs, (w, h)) in [(13.0, (560u32, 300u32)), (20.0, (760, 420))] {
        ui.set_font_size(fs);
        win.set_size(PhysicalSize::new(w, h));
        let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(w, h);
        for _ in 0..3 {
            slint::platform::update_timers_and_animations();
            win.request_redraw();
            win.draw_if_needed(|r| {
                r.render(buf.make_mut_slice(), w as usize);
            });
        }
        let path = out.join(format!("shared_parts_text{fs}.png"));
        image_png(&path, w, h, buf.as_bytes());
        let blue = buf.as_slice().iter().filter(|p| p.r == 0x3a && p.g == 0x7b && p.b == 0xf0).count();
        assert!(blue > 20, "Bob's dots drawn: {blue}");
    }
}

fn image_png(path: &std::path::Path, w: u32, h: u32, rgb: &[u8]) {
    let img = iq_vision::Rgb { width: w as usize, height: h as usize, data: rgb.to_vec() };
    std::fs::write(path, img.to_png()).unwrap();
}
