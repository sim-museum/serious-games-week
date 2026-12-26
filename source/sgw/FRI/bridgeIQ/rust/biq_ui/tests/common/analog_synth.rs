// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]

use biq_core::game::{Game, Phase};
use biq_core::models::*;
use biq_ui::analog::{self, AuctionEntry, BoardSetup};
use iq_vision::calib::{self, Calibration, Surface};
use iq_vision::cards::Deck;
use iq_vision::image::{Lcg, Rgb};
use iq_vision::synth::{effects, Item, Scene, View};
use iq_vision::Pt;
use std::f64::consts::{FRAC_PI_2, PI};
use std::path::{Path, PathBuf};

pub const T: f64 = 900.0;
pub const PPM: f64 = 3.0;
pub const PX: usize = 1260;

pub fn scratch(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("analog72").join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub fn isolate() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let home = scratch("home");
        unsafe {
            std::env::set_var("HOME", &home);
            std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        }
    });
}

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

pub fn laid(seat: Seat, k: usize) -> (Pt, f64) {
    let (row, col) = (k / 7, k % 7);
    let along = (col as f64 - if row == 0 { 3.0 } else { 2.5 }) * 66.0;
    let out = 60.0 + row as f64 * 95.0;
    match seat {
        NORTH => (Pt::new(T / 2.0 + along, out), PI),
        EAST => (Pt::new(T - out, T / 2.0 + along), FRAC_PI_2),
        SOUTH => (Pt::new(T / 2.0 + along, T - out), 0.0),
        _ => (Pt::new(out, T / 2.0 + along), -FRAC_PI_2),
    }
}

pub fn slot(seat: Seat, jitter: f64) -> (Pt, f64) {
    let c = T / 2.0;
    match seat {
        NORTH => (Pt::new(c + jitter * 8.0, c - 100.0), PI + jitter * 0.2),
        EAST => (Pt::new(c + 100.0, c - jitter * 6.0), FRAC_PI_2 + jitter * 0.2),
        SOUTH => (Pt::new(c - jitter * 7.0, c + 100.0), jitter * 0.2),
        _ => (Pt::new(c - 100.0, c + jitter * 5.0), -FRAC_PI_2 + jitter * 0.2),
    }
}

pub fn deal(seed: u64) -> [Vec<Card>; 4] {
    let mut r = Lcg(seed);
    let mut d: Vec<Card> = (0..52u8).map(Card::from_code52).collect();
    for i in (1..52).rev() {
        d.swap(i, r.next_u32() as usize % (i + 1));
    }
    [0, 1, 2, 3].map(|s| d[s * 13..s * 13 + 13].to_vec())
}

pub fn deck_rows(swap: Option<(Card, Card)>) -> Vec<Rgb> {
    [CLUBS, DIAMONDS, HEARTS, SPADES]
        .iter()
        .enumerate()
        .map(|(i, &suit)| {
            let items: Vec<Item> = (0..13)
                .map(|k| {
                    let mut c = Card::new(suit, 12 - k as u8);
                    if let Some((a, b)) = swap {
                        if c == a {
                            c = b;
                        } else if c == b {
                            c = a;
                        }
                    }
                    item(c, Pt::new(T / 2.0 + (k as f64 - 6.0) * 66.0, T / 2.0), 0.0)
                })
                .collect();
            render(&items, 900 + i as u64)
        })
        .collect()
}

pub fn learn(rows: &[Rgb]) -> Deck {
    let mut deck = Deck::default();
    for (img, suit) in rows.iter().zip([CLUBS, DIAMONDS, HEARTS, SPADES]) {
        analog::learn_suit_row(&mut deck, &img.to_gray(), &cal(), suit).unwrap();
    }
    assert_eq!(deck.len(), 52);
    deck
}

pub fn deal_items(hands: &[Vec<Card>; 4]) -> Vec<Item> {
    (0..4u8)
        .flat_map(|s| {
            hands[s as usize].iter().enumerate().map(move |(k, &c)| {
                let (p, a) = laid(s, k);
                item(c, p, a)
            })
        })
        .collect()
}

pub const AUCTION: &str = "1NT P 3NT P P P";

pub fn setup() -> BoardSetup {
    BoardSetup { number: 1, dealer: NORTH, vul: Vulnerability::None }
}

pub fn auction_calls() -> Vec<Bid> {
    let mut a = AuctionEntry::new(NORTH);
    a.enter_text(AUCTION).unwrap();
    assert!(a.done());
    a.calls().to_vec()
}

pub fn planned(hands: &[Vec<Card>; 4], seed: u64) -> Vec<(Seat, Card)> {
    let mut g = analog::game_after_auction(hands, &setup(), &auction_calls()).unwrap();
    let mut r = Lcg(seed);
    let mut out = vec![];
    while g.phase == Phase::Play {
        let legal = g.legal_plays();
        let c = legal[r.next_u32() as usize % legal.len()];
        out.push((g.to_act, c));
        g.play(c, &|c, t, v| biq_core::scoring::calculate_contract_score(c, t, v) as i64).unwrap();
    }
    out
}

