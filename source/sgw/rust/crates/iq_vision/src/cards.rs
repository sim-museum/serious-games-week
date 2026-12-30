// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::geom::{Homography, Pt};
use crate::image::Gray;
use crate::quad::{fit_quad, hull, level_mask, split_level, regions};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CardId(pub u8);

pub const RANK_CHARS: &[u8; 13] = b"23456789TJQKA";
pub const SUIT_CHARS: &[u8; 4] = b"CDHS";
const RANK_WORDS: [&str; 13] = ["two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "jack", "queen", "king", "ace"];
const SUIT_WORDS: [&str; 4] = ["clubs", "diamonds", "hearts", "spades"];

impl CardId {
    pub fn new(rank: u8, suit: u8) -> CardId {
        CardId(suit * 13 + rank)
    }
    pub fn rank(self) -> u8 {
        self.0 % 13
    }
    pub fn suit(self) -> u8 {
        self.0 / 13
    }
    pub fn red(self) -> bool {
        matches!(self.suit(), 1 | 2)
    }
    pub fn code(self) -> String {
        format!("{}{}", RANK_CHARS[self.rank() as usize] as char, SUIT_CHARS[self.suit() as usize] as char)
    }
    pub fn parse(s: &str) -> Option<CardId> {
        let s = s.trim().to_ascii_uppercase();
        let s = s.replace("10", "T");
        let b = s.as_bytes();
        if b.len() != 2 {
            return None;
        }
        let r = RANK_CHARS.iter().position(|&c| c == b[0])? as u8;
        let su = SUIT_CHARS.iter().position(|&c| c == b[1])? as u8;
        Some(CardId::new(r, su))
    }
    pub fn words(self) -> String {
        format!("{} of {}", RANK_WORDS[self.rank() as usize], SUIT_WORDS[self.suit() as usize])
    }
    pub fn all() -> impl Iterator<Item = CardId> {
        (0..52).map(CardId)
    }
}

pub const FACE_W: usize = 100;
pub const FACE_H: usize = 140;

#[derive(Clone, Debug, PartialEq)]
pub struct FoundCard {
    pub corners: [Pt; 4],
    pub centre: Pt,
}

pub fn find_cards(g: &Gray, min_side_px: usize) -> Vec<FoundCard> {
    let sample: Vec<f64> = g.data.iter().step_by(7).map(|&v| v as f64).collect();
    let level = split_level(&sample).clamp(60.0, 230.0) as u8;
    let mask = level_mask(g, level);
    let min_px = min_side_px * min_side_px;
    let mut out = Vec::new();
    for r in regions(&mask, g.width, g.height, min_px, g.width * g.height / 3) {
        let h = hull(&r.boundary);
        let Some(q) = fit_quad(&h) else { continue };
        let (s0, s1) = (q[0].dist(q[1]), q[1].dist(q[2]));
        let (short, long) = (s0.min(s1), s0.max(s1));
        if short < min_side_px as f64 || !(1.15..=1.75).contains(&(long / short)) {
            continue;
        }
        let corners = if s0 <= s1 { q } else { [q[1], q[2], q[3], q[0]] };
        let centre = Pt::new(q.iter().map(|p| p.x).sum::<f64>() / 4.0, q.iter().map(|p| p.y).sum::<f64>() / 4.0);
        out.push(FoundCard { corners, centre });
    }
    out
}

pub fn rectify(g: &Gray, c: &FoundCard) -> Gray {
    let dst = [Pt::new(0.0, 0.0), Pt::new(FACE_W as f64, 0.0), Pt::new(FACE_W as f64, FACE_H as f64), Pt::new(0.0, FACE_H as f64)];
    let h = Homography::from_points(&dst, &c.corners).unwrap_or(Homography::IDENTITY);
    let mut out = Gray::new(FACE_W, FACE_H, 0);
    for y in 0..FACE_H {
        for x in 0..FACE_W {
            let p = h.apply(Pt::new(x as f64 + 0.5, y as f64 + 0.5));
            out.set(x, y, g.sample(p.x - 0.5, p.y - 0.5).round().clamp(0.0, 255.0) as u8);
        }
    }
    out
}

#[derive(Clone, Debug, Default)]
pub struct Deck {
    faces: Vec<(CardId, Vec<f32>)>,
    pictures: Vec<(CardId, Gray)>,
    telling: Vec<usize>,
}

fn normalised(g: &Gray) -> Vec<f32> {
    let b = g.box_blur(1);
    let n = b.data.len() as f32;
    let mean = b.data.iter().map(|&v| v as f32).sum::<f32>() / n;
    let var = b.data.iter().map(|&v| (v as f32 - mean).powi(2)).sum::<f32>() / n;
    let sd = var.sqrt().max(1.0);
    b.data.iter().map(|&v| (v as f32 - mean) / sd).collect()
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
    sab / (saa * sbb).sqrt().max(1e-6)
}

fn pick(a: &[f32], idx: &[usize]) -> Vec<f32> {
    if idx.is_empty() {
        return a.to_vec();
    }
    idx.iter().map(|&i| a[i]).collect()
}

impl Deck {
    pub fn learn(&mut self, card: CardId, face: &Gray) {
        let face = &match self.size() {
            Some((w, h)) => face.resized(w, h),
            None => face.clone(),
        };
        match self.pictures.iter_mut().find(|(c, _)| *c == card) {
            Some(f) => f.1 = face.clone(),
            None => self.pictures.push((card, face.clone())),
        }
        let v = normalised(face);
        match self.faces.iter_mut().find(|(c, _)| *c == card) {
            Some(f) => f.1 = v,
            None => self.faces.push((card, v)),
        }
        let n = self.faces.len() as f32;
        let len = self.faces[0].1.len();
        let spread: Vec<f32> = (0..len)
            .map(|i| {
                let m = self.faces.iter().map(|f| f.1[i]).sum::<f32>() / n;
                self.faces.iter().map(|f| (f.1[i] - m).powi(2)).sum::<f32>() / n
            })
            .collect();
        let mut order: Vec<usize> = (0..len).collect();
        order.sort_by(|&a, &b| spread[b].total_cmp(&spread[a]));
        order.truncate(if self.faces.len() < 8 { len } else { len * 2 / 5 });
        order.sort();
        self.telling = order;
    }
    pub fn knows(&self, card: CardId) -> bool {
        self.faces.iter().any(|(c, _)| *c == card)
    }
    pub fn len(&self) -> usize {
        self.faces.len()
    }
    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }
    pub fn size(&self) -> Option<(usize, usize)> {
        self.pictures.first().map(|(_, g)| (g.width, g.height))
    }
    pub fn complete(&self) -> bool {
        CardId::all().all(|c| self.knows(c))
    }
    pub fn face(&self, card: CardId) -> Option<&Gray> {
        self.pictures.iter().find(|(c, _)| *c == card).map(|(_, g)| g)
    }

    pub fn save(&self, dir: &Path) -> Result<(), DeckError> {
        let missing: Vec<CardId> = CardId::all().filter(|c| !self.knows(*c)).collect();
        if !missing.is_empty() {
            return Err(DeckError::Partial { missing });
        }
        let io = |p: &Path, e: std::io::Error| DeckError::Io(format!("{}: {e}", p.display()));
        let tmp = sibling(dir, "new");
        let old = sibling(dir, "old");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).map_err(|e| io(&tmp, e))?;
        for c in CardId::all() {
            let face = self.face(c).expect("checked complete");
            let p = tmp.join(format!("{}.png", c.code()));
            std::fs::write(&p, face.to_png()).map_err(|e| io(&p, e))?;
        }
        let _ = std::fs::remove_dir_all(&old);
        if dir.exists() {
            std::fs::rename(dir, &old).map_err(|e| io(dir, e))?;
        }
        if let Err(e) = std::fs::rename(&tmp, dir) {
            let _ = std::fs::rename(&old, dir);
            return Err(io(dir, e));
        }
        let _ = std::fs::remove_dir_all(&old);
        Ok(())
    }

    pub fn load(dir: &Path) -> Result<Deck, DeckError> {
        if !dir.is_dir() {
            return Err(DeckError::Missing(dir.display().to_string()));
        }
        let mut deck = Deck::default();
        let mut missing = Vec::new();
        for c in CardId::all() {
            let p = dir.join(format!("{}.png", c.code()));
            let Ok(bytes) = std::fs::read(&p) else {
                missing.push(c);
                continue;
            };
            let rgb = crate::image::decode_png(&bytes).map_err(|e| DeckError::Bad(format!("{}: {e}", p.display())))?;
            if rgb.width < 8 || rgb.height < 8 {
                return Err(DeckError::Bad(format!("{}: the picture is too small", p.display())));
            }
            deck.learn(c, &rgb.to_gray().resized(FACE_W, FACE_H));
        }
        if !missing.is_empty() {
            return Err(DeckError::Partial { missing });
        }
        Ok(deck)
    }
}

