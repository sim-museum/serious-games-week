// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::game::{Game, Mode};
use crate::pyjson::dumps;
use crate::pyrandom::PyRandom;
use crate::rules::*;
use indexmap::IndexMap;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const BOOK_PLIES: usize = 24;
pub const RESIGN_CP: i32 = 900;
pub const RESIGN_TURNS: i32 = 2;
pub const RESIGN_MIN_PLY: usize = 16;
pub const RESIGN_QUICK_CP: i32 = 500;

pub const RESIGN_CLUB_RATING: i32 = 1800;
pub const RESIGN_CLUB: (usize, i32) = (40, 3);

pub fn resign_policy(rating: i32) -> (usize, i32) {
    if rating < RESIGN_CLUB_RATING { RESIGN_CLUB } else { (RESIGN_MIN_PLY, RESIGN_TURNS) }
}
pub const SHORT_OF_TIME_MS: i64 = 30000;

pub type Book = IndexMap<String, IndexMap<String, i64>>;

static BOOK: OnceLock<Book> = OnceLock::new();

pub fn book() -> &'static Book {
    BOOK.get_or_init(|| serde_json::from_str(include_str!("../data/book.json")).expect("book.json"))
}

pub fn strip_checks(san: &str) -> String {
    san.replace(['+', '#'], "")
}

pub fn mem_path() -> PathBuf {
    let base = match std::env::var("XDG_CONFIG_HOME") {
        Ok(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config"),
    };
    base.join("kramnikChess").join("bookmem.json")
}

pub fn load_book_mem(path: &Path) -> IndexMap<String, String> {
    let Ok(text) = std::fs::read_to_string(path) else { return IndexMap::new() };
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(m)) => m.into_iter().filter_map(|(k, v)| v.as_str().map(|s| (k, s.to_string()))).collect(),
        _ => IndexMap::new(),
    }
}

pub fn save_book_mem(path: &Path, mem: &IndexMap<String, String>) {
    let v = Value::Object(mem.iter().map(|(k, w)| (k.clone(), Value::String(w.clone()))).collect());
    let _ = (|| -> std::io::Result<()> {
        if let Some(d) = path.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(path, dumps(&v, None))
    })();
}

#[derive(Clone, Debug)]
pub struct AiState {
    pub offers_count: i64,
    pub offers_last_ply: i64,
    pub p_offer_pending: bool,
    pub p_offer_last_ply: i64,
    pub hopeless: [i32; 2],
    pub resign_min_ply: usize,
    pub resign_turns: i32,
    pub rand: PyRandom,
    pub book_mem: IndexMap<String, String>,
    pub mem_path: Option<PathBuf>,
    pub opp_book: Option<Book>,
}

impl Default for AiState {
    fn default() -> Self {
        AiState::with_seed(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1))
    }
}

impl AiState {
    pub fn with_seed(seed: u128) -> AiState {
        AiState {
            offers_count: 0,
            offers_last_ply: -99,
            p_offer_pending: false,
            p_offer_last_ply: -99,
            hopeless: [0, 0],
            resign_min_ply: RESIGN_MIN_PLY,
            resign_turns: RESIGN_TURNS,
            rand: PyRandom::new(seed),
            book_mem: IndexMap::new(),
            mem_path: None,
            opp_book: None,
        }
    }
}

fn ci(c: Color) -> usize {
    if c == Color::W { 0 } else { 1 }
}

impl Game {
    pub fn with_seed(mode: Mode, human: Color, seed: u128, book_mem: IndexMap<String, String>, mem_path: Option<PathBuf>) -> Game {
        let mut g = Game::new(mode, human);
        g.ai = AiState::with_seed(seed);
        g.ai.book_mem = book_mem;
        g.ai.mem_path = mem_path;
        g
    }

    pub fn book_key(&self) -> String {
        self.history.iter().map(|h| strip_checks(&h.san)).collect::<Vec<_>>().join(" ")
    }

