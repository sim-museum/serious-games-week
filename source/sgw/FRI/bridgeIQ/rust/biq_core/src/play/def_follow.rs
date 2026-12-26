// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::{BoardState, Card, Seat, NOTRUMP};
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};

pub const RK: &[u8; 13] = b"AKQJT98765432";
pub const ORDER: &[u8; 4] = b"NESW";
const EPS: f64 = 1e-9;

type R<T> = Result<T, String>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Nm(pub u8, pub u8);

impl Nm {
    pub fn parse(s: &str) -> R<Nm> {
        let b = s.as_bytes();
        if b.len() != 2 {
            return Err(format!("bad card name {:?}", s));
        }
        Ok(Nm(b[0], b[1]))
    }
    pub fn to_s(self) -> String {
        format!("{}{}", self.0 as char, self.1 as char)
    }
}

pub fn nxt(s: u8, k: i64) -> R<u8> {
    let i = ORDER.iter().position(|&x| x == s).ok_or("substring not found")?;
    Ok(ORDER[((i as i64 + k).rem_euclid(4)) as usize])
}

pub fn rk(c: Nm) -> R<i64> {
    RK.iter().position(|&x| x == c.1).map(|i| i as i64).ok_or_else(|| "substring not found".to_string())
}

pub fn winner_idx(trick: &[Nm], trump: Option<u8>) -> R<usize> {
    let mut b = 0usize;
    for i in 1..trick.len() {
        let (a, w) = (trick[i], trick[b]);
        if a.0 == w.0 {
            if rk(a)? < rk(w)? {
                b = i;
            }
        } else if trump.is_some() && Some(a.0) == trump {
            b = i;
        }
    }
    Ok(b)
}

pub fn beats(c: Nm, w: Nm, trump: Option<u8>) -> R<bool> {
    if c.0 == w.0 {
        return Ok(rk(c)? < rk(w)?);
    }
    Ok(trump.is_some() && Some(c.0) == trump && Some(w.0) != trump)
}

