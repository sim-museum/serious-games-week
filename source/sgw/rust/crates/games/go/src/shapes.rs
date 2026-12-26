//! Names a move's shape as Sabaki does ("Hane", "Tiger's Mouth", "Atari", "4-4 Point" ...): a line-for-line port of
//! KaTrain's shapes.py, itself a port of @sabaki/boardmatcher 1.3.0 (MIT, Copyright (c) 2018-2020 Yichuan Shen).
//! The shape library is data/shape_library.json.
//!
//! Board: `data[y][x]` with 1 = black, -1 = white, 0 = empty (row 0 at the top), the position BEFORE the move.

use crate::sgf::{Colour, NodeId, Tree};
use serde_json::Value;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct Pattern {
    pub name: String,
    pub size: Option<i64>,
    pub corner: bool,
    pub anchors: Vec<((i32, i32), i32)>,
    pub vertices: Vec<((i32, i32), i32)>,
}

fn pt(v: &Value) -> (i32, i32) {
    (v[0].as_i64().unwrap() as i32, v[1].as_i64().unwrap() as i32)
}

fn pairs(v: Option<&Value>) -> Vec<((i32, i32), i32)> {
    v.and_then(|a| a.as_array())
        .map(|a| a.iter().map(|e| (pt(&e[0]), e[1].as_i64().unwrap() as i32)).collect())
        .unwrap_or_default()
}

pub fn library() -> &'static [Pattern] {
    static L: OnceLock<Vec<Pattern>> = OnceLock::new();
    L.get_or_init(|| {
        let v: Value = serde_json::from_str(include_str!("../data/shape_library.json")).unwrap();
        v.as_array()
            .unwrap()
            .iter()
            .map(|p| Pattern {
                name: p["name"].as_str().unwrap().to_string(),
                size: p.get("size").and_then(|s| s.as_str()).and_then(|s| s.trim().parse().ok()),
                corner: p.get("type").and_then(|t| t.as_str()) == Some("corner"),
                anchors: pairs(p.get("anchors")),
                vertices: pairs(p.get("vertices")),
            })
            .collect()
    })
}

fn has(v: (i32, i32), w: i32, h: i32) -> bool {
    0 <= v.0 && v.0 < w && 0 <= v.1 && v.1 < h
}

fn neighbors(v: (i32, i32), w: i32, h: i32) -> Vec<(i32, i32)> {
    let (x, y) = v;
    [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)].into_iter().filter(|n| has(*n, w, h)).collect()
}

fn pseudo_liberties(v: (i32, i32), data: &[Vec<i32>], visited: &mut Vec<(i32, i32)>, result: &mut Vec<(i32, i32)>) -> usize {
    let h = data.len() as i32;
    let w = if data.is_empty() { 0 } else { data[0].len() as i32 };
    let sign = data[v.1 as usize][v.0 as usize];
    visited.push(v);
    for n in neighbors(v, w, h) {
        if result.len() >= 3 {
            break;
        }
        let s = data[n.1 as usize][n.0 as usize];
        if s == -sign || visited.contains(&n) {
            continue;
        }
        if s == 0 && !result.contains(&n) {
            result.push(n);
            continue;
        }
        pseudo_liberties(n, data, visited, result);
    }
    result.len()
}

fn libs_of(v: (i32, i32), data: &[Vec<i32>]) -> usize {
    pseudo_liberties(v, data, &mut vec![], &mut vec![])
}

fn symmetries(v: (i32, i32)) -> [(i32, i32); 8] {
    let (x, y) = v;
    [(x, y), (-x, y), (x, -y), (-x, -y), (y, x), (-y, x), (y, -x), (-y, -x)]
}

fn board_symmetries(v: (i32, i32), w: i32, h: i32) -> Vec<(i32, i32)> {
    let (mx, my) = (w - 1, h - 1);
    symmetries(v).into_iter().map(|(x, y)| (x.rem_euclid(mx), y.rem_euclid(my))).filter(|s| has(*s, w, h)).collect()
}

fn unnamed_hoshis(w: i32, h: i32) -> Vec<(f64, f64)> {
    if w.min(h) <= 7 {
        return vec![];
    }
    let (near_x, near_y) = (if w >= 13 { 3 } else { 2 }, if h >= 13 { 3 } else { 2 });
    let (far_x, far_y) = (w - near_x - 1, h - near_y - 1);
    let (mid_x, mid_y) = ((w - 1) as f64 / 2.0, (h - 1) as f64 / 2.0);
    let mut out = vec![];
    if w % 2 != 0 {
        out.push((mid_x, near_y as f64));
        out.push((mid_x, far_y as f64));
    }
    if h % 2 != 0 {
        out.push((near_x as f64, mid_y));
        out.push((far_x as f64, mid_y));
    }
    out
}

