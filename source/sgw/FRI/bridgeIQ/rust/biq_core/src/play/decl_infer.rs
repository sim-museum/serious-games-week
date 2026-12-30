// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::native_lead;
use crate::models::{BoardState, Seat};
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::LazyLock;

type R<T> = Result<T, String>;

const HCP: [i64; 13] = [4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
pub const HON: i64 = 4;

pub const LEAD_SUIT_BASE: [&str; 25] = [
    "len1", "len2", "len3", "len4", "len5", "len6p", "hA", "hK", "hQ", "hJ", "hT", "seq2", "seq3", "AnoK", "KnoAQ", "AQnoK", "hcp", "long_hon",
    "short_hon", "trump", "p_bid", "me_bid", "decl_bid", "dummy_bid", "unbid",
];
pub const N_LS: usize = 2 * LEAD_SUIT_BASE.len();
pub const LEAD_CARD_BASE_LEN: usize = 10;
pub const LC_CLASSES: i64 = 4;
pub const N_LC: usize = 2 * 4 * LEAD_CARD_BASE_LEN + 3;
pub const FOLLOW_BASE_LEN: usize = 10;
pub const FOLLOW_CTX_LEN: usize = 8;
pub const N_FOL: usize = FOLLOW_BASE_LEN * FOLLOW_CTX_LEN;
pub const DISC_BASE_LEN: usize = 17;
pub const N_DIS: usize = 2 * DISC_BASE_LEN;

fn put(row: &mut [f64], idx: i64, v: f64) -> R<()> {
    let n = row.len() as i64;
    let j = if idx < 0 { idx + n } else { idx };
    if j < 0 || j >= n {
        return Err("list assignment index out of range".into());
    }
    row[j as usize] = v;
    Ok(())
}

#[derive(Clone, Debug, Default)]
pub struct LeadCtx {
    pub nt: bool,
    pub trump: Option<i64>,
    pub p_suits: Vec<i64>,
    pub me_suits: Vec<i64>,
    pub decl_suits: Vec<i64>,
    pub dummy_suits: Vec<i64>,
}

#[derive(Clone, Debug, Default)]
pub struct PubInfo {
    pub pl_suits: Vec<i64>,
    pub dummy_len: Vec<i64>,
    pub opp_suits: Vec<i64>,
}

fn hcp_of(r: i64) -> R<i64> {
    if (0..13).contains(&r) {
        Ok(HCP[r as usize])
    } else if (-13..0).contains(&r) {
        Ok(HCP[(r + 13) as usize])
    } else {
        Err("list index out of range".into())
    }
}

pub fn suit_ranks(cards: &[i64], s: i64) -> Vec<i64> {
    let mut v: Vec<i64> = cards.iter().filter(|&&c| c.div_euclid(13) == s).map(|&c| c.rem_euclid(13)).collect();
    v.sort();
    v
}

pub fn lead_suit_feats(ranks: &[i64], ctx: &LeadCtx, s: i64) -> R<Vec<f64>> {
    let n = ranks.len();
    let held = |r: i64| ranks.contains(&r);
    let (h_a, h_k, h_q, h_j, h_t) = (held(0), held(1), held(2), held(3), held(4));
    let top = *ranks.first().ok_or("list index out of range")?;
    let seq2 = n >= 2 && ranks[1] == top + 1 && top <= 3;
    let seq3 = n >= 3 && seq2 && ranks[2] == top + 2;
    let mut isum = 0i64;
    for &r in ranks {
        isum += hcp_of(r)?;
    }
    let hcp = isum as f64 / 4.0;
    let anyh = h_a || h_k || h_q;
    let (p, m, d, du) = (ctx.p_suits.contains(&s), ctx.me_suits.contains(&s), ctx.decl_suits.contains(&s), ctx.dummy_suits.contains(&s));
    let b = |x: bool| if x { 1.0 } else { 0.0 };
    Ok(vec![
        b(n == 1),
        b(n == 2),
        b(n == 3),
        b(n == 4),
        b(n == 5),
        b(n >= 6),
        b(h_a),
        b(h_k),
        b(h_q),
        b(h_j),
        b(h_t),
        b(seq2),
        b(seq3),
        b(h_a && !h_k),
        b(h_k && !h_a && !h_q),
        b(h_a && h_q && !h_k),
        hcp,
        b(n >= 4 && anyh),
        b(n <= 2 && anyh),
        b(Some(s) == ctx.trump),
        b(p),
        b(m),
        b(d),
        b(du),
        b(!(p || m || d || du)),
    ])
}

pub fn seq_flags(ranks_desc: &[i64], i: usize, gone: &[i64]) -> R<(bool, bool)> {
    let r = *ranks_desc.get(i).ok_or("list index out of range")?;
    if r > HON + 1 {
        return Ok((false, false));
    }
    let touch = |x: i64| ranks_desc.contains(&x) || gone.contains(&x);
    let below = r + 1 <= 12 && touch(r + 1);
    let above = r - 1 >= 0 && touch(r - 1);
    Ok((below && !above && r <= HON, above && r <= HON + 1))
}

pub fn lead_card_feats(ranks_desc: &[i64], i: usize, nt: bool, partners_suit: bool) -> R<Vec<f64>> {
    let n = ranks_desc.len();
    let (st, sm) = seq_flags(ranks_desc, i, &[])?;
    let b = |x: bool| if x { 1.0 } else { 0.0 };
    let ii = i as i64;
    let nn = n as i64;
    let base = [
        b(ii == 0),
        b(ii == 1),
        b(ii == 2),
        b(ii == 3),
        b(ii >= 4),
        b(ii == nn - 1),
        b(nn >= 3 && ii == nn - 2),
        b(ranks_desc[i] <= HON),
        b(st),
        b(sm),
    ];
    let cls = nn.min(5) - 2;
    let mut out = vec![0.0f64; N_LC];
    let off = ((if nt { 0 } else { 1 }) * LC_CLASSES + cls) * LEAD_CARD_BASE_LEN as i64;
    for (k, v) in base.iter().enumerate() {
        put(&mut out, off + k as i64, *v)?;
    }
    if partners_suit {
        put(&mut out, -3, b(ii == 0))?;
        put(&mut out, -2, b(ii == nn - 1))?;
        put(&mut out, -1, b(nn >= 3 && ii == nn - 2))?;
    }
    Ok(out)
}

pub fn lead_context(board: &BoardState, leader: Seat) -> R<LeadCtx> {
    let contract = board.contract.as_ref().ok_or("'NoneType' object has no attribute 'declarer'")?;
    let auction = &board.auction;
    let decl = contract.declarer;
    let p = native_lead::partner_suits(auction, leader, board.dealer);
    let v = |l: Vec<u8>| l.into_iter().map(|x| x as i64).collect::<Vec<_>>();
    Ok(LeadCtx {
        nt: contract.suit == 4,
        trump: if contract.suit == 4 { None } else { Some(contract.suit as i64) },
        p_suits: v(p),
        me_suits: v(native_lead::bid_suits_by_seat(auction, board.dealer, leader)),
        decl_suits: v(native_lead::bid_suits_by_seat(auction, board.dealer, decl)),
        dummy_suits: v(native_lead::bid_suits_by_seat(auction, board.dealer, (decl + 2) & 3)),
    })
}

pub fn beats(a: i64, b: i64, trump: Option<i64>) -> bool {
    if a.div_euclid(13) == b.div_euclid(13) {
        return a.rem_euclid(13) < b.rem_euclid(13);
    }
    trump.is_some() && Some(a.div_euclid(13)) == trump
}

pub fn win_idx(cards: &[i64], trump: Option<i64>) -> usize {
    let mut w = 0;
    for i in 1..cards.len() {
        if beats(cards[i], cards[w], trump) {
            w = i;
        }
    }
    w
}

pub fn follow_ctx(pos: i64, first_in_suit: bool, n: i64, trump_follow: bool) -> i64 {
    if trump_follow {
        return 7;
    }
    if pos == 2 {
        return 0;
    }
    if pos == 1 {
        return if first_in_suit { if n % 2 == 0 { 1 } else { 2 } } else { 5 };
    }
    if first_in_suit {
        if n % 2 == 0 { 3 } else { 4 }
    } else {
        6
    }
}

pub fn follow_feats(hold: &[i64], trick: &[i64], trump: Option<i64>, ctx: i64, gone: &BTreeSet<i64>) -> R<Vec<(i64, Vec<f64>)>> {
    let mut hs: Vec<i64> = hold.to_vec();
    hs.sort_by_key(|c| c.rem_euclid(13));
    let n = hs.len() as i64;
    let wi = win_idx(trick, trump);
    let winc = *trick.get(wi).ok_or("list index out of range")?;
    let pos = trick.len() as i64;
    let partner_winning = (pos - wi as i64) == 2;
    let beat: Vec<bool> = hs.iter().map(|&c| beats(c, winc, trump)).collect();
    let mut cheap: Option<i64> = None;
    if !partner_winning {
        let bs: Vec<i64> = hs.iter().zip(beat.iter()).filter(|(_, b)| **b).map(|(&c, _)| c).collect();
        cheap = bs.last().cloned();
    }
    let ranks: Vec<i64> = hs.iter().map(|c| c.rem_euclid(13)).collect();
    let first = *hs.first().ok_or("list index out of range")?;
    let gr: BTreeSet<i64> = gone.iter().filter(|&&x| x.div_euclid(13) == first.div_euclid(13)).map(|x| x.rem_euclid(13)).collect();
    let b = |x: bool| if x { 1.0 } else { 0.0 };
    let mut rows = Vec::new();
    for (i, &c) in hs.iter().enumerate() {
        let ii = i as i64;
        let r = c.rem_euclid(13);
        let mut up = r - 1;
        while up >= 0 && gr.contains(&up) {
            up -= 1;
        }
        let mut dn = r + 1;
        while dn <= 12 && gr.contains(&dn) {
            dn += 1;
        }
        let eq_up = up >= 0 && ranks.contains(&up);
        let eq_dn = dn <= 12 && ranks.contains(&dn);
        let base = [
            b(ii == n - 1),
            b(ii == n - 2),
            b(n >= 3 && ii == n - 3),
            b(ii == 0),
            b(r <= HON),
            b(beat[i] && !partner_winning),
            b(Some(c) == cheap),
            b(beat[i] && partner_winning),
            b(eq_up && !eq_dn),
            b(eq_dn && !eq_up),
        ];
        let mut row = vec![0.0f64; N_FOL];
        let off = ctx * FOLLOW_BASE_LEN as i64;
        for (k, v) in base.iter().enumerate() {
            put(&mut row, off + k as i64, *v)?;
        }
        rows.push((c, row));
    }
    Ok(rows)
}

pub fn discard_feats(hand: &[i64], trick: &[i64], trump: Option<i64>, nt: bool, pubi: &PubInfo) -> R<Vec<(i64, Vec<f64>)>> {
    let wi = win_idx(trick, trump);
    let winc = *trick.get(wi).ok_or("list index out of range")?;
    let pos = trick.len() as i64;
    let partner_winning = (pos - wi as i64) == 2;
    let mut by: Vec<Vec<i64>> = vec![vec![]; 4];
    for &c in hand {
        let s = c.div_euclid(13);
        let idx = if s < 0 { s + 4 } else { s };
        if !(0..4).contains(&idx) {
            return Err("list index out of range".into());
        }
        by[idx as usize].push(c);
    }
    for v in by.iter_mut() {
        v.sort_by_key(|c| c.rem_euclid(13));
    }
    let mut cheap: Option<i64> = None;
    if let Some(t) = trump {
        if !partner_winning {
            let ws: Vec<i64> = by[t as usize].iter().cloned().filter(|&c| beats(c, winc, trump)).collect();
            cheap = ws.last().cloned();
        }
    }
    let off: i64 = if nt { 0 } else { DISC_BASE_LEN as i64 };
    let b = |x: bool| if x { 1.0 } else { 0.0 };
    let mut rows = Vec::new();
    for s in 0..4usize {
        let hs = &by[s];
        let n = hs.len() as i64;
        let mut isum = 0i64;
        for &c in hs {
            isum += HCP[c.rem_euclid(13) as usize];
        }
        let hcp = isum as f64 / 4.0;
        for (i, &c) in hs.iter().enumerate() {
            let ii = i as i64;
            let mut row = vec![0.0f64; N_DIS];
            let base: Vec<f64> = if trump == Some(s as i64) {
                let bt = beats(c, winc, trump);
                let mut v = vec![b(bt && !partner_winning), b(Some(c) == cheap), b(bt && partner_winning), b(!bt)];
                v.extend(std::iter::repeat(0.0).take(13));
                v
            } else {
                let dl = *pubi.dummy_len.get(s).ok_or("list index out of range")?;
                vec![
                    0.0,
                    0.0,
                    0.0,
                    0.0,
                    b(n == 1),
                    b(n == 2),
                    b(n == 3),
                    b(n == 4),
                    b(n >= 5),
                    b(ii == n - 1),
                    b(n >= 3 && ii == n - 2),
                    b(n >= 2 && ii == 0),
                    b(c.rem_euclid(13) <= HON),
                    hcp,
                    b(pubi.pl_suits.contains(&(s as i64))),
                    b(dl >= 4),
                    b(pubi.opp_suits.contains(&(s as i64))),
                ]
            };
            for (k, v) in base.iter().enumerate() {
                put(&mut row, off + k as i64, *v)?;
            }
            rows.push((c, row));
        }
    }
    Ok(rows)
}

fn u16le(b: &[u8], o: usize) -> usize {
    u16::from_le_bytes([b[o], b[o + 1]]) as usize
}
fn u32le(b: &[u8], o: usize) -> usize {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize
}

fn read_zip(data: &[u8]) -> R<Vec<(String, Vec<u8>)>> {
    use std::io::Read;
    if data.len() < 22 {
        return Err("not a zip file".into());
    }
    let mut eocd = None;
    let mut i = data.len() - 22;
    loop {
        if data[i..i + 4] == [0x50, 0x4b, 0x05, 0x06] {
            eocd = Some(i);
            break;
        }
        if i == 0 {
            break;
        }
        i -= 1;
    }
    let e = eocd.ok_or("no end of central directory")?;
    let count = u16le(data, e + 10);
    let mut o = u32le(data, e + 16);
    let mut out = Vec::new();
    for _ in 0..count {
        if o + 46 > data.len() || data[o..o + 4] != [0x50, 0x4b, 0x01, 0x02] {
            return Err("bad central directory".into());
        }
        let method = u16le(data, o + 10);
        let csize = u32le(data, o + 20);
        let nlen = u16le(data, o + 28);
        let elen = u16le(data, o + 30);
        let clen = u16le(data, o + 32);
        let lho = u32le(data, o + 42);
        let name = String::from_utf8_lossy(&data[o + 46..o + 46 + nlen]).to_string();
        let ln = u16le(data, lho + 26);
        let le = u16le(data, lho + 28);
        let start = lho + 30 + ln + le;
        let raw = data.get(start..start + csize).ok_or("truncated member")?;
        let bytes = match method {
            0 => raw.to_vec(),
            8 => {
                let mut v = Vec::new();
                flate2::read::DeflateDecoder::new(raw).read_to_end(&mut v).map_err(|e| e.to_string())?;
                v
            }
            m => return Err(format!("unsupported zip method {}", m)),
        };
        out.push((name, bytes));
        o += 46 + nlen + elen + clen;
    }
    Ok(out)
}

fn read_npy_f64(b: &[u8]) -> R<(Vec<f64>, usize)> {
    if b.len() < 10 || &b[..6] != b"\x93NUMPY" {
        return Err("not an npy file".into());
    }
    let major = b[6];
    let (hlen, hstart) = if major == 1 { (u16le(b, 8), 10) } else { (u32le(b, 8), 12) };
    let header = std::str::from_utf8(&b[hstart..hstart + hlen]).map_err(|e| e.to_string())?;
    if !(header.contains("'descr': '<f8'") || header.contains("\"descr\": \"<f8\"")) {
        return Err(format!("unsupported dtype in {}", header));
    }
    if header.contains("'fortran_order': True") {
        return Err("fortran order".into());
    }
    let sp = header.find("shape").ok_or("no shape")?;
    let open = header[sp..].find('(').ok_or("no shape tuple")? + sp;
    let close = header[open..].find(')').ok_or("no shape tuple")? + open;
    let dims: Vec<usize> = header[open + 1..close].split(',').filter(|s| !s.trim().is_empty()).map(|s| s.trim().parse::<usize>().map_err(|e| e.to_string())).collect::<R<_>>()?;
    let count: usize = dims.iter().product();
    let data = &b[hstart + hlen..];
    if data.len() < count * 8 {
        return Err("truncated npy".into());
    }
    let v = (0..count).map(|i| f64::from_le_bytes(data[i * 8..i * 8 + 8].try_into().unwrap())).collect();
    Ok((v, dims.len()))
}

pub fn neumaier_sum(xs: &[f64]) -> f64 {
    let mut f = 0.0f64;
    let mut c = 0.0f64;
    for &x in xs {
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

#[derive(Debug)]
pub struct Model {
    pub lead_suit: Option<Vec<f64>>,
    pub lead_card: Option<Vec<f64>>,
    pub follow: Option<Vec<f64>>,
    pub discard: Option<Vec<f64>>,
    pub alpha: HashMap<String, f64>,
    pub lead_miss: Option<Vec<f64>>,
}

fn logsoft(w: &[f64], rows: &[Vec<f64>]) -> R<Vec<f64>> {
    let mut sc: Vec<f64> = Vec::with_capacity(rows.len());
    for r in rows {
        let mut acc = 0.0f64;
        for (wi, xi) in w.iter().zip(r.iter()) {
            if *xi != 0.0 {
                acc += wi * xi;
            }
        }
        sc.push(acc);
    }
    let mut it = sc.iter();
    let mut m = *it.next().ok_or("max() iterable argument is empty")?;
    for &x in it {
        if x > m {
            m = x;
        }
    }
    let exps: Vec<f64> = sc.iter().map(|&x| (x - m).exp()).collect();
    let lse = m + neumaier_sum(&exps).ln();
    Ok(sc.iter().map(|&x| x - lse).collect())
}

impl Model {
    pub fn load(path: &std::path::Path) -> R<Model> {
        let data = std::fs::read(path).map_err(|e| e.to_string())?;
        let members = read_zip(&data)?;
        let get = |k: &str| members.iter().find(|(n, _)| n == &format!("{}.npy", k)).map(|(_, b)| b);
        let w1 = |k: &str| -> R<Option<Vec<f64>>> {
            match get(k) {
                None => Ok(None),
                Some(b) => {
                    let (v, nd) = read_npy_f64(b)?;
                    if nd != 1 {
                        return Err("weights must be 1-d".into());
                    }
                    Ok(Some(v))
                }
            }
        };
        let mut alpha = HashMap::new();
        for (n, b) in &members {
            if let Some(stem) = n.strip_suffix(".npy") {
                if let Some(k) = stem.strip_prefix("alpha_") {
                    let (v, nd) = read_npy_f64(b)?;
                    if nd != 0 || v.len() != 1 {
                        return Err("alpha must be a 0-d array".into());
                    }
                    alpha.insert(k.to_string(), v[0]);
                }
            }
        }
        let lead_miss = match get("lead_miss") {
            Some(b) => Some(read_npy_f64(b)?.0),
            None => None,
        };
        Ok(Model { lead_suit: w1("lead_suit")?, lead_card: w1("lead_card")?, follow: w1("follow")?, discard: w1("discard")?, alpha, lead_miss })
    }

    pub fn lead_logp(&self, hand: &[i64], lead: i64, ctx: &LeadCtx) -> R<f64> {
        let suits: Vec<i64> = (0..4).filter(|&s| hand.iter().any(|&c| c.div_euclid(13) == s)).collect();
        let ls = lead.div_euclid(13);
        if !suits.contains(&ls) {
            return Ok(-30.0);
        }
        let mut lp = 0.0f64;
        if suits.len() > 1 {
            if let Some(w) = &self.lead_suit {
                let mut rows = Vec::new();
                for &s in &suits {
                    let f = lead_suit_feats(&suit_ranks(hand, s), ctx, s)?;
                    let mut row = vec![0.0f64; N_LS];
                    let off = if ctx.nt { 0 } else { LEAD_SUIT_BASE.len() };
                    for (k, v) in f.iter().enumerate() {
                        row[off + k] = *v;
                    }
                    rows.push(row);
                }
                let l = logsoft(w, &rows)?;
                lp += l[suits.iter().position(|&x| x == ls).unwrap()];
            }
        }
        let rd = suit_ranks(hand, ls);
        if rd.len() > 1 {
            if let Some(w) = &self.lead_card {
                let mut rows = Vec::new();
                for i in 0..rd.len() {
                    rows.push(lead_card_feats(&rd, i, ctx.nt, ctx.p_suits.contains(&ls))?);
                }
                let l = logsoft(w, &rows)?;
                let pos = rd.iter().position(|&x| x == lead.rem_euclid(13)).ok_or("ValueError: not in list")?;
                lp += l[pos];
            }
        }
        Ok(lp)
    }

    pub fn follow_logp(&self, hold: &[i64], card: i64, trick: &[i64], trump: Option<i64>, ctx: i64, gone: &BTreeSet<i64>) -> R<f64> {
        if hold.len() <= 1 {
            return Ok(0.0);
        }
        let rows = follow_feats(hold, trick, trump, ctx, gone)?;
        let w = self.follow.as_ref().ok_or("KeyError: 'follow'")?;
        let lp = logsoft(w, &rows.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>())?;
        let pos = rows.iter().position(|(c, _)| *c == card).ok_or("ValueError: not in list")?;
        Ok(lp[pos])
    }

    pub fn discard_logp(&self, hand: &[i64], card: i64, trick: &[i64], trump: Option<i64>, nt: bool, pubi: &PubInfo) -> R<f64> {
        if hand.len() <= 1 {
            return Ok(0.0);
        }
        let rows = discard_feats(hand, trick, trump, nt, pubi)?;
        let w = self.discard.as_ref().ok_or("KeyError: 'discard'")?;
        let lp = logsoft(w, &rows.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>())?;
        let pos = rows.iter().position(|(c, _)| *c == card).ok_or("ValueError: not in list")?;
        Ok(lp[pos])
    }
}

pub fn model_file() -> PathBuf {
    match std::env::var("BIQ_DECL_INFER_FILE") {
        Ok(p) => PathBuf::from(p),
        Err(_) => crate::play::learned_infer::root_dir().join("s15").join("decl_infer.npz"),
    }
}

static MODEL: LazyLock<Option<Model>> = LazyLock::new(|| {
    let p = model_file();
    if p.exists() { Model::load(&p).ok() } else { None }
});

pub fn model() -> Option<&'static Model> {
    MODEL.as_ref()
}

pub fn available() -> bool {
    model().is_some()
}

#[derive(Clone, Debug)]
pub enum Info {
    Follow(i64, bool),
    Discard(PubInfo),
}

#[derive(Clone, Debug)]
pub struct Event {
    pub who: i64,
    pub kind: char,
    pub card: i64,
    pub trick: Vec<i64>,
    pub info: Info,
    pub k: usize,
    pub gone: BTreeSet<i64>,
}

pub fn play_events(tricks: &[(i64, Vec<i64>)], hidden: &[i64], trump: Option<i64>, dummy_orig: &[i64], opp_suits: &[i64]) -> Vec<Event> {
    let _ = trump;
    let mut ev = Vec::new();
    let mut gone: BTreeSet<i64> = BTreeSet::new();
    let mut seen_suit: HashMap<i64, BTreeSet<i64>> = hidden.iter().map(|&d| (d, BTreeSet::new())).collect();
    let mut dummy_rem: BTreeSet<i64> = dummy_orig.iter().cloned().collect();
    let mut nplay: HashMap<i64, usize> = hidden.iter().map(|&d| (d, 0)).collect();
    let mut led_by: HashMap<i64, BTreeSet<i64>> = hidden.iter().map(|&d| (d, BTreeSet::new())).collect();
    for (leader, cards) in tricks {
        for (i, &c) in cards.iter().enumerate() {
            let who = (leader + i as i64).rem_euclid(4);
            if hidden.contains(&who) && i > 0 {
                let led = cards[0].div_euclid(13);
                if c.div_euclid(13) == led {
                    ev.push(Event {
                        who,
                        kind: 'f',
                        card: c,
                        trick: cards[..i].to_vec(),
                        info: Info::Follow(i as i64, !seen_suit[&who].contains(&led)),
                        k: nplay[&who],
                        gone: gone.clone(),
                    });
                } else {
                    let part = (who + 2).rem_euclid(4);
                    let pl: Vec<i64> = led_by.get(&part).map(|s| s.iter().cloned().collect()).unwrap_or_default();
                    let pubi = PubInfo {
                        pl_suits: pl,
                        dummy_len: (0..4).map(|s| dummy_rem.iter().filter(|&&x| x.div_euclid(13) == s).count() as i64).collect(),
                        opp_suits: opp_suits.to_vec(),
                    };
                    ev.push(Event { who, kind: 'd', card: c, trick: cards[..i].to_vec(), info: Info::Discard(pubi), k: nplay[&who], gone: gone.clone() });
                }
            }
            if hidden.contains(&who) {
                seen_suit.get_mut(&who).unwrap().insert(c.div_euclid(13));
                *nplay.get_mut(&who).unwrap() += 1;
                if i == 0 {
                    led_by.get_mut(&who).unwrap().insert(c.div_euclid(13));
                }
            }
            dummy_rem.remove(&c);
            gone.insert(c);
        }
    }
    ev
}

pub fn plays_of(tricks: &[(i64, Vec<i64>)], seat: i64) -> Vec<i64> {
    let mut out = Vec::new();
    for (leader, cards) in tricks {
        for (i, &c) in cards.iter().enumerate() {
            if (leader + i as i64).rem_euclid(4) == seat {
                out.push(c);
            }
        }
    }
    out
}

pub fn events_logp(m: &Model, ev: &[Event], remaining: &HashMap<i64, BTreeSet<i64>>, plays: &HashMap<i64, Vec<i64>>, trump: Option<i64>, nt: bool) -> R<f64> {
    let mut lp = 0.0f64;
    for e in ev {
        let mut hand: BTreeSet<i64> = remaining.get(&e.who).ok_or("KeyError: remaining")?.clone();
        let pl = plays.get(&e.who).ok_or("KeyError: plays")?;
        if e.k <= pl.len() {
            hand.extend(pl[e.k..].iter().cloned());
        }
        match &e.info {
            Info::Follow(pos, first) => {
                let hold: Vec<i64> = hand.iter().cloned().filter(|&x| x.div_euclid(13) == e.card.div_euclid(13)).collect();
                let ctx = follow_ctx(*pos, *first, hold.len() as i64, trump.is_some() && Some(e.card.div_euclid(13)) == trump);
                lp += m.follow_logp(&hold, e.card, &e.trick, trump, ctx, &e.gone)?;
            }
            Info::Discard(p) => {
                let h: Vec<i64> = hand.iter().cloned().collect();
                lp += m.discard_logp(&h, e.card, &e.trick, trump, nt, p)?;
            }
        }
    }
    Ok(lp)
}
