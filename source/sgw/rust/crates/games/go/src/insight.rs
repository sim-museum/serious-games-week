// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::concepts::{self, has as in_concepts};
use crate::pyset::{PySet, Pt};
use indexmap::IndexMap;
use std::collections::{BTreeSet, HashMap, HashSet};

pub const MAX_IDEAS: usize = 16;
pub const RECENT: usize = 3;
const COLS: &str = "ABCDEFGHJKLMNOPQRSTUVWXYZ";
const DEAD: f64 = -0.45;
const WEAK: f64 = 0.4;
const TERRITORY: f64 = 0.6;
const MOYO: f64 = 0.25;
const EARLY: f64 = 0.08;

pub type Stones = IndexMap<Pt, char>;
pub type Points = IndexMap<Pt, String>;

#[derive(Debug, Clone, PartialEq)]
pub struct Idea {
    pub title: String,
    pub text: String,
    pub concepts: Vec<String>,
    pub points: Points,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Played {
    pub number: i64,
    pub player: char,
    pub coords: Option<Pt>,
    pub shape: Option<String>,
    pub lost: Option<f64>,
    pub best: Option<Pt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Insight {
    pub summary: Vec<String>,
    pub ideas: Vec<Idea>,
}

fn pts(items: &[(Pt, &str)]) -> Points {
    let mut m = Points::new();
    for (p, v) in items {
        m.insert(*p, v.to_string());
    }
    m
}

fn idea(title: String, text: String, concepts: Vec<&str>, points: Points) -> Idea {
    Idea { title, text, concepts: concepts.into_iter().map(|s| s.to_string()).collect(), points }
}

pub fn name(p: Pt) -> String {
    format!("{}{}", COLS.chars().nth(p.0 as usize).expect("column"), p.1 + 1)
}

fn other(c: char) -> char {
    if c == 'B' { 'W' } else { 'B' }
}

fn side_name(c: char) -> &'static str {
    if c == 'B' { "Black" } else { "White" }
}

fn nbrs(p: Pt, w: i32, h: i32) -> Vec<Pt> {
    let (x, y) = p;
    [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)].into_iter().filter(|&(a, b)| 0 <= a && a < w && 0 <= b && b < h).collect()
}

pub fn py_sum(vals: &[f64]) -> f64 {
    if vals.is_empty() {
        return 0.0;
    }
    let mut f = 0.0 + vals[0];
    let mut c = 0.0f64;
    for &x in &vals[1..] {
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

pub struct Chain {
    pub colour: char,
    pub stones: PySet,
    pub libs: PySet,
}

pub fn chains(stones: &Stones, w: i32, h: i32) -> Vec<Chain> {
    let mut seen: HashSet<Pt> = HashSet::new();
    let mut out = vec![];
    for (&p, &c) in stones {
        if seen.contains(&p) {
            continue;
        }
        let mut group = PySet::from_points([p]);
        let mut libs = PySet::new();
        let mut todo = vec![p];
        while let Some(q) = todo.pop() {
            for n in nbrs(q, w, h) {
                match stones.get(&n) {
                    None => libs.add(n),
                    Some(&s) if s == c && !group.contains(n) => {
                        group.add(n);
                        todo.push(n);
                    }
                    _ => {}
                }
            }
        }
        for q in group.iter() {
            seen.insert(q);
        }
        out.push(Chain { colour: c, stones: group, libs });
    }
    out
}

pub struct Group {
    pub colour: char,
    pub stones: PySet,
    pub libs: PySet,
}

pub fn groups(stones: &Stones, chs: &[Chain], _w: i32, _h: i32) -> Vec<Group> {
    let mut owner: HashMap<Pt, usize> = HashMap::new();
    for (i, c) in chs.iter().enumerate() {
        for p in c.stones.iter() {
            owner.insert(p, i);
        }
    }
    let mut parent: Vec<usize> = (0..chs.len()).collect();
    fn find(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    for (&p, &c) in stones {
        let (x, y) = p;
        for (dx, dy) in [(1, 1), (1, -1)] {
            let q = (x + dx, y + dy);
            if stones.get(&q) == Some(&c) && (stones.get(&(x + dx, y)).is_none() || stones.get(&(x, y + dy)).is_none()) {
                if !(stones.get(&(x + dx, y)) == Some(&other(c)) && stones.get(&(x, y + dy)) == Some(&other(c))) {
                    let r = find(&mut parent, owner[&q]);
                    let l = find(&mut parent, owner[&p]);
                    parent[l] = r;
                }
            }
        }
        for (dx, dy) in [(2, 0), (0, 2)] {
            let q = (x + dx, y + dy);
            let mid = (x + dx / 2, y + dy / 2);
            if stones.get(&q) == Some(&c) && !stones.contains_key(&mid) {
                let r = find(&mut parent, owner[&q]);
                let l = find(&mut parent, owner[&p]);
                parent[l] = r;
            }
        }
    }
    let mut merged: IndexMap<usize, Group> = IndexMap::new();
    for (i, ch) in chs.iter().enumerate() {
        let r = find(&mut parent, i);
        let g = merged.entry(r).or_insert_with(|| Group { colour: ch.colour, stones: PySet::new(), libs: PySet::new() });
        g.stones.ior(&ch.stones);
        g.libs.ior(&ch.libs);
    }
    merged.into_values().collect()
}

fn strength(colour: char, st: &PySet, ownership: Option<&Vec<Vec<f64>>>) -> Option<f64> {
    let own = ownership?;
    let sign = if colour == 'B' { 1.0 } else { -1.0 };
    let vals: Vec<f64> = st.iter().map(|(x, y)| sign * own[y as usize][x as usize]).collect();
    Some(py_sum(&vals) / vals.len() as f64)
}

pub fn regions(points: &PySet, w: i32, h: i32) -> Vec<PySet> {
    let mut left = points.copy();
    let mut out = vec![];
    while let Some(p) = left.pop() {
        let mut comp = PySet::from_points([p]);
        let mut todo = vec![p];
        while let Some(q) = todo.pop() {
            for n in nbrs(q, w, h) {
                if left.contains(n) {
                    left.discard(n);
                    comp.add(n);
                    todo.push(n);
                }
            }
        }
        out.push(comp);
    }
    out
}

fn comp_set(xs: std::ops::Range<i32>, ys: std::ops::Range<i32>) -> PySet {
    PySet::from_points(xs.flat_map(|x| ys.clone().map(move |y| (x, y))))
}

fn corner_boxes(w: i32, h: i32) -> Vec<(&'static str, PySet)> {
    let m = w.min(h);
    let k = if m >= 17 { 6 } else if m >= 13 { 5 } else { 0 };
    if k == 0 {
        return vec![];
    }
    vec![
        ("lower left", comp_set(0..k, 0..k)),
        ("lower right", comp_set(w - k..w, 0..k)),
        ("upper left", comp_set(0..k, h - k..h)),
        ("upper right", comp_set(w - k..w, h - k..h)),
    ]
}

fn side_boxes(w: i32, h: i32) -> Vec<(&'static str, PySet)> {
    if w.min(h) < 17 {
        return vec![];
    }
    let k = 6;
    vec![
        ("bottom side", comp_set(k..w - k, 0..4)),
        ("top side", comp_set(k..w - k, h - 4..h)),
        ("left side", comp_set(0..4, k..h - k)),
        ("right side", comp_set(w - 4..w, k..h - k)),
    ]
}

fn where_(p: &[Pt], w: i32, h: i32) -> String {
    let n = p.len() as f64;
    let cx = p.iter().map(|q| q.0 as i64).sum::<i64>() as f64 / n;
    let cy = p.iter().map(|q| q.1 as i64).sum::<i64>() as f64 / n;
    let (wf, hf) = (w as f64, h as f64);
    let third_x = if cx < wf / 3.0 { "left" } else if cx >= 2.0 * wf / 3.0 { "right" } else { "" };
    let third_y = if cy < hf / 3.0 { "lower" } else if cy >= 2.0 * hf / 3.0 { "upper" } else { "" };
    if !third_x.is_empty() && !third_y.is_empty() {
        return format!("{third_y} {third_x}");
    }
    if !third_x.is_empty() {
        return format!("{third_x} side");
    }
    if !third_y.is_empty() {
        return if third_y == "lower" { "bottom".into() } else { "top".into() };
    }
    "centre".into()
}

fn ko_point(stones: &Stones, last: Option<Pt>, captured: &[Pt], w: i32, h: i32) -> Option<Pt> {
    let last = last?;
    if captured.len() != 1 || !stones.contains_key(&last) {
        return None;
    }
    let c = stones[&last];
    if nbrs(last, w, h).iter().any(|n| stones.get(n) == Some(&c)) {
        return None;
    }
    let libs: Vec<Pt> = nbrs(last, w, h).into_iter().filter(|n| !stones.contains_key(n)).collect();
    if libs == [captured[0]] { Some(captured[0]) } else { None }
}

fn point_key(q: Pt) -> Option<&'static str> {
    let (a, b) = if q.0 <= q.1 { (q.0, q.1) } else { (q.1, q.0) };
    Some(match (a, b) {
        (2, 2) => "3-3 Point",
        (2, 3) => "3-4 Point",
        (3, 3) => "4-4 Point",
        (2, 4) => "3-5 Point",
        (3, 4) => "4-5 Point",
        (4, 4) => "5-5 Point",
        (2, 5) => "6-3 Point",
        (3, 5) => "6-4 Point",
        _ => return None,
    })
}

fn point_name(q: Pt) -> String {
    let (a, b) = if q.0 <= q.1 { (q.0, q.1) } else { (q.1, q.0) };
    match point_key(q) {
        Some(k) => format!("{} point", &k[..k.len() - 6]),
        None => format!("{}-{} point", a + 1, b + 1),
    }
}

fn sorted2(q: Pt) -> [i32; 2] {
    if q.0 <= q.1 { [q.0, q.1] } else { [q.1, q.0] }
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
        None => String::new(),
    }
}

#[derive(Clone, Copy)]
struct Frame {
    lab: &'static str,
    vside: &'static str,
    hside: &'static str,
    fx: bool,
    fy: bool,
}

impl Frame {
    fn conv(&self, p: Pt, w: i32, h: i32) -> Pt {
        (if self.fx { w - 1 - p.0 } else { p.0 }, if self.fy { h - 1 - p.1 } else { p.1 })
    }
}

fn corner_frames(w: i32, h: i32) -> Vec<Frame> {
    if w.min(h) < 13 {
        return vec![];
    }
    vec![
        Frame { lab: "lower left", vside: "left side", hside: "bottom", fx: false, fy: false },
        Frame { lab: "lower right", vside: "right side", hside: "bottom", fx: true, fy: false },
        Frame { lab: "upper left", vside: "left side", hside: "top", fx: false, fy: true },
        Frame { lab: "upper right", vside: "right side", hside: "top", fx: true, fy: true },
    ]
}

fn dist(p: Pt, q: Pt) -> i32 {
    (p.0 - q.0).abs().max((p.1 - q.1).abs())
}

fn played_text(mv: &Played) -> String {
    format!(
        "{} {}{}",
        if mv.player == 'B' { "B" } else { "W" },
        mv.coords.map(name).unwrap_or_else(|| "pass".into()),
        match &mv.shape {
            Some(s) if !s.is_empty() && s != "Pass" => format!(" {s}"),
            _ => String::new(),
        }
    )
}

fn corner_sequences<'a>(history: &'a [Played], frames: &[Frame], w: i32, h: i32) -> IndexMap<&'static str, Vec<&'a Played>> {
    let mut seqs: IndexMap<&'static str, Vec<&Played>> = frames.iter().map(|f| (f.lab, vec![])).collect();
    for mv in history {
        let Some(c) = mv.coords else { continue };
        let mut home: Vec<&'static str> = frames.iter().filter(|f| {
            let l = f.conv(c, w, h);
            l.0.max(l.1) <= 5
        }).map(|f| f.lab).collect();
        if home.is_empty() {
            let mut near: Vec<(i32, &'static str)> = vec![];
            for f in frames {
                let l = f.conv(c, w, h);
                if !seqs[f.lab].is_empty() && l.0.max(l.1) <= 9 {
                    near.push((seqs[f.lab].iter().map(|m| dist(c, m.coords.unwrap())).min().unwrap(), f.lab));
                }
            }
            if let Some(best) = near.iter().min() {
                if best.0 <= 4 {
                    home = vec![best.1];
                }
            }
        }
        if let Some(h0) = home.first() {
            seqs.get_mut(h0).unwrap().push(mv);
        }
    }
    seqs
}

