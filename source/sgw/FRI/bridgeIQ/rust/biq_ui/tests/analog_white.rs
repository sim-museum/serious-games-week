// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_ui::analog_live::{learn_order, DeckLearner};
use iq_vision::calib::{self, Calibration};
use iq_vision::camera::decode_mjpeg;
use iq_vision::cardzones::table_cards;
use iq_vision::{Pt, Rgb};
use std::path::{Path, PathBuf};

const CUT: (f64, f64) = (200.0, 30.0);

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../rust/crates/iq_vision/tests/data").join(name)
}

fn calibration(img: &Rgb) -> Calibration {
    let full = calib::load(&data("bridge_white_table.toml")).unwrap();
    let corners = full.corners_px.map(|p| Pt::new(p.x - CUT.0, p.y - CUT.1));
    calib::calibrate("fixture", full.surface, corners, (img.width, img.height), full.width_mm, full.height_mm, full.camera_height_mm).unwrap()
}

fn take_away(img: &mut Rgb, cal: &Calibration, seat: u8) {
    let found = table_cards(&img.to_gray(), cal);
    let c = found.iter().find(|f| cal.seat_of(cal.table_point(f.centre)) == Some(seat)).expect("the card is there");
    let xs = c.corners.map(|p| p.x);
    let ys = c.corners.map(|p| p.y);
    let (x0, x1) = (xs.iter().fold(f64::MAX, |a, b| a.min(*b)) as usize, xs.iter().fold(0.0f64, |a, b| a.max(*b)) as usize);
    let (y0, y1) = (ys.iter().fold(f64::MAX, |a, b| a.min(*b)) as usize, ys.iter().fold(0.0f64, |a, b| a.max(*b)) as usize);
    let i = ((y0 - 12) * img.width + x1 + 12) * 3;
    let paper = [img.data[i], img.data[i + 1], img.data[i + 2]];
    for y in y0.saturating_sub(4)..(y1 + 4).min(img.height) {
        for x in x0.saturating_sub(4)..(x1 + 4).min(img.width) {
            if cal.seat_of(cal.table_point(Pt::new(x as f64, y as f64))) == Some(seat) {
                let j = (y * img.width + x) * 3;
                img.data[j..j + 3].copy_from_slice(&paper);
            }
        }
    }
}

#[test]
fn learn_this_deck_takes_one_card_on_the_white_paper() {
    let both = decode_mjpeg(&std::fs::read(data("bridge_white_frame03.jpg")).unwrap()).unwrap();
    let cal = calibration(&both);
    let mut one = both.clone();
    take_away(&mut one, &cal, 1);
    let mut clear = one.clone();
    take_away(&mut clear, &cal, 2);
    assert_eq!(table_cards(&clear.to_gray(), &cal).len(), 0, "the white paper alone");

    let mut l = DeckLearner::new(cal, 2);
    let first = learn_order(0);
    let mut got = None;
    for _ in 0..4 {
        if let Some(c) = l.feed(&one.to_gray()) {
            got = Some(c);
        }
    }
    assert_eq!(got, Some(first), "{}", l.prompt());
    assert_eq!(l.learned(), 1);
    assert!(l.prompt().contains("Take it away"), "{}", l.prompt());
    for _ in 0..3 {
        assert_eq!(l.feed(&one.to_gray()), None);
    }
    for _ in 0..3 {
        assert_eq!(l.feed(&clear.to_gray()), None);
    }
    assert!(l.prompt().contains("lay the"), "{}", l.prompt());
    for _ in 0..4 {
        assert_eq!(l.feed(&both.to_gray()), None);
    }
    assert!(l.note.contains("2 cards"), "{}", l.note);
    assert_eq!(l.learned(), 1);
}
