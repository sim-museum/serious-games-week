// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::rules::{apply_move, init_board, legal_moves, sqname, Board, Color, Kind, Move, Piece};

const ORDER: [Kind; 16] = [
    Kind::K, Kind::Q, Kind::R, Kind::R, Kind::B, Kind::B, Kind::N, Kind::N,
    Kind::P, Kind::P, Kind::P, Kind::P, Kind::P, Kind::P, Kind::P, Kind::P,
];
const START_FILE: [usize; 16] = [4, 3, 0, 7, 2, 5, 1, 6, 0, 1, 2, 3, 4, 5, 6, 7];

pub fn piece_of_marker(id: usize) -> Option<Piece> {
    let (color, kind) = match id {
        8..=23 => (Color::W, ORDER[id - 8]),
        24..=39 => (Color::B, ORDER[id - 24]),
        40..=43 => (Color::W, Kind::Q),
        44..=47 => (Color::B, Kind::Q),
        48 => (Color::W, Kind::R),
        49 => (Color::W, Kind::N),
        50 => (Color::B, Kind::R),
        51 => (Color::B, Kind::N),
        _ => return None,
    };
    Some(Piece { color, kind })
}

pub fn start_markers() -> [Option<usize>; 64] {
    let mut out = [None; 64];
    for (slot, &kind) in ORDER.iter().enumerate() {
        let f = START_FILE[slot];
        let (w_row, b_row) = if kind == Kind::P { (6, 1) } else { (7, 0) };
        out[w_row * 8 + f] = Some(8 + slot);
        out[b_row * 8 + f] = Some(24 + slot);
    }
    out
}

pub fn piece_words(p: Piece) -> String {
    let side = if p.color == Color::W { "white" } else { "black" };
    let kind = match p.kind {
        Kind::P => "pawn",
        Kind::N => "knight",
        Kind::B => "bishop",
        Kind::R => "rook",
        Kind::Q => "queen",
        Kind::K => "king",
    };
    format!("{side} {kind}")
}

pub fn side_words(c: Color) -> &'static str {
    if c == Color::W { "White" } else { "Black" }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Seen {
    Empty,
    Marker(usize),
    Unknown,
}

impl Seen {
    pub fn words(self) -> String {
        match self {
            Seen::Empty => "nothing".into(),
            Seen::Marker(id) => piece_of_marker(id).map_or_else(|| format!("marker {id}"), |p| format!("a {}", piece_words(p))),
            Seen::Unknown => "something it cannot read".into(),
        }
    }
}

pub type BoardSeen = [Seen; 64];

