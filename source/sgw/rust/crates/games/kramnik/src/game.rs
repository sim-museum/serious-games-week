// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::fen::to_fen;
use crate::rules::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Ai,
    Human,
    SelfPlay,
    Net,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Over {
    Mate { winner: Color },
    Stalemate,
    Draw { reason: &'static str },
    Resign { winner: Color },
    Time { winner: Color },
}

impl Over {
    pub fn status(&self) -> String {
        match self {
            Over::Mate { winner } => format!("mate:{}", winner.ch()),
            Over::Stalemate => "stalemate".into(),
            Over::Draw { reason } => format!("draw:{reason}"),
            Over::Resign { .. } => "resign".into(),
            Over::Time { .. } => "time".into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Hist {
    pub m: Move,
    pub board: Board,
    pub ep: Option<u8>,
    pub turn: Color,
    pub san: String,
    pub self_cap: bool,
}

#[derive(Clone, Debug)]
pub struct Game {
    pub mode: Mode,
    pub human: Color,
    pub board: Board,
    pub turn: Color,
    pub ep: Option<u8>,
    pub history: Vec<Hist>,
    pub over: Option<Over>,
    pub keys: Vec<String>,
    pub half: u32,
    pub ai: crate::ai::AiState,
}

impl Game {
    pub fn new(mode: Mode, human: Color) -> Game {
        Game::from_position(mode, human, init_board(), Color::W, None)
    }

    pub fn from_position(mode: Mode, human: Color, board: Board, turn: Color, ep: Option<u8>) -> Game {
        let mut g = Game { mode, human, board, turn, ep, history: vec![], over: None, keys: vec![], half: 0, ai: crate::ai::AiState::default() };
        g.check_end();
        g
    }

    pub fn legal(&self) -> Vec<Move> {
        legal_moves(&self.board, self.turn, self.ep)
    }

    pub fn in_check(&self) -> bool {
        in_check(&self.board, self.turn)
    }

    pub fn board_at(&self, ply: usize) -> &Board {
        if ply >= self.history.len() { &self.board } else { &self.history[ply].board }
    }

    pub fn computer_to_move(&self) -> bool {
        if self.over.is_some() {
            return false;
        }
        self.mode == Mode::SelfPlay || (self.mode == Mode::Ai && self.turn != self.human)
    }

    pub fn local_to_move(&self) -> bool {
        if self.over.is_some() || self.mode == Mode::SelfPlay {
            return false;
        }
        self.mode == Mode::Human || self.turn == self.human
    }

    pub fn rebuild_clocks(&mut self) {
        self.keys = vec![pos_key(&init_board(), Color::W, None)];
        let mut half = 0;
        for (i, h) in self.history.iter().enumerate() {
            let pawn = h.board[h.m.frm as usize].map(|p| p.kind == Kind::P).unwrap_or(false);
            half = if pawn || h.m.kind != MoveKind::Move { 0 } else { half + 1 };
            match self.history.get(i + 1) {
                Some(n) => self.keys.push(pos_key(&n.board, n.turn, n.ep)),
                None => self.keys.push(pos_key(&self.board, self.turn, self.ep)),
            }
        }
        self.half = half;
    }

    pub fn occurrences(&self, key: &str) -> usize {
        self.keys.iter().filter(|k| k.as_str() == key).count()
    }

    pub fn check_end(&mut self) {
        self.rebuild_clocks();
        if self.legal().is_empty() {
            self.over =
                Some(if self.in_check() { Over::Mate { winner: self.turn.opp() } } else { Over::Stalemate });
            return;
        }
        self.over = if self.occurrences(self.keys.last().unwrap()) >= 3 {
            Some(Over::Draw { reason: "threefold repetition" })
        } else if self.half >= 100 {
            Some(Over::Draw { reason: "fifty-move rule" })
        } else if insufficient_material(&self.board) {
            Some(Over::Draw { reason: "insufficient material" })
        } else {
            None
        };
    }

    pub fn do_move(&mut self, m: Move) -> String {
        let san = san_of(&self.board, &m, self.ep);
        self.history.push(Hist {
            m,
            board: self.board,
            ep: self.ep,
            turn: self.turn,
            san: san.clone(),
            self_cap: m.kind == MoveKind::SelfCap,
        });
        self.board = apply_move(&self.board, &m);
        self.ep = m.dbl;
        self.turn = self.turn.opp();
        self.check_end();
        san
    }

    pub fn move_from_san(&self, san: &str) -> Option<Move> {
        let want = normalize_san(san);
        self.legal().into_iter().find(|m| normalize_san(&san_of(&self.board, m, self.ep)) == want)
    }

    pub fn undo(&mut self) -> bool {
        if self.history.is_empty() {
            return false;
        }
        loop {
            let h = self.history.pop().unwrap();
            self.board = h.board;
            self.ep = h.ep;
            self.turn = h.turn;
            if !(self.mode == Mode::Ai && self.turn != self.human && !self.history.is_empty()) {
                break;
            }
        }
        self.over = None;
        self.ai.p_offer_pending = false;
        self.ai.hopeless = [0, 0];
        self.check_end();
        true
    }

    pub fn material_balance(&self, colour: Option<Color>) -> i32 {
        let colour = colour.unwrap_or(self.turn);
        self.board
            .iter()
            .flatten()
            .map(|p| {
                let v = match p.kind {
                    Kind::P => 100,
                    Kind::N => 320,
                    Kind::B => 330,
                    Kind::R => 500,
                    Kind::Q => 900,
                    Kind::K => 0,
                };
                if p.color == colour { v } else { -v }
            })
            .sum()
    }

    pub fn can_mate(&self, colour: Color) -> bool {
        let pieces: Vec<Kind> =
            self.board.iter().flatten().filter(|p| p.color == colour && p.kind != Kind::K).map(|p| p.kind).collect();
        !pieces.is_empty() && !(pieces.len() == 1 && matches!(pieces[0], Kind::N | Kind::B))
    }

    pub fn result_str(&self) -> &'static str {
        match &self.over {
            None => "*",
            Some(Over::Mate { winner }) | Some(Over::Resign { winner }) | Some(Over::Time { winner }) => {
                if *winner == Color::W { "1-0" } else { "0-1" }
            }
            Some(_) => "1/2-1/2",
        }
    }

    pub fn current_fen(&self) -> String {
        let full = 1 + self.history.len() as u32 / 2;
        to_fen(&self.board, self.turn, self.ep, self.half, full)
    }

    pub fn pgn(&self, white: &str, black: &str, site: &str, date: &str) -> String {
        self.pgn_with_line(white, black, site, date, None)
    }

    pub fn start_position(&self) -> (Board, Color, Option<u8>) {
        match self.history.first() {
            Some(h) => (h.board, h.turn, h.ep),
            None => (self.board, self.turn, self.ep),
        }
    }

    pub fn start_fen(&self) -> Option<String> {
        let (b, turn, ep) = self.start_position();
        (b != init_board() || turn != Color::W || ep.is_some()).then(|| to_fen(&b, turn, ep, 0, 1))
    }

    pub fn pgn_with_line(&self, white: &str, black: &str, site: &str, date: &str, line: Option<&SideLine>) -> String {
        self.pgn_noted(white, black, site, date, line, &[], &[])
    }

    pub fn pgn_noted(&self, white: &str, black: &str, site: &str, date: &str, line: Option<&SideLine>, head: &[String], notes: &[(usize, String)]) -> String {
        let lines: Vec<(String, SideLine)> = line.map(|l| ("Own line".to_string(), l.clone())).into_iter().collect();
        self.pgn_lines(white, black, site, date, &lines, head, notes, None)
    }

    pub fn pgn_with_notes(&self, white: &str, black: &str, site: &str, date: &str, notes: &ViewerNotes, head: &[String], aid_notes: &[(usize, String)]) -> String {
        self.pgn_lines(white, black, site, date, &notes.lines, head, aid_notes, Some(notes))
    }

    #[allow(clippy::too_many_arguments)]
    fn pgn_lines(&self, white: &str, black: &str, site: &str, date: &str, lines: &[(String, SideLine)], head: &[String], notes: &[(usize, String)], marks: Option<&ViewerNotes>) -> String {
        let pgn_text = |t: &str| t.replace(['{', '}'], "");
        let res = self.result_str();
        let (_, turn0, _) = self.start_position();
        let black_first = turn0 == Color::B;
        let num = |ply: usize| (ply + black_first as usize) / 2 + 1;
        let is_white = |ply: usize| (ply + black_first as usize) % 2 == 0;
        let lines: Vec<(&str, SideLine)> = lines.iter().filter(|(_, l)| !l.ucis.is_empty() && l.ply <= self.history.len() && !self.history.is_empty()).map(|(label, l)| {
            let l = if l.ply == self.history.len() {
                let mut u = vec![crate::fen::uci_of(&self.history[l.ply - 1].m)];
                u.extend(l.ucis.iter().cloned());
                let mut e = vec![String::new()];
                e.extend(l.engine.iter().cloned());
                SideLine { ply: l.ply - 1, ucis: u, engine: e }
            } else {
                l.clone()
            };
            (label.as_str(), l)
        }).collect();
        let var_words = |label: &str, l: &SideLine| -> Vec<String> {
            let h = &self.history[l.ply];
            let (mut b, mut turn, mut ep) = (h.board, h.turn, h.ep);
            let mut w = vec!["(".to_string(), format!("{{{}}}", pgn_text(label))];
            for (k, u) in l.ucis.iter().enumerate() {
                let Some(m) = crate::kansas_core::find(&b, turn, ep, u) else { break };
                let ply = l.ply + k;
                if is_white(ply) {
                    w.push(format!("{}.", num(ply)));
                } else if k == 0 {
                    w.push(format!("{}...", num(ply)));
                }
                w.push(san_of(&b, &m, ep));
                if let Some(e) = l.engine.get(k).filter(|e| !e.is_empty()) {
                    w.push(format!("{{engine {e}}}"));
                }
                b = apply_move(&b, &m);
                ep = ep_after(&m);
                turn = turn.opp();
            }
            w.push(")".to_string());
            w
        };
        let mut words: Vec<String> = Vec::new();
        if !head.is_empty() {
            words.push(format!("{{{}}}", pgn_text(&head.join(" "))));
        }
        if let Some(t) = marks.map(|m| m.intro.trim()).filter(|t| !t.is_empty()) {
            words.push(format!("{{{}}}", pgn_text(t)));
        }
        let mut after_var = false;
        for (i, h) in self.history.iter().enumerate() {
            if is_white(i) {
                words.push(format!("{}.", num(i)));
            } else if i == 0 || after_var {
                words.push(format!("{}...", num(i)));
            }
            words.push(h.san.clone());
            after_var = false;
            if let Some(n) = marks.and_then(|m| m.moves.get(i)) {
                if let Some(nag) = nag_number(&n.mark) {
                    words.push(format!("${nag}"));
                }
                let mut c: Vec<String> = vec![];
                if let Some(cp) = n.eval {
                    c.push(format!("[%eval {}]", eval_tag(cp)));
                }
                if !n.comment.trim().is_empty() {
                    c.push(pgn_text(n.comment.trim()));
                }
                if !c.is_empty() {
                    words.push(format!("{{{}}}", c.join(" ")));
                    after_var = true;
                }
            }
            if let Some((_, t)) = notes.iter().find(|(p, _)| *p == i + 1) {
                words.push(format!("{{{}}}", pgn_text(t)));
                after_var = true;
            }
            for (label, l) in lines.iter().filter(|(_, l)| l.ply == i) {
                words.extend(var_words(label, l));
                after_var = true;
            }
        }
        words.push(res.to_string());
        if marks.is_some() {
            words = words.iter().flat_map(|w| w.split_whitespace().map(String::from).collect::<Vec<_>>()).collect();
        }
        let mut lines: Vec<String> = Vec::new();
        let mut line = String::new();
        for w in &words {
            let joined = format!("{} {}", line, w);
            if joined.trim().chars().count() > 80 {
                lines.push(line.trim().to_string());
                line = w.clone();
            } else {
                line.push(' ');
                line.push_str(w);
            }
        }
        lines.push(line.trim().to_string());
        let mut hdr = vec![
            "[Event \"Kramnik Chess Variant\"]".to_string(),
            format!("[Site \"{site}\"]"),
            format!("[Date \"{date}\"]"),
            format!("[White \"{white}\"]"),
            format!("[Black \"{black}\"]"),
            format!("[Result \"{res}\"]"),
            "[Variant \"Capture-anything / No-castling\"]".to_string(),
        ];
        if let Some(fen) = self.start_fen() {
            hdr.push("[SetUp \"1\"]".to_string());
            hdr.push(format!("[FEN \"{fen}\"]"));
        }
        format!("{}\n\n{}\n", hdr.join("\n"), lines.join("\n"))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SideLine {
    pub ply: usize,
    pub ucis: Vec<String>,
    pub engine: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MoveNote {
    pub mark: String,
    pub eval: Option<i32>,
    pub comment: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewerNotes {
    pub intro: String,
    pub moves: Vec<MoveNote>,
    pub lines: Vec<(String, SideLine)>,
}

impl ViewerNotes {
    pub fn has_work(&self) -> bool {
        self.moves.iter().any(|m| !m.mark.is_empty() || m.eval.is_some()) || self.lines.iter().any(|(l, _)| is_better_label(l))
    }

    pub fn own_line(&self) -> Option<&SideLine> {
        self.lines.iter().find(|(l, _)| l.to_ascii_lowercase().starts_with("own line")).map(|x| &x.1)
    }
}

pub fn is_better_label(l: &str) -> bool {
    l.to_ascii_lowercase().starts_with("better line")
}

pub fn nag_number(mark: &str) -> Option<u8> {
    match mark {
        "!" => Some(1),
        "?" => Some(2),
        "!!" => Some(3),
        "??" => Some(4),
        "!?" => Some(5),
        "?!" => Some(6),
        _ => None,
    }
}

fn mark_of_nag(n: u32) -> Option<&'static str> {
    Some(match n {
        1 => "!",
        2 => "?",
        3 => "!!",
        4 => "??",
        5 => "!?",
        6 => "?!",
        _ => return None,
    })
}

pub fn eval_tag(cp: i32) -> String {
    if crate::summary::is_mate_score(cp) {
        let n = crate::analysis::MATE - cp.abs();
        if cp > 0 { format!("#{n}") } else { format!("#-{n}") }
    } else {
        format!("{:+.2}", cp as f64 / 100.0)
    }
}

pub fn eval_of_tag(t: &str) -> Option<i32> {
    let t = t.trim();
    if let Some(m) = t.strip_prefix('#') {
        let n: i32 = m.parse().ok()?;
        let d = crate::analysis::MATE - n.abs();
        return Some(if n < 0 || m.starts_with("-0") { -d } else { d });
    }
    let p: f64 = t.parse().ok()?;
    Some((p * 100.0).round() as i32)
}

fn split_eval(c: &str) -> (Option<i32>, String) {
    let Some(i) = c.find("[%eval") else { return (None, c.trim().to_string()) };
    let Some(j) = c[i..].find(']').map(|j| i + j) else { return (None, c.trim().to_string()) };
    let eval = eval_of_tag(&c[i + 6..j]);
    let rest = format!("{} {}", &c[..i], &c[j + 1..]);
    (eval, rest.split_whitespace().collect::<Vec<_>>().join(" "))
}

pub fn pgn_viewer_notes(text: &str, g: &Game) -> ViewerNotes {
    let first = split_games(text)[0];
    let mut out = ViewerNotes { moves: vec![MoveNote::default(); g.history.len()], ..Default::default() };
    let mut intro: Vec<String> = vec![];
    let (mut depth, mut main) = (0usize, 0usize);
    let mut cur: Option<(usize, String, Vec<String>, Vec<String>)> = None;
    let mut found: Vec<(usize, String, Vec<String>, Vec<String>)> = vec![];
    for t in movetext_tokens(first) {
        match t {
            Tok::Open => {
                depth += 1;
                if depth == 1 && main > 0 {
                    cur = Some((main - 1, String::new(), vec![], vec![]));
                }
            }
            Tok::Close => {
                if depth == 1 {
                    if let Some(v) = cur.take() {
                        found.push(v);
                    }
                }
                depth = depth.saturating_sub(1);
            }
            Tok::Comment(c) => match depth {
                0 if main == 0 => intro.push(c),
                0 => {
                    if let Some(n) = out.moves.get_mut(main - 1) {
                        let (e, rest) = split_eval(&c);
                        if e.is_some() {
                            n.eval = e;
                        }
                        if !rest.is_empty() {
                            n.comment = if n.comment.is_empty() { rest } else { format!("{} {rest}", n.comment) };
                        }
                    }
                }
                1 => {
                    if let Some((_, label, sans, eng)) = cur.as_mut() {
                        if sans.is_empty() && label.is_empty() {
                            *label = c.trim().to_string();
                        } else if let (Some(e), Some(last)) = (c.strip_prefix("engine "), eng.last_mut()) {
                            *last = e.trim().to_string();
                        }
                    }
                }
                _ => {}
            },
            Tok::Word(w) => {
                let nag = w.strip_prefix('$').and_then(|n| n.parse::<u32>().ok()).and_then(mark_of_nag);
                match (depth, nag) {
                    (0, Some(m)) if main > 0 => {
                        if let Some(n) = out.moves.get_mut(main - 1) {
                            n.mark = m.to_string();
                        }
                    }
                    (_, Some(_)) => {}
                    (0, None) => {
                        let Some(mw) = move_word(&w) else { continue };
                        main += 1;
                        let suffix: String = mw.chars().rev().take_while(|c| matches!(c, '!' | '?')).collect::<Vec<_>>().into_iter().rev().collect();
                        if let (Some(n), false) = (out.moves.get_mut(main - 1), suffix.is_empty()) {
                            if nag_number(&suffix).is_some() {
                                n.mark = suffix;
                            }
                        }
                    }
                    (1, None) => {
                        if let (Some(mw), Some((_, _, sans, eng))) = (move_word(&w), cur.as_mut()) {
                            sans.push(mw);
                            eng.push(String::new());
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    out.intro = intro.join(" ");
    for (ply, label, sans, eng) in found {
        let Some(h) = g.history.get(ply) else { continue };
        let (mut b, mut turn, mut ep) = (h.board, h.turn, h.ep);
        let mut line = SideLine { ply, ucis: vec![], engine: vec![] };
        for (san, e) in sans.iter().zip(eng) {
            let want = normalize_san(san);
            let Some(m) = legal_moves(&b, turn, ep).into_iter().find(|m| normalize_san(&san_of(&b, m, ep)) == want) else { break };
            line.ucis.push(crate::fen::uci_of(&m));
            line.engine.push(e);
            b = apply_move(&b, &m);
            ep = ep_after(&m);
            turn = turn.opp();
        }
        if !line.ucis.is_empty() {
            out.lines.push((if label.is_empty() { "Line".to_string() } else { label }, line));
        }
    }
    out
}

enum Tok {
    Word(String),
    Comment(String),
    Open,
    Close,
}

fn movetext_tokens(text: &str) -> Vec<Tok> {
    let mut out = vec![];
    let mut it = text.chars().peekable();
    let mut word = String::new();
    let flush = |w: &mut String, out: &mut Vec<Tok>| {
        if !w.is_empty() {
            out.push(Tok::Word(std::mem::take(w)));
        }
    };
    let mut line_start = true;
    while let Some(c) = it.next() {
        match c {
            '[' if line_start => {
                for d in it.by_ref() {
                    if d == '\n' {
                        break;
                    }
                }
                line_start = true;
                continue;
            }
            '{' => {
                flush(&mut word, &mut out);
                let mut s = String::new();
                for d in it.by_ref() {
                    if d == '}' {
                        break;
                    }
                    s.push(d);
                }
                out.push(Tok::Comment(s.split_whitespace().collect::<Vec<_>>().join(" ")));
            }
            ';' => {
                flush(&mut word, &mut out);
                for d in it.by_ref() {
                    if d == '\n' {
                        break;
                    }
                }
                line_start = true;
                continue;
            }
            '(' => {
                flush(&mut word, &mut out);
                out.push(Tok::Open);
            }
            ')' => {
                flush(&mut word, &mut out);
                out.push(Tok::Close);
            }
            c if c.is_whitespace() => flush(&mut word, &mut out),
            c => word.push(c),
        }
        line_start = c == '\n' || (line_start && c.is_whitespace());
    }
    flush(&mut word, &mut out);
    out
}

fn move_word(tk: &str) -> Option<String> {
    let c: Vec<char> = tk.chars().collect();
    let mut i = 0;
    while i < c.len() && c[i].is_ascii_digit() {
        i += 1;
    }
    let mut j = i;
    if i > 0 && i < c.len() && c[i] == '.' {
        j = i + 1;
        while j < c.len() && c[j] == '.' {
            j += 1;
        }
    }
    let w: String = c[j..].iter().collect();
    let skip = w.is_empty() || w.starts_with('$') || matches!(w.as_str(), "1-0" | "0-1" | "1/2-1/2" | "*") || w.chars().all(|ch| ch.is_ascii_digit());
    (!skip).then_some(w)
}

pub fn pgn_side_line(text: &str, g: &Game) -> Option<SideLine> {
    let first = split_games(text)[0];
    let (mut depth, mut main) = (0usize, 0usize);
    let mut cur: Option<(usize, bool, Vec<String>, Vec<String>)> = None;
    let mut found: Option<(usize, Vec<String>, Vec<String>)> = None;
    for t in movetext_tokens(first) {
        match t {
            Tok::Open => {
                depth += 1;
                if depth == 1 && found.is_none() && main > 0 {
                    cur = Some((main - 1, false, vec![], vec![]));
                }
            }
            Tok::Close => {
                if depth == 1 {
                    if let Some((ply, true, sans, eng)) = cur.take() {
                        found = Some((ply, sans, eng));
                    }
                }
                depth = depth.saturating_sub(1);
            }
            Tok::Comment(s) => {
                if let (1, Some((_, marked, sans, eng))) = (depth, cur.as_mut()) {
                    if sans.is_empty() && s.to_ascii_lowercase().starts_with("own line") {
                        *marked = true;
                    } else if let (Some(e), Some(last)) = (s.strip_prefix("engine "), eng.last_mut()) {
                        *last = e.trim().to_string();
                    }
                }
            }
            Tok::Word(w) => {
                let Some(w) = move_word(&w) else { continue };
                match (depth, cur.as_mut()) {
                    (0, _) => main += 1,
                    (1, Some((_, _, sans, eng))) => {
                        sans.push(w);
                        eng.push(String::new());
                    }
                    _ => {}
                }
            }
        }
    }
    let (ply, sans, eng) = found?;
    let (mut b, mut turn, mut ep) = match g.history.get(ply) {
        Some(h) => (h.board, h.turn, h.ep),
        None => return None,
    };
    let mut line = SideLine { ply, ucis: vec![], engine: vec![] };
    for (san, e) in sans.iter().zip(eng) {
        let want = normalize_san(san);
        let Some(m) = legal_moves(&b, turn, ep).into_iter().find(|m| normalize_san(&san_of(&b, m, ep)) == want) else { break };
        line.ucis.push(crate::fen::uci_of(&m));
        line.engine.push(e);
        b = apply_move(&b, &m);
        ep = ep_after(&m);
        turn = turn.opp();
    }
    (!line.ucis.is_empty()).then_some(line)
}


pub fn normalize_san(s: &str) -> String {
    let chars: Vec<char> = s.chars().filter(|c| !matches!(c, '+' | '#' | '!' | '?')).collect();
    let s: String = chars.iter().collect();
    let s = remove_ci(&s, "(self)");
    remove_ci_ep(&s)
}

fn remove_ci(s: &str, pat: &str) -> String {
    let lower = s.to_lowercase();
    if lower.len() != s.len() {
        return s.replace(pat, "");
    }
    let mut out = String::new();
    let mut i = 0;
    while i < s.len() {
        if lower[i..].starts_with(pat) {
            i += pat.len();
        } else {
            let ch = s[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

fn remove_ci_ep(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if i + 2 < c.len() + 0 && (c[i] == 'e' || c[i] == 'E') && c[i + 1] == '.' && (c[i + 2] == 'p' || c[i + 2] == 'P') {
            i += 3;
            if i < c.len() && c[i] == '.' {
                i += 1;
            }
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn pgn_headers(text: &str) -> Vec<(String, String)> {
    let c: Vec<char> = text.chars().collect();
    let mut out: Vec<(String, String)> = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '[' {
            let mut j = i + 1;
            while j < c.len() && is_word(c[j]) {
                j += 1;
            }
            let name_end = j;
            if name_end > i + 1 {
                let mut k = name_end;
                while k < c.len() && c[k].is_whitespace() {
                    k += 1;
                }
                if k > name_end && k < c.len() && c[k] == '"' {
                    let mut e = k + 1;
                    while e < c.len() && c[e] != '"' {
                        e += 1;
                    }
                    if e + 1 < c.len() && c[e + 1] == ']' {
                        let name: String = c[i + 1..name_end].iter().collect();
                        let val: String = c[k + 1..e].iter().collect();
                        if let Some(slot) = out.iter_mut().find(|(n, _)| *n == name) {
                            slot.1 = val;
                        } else {
                            out.push((name, val));
                        }
                        i = e + 2;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    out
}

fn strip_span(text: &str, open: char, close: char) -> String {
    let c: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == open {
            if let Some(off) = c[i + 1..].iter().position(|&x| x == close) {
                out.push(' ');
                i += off + 2;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

pub fn pgn_tokens(text: &str) -> Vec<String> {
    let text = strip_span(text, '[', ']');
    let text = strip_span(&text, '{', '}');
    let mut t2 = String::new();
    let mut skipping = false;
    for ch in text.chars() {
        if skipping {
            if ch == '\n' {
                skipping = false;
                t2.push(ch);
            }
        } else if ch == ';' {
            skipping = true;
            t2.push(' ');
        } else {
            t2.push(ch);
        }
    }
    let c: Vec<char> = t2.chars().collect();
    let mut t3 = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '$' && i + 1 < c.len() && c[i + 1].is_ascii_digit() {
            i += 1;
            while i < c.len() && c[i].is_ascii_digit() {
                i += 1;
            }
            t3.push(' ');
        } else {
            t3.push(c[i]);
            i += 1;
        }
    }
    let mut text = t3;
    loop {
        let c: Vec<char> = text.chars().collect();
        let mut out = String::new();
        let mut i = 0;
        let mut changed = false;
        while i < c.len() {
            if c[i] == '(' {
                let mut j = i + 1;
                while j < c.len() && c[j] != '(' && c[j] != ')' {
                    j += 1;
                }
                if j < c.len() && c[j] == ')' {
                    out.push(' ');
                    i = j + 1;
                    changed = true;
                    continue;
                }
            }
            out.push(c[i]);
            i += 1;
        }
        text = out;
        if !changed {
            break;
        }
    }
    let mut res = Vec::new();
    for tk in text.split_whitespace() {
        let c: Vec<char> = tk.chars().collect();
        let mut i = 0;
        while i < c.len() && c[i].is_ascii_digit() {
            i += 1;
        }
        let mut tk2: String = tk.to_string();
        if i > 0 && i < c.len() && c[i] == '.' {
            let mut j = i + 1;
            if j + 1 < c.len() + 0 && c[j] == '.' && c[j + 1] == '.' {
                j += 2;
            }
            tk2 = c[j..].iter().collect();
        }
        if tk2.is_empty()
            || matches!(tk2.as_str(), "1-0" | "0-1" | "1/2-1/2" | "*")
            || tk2.chars().all(|ch| ch.is_ascii_digit())
        {
            continue;
        }
        res.push(tk2);
    }
    res
}

fn has_word_ai(s: &str) -> bool {
    let c: Vec<char> = s.chars().collect();
    (0..c.len().saturating_sub(1)).any(|i| {
        c[i] == 'A' && c[i + 1] == 'I' && (i == 0 || !is_word(c[i - 1])) && (i + 2 >= c.len() || !is_word(c[i + 2]))
    })
}

pub fn split_games(text: &str) -> Vec<&str> {
    let mut out = vec![];
    let (mut start, mut off, mut in_moves) = (0, 0, false);
    for line in text.split_inclusive('\n') {
        let t = line.trim_start();
        if t.starts_with('[') && in_moves {
            out.push(&text[start..off]);
            start = off;
            in_moves = false;
        } else if !t.is_empty() && !t.starts_with('[') {
            in_moves = true;
        }
        off += line.len();
    }
    out.push(&text[start..]);
    out
}

fn continue_to(g: &mut Game, fen: &str) -> bool {
    let key = |f: &str| f.split_whitespace().take(2).collect::<Vec<_>>().join(" ");
    let want = key(fen);
    if key(&to_fen(&g.board, g.turn, None, 0, 1)) == want {
        return true;
    }
    let mut ms = legal_moves(&g.board, g.turn, g.ep);
    ms.sort_by_key(|m| m.kind != MoveKind::SelfCap);
    match ms.into_iter().find(|m| key(&to_fen(&apply_move(&g.board, m), g.turn.opp(), None, 0, 1)) == want) {
        Some(m) => {
            g.do_move(m);
            true
        }
        None => false,
    }
}

pub fn load_pgn(text: &str, mode: Option<(Mode, Color)>) -> (Game, Option<String>) {
    let games = split_games(text);
    let hdr = pgn_headers(games[0]);
    let get = |k: &str| hdr.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    let (mode, human) = match mode {
        Some(mh) => mh,
        None => {
            let (mut mode, mut human) = (Mode::Human, Color::W);
            if get("White").is_some() || get("Black").is_some() {
                let w_ai = has_word_ai(&get("White").unwrap_or_default());
                let b_ai = has_word_ai(&get("Black").unwrap_or_default());
                mode = if w_ai && b_ai {
                    Mode::SelfPlay
                } else if w_ai || b_ai {
                    Mode::Ai
                } else {
                    Mode::Human
                };
                human = if w_ai && !b_ai { Color::B } else { Color::W };
            }
            (mode, human)
        }
    };
    let mut g = match get("FEN").and_then(|f| crate::fen::from_fen(&f).ok()) {
        Some((b, turn, ep, _, _)) => Game::from_position(mode, human, b, turn, ep),
        None => Game::new(mode, human),
    };
    for (k, part) in games.iter().enumerate() {
        if k > 0 {
            let h = pgn_headers(part);
            let Some(fen) = h.iter().find(|(n, _)| n == "FEN").map(|(_, v)| v.clone()) else { break };
            if !continue_to(&mut g, &fen) {
                break;
            }
        }
        for tk in pgn_tokens(part) {
            match g.move_from_san(&tk) {
                None => return (g, Some(tk)),
                Some(m) => {
                    g.do_move(m);
                }
            }
        }
    }
    (g, None)
}
