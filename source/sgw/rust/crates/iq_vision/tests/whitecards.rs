// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_vision::calib::{self, Calibration, Surface};
use iq_vision::cardzones::{read_places, scan_places, table_cards, CardReader, IndexReader, Place, PlaceReading};
use iq_vision::cards::CardId;
use iq_vision::image::Lcg;
use iq_vision::synth::{effects, CardStyle, Item, Scene, View};
use iq_vision::{Pt, Rgb};

const PX: usize = 1100;
const PAPER: [u8; 3] = [246, 246, 238];

fn view() -> View {
    View::tilted(PX, PX, 40.0, 0.06)
}

fn view_of(w: f64, h: f64) -> View {
    if w == h {
        return view();
    }
    let k = 1020.0 / w.max(h);
    let (hw, hh, c) = (w * k / 2.0, h * k / 2.0, PX as f64 / 2.0);
    View { width: PX, height: PX, corners_px: [Pt::new(c - hw * 0.97, c - hh), Pt::new(c + hw * 0.97, c - hh), Pt::new(c + hw, c + hh), Pt::new(c - hw, c + hh)] }
}

fn cal_of(v: &View) -> Calibration {
    calib::calibrate("synthetic", Surface::CardTable { north: 0 }, v.corners_px, (PX, PX), 500.0, 500.0, 1000.0).unwrap()
}

fn cal() -> Calibration {
    cal_of(&view())
}

fn light(img: &mut Rgb, seed: u64) {
    light_in(img, seed, &view());
}

