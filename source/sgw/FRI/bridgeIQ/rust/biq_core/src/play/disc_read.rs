// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::{BoardState, Card, Hand, Seat, Suit};
use crate::play::decl_infer::{self, PubInfo};
use crate::play::learned_infer::{npz_get, py_strip, read_npz, seat_types};
use crate::play::{native_lead, signals};
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

type R<T> = Result<T, String>;

const HON: i64 = 3;

pub fn py_float(s: &str) -> Option<f64> {
    let t = py_strip(s);
    if t.is_empty() {
        return None;
    }
    let mut u = String::new();
    let cs: Vec<char> = t.chars().collect();
    for (i, &c) in cs.iter().enumerate() {
        if c == '_' {
            let ok = i > 0 && i + 1 < cs.len() && cs[i - 1].is_ascii_digit() && cs[i + 1].is_ascii_digit();
            if !ok {
                return None;
            }
        } else {
            u.push(c);
        }
    }
    let low = u.to_lowercase();
    let body = low.trim_start_matches(['+', '-']);
    if body.starts_with("inf") || body.starts_with("nan") {
        if !matches!(body, "inf" | "infinity" | "nan") {
            return None;
        }
    } else if !body.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | '+' | '-')) || body.is_empty() {
        return None;
    }
    u.parse::<f64>().ok()
}

fn env_f(env: &str, default: &str) -> f64 {
    match std::env::var(env) {
        Ok(v) => py_float(&v).unwrap_or_else(|| py_float(default).unwrap()),
        Err(_) => py_float(default).unwrap(),
    }
}

#[derive(Clone, Debug)]
pub struct Cfg {
    pub mode: String,
    pub alpha: f64,
}

#[derive(Clone, Debug)]
pub struct Consts {
    pub w_hi: f64,
    pub w_lo: f64,
    pub suit_bh: f64,
    pub suit_bl: f64,
}

struct Settings {
    cfg: Option<Cfg>,
    consts: Option<Consts>,
    file: Option<PathBuf>,
    tried: bool,
    model: Option<Arc<Weights>>,
}
static SETTINGS: Mutex<Settings> = Mutex::new(Settings { cfg: None, consts: None, file: None, tried: false, model: None });

fn default_cfg() -> Cfg {
    let m = std::env::var("BIQ_READ_DISCARDS").unwrap_or_else(|_| "off".into());
    let m = py_strip(&m).to_lowercase();
    Cfg { mode: if m.is_empty() { "off".into() } else { m }, alpha: env_f("BIQ_READ_DISC_ALPHA", "1") }
}
fn default_consts() -> Consts {
    Consts {
        w_hi: env_f("BIQ_READ_DISC_W_HI", "0.12"),
        w_lo: env_f("BIQ_READ_DISC_W_LO", "0.187"),
        suit_bh: env_f("BIQ_READ_DISC_SUIT_BH", "4.07"),
        suit_bl: env_f("BIQ_READ_DISC_SUIT_BL", "0.82"),
    }
}
fn default_file() -> PathBuf {
    match std::env::var("BIQ_DISC_MODEL_FILE") {
        Ok(p) => PathBuf::from(p),
        Err(_) => crate::play::learned_infer::root_dir().join("s25").join("disc_model.npz"),
    }
}

pub fn cfg() -> Cfg {
    SETTINGS.lock().unwrap().cfg.get_or_insert_with(default_cfg).clone()
}
pub fn set_cfg(mode: Option<&str>, alpha: Option<f64>) {
    let mut s = SETTINGS.lock().unwrap();
    let c = s.cfg.get_or_insert_with(default_cfg);
    if let Some(m) = mode {
        c.mode = m.to_string();
    }
    if let Some(a) = alpha {
        c.alpha = a;
    }
}
pub fn consts() -> Consts {
    SETTINGS.lock().unwrap().consts.get_or_insert_with(default_consts).clone()
}
pub fn set_consts(c: Consts) {
    SETTINGS.lock().unwrap().consts = Some(c);
}

pub type Weights = Vec<(String, Vec<f64>)>;

fn load_weights(p: &std::path::Path) -> R<Weights> {
    let z = read_npz(p)?;
    let mut out = Vec::new();
    for (k, _) in &z {
        if let Some(rest) = k.strip_prefix("w_") {
            let a = npz_get(&z, k)?;
            if a.shape.len() != 1 {
                return Err("weights must be 1-d".into());
            }
            out.push((rest.to_string(), a.f64s()?));
        }
    }
    Ok(out)
}