pub fn classes(cards: &[Nm], suit: u8, mine_all: &HashSet<Nm>, gone: &HashSet<Nm>, cur: &HashSet<Nm>) -> R<Vec<Vec<Nm>>> {
    let mut cs: Vec<(i64, Nm)> = Vec::new();
    for &c in cards.iter().filter(|c| c.0 == suit) {
        cs.push((rk(c)?, c));
    }
    cs.sort_by_key(|x| x.0);
    let mut out: Vec<Vec<Nm>> = Vec::new();
    for (rc, c) in cs {
        if let Some(last) = out.last() {
            let prev = *last.last().unwrap();
            let rp = rk(prev)?;
            let mut all = true;
            let mut r = rp + 1;
            while r < rc {
                let x = Nm(suit, RK[r as usize]);
                if !((gone.contains(&x) && !cur.contains(&x)) || mine_all.contains(&x)) {
                    all = false;
                    break;
                }
                r += 1;
            }
            if all {
                out.last_mut().unwrap().push(c);
                continue;
            }
        }
        out.push(vec![c]);
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Feat {
    pub type_: String,
    pub strain: String,
    pub pos: i64,
    pub lrole: String,
    pub pw: bool,
    pub t1: bool,
    pub tno: i64,
    pub dummy_before: bool,
    pub trump_led: bool,
    pub hon_led: bool,
    pub dummy_after: bool,
    pub dummy_can_top: Option<bool>,
    pub n_classes: Option<i64>,
    pub my_len: Option<i64>,
    pub avail: Vec<String>,
    pub mine: Vec<Nm>,
    pub psuits: Vec<u8>,
}

pub type Kinds = HashMap<Nm, String>;

#[allow(clippy::too_many_arguments)]
pub fn analyse_core(me: u8, decl: u8, trump: Option<u8>, leader: u8, trick: &[Nm], tricks: &[(u8, Vec<Nm>)], mine: &[Nm], dum: &[Nm]) -> R<(Feat, Kinds)> {
    let dummy = nxt(decl, 2)?;
    let partner = nxt(me, 2)?;
    let pos = trick.len();
    let first = *trick.first().ok_or("string index out of range")?;
    let led = first.0;
    let gone: HashSet<Nm> = tricks.iter().flat_map(|(_, cs)| cs.iter().cloned()).collect();
    let cur: HashSet<Nm> = trick.iter().cloned().collect();
    let mut legal: Vec<Nm> = mine.iter().cloned().filter(|c| c.0 == led).collect();
    if legal.is_empty() {
        legal = mine.to_vec();
    }
    let wi = winner_idx(trick, trump)?;
    let wcard = trick[wi];
    let wseat = nxt(leader, wi as i64)?;
    let mut seats_played = Vec::new();
    for k in 0..pos {
        seats_played.push(nxt(leader, k as i64)?);
    }
    let dummy_before = seats_played.contains(&dummy);
    let lrole = if leader == partner {
        "partner"
    } else if leader == dummy {
        "dummy"
    } else {
        "decl"
    };
    let follow = mine.iter().any(|c| c.0 == led);
    let has_trump = trump.is_some() && mine.iter().any(|c| Some(c.0) == trump);
    let dtype = if follow {
        match pos {
            1 => "2nd",
            2 => "3rd",
            3 => "4th",
            _ => return Err(format!("KeyError: {}", pos)),
        }
    } else if has_trump && Some(led) != trump {
        "ruffdisc"
    } else {
        "disc"
    };
    let tno = tricks.len() as i64 + 1;
    let mut f = Feat {
        type_: dtype.to_string(),
        strain: if trump.is_none() { "NT" } else { "suit" }.to_string(),
        pos: pos as i64,
        lrole: lrole.to_string(),
        pw: wseat == partner,
        t1: tno == 1,
        tno,
        dummy_before,
        trump_led: trump.is_some() && Some(led) == trump,
        hon_led: rk(first)? <= 4 && leader != partner,
        dummy_after: false,
        dummy_can_top: None,
        n_classes: None,
        my_len: None,
        avail: vec![],
        mine: vec![],
        psuits: vec![],
    };
    let mut psuits: Vec<u8> = Vec::new();
    let mut dsuits: Vec<u8> = Vec::new();
    for (ldr, cs) in tricks {
        let s0 = cs.first().ok_or("list index out of range")?.0;
        if *ldr == partner {
            psuits.push(s0);
        } else if *ldr == decl || *ldr == dummy {
            dsuits.push(s0);
        }
    }
    if leader == partner {
        psuits.push(led);
    } else if leader == decl || leader == dummy {
        dsuits.push(led);
    }
    let mut kinds: Kinds = HashMap::new();
    let mine_set: HashSet<Nm> = mine.iter().cloned().collect();
    let gone_cur: HashSet<Nm> = gone.union(&cur).cloned().collect();
    if follow {
        let cl = classes(&legal, led, &mine_set, &gone_cur, &cur)?;
        let mut beat: Vec<usize> = Vec::new();
        for (i, g) in cl.iter().enumerate() {
            if beats(g[0], wcard, trump)? {
                beat.push(i);
            }
        }
        let cheapest = beat.iter().cloned().max();
        let lowest = cl.len() as i64 - 1;
        for (i, g) in cl.iter().enumerate() {
            let k = if beat.contains(&i) {
                if Some(i) == cheapest { "beat_cheap" } else { "beat_high" }
            } else if i as i64 == lowest {
                "duck_low"
            } else {
                "duck_high"
            };
            for c in g {
                kinds.insert(*c, k.to_string());
            }
        }
        f.dummy_after = !dummy_before && dummy != me && pos < 3;
        let dl: Vec<Nm> = dum.iter().cloned().filter(|c| c.0 == led).collect();
        let mut top = false;
        if f.dummy_after && !dl.is_empty() && !cl.is_empty() {
            let mut best_r = i64::MAX;
            for c in &dl {
                best_r = best_r.min(rk(*c)?);
            }
            top = best_r < rk(cl[0][0])?;
        }
        f.dummy_can_top = Some(top);
        f.n_classes = Some(cl.len() as i64);
        f.my_len = Some(mine.iter().filter(|c| c.0 == led).count() as i64);
    } else {
        let mylen = |s: u8| mine.iter().filter(|c| c.0 == s).count() as i64;
        let dlen = |s: u8| dum.iter().filter(|c| c.0 == s).count() as i64;
        let dcat = |s: u8| -> R<&'static str> {
            if psuits.contains(&s) {
                return Ok("P");
            }
            if dlen(s) >= 2 && mylen(s) == dlen(s) {
                return Ok("brk");
            }
            let mut hs: Vec<i64> = Vec::new();
            for c in mine.iter().filter(|c| c.0 == s) {
                let r = rk(*c)?;
                if r <= 3 {
                    hs.push(r);
                }
            }
            if let Some(m) = hs.iter().min() {
                if mylen(s) - 1 <= *m {
                    return Ok("ung");
                }
            }
            if dsuits.contains(&s) {
                return Ok("D");
            }
            Ok("free")
        };
        if dtype == "ruffdisc" {
            let tr = trump.unwrap();
            let tcl = classes(&legal, tr, &mine_set, &gone_cur, &cur)?;
            let mut beat: Vec<usize> = Vec::new();
            for (i, g) in tcl.iter().enumerate() {
                if beats(g[0], wcard, trump)? {
                    beat.push(i);
                }
            }
            let cheapest = beat.iter().cloned().max();
            for (i, g) in tcl.iter().enumerate() {
                let k = if beat.contains(&i) {
                    if Some(i) == cheapest { "ruff" } else { "ruff_high" }
                } else {
                    "underruff"
                };
                for c in g {
                    kinds.insert(*c, k.to_string());
                }
            }
        }
        for c in &legal {
            if !kinds.contains_key(c) {
                kinds.insert(*c, format!("disc:{}", dcat(c.0)?));
            }
        }
        f.dummy_after = !dummy_before && dummy != me;
    }
    let mut avail: Vec<String> = kinds.values().cloned().collect::<HashSet<_>>().into_iter().collect();
    avail.sort();
    f.avail = avail;
    f.mine = mine.to_vec();
    let mut ps: Vec<u8> = psuits.into_iter().collect::<HashSet<_>>().into_iter().collect();
    ps.sort();
    f.psuits = ps;
    Ok((f, kinds))
}

pub fn keys(f: &Feat) -> R<Vec<String>> {
    let (t, st) = (f.type_.as_str(), f.strain.as_str());
    let k1 = format!("{}|{}", t, st);
    let (k2, k3);
    if t == "2nd" || t == "3rd" || t == "4th" {
        k2 = format!("{}|lead:{}|pw:{}|honled:{}|tl:{}", k1, f.lrole, f.pw as i32, f.hon_led as i32, f.trump_led as i32);
        let dtop = f.dummy_can_top.ok_or("KeyError: 'dummy_can_top'")?;
        k3 = format!("{}|t1:{}|dafter:{}|dtop:{}|avail:{}", k2, f.t1 as i32, f.dummy_after as i32, dtop as i32, f.avail.join(","));
    } else {
        k2 = format!("{}|dafter:{}|avail:{}", k1, f.dummy_after as i32, f.avail.join(","));
        k3 = format!("{}|t:{}", k2, if f.tno <= 6 { "early" } else { "late" });
    }
    Ok(vec![k1, k2, k3])
}

pub fn name_of(c: Card) -> Nm {
    Nm(b"SHDC"[c.suit as usize], RK[c.rank as usize])
}

pub fn analyse_board(b: &BoardState, seat: Seat, trick: &[Card]) -> R<(Feat, Kinds)> {
    let contract = b.contract.as_ref().ok_or("'NoneType' object has no attribute 'declarer'")?;
    let decl = ORDER[contract.declarer as usize];
    let trump = if contract.suit == NOTRUMP { None } else { Some(b"SHDC"[contract.suit as usize]) };
    let me = ORDER[seat as usize];
    let leader = ORDER[((seat as i64 - trick.len() as i64).rem_euclid(4)) as usize];
    let tricks: Vec<(u8, Vec<Nm>)> = b.tricks.iter().map(|t| (ORDER[t.leader as usize], t.cards.iter().map(|&c| name_of(c)).collect())).collect();
    let mine: Vec<Nm> = b.hand(seat).ok_or("KeyError: seat")?.cards.iter().map(|&c| name_of(c)).collect();
    let dseat = (contract.declarer + 2) & 3;
    let dum: Vec<Nm> = match b.hand(dseat) {
        Some(h) if dseat != seat => h.cards.iter().map(|&c| name_of(c)).collect(),
        _ => vec![],
    };
    let tnames: Vec<Nm> = trick.iter().map(|&c| name_of(c)).collect();
    analyse_core(me, decl, trump, leader, &tnames, &tricks, &mine, &dum)
}

pub type Avg = Vec<(Nm, f64)>;

fn avg_get(avg: &Avg, c: Nm) -> R<f64> {
    avg.iter().find(|(n, _)| *n == c).map(|x| x.1).ok_or_else(|| "KeyError".to_string())
}

fn avg_max(avg: &Avg) -> R<f64> {
    let mut it = avg.iter();
    let mut best = it.next().ok_or("max() iterable argument is empty")?.1;
    for (_, v) in it {
        if *v > best {
            best = *v;
        }
    }
    Ok(best)
}

fn kind_of<'a>(kinds: &'a Kinds, c: Nm) -> &'a str {
    kinds.get(&c).map(|s| s.as_str()).unwrap_or("")
}