fn match_pattern(data: &[Vec<i32>], anchor: (i32, i32), p: &Pattern) -> bool {
    let h = data.len() as i32;
    let w = if data.is_empty() { 0 } else { data[0].len() as i32 };
    if !has(anchor, w, h) {
        return false;
    }
    if let Some(size) = p.size {
        if w != h || w as i64 != size {
            return false;
        }
    }
    let (x, y) = anchor;
    let sign = data[y as usize][x as usize];
    if sign == 0 {
        return false;
    }
    for &((ax, ay), as_) in &p.anchors {
        if p.corner && !board_symmetries((ax, ay), w, h).contains(&anchor) {
            continue;
        }
        let mut hyp = [true; 8];
        for &((vx, vy), vs) in &p.vertices {
            let symm = symmetries((vx - ax, vy - ay));
            for k in 0..8 {
                if !hyp[k] {
                    continue;
                }
                let (wx, wy) = (x + symm[k].0, y + symm[k].1);
                if !has((wx, wy), w, h) || data[wy as usize][wx as usize] != vs * sign * as_ {
                    hyp[k] = false;
                }
            }
            if !hyp.iter().any(|b| *b) {
                break;
            }
        }
        if hyp.iter().any(|b| *b) {
            return true;
        }
    }
    false
}

pub fn name_move(data: &[Vec<i32>], sign: i32, vertex: Option<(i32, i32)>) -> Option<String> {
    let h = data.len() as i32;
    let w = if data.is_empty() { 0 } else { data[0].len() as i32 };
    let Some(vertex) = vertex.filter(|v| has(*v, w, h)).filter(|_| sign != 0) else { return Some("Pass".into()) };
    let (x, y) = vertex;
    if data[y as usize][x as usize] != 0 {
        return None;
    }
    let nb = neighbors(vertex, w, h);
    for &(nx, ny) in &nb {
        if data[ny as usize][nx as usize] != -sign {
            continue;
        }
        match libs_of((nx, ny), data) {
            1 => return Some("Take".into()),
            2 => return Some("Atari".into()),
            _ => {}
        }
    }
    let mut nxt: Vec<Vec<i32>> = data.to_vec();
    nxt[y as usize][x as usize] = sign;
    if libs_of(vertex, &nxt) == 0 {
        return Some("Suicide".into());
    }
    let friendly = nb.iter().filter(|n| data[n.1 as usize][n.0 as usize] == sign).count();
    if friendly == nb.len() {
        return Some("Fill".into());
    }
    if friendly >= 2 {
        return Some("Connect".into());
    }
    for p in library() {
        if match_pattern(&nxt, vertex, p) {
            return Some(p.name.clone());
        }
    }
    let (fx, fy) = (x as f64, y as f64);
    if (fx, fy) == ((w - 1) as f64 / 2.0, (h - 1) as f64 / 2.0) {
        return Some("Tengen".into());
    }
    if unnamed_hoshis(w, h).contains(&(fx, fy)) {
        return Some("Hoshi".into());
    }
    None
}

fn play(data: &mut [Vec<i32>], x: i32, y: i32, sign: i32) {
    let h = data.len() as i32;
    let w = data[0].len() as i32;
    data[y as usize][x as usize] = sign;
    for n in neighbors((x, y), w, h) {
        if data[n.1 as usize][n.0 as usize] != -sign {
            continue;
        }
        let mut chain = vec![n];
        let mut todo = vec![n];
        let mut libs = false;
        while !todo.is_empty() && !libs {
            let c = todo.pop().unwrap();
            for m in neighbors(c, w, h) {
                let s = data[m.1 as usize][m.0 as usize];
                if s == 0 {
                    libs = true;
                    break;
                }
                if s == -sign && !chain.contains(&m) {
                    chain.push(m);
                    todo.push(m);
                }
            }
        }
        if !libs {
            for (cx, cy) in chain {
                data[cy as usize][cx as usize] = 0;
            }
        }
    }
}

fn sign_of(c: Option<Colour>) -> i32 {
    if c == Some(Colour::B) { 1 } else { -1 }
}

pub fn board_before(tree: &Tree, node: NodeId) -> Result<Vec<Vec<i32>>, crate::sgf::SgfError> {
    let (w, h) = tree.board_size()?;
    let mut data = vec![vec![0; w as usize]; h as usize];
    if let Some(p) = tree.node(node).parent {
        for n in tree.nodes_from_root(p) {
            for m in tree.clear_placements(n)? {
                if let Some((x, y)) = m.coords {
                    data[(h - 1 - y) as usize][x as usize] = 0;
                }
            }
            for m in tree.placements(n)? {
                if let Some((x, y)) = m.coords {
                    data[(h - 1 - y) as usize][x as usize] = sign_of(m.player);
                }
            }
            for m in tree.moves(n)? {
                if let Some((x, y)) = m.coords {
                    play(&mut data, x, h - 1 - y, sign_of(m.player));
                }
            }
        }
    }
    Ok(data)
}

impl Tree {
    pub fn shape_name(&self, node: NodeId) -> Option<String> {
        let m = self.single_move(node).ok()??;
        self.node(node).parent?;
        let (_, h) = self.board_size().ok()?;
        let data = board_before(self, node).ok()?;
        name_move(&data, sign_of(m.player), m.coords.map(|(x, y)| (x, h - 1 - y)))
    }
}
