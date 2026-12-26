// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::fen::to_fen;
use crate::rules::*;
use indexmap::IndexMap;
use serde_json::{Value, json};

pub const SOURCES: [(&str, &str); 8] = [
    ("silman", "a book on judging a position by its imbalances"),
    ("amateur", "a book on how club players misjudge positions"),
    ("seirawan", "a strategy course for club players"),
    ("soltis", "a book on choosing a move"),
    ("aagaard", "a positional chess course"),
    ("endings", "an endgame reference"),
    ("academy", "the academy lessons"),
    ("kramnik", "the Kramnik Academy (this app)"),
];

pub fn val(k: Kind) -> i32 {
    match k {
        Kind::P => 1,
        Kind::N | Kind::B => 3,
        Kind::R => 5,
        Kind::Q => 9,
        Kind::K => 0,
    }
}

pub fn name(k: Kind) -> &'static str {
    match k {
        Kind::P => "pawn",
        Kind::N => "knight",
        Kind::B => "bishop",
        Kind::R => "rook",
        Kind::Q => "queen",
        Kind::K => "king",
    }
}

fn rc(i: usize) -> (i32, i32) {
    ((i >> 3) as i32, (i & 7) as i32)
}

pub fn rank_of(i: usize, colour: Color) -> i32 {
    let r = 8 - (i >> 3) as i32;
    if colour == Color::W { r } else { 9 - r }
}

fn light(i: usize) -> bool {
    let (r, c) = rc(i);
    (r + c) % 2 == 0
}

pub fn pieces(b: &Board, colour: Color, kind: Option<Kind>) -> Vec<usize> {
    (0..64).filter(|&i| matches!(b[i], Some(p) if p.color == colour && kind.map_or(true, |k| p.kind == k))).collect()
}

fn is(b: &Board, i: usize, c: Color, k: Kind) -> bool {
    matches!(b[i], Some(p) if p.color == c && p.kind == k)
}

pub fn attackers(b: &Board, sq: usize, by: Color) -> Vec<usize> {
    let g = geo();
    let mut out = vec![];
    let pf = if by == Color::W { &g.pawn_from_w } else { &g.pawn_from_b };
    for &f in &pf[sq] {
        if is(b, f as usize, by, Kind::P) {
            out.push(f as usize);
        }
    }
    for &f in &g.knight[sq] {
        if is(b, f as usize, by, Kind::N) {
            out.push(f as usize);
        }
    }
    for &f in &g.king[sq] {
        if is(b, f as usize, by, Kind::K) {
            out.push(f as usize);
        }
    }
    for (rays, k1) in [(&g.diag[sq], Kind::B), (&g.orth[sq], Kind::R)] {
        for ray in rays {
            for &f in ray {
                if let Some(p) = b[f as usize] {
                    if p.color == by && (p.kind == k1 || p.kind == Kind::Q) {
                        out.push(f as usize);
                    }
                    break;
                }
            }
        }
    }
    out
}

fn pawn_files(b: &Board, colour: Color) -> IndexMap<usize, Vec<usize>> {
    let mut m: IndexMap<usize, Vec<usize>> = IndexMap::new();
    for i in pieces(b, colour, Some(Kind::P)) {
        m.entry(i & 7).or_default().push(i);
    }
    m
}

fn passed(b: &Board, i: usize, colour: Color) -> bool {
    let (r, c) = rc(i);
    let rows: Vec<i32> = if colour == Color::W { (0..r).rev().collect() } else { (r + 1..8).collect() };
    let enemy = colour.opp();
    !rows.iter().any(|&rr| [c - 1, c, c + 1].iter().any(|&cc| (0..8).contains(&cc) && is(b, (rr * 8 + cc) as usize, enemy, Kind::P)))
}

fn backward(b: &Board, i: usize, colour: Color) -> bool {
    let (r, c) = rc(i);
    let d = if colour == Color::W { -1 } else { 1 };
    let rows: Vec<i32> = if colour == Color::W { (r..8).collect() } else { (0..=r).collect() };
    let own = |rr: i32, cc: i32| (0..8).contains(&cc) && is(b, (rr * 8 + cc) as usize, colour, Kind::P);
    let support = rows.iter().any(|&rr| rr != r && [c - 1, c + 1].iter().any(|&cc| own(rr, cc))) || [c - 1, c + 1].iter().any(|&cc| own(r, cc));
    let nr = r + d;
    if support || !(0..8).contains(&nr) {
        return false;
    }
    let front = (nr * 8 + c) as usize;
    let pf = if colour.opp() == Color::W { &geo().pawn_from_w } else { &geo().pawn_from_b };
    pf[front].iter().any(|&f| is(b, f as usize, colour.opp(), Kind::P))
}

