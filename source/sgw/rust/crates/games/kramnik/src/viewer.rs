// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::fen::{from_fen, uci_of};
use crate::kansas_core::find;
use crate::rules::*;
use crate::summary::{fmt_eval, nag, Facts, MoveFacts};

#[derive(Clone, Debug, PartialEq)]
pub struct VVar {
    pub fen: String,
    pub ucis: Vec<String>,
    pub texts: Vec<String>,
    pub selfcap: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VMove {
    pub ply: usize,
    pub white: bool,
    pub number: usize,
    pub san: String,
    pub mark: String,
    pub class: String,
    pub eval: String,
    pub comment: String,
    pub var: Option<VVar>,
    pub uci: String,
    pub fen_before: String,
    pub cp_before: i32,
    pub cp_after: i32,
    pub line: Option<VVar>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OwnLine {
    pub from: Cursor,
    pub ucis: Vec<String>,
    pub texts: Vec<String>,
    pub selfcaps: Vec<bool>,
    pub engine: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Viewer {
    pub intro: String,
    pub moves: Vec<VMove>,
    pub own: Option<OwnLine>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cursor {
    Main(usize),
    Var(usize, usize),
    Own(usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewPos {
    pub board: Board,
    pub turn: Color,
    pub ep: Option<u8>,
    pub last: Option<(usize, usize)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ListRow {
    Moves { number: usize, white: Option<usize>, black: Option<usize> },
    Comment { ply: usize, text: String },
    Better { ply: usize, text: String },
    Own { ply: usize, text: String },
}

fn numbered(white: bool, n: usize, first: bool, san: &str) -> String {
    if white {
        format!("{n}. {san}")
    } else if first {
        format!("{n}... {san}")
    } else {
        san.to_string()
    }
}

fn nth_move(turn: Color, full: usize, k: usize) -> (bool, usize) {
    let q = k + (turn == Color::B) as usize;
    (q % 2 == 0, full + q / 2)
}

fn advance(mut p: ViewPos, ucis: &[String]) -> Option<ViewPos> {
    for u in ucis {
        let m = find(&p.board, p.turn, p.ep, u)?;
        p = ViewPos { board: apply_move(&p.board, &m), turn: p.turn.opp(), ep: ep_after(&m), last: Some((m.frm as usize, m.to as usize)) };
    }
    Some(p)
}

fn fen_pos(fen: &str) -> Option<ViewPos> {
    let (board, turn, ep, _, _) = from_fen(fen).ok()?;
    Some(ViewPos { board, turn, ep, last: None })
}

fn engine_line(fen: &str, ucis: &[String]) -> Option<VVar> {
    let mut p = fen_pos(fen)?;
    let full = from_fen(fen).ok()?.4.max(1) as usize;
    let turn0 = p.turn;
    let (mut ok, mut texts) = (vec![], vec![]);
    for (k, u) in ucis.iter().enumerate() {
        let Some(m) = find(&p.board, p.turn, p.ep, u) else { break };
        let (white, n) = nth_move(turn0, full, k);
        texts.push(numbered(white, n, k == 0, &san_of(&p.board, &m, p.ep)));
        ok.push(u.clone());
        p = advance(p, std::slice::from_ref(u))?;
    }
    (!ok.is_empty()).then(|| VVar { fen: fen.to_string(), selfcap: crate::export::line_has_selfcap(fen, &ok), ucis: ok, texts })
}

pub fn squash(cp: i32) -> f64 {
    (cp as f64 / 500.0).tanh()
}

pub fn graph_ply(frac: f32, plies: usize) -> usize {
    (frac.clamp(0.0, 1.0) * plies as f32).round() as usize
}

pub fn uci_squares(u: &str) -> Option<(usize, usize)> {
    let b = u.as_bytes();
    let one = |f: u8, r: u8| (f.checked_sub(b'a')? < 8 && r.checked_sub(b'1')? < 8).then(|| (8 - (r - b'0') as usize) * 8 + (f - b'a') as usize);
    (b.len() >= 4).then(|| Some((one(b[0], b[1])?, one(b[2], b[3])?)))?
}

pub fn build(f: &Facts) -> Viewer {
    let moves = f.moves.iter().map(|m| vmove(f, m)).collect();
    Viewer { intro: crate::export::lessons_paragraph(f), moves, own: None }
}

fn vmove(f: &Facts, m: &MoveFacts) -> VMove {
    let white = m.side == "white";
    let sign = if white { 1 } else { -1 };
    let mark = match nag(&m.class) {
        "" if m.class == "best" && !m.decided && sign * (m.eval_after - m.eval_before) >= 100 => "!",
        n => n,
    };
    let var = m.recommended.as_ref().filter(|r| !r.line_san.is_empty() && r.line_san.len() == m.pv_uci.len()).map(|r| {
        let texts = r
            .line_san
            .iter()
            .enumerate()
            .map(|(k, san)| {
                let (w, n) = nth_move(if white { Color::W } else { Color::B }, m.move_number, k);
                numbered(w, n, k == 0, san)
            })
            .collect();
        VVar { fen: m.fen_before.clone(), ucis: m.pv_uci.clone(), texts, selfcap: crate::export::line_has_selfcap(&m.fen_before, &m.pv_uci) }
    });
    VMove {
        ply: m.ply,
        white,
        number: m.move_number,
        san: m.san.clone(),
        mark: mark.into(),
        class: m.class.clone(),
        eval: fmt_eval(m.eval_after),
        comment: crate::export::comment_text(f, m),
        var,
        uci: m.uci.clone(),
        fen_before: m.fen_before.clone(),
        cp_before: m.eval_before,
        cp_after: m.eval_after,
        line: engine_line(&m.fen_before, &m.pv_uci),
    }
}

pub fn from_notes(g: &crate::Game, n: &crate::game::ViewerNotes) -> Viewer {
    let (_, turn0, _) = g.start_position();
    let mut prev = 0;
    let moves = g
        .history
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let (white, number) = nth_move(turn0, 1, i);
            let note = n.moves.get(i).cloned().unwrap_or_default();
            let fen_before = crate::to_fen(&h.board, h.turn, h.ep, 0, number as u32);
            let cp_after = note.eval.unwrap_or(prev);
            let better = n.lines.iter().find(|(l, s)| crate::game::is_better_label(l) && s.ply == i);
            let var = better.and_then(|(_, s)| engine_line(&fen_before, &s.ucis));
            let before = better.and_then(|(l, _)| l.split("score ").nth(1)).and_then(|t| score_of(t.split([',', ' ']).next().unwrap_or(""))).unwrap_or(prev);
            let class = match note.mark.as_str() {
                "??" => "blunder",
                "?" => "mistake",
                "?!" => "inaccuracy",
                "!" => "best",
                _ => "",
            };
            let m = VMove {
                ply: i + 1,
                white,
                number,
                san: h.san.clone(),
                class: class.into(),
                eval: note.eval.map(fmt_eval).unwrap_or_default(),
                comment: note.comment,
                mark: note.mark,
                var,
                uci: uci_of(&h.m),
                fen_before,
                cp_before: before,
                cp_after,
                line: None,
            };
            prev = cp_after;
            m
        })
        .collect();
    Viewer { intro: n.intro.clone(), moves, own: None }
}

pub fn score_of(t: &str) -> Option<i32> {
    let t = t.trim();
    let mate = |sign: i32, n: &str| n.parse::<i32>().ok().map(|n| sign * (crate::analysis::MATE - n));
    if let Some(n) = t.strip_prefix("+M") {
        return mate(1, n);
    }
    if let Some(n) = t.strip_prefix("-M") {
        return mate(-1, n);
    }
    crate::game::eval_of_tag(t)
}

pub fn var_position(v: &VVar, k: usize) -> Option<(Board, Option<(usize, usize)>)> {
    let (mut b, mut turn, mut ep, _, _) = from_fen(&v.fen).ok()?;
    let mut last = None;
    for u in v.ucis.iter().take(k) {
        let m = find(&b, turn, ep, u)?;
        last = Some((m.frm as usize, m.to as usize));
        b = apply_move(&b, &m);
        ep = ep_after(&m);
        turn = turn.opp();
    }
    Some((b, last))
}

impl Viewer {
    pub fn len(&self) -> usize {
        self.moves.len()
    }

    pub fn is_empty(&self) -> bool {
        self.moves.is_empty()
    }

    pub fn next(&self, c: Cursor) -> Cursor {
        match c {
            Cursor::Main(p) => Cursor::Main((p + 1).min(self.len())),
            Cursor::Var(p, k) => match self.var_len(p) {
                n if k < n => Cursor::Var(p, k + 1),
                _ => c,
            },
            Cursor::Own(k) => match self.own_len() {
                n if k < n => Cursor::Own(k + 1),
                _ => c,
            },
        }
    }

    pub fn prev(&self, c: Cursor) -> Cursor {
        match c {
            Cursor::Main(p) => Cursor::Main(p.saturating_sub(1)),
            Cursor::Var(p, 1) => Cursor::Main(p - 1),
            Cursor::Var(p, k) => Cursor::Var(p, k - 1),
            Cursor::Own(1) => self.own.as_ref().map_or(c, |o| o.from),
            Cursor::Own(k) => Cursor::Own(k - 1),
        }
    }

    pub fn enter(&self, c: Cursor) -> Cursor {
        match c {
            Cursor::Main(p) if self.moves.get(p).is_some_and(|m| m.var.is_some()) => Cursor::Var(p + 1, 1),
            _ => c,
        }
    }

    pub fn leave(&self, c: Cursor) -> Cursor {
        match c {
            Cursor::Var(p, _) => Cursor::Main(p - 1),
            Cursor::Own(_) => self.own.as_ref().map_or(c, |o| o.from),
            _ => c,
        }
    }

    fn own_len(&self) -> usize {
        self.own.as_ref().map_or(0, |o| o.ucis.len())
    }

    pub fn ply_at(&self, c: Cursor) -> usize {
        match c {
            Cursor::Main(p) => p,
            Cursor::Var(p, k) => p - 1 + k,
            Cursor::Own(k) => self.own.as_ref().map_or(0, |o| self.ply_at(o.from)) + k,
        }
    }

    pub fn position(&self, c: Cursor) -> Option<ViewPos> {
        if !self.valid(c) {
            return None;
        }
        match c {
            Cursor::Main(0) => fen_pos(self.moves.first().map_or(crate::START_FEN, |m| m.fen_before.as_str())),
            Cursor::Main(p) => {
                let m = &self.moves[p - 1];
                advance(fen_pos(&m.fen_before)?, std::slice::from_ref(&m.uci))
            }
            Cursor::Var(p, k) => {
                let v = self.moves[p - 1].var.as_ref()?;
                advance(fen_pos(&v.fen)?, &v.ucis[..k])
            }
            Cursor::Own(k) => {
                let o = self.own.as_ref()?;
                advance(self.position(o.from)?, &o.ucis[..k])
            }
        }
    }

    pub fn moves_from(&self, c: Cursor, sq: usize) -> Vec<Move> {
        let Some(p) = self.position(c) else { return vec![] };
        if p.board[sq].is_none_or(|x| x.color != p.turn) {
            return vec![];
        }
        legal_moves(&p.board, p.turn, p.ep).into_iter().filter(|m| m.frm as usize == sq).collect()
    }

    pub fn play(&mut self, c: Cursor, uci: &str) -> Option<Cursor> {
        let pos = self.position(c)?;
        let m = find(&pos.board, pos.turn, pos.ep, uci)?;
        let u = uci_of(&m);
        match c {
            Cursor::Main(p) if self.moves.get(p).is_some_and(|x| x.uci == u) => return Some(Cursor::Main(p + 1)),
            Cursor::Main(p) if self.moves.get(p).and_then(|x| x.var.as_ref()).is_some_and(|v| v.ucis.first() == Some(&u)) => {
                return Some(Cursor::Var(p + 1, 1));
            }
            Cursor::Var(p, k) if self.moves[p - 1].var.as_ref().is_some_and(|v| v.ucis.get(k) == Some(&u)) => return Some(Cursor::Var(p, k + 1)),
            Cursor::Own(k) if self.own.as_ref().is_some_and(|o| o.ucis.get(k) == Some(&u)) => return Some(Cursor::Own(k + 1)),
            _ => {}
        }
        let (white, n) = self.move_no(self.ply_at(c));
        let san = san_of(&pos.board, &m, pos.ep);
        let selfcap = m.kind == MoveKind::SelfCap;
        match (c, self.own.as_mut()) {
            (Cursor::Own(k), Some(o)) => {
                o.ucis.truncate(k);
                o.texts.truncate(k);
                o.selfcaps.truncate(k);
                o.engine.truncate(k);
                o.texts.push(numbered(white, n, k == 0, &san));
                o.ucis.push(u);
                o.selfcaps.push(selfcap);
                o.engine.push(String::new());
                Some(Cursor::Own(k + 1))
            }
            _ => {
                self.own = Some(OwnLine { from: c, ucis: vec![u], texts: vec![numbered(white, n, true, &san)], selfcaps: vec![selfcap], engine: vec![String::new()] });
                Some(Cursor::Own(1))
            }
        }
    }

    pub fn play_engine(&mut self, c: Cursor, uci: &str, score: &str) -> Option<Cursor> {
        let to = self.play(c, uci)?;
        if let (Cursor::Own(k), Some(o)) = (to, self.own.as_mut()) {
            o.engine[k - 1] = score.to_string();
        }
        Some(to)
    }

    fn move_no(&self, ply: usize) -> (bool, usize) {
        match self.moves.first() {
            Some(m) => nth_move(if m.white { Color::W } else { Color::B }, m.number.max(1), ply),
            None => nth_move(Color::W, 1, ply),
        }
    }

    pub fn side_line(&self) -> Option<crate::game::SideLine> {
        let o = self.own.as_ref().filter(|o| !o.ucis.is_empty())?;
        let (ply, mut ucis, mut engine) = match o.from {
            Cursor::Main(p) => (p, vec![], vec![]),
            Cursor::Var(p, k) => {
                let v = self.moves.get(p - 1)?.var.as_ref()?;
                (p - 1, v.ucis[..k].to_vec(), vec![String::new(); k])
            }
            Cursor::Own(_) => return None,
        };
        ucis.extend(o.ucis.iter().cloned());
        engine.extend(o.engine.iter().cloned());
        Some(crate::game::SideLine { ply, ucis, engine })
    }

    pub fn restore_line(&mut self, l: &crate::game::SideLine) -> Option<Cursor> {
        let saved = self.own.take();
        let mut c = Cursor::Main(l.ply);
        let ok = self.valid(c)
            && l.ucis.iter().enumerate().all(|(k, u)| {
                let e = l.engine.get(k).map_or("", |s| s.as_str());
                match if e.is_empty() { self.play(c, u) } else { self.play_engine(c, u, e) } {
                    Some(to) => {
                        c = to;
                        true
                    }
                    None => false,
                }
            });
        if ok && self.own.is_some() {
            Some(c)
        } else {
            self.own = saved;
            None
        }
    }

    pub fn notes(&self) -> crate::game::ViewerNotes {
        let moves = self.moves.iter().map(|m| crate::game::MoveNote { mark: m.mark.clone(), eval: (!m.eval.is_empty()).then_some(m.cp_after), comment: m.comment.clone() }).collect();
        let mut lines: Vec<(String, crate::game::SideLine)> = self
            .moves
            .iter()
            .filter_map(|m| {
                let v = m.var.as_ref()?;
                let label = format!("Better line, score {}{}", fmt_eval(m.cp_before), if v.selfcap { ", with a self-capture" } else { "" });
                Some((label, crate::game::SideLine { ply: m.ply - 1, ucis: v.ucis.clone(), engine: vec![String::new(); v.ucis.len()] }))
            })
            .collect();
        if let Some(l) = self.side_line() {
            lines.push(("Own line".into(), l));
        }
        crate::game::ViewerNotes { intro: self.intro.clone(), moves, lines }
    }

    pub fn fen_at(&self, c: Cursor) -> Option<String> {
        let p = self.position(c)?;
        Some(crate::to_fen(&p.board, p.turn, p.ep, 0, 1))
    }

    pub fn line_over(&self, c: Cursor) -> bool {
        self.position(c).is_some_and(|p| legal_moves(&p.board, p.turn, p.ep).is_empty())
    }

    pub fn prev_marked(&self, c: Cursor) -> Cursor {
        let now = self.list_ply(c);
        let now = if matches!(c, Cursor::Main(_)) { now } else { now + 1 };
        (1..now).rev().find(|&q| !self.moves[q - 1].mark.is_empty()).map_or(c, Cursor::Main)
    }

    pub fn next_marked(&self, c: Cursor) -> Cursor {
        (self.list_ply(c) + 1..=self.len()).find(|&q| !self.moves[q - 1].mark.is_empty()).map_or(c, Cursor::Main)
    }

    pub fn engine_at(&self, c: Cursor) -> Option<(&VVar, String)> {
        let Cursor::Main(p) = c else { return None };
        let m = self.moves.get(p)?;
        Some((m.line.as_ref()?, fmt_eval(m.cp_before)))
    }

    pub fn graph_path(&self) -> String {
        let n = self.len();
        if n == 0 {
            return String::new();
        }
        let y = |cp: i32| 60.0 - 54.0 * squash(cp);
        let mut path = format!("M 0 {:.1} ", y(self.moves[0].cp_before));
        for (i, m) in self.moves.iter().enumerate() {
            path.push_str(&format!("L {:.1} {:.1} ", 1000.0 * (i + 1) as f64 / n as f64, y(m.cp_after)));
        }
        path.trim_end().to_string()
    }

    pub fn list_rows(&self) -> Vec<ListRow> {
        let own_at = self.own.as_ref().map(|o| match o.from {
            Cursor::Main(p) => (p + 1).min(self.len()),
            Cursor::Var(p, _) => p,
            Cursor::Own(_) => 0,
        });
        let mut out = vec![];
        let mut row: Option<ListRow> = None;
        for m in &self.moves {
            match (&mut row, m.white) {
                (Some(ListRow::Moves { black, .. }), false) => *black = Some(m.ply),
                (_, white) => {
                    out.extend(row.take());
                    row = Some(if white {
                        ListRow::Moves { number: m.number, white: Some(m.ply), black: None }
                    } else {
                        ListRow::Moves { number: m.number, white: None, black: Some(m.ply) }
                    });
                }
            }
            let mut notes = vec![];
            if !m.comment.is_empty() {
                notes.push(ListRow::Comment { ply: m.ply, text: m.comment.clone() });
            }
            if let Some(v) = &m.var {
                notes.push(ListRow::Better { ply: m.ply, text: format!("(better: {})", v.texts.join(" ")) });
            }
            if let (Some(o), Some(at)) = (&self.own, own_at) {
                if at == m.ply {
                    notes.push(ListRow::Own { ply: m.ply, text: format!("(your line: {})", o.texts.join(" ")) });
                }
            }
            if !notes.is_empty() {
                out.extend(row.take());
                out.extend(notes);
            }
        }
        out.extend(row);
        out
    }

    pub fn first(&self) -> Cursor {
        Cursor::Main(0)
    }

    pub fn last(&self) -> Cursor {
        Cursor::Main(self.len())
    }

    fn var_len(&self, ply: usize) -> usize {
        self.moves.get(ply.wrapping_sub(1)).and_then(|m| m.var.as_ref()).map_or(0, |v| v.ucis.len())
    }

    pub fn list_ply(&self, c: Cursor) -> usize {
        match c {
            Cursor::Main(p) | Cursor::Var(p, _) => p,
            Cursor::Own(_) => match self.own.as_ref().map(|o| o.from) {
                Some(Cursor::Main(p)) => (p + 1).min(self.len()),
                Some(Cursor::Var(p, _)) => p,
                _ => 0,
            },
        }
    }

    pub fn valid(&self, c: Cursor) -> bool {
        match c {
            Cursor::Main(p) => p <= self.len(),
            Cursor::Var(p, k) => k >= 1 && k <= self.var_len(p),
            Cursor::Own(k) => k >= 1 && k <= self.own_len(),
        }
    }

    fn place(&self, c: Cursor) -> String {
        match c {
            Cursor::Main(0) => "the start".into(),
            Cursor::Main(p) => {
                let m = &self.moves[p - 1];
                format!("after {}{}{}", fnum(m), m.san, m.mark)
            }
            Cursor::Var(p, k) => {
                let m = &self.moves[p - 1];
                format!("move {k} of the better line instead of {}{}{}", fnum(m), m.san, m.mark)
            }
            Cursor::Own(_) => "your line".into(),
        }
    }

    pub fn comment(&self, c: Cursor) -> String {
        match c {
            Cursor::Main(0) => self.intro.clone(),
            Cursor::Main(p) => {
                let m = &self.moves[p - 1];
                let head = format!("{}{}{}  ({})", fnum(m), m.san, m.mark, m.eval);
                if m.comment.is_empty() {
                    head
                } else {
                    format!("{head}\n{}", m.comment)
                }
            }
            Cursor::Var(p, k) => {
                let m = &self.moves[p - 1];
                let v = m.var.as_ref().expect("variation");
                let tail = if v.selfcap { " This line holds a self-capture, which only Kramnik Chess allows." } else { "" };
                format!("The engine's better line instead of {}{}{}: {}{tail}", fnum(m), m.san, m.mark, v.texts[..k].join(" "))
            }
            Cursor::Own(k) => {
                let Some(o) = self.own.as_ref() else { return String::new() };
                let tail = if o.selfcaps[..k].contains(&true) { " It holds a self-capture, which only this variant allows." } else { "" };
                let by_engine = o.engine[..k].iter().filter(|e| !e.is_empty()).count();
                let engine = match (by_engine, o.engine[k - 1].as_str()) {
                    (0, _) => " The engine has not looked at it.".to_string(),
                    (_, "") => " The engine chose some of its moves; this one is yours.".to_string(),
                    (_, s) => format!(" The engine chose this move; its score after it: {s}."),
                };
                format!(
                    "Your own line from {}: {}.{tail}{engine} Up or \"Main line\" goes back.",
                    self.place(o.from),
                    o.texts[..k].join(" ")
                )
            }
        }
    }

    pub fn arrows(&self, f: &Facts, c: Cursor) -> Option<((usize, usize), Option<(usize, usize)>)> {
        let Cursor::Main(p) = c else { return None };
        let m = f.moves.get(p)?;
        let played = uci_squares(&m.uci)?;
        let best = m.best_move_uci.as_deref().filter(|u| *u != m.uci).and_then(uci_squares);
        Some((played, best))
    }
}

pub fn fnum(m: &VMove) -> String {
    format!("{}{}", m.number, if m.white { "." } else { "..." })
}
