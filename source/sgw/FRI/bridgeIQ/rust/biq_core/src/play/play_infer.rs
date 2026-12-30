// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::bidder::{bid_sim as bs, side_systems};
use crate::models::{BoardState, Card, Seat, Vulnerability};
use crate::play::learned_infer as li;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

type R<T> = Result<T, String>;

pub const HONOURS: i64 = 5;
pub const HCP_OF_RANK: [i64; 13] = li::HCP_OF_RANK;
pub const BASE_FLOOR: f64 = -30.0;
pub const MASK: i64 = 255;

pub fn hon_cards() -> Vec<i64> {
    let mut v = Vec::new();
    for s in 0..4i64 {
        for r in 0..HONOURS {
            v.push(s * 13 + r);
        }
    }
    v
}

pub const OFF_PLAYED: i64 = li::N_FEAT as i64;
pub const OFF_POS: i64 = OFF_PLAYED + 4 * 52;
pub const OFF_WHEN: i64 = OFF_POS + 52 * 4;
pub const OFF_LED: i64 = OFF_WHEN + 52 * 4;
pub const OFF_WON: i64 = OFF_LED + 13 * 4;
pub const OFF_SHOW: i64 = OFF_WON + 13 * 4;
pub const OFF_SEQ: i64 = OFF_SHOW + 4 * 4;
pub const OFF_DISC: i64 = OFF_SEQ + 2 * 4 * 3 * 13;
pub const OFF_NTR: i64 = OFF_DISC + 2 * 2 * 52;
pub const OFF_NCUR: i64 = OFF_NTR + 13;
pub const OFF_DUMMY: i64 = OFF_NCUR + 4;
pub const OFF_DUMLEN: i64 = OFF_DUMMY + 52;
pub const OFF_DECL: i64 = OFF_DUMLEN + 4 * 14;
pub const OFF_CONTRACT: i64 = OFF_DECL + 2;
pub const N_FEAT: usize = (OFF_CONTRACT + 7 + 5 + 3) as usize;

pub fn groups() -> Vec<usize> {
    let mut g = vec![14, 14, 14, 14, 38];
    g.extend(std::iter::repeat(2).take(20));
    g
}
pub fn group_off() -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut p = 0;
    for g in groups() {
        out.push((p, p + g));
        p += g;
    }
    out
}
pub const N_OUT: usize = 14 * 4 + 38 + 2 * 20;
pub const N_HEADS: usize = 25;

pub fn bucket(t: i64) -> i64 {
    if t == 0 { 0 } else if t <= 2 { 1 } else if t <= 5 { 2 } else { 3 }
}

pub fn trick_winner(leader: i64, cards: &[i64], trump: Option<i64>) -> i64 {
    let (mut wi, mut wc) = (0i64, cards[0]);
    for (i, &c) in cards.iter().enumerate().skip(1) {
        let ct = trump.is_some_and(|t| c / 13 == t);
        let wt = trump.is_some_and(|t| wc / 13 == t);
        if ct && !wt {
            wi = i as i64;
            wc = c;
        } else if ct == wt && c / 13 == wc / 13 && c % 13 < wc % 13 {
            wi = i as i64;
            wc = c;
        }
    }
    (leader + wi).rem_euclid(4)
}

fn card_ok(c: i64) -> R<i64> {
    if (0..52).contains(&c) { Ok(c) } else { Err("IndexError/KeyError: card code out of range".into()) }
}