pub fn play_frames(hands: &[Vec<Card>; 4], plan: &[(Seat, Card)], upto: usize, still: usize, seed: u64) -> Vec<Rgb> {
    let h = view().homography(&Scene::new(T, T));
    let dummy = seat_partner(analog::game_after_auction(hands, &setup(), &auction_calls()).unwrap().declarer().unwrap());
    let glare_at = h.apply(slot(EAST, 0.0).0);
    let mut frames = vec![];
    let push = |img: &Rgb, hand: Option<(Pt, f64)>, n: usize, frames: &mut Vec<Rgb>| {
        for _ in 0..n {
            let mut f = img.clone();
            effects::glare(&mut f, glare_at, 35.0, 90.0);
            if let Some((at, a)) = hand {
                effects::hand(&mut f, at, 150.0, a);
            }
            frames.push(f);
        }
    };
    let dummy_items = |played: &[(Seat, Card)]| -> Vec<Item> {
        if played.is_empty() {
            return vec![];
        }
        hands[dummy as usize]
            .iter()
            .enumerate()
            .filter(|(_, c)| !played.iter().any(|p| p.1 == **c))
            .map(|(k, &c)| {
                let (p, a) = laid(dummy, k);
                item(c, p, a)
            })
            .collect()
    };
    let empty = render(&[], seed);
    push(&empty, None, still, &mut frames);
    let mut r = Lcg(seed);
    for i in 0..upto {
        let played = &plan[..=i];
        let in_trick = &plan[i - i % 4..=i];
        let mut items = dummy_items(played);
        for (j, &(s, c)) in in_trick.iter().enumerate() {
            let (p, a) = slot(s, ((i - i % 4 + j) as f64 * 0.37).sin());
            items.push(item(c, p, a));
        }
        let img = render(&items, seed + i as u64 + 1);
        let at = h.apply(slot(plan[i].0, 0.0).0);
        push(&img, Some((Pt::new(at.x + 25.0, at.y + 10.0), r.unit() * 6.0)), 1, &mut frames);
        push(&img, Some((Pt::new(at.x + 60.0, at.y + 40.0), r.unit() * 6.0)), 1, &mut frames);
        let rest = (i % 3 == 2).then(|| (h.apply(Pt::new(T - 90.0, T - 90.0)), 0.8));
        push(&img, rest, still, &mut frames);
        if i % 4 == 3 {
            let clear = render(&dummy_items(played), seed + 500 + i as u64);
            let c = h.apply(Pt::new(T / 2.0, T / 2.0));
            push(&img, Some((c, 0.3)), 1, &mut frames);
            push(&clear, Some((Pt::new(c.x + 80.0, c.y + 90.0), 1.1)), 1, &mut frames);
            push(&clear, None, still, &mut frames);
        }
    }
    frames
}


fn score(c: &Contract, t: i32, v: bool) -> i64 {
    biq_core::scoring::calculate_contract_score(c, t, v) as i64
}

pub fn write_session(dir: &Path, hands: &[Vec<Card>; 4], plan: &[(Seat, Card)], upto: usize) -> Game {
    calib::save(&dir.join("analog_table.toml"), &cal()).unwrap();
    std::fs::create_dir_all(dir.join("deck")).unwrap();
    for (i, img) in deck_rows(None).iter().enumerate() {
        std::fs::write(dir.join("deck").join(format!("{i}-row.png")), img.to_png()).unwrap();
    }
    let fr = dir.join("frames");
    std::fs::create_dir_all(&fr).unwrap();
    let mut frames = vec![];
    frames.extend(std::iter::repeat_n(render(&deal_items(hands), 1), 3));
    frames.extend(play_frames(hands, plan, upto, 3, 60));
    for (i, f) in frames.iter().enumerate() {
        std::fs::write(fr.join(format!("{i:04}.png")), f.to_png()).unwrap();
    }
    let mut g = analog::game_after_auction(hands, &setup(), &auction_calls()).unwrap();
    for &(_, c) in &plan[..upto] {
        g.play(c, &score).unwrap();
    }
    let claim = 13 - g.board.defense_tricks;
    g.apply_claim(claim, &score).unwrap();
    assert_eq!(g.phase, Phase::Done);
    std::fs::write(dir.join("expected.sgw"), analog::sgw_text(&[analog::board_record(&g)])).unwrap();
    std::fs::write(dir.join("session.txt"), format!("board = 1\ndealer = N\nvulnerable = None\nauction = {AUCTION}\nclaim = {claim}\nsteady = 3\n")).unwrap();
    g
}