fn sibling(dir: &Path, ext: &str) -> PathBuf {
    let mut name = dir.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(format!(".{ext}"));
    dir.with_file_name(name)
}

pub fn deck_dir_with(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    crate::calib::path_with(env).and_then(|p| p.parent().map(|d| d.join(DECK_FOLDER)))
}

pub const DECK_FOLDER: &str = "card_deck";

#[derive(Clone, Debug, PartialEq)]
pub enum DeckError {
    Missing(String),
    Partial { missing: Vec<CardId> },
    Bad(String),
    Io(String),
}

impl std::fmt::Display for DeckError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeckError::Missing(d) => write!(f, "No learned deck was found ({d})"),
            DeckError::Partial { missing } => write!(f, "Only {} of 52 cards are learned", 52 - missing.len()),
            DeckError::Bad(e) => write!(f, "A learned card could not be read: {e}"),
            DeckError::Io(e) => write!(f, "The deck could not be written: {e}"),
        }
    }
}

impl std::error::Error for DeckError {}

#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    pub ranking: Vec<(CardId, f32)>,
    pub confidence: f32,
}

impl Match {
    pub fn best(&self) -> Option<CardId> {
        self.ranking.first().map(|r| r.0)
    }
}

pub fn match_card(face: &Gray, candidates: &[CardId], deck: &Deck) -> Match {
    let face = &match deck.size() {
        Some((w, h)) => face.resized(w, h),
        None => face.clone(),
    };
    let v = pick(&normalised(face), &deck.telling);
    let v180 = pick(&normalised(&face.rotated_180()), &deck.telling);
    let mut ranking: Vec<(CardId, f32)> = deck
        .faces
        .iter()
        .filter(|(c, _)| candidates.contains(c))
        .map(|(c, t)| {
            let t = pick(t, &deck.telling);
            (*c, ncc(&v, &t).max(ncc(&v180, &t)))
        })
        .collect();
    ranking.sort_by(|a, b| b.1.total_cmp(&a.1));
    let confidence = match ranking.as_slice() {
        [] => 0.0,
        [only] => ((only.1 - 0.3) / 0.4).clamp(0.0, 1.0),
        [a, b, ..] => (((a.1 - b.1) / 0.2).clamp(0.0, 1.0) * ((a.1 - 0.3) / 0.4).clamp(0.0, 1.0)).sqrt(),
    };
    Match { ranking, confidence }
}