#[allow(clippy::too_many_arguments)]
pub fn features(calls: &[i64], dealer: i64, viewer: i64, vul_ns: bool, vul_ew: bool, my_cards: &[i64], declarer: i64, dummy_cards: &[i64],
                tricks: &[(i64, Vec<i64>)], seat_types: &[String], seat_sys: &[Option<String>], contract: (i64, i64, i64)) -> R<Vec<i64>> {
    let mut f = li::active_features(calls, dealer, viewer, vul_ns, vul_ew, my_cards, seat_types, seat_sys, Some(true))?;
    let dummy = (declarer + 2).rem_euclid(4);
    let mut role: Vec<(i64, i64)> = Vec::new();
    for (k, v) in [(viewer, 0), ((viewer + 2).rem_euclid(4), 1), (declarer, 2), (dummy, 3)] {
        match role.iter_mut().find(|(kk, _)| *kk == k) {
            Some(e) => e.1 = v,
            None => role.push((k, v)),
        }
    }
    let role_of = |k: i64| -> R<i64> { role.iter().find(|(kk, _)| *kk == k).map(|(_, v)| *v).ok_or_else(|| "KeyError".to_string()) };
    let (level, strain, dbl) = contract;
    let trump = if strain == 4 { None } else { Some(strain) };
    let mut seq = [[0i64; 4]; 3];
    let mut disc = [0i64; 3];
    let mut shown: BTreeSet<(i64, i64)> = BTreeSet::new();
    let mut ncomplete = 0i64;
    let mut ncur = 0i64;
    for (t, (leader, cards)) in tricks.iter().enumerate() {
        let t = t as i64;
        if cards.is_empty() {
            continue;
        }
        let led = card_ok(cards[0])? / 13;
        f.push(OFF_LED + t * 4 + role_of(*leader)?);
        for (j, &c) in cards.iter().enumerate() {
            let j = j as i64;
            card_ok(c)?;
            let p = (leader + j).rem_euclid(4);
            let r = role_of(p)?;
            f.push(OFF_PLAYED + r * 52 + c);
            f.push(OFF_POS + c * 4 + j);
            f.push(OFF_WHEN + c * 4 + bucket(t));
            let s = c / 13;
            if j != 0 && s != led {
                if !shown.contains(&(r, led)) {
                    shown.insert((r, led));
                    f.push(OFF_SHOW + r * 4 + led);
                }
                if (r == 1 || r == 2) && disc[r as usize] < 2 {
                    f.push(OFF_DISC + ((r - 1) * 2 + disc[r as usize]) * 52 + c);
                    disc[r as usize] += 1;
                }
            }
            if (r == 1 || r == 2) && seq[r as usize][s as usize] < 3 {
                f.push(OFF_SEQ + (((r - 1) * 4 + s) * 3 + seq[r as usize][s as usize]) * 13 + c % 13);
                seq[r as usize][s as usize] += 1;
            }
        }
        if cards.len() == 4 {
            ncomplete += 1;
            f.push(OFF_WON + t * 4 + role_of(trick_winner(*leader, cards, trump))?);
        } else {
            ncur = cards.len() as i64;
        }
    }
    f.push(OFF_NTR + ncomplete.min(12));
    f.push(OFF_NCUR + ncur);
    let mut lens = [0i64; 4];
    for &c in dummy_cards {
        card_ok(c)?;
        f.push(OFF_DUMMY + c);
        lens[(c / 13) as usize] += 1;
    }
    for s in 0..4i64 {
        f.push(OFF_DUMLEN + s * 14 + lens[s as usize]);
    }
    f.push(OFF_DECL + if (declarer - viewer).rem_euclid(4) == 1 { 0 } else { 1 });
    f.push(OFF_CONTRACT + level - 1);
    f.push(OFF_CONTRACT + 7 + strain);
    f.push(OFF_CONTRACT + 12 + dbl);
    Ok(f)
}

pub fn targets(decl_cards: &[i64], my_cards: &[i64], dummy_cards: &[i64], played: &[i64]) -> R<Vec<i64>> {
    let mut lens = [0i64; 4];
    let mut hcp = 0i64;
    for &c in decl_cards {
        card_ok(c)?;
        lens[(c / 13) as usize] += 1;
        hcp += HCP_OF_RANK[(c % 13) as usize];
    }
    let seen: BTreeSet<i64> = my_cards.iter().chain(dummy_cards).chain(played).cloned().collect();
    let dc: BTreeSet<i64> = decl_cards.iter().cloned().collect();
    let mut out: Vec<i64> = lens.to_vec();
    out.push(hcp);
    for c in hon_cards() {
        out.push(if seen.contains(&c) { MASK } else if dc.contains(&c) { 1 } else { 0 });
    }
    Ok(out)
}

#[derive(Debug)]
pub struct PModel {
    pub mlp: li::Mlp,
    pub residual: R<bool>,
}

