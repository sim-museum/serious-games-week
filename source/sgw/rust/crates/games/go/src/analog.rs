// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::game::{Game, GameError, IllegalMove};
use crate::sgf::{Colour, Move};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Seen {
    Empty,
    Black,
    White,
    Unknown,
}

impl Seen {
    pub fn of(c: Option<Colour>) -> Seen {
        match c {
            None => Seen::Empty,
            Some(Colour::B) => Seen::Black,
            Some(Colour::W) => Seen::White,
        }
    }
    pub fn colour(self) -> Option<Colour> {
        match self {
            Seen::Black => Some(Colour::B),
            Seen::White => Some(Colour::W),
            _ => None,
        }
    }
    pub fn words(self) -> &'static str {
        match self {
            Seen::Empty => "nothing",
            Seen::Black => "a black stone",
            Seen::White => "a white stone",
            Seen::Unknown => "something it cannot read",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
    pub seen: Seen,
    pub sure: bool,
}

impl Cell {
    pub const UNKNOWN: Cell = Cell { seen: Seen::Unknown, sure: false };
    pub fn sure(seen: Seen) -> Cell {
        Cell { seen, sure: seen != Seen::Unknown }
    }
    fn certain(self) -> Option<Seen> {
        (self.sure && self.seen != Seen::Unknown).then_some(self.seen)
    }
}

pub type Pt = (i32, i32);

pub fn size_of(game: &Game) -> usize {
    game.board.len()
}

pub fn position(game: &Game) -> Vec<Option<Colour>> {
    let n = size_of(game);
    let mut v = vec![None; n * n];
    for m in game.stones() {
        if let (Some((x, y)), Some(c)) = (m.coords, m.player) {
            v[y as usize * n + x as usize] = Some(c);
        }
    }
    v
}

pub fn point_name(p: Pt) -> String {
    Move::new(Some(p), Colour::B).gtp()
}

pub fn point_list(ps: &[Pt]) -> String {
    ps.iter().map(|&p| point_name(p)).collect::<Vec<_>>().join(", ")
}

pub fn colour_words(c: Colour) -> &'static str {
    if c == Colour::B { "Black" } else { "White" }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diff {
    pub at: Pt,
    pub game: Option<Colour>,
    pub seen: Seen,
}

impl Diff {
    pub fn words(&self) -> String {
        let game = match self.game {
            None => "nothing",
            Some(Colour::B) => "a black stone",
            Some(Colour::W) => "a white stone",
        };
        format!("{}: the game has {game}, the camera sees {}", point_name(self.at), self.seen.words())
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    Same { lift: Vec<Pt> },
    Occluded { unknown: usize },
    Moves { moves: Vec<Move>, lift: Vec<Pt> },
    Unsure { moves: Vec<Move>, unread: Vec<Pt>, lift: Vec<Pt> },
    PassAndMove { moves: Vec<Move>, lift: Vec<Pt> },
    Illegal { at: Pt, colour: Colour, why: String },
    Mismatch { diffs: Vec<Diff>, note: String },
}

pub const MAX_UNKNOWN: usize = 6;

pub fn illegal_words(e: &IllegalMove) -> String {
    match e {
        IllegalMove::Ko => "ko: the stone just taken cannot be retaken at once; play elsewhere first".into(),
        IllegalMove::Occupied => "the point is taken already".into(),
        IllegalMove::SingleStoneSuicide | IllegalMove::Suicide => "the stone would have no liberty (suicide)".into(),
        IllegalMove::Outside(_) => "the point is not on the board".into(),
    }
}

fn fits(seen: &[Cell], pos: &[Option<Colour>], lift: &[(usize, Colour)]) -> bool {
    seen.iter().zip(pos).enumerate().all(|(i, (c, want))| match c.certain() {
        None => true,
        Some(s) => s == Seen::of(*want) || (want.is_none() && lift.iter().any(|&(j, col)| j == i && Seen::of(Some(col)) == s)),
    })
}

fn pt_of(i: usize, n: usize) -> Pt {
    ((i % n) as i32, (i / n) as i32)
}

fn try_moves(game: &Game, moves: &[Move]) -> Result<(Vec<Option<Colour>>, Vec<(usize, Colour)>), IllegalMove> {
    let mut g = game.clone();
    let n = size_of(game);
    let mut caught = Vec::new();
    for m in moves {
        match g.play(*m, false) {
            Ok(_) => {}
            Err(GameError::Illegal(e)) => return Err(e),
            Err(_) => return Err(IllegalMove::Outside(m.gtp())),
        }
        for c in &g.last_capture {
            if let (Some((x, y)), Some(col)) = (c.coords, c.player) {
                caught.push((y as usize * n + x as usize, col));
            }
        }
    }
    Ok((position(&g), caught))
}

fn still_there(seen: &[Cell], caught: &[(usize, Colour)], n: usize) -> Vec<Pt> {
    caught.iter().filter(|(i, _)| seen[*i].seen != Seen::Empty).map(|(i, _)| pt_of(*i, n)).collect()
}

pub fn diffs_of(pos: &[Option<Colour>], seen: &[Cell], lift: &[Pt], n: usize) -> Vec<Diff> {
    (0..pos.len())
        .filter(|&i| match seen[i].certain() {
            None => false,
            Some(s) => s != Seen::of(pos[i]) && !(pos[i].is_none() && lift.contains(&pt_of(i, n)) && s != Seen::Empty),
        })
        .map(|i| Diff { at: pt_of(i, n), game: pos[i], seen: seen[i].seen })
        .collect()
}

pub fn diffs(game: &Game, seen: &[Cell], lift: &[Pt]) -> Vec<Diff> {
    diffs_of(&position(game), seen, lift, size_of(game))
}

pub fn infer(game: &Game, seen: &[Cell], lift: &[Pt]) -> Verdict {
    let n = size_of(game);
    let pos = position(game);
    assert_eq!(seen.len(), pos.len(), "a reading of every point");
    let unknown = seen.iter().filter(|c| c.seen == Seen::Unknown).count();
    if unknown > MAX_UNKNOWN {
        return Verdict::Occluded { unknown };
    }
    let lift_c: Vec<(usize, Colour)> = game
        .prisoners
        .iter()
        .rev()
        .filter_map(|m| {
            let (x, y) = m.coords?;
            let i = y as usize * n + x as usize;
            (lift.contains(&(x, y)) && pos[i].is_none()).then_some((i, m.player?))
        })
        .collect();
    let still = |lc: &[(usize, Colour)]| -> Vec<Pt> {
        lc.iter().filter(|(i, _)| seen[*i].seen != Seen::Empty && pos[*i].is_none()).map(|(i, _)| pt_of(*i, n)).collect()
    };
    let same = fits(seen, &pos, &lift_c);
    let to_move = game.tree.next_player(game.current);
    let lifted_here = |i: usize, s: Seen| lift_c.iter().any(|&(j, c)| j == i && Seen::of(Some(c)) == s);
    let added: Vec<(usize, Colour, bool)> = (0..pos.len())
        .filter(|&i| pos[i].is_none())
        .filter_map(|i| {
            let c = seen[i].seen.colour()?;
            (!lifted_here(i, seen[i].seen)).then_some((i, c, seen[i].sure))
        })
        .collect();
    if same && added.is_empty() {
        return Verdict::Same { lift: still(&lift_c) };
    }
    let mv = |i: usize, c: Colour| Move::new(Some(pt_of(i, n)), c);
    let finish = |moves: Vec<Move>, after: &[Option<Colour>], caught: &[(usize, Colour)], unsure: Vec<Pt>| -> Option<Verdict> {
        let mut all_lift = lift_c.clone();
        all_lift.extend(caught.iter().copied());
        if !fits(seen, after, &all_lift) {
            return None;
        }
        let mut lift = still(&lift_c);
        lift.extend(still_there(seen, caught, n));
        Some(if unsure.is_empty() { Verdict::Moves { moves, lift } } else { Verdict::Unsure { moves, unread: unsure, lift } })
    };
    match added.as_slice() {
        [(i, c, sure)] if *c == to_move => match try_moves(game, &[mv(*i, *c)]) {
            Err(e) if *sure => {
                return Verdict::Illegal { at: pt_of(*i, n), colour: *c, why: illegal_words(&e) };
            }
            Err(_) => {}
            Ok((after, caught)) => {
                let unsure = if *sure { vec![] } else { vec![pt_of(*i, n)] };
                if let Some(v) = finish(vec![mv(*i, *c)], &after, &caught, unsure) {
                    return v;
                }
            }
        },
        [(i, c, _)] => {
            let moves = vec![Move::pass(to_move), mv(*i, *c)];
            if let Ok((after, caught)) = try_moves(game, &moves) {
                if let Some(Verdict::Moves { moves, lift } | Verdict::Unsure { moves, lift, .. }) = finish(moves, &after, &caught, vec![]) {
                    return Verdict::PassAndMove { moves, lift };
                }
            }
        }
        [a, b] if a.1 != b.1 => {
            let (first, second) = if a.1 == to_move { (a, b) } else { (b, a) };
            let moves = vec![mv(first.0, first.1), mv(second.0, second.1)];
            if let Ok((after, caught)) = try_moves(game, &moves) {
                let unsure: Vec<Pt> = [first, second].iter().filter(|x| !x.2).map(|x| pt_of(x.0, n)).collect();
                if let Some(v) = finish(moves, &after, &caught, unsure) {
                    return v;
                }
            }
        }
        _ => {}
    }
    if same {
        return Verdict::Same { lift: still(&lift_c) };
    }
    Verdict::Mismatch { diffs: diffs_of(&pos, seen, lift, n), note: mismatch_note(&pos, seen, &added, to_move) }
}

fn mismatch_note(pos: &[Option<Colour>], seen: &[Cell], added: &[(usize, Colour, bool)], to_move: Colour) -> String {
    let swapped = (0..pos.len()).any(|i| pos[i].is_some() && seen[i].certain().is_some_and(|s| s != Seen::Empty && s != Seen::of(pos[i])));
    if swapped {
        return "A stone cannot go on a point that is taken: put the stone that was there back, then play elsewhere.".into();
    }
    let mine = added.iter().filter(|a| a.1 == to_move).count();
    let theirs = added.len() - mine;
    if mine > 1 || theirs > 1 {
        return format!(
            "More than one new stone of the same colour is on the board. It is {}'s move: one stone at a time. Take the extra stones off.",
            colour_words(to_move)
        );
    }
    let missing = (0..pos.len()).any(|i| pos[i].is_some() && seen[i].certain() == Some(Seen::Empty));
    if missing && added.is_empty() {
        return "Stones are missing from the board (they are not captured by the rules): put them back, or take back the last move in the game.".into();
    }
    "No legal move gives what the camera sees. Put the real board right (the points are listed), or take back the last move in the game.".into()
}

pub fn start_diffs(game: &Game, seen: &[Cell]) -> Vec<Diff> {
    diffs(game, seen, &[])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game9() -> Game {
        Game::new_game(&[("SZ", "9")], 0).unwrap()
    }

    fn read(g: &Game) -> Vec<Cell> {
        position(g).iter().map(|c| Cell::sure(Seen::of(*c))).collect()
    }

    fn play(g: &mut Game, s: &str) {
        let c = g.tree.next_player(g.current);
        g.play(Move::from_gtp(s, c).unwrap(), false).unwrap();
    }

    fn idx(g: &Game, s: &str) -> usize {
        let (x, y) = Move::from_gtp(s, Colour::B).unwrap().coords.unwrap();
        y as usize * size_of(g) + x as usize
    }

    #[test]
    fn one_stone_is_a_move_and_the_same_board_is_same() {
        let g = game9();
        let mut r = read(&g);
        assert_eq!(infer(&g, &r, &[]), Verdict::Same { lift: vec![] });
        r[idx(&g, "E5")] = Cell::sure(Seen::Black);
        assert_eq!(infer(&g, &r, &[]), Verdict::Moves { moves: vec![Move::from_gtp("E5", Colour::B).unwrap()], lift: vec![] });
        r[idx(&g, "E5")] = Cell { seen: Seen::Black, sure: false };
        assert!(matches!(infer(&g, &r, &[]), Verdict::Unsure { .. }));
    }

    #[test]
    fn a_capture_counts_before_the_stones_are_lifted() {
        let mut g2 = game9();
        for s in ["D5", "E5", "E4", "A1", "F5", "A2"] {
            play(&mut g2, s);
        }
        let mut r = read(&g2);
        r[idx(&g2, "E6")] = Cell::sure(Seen::Black);
        match infer(&g2, &r, &[]) {
            Verdict::Moves { moves, lift } => {
                assert_eq!(moves[0].gtp(), "E6");
                assert_eq!(lift, vec![(4, 4)]);
            }
            v => panic!("{v:?}"),
        }
        play(&mut g2, "E6");
        assert_eq!(infer(&g2, &r, &[(4, 4)]), Verdict::Same { lift: vec![(4, 4)] });
        r[idx(&g2, "E5")] = Cell::sure(Seen::Empty);
        assert_eq!(infer(&g2, &r, &[(4, 4)]), Verdict::Same { lift: vec![] });
    }

    #[test]
    fn ko_and_wrong_side_and_two_moves() {
        let mut g = game9();
        for s in ["D5", "E5", "C4", "F4", "D3", "E3", "J9", "D4", "E4"] {
            play(&mut g, s);
        }
        assert_eq!(g.prisoner_count(), (0, 1));
        let mut r = read(&g);
        r[idx(&g, "D4")] = Cell::sure(Seen::White);
        r[idx(&g, "E4")] = Cell::sure(Seen::Empty);
        match infer(&g, &r, &[]) {
            Verdict::Illegal { at, why, .. } => {
                assert_eq!(point_name(at), "D4");
                assert!(why.starts_with("ko"), "{why}");
            }
            v => panic!("{v:?}"),
        }
        let mut r = read(&g);
        r[idx(&g, "A1")] = Cell::sure(Seen::Black);
        match infer(&g, &r, &[]) {
            Verdict::PassAndMove { moves, .. } => {
                assert!(moves[0].is_pass());
                assert_eq!(moves[1].gtp(), "A1");
            }
            v => panic!("{v:?}"),
        }
        r[idx(&g, "A9")] = Cell::sure(Seen::White);
        match infer(&g, &r, &[]) {
            Verdict::Moves { moves, .. } => assert_eq!(moves.iter().map(|m| m.gtp()).collect::<Vec<_>>(), ["A9", "A1"]),
            v => panic!("{v:?}"),
        }
        let mut r = read(&g);
        r[idx(&g, "D5")] = Cell::sure(Seen::White);
        match infer(&g, &r, &[]) {
            Verdict::Mismatch { diffs, note } => {
                assert_eq!(diffs[0].words(), "D5: the game has a black stone, the camera sees a white stone");
                assert!(note.contains("taken"), "{note}");
            }
            v => panic!("{v:?}"),
        }
        let mut r = read(&g);
        for s in ["A1", "B1", "C1", "A2", "B2", "C2", "A3"] {
            r[idx(&g, s)] = Cell::UNKNOWN;
        }
        assert!(matches!(infer(&g, &r, &[]), Verdict::Occluded { .. }));
    }
}
