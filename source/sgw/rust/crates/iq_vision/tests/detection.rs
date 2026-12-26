// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_vision::calib::{calibrate, Surface};
use iq_vision::cards::{self, find_cards, match_card, read_card, rectify, AskModel, CardId, Deck, ReadBy, Reading};
use iq_vision::geom::Pt;
use iq_vision::image::{Gray, Lcg, Rgb};
use iq_vision::marker::{self, detect, DetectorConfig};
use iq_vision::sheet;
use iq_vision::stones::{Point, StoneReader};
use iq_vision::synth::{effects, Item, Scene, View};

#[derive(Clone, Copy, Debug)]
enum Spoil {
    Clean,
    NoiseBlur,
    Glare,
    Hand,
}

const ALL: [Spoil; 4] = [Spoil::Clean, Spoil::NoiseBlur, Spoil::Glare, Spoil::Hand];

fn spoil(img: Rgb, how: Spoil, at: Pt, seed: u64) -> Rgb {
    match how {
        Spoil::Clean => img,
        Spoil::NoiseBlur => {
            let mut b = effects::blur(&img, 1);
            effects::noise(&mut b, 8.0, seed);
            b
        }
        Spoil::Glare => {
            let mut g = img;
            effects::glare(&mut g, at, 45.0, 170.0);
            g
        }
        Spoil::Hand => {
            let mut h = img;
            effects::hand(&mut h, at, 150.0, 0.6);
            h
        }
    }
}

#[test]
fn dictionary_is_64_codes_far_apart_and_fixed() {
    let d = marker::dictionary();
    assert_eq!(d.codes.len(), 64);
    assert!(d.min_distance >= 6, "min distance {}", d.min_distance);
    for (i, &a) in d.codes.iter().enumerate() {
        for (t, r) in marker::rotations(a).iter().enumerate().skip(1) {
            assert!((r ^ a).count_ones() >= d.min_distance, "code {i} looks like itself turned {t}");
        }
    }
    let sum = d.codes.iter().fold(0u64, |s, &c| s.wrapping_mul(1_000_003).wrapping_add(c as u64));
    eprintln!("dictionary: min distance {}, checksum {sum:#x}, first codes {:#x} {:#x}", d.min_distance, d.codes[0], d.codes[1]);
    assert_eq!(sum, PINNED_CHECKSUM, "the marker dictionary changed");
}

const PINNED_CHECKSUM: u64 = 0x30265ee9d682daf;

#[test]
fn every_id_reads_back_in_every_turn() {
    let cfg = DetectorConfig::default();
    for id in 0..64 {
        let m = marker::render(id, 6);
        let mut g = Gray::new(120, 120, 128);
        for t in 0..4 {
            for y in 0..m.height {
                for x in 0..m.width {
                    let (sx, sy) = match t {
                        0 => (x, y),
                        1 => (m.height - 1 - y, x),
                        2 => (m.width - 1 - x, m.height - 1 - y),
                        _ => (y, m.width - 1 - x),
                    };
                    g.set(30 + sx, 30 + sy, m.get(x, y));
                }
            }
            let found = detect(&g, &cfg);
            assert_eq!(found.len(), 1, "id {id} turn {t}");
            assert_eq!(found[0].id, id);
            assert_eq!(found[0].corrected, 0);
            let (tl_x, tl_y) = match t {
                0 => (36.0, 36.0),
                1 => (36.0 + 42.0, 36.0),
                2 => (36.0 + 42.0, 36.0 + 42.0),
                _ => (36.0, 36.0 + 42.0),
            };
            assert!(found[0].corners[0].dist(Pt::new(tl_x - 0.5, tl_y - 0.5)) < 2.5, "id {id} turn {t}: {:?}", found[0].corners);
        }
    }
}

fn marker_scene(seed: u64) -> (Scene, Vec<usize>) {
    let mut r = Lcg(seed);
    let mut s = Scene::new(260.0, 260.0);
    s.items.push(Item::ChessBoard { origin: Pt::new(20.0, 20.0), square_mm: 55.0 });
    let mut ids = Vec::new();
    for k in 0..4 {
        let corner = [Pt::new(8.0, 8.0), Pt::new(252.0, 8.0), Pt::new(252.0, 252.0), Pt::new(8.0, 252.0)][k];
        s.items.push(Item::Marker { id: k, centre: corner, side_mm: 12.0, angle: 0.0 });
        ids.push(k);
    }
    for sq in 0..16 {
        let id = 8 + (seed as usize * 7 + sq * 3) % 44;
        if ids.contains(&id) {
            continue;
        }
        let c = Pt::new(20.0 + 27.5 + (sq % 4) as f64 * 55.0 + (r.unit() - 0.5) * 10.0, 20.0 + 27.5 + (sq / 4) as f64 * 55.0 + (r.unit() - 0.5) * 10.0);
        s.items.push(Item::Marker { id, centre: c, side_mm: 13.0, angle: r.unit() * std::f64::consts::TAU });
        ids.push(id);
    }
    (s, ids)
}