struct State {
    dir: Option<PathBuf>,
    tried: bool,
    model: Option<Arc<PModel>>,
}
static STATE: Mutex<State> = Mutex::new(State { dir: None, tried: false, model: None });

fn default_dir() -> PathBuf {
    if let Ok(p) = std::env::var("BIQ_PLAY_INFER_DIR") {
        return PathBuf::from(p);
    }
    if let Ok(p) = std::env::var("BIQ_LEARNED_INFER_DIR") {
        return PathBuf::from(p);
    }
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/".into())).join("bridge_data").join("learned_infer")
}

pub fn dir() -> PathBuf {
    STATE.lock().unwrap().dir.get_or_insert_with(default_dir).clone()
}

pub fn reset_for_test(d: Option<PathBuf>) {
    let mut s = STATE.lock().unwrap();
    s.dir = Some(d.unwrap_or_else(default_dir));
    s.tried = false;
    s.model = None;
}

fn truthy(v: &serde_json::Value) -> bool {
    use serde_json::Value::*;
    match v {
        Null => false,
        Bool(b) => *b,
        Number(n) => n.as_f64().map(|x| x != 0.0).unwrap_or(true),
        String(s) => !s.is_empty(),
        Array(a) => !a.is_empty(),
        Object(o) => !o.is_empty(),
    }
}

fn load_model(p: &std::path::Path) -> R<PModel> {
    let mlp = li::Mlp::load(p)?;
    let z = li::read_npz(p)?;
    let residual = if z.iter().any(|(k, _)| k == "meta") {
        let s = li::npz_get(&z, "meta")?.scalar_str()?;
        let v: serde_json::Value = serde_json::from_str(&s).map_err(|e| e.to_string())?;
        match v {
            serde_json::Value::Object(o) => Ok(o.get("residual").map(truthy).unwrap_or(false)),
            _ => Err("AttributeError: meta has no get".to_string()),
        }
    } else {
        Ok(false)
    };
    Ok(PModel { mlp, residual })
}

pub fn model() -> Option<Arc<PModel>> {
    let mut s = STATE.lock().unwrap();
    if !s.tried {
        s.tried = true;
        let p = s.dir.get_or_insert_with(default_dir).join("play_model.npz");
        if p.exists() {
            if let Ok(m) = load_model(&p) {
                let ok = match (m.mlp.w.first(), m.mlp.w.last()) {
                    (Some(a), Some(b)) => a.0 == N_FEAT && b.1 == N_OUT,
                    _ => false,
                };
                if ok {
                    s.model = Some(Arc::new(m));
                }
            }
        }
    }
    s.model.clone()
}

pub fn available() -> bool {
    model().is_some()
}

pub fn group_log_softmax(logits: &[f32]) -> R<Vec<Vec<f32>>> {
    if logits.len() != N_OUT {
        return Err("model output has the wrong width".into());
    }
    let mut out = Vec::new();
    for (a, b) in group_off() {
        let z0 = &logits[a..b];
        let m = z0.iter().cloned().fold(f32::NEG_INFINITY, |x, y| if y > x || y.is_nan() { y } else { x });
        let z: Vec<f32> = z0.iter().map(|v| v - m).collect();
        let e: Vec<f32> = z.iter().map(|v| v.exp()).collect();
        let ls = li::np_sum_f32(&e).ln();
        out.push(z.iter().map(|v| v - ls).collect());
    }
    Ok(out)
}

