// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::calib::Calibration;
use crate::cards::{self, CardId, Deck, FoundCard, FACE_H, FACE_W};
use crate::geom::{Homography, Pt};
use crate::image::{Gray, Rgb};

pub const CARD_W_MM: f64 = 63.0;
pub const CARD_H_MM: f64 = 88.0;

pub const IX_W: usize = 2 * FACE_W;
pub const IX_H: usize = 2 * FACE_H;

pub const BETWEEN_DEG: f64 = 7.0;

#[derive(Clone, Debug)]
pub struct PlacedCard {
    pub found: FoundCard,
    pub at_mm: Pt,
    pub face: Rgb,
    pub off_mm: f64,
}

#[derive(Clone, Debug)]
pub enum Place {
    Empty,
    Card(PlacedCard),
    Several(usize),
    Covered,
    Between(u8),
}

pub fn px_per_mm(cal: &Calibration, mm: Pt) -> f64 {
    let a = cal.picture_point(mm);
    let b = cal.picture_point(Pt::new(mm.x + 10.0, mm.y));
    let c = cal.picture_point(Pt::new(mm.x, mm.y + 10.0));
    (a.dist(b) + a.dist(c)) / 20.0
}

fn centre(cal: &Calibration) -> Pt {
    Pt::new(cal.width_mm / 2.0, cal.height_mm / 2.0)
}

pub fn seat_edge(cal: &Calibration, seat: u8) -> Pt {
    let north = match cal.surface {
        crate::calib::Surface::CardTable { north } => north,
        _ => 0,
    };
    let (w, h) = (cal.width_mm, cal.height_mm);
    let mids = [Pt::new(w / 2.0, 0.0), Pt::new(w, h / 2.0), Pt::new(w / 2.0, h), Pt::new(0.0, h / 2.0)];
    mids[((north + seat) % 4) as usize]
}

pub fn place_centre(cal: &Calibration, seat: u8) -> Pt {
    let c = centre(cal);
    let e = seat_edge(cal, seat);
    Pt::new(c.x + (e.x - c.x) * 0.55, c.y + (e.y - c.y) * 0.55)
}

fn angle_of(c: Pt, p: Pt) -> f64 {
    (p.y - c.y).atan2(p.x - c.x).to_degrees()
}

fn wrap180(d: f64) -> f64 {
    (d + 540.0).rem_euclid(360.0) - 180.0
}

pub fn rectify_rgb(img: &Rgb, c: &FoundCard, w: usize, h: usize) -> Rgb {
    let dst = [Pt::new(0.0, 0.0), Pt::new(w as f64, 0.0), Pt::new(w as f64, h as f64), Pt::new(0.0, h as f64)];
    let m = Homography::from_points(&dst, &c.corners).unwrap_or(Homography::IDENTITY);
    let mut out = Rgb::new(w, h, [0, 0, 0]);
    for y in 0..h {
        for x in 0..w {
            let p = m.apply(Pt::new(x as f64 + 0.5, y as f64 + 0.5));
            let px = rgb_sample(img, p.x - 0.5, p.y - 0.5);
            let i = (y * w + x) * 3;
            out.data[i..i + 3].copy_from_slice(&px);
        }
    }
    out
}

fn rgb_sample(img: &Rgb, x: f64, y: f64) -> [u8; 3] {
    if !(x.is_finite() && y.is_finite()) {
        return [0; 3];
    }
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (xi, yi) = (x0 as i64, y0 as i64);
    let get = |dx: i64, dy: i64, k: usize| -> f64 {
        let (px, py) = (xi + dx, yi + dy);
        if px < 0 || py < 0 || px as usize >= img.width || py as usize >= img.height {
            0.0
        } else {
            img.data[(py as usize * img.width + px as usize) * 3 + k] as f64
        }
    };
    let mut out = [0u8; 3];
    for (k, o) in out.iter_mut().enumerate() {
        let v = get(0, 0, k) * (1.0 - fx) * (1.0 - fy) + get(1, 0, k) * fx * (1.0 - fy) + get(0, 1, k) * (1.0 - fx) * fy + get(1, 1, k) * fx * fy;
        *o = v.round().clamp(0.0, 255.0) as u8;
    }
    out
}