pub fn model() -> Option<Arc<Weights>> {
    let mut s = SETTINGS.lock().unwrap();
    if !s.tried {
        s.tried = true;
        let f = s.file.get_or_insert_with(default_file).clone();
        if f.exists() {
            s.model = load_weights(&f).ok().map(Arc::new);
        }
    }
    s.model.clone()
}

pub fn reset_model_for_test(file: Option<PathBuf>) {
    let mut s = SETTINGS.lock().unwrap();
    s.file = Some(file.unwrap_or_else(default_file));
    s.tried = false;
    s.model = None;
}

fn wget<'a>(m: &'a Weights, k: &str) -> Option<&'a Vec<f64>> {
    m.iter().find(|(n, _)| n == k).map(|(_, v)| v)
}

pub fn reader_for(ptype: &str, cfg_mode: Option<&str>) -> Option<&'static str> {
    let mode = match cfg_mode {
        Some(m) => m.to_string(),
        None => cfg().mode,
    };
    if matches!(mode.as_str(), "" | "off" | "0") {
        return None;
    }
    if ptype == "biq" && (mode == "biq" || mode == "both") {
        return Some("biq");
    }
    if ptype == "biq" && mode == "biqfit" {
        let m = model();
        return if m.as_ref().map(|m| !m.is_empty() && wget(m, "biq").is_some()).unwrap_or(false) { Some("model") } else { None };
    }
    if (ptype == "refprog" || ptype == "rival") && (mode == "model" || mode == "both") {
        let m = model();
        if let Some(m) = m {
            if !m.is_empty() && (wget(&m, ptype).is_some() || wget(&m, "refprog").is_some()) {
                return Some("model");
            }
        }
    }
    None
}

pub fn partner_type(partner: Seat) -> String {
    match seat_types().get(partner as usize) {
        Some(t) => t.to_lowercase(),
        None => "other".to_string(),
    }
}

#[derive(Clone, Debug)]
pub struct DiscRec {
    pub t: i64,
    pub card: i64,
    pub led: i64,
    pub trump: Option<i64>,
    pub before: Vec<i64>,
    pub after: Vec<i64>,
    pub pubi: PubInfo,
}

fn c52(c: &Card) -> i64 {
    c.code52() as i64
}

pub fn records(board: &BoardState, seat: Seat, declarer: Seat, trump: Option<Suit>, trick: &[Card]) -> Vec<DiscRec> {
    let partner = (seat + 2) & 3;
    let dummy = (declarer + 2) & 3;
    let t_i: Option<i64> = trump.map(|t| t as i64);
    let mut tl: Vec<(Seat, Vec<Card>)> = board.tricks.iter().filter(|t| !t.cards.is_empty() && t.cards.len() == 4).map(|t| (t.leader, t.cards.clone())).collect();
    let cur_leader = ((seat as i64 - trick.len() as i64).rem_euclid(4)) as Seat;
    if !trick.is_empty() {
        tl.push((cur_leader, trick.to_vec()));
    }
    let mut pplay: Vec<(usize, i64)> = Vec::new();
    for (i, (ld, cs)) in tl.iter().enumerate() {
        let pos = ((partner as i64 - *ld as i64).rem_euclid(4)) as usize;
        if pos < cs.len() {
            pplay.push((i, c52(&cs[pos])));
        }
    }
    let mut dummy_rem: BTreeSet<i64> = match board.hand(dummy) {
        Some(h) => h.cards.iter().map(c52).collect(),
        None => BTreeSet::new(),
    };
    for (ld, cs) in tl.iter() {
        let pos = ((dummy as i64 - *ld as i64).rem_euclid(4)) as usize;
        if pos < cs.len() {
            dummy_rem.insert(c52(&cs[pos]));
        }
    }
    let mut opp: BTreeSet<i64> = BTreeSet::new();
    for s_ in [declarer, dummy] {
        for x in native_lead::bid_suits_by_seat(&board.auction, board.dealer, s_) {
            opp.insert(x as i64);
        }
    }
    let mut me_led: BTreeSet<i64> = BTreeSet::new();
    let mut out = Vec::new();
    for (i, (ld, cs)) in tl.iter().enumerate() {
        if !cs.is_empty() && *ld == seat {
            me_led.insert(cs[0].suit as i64);
        }
        let pos = ((partner as i64 - *ld as i64).rem_euclid(4)) as usize;
        let dpos = ((dummy as i64 - *ld as i64).rem_euclid(4)) as usize;
        if 0 < pos && pos < cs.len() {
            let c = cs[pos];
            let led = cs[0].suit;
            if c.suit != led && !(trump.is_some() && Some(c.suit) == trump) {
                let mut drem = dummy_rem.clone();
                if dpos < pos {
                    drem.remove(&c52(&cs[dpos]));
                }
                out.push(DiscRec {
                    t: i as i64,
                    card: c52(&c),
                    led: led as i64,
                    trump: t_i,
                    before: cs[..pos].iter().map(c52).collect(),
                    after: pplay.iter().filter(|(j, _)| *j >= i).map(|(_, x)| *x).collect(),
                    pubi: PubInfo {
                        pl_suits: me_led.iter().cloned().collect(),
                        dummy_len: (0..4).map(|s| drem.iter().filter(|x| **x / 13 == s).count() as i64).collect(),
                        opp_suits: opp.iter().cloned().collect(),
                    },
                });
            }
        }
        if dpos < cs.len() {
            dummy_rem.remove(&c52(&cs[dpos]));
        }
    }
    out
}