fn can_ever_be_hit_by_pawn(b: &Board, sq: usize, by: Color) -> bool {
    let (r, c) = rc(sq);
    let rows: Vec<i32> = if by == Color::W { (r + 1..8).collect() } else { (0..r).collect() };
    rows.iter().any(|&rr| [c - 1, c + 1].iter().any(|&cc| (0..8).contains(&cc) && is(b, (rr * 8 + cc) as usize, by, Kind::P)))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Side {
    pub material: i32,
    pub bishop_pair: bool,
    pub bad_bishops: Vec<usize>,
    pub isolated: Vec<usize>,
    pub doubled: Vec<usize>,
    pub passed: Vec<usize>,
    pub backward: Vec<usize>,
    pub islands: i32,
    pub space: Vec<usize>,
    pub undeveloped: Vec<usize>,
    pub king: Option<usize>,
    pub king_attacks: Vec<usize>,
    pub king_attackers: Vec<usize>,
    pub shield: Vec<usize>,
    pub open_files: Vec<usize>,
    pub half_open: Vec<usize>,
    pub rooks_on_files: Vec<usize>,
    pub seventh: Vec<usize>,
    pub outposts: Vec<usize>,
    pub knights_on_posts: Vec<usize>,
    pub holes: Vec<usize>,
    pub hanging: Vec<usize>,
    pub centre: Vec<usize>,
    pub wings: [i32; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Features {
    pub w: Side,
    pub b: Side,
    pub phase: &'static str,
    pub turn: Color,
}

impl Features {
    pub fn side(&self, c: Color) -> &Side {
        if c == Color::W { &self.w } else { &self.b }
    }

    pub fn to_json(&self) -> Value {
        json!({"w": self.w.to_json(), "b": self.b.to_json(), "phase": self.phase, "turn": self.turn.ch().to_string()})
    }
}

impl Side {
    pub fn to_json(&self) -> Value {
        json!({
            "material": self.material, "bishop_pair": self.bishop_pair, "bad_bishops": self.bad_bishops,
            "isolated": self.isolated, "doubled": self.doubled, "passed": self.passed, "backward": self.backward,
            "islands": self.islands, "space": self.space, "undeveloped": self.undeveloped, "king": self.king,
            "king_attacks": self.king_attacks, "king_attackers": self.king_attackers, "shield": self.shield,
            "open_files": self.open_files, "half_open": self.half_open, "rooks_on_files": self.rooks_on_files,
            "seventh": self.seventh, "outposts": self.outposts, "knights_on_posts": self.knights_on_posts,
            "holes": self.holes, "hanging": self.hanging, "centre": self.centre,
        })
    }
}

fn sorted_set(v: impl Iterator<Item = usize>) -> Vec<usize> {
    let mut s: Vec<usize> = v.collect();
    s.sort_unstable();
    s.dedup();
    s
}

pub fn features(b: &Board, turn: Color) -> Features {
    let g = geo();
    let pawns_all = [pawn_files(b, Color::W), pawn_files(b, Color::B)];
    let mut sides = vec![];
    for c in [Color::W, Color::B] {
        let o = c.opp();
        let ci = if c == Color::W { 0 } else { 1 };
        let mut f = Side { material: pieces(b, c, None).iter().map(|&i| val(b[i].unwrap().kind)).sum(), ..Side::default() };
        let bishops = pieces(b, c, Some(Kind::B));
        f.bishop_pair = bishops.len() >= 2 && {
            let l: Vec<bool> = bishops.iter().map(|&i| light(i)).collect();
            l.contains(&true) && l.contains(&false)
        };
        for &i in &bishops {
            let same: Vec<usize> = pieces(b, c, Some(Kind::P)).into_iter().filter(|&p| light(p) == light(i)).collect();
            let step: i32 = if c == Color::W { -8 } else { 8 };
            let fixed = same.iter().filter(|&&p| (0..64).contains(&(p as i32 + step)) && b[(p as i32 + step) as usize].is_some()).count();
            if same.len() >= 4 && fixed >= 2 {
                f.bad_bishops.push(i);
            }
        }
        let pf = &pawns_all[ci];
        f.isolated = pf
            .iter()
            .flat_map(|(&fl, ps)| ps.iter().map(move |&p| (fl, p)))
            .filter(|&(fl, _)| !(fl >= 1 && pf.contains_key(&(fl - 1))) && !pf.contains_key(&(fl + 1)))
            .map(|(_, p)| p)
            .collect();
        f.doubled = pf.values().filter(|ps| ps.len() > 1).flat_map(|ps| ps.iter().copied()).collect();
        f.passed = pieces(b, c, Some(Kind::P)).into_iter().filter(|&p| passed(b, p, c)).collect();
        f.backward = pieces(b, c, Some(Kind::P)).into_iter().filter(|p| !f.isolated.contains(p) && backward(b, *p, c)).collect();
        let mut files: Vec<usize> = pf.keys().copied().collect();
        files.sort_unstable();
        f.islands = files.iter().enumerate().filter(|&(k, &fl)| k == 0 || fl != files[k - 1] + 1).count() as i32;
        let half: std::ops::Range<usize> = if c == Color::W { 0..32 } else { 32..64 };
        f.space = half.filter(|&s| !attackers(b, s, c).is_empty()).collect();
        let home: [usize; 4] = if c == Color::W { [57, 62, 58, 61] } else { [1, 6, 2, 5] };
        f.undeveloped = home.iter().copied().filter(|&s| is(b, s, c, Kind::N) || is(b, s, c, Kind::B)).collect();
        let ks = pieces(b, c, Some(Kind::K)).first().copied();
        f.king = ks;
        let zone: Vec<usize> = match ks {
            Some(k) => std::iter::once(k).chain(g.king[k].iter().map(|&x| x as usize)).collect(),
            None => vec![],
        };
        f.king_attacks = sorted_set(zone.iter().copied().filter(|&s| !attackers(b, s, o).is_empty()));
        f.king_attackers = sorted_set(zone.iter().flat_map(|&s| attackers(b, s, o)).filter(|&a| b[a].unwrap().kind != Kind::K));
        if let Some(k) = ks {
            let (kr, kc) = rc(k);
            let d = if c == Color::W { -1 } else { 1 };
            for dr in [1, 2] {
                for dc in [-1, 0, 1] {
                    let (rr, cc) = (kr + d * dr, kc + dc);
                    if (0..8).contains(&rr) && (0..8).contains(&cc) && is(b, (rr * 8 + cc) as usize, c, Kind::P) {
                        f.shield.push((rr * 8 + cc) as usize);
                    }
                }
            }
        }
        let open_f: Vec<usize> = (0..8).filter(|fl| !pawns_all[0].contains_key(fl) && !pawns_all[1].contains_key(fl)).collect();
        let half_f: Vec<usize> = (0..8).filter(|fl| !pf.contains_key(fl) && pawns_all[1 - ci].contains_key(fl)).collect();
        f.open_files = open_f.clone();
        f.half_open = half_f.clone();
        let mut heavy = pieces(b, c, Some(Kind::R));
        heavy.extend(pieces(b, c, Some(Kind::Q)));
        f.rooks_on_files = heavy.into_iter().filter(|i| open_f.contains(&(i & 7)) || half_f.contains(&(i & 7))).collect();
        let seventh = if c == Color::W { 1 } else { 6 };
        f.seventh = pieces(b, c, Some(Kind::R)).into_iter().filter(|i| i >> 3 == seventh).collect();
        let own_pf = if c == Color::W { &g.pawn_from_w } else { &g.pawn_from_b };
        for s in 0..64usize {
            let rk = rank_of(s, c);
            let enemy_pawn_there = matches!(b[s], Some(p) if p.color == o && p.kind == Kind::P);
            if (4..=6).contains(&rk)
                && (1..=6).contains(&(s & 7))
                && !can_ever_be_hit_by_pawn(b, s, o)
                && own_pf[s].iter().any(|&p| is(b, p as usize, c, Kind::P))
                && !enemy_pawn_there
            {
                f.outposts.push(s);
            }
        }
        f.knights_on_posts = f.outposts.iter().copied().filter(|&s| is(b, s, c, Kind::N)).collect();
        f.holes = (0..64usize).filter(|&s| matches!(rank_of(s, c), 3 | 4) && (2..=5).contains(&(s & 7)) && !can_ever_be_hit_by_pawn(b, s, c)).collect();
        for i in pieces(b, c, None) {
            let p = b[i].unwrap();
            if p.kind == Kind::K {
                continue;
            }
            let att = attackers(b, i, o);
            if att.is_empty() {
                continue;
            }
            let dfd: Vec<usize> = attackers(b, i, c).into_iter().filter(|&a| a != i).collect();
            let cheapest = att
                .iter()
                .map(|&a| {
                    let v = val(b[a].unwrap().kind);
                    if v == 0 { 99 } else { v }
                })
                .min()
                .unwrap();
            if dfd.is_empty() || cheapest < val(p.kind) {
                f.hanging.push(i);
            }
        }
        f.centre = [27usize, 28, 35, 36].into_iter().filter(|&s| !attackers(b, s, c).is_empty()).collect();
        for p in pieces(b, c, Some(Kind::P)) {
            f.wings[usize::from(p & 7 >= 4)] += 1;
        }
        sides.push(f);
    }
    let b_side = sides.pop().unwrap();
    let w_side = sides.pop().unwrap();
    let nonpawn: i32 = (0..64).filter_map(|i| b[i]).filter(|p| matches!(p.kind, Kind::N | Kind::B | Kind::R | Kind::Q)).map(|p| val(p.kind)).sum();
    let phase = if nonpawn <= 26 {
        "endgame"
    } else if w_side.undeveloped.len() + b_side.undeveloped.len() >= 4 {
        "opening"
    } else {
        "middlegame"
    };
    Features { w: w_side, b: b_side, phase, turn }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub key: &'static str,
    pub label: &'static str,
    pub white: String,
    pub black: String,
    pub edge: &'static str,
}

fn edge(a: i32, c: i32, more_is_better: bool, tol: i32) -> &'static str {
    if (a - c).abs() <= tol {
        return "";
    }
    if more_is_better {
        if a > c { "w" } else { "b" }
    } else if a < c {
        "w"
    } else {
        "b"
    }
}

fn sqs(l: &[usize]) -> String {
    l.iter().map(|&i| sqname(i)).collect::<Vec<_>>().join(" ")
}

fn or(s: String, d: &str) -> String {
    if s.is_empty() { d.to_string() } else { s }
}

fn dev(f: &Side) -> String {
    let n = f.undeveloped.len();
    if n == 0 { "all out".into() } else { format!("{n} at home") }
}

fn bish(f: &Side) -> String {
    let mut parts = vec![];
    if f.bishop_pair {
        parts.push("the pair".to_string());
    }
    if !f.bad_bishops.is_empty() {
        parts.push(format!("bad on {}", sqs(&f.bad_bishops)));
    }
    if parts.is_empty() { "-".into() } else { parts.join(", ") }
}

fn uniq_sorted(l: &[usize]) -> Vec<usize> {
    sorted_set(l.iter().copied())
}

fn pawns_text(f: &Side) -> String {
    let mut parts = vec![];
    if !f.isolated.is_empty() {
        parts.push(format!("isolated {}", sqs(&f.isolated)));
    }
    if !f.backward.is_empty() {
        parts.push(format!("backward {}", sqs(&f.backward)));
    }
    if !f.doubled.is_empty() {
        parts.push(format!("doubled {}", sqs(&uniq_sorted(&f.doubled))));
    }
    if parts.is_empty() {
        format!("sound ({} island{})", f.islands, if f.islands == 1 { "" } else { "s" })
    } else {
        parts.join("; ")
    }
}

pub fn rows(fs: &Features) -> Vec<Row> {
    let (w, b) = (&fs.w, &fs.b);
    let n = |l: &Vec<usize>| l.len() as i32;
    let mut out = vec![];
    let mut add = |key, label, white: String, black: String, edge| out.push(Row { key, label, white, black, edge });
    add("material", "Material", format!("{}", w.material), format!("{}", b.material), edge(w.material, b.material, true, 0));
    add("hanging", "Pieces in danger", or(sqs(&w.hanging), "none"), or(sqs(&b.hanging), "none"), edge(n(&w.hanging), n(&b.hanging), false, 0));
    add(
        "king",
        "King safety",
        format!("{} attacked, {} shield pawns", w.king_attacks.len(), w.shield.len()),
        format!("{} attacked, {} shield pawns", b.king_attacks.len(), b.shield.len()),
        edge(n(&w.king_attacks) - n(&w.shield), n(&b.king_attacks) - n(&b.shield), false, 1),
    );
    add("development", "Development", dev(w), dev(b), edge(n(&w.undeveloped), n(&b.undeveloped), false, 0));
    add("space", "Space", w.space.len().to_string(), b.space.len().to_string(), edge(n(&w.space), n(&b.space), true, 2));
    add("centre", "Centre", w.centre.len().to_string(), b.centre.len().to_string(), edge(n(&w.centre), n(&b.centre), true, 0));
    add("bishops", "Bishops", bish(w), bish(b), edge(w.bishop_pair as i32 - n(&w.bad_bishops), b.bishop_pair as i32 - n(&b.bad_bishops), true, 0));
    let weak = |f: &Side| n(&f.isolated) + n(&f.backward) + (uniq_sorted(&f.doubled).len() as i32) / 2;
    add("pawns", "Pawn weaknesses", pawns_text(w), pawns_text(b), edge(weak(w), weak(b), false, 0));
    add("passed", "Passed pawns", or(sqs(&w.passed), "none"), or(sqs(&b.passed), "none"), edge(n(&w.passed), n(&b.passed), true, 0));
    add("files", "Open files", or(sqs(&w.rooks_on_files), "none"), or(sqs(&b.rooks_on_files), "none"), edge(n(&w.rooks_on_files), n(&b.rooks_on_files), true, 0));
    add(
        "outposts",
        "Outposts",
        or(sqs(&w.knights_on_posts), &w.outposts.len().to_string()),
        or(sqs(&b.knights_on_posts), &b.outposts.len().to_string()),
        edge(n(&w.knights_on_posts) * 2 + n(&w.outposts), n(&b.knights_on_posts) * 2 + n(&b.outposts), true, 1),
    );
    out
}

pub type Zones = IndexMap<usize, &'static str>;
pub type Arrow = (usize, usize, &'static str, &'static str);

fn put(z: &mut Zones, squares: &[usize], kind: &'static str) {
    for &s in squares {
        z.entry(s).or_insert(kind);
    }
}

fn column(fl: usize) -> Vec<usize> {
    (0..8).map(|r| r * 8 + fl).collect()
}

pub fn overlay(fs: &Features, key: &str) -> (Zones, Vec<Arrow>) {
    let (m, t) = (fs.side(fs.turn), fs.side(fs.turn.opp()));
    let mut z = Zones::new();
    let cat = |a: &[usize], b: &[usize], c: &[usize]| [a, b, c].concat();
    match key {
        "hanging" => {
            put(&mut z, &m.hanging, "danger");
            put(&mut z, &t.hanging, "safe");
        }
        "king" => {
            put(&mut z, &m.king_attacks, "danger");
            put(&mut z, &t.king_attacks, "safe");
        }
        "development" => {
            put(&mut z, &m.undeveloped, "danger");
            put(&mut z, &t.undeveloped, "safe");
        }
        "space" => {
            put(&mut z, &m.space, "own");
            put(&mut z, &t.space, "opp");
        }
        "centre" => {
            let both: Vec<usize> = m.centre.iter().copied().filter(|s| t.centre.contains(s)).collect();
            put(&mut z, &both, "contested");
            put(&mut z, &m.centre, "own");
            put(&mut z, &t.centre, "opp");
        }
        "bishops" => {
            put(&mut z, &m.bad_bishops, "danger");
            put(&mut z, &t.bad_bishops, "safe");
        }
        "pawns" => {
            put(&mut z, &cat(&m.isolated, &m.backward, &m.doubled), "danger");
            put(&mut z, &cat(&t.isolated, &t.backward, &t.doubled), "safe");
        }
        "passed" => {
            put(&mut z, &m.passed, "own");
            put(&mut z, &t.passed, "opp");
        }
        "files" => {
            for &fl in &m.open_files {
                put(&mut z, &column(fl), "contested");
            }
            for &fl in &m.half_open {
                put(&mut z, &column(fl), "own");
            }
            for &fl in &t.half_open {
                put(&mut z, &column(fl), "opp");
            }
        }
        "outposts" => {
            put(&mut z, &m.outposts, "own");
            put(&mut z, &t.outposts, "opp");
        }
        _ => {}
    }
    (z, vec![])
}

#[derive(Clone, Debug, PartialEq)]
pub struct Idea {
    pub title: String,
    pub text: String,
    pub source: &'static str,
    pub zones: Zones,
    pub arrows: Vec<Arrow>,
}

fn zmap(l: &[usize], kind: &'static str) -> Zones {
    l.iter().map(|&s| (s, kind)).collect()
}

fn plural<'a>(n: usize, one: &'a str, many: &'a str) -> &'a str {
    if n == 1 { one } else { many }
}

const FILE_LETTERS: &str = "abcdefgh";

pub fn ideas(b: &Board, fs: &Features, best: Option<&Move>, threat: Option<&Move>) -> Vec<Idea> {
    if crate::fixes::on(crate::fixes::Fix::AdviceFromBooks) { ideas_books(b, fs, best, threat) } else { ideas_python(b, fs, best, threat) }
}

fn officers(b: &Board, c: Color) -> Vec<usize> {
    pieces(b, c, None).into_iter().filter(|&i| !matches!(b[i].unwrap().kind, Kind::P | Kind::K)).collect()
}

fn ideas_books(b: &Board, fs: &Features, best: Option<&Move>, threat: Option<&Move>) -> Vec<Idea> {
    let me = fs.turn;
    let (m, t) = (fs.side(me), fs.side(me.opp()));
    let mut out: Vec<Idea> = vec![];
    let mut add = |title: String, text: &str, source: &'static str, zones: Zones, arrows: Vec<Arrow>| out.push(Idea { title, text: text.to_string(), source, zones, arrows });
    let names = |l: &[usize]| l.iter().map(|&i| name(b[i].unwrap().kind)).collect::<Vec<_>>().join(", ");
    let count = |c: Color, k: Kind| pieces(b, c, Some(k)).len();
    let endgame = fs.phase == "endgame";
    if let Some(th) = threat {
        let piece = b[th.frm as usize].map(|p| name(p.kind)).unwrap_or("piece");
        let (f, to) = (sqname(th.frm as usize), sqname(th.to as usize));
        add(
            format!("Their threat: {f}{to}"),
            &format!("Their {piece} goes {f}-{to}: parry it, unless you have a check or a bigger threat."),
            "academy",
            zmap(&[th.to as usize], "danger"),
            vec![(th.frm as usize, th.to as usize, "capture", "fat")],
        );
    }
    if !m.hanging.is_empty() {
        add(
            format!("Save the {} on {}", names(&m.hanging), sqs(&m.hanging)),
            "Underdefended: move it, guard it or trade it off.",
            "soltis",
            zmap(&m.hanging, "danger"),
            vec![],
        );
    }
    if !t.hanging.is_empty() {
        add(
            format!("Their {} on {} is loose", names(&t.hanging), sqs(&t.hanging)),
            "Loose pieces drop off: look for captures, forks and double attacks; beware of bait.",
            "soltis",
            zmap(&t.hanging, "safe"),
            vec![],
        );
    }
    if let Some(bm) = best {
        if bm.kind == MoveKind::SelfCap {
            let victim = b[bm.to as usize].map(|p| name(p.kind)).unwrap_or("piece");
            add(
                "A self-capture is best here".into(),
                &format!("Take your own {victim} on {} to open a line, free a square or free your king.", sqname(bm.to as usize)),
                "kramnik",
                zmap(&[bm.to as usize], "contested"),
                vec![(bm.frm as usize, bm.to as usize, "defend", "fat")],
            );
        }
    }
    if m.king_attacks.len() >= 3 && m.shield.len() <= 1 {
        add(
            "Your king is exposed".into(),
            "Trade queens, bring a defender, keep the pawn shield; counter in the centre.",
            "seirawan",
            zmap(&m.king_attacks, "danger"),
            vec![],
        );
    }
    if t.king_attacks.len() >= 3 && t.shield.len() <= 1 {
        add(
            "Attack their king".into(),
            "Outnumber the defenders and open a line before you sacrifice.",
            "seirawan",
            zmap(&t.king_attacks, "safe"),
            vec![],
        );
    }
    let diff = m.material - t.material;
    if fs.phase != "opening" && diff >= 1 && m.hanging.is_empty() {
        add(
            "Ahead: trade pieces, not pawns".into(),
            "Simplify into an endgame; king safe and nothing loose first.",
            "seirawan",
            Zones::new(),
            vec![],
        );
    }
    if fs.phase != "opening" && diff <= -1 && t.hanging.is_empty() {
        add(
            "Behind: keep pieces on".into(),
            "Avoid trades, seek activity and threats; opposite bishops or one-wing pawns can hold.",
            "seirawan",
            Zones::new(),
            vec![],
        );
    }
    if (fs.phase == "opening" && !m.undeveloped.is_empty()) || (!endgame && m.undeveloped.len() >= t.undeveloped.len() + 2) {
        add(
            format!("Develop your minor piece{}", plural(m.undeveloped.len(), "", "s")),
            "Knights and bishops out, one move each, before queen raids or pawn grabs.",
            "seirawan",
            zmap(&m.undeveloped, "danger"),
            vec![],
        );
    }
    if !endgame && t.undeveloped.len() >= m.undeveloped.len() + 2 {
        add(
            "Use your lead in development".into(),
            "Open the centre now, while their pieces are still at home.",
            "seirawan",
            zmap(&t.undeveloped, "safe"),
            vec![],
        );
    }
    if fs.phase == "opening" && t.centre.len() > m.centre.len() {
        let mut z = zmap(&m.centre, "own");
        put(&mut z, &t.centre, "opp");
        add(
            "Contest the centre".into(),
            "Aim pawns and pieces at d4, e4, d5 and e5, and back the centre with pieces.",
            "seirawan",
            z,
            vec![],
        );
    }
    if !t.isolated.is_empty() || !t.backward.is_empty() {
        let tg = [t.isolated.clone(), t.backward.clone()].concat();
        add(
            format!("Target their weak pawn{} on {}", plural(tg.len(), "", "s"), sqs(&tg)),
            "Blockade it, trade pieces, hit it with rooks.",
            "silman",
            zmap(&tg, "safe"),
            vec![],
        );
    }
    if !endgame && !m.isolated.is_empty() {
        add(
            format!("Your isolated pawn{} on {}", plural(m.isolated.len(), "", "s"), sqs(&m.isolated)),
            "Play actively on the open lines or push it to trade it off; avoid piece trades.",
            "silman",
            zmap(&m.isolated, "danger"),
            vec![],
        );
    }
    if !m.passed.is_empty() {
        add(
            format!("Push the passed pawn{} on {}", plural(m.passed.len(), "", "s"), sqs(&m.passed)),
            "Rook behind it, king beside it in the endgame; escort it, do not rush it.",
            if endgame { "endings" } else { "seirawan" },
            zmap(&m.passed, "own"),
            vec![],
        );
    }
    if !t.passed.is_empty() {
        add(
            format!("Blockade their passed pawn{} on {}", plural(t.passed.len(), "", "s"), sqs(&t.passed)),
            "Blockade the square in front, best with a knight.",
            "silman",
            zmap(&t.passed, "opp"),
            vec![],
        );
    }
    if fs.phase != "opening" {
        let on_wing = |p: usize, w: usize| usize::from(p & 7 >= 4) == w;
        if let Some(w) = (0..2).find(|&w| m.wings[w] > t.wings[w] && t.wings[w] > 0 && !m.passed.iter().any(|&p| on_wing(p, w))) {
            let own: Vec<usize> = pieces(b, me, Some(Kind::P)).into_iter().filter(|&p| on_wing(p, w)).collect();
            add(
                "Pawn majority: make a passed pawn".into(),
                &format!("Advance the {}-file pawns together, candidate first; mind your king's shelter.", if w == 0 { "a-d" } else { "e-h" }),
                if endgame { "endings" } else { "silman" },
                zmap(&own, "own"),
                vec![],
            );
        }
    }
    if endgame {
        let z = m.king.map(|k| zmap(&[k], "own")).unwrap_or_default();
        add(
            "Activate your king".into(),
            "Centralise it and march on the pawns; with queens on, mind mating nets.",
            "endings",
            z,
            vec![],
        );
        let (mo, to_) = (officers(b, me), officers(b, me.opp()));
        let pawns = count(me, Kind::P) + count(me.opp(), Kind::P);
        let (mb, tb) = (pieces(b, me, Some(Kind::B)), pieces(b, me.opp(), Some(Kind::B)));
        let opposite = mb.len() == 1 && tb.len() == 1 && light(mb[0]) != light(tb[0]);
        if mo.len() == 1 && to_.len() == 1 && pawns > 0 && !(opposite && mo == mb) {
            add(
                "Count before a pawn ending".into(),
                "One trade gives a pawn ending: count the race exactly, or keep the piece.",
                "endings",
                zmap(&[mo[0], to_[0]], "contested"),
                vec![],
            );
        }
        let no_others = [Kind::N, Kind::Q].iter().all(|&k| count(me, k) + count(me.opp(), k) == 0);
        if opposite && no_others {
            add(
                "Bishops on opposite colours".into(),
                "Drawish: ahead, keep pieces and play on two wings; behind, trade down.",
                "endings",
                zmap(&[mb[0], tb[0]], "contested"),
                vec![],
            );
        }
        let rooks_only = [Kind::N, Kind::B, Kind::Q].iter().all(|&k| count(me, k) + count(me.opp(), k) == 0);
        if rooks_only && count(me, Kind::R) > 0 && count(me.opp(), Kind::R) > 0 {
            add(
                "Keep your rook active".into(),
                "Attack pawns, cut off their king, check from behind; never passive.",
                "endings",
                zmap(&pieces(b, me, Some(Kind::R)), "own"),
                vec![],
            );
        }
    }
    let rooks = pieces(b, me, Some(Kind::R));
    let free_files: Vec<usize> = m.open_files.iter().chain(m.half_open.iter()).copied().filter(|&fl| !rooks.iter().any(|&i| (i & 7) == fl)).collect();
    if !rooks.is_empty() && !free_files.is_empty() && fs.phase != "opening" {
        let two: Vec<usize> = free_files.iter().copied().take(2).collect();
        let letters = two.iter().map(|&f| FILE_LETTERS[f..f + 1].to_string()).collect::<Vec<_>>().join("/");
        let mut z = Zones::new();
        for &fl in &two {
            for r in 0..8 {
                z.insert(r * 8 + fl, "own");
            }
        }
        add(
            format!("Rook to the {letters}-file"),
            "Take the open file, then aim for the seventh rank.",
            "seirawan",
            z,
            vec![],
        );
    }
    let posts: Vec<usize> = m.outposts.iter().copied().filter(|&s| b[s].is_none()).collect();
    let knights = pieces(b, me, Some(Kind::N));
    if !posts.is_empty() && !knights.is_empty() && m.knights_on_posts.is_empty() {
        let three: Vec<usize> = posts.iter().copied().take(3).collect();
        add(
            format!("Knight to an outpost ({})", sqs(&three)),
            "Plant a knight there: pawn-guarded, out of reach of their pawns.",
            "seirawan",
            zmap(&three, "own"),
            vec![],
        );
    }
    if !t.knights_on_posts.is_empty() {
        add(
            format!("Their knight on {}", sqs(&t.knights_on_posts)),
            "No pawn can chase it: trade it for a minor piece, or cover its squares.",
            "seirawan",
            zmap(&t.knights_on_posts, "opp"),
            vec![],
        );
    }
    if m.bishop_pair && !t.bishop_pair {
        add(
            "Open the position for your bishops".into(),
            "Open lines with pawn breaks; the bishop pair rules open positions.",
            "silman",
            Zones::new(),
            vec![],
        );
    }
    if !m.bad_bishops.is_empty() {
        add(
            format!("Your bad bishop on {}", sqs(&m.bad_bishops)),
            "Blocked by your own pawns: reroute it outside the chain, or trade it.",
            "seirawan",
            zmap(&m.bad_bishops, "danger"),
            vec![],
        );
    }
    let middlegame = fs.phase == "middlegame";
    if middlegame && m.space.len() >= t.space.len() + 4 {
        add(
            "Use your space".into(),
            "Avoid trades and prepare a pawn break on the side where you have room.",
            "silman",
            zmap(&m.space, "own"),
            vec![],
        );
    }
    if middlegame && t.space.len() >= m.space.len() + 4 {
        add(
            "Cramped: trade pieces".into(),
            "Trade pieces to free your game; break at the base of their pawn chain.",
            "silman",
            zmap(&t.space, "opp"),
            vec![],
        );
    }
    if out.is_empty() {
        out.push(Idea {
            title: "Improve your worst piece".into(),
            text: "Nothing urgent: give your worst piece a better square, and stop their plan.".into(),
            source: "aagaard",
            zones: Zones::new(),
            arrows: vec![],
        });
    }
    out.truncate(7);
    out
}

fn ideas_python(b: &Board, fs: &Features, best: Option<&Move>, threat: Option<&Move>) -> Vec<Idea> {
    let me = fs.turn;
    let (m, t) = (fs.side(me), fs.side(me.opp()));
    let mut out: Vec<Idea> = vec![];
    let mut add = |title: String, text: String, source: &'static str, zones: Zones, arrows: Vec<Arrow>| out.push(Idea { title, text, source, zones, arrows });
    let names = |l: &[usize]| l.iter().map(|&i| name(b[i].unwrap().kind)).collect::<Vec<_>>().join(", ");
    if let Some(th) = threat {
        let piece = b[th.frm as usize].map(|p| name(p.kind)).unwrap_or("a piece");
        let (f, to) = (sqname(th.frm as usize), sqname(th.to as usize));
        add(
            format!("Their threat: {f}{to}"),
            format!("If it were their move they would play {piece} from {f} to {to}. Before your own plan, ask what their last move wants: parry it, or make a bigger threat of your own."),
            "academy",
            zmap(&[th.to as usize], "danger"),
            vec![(th.frm as usize, th.to as usize, "capture", "fat")],
        );
    }
    if !m.hanging.is_empty() {
        add(format!("Save the {} on {}", names(&m.hanging), sqs(&m.hanging)), "Attacked and not defended enough. Move it, defend it, or trade it off first.".into(), "soltis", zmap(&m.hanging, "danger"), vec![]);
    }
    if !t.hanging.is_empty() {
        add(format!("Their {} on {} is loose", names(&t.hanging), sqs(&t.hanging)), "Look at captures and threats first: a loose piece is the first target.".into(), "soltis", zmap(&t.hanging, "safe"), vec![]);
    }
    if let Some(bm) = best {
        if bm.kind == MoveKind::SelfCap {
            let victim = b[bm.to as usize].map(|p| name(p.kind)).unwrap_or("piece");
            add(
                "A self-capture is best here".into(),
                format!("The engine's best move takes your own {victim} on {}. Kramnik chess allows it: it opens a line, frees a square or lets the king out.", sqname(bm.to as usize)),
                "kramnik",
                zmap(&[bm.to as usize], "contested"),
                vec![(bm.frm as usize, bm.to as usize, "defend", "fat")],
            );
        }
    }
    if m.king_attacks.len() >= 3 && m.shield.len() <= 1 {
        add("Your king is exposed".into(), format!("{} squares round your king are under attack and few pawns cover it. Bring a defender back, or trade their most active attacker.", m.king_attacks.len()), "seirawan", zmap(&m.king_attacks, "danger"), vec![]);
    }
    if t.king_attacks.len() >= 3 && t.shield.len() <= 1 {
        add("Attack their king".into(), format!("Their king has {} attacked squares round it and a thin shield. An attack needs more attackers than there are defenders: bring another piece.", t.king_attacks.len()), "seirawan", zmap(&t.king_attacks, "safe"), vec![]);
    }
    if fs.phase == "opening" && !m.undeveloped.is_empty() {
        add(
            "Develop".into(),
            format!("{} minor piece{} still at home ({}). Develop knights and bishops toward the centre before going after anything; one move per piece.", m.undeveloped.len(), plural(m.undeveloped.len(), "", "s"), sqs(&m.undeveloped)),
            "seirawan",
            zmap(&m.undeveloped, "danger"),
            vec![],
        );
    }
    if !t.isolated.is_empty() || !t.backward.is_empty() {
        let tg = [t.isolated.clone(), t.backward.clone()].concat();
        add(
            format!("Target their weak pawn{} on {}", plural(tg.len(), "", "s"), sqs(&tg)),
            "A pawn no other pawn can defend must be guarded by pieces. Fix it, blockade the square in front with a knight, then pile up on it.".into(),
            "silman",
            zmap(&tg, "safe"),
            vec![],
        );
    }
    if !m.passed.is_empty() {
        add(
            format!("Push the passed pawn{} on {}", plural(m.passed.len(), "", "s"), sqs(&m.passed)),
            "Passed pawns must be pushed; a rook belongs behind it, and in the endgame the king escorts it.".into(),
            if fs.phase == "endgame" { "endings" } else { "seirawan" },
            zmap(&m.passed, "own"),
            vec![],
        );
    }
    if !t.passed.is_empty() {
        add(format!("Blockade their passed pawn{} on {}", plural(t.passed.len(), "", "s"), sqs(&t.passed)), "Stop it on the square in front, best with a knight, then attack it.".into(), "silman", zmap(&t.passed, "opp"), vec![]);
    }
    let rooks = pieces(b, me, Some(Kind::R));
    let free_files: Vec<usize> = m.open_files.iter().chain(m.half_open.iter()).copied().filter(|&fl| !rooks.iter().any(|&i| (i & 7) == fl)).collect();
    if !rooks.is_empty() && !free_files.is_empty() && fs.phase != "opening" {
        let two: Vec<usize> = free_files.iter().copied().take(2).collect();
        let letters = two.iter().map(|&f| FILE_LETTERS[f..f + 1].to_string()).collect::<Vec<_>>().join("/");
        let mut z = Zones::new();
        for &fl in &two {
            for r in 0..8 {
                z.insert(r * 8 + fl, "own");
            }
        }
        add(format!("Rook to the {letters}-file"), "An open or half-open file is the rook's road into their camp, and the seventh rank is its target.".into(), "seirawan", z, vec![]);
    }
    let posts: Vec<usize> = m.outposts.iter().copied().filter(|&s| b[s].is_none()).collect();
    let knights = pieces(b, me, Some(Kind::N));
    if !posts.is_empty() && !knights.is_empty() && m.knights_on_posts.is_empty() {
        let three: Vec<usize> = posts.iter().copied().take(3).collect();
        add(format!("Knight to an outpost ({})", sqs(&three)), "A square no enemy pawn can attack, guarded by your pawn, is a permanent home for a knight.".into(), "seirawan", zmap(&three, "own"), vec![]);
    }
    if m.bishop_pair && !t.bishop_pair {
        add("Open the position for your bishops".into(), "You have the two bishops: they want open lines, so open the position with pawn breaks and avoid locking the centre.".into(), "silman", Zones::new(), vec![]);
    }
    if !m.bad_bishops.is_empty() {
        add(format!("Your bad bishop on {}", sqs(&m.bad_bishops)), "Your pawns stand on its colour. Trade it, bring it outside the pawn chain, or move pawns to the other colour.".into(), "seirawan", zmap(&m.bad_bishops, "danger"), vec![]);
    }
    if fs.phase == "endgame" {
        let z = m.king.map(|k| zmap(&[k], "own")).unwrap_or_default();
        add("Activate your king".into(), "In the endgame the king is a strong piece: bring it to the centre, toward the pawns.".into(), "endings", z, vec![]);
    }
    if m.space.len() >= t.space.len() + 4 {
        add("Use your space".into(), "You control more of their half. Keep pieces on the board (the side with less room suffers from trades less), and prepare a break where you have most room.".into(), "silman", zmap(&m.space, "own"), vec![]);
    }
    if out.is_empty() {
        out.push(Idea {
            title: "Improve your worst piece".into(),
            text: "No urgent matter: find the piece that does least and give it a better square. Ask too what the opponent wants to do next (prophylaxis).".into(),
            source: "aagaard",
            zones: Zones::new(),
            arrows: vec![],
        });
    }
    out.truncate(7);
    out
}

pub fn fen(b: &Board, turn: Color, ep: Option<u8>) -> String {
    to_fen(b, turn, ep, 0, 1)
}

pub fn move_of(b: &Board, turn: Color, ep: Option<u8>, uci: &str) -> Option<Move> {
    let u = uci.as_bytes();
    if u.len() < 4 || !(b'a'..=b'h').contains(&u[0]) || !(b'a'..=b'h').contains(&u[2]) || !(b'1'..=b'8').contains(&u[1]) || !(b'1'..=b'8').contains(&u[3]) {
        return None;
    }
    let frm = (8 - (u[1] - b'0') as usize) * 8 + (u[0] - b'a') as usize;
    let to = (8 - (u[3] - b'0') as usize) * 8 + (u[2] - b'a') as usize;
    let promo = u.get(4).map(|&c| c as char);
    legal_moves(b, turn, ep).into_iter().find(|m| m.frm as usize == frm && m.to as usize == to && m.promo.map(|k| k.ch()) == promo)
}

impl Idea {
    pub fn to_json(&self) -> Value {
        json!([self.title, self.text, self.source, zones_json(&self.zones), self.arrows.iter().map(|a| json!([a.0, a.1, a.2, a.3])).collect::<Vec<_>>()])
    }
}

pub fn zones_json(z: &Zones) -> Value {
    let mut v: Vec<(usize, &str)> = z.iter().map(|(s, k)| (*s, *k)).collect();
    v.sort();
    Value::Array(v.into_iter().map(|(s, k)| json!([s, k])).collect())
}