fn forward_active(mlp: &li::Mlp, active: &[usize]) -> R<Vec<f32>> {
    let mut idx: Vec<usize> = active.to_vec();
    idx.sort_unstable();
    idx.dedup();
    let nl = mlp.w.len();
    if nl == 0 {
        return Err("no layers".into());
    }
    let (r0, c0, w0) = &mlp.w[0];
    if *r0 != N_FEAT || mlp.b[0].len() != *c0 {
        return Err("ValueError: matmul shape mismatch".into());
    }
    let mut h = vec![0.0f32; *c0];
    for &k in &idx {
        let row = &w0[k * c0..(k + 1) * c0];
        for j in 0..*c0 {
            h[j] += row[j];
        }
    }
    for j in 0..*c0 {
        h[j] += mlp.b[0][j];
    }
    let relu = |v: &mut Vec<f32>| {
        for x in v.iter_mut() {
            *x = if *x > 0.0 || x.is_nan() { *x } else { 0.0 };
        }
    };
    if nl > 1 {
        relu(&mut h);
    }
    for l in 1..nl {
        let (r, c, w) = &mlp.w[l];
        if *r != h.len() || mlp.b[l].len() != *c {
            return Err("ValueError: matmul shape mismatch".into());
        }
        let mut o = vec![0.0f32; *c];
        for k in 0..*r {
            let hk = h[k];
            let row = &w[k * c..(k + 1) * c];
            for j in 0..*c {
                o[j] += hk * row[j];
            }
        }
        for j in 0..*c {
            o[j] += mlp.b[l][j];
        }
        if l < nl - 1 {
            relu(&mut o);
        }
        h = o;
    }
    Ok(h)
}

#[derive(Clone, Debug)]
pub struct Pred {
    pub len: Vec<f32>,
    pub hcp: Vec<f32>,
    pub hon: Vec<[f32; 2]>,
}

pub fn predict_features(active: &[i64], base: Option<&[f32]>) -> R<Option<Pred>> {
    let Some(m) = model() else { return Ok(None) };
    let mut idx = Vec::new();
    for &i in active {
        let j = if i < 0 { i + N_FEAT as i64 } else { i };
        if j < 0 || j as usize >= N_FEAT {
            return Err("IndexError: feature index out of range".into());
        }
        idx.push(j as usize);
    }
    let mut z = forward_active(&m.mlp, &idx)?;
    if m.residual.clone()? {
        let Some(b) = base else { return Ok(None) };
        if b.len() != z.len() {
            return Err("ValueError: operands could not be broadcast".into());
        }
        for (x, y) in z.iter_mut().zip(b) {
            *x += *y;
        }
    }
    let lp = group_log_softmax(&z)?;
    let mut len = Vec::new();
    for s in 0..4 {
        len.extend_from_slice(&lp[s]);
    }
    Ok(Some(Pred { len, hcp: lp[4].clone(), hon: (0..20).map(|i| [lp[5 + i][0], lp[5 + i][1]]).collect() }))
}

fn c52(c: &Card) -> i64 {
    c.suit as i64 * 13 + c.rank as i64
}

#[derive(Clone, Debug)]
pub struct BoardView {
    pub f: Vec<i64>,
    pub mine: Vec<i64>,
    pub declarer: i64,
    pub base: Vec<f32>,
}

pub fn board_view(board: &BoardState, seat: Seat, current_trick: &[Card], sys_dir: &std::path::Path) -> R<Option<BoardView>> {
    let Some(c) = board.contract else { return Ok(None) };
    let declarer = c.declarer as i64;
    let v = seat as i64;
    if v == declarer || v == (declarer + 2).rem_euclid(4) {
        return Ok(None);
    }
    if board.auction.len() < 4 {
        return Ok(None);
    }
    let mut tl: Vec<(i64, Vec<i64>)> = board.tricks.iter().map(|t| (t.leader as i64, t.cards.iter().map(c52).collect())).collect();
    if !current_trick.is_empty() {
        tl.push(((v - current_trick.len() as i64).rem_euclid(4), current_trick.iter().map(c52).collect()));
    }
    if tl.is_empty() {
        return Ok(None);
    }
    let mut played: [Vec<i64>; 4] = Default::default();
    for (leader, cards) in &tl {
        for (j, &x) in cards.iter().enumerate() {
            played[(leader + j as i64).rem_euclid(4) as usize].push(x);
        }
    }
    let dummy = (declarer + 2).rem_euclid(4);
    let (Some(hs), Some(hd)) = (board.hand(seat), board.hand(dummy as u8)) else { return Ok(None) };
    let mut mine: Vec<i64> = hs.cards.iter().map(c52).collect();
    mine.extend(played[v as usize].iter());
    let mut dum: Vec<i64> = hd.cards.iter().map(c52).collect();
    dum.extend(played[dummy as usize].iter());
    if mine.len() != 13 || dum.len() != 13 {
        return Ok(None);
    }
    let ps = bs::play_system(sys_dir);
    let name: String = ps.as_ref().map(|p| p.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| "SAYC".to_string());
    let mut systems: Vec<String> = Vec::new();
    for s in 0..4u8 {
        let sys_s = if side_systems::active() { side_systems::for_seat(s, ps.as_ref()) } else { None };
        systems.push(sys_s.map(|x| x.name).filter(|n| !n.is_empty()).unwrap_or_else(|| name.clone()));
    }
    let types = li::seat_types();
    let mut sys2: Vec<Option<String>> = Vec::new();
    for i in 0..4 {
        let t = types.get(i).ok_or("IndexError: list index out of range")?;
        sys2.push(Some(if t == "rival" { "RIVAL".to_string() } else { systems[i].clone() }));
    }
    let vul = board.vul();
    let vns = matches!(vul, Vulnerability::NS | Vulnerability::Both);
    let vew = matches!(vul, Vulnerability::EW | Vulnerability::Both);
    let strain = c.suit as i64;
    let dbl: i64 = if c.redoubled { 2 } else if c.doubled { 1 } else { 0 };
    let mut calls = Vec::new();
    for b in &board.auction {
        calls.push(li::call_code_bid(b)?);
    }
    let f = features(&calls, board.dealer as i64, v, vns, vew, &mine, declarer, &dum, &tl, &types, &sys2, (c.level as i64, strain, dbl))?;
    let base = base_vector(v, declarer, &mine, &dum, &tl);
    Ok(Some(BoardView { f, mine, declarer, base }))
}