type Note = (i32, i32, Idea);

#[allow(clippy::too_many_arguments)]
fn corner_ideas(stones: &Stones, w: i32, h: i32, me: char, them: char, to_play: char, last: Option<Pt>, history: &[Played]) -> Vec<Idea> {
    let mut notes: Vec<Note> = vec![];
    let mut open_corners: Vec<&str> = vec![];
    let mut open_pts = Points::new();
    let frames = corner_frames(w, h);
    for fr in &frames {
        let loc = |p: Pt| fr.conv(p, w, h);
        let glob = |p: Pt| fr.conv(p, w, h);
        let lab = fr.lab;
        let (vside, hside) = (fr.vside, fr.hside);
        let mut here: Vec<(Pt, Pt, char)> = stones.iter().filter(|(p, _)| { let l = loc(**p); l.0.max(l.1) <= 5 }).map(|(p, c)| (loc(*p), *p, *c)).collect();
        let first = if last.is_some() && here.iter().any(|(_, p, _)| Some(*p) == last) { 0 } else { 1 };
        if here.is_empty() {
            open_corners.push(lab);
            for q in [(2, 3), (3, 2), (3, 3)] {
                open_pts.insert(glob(q), "area".into());
            }
            continue;
        }
        let side_of = |q: Pt| if q.0 < q.1 { vside } else { hside };
        let on_side = |side: &str, colour: char| -> Vec<Pt> {
            let mut out = vec![];
            for (&p, &c) in stones {
                let (a, b) = loc(p);
                if c == colour && ((side == vside && a <= 4 && 6 <= b && b <= h - 7) || (side == hside && b <= 4 && 6 <= a && a <= w - 7)) {
                    out.push(p);
                }
            }
            out
        };
        if here.len() == 1 {
            let (q, p, c) = here[0];
            let key = point_key(q);
            let pt = point_name(q);
            let swap = q.0 > q.1;
            let g = |rel: &[Pt]| -> Vec<Pt> { rel.iter().map(|r| glob(if swap { (r.1, r.0) } else { *r })).collect() };
            if c == them {
                let (text, points, concepts): (String, Points, Vec<&str>);
                let sq = sorted2(q);
                if sq == [3, 3] {
                    let low = g(&[(2, 5), (5, 2)]);
                    let high = g(&[(3, 5), (5, 3)]);
                    let inv = g(&[(2, 2)])[0];
                    text = format!(
                        "Their 4-4 point at {} is unapproached. Approach low at {} or {}, or high at {} or {}; the 3-3 invasion at {} takes the corner at once and is standard early in modern play. Approach from the side where the approach stone has room to extend.",
                        name(p), name(low[0]), name(low[1]), name(high[0]), name(high[1]), name(inv)
                    );
                    let mut m = pts(&[(p, "opp"), (inv, "vital")]);
                    for x in low.iter().chain(high.iter()) {
                        m.insert(*x, "vital".into());
                    }
                    points = m;
                    concepts = vec!["Low Approach", "High Approach", "3-3 Point Invasion"];
                } else if sq == [2, 3] {
                    let v = g(&[(4, 2), (4, 3), (5, 2)]);
                    let (knight, high, large) = (v[0], v[1], v[2]);
                    text = format!(
                        "Their 3-4 point at {} has no enclosure yet. The approaches at {} (low), {} (high) or {} (the large knight's move) also take away those enclosure points.",
                        name(p), name(knight), name(high), name(large)
                    );
                    points = pts(&[(p, "opp"), (knight, "vital"), (high, "vital"), (large, "vital")]);
                    concepts = vec!["Low Approach", "High Approach", "Low Enclosure"];
                } else if sq == [2, 2] {
                    let sh = g(&[(3, 3)])[0];
                    text = format!(
                        "Their 3-3 point at {} is settled but low: a shoulder hit at {} or a cap from above keeps it low. It is rarely urgent.",
                        name(p), name(sh)
                    );
                    points = pts(&[(p, "opp"), (sh, "vital")]);
                    concepts = vec!["Shoulder Hit"];
                } else {
                    text = format!(
                        "Their {} at {} leaves the corner underneath open: the usual approach takes it, near the 3-4 or 3-3 point.",
                        pt, name(p)
                    );
                    points = pts(&[(p, "opp")]);
                    concepts = vec![];
                }
                let mut cs: Vec<&str> = key.into_iter().collect();
                cs.extend(concepts);
                notes.push((first, 1, idea(format!("{}: their lone {}", capitalize(lab), pt), text, cs, points)));
            } else {
                let sq = sorted2(q);
                if sq == [2, 3] {
                    let v = g(&[(4, 2), (4, 3), (5, 2)]);
                    let (knight, high, large) = (v[0], v[1], v[2]);
                    let text = format!(
                        "Your 3-4 point at {} has no enclosure yet: {} (the knight's move), {} (one-point) or {} (large knight) secures the corner, and they will approach on those same points if you wait.",
                        name(p), name(knight), name(high), name(large)
                    );
                    let mut cs = vec!["Low Enclosure", "High Enclosure"];
                    cs.extend(key);
                    notes.push((first, 2, idea(format!("{}: your 3-4 point", capitalize(lab)), text, cs, pts(&[(p, "own"), (knight, "vital"), (high, "vital"), (large, "vital")]))));
                } else if sq == [3, 3] {
                    let v = g(&[(2, 5), (5, 2)]);
                    let (k1, k2) = (v[0], v[1]);
                    let text = format!(
                        "Your 4-4 point at {} is unapproached. An enclosure at {} or {} is slow by modern standards unless it also works with the side; approaching their corners or taking an open corner usually comes first.",
                        name(p), name(k1), name(k2)
                    );
                    let mut cs = vec!["Low Enclosure"];
                    cs.extend(key);
                    notes.push((first, 3, idea(format!("{}: your 4-4 point", capitalize(lab)), text, cs, pts(&[(p, "own"), (k1, "vital"), (k2, "vital")]))));
                }
            }
            continue;
        }
        if here.len() == 2 && here[0].2 != here[1].2 {
            here.sort_by_key(|t| (t.0.0 + t.0.1, t.0.0.min(t.0.1)));
            let (mut cq, mut cp, mut cc) = here[0];
            let (mut aq, mut ap, mut ac) = here[1];
            if sorted2(aq) == [3, 3] && sorted2(cq) == [2, 2] {
                std::mem::swap(&mut cq, &mut aq);
                std::mem::swap(&mut cp, &mut ap);
                std::mem::swap(&mut cc, &mut ac);
            }
            let _ = ac;
            let invasion = sorted2(cq) == [3, 3] && sorted2(aq) == [2, 2];
            let contact = (cq.0 - aq.0).abs() + (cq.1 - aq.1).abs() == 1;
            let amin = aq.0.min(aq.1);
            let kind = if invasion {
                "3-3 invasion"
            } else if contact {
                "attachment"
            } else if amin == 2 {
                "low approach"
            } else if amin == 3 {
                "high approach"
            } else {
                "approach"
            };
            let akey = match kind {
                "3-3 invasion" => Some("3-3 Point Invasion"),
                "attachment" => Some("Attachment"),
                "low approach" => Some("Low Approach"),
                "high approach" => Some("High Approach"),
                _ => None,
            };
            let cpt = point_name(cq);
            let side = side_of(aq);
            if cc == me && invasion {
                let text = format!(
                    "They have invaded under your 4-4 point at {}. Choose which side to block from by where you want the outside wall: toward the side where it works with your other stones, away from their strength.",
                    name(ap)
                );
                notes.push((first, 0, idea(format!("{}: 3-3 invasion", capitalize(lab)), text, vec!["3-3 Point Invasion", "thickness"], pts(&[(cp, "own"), (ap, "opp")]))));
            } else if cc == me {
                let mine = on_side(side, me);
                let theirs = on_side(side, them);
                let where_s = if !mine.is_empty() {
                    format!(" Your stone at {} on the {} already squeezes it, so attacking it pays.", name(mine[0]), side)
                } else if !theirs.is_empty() {
                    format!(" Their stone at {} on the {} supports it, so a pincer there is harder; answering in the corner is calmer.", name(theirs[0]), side)
                } else {
                    String::new()
                };
                let tenuki = if sorted2(cq) == [3, 3] { " A 4-4 stone can usually afford to play elsewhere once." } else { " A 3-4 stone loses more if they play here again." };
                let text = format!(
                    "{} {} at {} against your {} at {}. Answer in the corner, pincer it along the {}, or play elsewhere.{}{}",
                    if Some(ap) == last { "They have just played a" } else { "There is still a" },
                    kind, name(ap), cpt, name(cp), side, where_s, tenuki
                );
                let cs: Vec<&str> = [akey, Some("attack"), Some("tenuki")].into_iter().flatten().collect();
                notes.push((first, 0, idea(format!("{}: their {}", capitalize(lab), kind), text, cs, pts(&[(cp, "own"), (ap, "opp")]))));
            } else if to_play == me && Some(ap) != last && !invasion && !contact {
                let la = loc(ap);
                let double = glob((la.1, la.0));
                let mut more = String::new();
                if sorted2(cq) == [3, 3] {
                    let inv = glob((2, 2));
                    more = format!(" or the 3-3 invasion at {}", name(inv));
                }
                let text = format!(
                    "They left your {} at {} unanswered. A second move here, the double approach at {}{}, makes their {} at {} hard to settle; weigh it against the biggest point elsewhere.",
                    kind, name(ap), name(double), more, cpt, name(cp)
                );
                let mut points = pts(&[(cp, "opp"), (ap, "own")]);
                if !stones.contains_key(&double) {
                    points.insert(double, "vital".into());
                }
                let cs: Vec<&str> = [akey, Some("attack")].into_iter().flatten().collect();
                notes.push((first, 1, idea(format!("{}: your approach is unanswered", capitalize(lab)), text, cs, points)));
            }
        }
    }
    let seqs = corner_sequences(history, &frames, w, h);
    for fr in &frames {
        let lab = fr.lab;
        let seq = &seqs[lab];
        if seq.len() < 2 {
            continue;
        }
        let tail_start = seq.len().saturating_sub(6);
        let record = format!("Played here: {}.", seq[tail_start..].iter().map(|m| played_text(m)).collect::<Vec<_>>().join(", "));
        let prefix = format!("{}:", capitalize(lab));
        let mut any_mine = false;
        for n in notes.iter_mut() {
            if n.2.title.starts_with(&prefix) {
                n.2.text = format!("{} {}", record, n.2.text);
                any_mine = true;
            }
        }
        if any_mine {
            continue;
        }
        let lastm = seq[seq.len() - 1];
        let since: Vec<&Played> = history.iter().filter(|m| m.number > lastm.number).collect();
        let tail = if lastm.player == them && since.is_empty() {
            " They have just played here.".to_string()
        } else if lastm.player == them {
            format!(" You played elsewhere after their move {} here.", lastm.number)
        } else if since.iter().any(|m| m.player == them) {
            format!(" They played elsewhere after your move {} here: a second move here may now be big.", lastm.number)
        } else {
            String::new()
        };
        let first = if last.is_some() && last == lastm.coords { 0 } else { 1 };
        let mut keys: Vec<String> = vec![];
        let start4 = seq.len().saturating_sub(4);
        for mv in &seq[start4..] {
            if let Some(s) = &mv.shape {
                if in_concepts(s) && !keys.contains(s) {
                    keys.push(s.clone());
                }
            }
        }
        let mut points = Points::new();
        for mv in seq.iter() {
            let c = mv.coords.unwrap();
            if stones.contains_key(&c) {
                points.insert(c, if stones.get(&c) == Some(&me) { "own".into() } else { "opp".into() });
            }
        }
        notes.push((first, 2, Idea { title: format!("{}: the sequence so far", capitalize(lab)), text: record + &tail, concepts: keys, points }));
    }
    notes.sort_by_key(|t| (t.0, t.1));
    let mut ideas: Vec<Idea> = notes.into_iter().map(|n| n.2).collect();
    if !open_corners.is_empty() {
        ideas.push(idea(
            format!("Open corner{}: {}", if open_corners.len() == 1 { "" } else { "s" }, open_corners.join(", ")),
            String::new(),
            vec!["big_points", "4-4 Point", "3-4 Point"],
            open_pts,
        ));
    }
    ideas
}