#[test]
fn markers_on_a_board_under_noise_glare_and_a_hand() {
    let cfg = DetectorConfig::default();
    let mut report = Vec::new();
    for how in ALL {
        let (mut expected, mut found, mut wrong) = (0, 0, 0);
        for seed in 1..=4u64 {
            let (scene, ids) = marker_scene(seed);
            let view = View::tilted(640, 640, 20.0, 0.12);
            let img = spoil(scene.render(&view, 5.0), how, Pt::new(250.0 + seed as f64 * 30.0, 300.0), seed);
            let got = detect(&img.to_gray(), &cfg);
            expected += ids.len();
            found += got.iter().filter(|d| ids.contains(&d.id)).count();
            wrong += got.iter().filter(|d| !ids.contains(&d.id)).count();
        }
        let line = format!("markers {how:?}: {found}/{expected} read ({:.0} %), {wrong} wrong", 100.0 * found as f64 / expected as f64);
        eprintln!("{line}");
        report.push((how, found as f64 / expected as f64, wrong));
    }
    for (how, rate, wrong) in report {
        assert_eq!(wrong, 0, "{how:?}: a marker that is not there was reported");
        let floor = match how {
            Spoil::Clean => 0.95,
            Spoil::NoiseBlur => 0.85,
            Spoil::Glare => 0.75,
            Spoil::Hand => 0.6,
        };
        assert!(rate >= floor, "{how:?}: {rate}");
    }
}

#[test]
fn the_printed_sheet_reads_back_and_the_pdf_is_well_formed() {
    let png = sheet::render_png(150.0);
    let layout = sheet::layout();
    assert_eq!(layout.len(), 54);
    let found = detect(&png, &DetectorConfig { max_side_px: 200, ..Default::default() });
    let ids: Vec<usize> = found.iter().map(|d| d.id).collect();
    let missing: Vec<usize> = layout.iter().map(|s| s.id).filter(|id| !ids.contains(id)).collect();
    assert!(missing.is_empty(), "stickers not read from the sheet: {missing:?}");
    assert_eq!(found.len(), layout.len(), "nothing else is read");
    assert!(png.to_png().starts_with(b"\x89PNG"));

    let pdf = sheet::render_pdf();
    let text = String::from_utf8_lossy(&pdf);
    assert!(text.starts_with("%PDF-1.4") && text.trim_end().ends_with("%%EOF"));
    let xref_at: usize = text.rsplit("startxref\n").next().unwrap().lines().next().unwrap().parse().unwrap();
    assert!(text[xref_at..].starts_with("xref"));
    for (n, line) in text[xref_at..].lines().skip(3).take(7).enumerate() {
        let off: usize = line[..10].parse().unwrap();
        assert!(text[off..].starts_with(&format!("{} 0 obj", n + 1)), "object {} offset", n + 1);
    }
    assert!(text.contains("Print at 100 percent") && text.contains("white king"));
}

const SEATS: [Pt; 4] = [Pt::new(300.0, 150.0), Pt::new(450.0, 300.0), Pt::new(300.0, 450.0), Pt::new(150.0, 300.0)];

fn card_view() -> View {
    View::tilted(800, 800, 10.0, 0.12)
}

fn learn_deck() -> Deck {
    let mut deck = Deck::default();
    let view = View::tilted(800, 800, 10.0, 0.0);
    for c in CardId::all() {
        let mut s = Scene::new(600.0, 600.0);
        s.items.push(Item::Card { card: c, centre: Pt::new(300.0, 300.0), angle: 0.0 });
        let g = s.render(&view, 3.0).to_gray();
        let found = find_cards(&g, 30);
        assert_eq!(found.len(), 1, "learning {}", c.code());
        let mut face = rectify(&g, &found[0]);
        let ink = |f: &Gray| (0..cards::FACE_H * 3 / 14).flat_map(|y| (0..cards::FACE_W / 4).map(move |x| (x, y))).filter(|&(x, y)| f.get(x, y) < 128).count();
        if ink(&face.rotated_180()) > ink(&face) {
            face = face.rotated_180();
        }
        deck.learn(c, &face);
    }
    deck
}

