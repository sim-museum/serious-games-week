// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_llm::purpose::{self, LineBrief};
use iq_llm::Request;
use serde_json::Value;

use crate::sgf::{Colour, Move};

pub const LINES: usize = 3;
pub const MOVES: usize = 6;

#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub pv: Vec<String>,
    pub score_lead: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GoLine {
    pub moves: Vec<String>,
    pub score: String,
    pub brief: LineBrief,
    pub computed: String,
}

fn name(c: Colour) -> &'static str {
    if c == Colour::B { "Black" } else { "White" }
}

fn letter(c: Colour) -> &'static str {
    if c == Colour::B { "B" } else { "W" }
}

fn number_word(n: usize) -> String {
    const W: [&str; 13] = ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    W.get(n).map_or_else(|| "many".to_string(), |w| w.to_string())
}

pub fn lead_text(lead: f64) -> String {
    if lead >= 0.0 { format!("B+{lead:.1}") } else { format!("W+{:.1}", -lead) }
}

fn lead_words(lead: f64) -> String {
    let pts = lead.abs().round() as usize;
    match pts {
        0 => "the game is about even".into(),
        _ => format!("{} is ahead by about {} point{}", if lead > 0.0 { "Black" } else { "White" }, number_word(pts), if pts == 1 { "" } else { "s" }),
    }
}

pub fn region(x: i32, y: i32, w: i32, h: i32) -> &'static str {
    let band = |v: i32, n: i32| if v < n / 3 { 0 } else if v >= n - n / 3 { 2 } else { 1 };
    match (band(x, w), band(y, h)) {
        (0, 0) => "the lower left corner",
        (2, 0) => "the lower right corner",
        (0, 2) => "the upper left corner",
        (2, 2) => "the upper right corner",
        (1, 0) => "the lower side",
        (1, 2) => "the upper side",
        (0, 1) => "the left side",
        (2, 1) => "the right side",
        _ => "the centre",
    }
}

pub fn looks_like_move(w: &str) -> bool {
    let b = w.as_bytes();
    if b.len() < 2 || b.len() > 3 || !b[0].is_ascii_alphabetic() || !b[1..].iter().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let c = b[0].to_ascii_uppercase();
    let n: u32 = w[1..].parse().unwrap_or(0);
    (b'A'..=b'T').contains(&c) && c != b'I' && (1..=25).contains(&n)
}

struct Board {
    w: i32,
    h: i32,
    p: Vec<Option<Colour>>,
}

impl Board {
    fn at(&self, x: i32, y: i32) -> Option<Colour> {
        self.p[(y * self.w + x) as usize]
    }

    fn near(&self, x: i32, y: i32) -> Vec<(i32, i32)> {
        [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)].into_iter().filter(|&(a, b)| a >= 0 && b >= 0 && a < self.w && b < self.h).collect()
    }

    fn chain(&self, x: i32, y: i32) -> (Vec<(i32, i32)>, usize) {
        let Some(c) = self.at(x, y) else { return (vec![], 0) };
        let (mut seen, mut libs, mut todo) = (vec![(x, y)], vec![], vec![(x, y)]);
        while let Some((a, b)) = todo.pop() {
            for q in self.near(a, b) {
                match self.at(q.0, q.1) {
                    None if !libs.contains(&q) => libs.push(q),
                    Some(o) if o == c && !seen.contains(&q) => {
                        seen.push(q);
                        todo.push(q);
                    }
                    _ => {}
                }
            }
        }
        (seen, libs.len())
    }

    fn play(&mut self, c: Colour, x: i32, y: i32) -> Option<(usize, usize)> {
        if self.at(x, y).is_some() {
            return None;
        }
        self.p[(y * self.w + x) as usize] = Some(c);
        let mut captured = 0;
        for (a, b) in self.near(x, y) {
            if self.at(a, b) == Some(c.opponent()) {
                let (stones, libs) = self.chain(a, b);
                if libs == 0 {
                    captured += stones.len();
                    for (sx, sy) in stones {
                        self.p[(sy * self.w + sx) as usize] = None;
                    }
                }
            }
        }
        let mut atari: Vec<(i32, i32)> = vec![];
        for (a, b) in self.near(x, y) {
            if self.at(a, b) == Some(c.opponent()) && !atari.contains(&(a, b)) {
                let (stones, libs) = self.chain(a, b);
                if libs == 1 {
                    atari.extend(stones);
                }
            }
        }
        Some((captured, atari.len()))
    }
}

pub fn lines(size: (i32, i32), stones: &[Move], next: Colour, now_lead: Option<f64>, cands: &[Candidate]) -> Vec<GoLine> {
    cands.iter().take(LINES).filter_map(|c| line(size, stones, next, now_lead, c)).collect()
}