fn light_in(img: &mut Rgb, seed: u64, v: &View) {
    let bottom = v.corners_px[2].y;
    for y in 0..img.height {
        for x in 0..img.width {
            let side = 1.0 - 0.1 * x as f64 / img.width as f64;
            let d = bottom - y as f64;
            let shadow = if d < 70.0 { 1.0 - 0.35 * (1.0 - d.max(0.0) / 70.0) } else { 1.0 };
            let i = (y * img.width + x) * 3;
            for (k, gain) in [1.0, 0.99, 0.8].iter().enumerate() {
                img.data[i + k] = (img.data[i + k] as f64 * gain * side * shadow).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    *img = effects::blur(img, 1);
    effects::noise(img, 3.0, seed);
}

fn render(scene: &Scene, seed: u64) -> Rgb {
    let v = view_of(scene.width_mm, scene.height_mm);
    let mut img = scene.render(&v, 3.0);
    light_in(&mut img, seed, &v);
    img
}

fn white(items: Vec<Item>, style: CardStyle, w: f64, h: f64) -> Scene {
    Scene { cloth: PAPER, items, card_style: style, ..Scene::new(w, h) }
}

fn spot(seat: u8, r: &mut Lcg, quarter: bool, w: f64, h: f64) -> (Pt, f64) {
    let (cx, cy) = (w / 2.0, h / 2.0);
    let j = |r: &mut Lcg| (r.unit() - 0.5) * 24.0;
    let p = match seat {
        0 => Pt::new(cx + j(r), cy - 0.5 * cy + j(r)),
        1 => Pt::new(cx + 0.5 * cx + j(r), cy + j(r)),
        2 => Pt::new(cx + j(r), cy + 0.5 * cy + j(r)),
        _ => Pt::new(cx - 0.5 * cx + j(r), cy + j(r)),
    };
    let base = [std::f64::consts::PI, std::f64::consts::FRAC_PI_2, 0.0, -std::f64::consts::FRAC_PI_2][seat as usize];
    (p, base + (r.unit() - 0.5) * 0.5 + if quarter { std::f64::consts::FRAC_PI_2 } else { 0.0 })
}

fn dump(set: &str, n: usize, img: &Rgb, cal: &Calibration) {
    if let Ok(d) = std::env::var("IQ_DUMP") {
        let d = std::path::Path::new(&d).join(set);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(format!("frame{n:02}.png")), img.to_png()).unwrap();
        calib::save(&d.join("analog_table.toml"), cal).unwrap();
    }
}

#[derive(Default, Debug)]
struct Tally {
    sure_right: usize,
    asked_right_offered: usize,
    sure_wrong: Vec<String>,
    asked_without_it: Vec<String>,
    not_found: Vec<String>,
    number_cards: usize,
    number_sure: usize,
    asked_numbers: Vec<String>,
}

fn play_deck(style: CardStyle, reader: &mut IndexReader, seed: u64, area: (f64, f64), learn: bool) -> Tally {
    let cal = cal_of(&view_of(area.0, area.1));
    let mut r = Lcg(seed);
    let mut deck: Vec<CardId> = CardId::all().collect();
    for i in (1..deck.len()).rev() {
        deck.swap(i, r.next_u32() as usize % (i + 1));
    }
    let mut unplayed: Vec<CardId> = CardId::all().collect();
    let mut t = Tally::default();
    for trick in 0..13 {
        let cards: Vec<CardId> = deck[trick * 4..trick * 4 + 4].to_vec();
        let items: Vec<Item> = (0..4)
            .map(|s| {
                let (p, a) = spot(s as u8, &mut r, (trick + s) % 6 == 0, area.0, area.1);
                Item::Card { card: cards[s], centre: p, angle: a }
            })
            .collect();
        let img = render(&white(items, style, area.0, area.1), seed * 100 + trick as u64);
        dump(&format!("seed{seed}"), trick, &img, &cal);
        let places = scan_places(&img, &cal);
        let lent = CardReader::Index(std::mem::take(reader));
        let read = read_places(&places, &lent, &unplayed, 0.5);
        if let CardReader::Index(i) = lent {
            *reader = i;
        }
        for s in 0..4 {
            let want = cards[s];
            let number = want.rank() <= 8;
            t.number_cards += number as usize;
            match &read[s] {
                PlaceReading::Card { card, sure: true, .. } if *card == want => {
                    t.sure_right += 1;
                    t.number_sure += number as usize;
                }
                PlaceReading::Card { card, sure: true, ranking, .. } => t.sure_wrong.push(format!("{} read {} {ranking:?}", want.code(), card.code())),
                PlaceReading::Card { ranking, confidence, .. } if ranking.iter().any(|(c, _)| *c == want) => {
                    t.asked_right_offered += 1;
                    if number {
                        t.asked_numbers.push(format!("{} {confidence:.2} {:?}", want.code(), ranking.iter().take(2).map(|(c, v)| format!("{} {v:.3}", c.code())).collect::<Vec<_>>()));
                    }
                }
                PlaceReading::Card { ranking, .. } => t.asked_without_it.push(format!("{} offered {:?}", want.code(), ranking.iter().map(|(c, v)| format!("{} {v:.2}", c.code())).collect::<Vec<_>>())),
                other => t.not_found.push(format!("trick {trick} seat {s} {}: {other:?}", want.code())),
            }
            if learn && let Place::Card(pc) = &places[s] {
                reader.learn_seen(want, &pc.face);
            }
        }
        unplayed.retain(|c| !cards.contains(c));
    }
    t
}

fn builtin() -> IndexReader {
    IndexReader::builtin()
}

#[test]
fn a_four_colour_deck_on_white_paper_is_never_read_wrong() {
    let mut reader = builtin();
    let t = play_deck(CardStyle::FOUR_COLOUR, &mut reader, 1, (500.0, 500.0), false);
    eprintln!("four colours, built-in reader: {t:?}");
    assert!(t.sure_wrong.is_empty(), "{:?}", t.sure_wrong);
    assert!(t.not_found.is_empty(), "{:?}", t.not_found);
    assert!(t.asked_without_it.is_empty(), "{:?}", t.asked_without_it);
    assert!(t.number_sure * 4 >= t.number_cards * 3, "{t:?}");
    assert_eq!(t.sure_right + t.asked_right_offered, 52);
}

#[test]
fn a_plain_red_and_black_deck_on_white_paper_too() {
    let mut reader = builtin();
    let t = play_deck(CardStyle::PLAIN, &mut reader, 2, (500.0, 500.0), false);
    eprintln!("plain deck, built-in reader: {t:?}");
    assert!(t.sure_wrong.is_empty(), "{:?}", t.sure_wrong);
    assert!(t.not_found.is_empty(), "{:?}", t.not_found);
    assert!(t.asked_without_it.is_empty(), "{:?}", t.asked_without_it);
    assert!(t.number_sure * 4 >= t.number_cards * 3, "{t:?}");
}

#[test]
fn the_area_given_far_too_large_still_finds_and_reads_the_cards() {
    let mut reader = builtin();
    let t = play_deck(CardStyle::FOUR_COLOUR, &mut reader, 3, (370.0, 260.0), false);
    eprintln!("area too large: {t:?}");
    assert!(t.sure_wrong.is_empty(), "{:?}", t.sure_wrong);
    assert!(t.not_found.is_empty(), "{:?}", t.not_found);
    assert!(t.asked_without_it.is_empty(), "{:?}", t.asked_without_it);
    assert!(t.number_sure * 4 >= t.number_cards * 3, "{t:?}");
}

#[test]
fn learning_the_deck_at_the_table_keeps_it_right() {
    let mut reader = builtin();
    let first = play_deck(CardStyle::FOUR_COLOUR, &mut reader, 4, (500.0, 500.0), true);
    assert!(first.sure_wrong.is_empty(), "{:?}", first.sure_wrong);
    assert_eq!(reader.colours_learned(), 4);
    assert!(reader.own());
    let second = play_deck(CardStyle::FOUR_COLOUR, &mut reader, 5, (500.0, 500.0), false);
    eprintln!("learned at the table: {second:?}");
    assert!(second.sure_wrong.is_empty(), "{:?}", second.sure_wrong);
    assert!(second.not_found.is_empty(), "{:?}", second.not_found);
    assert!(second.sure_right >= 44, "{second:?}");
}

#[test]
fn a_hand_overlapping_cards_and_the_shaded_paper_on_white() {
    let cal = cal();
    let mut r = Lcg(9);
    let (pn, an) = spot(0, &mut r, false, 500.0, 500.0);
    let c = 250.0;
    let items = vec![
        Item::Card { card: CardId::parse("AS").unwrap(), centre: pn, angle: an },
        Item::Card { card: CardId::parse("KD").unwrap(), centre: Pt::new(c + 125.0, c - 22.0), angle: 1.5 },
        Item::Card { card: CardId::parse("7C").unwrap(), centre: Pt::new(c + 135.0, c + 20.0), angle: 1.75 },
        Item::Card { card: CardId::parse("5H").unwrap(), centre: Pt::new(c, c + 125.0), angle: 0.1 },
    ];
    let scene = white(items, CardStyle::FOUR_COLOUR, 500.0, 500.0);
    let mut img = scene.render(&view(), 3.0);
    let south = view().homography(&scene).apply(Pt::new(c + 10.0, c + 135.0));
    effects::hand(&mut img, south, 220.0, -1.2);
    light(&mut img, 7);
    dump("hand", 0, &img, &cal);
    let p = scan_places(&img, &cal);
    assert!(matches!(p[0], Place::Card(_)), "{:?}", p[0]);
    assert!(matches!(p[1], Place::Covered | Place::Several(_)), "{:?}", p[1]);
    assert!(matches!(p[2], Place::Covered), "{:?}", p[2]);
    assert!(matches!(p[3], Place::Empty), "{:?}", p[3]);
    let img = render(&white(vec![], CardStyle::FOUR_COLOUR, 500.0, 500.0), 8);
    let p = scan_places(&img, &cal);
    assert!(p.iter().all(|p| matches!(p, Place::Empty)), "{p:?}");
    let img = render(&white(vec![Item::Card { card: CardId::parse("2D").unwrap(), centre: Pt::new(c - 95.0, c - 95.0), angle: 0.8 }], CardStyle::FOUR_COLOUR, 500.0, 500.0), 6);
    let p = scan_places(&img, &cal);
    assert!(matches!(p[0], Place::Between(3)) && matches!(p[3], Place::Between(0)), "{p:?}");
}

#[test]
fn one_card_on_white_paper_is_found_for_learn_this_deck() {
    let cal = cal();
    for (k, code) in ["KS", "AH", "TC", "3D", "QC"].iter().enumerate() {
        let item = Item::Card { card: CardId::parse(code).unwrap(), centre: Pt::new(200.0 + 25.0 * k as f64, 260.0), angle: 0.3 * k as f64 };
        let img = render(&white(vec![item], CardStyle::FOUR_COLOUR, 500.0, 500.0), 20 + k as u64);
        let found = table_cards(&img.to_gray(), &cal);
        assert_eq!(found.len(), 1, "{code}: {found:?}");
    }
}