fn cards_of(c52s: &[i64]) -> R<Vec<Card>> {
    c52s.iter()
        .map(|&c| if (0..52).contains(&c) { Ok(Card::from_code52(c as u8)) } else { Err("ValueError: bad card code".to_string()) })
        .collect()
}

pub fn emitter_rank(hand: &[i64], card: i64, trump: Option<i64>) -> R<(bool, bool, Option<&'static str>)> {
    let s = card.div_euclid(13);
    let mut sp: Vec<i64> = hand.iter().cloned().filter(|c| c.div_euclid(13) == s && c.rem_euclid(13) > HON + 1).collect();
    sp.sort_by_key(|c| c.rem_euclid(13));
    if sp.len() < 2 || (card != sp[0] && card != sp[sp.len() - 1]) {
        return Ok((false, true, None));
    }
    let mut b = BoardState::default();
    b.hands[0] = Some(Hand { cards: cards_of(hand)? });
    let tr: Option<Suit> = match trump {
        None => None,
        Some(t) if (0..=4).contains(&t) => Some(t as Suit),
        Some(_) => return Err("ValueError: not a valid Suit".into()),
    };
    let pick = signals::discard_signal(&cards_of(&sp)?, &b, 0, tr)?.code52() as i64;
    Ok((true, pick == card, Some(if card == sp[0] { "hi" } else { "lo" })))
}

pub fn suit_logp(hand: &[i64], card: i64, led: i64, trump: Option<i64>) -> f64 {
    let c = consts();
    let s0 = card.div_euclid(13);
    let cands: Vec<i64> = (0..4i64).filter(|&s| s != led && Some(s) != trump && hand.iter().any(|x| x.div_euclid(13) == s)).collect();
    if cands.len() <= 1 || !cands.contains(&s0) {
        return 0.0;
    }
    let mut sc: Vec<(i64, f64)> = Vec::new();
    for &s in &cands {
        let cs: Vec<i64> = hand.iter().cloned().filter(|x| x.div_euclid(13) == s).collect();
        let honless = !cs.iter().any(|x| x.rem_euclid(13) <= HON);
        sc.push((s, c.suit_bh * (honless as i64 as f64) + c.suit_bl * cs.len() as f64));
    }
    let m = pymax(&sc.iter().map(|x| x.1).collect::<Vec<_>>());
    let terms: Vec<f64> = sc.iter().map(|x| (x.1 - m).exp()).collect();
    let lse = m + decl_infer::neumaier_sum(&terms).ln();
    let v = sc.iter().find(|x| x.0 == s0).unwrap().1;
    v - lse
}

fn pymax(v: &[f64]) -> f64 {
    let mut m = v[0];
    for &x in &v[1..] {
        if x > m {
            m = x;
        }
    }
    m
}

pub fn biq_logw(rec: &DiscRec, hand: &[i64]) -> R<f64> {
    let mut lw = 0.0f64;
    let (ap, ok, d) = emitter_rank(hand, rec.card, rec.trump)?;
    let c = consts();
    if ap && !ok {
        let x = if d == Some("hi") { c.w_hi } else { c.w_lo };
        if x <= 0.0 {
            return Err("ValueError: math domain error".into());
        }
        lw += x.ln();
    }
    if c.suit_bh != 0.0 || c.suit_bl != 0.0 {
        lw += suit_logp(hand, rec.card, rec.led, rec.trump);
    }
    Ok(lw)
}