fn eye_shape(region: &PySet) -> (String, Option<&'static str>) {
    let pts: Vec<Pt> = region.iter().collect();
    let n = pts.len();
    let xs: Vec<i32> = pts.iter().map(|p| p.0).collect();
    let ys: Vec<i32> = pts.iter().map(|p| p.1).collect();
    let bw = xs.iter().max().unwrap() - xs.iter().min().unwrap() + 1;
    let bh = ys.iter().max().unwrap() - ys.iter().min().unwrap() + 1;
    let deg = |p: Pt| [(p.0 + 1, p.1), (p.0 - 1, p.1), (p.0, p.1 + 1), (p.0, p.1 - 1)].iter().filter(|q| region.contains(**q)).count();
    let max_deg = pts.iter().map(|&p| deg(p)).max().unwrap();
    let square = pts.iter().any(|&(x, y)| [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)].iter().all(|q| region.contains(*q)));
    match n {
        1 => return ("one-point eye".into(), Some("one eye")),
        2 => return ("two-point eye space".into(), Some("one eye")),
        3 => return ((if bw.max(bh) == 3 { "straight three" } else { "bent three" }).into(), Some("its vital point decides")),
        4 => {
            if square {
                return ("square four".into(), Some("one eye: dead on its own"));
            }
            if bw.max(bh) == 4 {
                return ("straight four".into(), Some("alive on its own"));
            }
            if max_deg == 3 {
                return ("pyramid four".into(), Some("its vital point decides"));
            }
            let line3 = xs.iter().any(|x| xs.iter().filter(|v| *v == x).count() == 3) || ys.iter().any(|y| ys.iter().filter(|v| *v == y).count() == 3);
            return if line3 {
                ("bent four".into(), Some("alive on its own, except bent four in the corner"))
            } else {
                ("zigzag four".into(), Some("alive on its own"))
            };
        }
        5 => {
            if max_deg == 4 {
                return ("flower five".into(), Some("its vital point decides"));
            }
            if square {
                return ("bulky five".into(), Some("its vital point decides"));
            }
            return ("five-point eye space".into(), None);
        }
        6 if bw * bh == 6 => return ("rectangular six".into(), Some("alive on its own; in the corner it needs outside liberties")),
        _ => {}
    }
    (format!("{n}-point eye space"), None)
}