fn line(size: (i32, i32), stones: &[Move], next: Colour, now_lead: Option<f64>, cand: &Candidate) -> Option<GoLine> {
    let (w, h) = size;
    let mut b = Board { w, h, p: vec![None; (w * h).max(0) as usize] };
    for s in stones {
        if let (Some((x, y)), Some(c)) = (s.coords, s.player) {
            if x >= 0 && y >= 0 && x < w && y < h {
                b.p[(y * w + x) as usize] = Some(c);
            }
        }
    }
    let (mut moves, mut allowed, mut facts) = (vec![], vec![], vec![]);
    let (mut caps, mut first, mut c) = ([0usize; 2], String::new(), next);
    for (k, g) in cand.pv.iter().take(MOVES).enumerate() {
        let Some(m) = Move::from_gtp(&g.to_uppercase(), c) else { break };
        let shown = format!("{} {}", letter(c), m.gtp());
        let f = match m.coords {
            None => format!("{} passes", name(c)),
            Some((x, y)) if x < w && y < h => {
                let Some((cap, atari)) = b.play(c, x, y) else { break };
                caps[(c == Colour::W) as usize] += cap;
                let mut f = format!("{} plays {} in {}", name(c), m.gtp(), region(x, y, w, h));
                if cap > 0 {
                    f.push_str(&format!(", capturing {} stone{}", number_word(cap), if cap == 1 { "" } else { "s" }));
                }
                if atari > 0 {
                    f.push_str(&format!(", putting {} {} stone{} in atari", number_word(atari), name(c.opponent()).to_lowercase(), if atari == 1 { "" } else { "s" }));
                }
                if k == 0 {
                    first = format!("{} starts in {} at {}", name(c), region(x, y, w, h), m.gtp());
                    if cap > 0 {
                        first.push_str(&format!(", capturing {} stone{}", number_word(cap), if cap == 1 { "" } else { "s" }));
                    } else if atari > 0 {
                        first.push_str(", putting stones in atari");
                    }
                }
                f
            }
            Some(_) => break,
        };
        if k == 0 && m.coords.is_none() {
            first = format!("{} starts by passing", name(c));
        }
        facts.push(format!("Move {}, {shown}: {f}.", k + 1));
        allowed.push(m.gtp());
        moves.push(shown);
        c = c.opponent();
    }
    if moves.is_empty() {
        return None;
    }
    let capt = match caps {
        [0, 0] => "No stones are captured in the line.".to_string(),
        [bc, wc] => format!("In the line Black captures {} stone{} and White {}.", number_word(bc), if bc == 1 { "" } else { "s" }, number_word(wc)),
    };
    facts.push(capt.clone());
    let lead = cand.score_lead;
    let score_fact = match now_lead {
        Some(n) => format!("The engine's score estimate: now {}; after this line {}.", lead_words(n), lead_words(lead)),
        None => format!("The engine's score estimate after this line: {}.", lead_words(lead)),
    };
    facts.push(score_fact);
    let computed = format!("{first}. {} The score estimate after it: {}.", if caps == [0, 0] { "No stones are captured.".to_string() } else { capt }, lead_text(lead));
    let brief = LineBrief { moves: moves.clone(), allowed, facts };
    Some(GoLine { moves, score: lead_text(lead), brief, computed })
}

pub fn position_text(size: (i32, i32), next: Colour, move_number: usize, prisoners: (usize, usize)) -> String {
    format!(
        "{}x{} board, {} to play, move {}. Stones captured so far: {} black, {} white.",
        size.0,
        size.1,
        name(next),
        move_number,
        prisoners.0,
        prisoners.1
    )
}

pub fn request(position: &str, lines: &[GoLine]) -> Request {
    let briefs: Vec<LineBrief> = lines.iter().map(|l| l.brief.clone()).collect();
    purpose::request("Go", position, &briefs)
}

pub fn accept(answer: &Value, lines: &[GoLine]) -> Vec<Option<String>> {
    let briefs: Vec<LineBrief> = lines.iter().map(|l| l.brief.clone()).collect();
    purpose::accept(answer, &briefs, &looks_like_move)
}

pub fn render(lines: &[GoLine], purposes: &[Option<String>]) -> String {
    let mut out = String::new();
    for (i, l) in lines.iter().enumerate() {
        let p = purposes.get(i).cloned().flatten();
        let (text, mark) = match &p {
            Some(t) => (t.as_str(), ""),
            None => (l.computed.as_str(), if purposes.iter().any(|x| x.is_some()) { " (computed)" } else { "" }),
        };
        out.push_str(&format!("Line {} ({}): {}\n{text}{mark}\n\n", i + 1, l.score, l.moves.join(" ")));
    }
    out.trim_end().to_string()
}
