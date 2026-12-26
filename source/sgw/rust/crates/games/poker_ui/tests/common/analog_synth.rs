// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]

use iq_vision::calib::{self, Calibration, Surface};
use iq_vision::cards::Deck;
use iq_vision::image::Rgb;
use iq_vision::synth::{effects, Item, Scene, View};
use iq_vision::Pt;
use poker::cards::Card;
use poker_ui::analog::{self, Spot};
use std::f64::consts::{FRAC_PI_2, PI};

pub const T: f64 = 900.0;
pub const PPM: f64 = 3.0;
pub const PX: usize = 1260;

pub fn view() -> View {
    View::tilted(PX, PX, 14.0, 0.08)
}

pub fn cal() -> Calibration {
    calib::calibrate("synthetic", Surface::CardTable { north: 0 }, view().corners_px, (PX, PX), T, T, 1000.0).unwrap()
}

pub fn render(items: &[Item], seed: u64) -> Rgb {
    let mut s = Scene::new(T, T);
    s.items = items.to_vec();
    let mut img = s.render(&view(), PPM);
    effects::noise(&mut img, 3.0, seed);
    img
}

pub fn item(c: Card, centre: Pt, angle: f64) -> Item {
    Item::Card { card: analog::to_card_id(c), centre, angle }
}

pub fn learn_rows() -> Deck {
    let mut deck = Deck::default();
    for suit in 0..4u8 {
        let items: Vec<Item> = (0..13u8).map(|k| item(Card::new(k, suit), Pt::new(T / 2.0 + (k as f64 - 6.0) * 66.0, T / 2.0), 0.0)).collect();
        let g = render(&items, 900 + suit as u64).to_gray();
        let mut seen = analog::cards_on_table(&g, &cal());
        assert_eq!(seen.len(), 13, "suit {suit}");
        seen.sort_by(|a, b| a.at_mm.x.total_cmp(&b.at_mm.x));
        for (k, s) in seen.iter().enumerate() {
            deck.learn(analog::to_card_id(Card::new(k as u8, suit)), &analog::upright(analog::card_face(&g, &s.found)));
        }
    }
    assert_eq!(deck.len(), 52);
    deck
}

fn c(s: &str) -> Card {
    Card::parse(s).unwrap()
}

pub static HOLES: std::sync::LazyLock<[[Card; 2]; 4]> =
    std::sync::LazyLock::new(|| [[c("Ah"), c("Kh")], [c("9c"), c("9d")], [c("Qs"), c("Js")], [c("7h"), c("7s")]]);
pub static BOARD: std::sync::LazyLock<[Card; 5]> = std::sync::LazyLock::new(|| [c("2h"), c("7d"), c("Th"), c("4c"), c("3s")]);

pub fn place(s: Spot) -> (Pt, f64) {
    let (h, e) = (T / 2.0, 110.0);
    match s {
        Spot::Board(k) => (Pt::new(h + (k as f64 - 2.0) * 70.0, h), 0.0),
        Spot::Seat(seat, i) => {
            let along = if i == 0 { -36.0 } else { 36.0 };
            match seat {
                0 => (Pt::new(h + along, e), PI),
                1 => (Pt::new(T - e, h + along), FRAC_PI_2),
                2 => (Pt::new(h + along, T - e), 0.0),
                _ => (Pt::new(e, h + along), -FRAC_PI_2),
            }
        }
    }
}

pub fn truth_spots() -> Vec<(Spot, Card)> {
    let mut v: Vec<(Spot, Card)> = (0..5).map(|k| (Spot::Board(k), BOARD[k])).collect();
    for s in 0..4 {
        for i in 0..2 {
            v.push((Spot::Seat(s, i), HOLES[s][i]));
        }
    }
    v
}

pub fn showdown_picture(blank: &[Spot]) -> Rgb {
    let items: Vec<Item> = truth_spots()
        .into_iter()
        .map(|(s, card)| {
            let (p, a) = place(s);
            item(card, p, a)
        })
        .collect();
    let mut img = render(&items, 77);
    let h = view().homography(&Scene::new(T, T));
    for &s in blank {
        let (p, a) = place(s);
        let at = h.apply(p);
        let (hw, hh) = if (a.abs() - FRAC_PI_2).abs() < 0.1 { (48.0, 34.0) } else { (34.0, 48.0) };
        effects::cover(&mut img, (at.x - hw) as usize, (at.y - hh) as usize, (at.x + hw) as usize, (at.y + hh) as usize, [248, 248, 244]);
    }
    img
}

pub const SUITS: [&str; 4] = ["Clubs ♣", "Diamonds ♦", "Hearts ♥", "Spades ♠"];

pub fn rank_label(c: Card) -> String {
    match c.rank() {
        8 => "10".into(),
        r => (poker::cards::RANKS[r as usize] as char).to_string(),
    }
}

pub fn rank_letter(c: Card) -> String {
    match c.rank() {
        8 => "0".into(),
        r => (poker::cards::RANKS[r as usize] as char).to_ascii_lowercase().to_string(),
    }
}