#[derive(Clone, Debug)]
pub struct PiTables {
    pub len: Vec<f32>,
    pub hcp: Vec<f32>,
    pub hon: Vec<(i64, f64, f64)>,
    pub declarer: i64,
}

pub fn tables(board: &BoardState, seat: Seat, current_trick: &[Card], sys_dir: &std::path::Path) -> Option<PiTables> {
    if !available() {
        return None;
    }
    (|| -> R<Option<PiTables>> {
        let Some(bv) = board_view(board, seat, current_trick, sys_dir)? else { return Ok(None) };
        let Some(p) = predict_features(&bv.f, Some(&bv.base))? else { return Ok(None) };
        let hon = hon_cards().into_iter().enumerate().map(|(i, c)| (c, p.hon[i][0] as f64, p.hon[i][1] as f64)).collect();
        Ok(Some(PiTables { len: p.len, hcp: p.hcp, hon, declarer: bv.declarer }))
    })()
    .ok()
    .flatten()
}

fn comb(n: i64, k: i64) -> u128 {
    if k < 0 || n < 0 || k > n {
        return 0;
    }
    let k = k.min(n - k) as u128;
    let n = n as u128;
    let mut r: u128 = 1;
    for i in 0..k {
        r = r * (n - i) / (i + 1);
    }
    r
}

fn idiv(a: u128, b: u128) -> f64 {
    a as f64 / b as f64
}

#[derive(Clone, Debug)]
pub struct Uni {
    pub len: Vec<f64>,
    pub hcp: Vec<f64>,
    pub p_decl: f64,
}

