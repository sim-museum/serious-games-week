// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_vision::cardzones::{read_places, scan_places, CardReader, IndexReader, Place};
use iq_vision::cards::CardId;
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let Some(dir) = args.get(1).map(Path::new) else {
        eprintln!("usage: cardscan <diagnostics folder> [faces folder]");
        std::process::exit(2);
    };
    let cal = iq_vision::calib::load(&dir.join("analog_table.toml")).expect("calibration");
    let reader = CardReader::Index(IndexReader::builtin());
    let all: Vec<CardId> = CardId::all().collect();
    let mut names: Vec<_> = std::fs::read_dir(dir).expect("folder").flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "png")).collect();
    names.sort();
    for p in names {
        let img = iq_vision::image::decode_png(&std::fs::read(&p).expect("read")).expect("png");
        let g = img.to_gray();
        let groups = iq_vision::inkcards::ink_groups(&g, &cal);
        let surface = iq_vision::inkcards::surface_level(&g, &cal);
        let places = scan_places(&img, &cal);
        let read = read_places(&places, &reader, &all, 0.5);
        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        println!("{name}: surface {surface:.0}, {} ink groups ({} cards, sizes {:?})", groups.len(), groups.iter().filter(|g| g.card.is_some()).count(), groups.iter().map(|g| format!("{:.2}", g.scale)).collect::<Vec<_>>());
        for s in 0..4 {
            let what = match &read[s] {
                iq_vision::cardzones::PlaceReading::Card { card, confidence, sure, ranking } => {
                    format!("{} conf {confidence:.2} sure {sure}: {}", card.code(), ranking.iter().map(|(c, v)| format!("{} {v:.3}", c.code())).collect::<Vec<_>>().join(", "))
                }
                o => format!("{o:?}"),
            };
            println!("  {}: {what}", ["N", "E", "S", "W"][s]);
            if let (Place::Card(pc), Some(out)) = (&places[s], args.get(2)) {
                let _ = std::fs::create_dir_all(out);
                let _ = std::fs::write(Path::new(out).join(format!("{name}_{}.png", ["N", "E", "S", "W"][s])), pc.face.to_png());
                println!("     ink: {:?}", iq_vision::inkcards::face_ink(&pc.face));
            }
        }
    }
}
