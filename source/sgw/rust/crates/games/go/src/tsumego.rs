// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::insight::py_sum;
use crate::game::Game;
use crate::sgf::{Move, NodeId, Colour};

const NEAR_TO_EDGE: i32 = 2;
const OFFENCE_TO_WIN: f64 = 5.0;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Cell {
    stone: bool,
    black: bool,
    frame: bool,
    region: bool,
}

type Board = Vec<Vec<Cell>>;

pub struct Frame {
    pub blacks: Vec<(i32, i32)>,
    pub whites: Vec<(i32, i32)>,
    pub region: Option<((i32, i32), (i32, i32))>,
}

fn sizes(b: &Board) -> (i32, i32) {
    (b.len() as i32, b[0].len() as i32)
}

fn snap(k: i32, to: i32) -> i32 {
    if (k - to).abs() <= NEAR_TO_EDGE { to } else { k }
}

fn height(k: i32, size: i32) -> f64 {
    size as f64 - (k as f64 - (size - 1) as f64 / 2.0).abs()
}

#[derive(Clone, Copy)]
struct Z {
    i: i32,
    j: i32,
    black: bool,
}

fn min_by(ary: &[Z], key: fn(&Z) -> i32, sign: i32) -> Z {
    let by: Vec<i32> = ary.iter().map(|z| sign * key(z)).collect();
    let m = *by.iter().min().unwrap();
    ary[by.iter().position(|v| *v == m).unwrap()]
}

fn flip_ij(ij: (i32, i32), sz: (i32, i32), spec: [bool; 3]) -> (i32, i32) {
    let (i, j) = ij;
    let fi = if spec[0] { sz.0 - 1 - i } else { i };
    let fj = if spec[1] { sz.1 - 1 - j } else { j };
    if spec[2] { (fj, fi) } else { (fi, fj) }
}

fn flip_stones(stones: &Board, spec: [bool; 3]) -> Board {
    let sz = sizes(stones);
    let (ni, nj) = if spec[2] { (sz.1, sz.0) } else { sz };
    let mut out = vec![vec![Cell::default(); nj as usize]; ni as usize];
    for (i, row) in stones.iter().enumerate() {
        for (j, z) in row.iter().enumerate() {
            let (a, b) = flip_ij((i as i32, j as i32), sz, spec);
            out[a as usize][b as usize] = *z;
        }
    }
    out
}

fn put_stone(stones: &mut Board, sz: (i32, i32), i: i32, j: i32, black: bool, empty: bool, region_mark: bool) {
    if i < 0 || sz.0 <= i || j < 0 || sz.1 <= j {
        return;
    }
    stones[i as usize][j as usize] = if empty { Cell::default() } else { Cell { stone: true, black, frame: true, region: region_mark } };
}

fn inside(i: i32, j: i32, r: [i32; 4]) -> bool {
    r[0] <= i && i <= r[1] && r[2] <= j && j <= r[3]
}

fn put_twin(stones: &mut Board, sz: (i32, i32), beg: i32, end: i32, at0: i32, at1: i32, is_black: bool, reverse: bool) {
    for at in [at0, at1] {
        for k in beg..=end {
            let (i, j) = if reverse { (at, k) } else { (k, at) };
            put_stone(stones, sz, i, j, is_black, false, true);
        }
    }
}

fn put_border(stones: &mut Board, sz: (i32, i32), fr: [i32; 4], is_black: bool) {
    let [i0, i1, j0, j1] = fr;
    put_twin(stones, sz, i0, i1, j0, j1, is_black, false);
    put_twin(stones, sz, j0, j1, i0, i1, is_black, true);
}

fn put_outside(stones: &mut Board, sz: (i32, i32), fr: [i32; 4], black_to_attack: bool, komi: f64) {
    let (isize, jsize) = sz;
    let mut count = 0i32;
    let offense_komi = (if black_to_attack { 1.0 } else { -1.0 }) * komi;
    let defense_area = ((isize * jsize) as f64 - offense_komi - OFFENCE_TO_WIN) / 2.0;
    for i in 0..isize {
        for j in 0..jsize {
            if inside(i, j, fr) {
                continue;
            }
            count += 1;
            let black_p = black_to_attack != ((count as f64) <= defense_area);
            let empty_p = (i + j) % 2 == 0 && ((count as f64) - defense_area).abs() > isize as f64;
            put_stone(stones, sz, i, j, black_p, empty_p, false);
        }
    }
}

const OFFENSE_KO_THREAT: &str = "\n....OOOX.\n.....XXXX\n";
const DEFENSE_KO_THREAT: &str = "\n..\n..\nX.\nXO\nOO\n.O\n";

fn put_ko_threat(stones: &mut Board, sz: (i32, i32), fr: [i32; 4], black_to_attack: bool, black_to_play: bool, ko: bool) {
    let (isize, jsize) = sz;
    let for_offense = ko != (black_to_attack != black_to_play);
    let (pattern, top_p, left_p) = if for_offense { (OFFENSE_KO_THREAT, true, false) } else { (DEFENSE_KO_THREAT, false, true) };
    let aa: Vec<Vec<char>> = pattern.lines().filter(|l| !l.is_empty()).map(|l| l.chars().collect()).collect();
    let (height, width) = (aa.len() as i32, aa[0].len() as i32);
    for (i, row) in aa.iter().enumerate() {
        for (j, &ch) in row.iter().enumerate() {
            let ai = i as i32 + if top_p { 0 } else { isize - height };
            let aj = j as i32 + if left_p { 0 } else { jsize - width };
            if inside(ai, aj, fr) {
                return;
            }
            let black = black_to_attack != (ch == 'O');
            put_stone(stones, sz, ai, aj, black, ch == '.', false);
        }
    }
}