fn rgb_resized(img: &Rgb, w: usize, h: usize) -> Rgb {
    let (sx, sy) = (img.width as f64 / w.max(1) as f64, img.height as f64 / h.max(1) as f64);
    let mut out = Rgb::new(w, h, [0, 0, 0]);
    for y in 0..h {
        for x in 0..w {
            let px = rgb_sample(img, (x as f64 + 0.5) * sx - 0.5, (y as f64 + 0.5) * sy - 0.5);
            out.data[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&px);
        }
    }
    out
}

fn inside(poly: &[Pt; 4], p: Pt) -> bool {
    let mut sign = 0.0f64;
    for i in 0..4 {
        let (a, b) = (poly[i], poly[(i + 1) % 4]);
        let cr = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        if cr != 0.0 {
            if sign != 0.0 && cr.signum() != sign {
                return false;
            }
            sign = cr.signum();
        }
    }
    true
}

pub fn table_cards(g: &Gray, cal: &Calibration) -> Vec<FoundCard> {
    cards_and_ink(g, cal).0
}

fn cards_and_ink(g: &Gray, cal: &Calibration) -> (Vec<FoundCard>, Option<Vec<crate::inkcards::InkGroup>>) {
    let c = centre(cal);
    let k = px_per_mm(cal, c);
    let min_side = ((CARD_W_MM * k * 0.6) as usize).max(12);
    let mut out: Vec<FoundCard> = cards::find_cards(g, min_side)
        .into_iter()
        .filter(|f| {
            let k = px_per_mm(cal, cal.table_point(f.centre));
            let short = f.corners[0].dist(f.corners[1]).max(f.corners[2].dist(f.corners[3]));
            let long = f.corners[1].dist(f.corners[2]).max(f.corners[3].dist(f.corners[0]));
            let (sw, sl) = (short / (CARD_W_MM * k), long / (CARD_H_MM * k));
            (0.75..=1.3).contains(&sw) && (0.75..=1.3).contains(&sl)
        })
        .collect();
    if crate::inkcards::surface_level(g, cal) < crate::inkcards::LIGHT_SURFACE {
        return (out, None);
    }
    let groups = crate::inkcards::ink_groups(g, cal);
    for grp in &groups {
        if let Some(f) = &grp.card
            && !out.iter().any(|q| inside(&q.corners, f.centre))
        {
            out.push(f.clone());
        }
    }
    (out, Some(groups))
}

pub fn scan_places(img: &Rgb, cal: &Calibration) -> [Place; 4] {
    let g = img.to_gray();
    let c = centre(cal);
    let reach = cal.width_mm.max(cal.height_mm) * 0.6;
    let mut per_seat: [Vec<PlacedCard>; 4] = Default::default();
    let mut between: [Option<u8>; 4] = [None; 4];
    let mut card_polys: Vec<[Pt; 4]> = vec![];
    let (found, ink) = cards_and_ink(&g, cal);
    for f in found.iter().cloned() {
        let at_mm = cal.table_point(f.centre);
        if at_mm.dist(c) > reach {
            continue;
        }
        let Some(seat) = cal.seat_of(at_mm) else { continue };
        card_polys.push(f.corners.map(|p| cal.table_point(p)));
        let axis = angle_of(c, seat_edge(cal, seat));
        let d = wrap180(angle_of(c, at_mm) - axis);
        if at_mm.dist(c) > 20.0 && d.abs() > 45.0 - BETWEEN_DEG {
            let other = if d > 0.0 { (seat + 1) % 4 } else { (seat + 3) % 4 };
            between[seat as usize] = Some(other);
            between[other as usize] = Some(seat);
            continue;
        }
        let off_mm = at_mm.dist(place_centre(cal, seat));
        let face = rectify_rgb(img, &f, IX_W, IX_H);
        per_seat[seat as usize].push(PlacedCard { found: f, at_mm, face, off_mm });
    }
    let covered = match &ink {
        Some(groups) => covered_by_ink(cal, groups, &found),
        None => covered_quarters(&g, cal, &card_polys),
    };
    let mut out: [Place; 4] = [Place::Empty, Place::Empty, Place::Empty, Place::Empty];
    for s in 0..4 {
        let v = std::mem::take(&mut per_seat[s]);
        out[s] = if let Some(o) = between[s] {
            Place::Between(o)
        } else if v.len() > 1 {
            Place::Several(v.len())
        } else if covered[s] {
            Place::Covered
        } else if let Some(pc) = v.into_iter().next() {
            Place::Card(pc)
        } else {
            Place::Empty
        };
    }
    out
}

