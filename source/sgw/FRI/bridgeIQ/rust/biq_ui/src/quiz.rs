// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analysis::py_round;
use crate::beliefs::Posterior;
use biq_core::models::*;

const RANKS: &[u8; 13] = b"AKQJT98765432";
const SUITS: &[u8; 4] = b"SHDC";
const HONOUR_MAX: u8 = 3;

pub fn card_name(cid: u8) -> String {
    format!("{}{}", RANKS[(cid % 13) as usize] as char, SUITS[(cid / 13) as usize] as char)
}

fn title(s: Seat) -> &'static str {
    ["North", "East", "South", "West"][s as usize]
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub board: i64,
    pub trick: usize,
    pub cid: u8,
    pub seats: (Seat, Seat),
    pub p_first: f64,
    pub guess: Option<Seat>,
    pub truth: Option<Seat>,
}

impl Question {
    pub fn biq_guess(&self) -> Seat {
        if self.p_first >= 0.5 { self.seats.0 } else { self.seats.1 }
    }
    pub fn biq_p_of_guess(&self) -> f64 {
        if self.biq_guess() == self.seats.0 { self.p_first } else { 1.0 - self.p_first }
    }
}

pub fn pick_question(post: Option<&Posterior>, hidden: &[Seat], asked: &[u8]) -> Option<(u8, (Seat, Seat), f64)> {
    let mut h: Vec<Seat> = hidden.to_vec();
    h.sort();
    h.dedup();
    let post = post?;
    if h.len() != 2 || post.card.is_empty() {
        return None;
    }
    let mut best: Option<(f64, u8, f64)> = None;
    for (&cid, by_seat) in &post.card {
        if asked.contains(&cid) || cid % 13 > HONOUR_MAX {
            continue;
        }
        let (Some(&pa), Some(&pb)) = (by_seat.get(&h[0]), by_seat.get(&h[1])) else { continue };
        if pa + pb <= 0.0 {
            continue;
        }
        let p = pa / (pa + pb);
        if p == 0.0 || p == 1.0 {
            continue;
        }
        let score = (p - 0.5).abs();
        if best.is_none_or(|b| score < b.0) {
            best = Some((score, cid, p));
        }
    }
    best.map(|b| (b.1, (h[0], h[1]), b.2))
}

pub fn holder_from_play(board: &BoardState, cid: u8) -> Option<Seat> {
    for t in &board.tricks {
        for (i, c) in t.cards.iter().enumerate() {
            if c.code52() == cid {
                return Some(((t.leader as usize + i) % 4) as Seat);
            }
        }
    }
    for s in 0..4u8 {
        if board.hands[s as usize].as_ref().is_some_and(|h| h.cards.iter().any(|c| c.code52() == cid)) {
            return Some(s);
        }
    }
    None
}

#[derive(Clone, Debug, Default)]
pub struct QuizSession {
    pub questions: Vec<Question>,
}

pub struct Score {
    pub n: usize,
    pub you: usize,
    pub biq: usize,
    pub biq_expected: f64,
}

impl QuizSession {
    pub fn from_steps(steps: &[serde_json::Value]) -> QuizSession {
        let mut qs = QuizSession::default();
        for st in steps {
            let g = |i: usize| st[i].as_i64();
            let seats = (g(1).unwrap() as u8, g(2).unwrap() as u8);
            qs.questions.push(Question { board: 1, trick: 1, cid: g(0).unwrap() as u8, seats, p_first: st[3].as_f64().unwrap(), guess: g(4).map(|k| if k == 0 { seats.0 } else { seats.1 }), truth: g(5).map(|t| t as u8) });
        }
        qs
    }

    pub fn open_question(&self, board_no: i64) -> Option<usize> {
        (0..self.questions.len()).rev().find(|&i| self.questions[i].board == board_no && self.questions[i].guess.is_none())
    }

    pub fn asked(&self, board_no: i64) -> Vec<u8> {
        self.questions.iter().filter(|q| q.board == board_no).map(|q| q.cid).collect()
    }

