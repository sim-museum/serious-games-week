// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::shapes::name_move;

pub type Data = Vec<Vec<i32>>;

fn dims(d: &[Vec<i32>]) -> (i32, i32) {
    (if d.is_empty() { 0 } else { d[0].len() as i32 }, d.len() as i32)
}

fn at(d: &[Vec<i32>], p: (i32, i32)) -> Option<i32> {
    let (w, h) = dims(d);
    (p.0 >= 0 && p.1 >= 0 && p.0 < w && p.1 < h).then(|| d[p.1 as usize][p.0 as usize])
}

const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

fn add(p: (i32, i32), d: (i32, i32)) -> (i32, i32) {
    (p.0 + d.0, p.1 + d.1)
}

pub fn chain(d: &[Vec<i32>], p: (i32, i32)) -> (Vec<(i32, i32)>, Vec<(i32, i32)>) {
    let Some(c) = at(d, p).filter(|&c| c != 0) else { return (vec![], vec![]) };
    let (mut stones, mut libs, mut todo) = (vec![p], vec![], vec![p]);
    while let Some(q) = todo.pop() {
        for dir in DIRS {
            let n = add(q, dir);
            match at(d, n) {
                Some(0) if !libs.contains(&n) => libs.push(n),
                Some(s) if s == c && !stones.contains(&n) => {
                    stones.push(n);
                    todo.push(n);
                }
                _ => {}
            }
        }
    }
    (stones, libs)
}

pub fn play(d: &mut Data, sign: i32, p: (i32, i32)) -> Vec<(i32, i32)> {
    d[p.1 as usize][p.0 as usize] = sign;
    let mut captured = vec![];
    for dir in DIRS {
        let n = add(p, dir);
        if at(d, n) == Some(-sign) && !captured.contains(&n) {
            let (stones, libs) = chain(d, n);
            if libs.is_empty() {
                captured.extend(stones);
            }
        }
    }
    for &(x, y) in &captured {
        d[y as usize][x as usize] = 0;
    }
    let (own, libs) = chain(d, p);
    if libs.is_empty() {
        for (x, y) in own {
            d[y as usize][x as usize] = 0;
        }
    }
    captured
}

fn line(p: (i32, i32), w: i32, h: i32) -> i32 {
    p.0.min(w - 1 - p.0).min(p.1).min(h - 1 - p.1) + 1
}

fn to_edge(p: (i32, i32), w: i32, h: i32) -> (i32, i32) {
    let c = [(p.0, (-1, 0)), (w - 1 - p.0, (1, 0)), (p.1, (0, -1)), (h - 1 - p.1, (0, 1))];
    c.iter().min_by_key(|c| c.0).map(|c| c.1).unwrap_or((0, 1))
}