type EyeShape = (String, Option<&'static str>, PySet);
type Eyes = HashMap<Pt, Vec<EyeShape>>;

fn eye_spaces(stones: &Stones, w: i32, h: i32) -> Eyes {
    let all = comp_set(0..w, 0..h);
    let empty = all.difference(&PySet::from_dict_keys(stones.keys().copied()));
    let mut out: Eyes = HashMap::new();
    for reg in regions(&empty, w, h) {
        if reg.len() > 7 {
            continue;
        }
        let border: PySet = PySet::from_points(reg.iter().flat_map(|p| nbrs(p, w, h)).filter(|n| stones.contains_key(n)));
        let colours: BTreeSet<char> = border.iter().map(|b| stones[&b]).collect();
        if border.is_empty() || colours.len() != 1 {
            continue;
        }
        let (nm, status) = eye_shape(&reg);
        for b in border.iter() {
            out.entry(b).or_default().push((nm.clone(), status, reg.clone()));
        }
    }
    out
}

fn group_eyes(st: &PySet, eyes: &Eyes) -> Vec<EyeShape> {
    let mut seen: HashSet<BTreeSet<Pt>> = HashSet::new();
    let mut out: Vec<EyeShape> = vec![];
    for p in st.iter() {
        if let Some(list) = eyes.get(&p) {
            for (nm, status, reg) in list {
                let key: BTreeSet<Pt> = reg.iter().collect();
                if seen.insert(key) {
                    out.push((nm.clone(), *status, reg.clone()));
                }
            }
        }
    }
    out.sort_by_key(|t| std::cmp::Reverse(t.2.len()));
    out
}

fn eyes_text(found: &[EyeShape]) -> String {
    if found.is_empty() {
        return "No enclosed eye space yet.".into();
    }
    let parts: Vec<String> = found.iter().take(3).map(|(nm, status, _)| match status {
        Some(s) => format!("{nm} ({s})"),
        None => nm.clone(),
    }).collect();
    format!("Eye space: {}.", parts.join(", "))
}

fn race_ideas(chs: &[Chain], ownership: Option<&Vec<Vec<f64>>>, me: char, w: i32, h: i32, strict: bool) -> Vec<Idea> {
    let mut out: Vec<(usize, Idea)> = vec![];
    let mut seen: HashSet<(usize, usize)> = HashSet::new();
    let mut pos: HashMap<Pt, usize> = HashMap::new();
    for (i, c) in chs.iter().enumerate() {
        for p in c.stones.iter() {
            pos.insert(p, i);
        }
    }
    for (i, c) in chs.iter().enumerate() {
        let (nl, ns) = (c.libs.len(), c.stones.len());
        if c.colour != me || !(2..=4).contains(&nl) || ns < 2 {
            continue;
        }
        let neigh: BTreeSet<usize> = c.stones.iter().flat_map(|p| nbrs(p, w, h)).filter_map(|n| pos.get(&n).copied()).filter(|&j| j != i).collect();
        for j in neigh {
            let c2 = &chs[j];
            let (nl2, ns2) = (c2.libs.len(), c2.stones.len());
            if c2.colour == c.colour || !(2..=4).contains(&nl2) || ns2 < 2 || seen.contains(&(i, j)) {
                continue;
            }
            if strict && ownership.is_some() && (strength(c.colour, &c.stones, ownership).unwrap() >= WEAK || strength(c2.colour, &c2.stones, ownership).unwrap() >= WEAK) {
                continue;
            }
            seen.insert((i, j));
            let shared = c.libs.iter().filter(|l| c2.libs.contains(*l)).count();
            let min1 = c.stones.iter().min().unwrap();
            let min2 = c2.stones.iter().min().unwrap();
            let mut points = Points::new();
            for p in c.stones.iter() {
                points.insert(p, "own".into());
            }
            for p in c2.stones.iter() {
                points.insert(p, "opp".into());
            }
            out.push((
                nl.min(nl2),
                Idea {
                    title: format!("Capturing race at {}", name(min2)),
                    text: format!(
                        "Your {} stone{} at {}: {} liberties. Their {} stone{} at {}: {} liberties. Shared: {}.",
                        ns, if ns == 1 { "" } else { "s" }, name(min1), nl, ns2, if ns2 == 1 { "" } else { "s" }, name(min2), nl2, shared
                    ),
                    concepts: vec!["liberties".into()],
                    points,
                },
            ));
        }
    }
    out.sort_by_key(|t| t.0);
    let mut picked = vec![];
    let mut theirs: HashSet<BTreeSet<Pt>> = HashSet::new();
    for (_k, idea) in out {
        let key: BTreeSet<Pt> = idea.points.iter().filter(|(_, v)| *v == "opp").map(|(p, _)| *p).collect();
        if theirs.insert(key) {
            picked.push(idea);
        }
    }
    picked.truncate(2);
    picked
}

fn problem_ideas(grps: &[Group], me: char, eyes: &Eyes) -> Vec<Idea> {
    let mut out = vec![];
    let mut order: Vec<&Group> = grps.iter().collect();
    order.sort_by_key(|g| std::cmp::Reverse(g.stones.len()));
    for g in order {
        if g.stones.len() < 2 {
            continue;
        }
        let found = group_eyes(&g.stones, eyes);
        let mut points = Points::new();
        for p in g.stones.iter() {
            points.insert(p, if g.colour == me { "own".into() } else { "opp".into() });
        }
        for (_nm, _st, reg) in &found {
            for p in reg.iter() {
                points.insert(p, "area".into());
            }
        }
        let tl = g.stones.iter().min_by_key(|p| (-p.1, p.0)).unwrap();
        out.push(Idea {
            title: format!("{} group at {} ({} stones)", if g.colour == me { "Your" } else { "Their" }, name(tl), g.stones.len()),
            text: format!("{} liberties.{}", g.libs.len(), if found.is_empty() { String::new() } else { format!(" {}", eyes_text(&found)) }),
            concepts: if found.is_empty() { vec!["eyes".into()] } else { vec!["eyes".into(), "vital_point".into()] },
            points,
        });
    }
    out.truncate(4);
    out
}

fn relation<'a>(history: &'a [Played], i: usize) -> (Option<&'static str>, Option<&'a Played>) {
    let mv = &history[i];
    let prev = if i > 0 { Some(&history[i - 1]) } else { None };
    let (Some(p), Some(mc)) = (prev, mv.coords) else { return (None, prev) };
    let Some(pc) = p.coords else { return (None, prev) };
    if dist(mc, pc) <= 3 {
        return (Some("answer"), prev);
    }
    let lo = i.saturating_sub(4);
    let near: Vec<&Played> = history[lo..i].iter().filter(|m| m.coords.is_some_and(|c| dist(mc, c) <= 4)).collect();
    if let Some(last) = near.last() {
        return (Some("continue"), Some(*last));
    }
    (Some("tenuki"), prev)
}

