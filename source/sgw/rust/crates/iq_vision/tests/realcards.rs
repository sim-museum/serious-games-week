// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_vision::calib::{self, Calibration};
use iq_vision::camera::decode_mjpeg;
use iq_vision::cardzones::{read_places, scan_places, table_cards, CardReader, IndexReader, Place, PlaceReading};
use iq_vision::cards::CardId;
use iq_vision::{Pt, Rgb};
use std::path::{Path, PathBuf};

const CUT: (f64, f64) = (200.0, 30.0);

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data").join(name)
}

fn frame(name: &str) -> Rgb {
    decode_mjpeg(&std::fs::read(data(name)).unwrap()).unwrap()
}

fn calibration(img: &Rgb) -> Calibration {
    let full = calib::load(&data("bridge_white_table.toml")).unwrap();
    let corners = full.corners_px.map(|p| Pt::new(p.x - CUT.0, p.y - CUT.1));
    calib::calibrate("fixture", full.surface, corners, (img.width, img.height), full.width_mm, full.height_mm, full.camera_height_mm).unwrap()
}

fn card(s: &str) -> CardId {
    CardId::parse(s).unwrap()
}

#[test]
fn the_po_s_two_diamonds_on_white_paper_are_found_and_read() {
    for name in ["bridge_white_frame03.jpg", "bridge_white_frame07.jpg"] {
        let img = frame(name);
        let cal = calibration(&img);
        let places = scan_places(&img, &cal);
        assert!(matches!(places[0], Place::Empty), "{name} North: {:?}", places[0]);
        assert!(matches!(places[1], Place::Card(_)), "{name} East: {:?}", places[1]);
        assert!(matches!(places[2], Place::Card(_)), "{name} South: {:?}", places[2]);
        assert!(matches!(places[3], Place::Empty), "{name} West: {:?}", places[3]);
        let reader = CardReader::Index(IndexReader::builtin());
        let all: Vec<CardId> = CardId::all().collect();
        let some: Vec<CardId> = ["2D", "TD", "2C", "2S", "TS", "TC", "9D", "3D", "QD", "AH"].iter().map(|c| card(c)).collect();
        for candidates in [&all, &some] {
            let read = read_places(&places, &reader, candidates, 0.5);
            for (seat, want) in [(1, "2D"), (2, "TD")] {
                match &read[seat] {
                    PlaceReading::Card { card: c, sure, confidence, ranking } => {
                        assert_eq!(*c, card(want), "{name} seat {seat}: {ranking:?}");
                        assert!(*sure, "{name} seat {seat} read right but not sure ({confidence}): {ranking:?}");
                    }
                    other => panic!("{name} seat {seat}: {other:?}"),
                }
            }
            assert_eq!(read[0], PlaceReading::Empty);
            assert_eq!(read[3], PlaceReading::Empty);
        }
    }
}

#[test]
fn the_deck_s_blue_learned_at_the_table_keeps_the_diamonds_sure() {
    let img = frame("bridge_white_frame07.jpg");
    let cal = calibration(&img);
    let places = scan_places(&img, &cal);
    let mut reader = IndexReader::builtin();
    for (seat, c) in [(1, "2D"), (2, "TD")] {
        let Place::Card(pc) = &places[seat] else { panic!("{:?}", places[seat]) };
        reader.learn_seen(card(c), &pc.face);
    }
    assert_eq!(reader.colours_learned(), 1);
    let all: Vec<CardId> = CardId::all().collect();
    let read = read_places(&places, &CardReader::Index(reader), &all, 0.5);
    for (seat, want) in [(1, "2D"), (2, "TD")] {
        assert!(matches!(&read[seat], PlaceReading::Card { card: c, sure: true, .. } if *c == card(want)), "{:?}", read[seat]);
    }
    let note = iq_vision::inkcards::table_note(&img.to_gray(), &cal);
    assert!(note.contains("light") && note.contains("2 found") && note.contains("smaller"), "{note}");
}

#[test]
fn the_po_s_cards_are_counted_and_their_suit_is_the_diamond_s_shape() {
    let img = frame("bridge_white_frame03.jpg");
    let cal = calibration(&img);
    let places = scan_places(&img, &cal);
    for (seat, pips) in [(1, 2u8), (2, 10)] {
        let Place::Card(pc) = &places[seat] else { panic!("{:?}", places[seat]) };
        let ink = iq_vision::inkcards::face_ink(&pc.face);
        assert_eq!(ink.pips, Some(pips), "{ink:?}");
        assert!(!ink.court);
        for (like, _) in &ink.signs {
            let best = (0..4).max_by(|&a, &b| like[a].total_cmp(&like[b])).unwrap();
            assert_eq!(best, 1, "{like:?}");
        }
        let c = ink.colour.unwrap();
        assert!(c[2] < c[0] - 0.1 && c[2] < c[1] - 0.1, "{c:?}");
    }
}

#[test]
fn one_card_alone_on_the_white_paper_is_found_for_learning() {
    let mut img = frame("bridge_white_frame03.jpg");
    let cal = calibration(&img);
    let found = table_cards(&img.to_gray(), &cal);
    assert_eq!(found.len(), 2, "{found:?}");
    let two = found.iter().find(|f| cal.seat_of(cal.table_point(f.centre)) == Some(1)).unwrap();
    let (x0, x1) = (two.corners.iter().map(|p| p.x).fold(f64::MAX, f64::min) as usize, two.corners.iter().map(|p| p.x).fold(0.0, f64::max) as usize);
    let (y0, y1) = (two.corners.iter().map(|p| p.y).fold(f64::MAX, f64::min) as usize, two.corners.iter().map(|p| p.y).fold(0.0, f64::max) as usize);
    let paper = {
        let i = ((y0 - 12) * img.width + x1 + 12) * 3;
        [img.data[i], img.data[i + 1], img.data[i + 2]]
    };
    for y in y0..=y1.min(img.height - 1) {
        for x in x0..=x1.min(img.width - 1) {
            if cal.seat_of(cal.table_point(Pt::new(x as f64, y as f64))) == Some(1) {
                let i = (y * img.width + x) * 3;
                img.data[i..i + 3].copy_from_slice(&paper);
            }
        }
    }
    let found = table_cards(&img.to_gray(), &cal);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(cal.seat_of(cal.table_point(found[0].centre)), Some(2));
}
