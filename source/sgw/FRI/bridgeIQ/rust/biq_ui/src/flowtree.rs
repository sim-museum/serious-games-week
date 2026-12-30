// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::nb_top;
use biq_core::bidder_base::{evaluate_hand, legalize_bid, parse_auction};
use biq_core::bidding_systems::BiddingSystem;
use biq_core::models::*;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feat {
    pub hcp: i64,
    pub len: [i64; 4],
    pub longest: i64,
    pub balanced: bool,
}

pub fn feat_of(h: &Hand) -> Feat {
    let e = evaluate_hand(h);
    Feat { hcp: e.hcp, len: e.suit_lengths, longest: *e.suit_lengths.iter().max().unwrap_or(&0), balanced: e.is_balanced }
}

fn fval(f: &Feat, k: usize) -> i64 {
    match k {
        0 => f.hcp,
        1..=4 => f.len[k - 1],
        5 => f.longest,
        _ => f.balanced as i64,
    }
}

pub fn question_text(k: usize, thr: i64) -> String {
    const SUITS: [&str; 4] = ["spades", "hearts", "diamonds", "clubs"];
    match k {
        0 => format!("{thr} or more points (HCP)?"),
        1..=4 => format!("{thr} or more {}?", SUITS[k - 1]),
        5 => format!("A suit of {thr} or more cards?"),
        _ => "Balanced hand (4-3-3-3, 4-4-3-2, 5-3-3-2)?".to_string(),
    }
}

#[derive(Clone, Debug)]
pub struct Sample {
    pub f: Feat,
    pub key: String,
    pub bid: Bid,
    pub why: String,
}

pub fn call_name(b: &Bid) -> String {
    crate::view::call_text(b).0
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

pub fn seed_of(auction: &[Bid], seat: Seat) -> u64 {
    let mut h = 1469598103934665603u64 ^ seat as u64;
    for b in auction {
        for x in [b.level as u64, b.suit.map(|s| s as u64 + 1).unwrap_or(0), b.is_pass as u64, b.is_double as u64, b.is_redouble as u64] {
            h = (h ^ x).wrapping_mul(1099511628211);
        }
    }
    h
}

pub fn rule_call(data_dir: &Path, hand: &Hand, seat: Seat, dealer: Seat, vul: Vulnerability, auction: &[Bid], system: &BiddingSystem) -> Option<Bid> {
    let e = evaluate_hand(hand);
    let state = parse_auction(seat, dealer, auction, vul);
    let b = nb_top::decide_bid(data_dir, &state, &e, system, None).ok()?;
    legalize_bid(Some(&b), state.seat, &state.bids).ok()
}

pub fn sample(data_dir: &Path, auction: &[Bid], seat: Seat, dealer: Seat, vul: Vulnerability, system: &BiddingSystem, n: usize, seed: u64) -> Vec<Sample> {
    let mut rng = Lcg(seed | 1);
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let mut deck: Vec<u8> = (0..52).collect();
        for i in (1..52).rev() {
            let j = (rng.next() % (i as u64 + 1)) as usize;
            deck.swap(i, j);
        }
        let hand = Hand { cards: deck[..13].iter().map(|c| Card::from_code52(*c)).collect() };
        let Some(bid) = rule_call(data_dir, &hand, seat, dealer, vul, auction, system) else { continue };
        let key = call_name(&bid);
        let why = if bid.explanation.is_empty() { bid.rule_reason.clone() } else { bid.explanation.clone() };
        out.push(Sample { f: feat_of(&hand), key, bid, why });
    }
    out
}

#[derive(Clone, Debug)]
pub enum Node {
    Ask { k: usize, thr: i64, yes: Box<Node>, no: Box<Node> },
    Leaf { call: String, why: String, n: usize, share: f64, also: Vec<(String, f64)> },
}

#[derive(Clone, Debug)]
pub struct Tree {
    pub root: Node,
    pub total: usize,
    pub fit: f64,
}

fn counts(s: &[Sample], idx: &[usize]) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for &i in idx {
        *m.entry(s[i].key.clone()).or_insert(0) += 1;
    }
    m
}

fn gini(m: &BTreeMap<String, usize>, n: usize) -> f64 {
    if n == 0 {
        return 0.0;
    }
    1.0 - m.values().map(|c| (*c as f64 / n as f64).powi(2)).sum::<f64>()
}