    pub fn book_move(&mut self) -> Option<Move> {
        if self.history.len() >= BOOK_PLIES {
            return None;
        }
        let key = self.book_key();
        let empty = IndexMap::new();
        let gm = book().get(&key).unwrap_or(&empty);
        let own: IndexMap<String, i64> = self
            .ai
            .opp_book
            .as_ref()
            .and_then(|b| b.get(&key))
            .map(|o| o.iter().filter(|(m, n)| **n > 0 && gm.contains_key(*m)).map(|(m, n)| (m.clone(), *n)).collect())
            .unwrap_or_default();
        let opts: &IndexMap<String, i64> = if own.is_empty() { gm } else { &own };
        if opts.is_empty() {
            return None;
        }
        let mut pool = opts.clone();
        if pool.len() > 1 {
            if let Some(last) = self.ai.book_mem.get(&key) {
                pool.shift_remove(last);
            }
        }
        let total: i64 = pool.values().sum();
        let mut r = self.ai.rand.random() * total as f64;
        let mut items: Vec<(&String, &i64)> = pool.iter().collect();
        items.sort();
        let mut want = "";
        for (m, n) in items {
            want = m;
            r -= *n as f64;
            if r < 0.0 {
                break;
            }
        }
        for m in self.legal() {
            if strip_checks(&san_of(&self.board, &m, self.ep)) == want {
                self.ai.book_mem.insert(key, want.to_string());
                if let Some(p) = &self.ai.mem_path {
                    save_book_mem(p, &self.ai.book_mem);
                }
                return Some(m);
            }
        }
        None
    }

    pub fn book_hints(&self) -> Vec<Move> {
        if self.over.is_some() || self.history.len() >= BOOK_PLIES {
            return vec![];
        }
        let Some(w) = book().get(&self.book_key()) else { return vec![] };
        self.legal().into_iter().filter(|m| w.contains_key(&strip_checks(&san_of(&self.board, m, self.ep)))).collect()
    }

    pub fn book_stats(&self, ply: Option<usize>) -> Vec<(String, i64, f64)> {
        let n = ply.map(|p| p.min(self.history.len())).unwrap_or(self.history.len());
        if n >= BOOK_PLIES {
            return vec![];
        }
        let key = self.history[..n].iter().map(|h| strip_checks(&h.san)).collect::<Vec<_>>().join(" ");
        let Some(opts) = book().get(&key) else { return vec![] };
        let total: i64 = opts.values().sum();
        let mut v: Vec<(String, i64)> = opts.iter().map(|(m, n)| (m.clone(), *n)).collect();
        v.sort_by_key(|x| -x.1);
        v.into_iter().map(|(m, n)| (m, n, 100.0 * n as f64 / total as f64)).collect()
    }

    pub fn ai_offers_draw(&self, m: &Move, v: Option<i32>) -> bool {
        if self.mode == Mode::SelfPlay
            || self.ai.offers_count >= 2
            || (self.history.len() as i64) - self.ai.offers_last_ply < 20
        {
            return false;
        }
        let Some(v) = v else { return false };
        if v > 60 {
            return false;
        }
        let nk = pos_key(&apply_move(&self.board, m), self.turn.opp(), m.dbl);
        let rep_after = self.occurrences(&nk) + 1;
        if rep_after >= 3 {
            return false;
        }
        if rep_after == 2 {
            return true;
        }
        self.half >= 60 && v.abs() <= 30
    }

    pub fn ai_accepts_draw(&self, v: Option<i32>) -> bool {
        v.is_some_and(|v| v <= 30) && self.history.len() >= 20
    }

    pub fn resign_asked(&self) -> bool {
        !(self.history.len() < self.ai.resign_min_ply || self.material_balance(None) > -RESIGN_QUICK_CP)
    }

    pub fn ai_resigns(&mut self, v: Option<i32>, opponent_short_of_time: bool) -> bool {
        let (side, other) = (self.turn, self.turn.opp());
        let lost = v.is_some_and(|v| v <= -RESIGN_CP) && self.history.len() >= self.ai.resign_min_ply && self.can_mate(other);
        let turns = self.ai.resign_turns;
        let h = &mut self.ai.hopeless[ci(side)];
        *h = if lost { *h + 1 } else { 0 };
        *h >= turns && !opponent_short_of_time
    }
}