pub const COVERED_MM2: f64 = 2000.0;

fn covered_quarters(g: &Gray, cal: &Calibration, cards: &[[Pt; 4]]) -> [bool; 4] {
    let step = 4.0;
    let c = centre(cal);
    let r = cal.width_mm.min(cal.height_mm) * 0.5;
    let mut pts = vec![];
    let mut y = step / 2.0;
    while y < cal.height_mm {
        let mut x = step / 2.0;
        while x < cal.width_mm {
            let p = Pt::new(x, y);
            if p.dist(c) <= r {
                let px = cal.picture_point(p);
                pts.push((p, g.sample(px.x - 0.5, px.y - 0.5)));
            }
            x += step;
        }
        y += step;
    }
    if pts.is_empty() {
        return [false; 4];
    }
    let mut vals: Vec<f64> = pts.iter().map(|p| p.1).collect();
    vals.sort_by(|a, b| a.total_cmp(b));
    let med = vals[vals.len() / 2];
    let mut area = [0.0f64; 4];
    for (p, v) in pts {
        if (v - med).abs() < 45.0 {
            continue;
        }
        if cards.iter().any(|q| inside(q, p) || q.iter().zip(q.iter().cycle().skip(1)).any(|(a, b)| seg_dist(*a, *b, p) < 4.0)) {
            continue;
        }
        if let Some(s) = cal.seat_of(p) {
            area[s as usize] += step * step;
        }
    }
    area.map(|a| a >= COVERED_MM2)
}

pub const COVERED_INK_MM2: f64 = 250.0;

fn covered_by_ink(cal: &Calibration, groups: &[crate::inkcards::InkGroup], cards: &[FoundCard]) -> [bool; 4] {
    let mut area = [0.0f64; 4];
    for grp in groups.iter().filter(|g| g.card.is_none()) {
        let mm = cal.table_point(grp.rect.centre);
        let k = px_per_mm(cal, mm);
        for &(x, y) in &grp.px {
            let p = Pt::new(x as f64 + 0.5, y as f64 + 0.5);
            if cards.iter().any(|c| inside(&c.corners, p)) {
                continue;
            }
            let t = cal.table_point(p);
            if !(2.0..=cal.width_mm - 2.0).contains(&t.x) || !(2.0..=cal.height_mm - 2.0).contains(&t.y) {
                continue;
            }
            if let Some(s) = cal.seat_of(t) {
                area[s as usize] += 1.0 / (k * k);
            }
        }
    }
    area.map(|a| a >= COVERED_INK_MM2)
}

fn seg_dist(a: Pt, b: Pt, p: Pt) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((p.x - a.x) * dx + (p.y - a.y) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    Pt::new(a.x + t * dx, a.y + t * dy).dist(p)
}

const RANK_BOX: (f64, f64, f64, f64) = (1.5, 1.5, 17.0, 12.5);
const SUIT_BOX: (f64, f64, f64, f64) = (1.5, 11.5, 11.0, 20.5);
const SHIFT: i64 = 5;