fn leaf_of(s: &[Sample], idx: &[usize]) -> Node {
    let m = counts(s, idx);
    let n = idx.len().max(1);
    let mut v: Vec<(&String, &usize)> = m.iter().collect();
    v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let (call, c) = v.first().map(|(k, c)| ((*k).clone(), **c)).unwrap_or_default();
    let mut why: BTreeMap<&str, usize> = BTreeMap::new();
    for &i in idx {
        if s[i].key == call {
            *why.entry(s[i].why.as_str()).or_insert(0) += 1;
        }
    }
    let mut w: Vec<(&&str, &usize)> = why.iter().collect();
    w.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let why = w.first().map(|x| x.0.to_string()).unwrap_or_default();
    let also = v.iter().skip(1).take(2).map(|(k, c)| ((*k).clone(), **c as f64 / n as f64)).collect();
    Node::Leaf { call, why, n: idx.len(), share: c as f64 / n as f64, also }
}

fn build(s: &[Sample], idx: &[usize], depth: usize, max_depth: usize) -> Node {
    let m = counts(s, idx);
    let n = idx.len();
    let top = m.values().copied().max().unwrap_or(0);
    if m.len() <= 1 || depth >= max_depth || n < 10 || top as f64 >= 0.985 * n as f64 {
        return leaf_of(s, idx);
    }
    let parent = gini(&m, n);
    let mut best: Option<(f64, usize, i64)> = None;
    let min_side = (n / 40).max(3);
    for k in 0..7usize {
        let mut vals: Vec<i64> = idx.iter().map(|&i| fval(&s[i].f, k)).collect();
        vals.sort_unstable();
        vals.dedup();
        for &thr in vals.iter().skip(1) {
            let (mut ym, mut nm) = (BTreeMap::new(), BTreeMap::new());
            let (mut yn, mut nn) = (0usize, 0usize);
            for &i in idx {
                if fval(&s[i].f, k) >= thr {
                    *ym.entry(s[i].key.clone()).or_insert(0) += 1;
                    yn += 1;
                } else {
                    *nm.entry(s[i].key.clone()).or_insert(0) += 1;
                    nn += 1;
                }
            }
            if yn < min_side || nn < min_side {
                continue;
            }
            let g = parent - (yn as f64 * gini(&ym, yn) + nn as f64 * gini(&nm, nn)) / n as f64;
            if best.map(|b| g > b.0 + 1e-12).unwrap_or(true) {
                best = Some((g, k, thr));
            }
        }
    }
    match best {
        Some((g, k, thr)) if g > 0.004 => {
            let (y, nn): (Vec<usize>, Vec<usize>) = idx.iter().partition(|&&i| fval(&s[i].f, k) >= thr);
            Node::Ask { k, thr, yes: Box::new(build(s, &y, depth + 1, max_depth)), no: Box::new(build(s, &nn, depth + 1, max_depth)) }
        }
        _ => leaf_of(s, idx),
    }
}

fn prune(n: Node) -> Node {
    match n {
        Node::Ask { k, thr, yes, no } => {
            let (y, nn) = (prune(*yes), prune(*no));
            if let (Node::Leaf { call: a, why: wa, n: na, share: sa, also: xa }, Node::Leaf { call: b, n: nb, share: sb, .. }) = (&y, &nn) {
                if a == b {
                    let tot = na + nb;
                    return Node::Leaf { call: a.clone(), why: wa.clone(), n: tot, share: (sa * *na as f64 + sb * *nb as f64) / tot.max(1) as f64, also: xa.clone() };
                }
            }
            Node::Ask { k, thr, yes: Box::new(y), no: Box::new(nn) }
        }
        l => l,
    }
}

pub fn learn(s: &[Sample]) -> Tree {
    let idx: Vec<usize> = (0..s.len()).collect();
    let root = prune(build(s, &idx, 0, 4));
    let ok = s.iter().filter(|x| matches!(route(&root, &x.f).0, Node::Leaf { call, .. } if *call == x.key)).count();
    Tree { root, total: s.len(), fit: if s.is_empty() { 1.0 } else { ok as f64 / s.len() as f64 } }
}

pub fn route<'a>(n: &'a Node, f: &Feat) -> (&'a Node, Vec<(usize, i64, bool)>) {
    let mut cur = n;
    let mut path = vec![];
    while let Node::Ask { k, thr, yes, no } = cur {
        let a = fval(f, *k) >= *thr;
        path.push((*k, *thr, a));
        cur = if a { yes } else { no };
    }
    (cur, path)
}