    pub fn ask(&mut self, board_no: i64, trick: usize, post: Option<&Posterior>, hidden: &[Seat]) -> Option<usize> {
        if let Some(i) = self.open_question(board_no) {
            return Some(i);
        }
        let (cid, seats, p) = pick_question(post, hidden, &self.asked(board_no))?;
        self.questions.push(Question { board: board_no, trick, cid, seats, p_first: p, guess: None, truth: None });
        Some(self.questions.len() - 1)
    }

    pub fn answer(&mut self, board_no: i64, seat: Seat) -> Option<usize> {
        let i = self.open_question(board_no)?;
        let q = &mut self.questions[i];
        if seat == q.seats.0 || seat == q.seats.1 {
            q.guess = Some(seat);
        }
        Some(i)
    }

    pub fn resolve(&mut self, board: &BoardState) -> Vec<usize> {
        let mut done = vec![];
        for i in 0..self.questions.len() {
            if self.questions[i].board == board.board_number && self.questions[i].truth.is_none() {
                self.questions[i].truth = holder_from_play(board, self.questions[i].cid);
                done.push(i);
            }
        }
        done
    }

    pub fn score(&self) -> Score {
        let qs: Vec<&Question> = self.questions.iter().filter(|q| q.guess.is_some() && q.truth.is_some()).collect();
        let you = qs.iter().filter(|q| q.guess == q.truth).count();
        let biq = qs.iter().filter(|q| Some(q.biq_guess()) == q.truth).count();
        let terms: Vec<f64> = qs.iter().map(|q| q.biq_p_of_guess()).collect();
        Score { n: qs.len(), you, biq, biq_expected: pysum(&terms) }
    }

    pub fn summary(&self) -> String {
        let s = self.score();
        if s.n == 0 {
            return String::new();
        }
        let verdict = if (s.biq as f64 - s.biq_expected).abs() <= f64::max(1.0, 0.15 * s.n as f64) {
            "honest"
        } else if (s.biq as f64) < s.biq_expected {
            "too confident"
        } else {
            "too cautious"
        };
        format!("Quiz so far: you {} / {} right, the computer's odds {} / {} (its percentages promised {:.1}: {})", s.you, s.n, s.biq, s.n, s.biq_expected, verdict)
    }

    pub fn resolved(&self, idx: &[usize]) -> Vec<String> {
        let mut rows = vec![];
        for &i in idx {
            let q = &self.questions[i];
            let (Some(g), Some(t)) = (q.guess, q.truth) else { continue };
            let ok = if g == t { "right" } else { "wrong" };
            let p = if t == q.seats.0 { q.p_first } else { 1.0 - q.p_first };
            rows.push(format!("The {} was with {}: you said {} ({ok}); the computer gave {} {}%", card_name(q.cid), title(t), title(g), title(t), py_round(100.0 * p)));
        }
        rows
    }
}

pub fn probe_json(a: &crate::analysis::Analysis, vis: &[bool; 4], steps: &[serde_json::Value]) -> serde_json::Value {
    let hidden: Vec<Seat> = (0..4u8).filter(|&s| !vis[s as usize]).collect();
    let pk = pick_question(a.post.as_ref(), &hidden, &[]).map(|(c, (s0, s1), pr)| serde_json::json!([c as i64, [s0 as i64, s1 as i64], pr]));
    let qs = QuizSession::from_steps(steps);
    let all: Vec<usize> = (0..qs.questions.len()).collect();
    serde_json::json!({"pick": pk, "summary": crate::analysis::strip(&qs.summary()), "resolved": crate::analysis::strip(&qs.resolved(&all).join(" "))})
}

fn pysum(items: &[f64]) -> f64 {
    let (mut f, mut c) = (0.0f64, 0.0f64);
    for &x in items {
        let t = f + x;
        if f.abs() >= x.abs() {
            c += (f - t) + x;
        } else {
            c += (x - t) + f;
        }
        f = t;
    }
    if c != 0.0 && c.is_finite() {
        f += c;
    }
    f
}
