// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use slint::Image;
use std::path::Path;

#[derive(Clone, Default)]
pub struct Deck {
    imgs: Vec<Image>,
}

pub fn stem(c: Card) -> String {
    let r = match rank_to_char(c.rank) {
        'T' => "10".to_string(),
        x => x.to_string(),
    };
    format!("{}{}", r, suit_to_char(c.suit))
}

pub fn recolour(text: &str, suit: Suit, legacy: bool) -> String {
    if legacy {
        return text.to_string();
    }
    match suit {
        DIAMONDS => text.replace("fill:#df0000", "fill:#0000cc").replace("stop-color:#df0000", "stop-color:#0000cc"),
        CLUBS => {
            let mut t = text.to_string();
            for from in ["fill:#000000", "fill:#df0000", "fill:#a6152a"] {
                t = t.replace(from, "fill:#006400");
            }
            t.replace("stop-color:#000000", "stop-color:#006400")
        }
        _ => text.to_string(),
    }
}

fn read_svg(p: &Path) -> Option<String> {
    use std::io::Read;
    let bytes = std::fs::read(p).ok()?;
    if p.extension().and_then(|e| e.to_str()) == Some("svgz") {
        let mut t = String::new();
        flate2::read::GzDecoder::new(&bytes[..]).read_to_string(&mut t).ok()?;
        Some(t)
    } else {
        String::from_utf8(bytes).ok()
    }
}

impl Deck {
    pub fn load(dir: &Path, legacy: bool) -> Deck {
        let mut imgs = Vec::with_capacity(52);
        for code in 0..52u8 {
            let c = Card::from_code52(code);
            let base = stem(c);
            let found = ["svgz", "svg"].iter().map(|e| dir.join(format!("{base}.{e}"))).find(|p| p.is_file());
            let img = found.and_then(|p| read_svg(&p)).and_then(|t| Image::load_from_svg_data(recolour(&t, c.suit, legacy).as_bytes()).ok());
            match img {
                Some(i) => imgs.push(i),
                None => return Deck::default(),
            }
        }
        Deck { imgs }
    }

    pub fn is_loaded(&self) -> bool {
        self.imgs.len() == 52
    }

    pub fn image(&self, c: Card) -> Option<Image> {
        self.imgs.get(c.code52() as usize).cloned()
    }
}