pub fn leaf_call(n: &Node) -> &str {
    match n {
        Node::Leaf { call, .. } => call,
        _ => "",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Boxx {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub text: String,
    pub kind: i32,
    pub hot: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Seg {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub hot: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawing {
    pub boxes: Vec<Boxx>,
    pub segs: Vec<Seg>,
    pub heads: Vec<(f32, f32, bool)>,
    pub w: f32,
    pub h: f32,
    pub hot_x: f32,
    pub hot_y: f32,
}

const QW: f32 = 196.0;
const QH: f32 = 46.0;
const LW: f32 = 196.0;
const LH: f32 = 78.0;
const GAP_X: f32 = 14.0;
const GAP_Y: f32 = 52.0;

fn vseg(d: &mut Drawing, x: f32, y0: f32, y1: f32, hot: bool) {
    d.segs.push(Seg { x: x - 1.0, y: y0.min(y1), w: 2.0, h: (y1 - y0).abs(), hot });
}
fn hseg(d: &mut Drawing, x0: f32, x1: f32, y: f32, hot: bool) {
    d.segs.push(Seg { x: x0.min(x1), y: y - 1.0, w: (x1 - x0).abs() + 2.0, h: 2.0, hot });
}

fn connect(d: &mut Drawing, px: f32, py: f32, cx: f32, cy: f32, hot: bool, label: &str) {
    let mid = py + (cy - py) / 2.0;
    vseg(d, px, py, mid, hot);
    hseg(d, px, cx, mid, hot);
    vseg(d, cx, mid, cy - 7.0, hot);
    d.heads.push((cx, cy, hot));
    if !label.is_empty() {
        let lx = if cx < px { cx + 4.0 } else if cx > px { cx - 34.0 } else { cx + 4.0 };
        d.boxes.push(Boxx { x: lx, y: mid - 20.0, w: 30.0, h: 16.0, text: label.to_string(), kind: 2, hot });
    }
}

fn leaves(n: &Node) -> usize {
    match n {
        Node::Leaf { .. } => 1,
        Node::Ask { yes, no, .. } => leaves(yes) + leaves(no),
    }
}

fn pct(x: f64) -> String {
    format!("{}%", (x * 100.0).round() as i64)
}

fn leaf_text(call: &str, why: &str, share: f64, n: usize, total: usize, also: &[(String, f64)]) -> String {
    let mut t = format!("{call}\n{}", crate::forms::wrap(why, 30).into_iter().take(2).collect::<Vec<_>>().join("\n"));
    t += &format!("\n{} of hands here", pct(n as f64 / total.max(1) as f64));
    if share < 0.97 {
        let a: Vec<String> = also.iter().filter(|x| x.1 >= 0.05).map(|(k, s)| format!("{k} {}", pct(*s))).collect();
        t += &format!(" ({} call it{})", pct(share), if a.is_empty() { String::new() } else { format!("; also {}", a.join(", ")) });
    }
    t
}

pub fn layout_tree(t: &Tree, position: &str, hand_line: &str, f: &Feat, system_call: &str, system_why: &str, extra: &str) -> Drawing {
    let mut d = Drawing::default();
    let nl = leaves(&t.root).max(1);
    let slot = LW + GAP_X;
    let width = (nl as f32 * slot).max(560.0) + 20.0;
    let top_h = 70.0;
    d.boxes.push(Boxx { x: width / 2.0 - 280.0, y: 8.0, w: 560.0, h: top_h - 14.0, text: format!("{position}\n{hand_line}"), kind: 3, hot: true });
    let (_, hand_path) = route(&t.root, f);
    let mut hot_leaf: Option<(f32, f32)> = None;
    let mut max_y = top_h;
    fn rec(d: &mut Drawing, n: &Node, depth: usize, first_leaf: &mut usize, slot: f32, f: &Feat, on_path: bool, t: &Tree, hot_leaf: &mut Option<(f32, f32)>, max_y: &mut f32, top_h: f32) -> (f32, f32, f32) {
        match n {
            Node::Leaf { call, why, n: cnt, share, also } => {
                let cx = 10.0 + *first_leaf as f32 * slot + LW / 2.0 + GAP_X / 2.0;
                *first_leaf += 1;
                let y = top_h + depth as f32 * (QH + GAP_Y);
                d.boxes.push(Boxx { x: cx - LW / 2.0, y, w: LW, h: LH, text: leaf_text(call, why, *share, *cnt, t.total, also), kind: 1, hot: on_path });
                if on_path {
                    *hot_leaf = Some((cx, y + LH));
                }
                *max_y = max_y.max(y + LH);
                (cx, y, y + LH)
            }
            Node::Ask { k, thr, yes, no } => {
                let a = fval(f, *k) >= *thr;
                let (yx, yy, _) = rec(d, yes, depth + 1, first_leaf, slot, f, on_path && a, t, hot_leaf, max_y, top_h);
                let (nx, ny, _) = rec(d, no, depth + 1, first_leaf, slot, f, on_path && !a, t, hot_leaf, max_y, top_h);
                let cx = (yx + nx) / 2.0;
                let y = top_h + depth as f32 * (QH + GAP_Y);
                d.boxes.push(Boxx { x: cx - QW / 2.0, y, w: QW, h: QH, text: question_text(*k, *thr), kind: 0, hot: on_path });
                connect(d, cx, y + QH, yx, yy, on_path && a, "yes");
                connect(d, cx, y + QH, nx, ny, on_path && !a, "no");
                (cx, y, y + QH)
            }
        }
    }
    let mut fl = 0usize;
    let (rx, ry, _) = rec(&mut d, &t.root, 0, &mut fl, slot, f, true, t, &mut hot_leaf, &mut max_y, top_h);
    connect(&mut d, width / 2.0, 8.0 + top_h - 14.0, rx, ry, true, "");
    let _ = hand_path;
    let fy = max_y + GAP_Y;
    let bx = hot_leaf.map(|h| h.0).unwrap_or(width / 2.0);
    let bw = 420.0;
    let bx0 = (bx - bw / 2.0).clamp(4.0, (width - bw - 4.0).max(4.0));
    let mut txt = format!("Your hand: {system_call}");
    if !system_why.is_empty() {
        txt += &format!("\n{}", crate::forms::wrap(system_why, 62).into_iter().take(3).collect::<Vec<_>>().join("\n"));
    }
    if !extra.is_empty() {
        txt += &format!("\n{extra}");
    }
    if let Some((cx, cy)) = hot_leaf {
        d.boxes.push(Boxx { x: bx0, y: fy, w: bw, h: if extra.is_empty() { 70.0 } else { 90.0 }, text: txt, kind: 4, hot: true });
        connect(&mut d, cx, cy, bx0 + bw / 2.0, fy, true, "");
    }
    d.hot_x = bx;
    d.w = width.max(bx0 + bw + 10.0);
    d.h = fy + 100.0;
    d
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub chosen: bool,
    pub lines: Vec<(String, i8)>,
    pub leaf: String,
}

pub fn layout_entries(entries: &[Entry], position: &str, hand_line: &str) -> Drawing {
    let mut d = Drawing::default();
    let w = 640.0;
    d.boxes.push(Boxx { x: 10.0, y: 8.0, w, h: 56.0, text: format!("{position}\n{hand_line}"), kind: 3, hot: true });
    let mut y = 64.0 + 34.0;
    let mut prev: Option<(f32, bool)> = None;
    let mut reached = true;
    for e in entries {
        let mut text = String::new();
        for (q, a) in &e.lines {
            let mark = match a {
                1 => "   [you: yes]",
                0 => "   [you: no]",
                _ => "",
            };
            text += &format!("? {q}{mark}\n");
        }
        text += &format!("=> {}", e.leaf);
        let h = 20.0 * (e.lines.len() as f32 + 1.0) + 14.0;
        if let Some((py, hot)) = prev {
            connect(&mut d, 10.0 + w / 2.0, py, 10.0 + w / 2.0, y, hot, "");
            d.boxes.push(Boxx { x: 10.0 + w / 2.0 + 8.0, y: py + (y - py) / 2.0 - 8.0, w: 150.0, h: 16.0, text: "not this one: next".into(), kind: 2, hot });
        } else {
            connect(&mut d, 10.0 + w / 2.0, 64.0, 10.0 + w / 2.0, y, true, "");
        }
        if e.chosen {
            d.hot_y = y;
        }
        d.boxes.push(Boxx { x: 10.0, y, w, h, text, kind: 6, hot: e.chosen });
        reached = reached && !e.chosen;
        prev = Some((y + h, reached));
        y += h + 34.0;
    }
    d.w = w + 20.0;
    d.h = y;
    d
}