pub fn plain_shape(name: &str) -> Option<String> {
    let s = match name {
        "Take" | "Atari" | "Suicide" | "Pass" => return None,
        "Connect" => "connect",
        "Fill" => "fill",
        "Hane" => "hane",
        "Stretch" => "stretch (nobi)",
        "Diagonal" => "diagonal move (kosumi)",
        "Attachment" => "attachment (tsuke)",
        "Cut" => "cut (kiri)",
        "One-Point Jump" => "one-point jump (ikken tobi)",
        "Two-Point Jump" => "two-point jump",
        "Small Knight" => "knight's move (keima)",
        "Large Knight" => "large knight's move (ogeima)",
        "Shoulder Hit" => "shoulder hit (kata)",
        "Diagonal Jump" => "diagonal jump",
        "Bamboo Joint" => "bamboo joint",
        "Tiger’s Mouth" | "Tiger's Mouth" => "tiger's mouth (hanging connection)",
        "Empty Triangle" => "empty triangle",
        "Turn" => "turn (magari)",
        "Wedge" => "wedge (warikomi)",
        "Low Approach" => "low approach (kakari)",
        "High Approach" => "high approach (kakari)",
        "Low Enclosure" | "High Enclosure" => "corner enclosure (shimari)",
        "3-3 Point Invasion" => "3-3 invasion",
        "4-4 Point" => "4-4 point (star point)",
        "3-4 Point" => "3-4 point (komoku)",
        "3-3 Point" => "3-3 point (san-san)",
        "3-5 Point" => "3-5 point (mokuhazushi)",
        "4-5 Point" => "4-5 point (takamoku)",
        "Hoshi" => "star point (hoshi)",
        "Tengen" => "centre point (tengen)",
        "Shūsaku Opening" => "1-3-5 opening",
        "Kobayashi Opening" => "low framework opening",
        "Sanrensei Opening" => "three star points opening (sanrensei)",
        "Nirensei Opening" => "two star points opening (nirensei)",
        other => {
            let s = other.replace('’', "'");
            return Some(s.split(' ').map(|w| if w == "Chinese" { w.to_string() } else { w.to_lowercase() }).collect::<Vec<_>>().join(" "));
        }
    };
    Some(s.to_string())
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Previous {
    pub at: Option<(i32, i32)>,
    pub captured: Vec<(i32, i32)>,
}

pub fn names(before: &[Vec<i32>], sign: i32, p: Option<(i32, i32)>, prev: &Previous) -> Vec<String> {
    let Some(p) = p else { return vec!["pass".into()] };
    if at(before, p) != Some(0) || sign == 0 {
        return vec![];
    }
    let (w, h) = dims(before);
    let mut after: Data = before.to_vec();
    let captured = play(&mut after, sign, p);
    let mut out: Vec<String> = vec![];
    let push = |s: String, out: &mut Vec<String>| {
        if !s.is_empty() && !out.contains(&s) && out.len() < 3 {
            out.push(s);
        }
    };
    let (own, own_libs) = chain(&after, p);
    if !captured.is_empty() {
        if captured.len() >= 2 && prev.captured == [p] {
            push("snapback".into(), &mut out);
        } else if captured.len() == 1 && own.len() == 1 && own_libs.len() == 1 && own_libs[0] == captured[0] {
            push("takes the ko".into(), &mut out);
        } else if captured.len() == 1 {
            push("capture of one stone".into(), &mut out);
        } else {
            push(format!("capture of {} stones", captured.len()), &mut out);
        }
    } else {
        let atari = DIRS.iter().map(|&d| add(p, d)).any(|n| at(&after, n) == Some(-sign) && chain(&after, n).1.len() == 1);
        if atari {
            push("atari".into(), &mut out);
        }
    }
    if own_libs.len() == 1 && captured.is_empty() && own.len() > 1 {
        push("self-atari".into(), &mut out);
    }
    let shape = name_move(before, sign, Some(p)).and_then(|n| plain_shape(&n));
    let own_chains: Vec<Vec<(i32, i32)>> = {
        let mut v: Vec<Vec<(i32, i32)>> = vec![];
        for d in DIRS {
            let n = add(p, d);
            if at(before, n) == Some(sign) && !v.iter().any(|c| c.contains(&n)) {
                v.push(chain(before, n).0);
            }
        }
        v
    };
    match shape {
        Some(s) => push(s, &mut out),
        None if own_chains.len() >= 2 => push("connect".into(), &mut out),
        None => {}
    }
    if own_chains.len() >= 2 && !out.iter().any(|s| s == "connect" || s.contains("bamboo") || s.contains("tiger")) {
        push("connects".into(), &mut out);
    }
    if let Some(c) = context(before, sign, p, prev, w, h) {
        push(c.into(), &mut out);
    }
    out
}

fn context(d: &[Vec<i32>], sign: i32, p: (i32, i32), prev: &Previous, w: i32, h: i32) -> Option<&'static str> {
    let ln = line(p, w, h);
    let edge = to_edge(p, w, h);
    let centre = (-edge.0, -edge.1);
    let along = [(edge.1, edge.0), (-edge.1, -edge.0)];
    let is = |q: (i32, i32), s: i32| at(d, q) == Some(s);
    let own_next = DIRS.iter().any(|&dir| is(add(p, dir), sign));
    if let Some(q) = prev.at {
        for dir in DIRS {
            if add(q, dir) == p && is((q.0 - dir.0, q.1 - dir.1), -sign) && is(q, -sign) {
                return Some("block");
            }
        }
    }
    for dir in DIRS {
        if is((p.0 - dir.0, p.1 - dir.1), sign) && is(add(p, dir), -sign) {
            return Some("push");
        }
    }
    for a in along {
        if is((p.0 - a.0, p.1 - a.1), sign) {
            if ln <= 2 && is(add(p, centre), -sign) {
                return Some("crawl");
            }
            if (3..=5).contains(&ln) && is(add(p, edge), -sign) {
                return Some("press");
            }
        }
    }
    if ln <= 2 && is(add(p, centre), sign) && !is(add(p, edge), -sign) {
        return Some("descend (sagari)");
    }
    for dir in DIRS {
        let s = add(p, dir);
        if is(s, -sign) && is(add(s, dir), sign) {
            return Some("clamp");
        }
    }
    if !own_next {
        for dir in DIRS {
            let e = add(p, dir);
            if !is(e, 0) {
                continue;
            }
            let perp = [(dir.1, dir.0), (-dir.1, -dir.0)];
            let (a, b) = (add(e, perp[0]), add(e, perp[1]));
            if is(a, -sign) && is(b, -sign) && !chain(d, a).0.contains(&b) {
                return Some("peep (nozoki)");
            }
            let beyond = add(e, dir);
            if is(beyond, -sign) && (is(a, -sign) || is(b, -sign)) && DIRS.iter().any(|&q| is(add(p, q), -sign)) {
                return Some("peep (nozoki)");
            }
        }
    }
    let near = |s: i32, r: i32| -> Vec<(i32, i32)> {
        let mut v = vec![];
        for y in (p.1 - r).max(0)..=(p.1 + r).min(h - 1) {
            for x in (p.0 - r).max(0)..=(p.0 + r).min(w - 1) {
                if (x, y) != p && is((x, y), s) {
                    v.push((x, y));
                }
            }
        }
        v
    };
    if (3..=4).contains(&ln) && !own_next && w >= 9 {
        let corner_ok = |q: (i32, i32)| (3..=4).contains(&line(q, w, h)) && to_edge(q, w, h) == edge;
        for a in along {
            for k in 2..=5 {
                let o = (p.0 + a.0 * k, p.1 + a.1 * k);
                let o_near = [o, add(o, centre), add(o, edge)].into_iter().find(|&q| is(q, -sign) && corner_ok(q));
                let Some(o) = o_near else { continue };
                let beyond = (1..=5).map(|j| (o.0 + a.0 * j, o.1 + a.1 * j)).flat_map(|q| [q, add(q, centre), add(q, edge)]).any(|q| is(q, sign));
                if beyond {
                    return Some("pincer (hasami)");
                }
                break;
            }
        }
        let own = near(sign, 4);
        if ln == 3 && own.is_empty() {
            let side_ok = along.iter().all(|a| (1..=6).any(|k| [0, 1, 2].iter().any(|&up| is((p.0 + a.0 * k + centre.0 * up, p.1 + a.1 * k + centre.1 * up), -sign))));
            if side_ok {
                return Some("invasion");
            }
        }
        let corner = p.0.min(w - 1 - p.0) <= 6 && p.1.min(h - 1 - p.1) <= 6;
        let opp = near(-sign, 3);
        if corner && own.is_empty() && opp.len() == 1 && line(opp[0], w, h) <= 5 {
            return Some("approach (kakari)");
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(rows: &[&str]) -> Data {
        rows.iter().map(|r| r.chars().map(|c| match c { 'X' => 1, 'O' => -1, _ => 0 }).collect()).collect()
    }

    fn n(rows: &[&str], sign: i32, p: (i32, i32)) -> Vec<String> {
        names(&board(rows), sign, Some(p), &Previous::default())
    }

    #[test]
    fn basic_names() {
        let e = ".........";
        let r = [e, e, e, "....O....", "...OX....", e, e, e, e];
        assert_eq!(n(&r, -1, (5, 4))[0], "atari", "{:?}", n(&r, -1, (5, 4)));
        let r = [e, e, e, "...X.....", "..XOX....", ".........", e, e, e];
        assert_eq!(n(&r, 1, (3, 5))[0], "capture of one stone");
        let r = [e, e, e, "...OX....", "..OX.X...", "...OX....", e, e, e];
        assert_eq!(n(&r, -1, (4, 4))[0], "takes the ko");
        assert_eq!(names(&board(&[e; 9]), 1, None, &Previous::default()), vec!["pass"]);
    }

    #[test]
    fn snapback_after_a_throw_in() {
        let e = ".........";
        let r = [e, e, "....XX...", "...XOOX..", ".....X...", e, e, e, e];
        let prev = Previous { at: Some((3, 4)), captured: vec![(4, 4)] };
        let v = names(&board(&r), 1, Some((4, 4)), &prev);
        assert_eq!(v[0], "snapback", "{v:?}");
        assert_eq!(names(&board(&r), 1, Some((4, 4)), &Previous::default())[0], "capture of 2 stones");
    }

    #[test]
    fn edge_names() {
        let e = ".........";
        let r = [e, e, e, e, e, e, "...OO....", "...X.....", e];
        assert!(n(&r, 1, (4, 7)).iter().any(|s| s == "crawl"), "{:?}", n(&r, 1, (4, 7)));
        let r = [e, e, e, e, e, e, e, "...X.....", e];
        assert!(n(&r, 1, (3, 8)).iter().any(|s| s.starts_with("descend")), "{:?}", n(&r, 1, (3, 8)));
        let v = n(&[e, e, e, e, ".X.O.....", e, e, e, e], 1, (2, 4));
        assert!(v.iter().any(|s| s == "push"), "{v:?}");
        let r = [e, e, e, e, "....O....", "....O....", e, e, e];
        let v = names(&board(&r), 1, Some((4, 6)), &Previous { at: Some((4, 5)), captured: vec![] });
        assert!(v.iter().any(|s| s == "block"), "{v:?}");
        let r = [e, e, e, "....O....", e, "....O....", e, e, e];
        assert!(n(&r, 1, (5, 4)).iter().any(|s| s.starts_with("peep")), "{:?}", n(&r, 1, (5, 4)));
    }

    #[test]
    fn shape_names_are_plain() {
        assert_eq!(plain_shape("Small Knight").unwrap(), "knight's move (keima)");
        assert_eq!(plain_shape("Tiger’s Mouth").unwrap(), "tiger's mouth (hanging connection)");
        assert_eq!(plain_shape("Shūsaku Opening").unwrap(), "1-3-5 opening");
        assert_eq!(plain_shape("Dog’s Head").unwrap(), "dog's head");
        assert_eq!(plain_shape("Low Chinese Opening").unwrap(), "low Chinese opening");
        assert!(plain_shape("Atari").is_none());
    }
}