fn guess_black_to_attack(extrema: &[Z; 4], sz: (i32, i32)) -> bool {
    let vals: Vec<f64> = extrema.iter().map(|z| (if z.black { 1.0 } else { -1.0 }) * (height(z.i, sz.0) + height(z.j, sz.1))).collect();
    py_sum(&vals) > 0.0
}

fn frame_stones(mut stones: Board, komi: f64, black_to_play: bool, ko: bool, margin: i32) -> Board {
    let sz = sizes(&stones);
    let (isize, jsize) = sz;
    let ijs: Vec<Z> = stones
        .iter()
        .enumerate()
        .flat_map(|(i, row)| row.iter().enumerate().filter(|(_, c)| c.stone).map(move |(j, c)| Z { i: i as i32, j: j as i32, black: c.black }))
        .collect();
    if ijs.is_empty() {
        return vec![];
    }
    let top = min_by(&ijs, |z| z.i, 1);
    let left = min_by(&ijs, |z| z.j, 1);
    let bottom = min_by(&ijs, |z| z.i, -1);
    let right = min_by(&ijs, |z| z.j, -1);
    let (imin, jmin) = (snap(top.i, 0), snap(left.j, 0));
    let (imax, jmax) = (snap(bottom.i, isize - 1), snap(right.j, jsize - 1));
    let need_flip = |kmin: i32, kmax: i32, size: i32| kmin < size - kmax - 1;
    let spec = if imin < jmin { [false, false, true] } else { [need_flip(imin, imax, isize), need_flip(jmin, jmax, jsize), false] };
    if spec.iter().any(|b| *b) {
        let flipped = flip_stones(&stones, spec);
        let filled = frame_stones(flipped, komi, black_to_play, ko, margin);
        return flip_stones(&filled, spec);
    }
    let fr = [imin - margin, imax + margin, jmin - margin, jmax + margin];
    let black_to_attack = guess_black_to_attack(&[top, bottom, left, right], sz);
    put_border(&mut stones, sz, fr, black_to_attack);
    put_outside(&mut stones, sz, fr, black_to_attack, komi);
    put_ko_threat(&mut stones, sz, fr, black_to_attack, black_to_play, ko);
    stones
}

pub fn tsumego_frame(bw_board: &[Vec<char>], komi: f64, black_to_play: bool, ko: bool, margin: i32) -> Frame {
    let stones: Board = bw_board
        .iter()
        .map(|row| row.iter().map(|&s| if s == 'B' || s == 'W' { Cell { stone: true, black: s == 'B', ..Default::default() } } else { Cell::default() }).collect())
        .collect();
    let filled = frame_stones(stones, komi, black_to_play, ko, margin);
    let mut blacks = vec![];
    let mut whites = vec![];
    let mut region_pos: Vec<(i32, i32)> = vec![];
    for (i, row) in filled.iter().enumerate() {
        for (j, c) in row.iter().enumerate() {
            if c.region {
                region_pos.push((i as i32, j as i32));
            }
        }
    }
    for (i, row) in filled.iter().enumerate() {
        for (j, c) in row.iter().enumerate() {
            if c.frame {
                if c.black { blacks.push((i as i32, j as i32)) } else { whites.push((i as i32, j as i32)) }
            }
        }
    }
    let region = if region_pos.is_empty() {
        None
    } else {
        let ri = (region_pos.iter().map(|p| p.0).min().unwrap(), region_pos.iter().map(|p| p.0).max().unwrap());
        let rj = (region_pos.iter().map(|p| p.1).min().unwrap(), region_pos.iter().map(|p| p.1).max().unwrap());
        if ri.0 < ri.1 && rj.0 < rj.1 { Some((ri, rj)) } else { None }
    };
    Frame { blacks, whites, region }
}

pub fn sgf_from_ijs(ijs: &[(i32, i32)], isize: i32, jsize: i32) -> Vec<String> {
    ijs.iter().map(|&(i, j)| Move::new(Some((j, i)), Colour::B).sgf((jsize, isize))).collect()
}

pub fn tsumego_frame_from_game(game: &mut Game, komi: f64, black_to_play: bool, ko: bool, margin: i32) -> (NodeId, Option<((i32, i32), (i32, i32))>) {
    let bw: Vec<Vec<char>> = game.board.iter().map(|line| line.iter().map(|&c| if c >= 0 { game.chains[c as usize][0].player.map(|p| p.ch()).unwrap_or('-') } else { '-' }).collect()).collect();
    let (isize, jsize) = (bw.len() as i32, bw[0].len() as i32);
    let f = tsumego_frame(&bw, komi, black_to_play, ko, margin);
    let node = game.tree.add_child(
        game.current,
        vec![("AB".to_string(), sgf_from_ijs(&f.blacks, isize, jsize)), ("AW".to_string(), sgf_from_ijs(&f.whites, isize, jsize))],
    );
    (node, f.region.map(|(ri, rj)| (rj, ri)))
}