pub fn uniform_tables(fixed_d: &[i64], free: &[i64], need_d: i64, played_d: &[i64]) -> R<Uni> {
    let mut base_len = [0i64; 4];
    let mut base_hcp = 0i64;
    for &c in fixed_d.iter().chain(played_d) {
        card_ok(c)?;
        base_len[(c / 13) as usize] += 1;
        base_hcp += HCP_OF_RANK[(c % 13) as usize];
    }
    let n = free.len() as i64;
    let mut l = vec![f64::NEG_INFINITY; 56];
    for s in 0..4usize {
        let u = free.iter().filter(|&&c| (c / 13) as usize == s).count() as i64;
        if need_d < 0 {
            return Err("ValueError: comb".into());
        }
        let tot = comb(n, need_d);
        for k in 0..=(u.min(need_d)) {
            if need_d - k <= n - u && base_len[s] + k <= 13 {
                if tot == 0 {
                    return Err("ZeroDivisionError".into());
                }
                l[s * 14 + (base_len[s] + k) as usize] = idiv(comb(u, k) * comb(n - u, need_d - k), tot).ln();
            }
        }
    }
    let pts: Vec<i64> = free.iter().map(|&c| HCP_OF_RANK[(c % 13) as usize]).filter(|&p| p > 0).collect();
    let spots = n - pts.len() as i64;
    let np_ = pts.len();
    let mut ways = vec![vec![0.0f64; 38]; np_ + 1];
    ways[0][0] = 1.0;
    for &p in &pts {
        let p = p as usize;
        for j in (0..np_).rev() {
            for h in p..38 {
                let add = ways[j][h - p];
                ways[j + 1][h] += add;
            }
        }
    }
    let mut h = vec![0.0f64; 38];
    for j in 0..=(need_d.min(np_ as i64)) {
        if need_d - j <= spots {
            let c = comb(spots, need_d - j) as f64;
            for x in 0..38 {
                h[x] += ways[j as usize][x] * c;
            }
        }
    }
    let mut hh = vec![f64::NEG_INFINITY; 38];
    let sum = li::np_sum_f64(&h);
    if sum > 0.0 {
        for x in h.iter_mut() {
            *x /= sum;
        }
        for x in 0..38usize {
            if h[x] > 0.0 && base_hcp + (x as i64) < 38 {
                hh[(base_hcp + x as i64) as usize] = h[x].ln();
            }
        }
    }
    let pd = if n != 0 { need_d as f64 / n as f64 } else { 0.0 };
    Ok(Uni { len: l, hcp: hh, p_decl: pd })
}

pub type Split = (Vec<i64>, Vec<i64>, Vec<i64>, i64, Vec<i64>);

pub fn split_state(viewer: i64, declarer: i64, my_cards: &[i64], dummy_cards: &[i64], tricks: &[(i64, Vec<i64>)]) -> Option<Split> {
    let partner = (viewer + 2).rem_euclid(4);
    let slot = |p: i64| -> Option<usize> {
        if p == declarer { Some(0) } else if p == partner { Some(1) } else { None }
    };
    let slot_of_partner = if partner == declarer { 0 } else { 1 };
    let mut played: [Vec<i64>; 2] = Default::default();
    let mut shown: [BTreeSet<i64>; 2] = Default::default();
    let mut gone: BTreeSet<i64> = BTreeSet::new();
    for (leader, cards) in tricks {
        for (j, &c) in cards.iter().enumerate() {
            let p = (leader + j as i64).rem_euclid(4);
            gone.insert(c);
            if let Some(sl) = slot(p) {
                played[sl].push(c);
                if j != 0 && c / 13 != cards[0] / 13 {
                    shown[sl].insert(cards[0] / 13);
                }
            }
        }
    }
    let seen: BTreeSet<i64> = my_cards.iter().chain(dummy_cards).cloned().chain(gone.iter().cloned()).collect();
    let (mut fixed_d, mut fixed_p, mut free) = (Vec::new(), Vec::new(), Vec::new());
    for c in 0..52i64 {
        if seen.contains(&c) {
            continue;
        }
        let s = c / 13;
        if shown[0].contains(&s) && shown[slot_of_partner].contains(&s) {
            return None;
        }
        if shown[slot_of_partner].contains(&s) {
            fixed_d.push(c);
        } else if shown[0].contains(&s) {
            fixed_p.push(c);
        } else {
            free.push(c);
        }
    }
    let need_d = 13 - played[0].len() as i64 - fixed_d.len() as i64;
    if need_d < 0 || need_d > free.len() as i64 {
        return None;
    }
    let pd = played[0].clone();
    Some((fixed_d, fixed_p, free, need_d, pd))
}