fn mm_box(b: (f64, f64, f64, f64)) -> (usize, usize, usize, usize) {
    let u = IX_W as f64 / CARD_W_MM;
    ((b.0 * u) as usize, (b.1 * u) as usize, (b.2 * u).ceil() as usize, (b.3 * u).ceil() as usize)
}

fn crop(g: &Gray, b: (usize, usize, usize, usize), dx: i64, dy: i64) -> Vec<f32> {
    let mut v = Vec::with_capacity((b.2 - b.0) * (b.3 - b.1));
    for y in b.1..b.3 {
        for x in b.0..b.2 {
            v.push(g.get_or(x as i64 + dx, y as i64 + dy, 255) as f32);
        }
    }
    v
}

fn ncc(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len() as f32;
    let (ma, mb) = (a.iter().sum::<f32>() / n, b.iter().sum::<f32>() / n);
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        let (dx, dy) = (x - ma, y - mb);
        sab += dx * dy;
        saa += dx * dx;
        sbb += dy * dy;
    }
    sab / (saa * sbb).sqrt().max(1e-3)
}

fn best_ncc(g: &Gray, b: (usize, usize, usize, usize), t: &[f32]) -> f32 {
    let mut best = -1.0f32;
    for dy in -SHIFT..=SHIFT {
        for dx in -SHIFT..=SHIFT {
            best = best.max(ncc(&crop(g, b, dx, dy), t));
        }
    }
    best
}

#[derive(Clone, Debug, Default)]
pub struct IndexReader {
    ranks: Vec<Vec<f32>>,
    suits: Vec<Vec<f32>>,
    own_ranks: Vec<Option<(Vec<f32>, u32)>>,
    own_suits: Vec<Option<(Vec<f32>, u32)>>,
    own_colours: Vec<Option<([f32; 3], u32)>>,
}

impl IndexReader {
    pub fn builtin() -> IndexReader {
        let mut r = IndexReader { ranks: vec![], suits: vec![], own_ranks: vec![None; 13], own_suits: vec![None; 4], own_colours: vec![None; 4] };
        for rank in 0..13u8 {
            let f = crate::synth::card_face(CardId::new(rank, 3), IX_W, IX_H).to_gray();
            r.ranks.push(crop(&f, mm_box(RANK_BOX), 0, 0));
        }
        for suit in 0..4u8 {
            let f = crate::synth::card_face(CardId::new(12, suit), IX_W, IX_H).to_gray();
            r.suits.push(crop(&f, mm_box(SUIT_BOX), 0, 0));
        }
        r
    }

    pub fn from_deck(deck: &Deck) -> IndexReader {
        let mut r = IndexReader::builtin();
        for c in CardId::all() {
            if let Some(f) = deck.face(c) {
                r.learn(c, f);
            }
        }
        r
    }

    pub fn learn(&mut self, card: CardId, upright_face: &Gray) {
        let f = upright_face.resized(IX_W, IX_H);
        for (list, key, tpl) in [(&mut self.own_ranks, card.rank(), crop(&f, mm_box(RANK_BOX), 0, 0)), (&mut self.own_suits, card.suit(), crop(&f, mm_box(SUIT_BOX), 0, 0))] {
            let slot = &mut list[key as usize];
            match slot {
                None => *slot = Some((tpl, 1)),
                Some((t, n)) => {
                    *n += 1;
                    let w = 1.0 / *n as f32;
                    for (a, b) in t.iter_mut().zip(tpl) {
                        *a = *a * (1.0 - w) + b * w;
                    }
                }
            }
        }
    }

    pub fn learn_seen(&mut self, card: CardId, face: &Rgb) {
        let rgb = if (face.width, face.height) == (IX_W, IX_H) { face.clone() } else { rgb_resized(face, IX_W, IX_H) };
        let g = rgb.to_gray();
        self.learn(card, &g);
        self.learn(card, &g.rotated_180());
        if let Some(c) = crate::inkcards::face_ink(&rgb).colour {
            if self.own_colours.len() < 4 {
                self.own_colours.resize(4, None);
            }
            let slot = &mut self.own_colours[card.suit() as usize];
            match slot {
                None => *slot = Some((c, 1)),
                Some((t, n)) => {
                    *n += 1;
                    let w = 1.0 / *n as f32;
                    for (a, b) in t.iter_mut().zip(c) {
                        *a = *a * (1.0 - w) + b * w;
                    }
                }
            }
        }
    }