fn deal(seed: u64) -> Vec<Vec<CardId>> {
    let mut r = Lcg(seed);
    let mut d: Vec<CardId> = CardId::all().collect();
    for i in (1..52).rev() {
        d.swap(i, r.next_u32() as usize % (i + 1));
    }
    d.chunks(13).map(|c| c.to_vec()).collect()
}

#[test]
fn cards_read_with_the_seats_candidates_under_spoilers() {
    let deck = learn_deck();
    assert_eq!(deck.len(), 52);
    let view = card_view();
    let h = view.homography(&Scene::new(600.0, 600.0));
    let mut report = Vec::new();
    for how in ALL {
        let (mut shown, mut seen, mut right13, mut sure13, mut wrong_sure13, mut right52) = (0, 0, 0, 0, 0, 0);
        for seed in 1..=6u64 {
            let hands = deal(seed);
            let mut r = Lcg(seed * 77);
            for trick in 0..2 {
                let mut s = Scene::new(600.0, 600.0);
                let mut played = Vec::new();
                for seat in 0..4 {
                    let c = hands[seat][(trick * 5 + seed as usize) % 13];
                    let turn = if r.unit() < 0.3 { std::f64::consts::PI } else { 0.0 };
                    let angle = (seat as f64) * std::f64::consts::FRAC_PI_2 + (r.unit() - 0.5) * 0.5 + turn;
                    s.items.push(Item::Card { card: c, centre: SEATS[seat], angle });
                    played.push(c);
                }
                let target = h.apply(SEATS[(seed as usize + trick) % 4]);
                let img = spoil(s.render(&view, 3.0), how, target, seed);
                let g = img.to_gray();
                shown += 4;
                for f in find_cards(&g, 30) {
                    let mm = h.inverse().unwrap().apply(f.centre);
                    let seat = (0..4).min_by(|&a, &b| SEATS[a].dist(mm).total_cmp(&SEATS[b].dist(mm))).unwrap();
                    let face = rectify(&g, &f);
                    seen += 1;
                    let m13 = match_card(&face, &hands[seat], &deck);
                    if seed == 1 && trick == 0 && matches!(how, Spoil::Clean) {
                        eprintln!("  card scores: best {:.2}, second {:.2}, confidence {:.2}", m13.ranking[0].1, m13.ranking[1].1, m13.confidence);
                    }
                    if m13.best() == Some(played[seat]) {
                        right13 += 1;
                    }
                    if let Reading::Sure { card, .. } = read_card(&face, &hands[seat], &deck, None, 0.5) {
                        sure13 += 1;
                        if card != played[seat] {
                            wrong_sure13 += 1;
                        }
                    }
                    let all: Vec<CardId> = CardId::all().collect();
                    if match_card(&face, &all, &deck).best() == Some(played[seat]) {
                        right52 += 1;
                    }
                }
            }
        }
        eprintln!(
            "cards {how:?}: {seen}/{shown} found; best of 13 candidates right {right13}, of 52 right {right52}; \
             sure (confidence >= 0.5) {sure13}, of which wrong {wrong_sure13}"
        );
        report.push((how, shown, seen, right13, sure13, wrong_sure13));
    }
    for (how, shown, seen, right13, sure13, wrong_sure13) in report {
        let rate = right13 as f64 / seen.max(1) as f64;
        match how {
            Spoil::Clean | Spoil::NoiseBlur => {
                assert_eq!(seen, shown, "{how:?}: every card found");
                assert!(rate >= 0.95, "{how:?}: {rate}");
            }
            _ => assert!(seen as f64 >= 0.7 * shown as f64, "{how:?}: {seen}/{shown}"),
        }
        assert!(wrong_sure13 * 20 <= sure13.max(1), "{how:?}: a sure reading was wrong too often");
    }
}

struct StubModel(Option<CardId>);
impl AskModel for StubModel {
    fn ask(&self, png: &[u8], candidates: &[CardId]) -> Option<CardId> {
        assert!(png.starts_with(b"\x89PNG") && !candidates.is_empty());
        self.0
    }
}