fn recent_ideas(history: &[Played], me: char, early: bool, count: usize) -> Vec<Idea> {
    let mut out = vec![];
    let start = history.len().saturating_sub(count);
    for i in start..history.len() {
        let mv = &history[i];
        let prev = if i > 0 { Some(&history[i - 1]) } else { None };
        let who = side_name(mv.player);
        let Some(mc) = mv.coords else {
            out.push(Idea { title: format!("Move {} · {} passes", mv.number, who), text: String::new(), concepts: vec!["Pass".into()], points: Points::new() });
            continue;
        };
        let shape_part = match &mv.shape {
            Some(s) if !s.is_empty() => format!(" · {s}"),
            _ => String::new(),
        };
        let title = format!("Move {} · {} {}{}", mv.number, who, name(mc), shape_part);
        let own = if mv.player == me { "own" } else { "opp" };
        let mut points = Points::new();
        points.insert(mc, own.into());
        let mut bits: Vec<String> = vec![];
        let mut tenuki = false;
        let (rel, rf) = relation(history, i);
        if prev.is_some_and(|p| p.coords.is_none()) {
            bits.push("After a pass.".into());
        } else if let Some(rel) = rel {
            let r = rf.unwrap();
            let what = format!(
                "move {} at {}{}",
                r.number,
                name(r.coords.unwrap()),
                match &r.shape {
                    Some(s) if !s.is_empty() => format!(" ({s})"),
                    _ => String::new(),
                }
            );
            let rc = r.coords.unwrap();
            let v = if (r.player == mv.player) == (own == "own") { "own" } else { "opp" };
            points.entry(rc).or_insert_with(|| v.into());
            match rel {
                "answer" => bits.push(format!("Answers {what}.")),
                "continue" => bits.push(if r.player == mv.player { format!("Continues from {what}.") } else { format!("Plays near {what}.") }),
                _ => {
                    tenuki = true;
                    bits.push(format!("Plays elsewhere instead of answering {what}."));
                }
            }
        }
        if let (Some(lost), Some(best)) = (mv.lost, mv.best) {
            if best != mc {
                let pc = prev.and_then(|p| p.coords);
                let local_best = pc.is_some_and(|c| dist(best, c) <= 3);
                let far_best = pc.is_some_and(|c| dist(best, c) >= 5);
                if lost >= 1.5 {
                    let where_s = if tenuki && local_best {
                        format!("answered locally at {}", name(best))
                    } else if rel == Some("answer") && far_best {
                        format!("played elsewhere, at {}", name(best))
                    } else {
                        format!("preferred {}", name(best))
                    };
                    let cost = if early { String::new() } else { format!(" (about {:.1} points)", lost) };
                    bits.push(format!("KataGo {where_s}{cost}."));
                    points.insert(best, "vital".into());
                } else if lost < 0.5 && mv.player == me {
                    bits.push("As good as KataGo's choice.".into());
                }
            } else if lost < 0.5 && mv.player == me {
                bits.push("KataGo's choice.".into());
            }
        } else if mv.lost.is_some_and(|l| l < 0.5) && mv.player == me {
            bits.push("KataGo's choice.".into());
        }
        let mut cs: Vec<String> = vec![];
        if let Some(s) = &mv.shape {
            if !s.is_empty() && in_concepts(s) {
                cs.push(s.clone());
            }
        }
        if tenuki && in_concepts("tenuki") {
            cs.push("tenuki".into());
        }
        out.push(Idea { title, text: bits.join(" "), concepts: cs, points });
    }
    out
}