    pub fn colours_learned(&self) -> usize {
        self.own_colours.iter().flatten().count()
    }

    pub fn learned(&self) -> (usize, usize) {
        (self.own_ranks.iter().flatten().count(), self.own_suits.iter().flatten().count())
    }

    pub fn own(&self) -> bool {
        self.learned() == (13, 4)
    }

    fn templates(&self) -> (Vec<&[f32]>, Vec<&[f32]>) {
        if self.own() {
            (self.own_ranks.iter().flatten().map(|t| t.0.as_slice()).collect(), self.own_suits.iter().flatten().map(|t| t.0.as_slice()).collect())
        } else {
            (self.ranks.iter().map(|t| t.as_slice()).collect(), self.suits.iter().map(|t| t.as_slice()).collect())
        }
    }

    pub fn scores(&self, face: &Rgb) -> [f32; 52] {
        let resized;
        let face = if (face.width, face.height) == (IX_W, IX_H) {
            face
        } else {
            resized = rgb_resized(face, IX_W, IX_H);
            &resized
        };
        let g = face.to_gray();
        let turned = g.rotated_180();
        let (ranks, suits) = self.templates();
        let own = self.own();
        let mut rv = vec![0f32; ranks.len()];
        let mut sv = vec![0f32; suits.len()];
        for gg in [&g, &turned] {
            for (r, t) in ranks.iter().enumerate() {
                rv[r] += 0.5 * best_ncc(gg, mm_box(RANK_BOX), t);
            }
            for (s, t) in suits.iter().enumerate() {
                sv[s] += 0.5 * best_ncc(gg, mm_box(SUIT_BOX), t);
            }
        }
        let ink = crate::inkcards::face_ink(face);
        let mut rank_ev = [0f32; 13];
        for (r, e) in rank_ev.iter_mut().enumerate() {
            let t = rv.get(r).copied().unwrap_or(0.0);
            *e = match ink.pips {
                Some(n) => {
                    let p = if r as u8 == if n == 1 { 12 } else { n - 2 } { 0.95 } else { -0.2 };
                    if own { 0.5 * (p + t) } else { p }
                }
                None if ink.court => match ((9..=11).contains(&r), own) {
                    (true, true) => t,
                    (true, false) => 0.55 + 0.05 * t,
                    (false, _) => t - 0.6,
                },
                None => t,
            };
        }
        let shape: Option<[f32; 4]> = (!ink.signs.is_empty()).then(|| {
            let total: f32 = ink.signs.iter().map(|sg| sg.1 as f32).sum::<f32>().max(1.0);
            let mut m = [0f32; 4];
            for (like, n) in &ink.signs {
                for s in 0..4 {
                    m[s] += like[s] * *n as f32 / total;
                }
            }
            m
        });
        let mut suit_ev = [0f32; 4];
        for (s, e) in suit_ev.iter_mut().enumerate() {
            let t = sv.get(s).copied().unwrap_or(0.0);
            *e = match shape {
                Some(m) => {
                    let top = m.iter().copied().fold(0f32, f32::max);
                    let by_shape = (((top - 0.45) * 2.2).min(0.95) - 2.0 * (top - m[s] - 0.05).max(0.0)).clamp(-1.0, 1.0);
                    if own { 0.5 * (by_shape + t) } else { by_shape }
                }
                None => {
                    if own {
                        t
                    } else {
                        t - 0.25
                    }
                }
            };
        }
        if let Some(c) = ink.colour {
            let dist = |a: &[f32; 3]| ((a[0] - c[0]).powi(2) + (a[1] - c[1]).powi(2) + (a[2] - c[2]).powi(2)).sqrt();
            let near_one = self.own_colours.iter().flatten().any(|(a, _)| dist(a) < 0.08);
            for (s, e) in suit_ev.iter_mut().enumerate() {
                if let Some(Some((a, _))) = self.own_colours.get(s)
                    && near_one
                    && dist(a) > 0.16
                {
                    *e -= 0.25;
                }
            }
        }
        let mut out = [0.0f32; 52];
        for c in CardId::all() {
            out[c.0 as usize] = 0.5 * (rank_ev[c.rank() as usize] + suit_ev[c.suit() as usize]);
        }
        out
    }
}