fn is_beat_kind(k: &str) -> bool {
    k == "beat_cheap" || k == "ruff"
}

fn cheap_order(c: Nm, avg: &Avg, kinds: &Kinds) -> R<(f64, bool, i64)> {
    Ok((avg_get(avg, c)?, is_beat_kind(kind_of(kinds, c)), rk(c)?))
}

fn tuple_gt(a: &(f64, bool, i64), b: &(f64, bool, i64)) -> bool {
    if a.0 != b.0 {
        return a.0 > b.0;
    }
    if a.1 != b.1 {
        return a.1 > b.1;
    }
    a.2 > b.2
}

pub fn beats_now(k: &str) -> bool {
    k.starts_with("beat") || k == "ruff" || k == "ruff_high"
}

pub fn tie_beat(_f: &Feat, kinds: &Kinds, avg: &Avg, pick: Nm) -> R<Option<Nm>> {
    if beats_now(kind_of(kinds, pick)) {
        return Ok(None);
    }
    let best = avg_max(avg)?;
    let cands: Vec<Nm> = avg.iter().filter(|(c, v)| beats_now(kind_of(kinds, *c)) && *v >= best - EPS).map(|x| x.0).collect();
    let mut chosen: Option<(Nm, (f64, bool, i64))> = None;
    for c in cands {
        let k = cheap_order(c, avg, kinds)?;
        match &chosen {
            Some((_, bk)) if !tuple_gt(&k, bk) => {}
            _ => chosen = Some((c, k)),
        }
    }
    Ok(chosen.map(|x| x.0))
}