fn habit_ideas(history: &[Played], me: char) -> Vec<Idea> {
    let mine: Vec<(usize, &Played)> = history.iter().enumerate().filter(|(_, mv)| mv.player == me && mv.coords.is_some() && mv.lost.is_some()).collect();
    if mine.len() < 8 {
        return vec![];
    }
    let good = mine.iter().filter(|(_, m)| m.lost.unwrap() < 1.0).count();
    let given = py_sum(&mine.iter().filter(|(_, m)| m.lost.unwrap() >= 1.0).map(|(_, m)| 0.0f64.max(m.lost.unwrap())).collect::<Vec<_>>());
    let mut follow: Vec<&Played> = vec![];
    let mut missed: Vec<&Played> = vec![];
    for &(i, m) in &mine {
        let (rel, prev) = relation(history, i);
        let Some(rel) = rel else { continue };
        let prev = prev.unwrap();
        if prev.player == me || m.best.is_none() {
            continue;
        }
        let db = dist(m.best.unwrap(), prev.coords.unwrap());
        let lost = m.lost.unwrap();
        if lost >= 1.0 && rel == "answer" && db >= 5 {
            follow.push(m);
        } else if lost >= 1.5 && rel == "tenuki" && db <= 3 {
            missed.push(m);
        }
    }
    let mut text = format!(
        "{} of your {} analysed moves were within a point of KataGo's choice; the other {} gave away about {:.0} points.",
        good, mine.len(), mine.len() - good, given
    );
    let mut concepts: Vec<&str> = vec![];
    let last4 = |v: &[&Played]| -> Vec<String> { v[v.len().saturating_sub(4)..].iter().map(|m| m.number.to_string()).collect() };
    if follow.len() >= 2 {
        text += &format!(" At moves {} you answered their move on the spot while KataGo played elsewhere.", last4(&follow).join(", "));
        concepts.extend(["tenuki", "sente_gote"]);
    }
    if missed.len() >= 2 {
        text += &format!(" At moves {} you played elsewhere while KataGo answered locally.", last4(&missed).join(", "));
        concepts.extend(["sente_gote", "weak_group"]);
    }
    let bad: Vec<&Played> = mine.iter().filter(|(_, m)| m.shape.as_deref() == Some("Empty Triangle")).map(|(_, m)| *m).collect();
    if bad.len() >= 2 {
        text += &format!(" Empty triangles at moves {}.", last4(&bad).join(", "));
        concepts.push("Empty Triangle");
    }
    let mut points = Points::new();
    for v in [&follow, &missed, &bad] {
        for m in &v[v.len().saturating_sub(4)..] {
            points.insert(m.coords.unwrap(), "own".into());
        }
    }
    let mut uniq: Vec<String> = vec![];
    for k in concepts {
        if !uniq.contains(&k.to_string()) && in_concepts(k) {
            uniq.push(k.to_string());
        }
    }
    let mut out = vec![Idea { title: "Your play this game".into(), text, concepts: uniq, points }];
    let mut costly: Vec<&Played> = mine.iter().filter(|(_, m)| m.lost.unwrap() >= 2.5).map(|(_, m)| *m).collect();
    costly.sort_by(|a, b| (-a.lost.unwrap()).partial_cmp(&(-b.lost.unwrap())).unwrap());
    for m in costly.into_iter().take(2) {
        let mc = m.coords.unwrap();
        let mut points = Points::new();
        points.insert(mc, "own".into());
        if let Some(b) = m.best {
            points.insert(b, "vital".into());
        }
        out.push(Idea {
            title: format!(
                "Move {} ({}{}) cost {:.1} points",
                m.number,
                name(mc),
                match &m.shape {
                    Some(s) if !s.is_empty() => format!(", {s}"),
                    _ => String::new(),
                },
                m.lost.unwrap()
            ),
            text: match m.best {
                Some(b) => format!("KataGo preferred {}.", name(b)),
                None => String::new(),
            },
            concepts: match &m.shape {
                Some(s) if in_concepts(s) => vec![s.clone()],
                _ => vec![],
            },
            points,
        });
    }
    out
}

pub struct AnalyseArgs<'a> {
    pub stones: &'a Stones,
    pub size: (i32, i32),
    pub to_play: char,
    pub ownership: Option<&'a Vec<Vec<f64>>>,
    pub score: Option<f64>,
    pub last: Option<Pt>,
    pub last_player: Option<char>,
    pub last_shape: Option<&'a str>,
    pub captured: &'a [Pt],
    pub move_number: i64,
    pub perspective: Option<char>,
    pub history: &'a [Played],
    pub problem: bool,
}

struct Ctx {
    ideas: Vec<Idea>,
}

impl Ctx {
    fn add(&mut self, title: String, text: String, concepts: &[&str], points: Points) {
        self.ideas.push(Idea { title, text, concepts: concepts.iter().filter(|c| in_concepts(c)).map(|c| c.to_string()).collect(), points });
    }
}

fn empty_boxes<'a>(boxes: Vec<(&'static str, PySet)>, stones: &Stones) -> Vec<(&'static str, PySet)> {
    boxes.into_iter().filter(|(_, b)| !b.iter().any(|p| stones.contains_key(&p))).collect()
}