pub fn start_seen() -> BoardSeen {
    let m = start_markers();
    std::array::from_fn(|i| m[i].map_or(Seen::Empty, Seen::Marker))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diff {
    pub sq: usize,
    pub game: Option<Piece>,
    pub seen: Seen,
}

impl Diff {
    pub fn words(&self) -> String {
        let game = self.game.map_or("nothing".to_string(), |p| format!("a {}", piece_words(p)));
        format!("{}: the game has {game}, the camera sees {}", sqname(self.sq), self.seen.words())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    Same,
    Occluded { unknown: usize },
    Moves(Vec<Move>),
    Unsure { moves: Vec<Move>, unread: Vec<usize> },
    Promotion(Vec<Move>),
    Choice(Vec<Move>),
    Mismatch { diffs: Vec<Diff>, note: String },
}

pub const MAX_UNKNOWN: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Obs {
    Empty,
    Is(Piece),
    Side(Color),
    Unknown,
}

fn obs_of(seen: Seen, sq: usize) -> Obs {
    match seen {
        Seen::Empty => Obs::Empty,
        Seen::Unknown => Obs::Unknown,
        Seen::Marker(id) => match piece_of_marker(id) {
            Some(p) if p.kind == Kind::P && (sq < 8 || sq >= 56) => Obs::Side(p.color),
            Some(p) => Obs::Is(p),
            None => Obs::Unknown,
        },
    }
}

fn fits(o: Obs, b: Option<Piece>) -> bool {
    match (o, b) {
        (Obs::Unknown, _) | (Obs::Empty, None) => true,
        (Obs::Is(p), Some(q)) => p == q,
        (Obs::Side(c), Some(q)) => c == q.color,
        _ => false,
    }
}

fn certain(o: Obs) -> bool {
    matches!(o, Obs::Empty | Obs::Is(_))
}

struct Obsv([Obs; 64]);

impl Obsv {
    fn fits(&self, b: &Board) -> bool {
        (0..64).all(|i| fits(self.0[i], b[i]))
    }
    fn unread(&self, before: &Board, after: &Board) -> Vec<usize> {
        (0..64).filter(|&i| before[i] != after[i] && !certain(self.0[i])).collect()
    }
}

pub fn diffs(board: &Board, seen: &BoardSeen) -> Vec<Diff> {
    (0..64).filter(|&i| !fits(obs_of(seen[i], i), board[i])).map(|i| Diff { sq: i, game: board[i], seen: seen[i] }).collect()
}

pub fn infer(board: &Board, turn: Color, ep: Option<u8>, seen: &BoardSeen) -> Verdict {
    let o = Obsv(std::array::from_fn(|i| obs_of(seen[i], i)));
    let unknown = o.0.iter().filter(|x| **x == Obs::Unknown).count();
    if unknown > MAX_UNKNOWN {
        return Verdict::Occluded { unknown };
    }
    if o.fits(board) {
        return Verdict::Same;
    }
    let legal = legal_moves(board, turn, ep);
    let one: Vec<(Move, Board)> = legal.iter().map(|m| (*m, apply_move(board, m))).filter(|(_, b)| o.fits(b)).collect();
    if !one.is_empty() {
        let mut pairs: Vec<(u8, u8)> = one.iter().map(|(m, _)| (m.frm, m.to)).collect();
        pairs.dedup();
        if pairs.len() == 1 {
            if one.len() > 1 {
                return Verdict::Promotion(one.into_iter().map(|(m, _)| m).collect());
            }
            let (m, b) = one[0];
            let unread = o.unread(board, &b);
            return if unread.is_empty() { Verdict::Moves(vec![m]) } else { Verdict::Unsure { moves: vec![m], unread } };
        }
        let sure: Vec<Move> = one.iter().filter(|(_, b)| o.unread(board, b).is_empty()).map(|(m, _)| *m).collect();
        if sure.len() == 1 {
            return Verdict::Moves(sure);
        }
        return Verdict::Choice(one.into_iter().map(|(m, _)| m).collect());
    }
    let mut two: Vec<(Move, Move, Board)> = Vec::new();
    'outer: for m1 in &legal {
        let b1 = apply_move(board, m1);
        for m2 in legal_moves(&b1, turn.opp(), m1.dbl) {
            let b2 = apply_move(&b1, &m2);
            if o.fits(&b2) {
                two.push((*m1, m2, b2));
                if two.len() > 1 {
                    break 'outer;
                }
            }
        }
    }
    if let [(m1, m2, b2)] = two.as_slice() {
        let unread = o.unread(board, b2);
        return if unread.is_empty() { Verdict::Moves(vec![*m1, *m2]) } else { Verdict::Unsure { moves: vec![*m1, *m2], unread } };
    }
    Verdict::Mismatch { diffs: diffs(board, seen), note: mismatch_note(board, turn, &o) }
}

fn mismatch_note(board: &Board, turn: Color, o: &Obsv) -> String {
    for side in [turn, turn.opp()] {
        let row = if side == Color::W { 7 } else { 0 };
        let king = Piece { color: side, kind: Kind::K };
        if board[row * 8 + 4] == Some(king) && o.0[row * 8 + 4] != Obs::Is(king) && [row * 8 + 2, row * 8 + 6].iter().any(|&s| o.0[s] == Obs::Is(king)) {
            return "Castling is not part of Kramnik Chess: put the king and the rook back, then make another move.".into();
        }
    }
    if legal_moves(board, turn.opp(), None).iter().any(|m| o.fits(&apply_move(board, m))) {
        return format!("It is {}'s move, but {} seems to have moved: put that piece back.", side_words(turn), side_words(turn.opp()));
    }
    "No legal move gives what the camera sees. Put the real board right (the squares are listed), or take back the last move in the game.".into()
}

pub fn start_diffs(seen: &BoardSeen) -> Vec<Diff> {
    diffs(&init_board(), seen)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, Mode};

    struct Real {
        ids: [Option<usize>; 64],
        spare: usize,
    }

    impl Real {
        fn new() -> Real {
            Real { ids: start_markers(), spare: 40 }
        }
        fn play(&mut self, m: &Move, pawn_stays: bool) {
            let id = self.ids[m.frm as usize].take();
            if let Some(e) = m.ep {
                self.ids[e as usize] = None;
            }
            self.ids[m.to as usize] = if m.promo.is_some() && !pawn_stays {
                self.spare += 1;
                Some(self.spare - 1)
            } else {
                id
            };
        }
        fn seen(&self) -> BoardSeen {
            std::array::from_fn(|i| self.ids[i].map_or(Seen::Empty, Seen::Marker))
        }
    }

    fn mv(g: &Game, san: &str) -> Move {
        g.move_from_san(san).unwrap_or_else(|| panic!("{san} is not legal"))
    }

    fn sq(name: &str) -> usize {
        (0..64).find(|&i| sqname(i) == name).unwrap()
    }

    #[test]
    fn markers_are_the_printed_pieces() {
        let start = start_markers();
        let b = init_board();
        for i in 0..64 {
            assert_eq!(start[i].and_then(piece_of_marker), b[i], "{}", sqname(i));
        }
        assert_eq!(start.iter().flatten().count(), 32);
        assert_eq!(piece_of_marker(8), Some(Piece { color: Color::W, kind: Kind::K }));
        assert_eq!(start[sq("e1")], Some(8));
        assert_eq!(start[sq("a8")], Some(26));
        assert_eq!(piece_of_marker(49).unwrap().kind, Kind::N);
        assert!(piece_of_marker(0).is_none() && piece_of_marker(62).is_none());
    }

    #[test]
    fn a_game_with_capture_en_passant_self_capture_and_promotions() {
        let mut g = Game::new(Mode::Human, Color::W);
        let mut real = Real::new();
        assert_eq!(infer(&g.board, g.turn, g.ep, &real.seen()), Verdict::Same);
        for san in ["e4", "a6", "e5", "d5", "exd6", "a5", "dxc7", "a4", "Qxd2", "a3"] {
            let m = mv(&g, san);
            real.play(&m, false);
            assert_eq!(infer(&g.board, g.turn, g.ep, &real.seen()), Verdict::Moves(vec![m]), "{san}");
            g.do_move(m);
        }
        let m = mv(&g, "cxb8=Q");
        real.play(&m, false);
        assert_eq!(infer(&g.board, g.turn, g.ep, &real.seen()), Verdict::Moves(vec![m]));
        g.do_move(m);
        let m = mv(&g, "axb2");
        real.play(&m, false);
        g.do_move(m);
        let m = mv(&g, "Qd3");
        real.play(&m, false);
        g.do_move(m);
        let m = mv(&g, "bxa1=Q");
        real.play(&m, true);
        match infer(&g.board, g.turn, g.ep, &real.seen()) {
            Verdict::Promotion(ms) => {
                assert_eq!(ms.len(), 4);
                assert!(ms.iter().all(|x| x.frm == m.frm && x.to == m.to));
            }
            v => panic!("{v:?}"),
        }
    }

    #[test]
    fn unread_squares_hands_two_moves_and_choices() {
        let g = Game::new(Mode::Human, Color::W);
        let mut real = Real::new();
        let m = mv(&g, "Nf3");
        real.play(&m, false);
        let mut s = real.seen();
        s[sq("f3")] = Seen::Unknown;
        assert_eq!(infer(&g.board, g.turn, g.ep, &s), Verdict::Unsure { moves: vec![m], unread: vec![sq("f3")] });
        s[sq("h3")] = Seen::Unknown;
        assert!(matches!(infer(&g.board, g.turn, g.ep, &s), Verdict::Choice(ms) if ms.len() == 2));
        let mut h = real.seen();
        for n in ["e2", "e3", "e4", "f2", "f3"] {
            h[sq(n)] = Seen::Unknown;
        }
        assert!(matches!(infer(&g.board, g.turn, g.ep, &h), Verdict::Occluded { unknown: 5 }));
        let mut g2 = g.clone();
        g2.do_move(m);
        let m2 = mv(&g2, "e5");
        real.play(&m2, false);
        assert_eq!(infer(&g.board, g.turn, g.ep, &real.seen()), Verdict::Moves(vec![m, m2]));
    }

    #[test]
    fn castling_and_a_move_out_of_turn_are_refused_plainly() {
        let mut g = Game::new(Mode::Human, Color::W);
        let mut real = Real::new();
        for san in ["e4", "e5", "Nf3", "Nc6", "Bc4", "Nf6"] {
            let m = mv(&g, san);
            real.play(&m, false);
            g.do_move(m);
        }
        let mut s = real.seen();
        s[sq("g1")] = s[sq("e1")];
        s[sq("e1")] = Seen::Empty;
        s[sq("f1")] = s[sq("h1")];
        s[sq("h1")] = Seen::Empty;
        match infer(&g.board, g.turn, g.ep, &s) {
            Verdict::Mismatch { diffs, note } => {
                assert!(note.contains("Castling is not part of Kramnik Chess"), "{note}");
                assert_eq!(diffs.len(), 4);
                assert!(diffs.iter().any(|d| d.words() == "e1: the game has a white king, the camera sees nothing"), "{diffs:?}");
            }
            v => panic!("{v:?}"),
        }
        let mut real2 = Real::new();
        let g0 = Game::new(Mode::Human, Color::W);
        real2.ids[sq("e5")] = real2.ids[sq("e7")].take();
        match infer(&g0.board, g0.turn, g0.ep, &real2.seen()) {
            Verdict::Mismatch { note, .. } => assert!(note.contains("It is White's move, but Black seems to have moved"), "{note}"),
            v => panic!("{v:?}"),
        }
        let mut s = Real::new().seen();
        s[sq("g1")] = Seen::Unknown;
        s[sq("b1")] = Seen::Empty;
        s[sq("c4")] = Seen::Marker(14);
        assert!(matches!(infer(&g0.board, g0.turn, g0.ep, &s), Verdict::Mismatch { diffs, .. } if diffs.len() == 2));
        assert!(start_diffs(&start_seen()).is_empty());
    }
}