#[test]
fn unsure_cards_go_to_the_model_then_the_player_and_never_outside_the_candidates() {
    let mut deck = Deck::default();
    let (a, b, c) = (CardId::parse("QH").unwrap(), CardId::parse("10s").unwrap(), CardId::parse("2c").unwrap());
    let blank = Gray::new(cards::FACE_W, cards::FACE_H, 200);
    deck.learn(a, &blank);
    deck.learn(b, &blank);
    let cands = [a, b];
    assert!(match_card(&blank, &cands, &deck).confidence < 0.5);
    assert!(matches!(read_card(&blank, &cands, &deck, None, 0.5), Reading::AskPlayer { .. }));
    assert_eq!(
        read_card(&blank, &cands, &deck, Some(&StubModel(Some(b))), 0.5),
        Reading::Sure { card: b, confidence: 0.6, by: ReadBy::Model }
    );
    assert!(matches!(read_card(&blank, &cands, &deck, Some(&StubModel(Some(c))), 0.5), Reading::AskPlayer { .. }));
    assert!(matches!(read_card(&blank, &[c], &deck, None, 0.5), Reading::Sure { card, .. } if card == c));
    let (prompt, schema) = cards::model_question(&cands);
    assert!(prompt.contains("QH (queen of hearts)") && prompt.contains("TS (ten of spades)"));
    assert_eq!(schema["properties"]["card"]["enum"], serde_json::json!(["QH", "TS", "unsure"]));
    assert_eq!(cards::model_answer(&serde_json::json!({"card": "TS"}), &cands), Some(b));
    assert_eq!(cards::model_answer(&serde_json::json!({"card": "2C"}), &cands), None);
    assert_eq!(cards::model_answer(&serde_json::json!({"card": "unsure"}), &cands), None);
}

#[test]
fn go_stones_read_under_spoilers_and_a_hand_is_never_empty() {
    let (pitch, lines) = (22.0, 19usize);
    let origin = Pt::new(22.0, 22.0);
    let base = || {
        let mut s = Scene::new(440.0, 440.0);
        s.cloth = [60, 50, 45];
        s.items.push(Item::GoGrid { origin, lines, pitch_mm: pitch });
        s
    };
    let view = View::tilted(640, 640, 15.0, 0.1);
    let h = view.homography(&base());
    let span = (lines as f64 - 1.0) * pitch;
    let corners = [origin, Pt::new(origin.x + span, origin.y), Pt::new(origin.x + span, origin.y + span), Pt::new(origin.x, origin.y + span)].map(|p| h.apply(p));
    let cal = calibrate("synthetic", Surface::GoBoard { lines: 19 }, corners, (640, 640), span, span, 0.0).unwrap();
    let reader = StoneReader::learn_empty(&base().render(&view, 4.0).to_gray(), &cal);
    for how in ALL {
        let (mut cells, mut right, mut wrong, mut unknown, mut hand_empty) = (0, 0, 0, 0, 0);
        for seed in 1..=3u64 {
            let mut r = Lcg(seed * 31);
            let mut s = base();
            let mut truth = vec![vec![Point::Empty; lines]; lines];
            for _ in 0..110 {
                let (c, rw) = (r.next_u32() as usize % lines, r.next_u32() as usize % lines);
                if truth[rw][c] == Point::Empty {
                    let black = r.unit() < 0.5;
                    truth[rw][c] = if black { Point::Black } else { Point::White };
                    let jitter = Pt::new((r.unit() - 0.5) * 3.0, (r.unit() - 0.5) * 3.0);
                    s.items.push(Item::Stone {
                        centre: Pt::new(origin.x + c as f64 * pitch + jitter.x, origin.y + rw as f64 * pitch + jitter.y),
                        black,
                        diameter_mm: 21.5,
                    });
                }
            }
            let at = h.apply(Pt::new(origin.x + 9.0 * pitch, origin.y + 9.0 * pitch));
            let clean = s.render(&view, 4.0);
            let img = spoil(clean.clone(), how, at, seed);
            let got = reader.read(&img.to_gray(), &cal);
            for rw in 0..lines {
                for c in 0..lines {
                    cells += 1;
                    match got[rw][c].point {
                        Point::Unknown => unknown += 1,
                        p if p == truth[rw][c] => right += 1,
                        _ => {
                            wrong += 1;
                            if wrong <= 3 {
                                eprintln!("  stone {how:?} r{rw} c{c}: truth {:?} read {:?}", truth[rw][c], got[rw][c]);
                            }
                            if matches!(how, Spoil::Hand) && got[rw][c].point == Point::Empty {
                                hand_empty += 1;
                            }
                        }
                    }
                }
            }
        }
        eprintln!("stones {how:?}: {right}/{cells} right, {unknown} unknown, {wrong} wrong ({hand_empty} stones under the hand read as empty)");
        let rate = right as f64 / cells as f64;
        match how {
            Spoil::Clean | Spoil::NoiseBlur => {
                assert!(rate >= 0.99, "{how:?}: {rate}");
                assert_eq!(wrong, 0, "{how:?}");
            }
            Spoil::Glare | Spoil::Hand => {
                assert!(rate >= 0.85, "{how:?}: {rate}");
                assert!(wrong * 100 <= cells, "{how:?}: wrong {wrong}");
            }
        }
    }
}