pub trait AskModel {
    fn ask(&self, card_png: &[u8], candidates: &[CardId]) -> Option<CardId>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadBy {
    Matcher,
    Model,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Reading {
    Sure { card: CardId, confidence: f32, by: ReadBy },
    AskPlayer { ranking: Vec<(CardId, f32)> },
}

pub fn read_card(face: &Gray, candidates: &[CardId], deck: &Deck, model: Option<&dyn AskModel>, sure_at: f32) -> Reading {
    if candidates.len() == 1 {
        return Reading::Sure { card: candidates[0], confidence: 1.0, by: ReadBy::Matcher };
    }
    let m = match_card(face, candidates, deck);
    if let Some(best) = m.best()
        && m.confidence >= sure_at
    {
        return Reading::Sure { card: best, confidence: m.confidence, by: ReadBy::Matcher };
    }
    if let Some(model) = model
        && let Some(c) = model.ask(&face.to_png(), candidates)
        && candidates.contains(&c)
    {
        return Reading::Sure { card: c, confidence: 0.6, by: ReadBy::Model };
    }
    Reading::AskPlayer { ranking: m.ranking }
}

pub fn model_question(candidates: &[CardId]) -> (String, serde_json::Value) {
    let codes: Vec<String> = candidates.iter().map(|c| c.code()).collect();
    let list: Vec<String> = candidates.iter().map(|c| format!("{} ({})", c.code(), c.words())).collect();
    let prompt = format!(
        "The picture shows one playing card lying face up on a table, possibly upside down. It is one of these cards: {}. \
         Which one is it? Answer with its code. If you cannot tell, answer \"unsure\".",
        list.join(", ")
    );
    let mut options: Vec<serde_json::Value> = codes.into_iter().map(serde_json::Value::String).collect();
    options.push("unsure".into());
    let schema = serde_json::json!({
        "type": "object",
        "properties": {"card": {"type": "string", "enum": options}},
        "required": ["card"]
    });
    (prompt, schema)
}

pub fn model_answer(v: &serde_json::Value, candidates: &[CardId]) -> Option<CardId> {
    let c = CardId::parse(v["card"].as_str()?)?;
    candidates.contains(&c).then_some(c)
}

pub struct ModelReader<'a> {
    pub client: &'a iq_llm::Client,
    pub setting: iq_llm::PictureSetting,
}

impl AskModel for ModelReader<'_> {
    fn ask(&self, card_png: &[u8], candidates: &[CardId]) -> Option<CardId> {
        let (prompt, schema) = model_question(candidates);
        let req = iq_llm::PictureRequest::new(prompt, vec![card_png.to_vec()], schema);
        let v = self.client.ask_json_pictures(&req, &self.setting).ok()?;
        model_answer(&v, candidates)
    }
}
