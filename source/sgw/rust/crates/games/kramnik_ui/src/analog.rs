// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_vision::calib::Calibration;
use iq_vision::marker::{detect, DetectorConfig};
use iq_vision::{Pt, Rgb};
use kramnik::analog::{self as an, BoardSeen, Diff, Seen, Verdict};
use kramnik::{init_board, Board, Game, Kind, Move};

pub const BOARD_MM: f64 = 440.0;
pub const SNAP: f64 = 0.35;
pub const SPREAD_MAX: f32 = 20.0;
pub const COLOUR_TOL: f32 = 40.0;

pub fn top_mm(k: Kind) -> f64 {
    match k {
        Kind::K => 95.0,
        Kind::Q => 85.0,
        Kind::B => 70.0,
        Kind::N => 60.0,
        Kind::R => 55.0,
        Kind::P => 50.0,
    }
}

pub fn chess_square(rot: u8, t: usize) -> usize {
    let (mut r, mut c) = (t / 8, t % 8);
    for _ in 0..rot % 4 {
        (r, c) = (c, 7 - r);
    }
    r * 8 + c
}

pub fn table_square(rot: u8, sq: usize) -> usize {
    (0..64).find(|&t| chess_square(rot, t) == sq).expect("a square")
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SquareLook {
    pub mean: [f32; 3],
    pub spread: f32,
}

#[derive(Clone, Debug)]
pub struct Reading {
    pub table: [Seen; 64],
    pub looks: [SquareLook; 64],
    pub markers: Vec<(usize, usize)>,
    pub between: Vec<usize>,
}

impl Reading {
    pub fn chess(&self, rot: u8) -> BoardSeen {
        let mut out = [Seen::Unknown; 64];
        for t in 0..64 {
            out[chess_square(rot, t)] = self.table[t];
        }
        out
    }
    pub fn unknown(&self) -> usize {
        self.table.iter().filter(|s| **s == Seen::Unknown).count()
    }
}

#[derive(Clone, Debug)]
pub struct Refs {
    pub colour: Vec<Option<[f32; 3]>>,
}

impl Default for Refs {
    fn default() -> Self {
        Refs { colour: vec![None; 64] }
    }
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

impl Refs {
    fn reference(&self, t: usize, typical: [Option<[f32; 3]>; 2]) -> Option<[f32; 3]> {
        if let Some(c) = self.colour[t] {
            return Some(c);
        }
        let (r, c) = ((t / 8) as i32, (t % 8) as i32);
        let near = (0..64usize)
            .filter(|&u| (u / 8 + u % 8) % 2 == (t / 8 + t % 8) % 2 && u != t)
            .filter_map(|u| self.colour[u].map(|col| (((u / 8) as i32 - r).pow(2) + ((u % 8) as i32 - c).pow(2), col)))
            .min_by_key(|x| x.0);
        near.map(|n| n.1).or(typical[(t / 8 + t % 8) % 2])
    }
    pub fn learn(&mut self, r: &Reading, empty: &[bool; 64]) {
        for t in 0..64 {
            if empty[t] && r.table[t] == Seen::Empty {
                let m = r.looks[t].mean;
                self.colour[t] = Some(match self.colour[t] {
                    None => m,
                    Some(o) => std::array::from_fn(|k| o[k] * 0.7 + m[k] * 0.3),
                });
            }
        }
    }
}

fn look(rgb: &Rgb, cal: &Calibration, t: usize) -> SquareLook {
    let (sw, sh) = (cal.width_mm / 8.0, cal.height_mm / 8.0);
    let (r, c) = ((t / 8) as f64, (t % 8) as f64);
    let (mut sum, mut grey) = ([0f64; 3], Vec::with_capacity(49));
    for j in 0..7 {
        for i in 0..7 {
            let (u, v) = (0.25 + 0.5 * i as f64 / 6.0, 0.25 + 0.5 * j as f64 / 6.0);
            let p = cal.picture_point(Pt::new((c + u) * sw, (r + v) * sh));
            let (x, y) = (p.x.round(), p.y.round());
            if x < 0.0 || y < 0.0 || x >= rgb.width as f64 || y >= rgb.height as f64 {
                continue;
            }
            let k = (y as usize * rgb.width + x as usize) * 3;
            let px = [rgb.data[k] as f64, rgb.data[k + 1] as f64, rgb.data[k + 2] as f64];
            for (s, v) in sum.iter_mut().zip(px) {
                *s += v;
            }
            grey.push(0.299 * px[0] + 0.587 * px[1] + 0.114 * px[2]);
        }
    }
    if grey.is_empty() {
        return SquareLook { mean: [0.0; 3], spread: f32::MAX };
    }
    let n = grey.len() as f64;
    let mg = grey.iter().sum::<f64>() / n;
    let spread = (grey.iter().map(|g| (g - mg).powi(2)).sum::<f64>() / n).sqrt();
    SquareLook { mean: std::array::from_fn(|k| (sum[k] / n) as f32), spread: spread as f32 }
}

pub fn read_board(rgb: &Rgb, cal: &Calibration, refs: &Refs) -> Reading {
    let (sw, sh) = (cal.width_mm / 8.0, cal.height_mm / 8.0);
    let mut on: Vec<Vec<usize>> = vec![Vec::new(); 64];
    let mut blocked = [false; 64];
    let (mut markers, mut between) = (Vec::new(), Vec::new());
    for d in detect(&rgb.to_gray(), &DetectorConfig::default()) {
        let Some(p) = an::piece_of_marker(d.id) else { continue };
        let at = cal.ground_point(d.centre, top_mm(p.kind));
        let (fx, fy) = (at.x / sw, at.y / sh);
        if !(0.0..8.0).contains(&fx) || !(0.0..8.0).contains(&fy) {
            continue;
        }
        let (c, r) = (fx.floor() as usize, fy.floor() as usize);
        if (fx - c as f64 - 0.5).abs() > SNAP || (fy - r as f64 - 0.5).abs() > SNAP {
            between.push(d.id);
            blocked[r * 8 + c] = true;
            continue;
        }
        on[r * 8 + c].push(d.id);
        markers.push((d.id, r * 8 + c));
    }
    let looks: [SquareLook; 64] = std::array::from_fn(|t| look(rgb, cal, t));
    let typical: [Option<[f32; 3]>; 2] = std::array::from_fn(|parity| {
        let mut v: Vec<[f32; 3]> =
            (0..64).filter(|&t| (t / 8 + t % 8) % 2 == parity && on[t].is_empty() && looks[t].spread < SPREAD_MAX).map(|t| looks[t].mean).collect();
        if v.len() < 3 {
            return None;
        }
        Some(std::array::from_fn(|k| {
            v.sort_by(|a, b| a[k].total_cmp(&b[k]));
            v[v.len() / 2][k]
        }))
    });
    let table: [Seen; 64] = std::array::from_fn(|t| match on[t].as_slice() {
        [id] => Seen::Marker(*id),
        [_, _, ..] => Seen::Unknown,
        [] if blocked[t] => Seen::Unknown,
        [] => match refs.reference(t, typical) {
            Some(c) if looks[t].spread < SPREAD_MAX && dist(looks[t].mean, c) < COLOUR_TOL => Seen::Empty,
            _ => Seen::Unknown,
        },
    });
    Reading { table, looks, markers, between }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    Setup,
    Watching,
    Confirm { moves: Vec<Move>, unread: Vec<usize> },
    Choose(Vec<Move>),
    Promote(Vec<Move>),
    Fix { diffs: Vec<Diff>, note: String },
    Over,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub rot: u8,
    pub refs: Refs,
    pub need: u32,
    last: Option<BoardSeen>,
    run: u32,
    pub phase: Phase,
    pub note: String,
    known_len: Option<usize>,
    camera_plies: usize,
    pub awaiting: Option<kramnik::game::Hist>,
    pub computer: Option<kramnik::Color>,
}

fn empties(board: &Board, rot: u8) -> [bool; 64] {
    std::array::from_fn(|t| board[chess_square(rot, t)].is_none())
}

pub fn diff_lines(d: &[Diff]) -> String {
    d.iter().map(|x| format!("  {}.", x.words())).collect::<Vec<_>>().join("\n")
}

impl Session {
    pub fn new(need: u32) -> Session {
        Session {
            rot: 0,
            refs: Refs::default(),
            need: need.max(1),
            last: None,
            run: 0,
            phase: Phase::Setup,
            note: String::new(),
            known_len: None,
            camera_plies: 0,
            awaiting: None,
            computer: None,
        }
    }

    pub fn awaiting_words(&self, who: &str) -> String {
        let Some(h) = &self.awaiting else { return String::new() };
        let m = &h.m;
        let Some(p) = h.board[m.frm as usize] else { return String::new() };
        let mut s = format!(
            "{who} plays {}: move the {} from {} to {}",
            h.san,
            an::piece_words(p),
            kramnik::rules::sqname(m.frm as usize),
            kramnik::rules::sqname(m.to as usize)
        );
        if let Some(c) = h.board[m.to as usize] {
            s = format!("{s}, taking the {}", an::piece_words(c));
        }
        if let Some(e) = m.ep {
            s = format!("{s}, and take the pawn on {} off the board", kramnik::rules::sqname(e as usize));
        }
        if let Some(k) = m.promo {
            let q = kramnik::Piece { kind: k, color: p.color };
            s = format!("{s}, and put a {} there instead of the pawn", an::piece_words(q));
        }
        s + "."
    }

    fn track_game(&mut self, game: &Game) {
        let len = game.history.len();
        match self.known_len {
            Some(n) if len > n + self.camera_plies => {
                self.awaiting = game.history.last().filter(|h| Some(h.turn) == self.computer).cloned();
            }
            Some(n) if len < n => self.awaiting = None,
            _ => {}
        }
        if self.awaiting.as_ref().is_some_and(|h| game.history.last().is_none_or(|l| l.m != h.m || l.board != h.board)) {
            self.awaiting = None;
        }
        self.known_len = Some(len);
        self.camera_plies = 0;
    }

    fn feed_awaiting(&mut self, seen: &BoardSeen, h: &kramnik::game::Hist) -> Option<Vec<Move>> {
        let need = self.need;
        let words = self.awaiting_words("The computer");
        match an::infer(&h.board, h.turn, h.ep, seen) {
            Verdict::Occluded { .. } => self.note = "Something is over the board: waiting for a clear view.".into(),
            Verdict::Same => self.note = words,
            Verdict::Moves(ms) | Verdict::Unsure { moves: ms, .. } | Verdict::Choice(ms) | Verdict::Promotion(ms)
                if ms.first().is_some_and(|m| m.frm == h.m.frm && m.to == h.m.to) && self.run >= need =>
            {
                self.awaiting = None;
                self.note.clear();
                self.phase = Phase::Watching;
                if ms.len() == 2 {
                    self.camera_plies += 1;
                    return Some(vec![ms[1]]);
                }
            }
            _ if self.run >= need => {
                self.note = format!("That is not the computer's move. {words}");
            }
            _ => {}
        }
        None
    }

    pub fn start(&mut self, r: &Reading) -> Result<(), String> {
        if r.markers.is_empty() {
            return Err("The camera reads no marker on the board. Check the light, the calibration and that the stickers are on the pieces, then press Start the game again.".into());
        }
        if r.unknown() > an::MAX_UNKNOWN {
            return Err("Something is over the board: take your hands away, then press Start the game again.".into());
        }
        let b = init_board();
        let score = |rot: u8| r.markers.iter().filter(|(id, t)| an::piece_of_marker(*id) == b[chess_square(rot, *t)]).count();
        let rot = (0..4u8).max_by_key(|&k| score(k)).unwrap_or(0);
        let d = an::start_diffs(&r.chess(rot));
        if !d.is_empty() {
            return Err(format!("The pieces are not in the start position yet:\n{}\nSet them up, then press Start the game again.", diff_lines(&d)));
        }
        self.rot = rot;
        self.refs = Refs::default();
        self.refs.learn(r, &empties(&b, rot));
        self.phase = Phase::Watching;
        self.last = None;
        self.run = 0;
        self.note.clear();
        Ok(())
    }

    pub fn feed(&mut self, r: &Reading, game: &Game) -> Option<Vec<Move>> {
        if self.phase == Phase::Setup {
            return None;
        }
        let seen = r.chess(self.rot);
        if self.last.as_ref() == Some(&seen) {
            self.run += 1;
        } else {
            self.last = Some(seen);
            self.run = 1;
        }
        if game.over.is_some() {
            self.phase = Phase::Over;
            return None;
        }
        self.track_game(game);
        if let Some(h) = self.awaiting.clone() {
            return self.feed_awaiting(&seen, &h);
        }
        if self.computer == Some(game.turn) {
            return None;
        }
        let need = self.need;
        match an::infer(&game.board, game.turn, game.ep, &seen) {
            Verdict::Occluded { .. } => {
                self.note = "Something is over the board: waiting for a clear view.".into();
            }
            Verdict::Same if self.run >= need => {
                self.note.clear();
                if self.phase != Phase::Over {
                    self.phase = Phase::Watching;
                }
                self.refs.learn(r, &empties(&game.board, self.rot));
            }
            Verdict::Moves(ms) if self.run >= need => {
                self.note.clear();
                self.phase = Phase::Watching;
                self.camera_plies += ms.len();
                return Some(ms);
            }
            Verdict::Unsure { moves, unread } if self.run >= need => {
                self.note.clear();
                self.phase = Phase::Confirm { moves, unread };
            }
            Verdict::Promotion(ms) if self.run >= need => {
                self.note.clear();
                self.phase = Phase::Promote(ms);
            }
            Verdict::Choice(ms) if self.run >= 2 * need => {
                self.note.clear();
                self.phase = Phase::Choose(ms);
            }
            Verdict::Mismatch { diffs, note } if self.run >= 3 * need => {
                self.note.clear();
                self.phase = Phase::Fix { diffs, note };
            }
            _ => {}
        }
        None
    }

    pub fn confirm(&mut self) -> Option<Vec<Move>> {
        let Phase::Confirm { moves, .. } = &self.phase else { return None };
        let m = moves.clone();
        self.phase = Phase::Watching;
        self.camera_plies += m.len();
        Some(m)
    }

    pub fn choose(&mut self, i: usize) -> Option<Move> {
        let Phase::Choose(ms) = &self.phase else { return None };
        let m = *ms.get(i)?;
        self.phase = Phase::Watching;
        self.camera_plies += 1;
        Some(m)
    }

    pub fn promote(&mut self, k: Kind) -> Option<Move> {
        let Phase::Promote(ms) = &self.phase else { return None };
        let m = *ms.iter().find(|m| m.promo == Some(k))?;
        self.phase = Phase::Watching;
        self.camera_plies += 1;
        Some(m)
    }

    pub fn fix_now(&mut self, board: &Board) -> bool {
        let Some(seen) = &self.last else {
            self.note = "The camera has no steady picture of the board yet.".into();
            return false;
        };
        let d = an::diffs(board, seen);
        if d.is_empty() {
            self.note = "The real board matches the game.".into();
            return false;
        }
        self.phase = Phase::Fix {
            diffs: d,
            note: "Put the real board right (the camera looks again by itself), or take back the last move in the game.".into(),
        };
        true
    }

    pub fn look_again(&mut self) {
        if self.phase != Phase::Setup && self.phase != Phase::Over {
            self.phase = Phase::Watching;
        }
        self.last = None;
        self.run = 0;
    }

    pub fn last(&self) -> Option<&BoardSeen> {
        self.last.as_ref()
    }
}