#[derive(Clone, Debug)]
pub enum CardReader {
    Deck(Deck),
    Index(IndexReader),
}

impl CardReader {
    pub fn rank(&self, face: &Rgb, candidates: &[CardId]) -> Vec<(CardId, f32)> {
        match self {
            CardReader::Deck(d) => cards::match_card(&face.to_gray(), candidates, d).ranking,
            CardReader::Index(r) => {
                let s = r.scores(face);
                let mut v: Vec<(CardId, f32)> = candidates.iter().map(|&c| (c, s[c.0 as usize])).collect();
                v.sort_by(|a, b| b.1.total_cmp(&a.1));
                v
            }
        }
    }
}

pub fn confidence(best: f32, second: Option<f32>) -> f32 {
    let alike = ((best - 0.35) / 0.35).clamp(0.0, 1.0);
    match second {
        None => alike,
        Some(s) => (((best - s) / 0.12).clamp(0.0, 1.0) * alike).sqrt(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum PlaceReading {
    Empty,
    Card { card: CardId, confidence: f32, sure: bool, ranking: Vec<(CardId, f32)> },
    Several(usize),
    Covered,
    Between(u8),
}

pub fn read_places(places: &[Place; 4], reader: &CardReader, candidates: &[CardId], sure_at: f32) -> [PlaceReading; 4] {
    let mut rankings: Vec<(usize, Vec<(CardId, f32)>)> = vec![];
    for (s, p) in places.iter().enumerate() {
        if let Place::Card(pc) = p {
            rankings.push((s, reader.rank(&pc.face, candidates)));
        }
    }
    let top: Vec<Vec<(CardId, f32)>> = rankings.iter().map(|r| r.1.iter().take(6).copied().collect()).collect();
    let mut best: (f32, Vec<usize>) = (f32::MIN, vec![0; top.len()]);
    let mut idx = vec![0usize; top.len()];
    fn walk(top: &[Vec<(CardId, f32)>], i: usize, idx: &mut Vec<usize>, best: &mut (f32, Vec<usize>)) {
        if i == top.len() {
            let cards: Vec<CardId> = idx.iter().enumerate().map(|(k, &j)| top[k][j].0).collect();
            if (1..cards.len()).any(|a| cards[..a].contains(&cards[a])) {
                return;
            }
            let sum: f32 = idx.iter().enumerate().map(|(k, &j)| top[k][j].1).sum();
            if sum > best.0 {
                *best = (sum, idx.clone());
            }
            return;
        }
        for j in 0..top[i].len() {
            idx[i] = j;
            walk(top, i + 1, idx, best);
        }
    }
    if top.iter().all(|t| !t.is_empty()) {
        walk(&top, 0, &mut idx, &mut best);
    }
    let mut out: [PlaceReading; 4] = [PlaceReading::Empty, PlaceReading::Empty, PlaceReading::Empty, PlaceReading::Empty];
    for (s, p) in places.iter().enumerate() {
        out[s] = match p {
            Place::Empty => PlaceReading::Empty,
            Place::Several(n) => PlaceReading::Several(*n),
            Place::Covered => PlaceReading::Covered,
            Place::Between(o) => PlaceReading::Between(*o),
            Place::Card(_) => PlaceReading::Empty,
        };
    }
    for (k, (s, ranking)) in rankings.iter().enumerate() {
        let Some(&(card, score)) = top[k].get(best.1[k]) else {
            out[*s] = PlaceReading::Covered;
            continue;
        };
        let conf = if best.1[k] == 0 { confidence(score, ranking.get(1).map(|r| r.1)) } else { 0.0 };
        out[*s] = PlaceReading::Card { card, confidence: conf, sure: conf >= sure_at, ranking: ranking.iter().take(4).copied().collect() };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calib::{self, Surface};
    use crate::image::Lcg;
    use crate::synth::{effects, Item, Scene, View};

    const AREA: f64 = 500.0;
    const PX: usize = 900;
    const PPM: f64 = 3.0;

    fn view() -> View {
        View::tilted(PX, PX, 40.0, 0.06)
    }

    fn cal(north: u8) -> Calibration {
        calib::calibrate("synthetic", Surface::CardTable { north }, view().corners_px, (PX, PX), AREA, AREA, 900.0).unwrap()
    }

    fn spot(seat: u8, r: &mut Lcg, quarter: bool) -> (Pt, f64) {
        let c = AREA / 2.0;
        let j = |r: &mut Lcg| (r.unit() - 0.5) * 30.0;
        let p = match seat {
            0 => Pt::new(c + j(r), c - 125.0 + j(r)),
            1 => Pt::new(c + 125.0 + j(r), c + j(r)),
            2 => Pt::new(c + j(r), c + 125.0 + j(r)),
            _ => Pt::new(c - 125.0 + j(r), c + j(r)),
        };
        let base = [std::f64::consts::PI, std::f64::consts::FRAC_PI_2, 0.0, -std::f64::consts::FRAC_PI_2][seat as usize];
        (p, base + (r.unit() - 0.5) * 0.2 + if quarter { std::f64::consts::FRAC_PI_2 } else { 0.0 })
    }

    fn render(items: Vec<Item>, seed: u64, glare_on: Option<Pt>) -> Rgb {
        let mut s = Scene::new(AREA, AREA);
        s.items = items;
        let mut img = s.render(&view(), PPM);
        if let Some(at) = glare_on {
            effects::glare(&mut img, view().homography(&s).apply(at), 22.0, 80.0);
        }
        effects::noise(&mut img, 4.0, seed);
        img
    }

    fn read_tricks(reader: &CardReader, what: &str) -> (usize, usize, usize) {
        let cal = cal(0);
        let mut r = Lcg(7);
        let (mut right, mut unsure, mut wrong) = (0, 0, 0);
        for trick in 0..20u64 {
            let mut deck: Vec<CardId> = CardId::all().collect();
            let mut cards = vec![];
            for _ in 0..4 {
                cards.push(deck.remove(r.next_u32() as usize % deck.len()));
            }
            let mut items = vec![];
            let mut at = vec![];
            for (s, &c) in cards.iter().enumerate() {
                let (p, a) = spot(s as u8, &mut r, trick % 5 == s as u64);
                items.push(Item::Card { card: c, centre: p, angle: a });
                at.push(p);
            }
            let img = render(items, trick, Some(at[(trick % 4) as usize]));
            let places = scan_places(&img, &cal);
            let all: Vec<CardId> = CardId::all().collect();
            let read = read_places(&places, reader, &all, 0.5);
            for s in 0..4 {
                match &read[s] {
                    PlaceReading::Card { card, sure: true, .. } if *card == cards[s] => right += 1,
                    PlaceReading::Card { card, sure: false, .. } if *card == cards[s] => unsure += 1,
                    other => {
                        wrong += 1;
                        eprintln!("trick {trick} seat {s}: {:?} read {:?}", cards[s].code(), other);
                    }
                }
            }
        }
        eprintln!("four places, {what}: {right} sure and right, {unsure} right but not sure, {wrong} wrong or unread (of 80)");
        (right, unsure, wrong)
    }

    #[test]
    fn four_cards_are_read_in_their_places() {
        let (right, _, wrong) = read_tricks(&CardReader::Index(IndexReader::builtin()), "corner index");
        assert_eq!(wrong, 0);
        assert!(right >= 50, "{right}");
        let mut deck = Deck::default();
        for c in CardId::all() {
            deck.learn(c, &crate::synth::card_face(c, FACE_W, FACE_H).to_gray());
        }
        let (right, _, wrong) = read_tricks(&CardReader::Deck(deck), "learned deck");
        assert_eq!(wrong, 0);
        assert!(right >= 72, "{right}");
    }

    #[test]
    fn places_follow_the_north_edge() {
        let mut r = Lcg(3);
        let (p, a) = spot(0, &mut r, false);
        let img = render(vec![Item::Card { card: CardId::parse("QH").unwrap(), centre: p, angle: a }], 1, None);
        assert!(matches!(scan_places(&img, &cal(0))[0], Place::Card(_)));
        assert!(matches!(scan_places(&img, &cal(3))[1], Place::Card(_)));
        let read = read_places(&scan_places(&img, &cal(0)), &CardReader::Index(IndexReader::builtin()), &CardId::all().collect::<Vec<_>>(), 0.5);
        assert!(matches!(&read[0], PlaceReading::Card { card, .. } if card.code() == "QH"), "{read:?}");
        assert!(matches!(read[1], PlaceReading::Empty));
    }

    #[test]
    fn a_hand_two_cards_and_a_card_between_places() {
        let cal = cal(0);
        let mut r = Lcg(11);
        let c = AREA / 2.0;
        let (pn, an) = spot(0, &mut r, false);
        let items = vec![
            Item::Card { card: CardId::parse("AS").unwrap(), centre: pn, angle: an },
            Item::Card { card: CardId::parse("KS").unwrap(), centre: Pt::new(c + 125.0, c - 20.0), angle: 1.5 },
            Item::Card { card: CardId::parse("QS").unwrap(), centre: Pt::new(c + 135.0, c + 25.0), angle: 1.7 },
        ];
        let s = Scene { items: items.clone(), ..Scene::new(AREA, AREA) };
        let mut img = render(items, 5, None);
        let south = view().homography(&s).apply(Pt::new(c, c + 125.0));
        effects::hand(&mut img, south, 150.0, -1.2);
        let p = scan_places(&img, &cal);
        assert!(matches!(p[0], Place::Card(_)), "{:?}", p[0]);
        assert!(matches!(p[1], Place::Covered | Place::Several(_)), "{:?}", p[1]);
        assert!(matches!(p[2], Place::Covered), "{:?}", p[2]);
        assert!(matches!(p[3], Place::Empty), "{:?}", p[3]);
        let img = render(vec![Item::Card { card: CardId::parse("2D").unwrap(), centre: Pt::new(c - 95.0, c - 95.0), angle: 0.8 }], 6, None);
        let p = scan_places(&img, &cal);
        assert!(matches!(p[0], Place::Between(3)) && matches!(p[3], Place::Between(0)), "{p:?}");
    }

    #[test]
    fn an_empty_play_area_with_glare_is_empty() {
        let img = render(vec![], 9, Some(Pt::new(AREA / 2.0 + 120.0, AREA / 2.0)));
        assert!(scan_places(&img, &cal(0)).iter().all(|p| matches!(p, Place::Empty)));
    }

    #[test]
    fn learned_faces_replace_the_drawn_ones() {
        let mut r = IndexReader::builtin();
        assert_eq!(r.learned(), (0, 0));
        let qh = CardId::parse("QH").unwrap();
        r.learn(qh, &crate::synth::card_face(qh, IX_W, IX_H).to_gray());
        assert_eq!(r.learned(), (1, 1));
        assert!(!r.own(), "one card does not replace the drawn set");
        for c in CardId::all() {
            r.learn_seen(c, &crate::synth::card_face(c, FACE_W, FACE_H));
        }
        assert!(r.own());
        let s = r.scores(&crate::synth::card_face(qh, FACE_W, FACE_H));
        let best = (0..52).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap();
        assert_eq!(CardId(best as u8), qh);
    }
}