pub fn third_tie(f: &Feat, kinds: &Kinds, avg: &Avg, pick: Nm) -> R<Option<Nm>> {
    if f.type_ == "3rd" || (f.type_ == "ruffdisc" && f.pos == 2 && f.lrole == "partner" && !f.pw) {
        return tie_beat(f, kinds, avg, pick);
    }
    Ok(None)
}

pub fn fourth_tie(f: &Feat, kinds: &Kinds, avg: &Avg, pick: Nm) -> R<Option<Nm>> {
    if f.type_ == "4th" && !f.pw {
        return tie_beat(f, kinds, avg, pick);
    }
    Ok(None)
}

static KEEP_PSUIT_MARGIN: LazyLock<f64> = LazyLock::new(|| match std::env::var("BIQ_DEF_F_DISC_MARGIN") {
    Ok(s) => s.trim().parse::<f64>().unwrap_or(0.15),
    Err(_) => 0.15,
});

pub fn disc_margin() -> f64 {
    *KEEP_PSUIT_MARGIN
}

fn best_by_avg_rank(cands: &[Nm], avg: &Avg) -> R<Option<Nm>> {
    let mut chosen: Option<(Nm, (f64, i64))> = None;
    for &c in cands {
        let k = (avg_get(avg, c)?, rk(c)?);
        let gt = |a: &(f64, i64), b: &(f64, i64)| if a.0 != b.0 { a.0 > b.0 } else { a.1 > b.1 };
        match &chosen {
            Some((_, bk)) if !gt(&k, bk) => {}
            _ => chosen = Some((c, k)),
        }
    }
    Ok(chosen.map(|x| x.0))
}

pub fn keep_psuit(f: &Feat, kinds: &Kinds, avg: &Avg, pick: Nm) -> R<Option<Nm>> {
    if !(f.type_ == "disc" || f.type_ == "ruffdisc") || kind_of(kinds, pick) != "disc:P" {
        return Ok(None);
    }
    for c in &f.mine {
        if c.0 == pick.0 && rk(*c)? <= 3 {
            return Ok(None);
        }
    }
    let best = avg_max(avg)?;
    let cands: Vec<Nm> = avg
        .iter()
        .filter(|(c, v)| kind_of(kinds, *c).starts_with("disc:") && kinds[c] != "disc:P" && *v >= best - *KEEP_PSUIT_MARGIN - EPS)
        .map(|x| x.0)
        .collect();
    if cands.is_empty() {
        return Ok(None);
    }
    best_by_avg_rank(&cands, avg)
}