fn box_points(boxes: &[(&'static str, PySet)], w: i32, h: i32) -> Points {
    let mut pts = Points::new();
    for (_lab, b) in boxes {
        for p in b.iter() {
            if (p.0.min(p.1).min(w - 1 - p.0).min(h - 1 - p.1)) == 2 || (p.0.min(p.1).min(w - 1 - p.0).min(h - 1 - p.1)) == 3 {
                pts.insert(p, "area".into());
            }
        }
    }
    pts
}

pub fn analyse(a: &AnalyseArgs) -> Insight {
    let (w, h) = a.size;
    let to_play = a.to_play;
    let me = a.perspective.unwrap_or(to_play);
    let them = other(me);
    let stones = a.stones;
    let ownership = a.ownership;
    let chs = chains(stones, w, h);
    let grps = groups(stones, &chs, w, h);
    let area = w * h;
    let filled = stones.len() as f64 / area as f64;
    let early = filled < EARLY && !a.problem;
    let history = a.history;
    let eyes: Eyes = if !early { eye_spaces(stones, w, h) } else { HashMap::new() };
    let mut cx = Ctx { ideas: vec![] };
    let mut summary: Vec<String> = vec![];

    let mut terr = [0usize; 2];
    let mut terr_pts = [PySet::new(), PySet::new()];
    let mut moyo_pts = [PySet::new(), PySet::new()];
    let mut open_pts = PySet::new();
    let ci = |c: char| if c == 'B' { 0 } else { 1 };
    if let Some(own) = ownership {
        for y in 0..h {
            for x in 0..w {
                let o = own[y as usize][x as usize];
                let col = if o > 0.0 { 'B' } else { 'W' };
                let st = stones.get(&(x, y));
                if o.abs() >= TERRITORY && st != Some(&col) {
                    terr[ci(col)] += 1;
                    terr_pts[ci(col)].add((x, y));
                } else if st.is_none() {
                    if o.abs() >= MOYO {
                        moyo_pts[ci(col)].add((x, y));
                    } else {
                        open_pts.add((x, y));
                    }
                }
            }
        }
    }
    let empty_corners = empty_boxes(corner_boxes(w, h), stones);
    let empty_sides = empty_boxes(side_boxes(w, h), stones);
    let phase = if a.problem {
        "go problem"
    } else if filled < 0.1 || (!empty_corners.is_empty() && filled < 0.2) {
        "opening"
    } else if (ownership.is_some() && (open_pts.len() as f64) < 0.06 * area as f64 && filled > 0.3) || filled > 0.55 {
        "endgame"
    } else {
        "middle game"
    };
    if a.problem {
        summary.push(format!("Go problem · move {} · {} to play", history.len(), side_name(to_play)));
    } else {
        summary.push(format!("Move {} · {} · {} to play", a.move_number, phase, side_name(to_play)));
    }
    summary.push(format!("Advice for {}.", side_name(me)));
    let mut lead: Option<f64> = None;
    if let (Some(score), false, false) = (a.score, early, a.problem) {
        let l = if me == 'B' { score } else { -score };
        lead = Some(l);
        if l.abs() < 1.0 {
            summary.push("The game is about even (KataGo).".into());
        } else {
            summary.push(format!("{} leads by {:.1} points (KataGo).", side_name(if score > 0.0 { 'B' } else { 'W' }), score.abs()));
        }
    }
    if ownership.is_some() && !early && !a.problem {
        summary.push(format!(
            "Secure territory: Black about {}, White about {}. Frameworks still open: Black {}, White {} points.",
            terr[0], terr[1], moyo_pts[0].len(), moyo_pts[1].len()
        ));
    } else if ownership.is_none() && !early && !a.problem {
        summary.push("(Run the analysis for group strength, territory and the score.)".into());
    }

    let ko = ko_point(stones, a.last, a.captured, w, h);
    if let Some(ko) = ko {
        let last = a.last.unwrap();
        if a.last_player == Some(them) {
            cx.add(
                format!("Ko at {}: {} may not retake yet", name(ko), if to_play == me { "you" } else { "they" }),
                format!("Find a ko threat they must answer, then retake at {}; if the ko is small, take the biggest point instead.", name(ko)),
                &["ko", "aji"],
                pts(&[(ko, "vital"), (last, "opp")]),
            );
        } else {
            cx.add(
                format!("Ko at {}: they need a threat", name(ko)),
                "If they play one, weigh answering it against losing the ko; connecting the ko when you can is usually right.".into(),
                &["ko"],
                pts(&[(ko, "vital"), (last, "own")]),
            );
        }
    }

    let mut order: Vec<&Chain> = chs.iter().collect();
    order.sort_by_key(|c| std::cmp::Reverse(c.stones.len()));
    for c in order {
        let st = &c.stones;
        let skip_ko = ko.is_some() && st.len() == 1 && a.last.is_some_and(|l| st.contains(l));
        if c.libs.len() != 1 || skip_ko {
            continue;
        }
        let lib = c.libs.iter().next().unwrap();
        let n = if st.len() == 1 { "stone".to_string() } else { format!("{} stones", st.len()) };
        let mn = st.iter().min().unwrap();
        if c.colour == me {
            let mut points = Points::new();
            for p in st.iter() {
                points.insert(p, "own".into());
            }
            points.insert(lib, "vital".into());
            cx.add(
                format!("Your {} at {} {} in atari", n, name(mn), if st.len() == 1 { "is" } else { "are" }),
                format!(
                    "Extend at {} only if it gains liberties and escapes the ladder; otherwise let {} go.",
                    name(lib),
                    if st.len() == 1 { "it" } else { "them" }
                ),
                &["liberties", "ladder", "aji"],
                points,
            );
        } else {
            let mut points = Points::new();
            for p in st.iter() {
                points.insert(p, "opp".into());
            }
            points.insert(lib, "vital".into());
            cx.add(
                format!("Their {} at {} can be captured", n, name(mn)),
                format!("Capture at {} if they are cutting stones or the capture settles your group.", name(lib)),
                &["Take", "snapback"],
                points,
            );
        }
        if cx.ideas.len() >= 4 {
            break;
        }
    }

    if !early {
        cx.ideas.extend(race_ideas(&chs, ownership, me, w, h, !a.problem));
    }
    if a.problem {
        cx.ideas.extend(problem_ideas(&grps, me, &eyes));
    } else if early {
        cx.ideas.extend(corner_ideas(stones, w, h, me, them, to_play, a.last, history));
        if empty_corners.is_empty() && !empty_sides.is_empty() {
            let points = box_points(&empty_sides, w, h);
            cx.add(
                format!("Open side{}: {}", if empty_sides.len() == 1 { "" } else { "s" }, empty_sides.iter().map(|(l, _)| *l).collect::<Vec<_>>().join(", ")),
                String::new(),
                &["extension", "big_points"],
                points,
            );
        }
        if let Some(ls) = a.last_shape {
            if in_concepts(ls) && ls.ends_with("Opening") {
                let c = concepts::concept(ls).unwrap();
                let mine = a.last_player == Some(me);
                let mut points = Points::new();
                for (&p, &col) in stones {
                    if Some(col) == a.last_player {
                        points.insert(p, if mine { "own".into() } else { "opp".into() });
                    }
                }
                cx.add(format!("{} formation: {}", if mine { "Your" } else { "Their" }, c[0]), c[1].clone(), &[ls], points);
            }
        }
    } else {
        middle_ideas(&mut cx, stones, &grps, ownership, w, h, me, them, phase, &empty_corners, &empty_sides, &moyo_pts, &open_pts, &terr, &terr_pts, lead, area, &eyes);
    }

    let mut tail: Vec<Idea> = vec![];
    if !history.is_empty() {
        if !early && !a.problem {
            tail.extend(habit_ideas(history, me));
        }
        tail.extend(recent_ideas(history, me, early, if a.problem { 6 } else { RECENT }));
    } else if let (Some(last), Some(ls)) = (a.last, a.last_shape) {
        if in_concepts(ls) && !ls.ends_with("Opening") {
            let lp = a.last_player;
            tail.push(Idea {
                title: format!("Last move: {} at {} · {}", lp.map(side_name).unwrap_or(""), name(last), ls),
                text: String::new(),
                concepts: if concepts::is_shape_key(ls) { vec![ls.to_string(), "shape".into()] } else { vec![ls.to_string()] },
                points: pts(&[(last, if lp == Some(me) { "own" } else { "opp" })]),
            });
        }
    }
    let keep = 4.max(MAX_IDEAS.saturating_sub(tail.len()));
    cx.ideas.truncate(keep);
    cx.ideas.extend(tail);
    Insight { summary, ideas: cx.ideas }
}

#[allow(clippy::too_many_arguments)]
fn middle_ideas(
    cx: &mut Ctx,
    stones: &Stones,
    grps: &[Group],
    ownership: Option<&Vec<Vec<f64>>>,
    w: i32,
    h: i32,
    me: char,
    them: char,
    phase: &str,
    empty_corners: &[(&'static str, PySet)],
    empty_sides: &[(&'static str, PySet)],
    moyo_pts: &[PySet; 2],
    open_pts: &PySet,
    terr: &[usize; 2],
    terr_pts: &[PySet; 2],
    lead: Option<f64>,
    area: i32,
    eyes: &Eyes,
) {
    let ci = |c: char| if c == 'B' { 0 } else { 1 };
    let gname = |st: &PySet| -> String {
        let v: Vec<Pt> = st.iter().collect();
        let tl = v.iter().min_by_key(|p| (-p.1, p.0)).unwrap();
        format!("{} ({})", where_(&v, w, h), name(*tl))
    };
    struct Rated<'a> {
        c: char,
        st: &'a PySet,
        libs: &'a PySet,
        s: f64,
    }
    let mut rated: Vec<Rated> = vec![];
    for g in grps {
        match strength(g.colour, &g.stones, ownership) {
            Some(s) => rated.push(Rated { c: g.colour, st: &g.stones, libs: &g.libs, s }),
            None => {
                if g.stones.len() >= 2 && g.libs.len() <= 3 {
                    rated.push(Rated { c: g.colour, st: &g.stones, libs: &g.libs, s: 0.0 });
                }
            }
        }
    }
    let mut by_size: Vec<&Rated> = rated.iter().collect();
    by_size.sort_by_key(|r| std::cmp::Reverse(r.st.len()));
    for r in &by_size {
        if r.c != me || r.s >= DEAD || r.st.len() < 2 {
            continue;
        }
        let mut points = Points::new();
        for p in r.st.iter() {
            points.insert(p, "own".into());
        }
        cx.add(
            format!("Your stones in the {} look lost", gname(r.st)),
            format!("KataGo counts these {} stones as theirs. Keep them as aji (a ko threat, a liberty in a capturing race) rather than adding stones, unless they are cutting stones you can still rescue.", r.st.len()),
            &["aji", "weak_group"],
            points,
        );
        break;
    }
    let weak_me: Vec<&Rated> = rated.iter().filter(|r| r.c == me && DEAD <= r.s && r.s < WEAK).collect();
    let weak_them: Vec<&Rated> = rated.iter().filter(|r| r.c == them && DEAD <= r.s && r.s < WEAK).collect();
    let mut wm = weak_me;
    wm.sort_by_key(|r| std::cmp::Reverse(r.st.len()));
    for r in wm.into_iter().take(2) {
        let on_side = r.st.iter().any(|(x, y)| x.min(y).min(w - 1 - x).min(h - 1 - y) <= 3);
        let how = format!("{} or connect out", if on_side { "Make a base along the side" } else { "Run toward the centre" });
        let safe = match ownership {
            None => String::new(),
            Some(_) => format!(", about {}% safe", (50.0 + 50.0 * r.s) as i64),
        };
        let mut points = Points::new();
        for p in r.st.iter() {
            points.insert(p, "own".into());
        }
        cx.add(
            format!("Look after your weak group: {}", gname(r.st)),
            format!(
                "{} stones, {} liberties{}. {} {} before taking a big point elsewhere, unless that point also helps it.",
                r.st.len(), r.libs.len(), safe, eyes_text(&group_eyes(r.st, eyes)), how
            ),
            &["weak_group", "eyes", if !on_side { "running" } else { "extension" }],
            points,
        );
    }
    let mut wt = weak_them;
    wt.sort_by_key(|r| std::cmp::Reverse(r.st.len()));
    for r in wt.into_iter().take(2) {
        let mut points = Points::new();
        for p in r.st.iter() {
            points.insert(p, "opp".into());
        }
        cx.add(
            format!("Attack their weak group: {}", gname(r.st)),
            format!(
                "{} stones not yet safe. {} Attack from a distance: take away the base and chase them toward your strength, gaining territory or a wall as they run.",
                r.st.len(), eyes_text(&group_eyes(r.st, eyes))
            ),
            &["attack", "weak_group", "Attachment"],
            points,
        );
    }

    if phase == "opening" {
        if !empty_corners.is_empty() {
            let points = box_points(empty_corners, w, h);
            cx.add(
                format!("Open corner{}: {}", if empty_corners.len() == 1 { "" } else { "s" }, empty_corners.iter().map(|(l, _)| *l).collect::<Vec<_>>().join(", ")),
                String::new(),
                &["big_points", "4-4 Point", "3-4 Point"],
                points,
            );
        } else if !empty_sides.is_empty() {
            let points = box_points(empty_sides, w, h);
            cx.add(
                format!("Open side{}: {}", if empty_sides.len() == 1 { "" } else { "s" }, empty_sides.iter().map(|(l, _)| *l).collect::<Vec<_>>().join(", ")),
                String::new(),
                &["extension", "big_points"],
                points,
            );
        }
    }
    if ownership.is_some() && phase != "endgame" {
        for col in [them, me] {
            let regs: Vec<PySet> = regions(&moyo_pts[ci(col)], w, h).into_iter().filter(|r| r.len() as i32 >= 8.max(area / 40)).collect();
            if regs.is_empty() {
                continue;
            }
            let reg = first_max_by_len(&regs);
            let rv: Vec<Pt> = reg.iter().collect();
            let mut points = Points::new();
            for p in &rv {
                points.insert(*p, "area".into());
            }
            if col == them {
                let text = format!(
                    "About {} points in the {} are theirs only loosely. {}",
                    reg.len(),
                    where_(&rv, w, h),
                    if lead.is_some_and(|l| l > 3.0) {
                        "You are ahead: reduce it from outside (a shoulder hit or cap) rather than invade."
                    } else {
                        "Invade deep enough to live or escape, or reduce from outside if invading is too risky."
                    }
                );
                cx.add(format!("Their framework: {}", where_(&rv, w, h)), text, &["moyo", "invasion", "reduction"], points);
            } else {
                cx.add(
                    format!("Your framework: {}", where_(&rv, w, h)),
                    format!("About {} points are yours only loosely. Enlarge it from its edge, or get ready to attack what lands inside.", reg.len()),
                    &["moyo", "attack", "thickness"],
                    points,
                );
            }
        }
    }
    if phase == "endgame" && ownership.is_some() {
        let boundary = PySet::from_points(open_pts.iter().filter(|&p| nbrs(p, w, h).iter().any(|n| stones.contains_key(n))));
        if !boundary.is_empty() {
            let mut points = Points::new();
            for p in boundary.iter() {
                points.insert(p, "area".into());
            }
            cx.add(format!("Endgame: {} open points remain", open_pts.len()), String::new(), &["endgame", "sente_gote"], points);
        }
    } else if phase == "middle game" && ownership.is_some() && open_pts.len() as i32 > area / 6 {
        let regs: Vec<PySet> = regions(open_pts, w, h).into_iter().filter(|r| r.len() >= 6).collect();
        if !regs.is_empty() {
            let reg = first_max_by_len(&regs);
            let rv: Vec<Pt> = reg.iter().collect();
            let mut points = Points::new();
            for p in &rv {
                points.insert(*p, "area".into());
            }
            cx.add(
                format!("Open area: {}", where_(&rv, w, h)),
                format!("{} points nobody owns yet; if your groups are safe, the biggest move is often where both frameworks meet.", reg.len()),
                &["big_points", "tenuki"],
                points,
            );
        }
    }

    if let Some(lead) = lead {
        let secure = if ownership.is_some() {
            format!("Secure territory now: you about {} points, them about {} (green yours, red theirs on the board). ", terr[ci(me)], terr[ci(them)])
        } else {
            String::new()
        };
        let mut points = Points::new();
        for p in terr_pts[ci(me)].iter() {
            points.insert(p, "own_area".into());
        }
        for p in terr_pts[ci(them)].iter() {
            points.insert(p, "opp_area".into());
        }
        if points.is_empty() {
            for p in moyo_pts[ci(me)].iter() {
                points.insert(p, "own_area".into());
            }
            for p in moyo_pts[ci(them)].iter() {
                points.insert(p, "opp_area".into());
            }
        }
        if lead >= 3.0 {
            cx.add(
                format!("You are ahead by {:.1} points", lead),
                format!("{secure}Settle your weak groups, reduce rather than invade, and avoid kos and capturing races you do not need."),
                &["score", "ahead"],
                points,
            );
        } else if lead <= -3.0 {
            cx.add(
                format!("You are behind by {:.1} points", -lead),
                format!("{secure}Invade, attack their weak groups, and choose fights where you have more stones nearby."),
                &["score", "behind", "invasion", "attack"],
                points,
            );
        } else {
            cx.add(
                format!("The game is close ({} by {:.1} points)", if lead >= 0.0 { "you lead" } else { "they lead" }, lead.abs()),
                secure.trim().to_string(),
                &["score", "big_points", "endgame"],
                points,
            );
        }
    }
}

fn first_max_by_len(regs: &[PySet]) -> &PySet {
    let mut best = &regs[0];
    for r in &regs[1..] {
        if r.len() > best.len() {
            best = r;
        }
    }
    best
}