pub fn base_vector(viewer: i64, declarer: i64, my_cards: &[i64], dummy_cards: &[i64], tricks: &[(i64, Vec<i64>)]) -> Vec<f32> {
    let mut out = vec![0.0f32; N_OUT];
    let Some((fixed_d, fixed_p, free, need_d, played_d)) = split_state(viewer, declarer, my_cards, dummy_cards, tricks) else { return out };
    let Ok(u) = uniform_tables(&fixed_d, &free, need_d, &played_d) else { return out };
    let go = group_off();
    for s in 0..4usize {
        let (a, b) = go[s];
        for (k, i) in (a..b).enumerate() {
            let v = u.len[s * 14 + k];
            out[i] = (if v > BASE_FLOOR { v } else { BASE_FLOOR }) as f32;
        }
    }
    let (a, b) = go[4];
    for (k, i) in (a..b).enumerate() {
        let v = u.hcp[k];
        out[i] = (if v > BASE_FLOOR { v } else { BASE_FLOOR }) as f32;
    }
    let fs: BTreeSet<i64> = free.iter().cloned().collect();
    let fd: BTreeSet<i64> = fixed_d.iter().cloned().collect();
    let fp: BTreeSet<i64> = fixed_p.iter().cloned().collect();
    let pd = u.p_decl;
    for (i, c) in hon_cards().into_iter().enumerate() {
        let (a, _b) = go[5 + i];
        if fs.contains(&c) && 0.0 < pd && pd < 1.0 {
            out[a] = (1.0 - pd).ln() as f32;
            out[a + 1] = pd.ln() as f32;
        } else if fs.contains(&c) {
            if pd == 0.0 {
                out[a] = 0.0;
                out[a + 1] = BASE_FLOOR as f32;
            } else {
                out[a] = BASE_FLOOR as f32;
                out[a + 1] = 0.0;
            }
        } else if fd.contains(&c) {
            out[a] = BASE_FLOOR as f32;
            out[a + 1] = 0.0;
        } else if fp.contains(&c) {
            out[a] = 0.0;
            out[a + 1] = BASE_FLOOR as f32;
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct Tab {
    pub len: Vec<f64>,
    pub hcp: Vec<f64>,
    pub hon: Vec<(i64, (f64, f64))>,
    pub f32: bool,
}

fn pyexp(x: f64) -> R<f64> {
    let r = x.exp();
    if r.is_infinite() && x.is_finite() { Err("OverflowError: math range error".into()) } else { Ok(r) }
}
fn pylog(x: f64) -> R<f64> {
    if x > 0.0 || x.is_nan() { Ok(x.ln()) } else { Err("ValueError: math domain error".into()) }
}

fn mix(lp: &[f64], f32tab: bool, lq: &[f64], eps: f64, lo: f64, hi: f64) -> Vec<f64> {
    lp.iter()
        .zip(lq.iter())
        .map(|(&lp, &lq)| {
            let q = lq.exp();
            let a: f64 = if f32tab { ((1.0 - eps) as f32 * (lp as f32).exp()) as f64 } else { (1.0 - eps) * lp.exp() };
            let m = a + eps * q;
            let r = if q > 0.0 { m.max(1e-300).ln() - lq } else { 0.0 };
            if r.is_nan() { r } else { r.max(lo).min(hi) }
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn ratio_terms(tab: &Tab, uni: &Uni, free: &[i64], eps: f64, lo: f64, hi: f64, w_len: f64, w_hcp: f64, w_hon: f64) -> R<(Vec<f64>, Vec<f64>, Vec<(i64, f64)>)> {
    let lr: Vec<f64> = mix(&tab.len, tab.f32, &uni.len, eps, lo, hi).iter().map(|x| w_len * x).collect();
    let hr: Vec<f64> = mix(&tab.hcp, tab.f32, &uni.hcp, eps, lo, hi).iter().map(|x| w_hcp * x).collect();
    let pd = uni.p_decl;
    let mut hw = Vec::new();
    if w_hon != 0.0 && 0.0 < pd && pd < 1.0 {
        for &c in free {
            if let Some((_, (lp_p, lp_d))) = tab.hon.iter().find(|(k, _)| *k == c) {
                let rd = pylog((1.0 - eps) * pyexp(*lp_d)? + eps * pd)? - pylog(pd)?;
                let rp = pylog((1.0 - eps) * pyexp(*lp_p)? + eps * (1.0 - pd))? - pylog(1.0 - pd)?;
                let clamp = |x: f64| -> f64 {
                    let m = if x > lo { x } else { lo };
                    if m < hi { m } else { hi }
                };
                hw.push((c, w_hon * (clamp(rd) - clamp(rp))));
            }
        }
    }
    Ok((lr, hr, hw))
}