pub fn parity_suit(f: &Feat, kinds: &Kinds, avg: &Avg, pick: Nm) -> R<Option<Nm>> {
    if f.type_ != "disc" || f.strain != "suit" || f.dummy_after {
        return Ok(None);
    }
    let want: Vec<&str> = vec!["disc:P", "disc:brk"];
    let have: Vec<&str> = f.avail.iter().map(|s| s.as_str()).collect::<HashSet<_>>().into_iter().collect();
    let have_set: HashSet<&str> = have.into_iter().collect();
    let want_set: HashSet<&str> = want.into_iter().collect();
    if have_set != want_set || kind_of(kinds, pick) != "disc:brk" {
        return Ok(None);
    }
    let best = avg_max(avg)?;
    let cands: Vec<Nm> = avg.iter().filter(|(c, v)| kinds.get(c).map(|s| s.as_str()) == Some("disc:P") && *v >= best - *KEEP_PSUIT_MARGIN - EPS).map(|x| x.0).collect();
    if cands.is_empty() {
        return Ok(None);
    }
    best_by_avg_rank(&cands, avg)
}

type RuleFn = fn(&Feat, &Kinds, &Avg, Nm) -> R<Option<Nm>>;

pub const RULES: [(&str, &str, RuleFn, &str); 4] = [
    ("third_tie", "BIQ_DEF_F_THIRD_TIE", third_tie, "1"),
    ("fourth_tie", "BIQ_DEF_F_FOURTH_TIE", fourth_tie, "1"),
    ("keep_psuit", "BIQ_DEF_F_KEEP_PSUIT", keep_psuit, "0"),
    ("parity_suit", "BIQ_DEF_F_PARITY_SUIT", parity_suit, "0"),
];

static ENABLED: LazyLock<Mutex<HashMap<&'static str, bool>>> = LazyLock::new(|| {
    Mutex::new(RULES.iter().map(|(n, e, _, d)| (*n, std::env::var(e).unwrap_or_else(|_| d.to_string()) == "1")).collect())
});

pub fn is_rule_enabled(name: &str) -> bool {
    ENABLED.lock().unwrap().get(name).cloned().unwrap_or(false)
}

pub fn set_rule_enabled(name: &str, on: bool) -> R<()> {
    let mut g = ENABLED.lock().unwrap();
    match RULES.iter().find(|r| r.0 == name) {
        Some(r) => {
            g.insert(r.0, on);
            Ok(())
        }
        None => Err(format!("unknown rule {}", name)),
    }
}

pub fn any_on() -> bool {
    ENABLED.lock().unwrap().values().any(|&v| v)
}

pub fn apply_rules(f: &Feat, kinds: &Kinds, avg: &Avg, pick: Nm, names: Option<&[String]>) -> R<Option<(Nm, &'static str)>> {
    for (name, _, func, _) in RULES.iter() {
        match names {
            None => {
                if !is_rule_enabled(name) {
                    continue;
                }
            }
            Some(ns) => {
                if !ns.iter().any(|n| n == name) {
                    continue;
                }
            }
        }
        if let Some(c) = func(f, kinds, avg, pick)? {
            if c != pick && kinds.contains_key(&c) {
                return Ok(Some((c, name)));
            }
        }
    }
    Ok(None)
}

pub fn rule_pick(b: &BoardState, seat: Seat, trick: &[Card], avg: &[(u8, f64)], pick: Card, only: Option<&str>) -> R<Option<(u8, &'static str)>> {
    let (f, kinds) = match analyse_board(b, seat, trick) {
        Ok(x) => x,
        Err(_) => return Ok(None),
    };
    let avg_n: Avg = avg.iter().map(|&(c, v)| (name_of(Card::from_code52(c)), v)).collect();
    let names: Option<Vec<String>> = only.map(|o| vec![o.to_string()]);
    match apply_rules(&f, &kinds, &avg_n, name_of(pick), names.as_deref())? {
        None => Ok(None),
        Some((c, name)) => {
            let si = b"SHDC".iter().position(|&x| x == c.0).unwrap() as u8;
            let ri = RK.iter().position(|&x| x == c.1).unwrap() as u8;
            Ok(Some((si * 13 + ri, name)))
        }
    }
}