pub fn model_rows(hand: &[i64], trick: &[i64], trump: Option<i64>, pubi: &PubInfo) -> R<Vec<(i64, Vec<f64>)>> {
    let nt = trump.is_none();
    let mut sorted_hand = hand.to_vec();
    sorted_hand.sort();
    let rows = decl_infer::discard_feats(&sorted_hand, trick, trump, nt, pubi)?;
    let mut by: Vec<(i64, Vec<i64>)> = Vec::new();
    for &c in hand {
        let s = c.div_euclid(13);
        match by.iter_mut().find(|(k, _)| *k == s) {
            Some((_, v)) => v.push(c),
            None => by.push((s, vec![c])),
        }
    }
    let mut info: Vec<(i64, (Vec<i64>, bool, Option<i64>))> = Vec::new();
    for (s, cs) in &by {
        let mut sp: Vec<i64> = cs.iter().cloned().filter(|c| c.rem_euclid(13) > HON + 1).collect();
        sp.sort_by_key(|c| c.rem_euclid(13));
        let hon = cs.iter().any(|c| c.rem_euclid(13) <= HON);
        let mut emit = None;
        if sp.len() >= 2 {
            let e = emitter_rank(hand, sp[0], trump)?;
            emit = Some(if e.1 { sp[0] } else { sp[sp.len() - 1] });
        }
        info.push((*s, (sp, hon, emit)));
    }
    let mut out = Vec::new();
    for (c, r) in rows {
        if trump.is_some() && Some(c.div_euclid(13)) == trump {
            continue;
        }
        let (sp, hon, emit) = &info.iter().find(|(k, _)| *k == c.div_euclid(13)).ok_or("KeyError")?.1;
        let hi = sp.len() >= 2 && c == sp[0];
        let lo = sp.len() >= 2 && c == sp[sp.len() - 1];
        let ext = [(hi && *hon) as i64 as f64, (lo && *hon) as i64 as f64, (hi && *emit == Some(c)) as i64 as f64, (lo && *emit == Some(c)) as i64 as f64, (!*hon) as i64 as f64];
        let mut row = r.clone();
        row.extend_from_slice(&ext);
        out.push((c, row));
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug)]
enum Item {
    Fl(f64),
    Np(f64),
}

fn py_sum(items: &[Item]) -> f64 {
    if items.is_empty() {
        return 0.0;
    }
    let (mut res, exact) = match items[0] {
        Item::Fl(x) => (0.0 + x, true),
        Item::Np(x) => (0.0 + x, false),
    };
    let mut i = 1;
    if exact {
        let (mut f, mut c) = (res, 0.0f64);
        while i < items.len() {
            match items[i] {
                Item::Fl(x) => {
                    let t = f + x;
                    if f.abs() >= x.abs() {
                        c += (f - t) + x;
                    } else {
                        c += (x - t) + f;
                    }
                    f = t;
                    i += 1;
                }
                Item::Np(_) => break,
            }
        }
        if c != 0.0 && c.is_finite() {
            f += c;
        }
        res = f;
    }
    while i < items.len() {
        res += match items[i] {
            Item::Fl(x) | Item::Np(x) => x,
        };
        i += 1;
    }
    res
}

struct Scored {
    lp: Vec<(f64, Item)>,
}

fn score_rows(w: Option<&[f64]>, rows: &[(i64, Vec<f64>)]) -> R<Scored> {
    let w = w.ok_or("TypeError: zip argument #1 must support iteration")?;
    let mut sc: Vec<(f64, bool)> = Vec::new();
    for (_, r) in rows {
        let mut acc = 0.0f64;
        let mut any = false;
        for (wi, xi) in w.iter().zip(r.iter()) {
            if *xi != 0.0 {
                acc += wi * xi;
                any = true;
            }
        }
        sc.push((if any { acc } else { 0.0 }, !any));
    }
    let mut mi = 0;
    for i in 1..sc.len() {
        if sc[i].0 > sc[mi].0 {
            mi = i;
        }
    }
    let (m, m_int) = sc[mi];
    let terms: Vec<f64> = sc.iter().map(|x| (x.0 - m).exp()).collect();
    let l = decl_infer::neumaier_sum(&terms).ln();
    let lse = m + l;
    let lse_np = !m_int;
    let lp = sc.iter().map(|&(x, x_int)| (x - lse, if x_int && !lse_np { Item::Fl(x - lse) } else { Item::Np(x - lse) })).collect();
    Ok(Scored { lp })
}

pub fn model_logp(w: Option<&[f64]>, hand: &[i64], card: i64, trick: &[i64], trump: Option<i64>, pubi: &PubInfo) -> R<f64> {
    let rows = model_rows(hand, trick, trump, pubi)?;
    if rows.len() <= 1 {
        return Ok(0.0);
    }
    let s = score_rows(w, &rows)?;
    for ((c, _), (x, _)) in rows.iter().zip(s.lp.iter()) {
        if *c == card {
            return Ok(*x);
        }
    }
    Ok(-30.0)
}

pub fn layout_logw(recs: &[DiscRec], partner_remaining: &[i64], reader: &str, ptype: &str, alpha: f64) -> R<f64> {
    if recs.is_empty() || reader.is_empty() {
        return Ok(0.0);
    }
    let rem: BTreeSet<i64> = partner_remaining.iter().cloned().collect();
    let mut w: Option<Vec<f64>> = None;
    if reader == "model" {
        let m = model();
        let empty: Weights = Vec::new();
        let m = m.as_deref().unwrap_or(&empty);
        let got = if ptype == "biq" { wget(m, ptype) } else { wget(m, ptype).or_else(|| wget(m, "refprog")) };
        match got {
            None => return Ok(0.0),
            Some(v) => w = Some(v.clone()),
        }
    }
    let mut lw = 0.0f64;
    for rec in recs {
        let mut set = rem.clone();
        set.extend(rec.after.iter().cloned());
        let hand: Vec<i64> = set.into_iter().collect();
        if !hand.contains(&rec.card) {
            continue;
        }
        if reader == "biq" {
            lw += biq_logw(rec, &hand)?;
        } else {
            lw += model_logp(w.as_deref(), &hand, rec.card, &rec.before, rec.trump, &rec.pubi)?;
        }
    }
    Ok(alpha * lw)
}

pub fn weights(recs: &[DiscRec], partner_hands: &[Vec<i64>], reader: Option<&str>, ptype: &str, alpha: f64) -> R<Option<Vec<f64>>> {
    let reader = match reader {
        Some(r) if !r.is_empty() && !recs.is_empty() => r,
        _ => return Ok(None),
    };
    let mut lws = Vec::new();
    for h in partner_hands {
        lws.push(layout_logw(recs, h, reader, ptype, alpha)?);
    }
    if lws.is_empty() {
        return Err("ValueError: max() iterable argument is empty".into());
    }
    let m = pymax(&lws);
    Ok(Some(lws.iter().map(|x| (x - m).exp()).collect()))
}

pub fn trust_weights(ptype: &str) -> Option<Vec<f64>> {
    let m = model();
    let empty: Weights = Vec::new();
    let m = m.as_deref().unwrap_or(&empty);
    if ptype == "rival" && wget(m, "rival").is_some() {
        wget(m, "rival").cloned()
    } else {
        wget(m, "refprog").cloned()
    }
}

pub fn model_lp_entropy(w: Option<&[f64]>, hand: &[i64], card: i64, trick: &[i64], trump: Option<i64>, pubi: &PubInfo) -> R<Option<(f64, f64)>> {
    let rows = model_rows(hand, trick, trump, pubi)?;
    if rows.len() <= 1 {
        return Ok(None);
    }
    let s = score_rows(w, &rows)?;
    let terms: Vec<Item> = s
        .lp
        .iter()
        .map(|&(x, it)| {
            let v = x.exp() * x;
            match it {
                Item::Np(_) => Item::Np(v),
                _ => Item::Fl(v),
            }
        })
        .collect();
    let ent = -py_sum(&terms);
    for ((c, _), (x, _)) in rows.iter().zip(s.lp.iter()) {
        if *c == card {
            return Ok(Some((*x, ent)));
        }
    }
    Ok(None)
}

pub fn surprise(recs: &[DiscRec], partner_remaining: &[i64], w: Option<&[f64]>, k: f64) -> R<(f64, i64)> {
    let rem: BTreeSet<i64> = partner_remaining.iter().cloned().collect();
    let mut tot = 0.0f64;
    let mut n = 0i64;
    for rec in recs {
        let mut set = rem.clone();
        set.extend(rec.after.iter().cloned());
        let hand: Vec<i64> = set.into_iter().collect();
        if !hand.contains(&rec.card) {
            continue;
        }
        let r = match model_lp_entropy(w, &hand, rec.card, &rec.before, rec.trump, &rec.pubi)? {
            None => continue,
            Some(r) => r,
        };
        tot += -r.0 - r.1 - k;
        n += 1;
    }
    Ok((tot, n))
}

pub fn consistent_misses(recs: &[DiscRec], partner_remaining: &[i64]) -> R<i64> {
    let rem: BTreeSet<i64> = partner_remaining.iter().cloned().collect();
    let mut n = 0;
    for rec in recs {
        let mut set = rem.clone();
        set.extend(rec.after.iter().cloned());
        let hand: Vec<i64> = set.into_iter().collect();
        let (ap, ok, _) = emitter_rank(&hand, rec.card, rec.trump)?;
        if ap && !ok {
            n += 1;
        }
    }
    Ok(n)
}
