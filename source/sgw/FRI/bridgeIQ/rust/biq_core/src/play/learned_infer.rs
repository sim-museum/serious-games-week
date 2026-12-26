// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::Bid;
use iq_common::pyrandom::PyRandom;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

type R<T> = Result<T, String>;

pub const N_BIDS: usize = 35;
pub const TYPES: [&str; 4] = ["rival", "refprog", "biq", "other"];
pub const SYSTEMS: [&str; 8] = ["RIVAL", "SAYC", "TwoOverOne", "Precision90M", "StandardAcol", "StandardFrench", "other", "unknown"];
pub const OFF_BID: i64 = 0;
pub const OFF_DBL: i64 = OFF_BID + N_BIDS as i64 * 4;
pub const OFF_RDBL: i64 = OFF_DBL + N_BIDS as i64 * 4;
pub const OFF_POVER: i64 = OFF_RDBL + N_BIDS as i64 * 4;
pub const OFF_OPASS: i64 = OFF_POVER + N_BIDS as i64 * 4;
pub const OFF_DONE: i64 = OFF_OPASS + 4;
pub const OFF_NEXT: i64 = OFF_DONE + 1;
pub const OFF_DEALER: i64 = OFF_NEXT + 4;
pub const OFF_VUL: i64 = OFF_DEALER + 4;
pub const OFF_CARDS: i64 = OFF_VUL + 2;
pub const OFF_MYLEN: i64 = OFF_CARDS + 52;
pub const OFF_MYHCP: i64 = OFF_MYLEN + 56;
pub const OFF_TYPE: i64 = OFF_MYHCP + 38;
pub const OFF_SYS: i64 = OFF_TYPE + 12;
pub const N_FEAT: usize = (OFF_SYS + 2 * SYSTEMS.len() as i64) as usize;
pub const GROUPS: [usize; 5] = [14, 14, 14, 14, 38];
pub const N_OUT: usize = 3 * (14 * 4 + 38);
pub const HCP_OF_RANK: [i64; 13] = [4, 3, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];

pub fn group_off() -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    let mut o = 0;
    for _ in 0..3 {
        for g in GROUPS {
            v.push((o, o + g));
            o += g;
        }
    }
    v
}

pub fn py_strip(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || ('\x1c'..='\x1f').contains(&c))
}

#[derive(Clone, Debug)]
pub enum CallArg {
    Code(i64),
    Str(String),
    Bid(Bid),
}

pub fn call_code_str(s: &str) -> R<i64> {
    let up = s.to_uppercase();
    let s = py_strip(&up).trim_end_matches('~').to_string();
    match s.as_str() {
        "P" | "PASS" | "-" | "--" => return Ok(0),
        "X" | "DBL" => return Ok(1),
        "XX" | "RDBL" => return Ok(2),
        _ => {}
    }
    let mut it = s.chars();
    let c0 = it.next().ok_or("IndexError: string index out of range")?;
    let lv = c0.to_digit(10).ok_or("ValueError: invalid literal for int()")? as i64;
    let c1 = it.next().ok_or("IndexError: string index out of range")?;
    let st = match c1 {
        'C' => 0,
        'D' => 1,
        'H' => 2,
        'S' => 3,
        'N' => 4,
        _ => return Err("KeyError".into()),
    };
    Ok(3 + (lv - 1) * 5 + st)
}

pub fn call_code_bid(bid: &Bid) -> R<i64> {
    if bid.is_pass {
        return Ok(0);
    }
    if bid.is_double {
        return Ok(1);
    }
    if bid.is_redouble {
        return Ok(2);
    }
    let suit = bid.suit.ok_or("TypeError: int() argument must be a number, not 'NoneType'")?;
    let st = match suit {
        3 => 0,
        2 => 1,
        1 => 2,
        0 => 3,
        4 => 4,
        _ => return Err("KeyError".into()),
    };
    Ok(3 + (bid.level - 1) * 5 + st)
}

pub fn call_code(c: &CallArg) -> R<i64> {
    match c {
        CallArg::Code(i) => Ok(*i),
        CallArg::Str(s) => call_code_str(s),
        CallArg::Bid(b) => call_code_bid(b),
    }
}

pub fn sys_index(name: Option<&str>) -> usize {
    let unknown = SYSTEMS.iter().position(|s| *s == "unknown").unwrap();
    match name {
        None => unknown,
        Some("") => unknown,
        Some(n) => SYSTEMS.iter().position(|s| *s == n).unwrap_or(SYSTEMS.iter().position(|s| *s == "other").unwrap()),
    }
}

fn pymod4(x: i64) -> i64 {
    x.rem_euclid(4)
}

#[allow(clippy::too_many_arguments)]
pub fn active_features(calls: &[i64], dealer: i64, viewer: i64, vul_ns: bool, vul_ew: bool, cards: &[i64], seat_types: &[String],
                       seat_sys: &[Option<String>], done: Option<bool>) -> R<Vec<i64>> {
    let mut f: Vec<i64> = Vec::new();
    let mut last_bid: i64 = -1;
    let mut any_bid = false;
    let mut seat = dealer;
    let mut passes = 0;
    for &c in calls {
        let r = pymod4(seat - viewer);
        if c == 0 {
            passes += 1;
            if any_bid {
                f.push(OFF_POVER + last_bid * 4 + r);
            } else {
                f.push(OFF_OPASS + r);
            }
        } else if c == 1 {
            passes = 0;
            if last_bid >= 0 {
                f.push(OFF_DBL + last_bid * 4 + r);
            }
        } else if c == 2 {
            passes = 0;
            if last_bid >= 0 {
                f.push(OFF_RDBL + last_bid * 4 + r);
            }
        } else {
            passes = 0;
            last_bid = c - 3;
            any_bid = true;
            f.push(OFF_BID + last_bid * 4 + r);
        }
        seat = pymod4(seat + 1);
    }
    let done = done.unwrap_or((any_bid && passes >= 3) || (!any_bid && passes >= 4));
    if done {
        f.push(OFF_DONE);
    } else {
        f.push(OFF_NEXT + pymod4(seat - viewer));
    }
    f.push(OFF_DEALER + pymod4(dealer - viewer));
    let we_ns = viewer.rem_euclid(2) == 0;
    if if we_ns { vul_ns } else { vul_ew } {
        f.push(OFF_VUL);
    }
    if if we_ns { vul_ew } else { vul_ns } {
        f.push(OFF_VUL + 1);
    }
    let mut lens = [0i64; 4];
    let mut hcp = 0i64;
    for &c in cards {
        f.push(OFF_CARDS + c);
        if !(0..52).contains(&c) {
            return Err("IndexError: card code out of range".into());
        }
        lens[(c / 13) as usize] += 1;
        hcp += HCP_OF_RANK[(c % 13) as usize];
    }
    for s in 0..4 {
        f.push(OFF_MYLEN + s as i64 * 14 + lens[s]);
    }
    f.push(OFF_MYHCP + hcp);
    for r in 1..=3i64 {
        let t = seat_types.get(((viewer + r).rem_euclid(4)) as usize).ok_or("IndexError: list index out of range")?;
        f.push(OFF_TYPE + (r - 1) * 4 + TYPES.iter().position(|x| x == t).unwrap_or(3) as i64);
    }
    let s0 = seat_sys.get(viewer.rem_euclid(4) as usize).ok_or("IndexError: list index out of range")?;
    f.push(OFF_SYS + sys_index(s0.as_deref()) as i64);
    let s1 = seat_sys.get((viewer + 1).rem_euclid(4) as usize).ok_or("IndexError: list index out of range")?;
    f.push(OFF_SYS + SYSTEMS.len() as i64 + sys_index(s1.as_deref()) as i64);
    Ok(f)
}

pub fn targets(hands_by_seat: &[Vec<i64>], viewer: i64) -> R<Vec<i64>> {
    let mut out = Vec::new();
    for r in 1..=3i64 {
        let h = hands_by_seat.get((viewer + r).rem_euclid(4) as usize).ok_or("IndexError")?;
        let mut lens = [0i64; 4];
        let mut hcp = 0;
        for &c in h {
            if !(0..52).contains(&c) {
                return Err("IndexError".into());
            }
            lens[(c / 13) as usize] += 1;
            hcp += HCP_OF_RANK[(c % 13) as usize];
        }
        out.extend_from_slice(&lens);
        out.push(hcp);
    }
    Ok(out)
}

macro_rules! pairwise {
    ($name:ident, $t:ty) => {
        fn $name(a: &[$t]) -> $t {
            let n = a.len();
            if n < 8 {
                let mut res: $t = 0.0;
                for &x in a {
                    res += x;
                }
                res
            } else if n <= 128 {
                let mut r = [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]];
                let mut i = 8;
                while i < n - (n % 8) {
                    for j in 0..8 {
                        r[j] += a[i + j];
                    }
                    i += 8;
                }
                let mut res = ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]));
                while i < n {
                    res += a[i];
                    i += 1;
                }
                res
            } else {
                let mut n2 = n / 2;
                n2 -= n2 % 8;
                $name(&a[..n2]) + $name(&a[n2..])
            }
        }
    };
}
pairwise!(pw64, f64);
pairwise!(pw32, f32);

pub fn np_sum_f64(a: &[f64]) -> f64 {
    0.0 + pw64(a)
}

pub fn np_sum_f32(a: &[f32]) -> f32 {
    0.0 + pw32(a)
}

fn u16le(b: &[u8], o: usize) -> R<usize> {
    b.get(o..o + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as usize).ok_or_else(|| "truncated zip".to_string())
}
fn u32le(b: &[u8], o: usize) -> R<usize> {
    b.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize).ok_or_else(|| "truncated zip".to_string())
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
    let count = u16le(data, e + 10)?;
    let mut o = u32le(data, e + 16)?;
    let mut out = Vec::new();
    for _ in 0..count {
        if o + 46 > data.len() || data[o..o + 4] != [0x50, 0x4b, 0x01, 0x02] {
            return Err("bad central directory".into());
        }
        let method = u16le(data, o + 10)?;
        let csize = u32le(data, o + 20)?;
        let nlen = u16le(data, o + 28)?;
        let elen = u16le(data, o + 30)?;
        let clen = u16le(data, o + 32)?;
        let lho = u32le(data, o + 42)?;
        let name = String::from_utf8_lossy(data.get(o + 46..o + 46 + nlen).ok_or("truncated zip")?).to_string();
        let ln = u16le(data, lho + 26)?;
        let le = u16le(data, lho + 28)?;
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

#[derive(Clone, Debug)]
pub struct Npy {
    pub descr: String,
    pub shape: Vec<usize>,
    pub data: Vec<u8>,
}

fn parse_npy(b: &[u8]) -> R<Npy> {
    if b.len() < 10 || &b[..6] != b"\x93NUMPY" {
        return Err("not an npy file".into());
    }
    let major = b[6];
    let (hlen, hstart) = if major == 1 { (u16le(b, 8)?, 10) } else { (u32le(b, 8)?, 12) };
    let header = std::str::from_utf8(b.get(hstart..hstart + hlen).ok_or("truncated npy")?).map_err(|e| e.to_string())?;
    let dpos = header.find("descr").ok_or("no descr")?;
    let rest = &header[dpos + 5..];
    let colon = rest.find(':').ok_or("bad descr")?;
    let rest = &rest[colon + 1..];
    let q = rest.find(['\'', '"']).ok_or("bad descr")?;
    let quote = rest.as_bytes()[q] as char;
    let rest2 = &rest[q + 1..];
    let q2 = rest2.find(quote).ok_or("bad descr")?;
    let descr = rest2[..q2].to_string();
    let fortran = header.contains("'fortran_order': True") || header.contains("\"fortran_order\": true");
    let sp = header.find("shape").ok_or("no shape")?;
    let open = header[sp..].find('(').ok_or("no shape tuple")? + sp;
    let close = header[open..].find(')').ok_or("no shape tuple")? + open;
    let shape: Vec<usize> = header[open + 1..close].split(',').filter(|s| !s.trim().is_empty()).map(|s| s.trim().parse::<usize>().map_err(|e| e.to_string())).collect::<R<_>>()?;
    let count: usize = shape.iter().product();
    let isz = match descr.as_str() {
        "<f4" | "<i4" | "<u4" => 4,
        "<f8" | "<i8" | "<u8" => 8,
        d if d.starts_with("<U") => 4 * d[2..].parse::<usize>().map_err(|e| e.to_string())?,
        _ => return Err(format!("unsupported dtype {}", descr)),
    };
    let body = &b[hstart + hlen..];
    if body.len() < count * isz {
        return Err("truncated npy".into());
    }
    let mut data = body[..count * isz].to_vec();
    if fortran && shape.len() == 2 {
        let (r, c) = (shape[0], shape[1]);
        let mut t = vec![0u8; data.len()];
        for i in 0..r {
            for j in 0..c {
                t[(i * c + j) * isz..(i * c + j + 1) * isz].copy_from_slice(&data[(j * r + i) * isz..(j * r + i + 1) * isz]);
            }
        }
        data = t;
    } else if fortran && shape.len() > 2 {
        return Err("fortran order".into());
    }
    Ok(Npy { descr, shape, data })
}

pub fn read_npz(path: &Path) -> R<Vec<(String, R<Npy>)>> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for (n, b) in read_zip(&data)? {
        if let Some(stem) = n.strip_suffix(".npy") {
            out.push((stem.to_string(), parse_npy(&b)));
        }
    }
    Ok(out)
}

pub fn npz_get<'a>(z: &'a [(String, R<Npy>)], k: &str) -> R<&'a Npy> {
    match z.iter().find(|(n, _)| n == k) {
        Some((_, Ok(a))) => Ok(a),
        Some((_, Err(e))) => Err(e.clone()),
        None => Err(format!("KeyError: {}", k)),
    }
}

impl Npy {
    pub fn f32s(&self) -> R<Vec<f32>> {
        if self.descr != "<f4" {
            return Err("not float32".into());
        }
        Ok(self.data.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
    }
    pub fn f64s(&self) -> R<Vec<f64>> {
        if self.descr != "<f8" {
            return Err("not float64".into());
        }
        Ok(self.data.chunks_exact(8).map(|c| f64::from_le_bytes(c[..8].try_into().unwrap())).collect())
    }
    pub fn scalar_str(&self) -> R<String> {
        if !self.descr.starts_with("<U") || !self.shape.is_empty() {
            return Err("not a 0-d unicode array".into());
        }
        let mut s = String::new();
        for c in self.data.chunks_exact(4) {
            let u = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
            s.push(char::from_u32(u).ok_or("bad code point")?);
        }
        Ok(s.trim_end_matches('\0').to_string())
    }
}

#[derive(Debug)]
pub struct Mlp {
    pub w: Vec<(usize, usize, Vec<f32>)>,
    pub b: Vec<Vec<f32>>,
}

fn relu(v: &mut [f32]) {
    for x in v.iter_mut() {
        *x = if *x > 0.0 || x.is_nan() { *x } else { 0.0 };
    }
}

impl Mlp {
    pub fn load(path: &Path) -> R<Mlp> {
        let z = read_npz(path)?;
        let n = z.iter().filter(|(k, _)| k.starts_with('W')).count();
        let mut w = Vec::new();
        let mut b = Vec::new();
        for i in 0..n {
            let wi = npz_get(&z, &format!("W{}", i))?;
            if wi.shape.len() != 2 {
                return Err("weights must be 2-d".into());
            }
            w.push((wi.shape[0], wi.shape[1], wi.f32s()?));
        }
        for i in 0..n {
            let bi = npz_get(&z, &format!("b{}", i))?;
            if bi.shape.len() != 1 {
                return Err("bias must be 1-d".into());
            }
            b.push(bi.f32s()?);
        }
        if z.iter().any(|(k, _)| k == "meta") {
            let s = npz_get(&z, "meta")?.scalar_str()?;
            serde_json::from_str::<serde_json::Value>(&s).map_err(|e| e.to_string())?;
        }
        Ok(Mlp { w, b })
    }

    pub fn forward_active(&self, active: &[usize]) -> R<Vec<f32>> {
        let mut idx: Vec<usize> = active.to_vec();
        idx.sort_unstable();
        idx.dedup();
        let nl = self.w.len();
        if nl == 0 {
            return Err("no layers".into());
        }
        let (r0, c0, w0) = &self.w[0];
        if *r0 != N_FEAT || self.b[0].len() != *c0 {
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
            h[j] += self.b[0][j];
        }
        if nl > 1 {
            relu(&mut h);
        }
        for l in 1..nl {
            let (r, c, w) = &self.w[l];
            if *r != h.len() || self.b[l].len() != *c {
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
                o[j] += self.b[l][j];
            }
            if l < nl - 1 {
                relu(&mut o);
            }
            h = o;
        }
        Ok(h)
    }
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
        let ls = np_sum_f32(&e).ln();
        out.push(z.iter().map(|v| v - ls).collect());
    }
    Ok(out)
}

struct State {
    dir: Option<PathBuf>,
    tried: bool,
    model: Option<Arc<Mlp>>,
}
static STATE: Mutex<State> = Mutex::new(State { dir: None, tried: false, model: None });

fn default_dir() -> PathBuf {
    root_dir()
}

pub fn root_dir() -> PathBuf {
    match std::env::var("BIQ_LEARNED_INFER_DIR") {
        Ok(p) => PathBuf::from(p),
        Err(_) => PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/".into())).join("bridge_data").join("learned_infer"),
    }
}

pub fn dir() -> PathBuf {
    let mut s = STATE.lock().unwrap();
    s.dir.get_or_insert_with(default_dir).clone()
}

pub fn reset_for_test(dir: Option<PathBuf>) {
    let mut s = STATE.lock().unwrap();
    s.dir = Some(dir.unwrap_or_else(default_dir));
    s.tried = false;
    s.model = None;
}

pub fn model() -> Option<Arc<Mlp>> {
    let mut s = STATE.lock().unwrap();
    if !s.tried {
        s.tried = true;
        let p = s.dir.get_or_insert_with(default_dir).join("model.npz");
        if p.exists() {
            s.model = Mlp::load(&p).ok().map(Arc::new);
        }
    }
    s.model.clone()
}

pub fn available() -> bool {
    model().is_some()
}

pub fn runtime_seat_types() -> Vec<String> {
    let mut t: Vec<String> = vec!["refprog".into(); 4];
    let spec = std::env::var("BIQ_LEARNED_INFER_SEATS").unwrap_or_default();
    for part in spec.split(',') {
        if let Some((k, v)) = part.split_once('=') {
            let ku = py_strip(k).to_uppercase();
            if let Some(c) = ku.chars().next() {
                if let Some(i) = "NESW".find(c) {
                    t[i] = py_strip(v).to_lowercase();
                }
            }
        }
    }
    t
}

static OVERRIDE_TYPES: Mutex<Option<Vec<String>>> = Mutex::new(None);

pub fn set_seat_types(types: Option<&[String]>) {
    *OVERRIDE_TYPES.lock().unwrap() = match types {
        Some(t) if !t.is_empty() => Some(t.to_vec()),
        _ => None,
    };
}

pub type Provider = Arc<dyn Fn() -> Result<Option<Vec<String>>, String> + Send + Sync>;
static PROVIDER: Mutex<Option<Provider>> = Mutex::new(None);

pub fn set_seat_provider(f: Option<Provider>) {
    *PROVIDER.lock().unwrap() = f;
}

pub fn types_from_players(players: &[Option<(String, String)>], rival_names: &mut dyn FnMut() -> R<Vec<String>>) -> R<Vec<String>> {
    let mut out = Vec::new();
    for s in 0..4 {
        let (kind, name) = match players.get(s).and_then(|p| p.as_ref()) {
            Some((k, n)) => (k.to_lowercase(), n.to_lowercase()),
            None => ("computer".to_string(), String::new()),
        };
        if kind == "human" {
            out.push("other".to_string());
        } else if kind == "external" {
            let names = rival_names()?;
            out.push(if names.iter().any(|n| name.contains(n.as_str())) { "rival".to_string() } else { "refprog".to_string() });
        } else {
            out.push("biq".to_string());
        }
    }
    Ok(out)
}

pub fn seat_types() -> Vec<String> {
    if let Some(t) = OVERRIDE_TYPES.lock().unwrap().clone() {
        return t;
    }
    if py_strip(&std::env::var("BIQ_LEARNED_INFER_SEATS").unwrap_or_default()).is_empty() {
        let p = PROVIDER.lock().unwrap().clone();
        if let Some(p) = p {
            if let Ok(Some(t)) = p() {
                if t.len() == 4 {
                    return t.iter().map(|x| py_strip(x).to_lowercase()).collect();
                }
            }
        }
    }
    runtime_seat_types()
}

#[derive(Clone, Debug)]
pub struct SeatPred {
    pub len: Vec<f32>,
    pub hcp: Vec<f32>,
}

#[allow(clippy::too_many_arguments)]
pub fn predict(calls: &[CallArg], dealer: i64, viewer: i64, vul_ns: bool, vul_ew: bool, cards: &[i64], types: Option<&[String]>,
               systems: Option<&[Option<String>]>, done: Option<bool>) -> R<Option<Vec<(i64, SeatPred)>>> {
    let m = match model() {
        Some(m) => m,
        None => return Ok(None),
    };
    let types: Vec<String> = match types {
        Some(t) if !t.is_empty() => t.to_vec(),
        _ => seat_types(),
    };
    let systems: Vec<Option<String>> = match systems {
        Some(s) if !s.is_empty() => s.to_vec(),
        _ => vec![Some("unknown".to_string()); 4],
    };
    let mut sys2: Vec<Option<String>> = Vec::new();
    for i in 0..4 {
        let t = types.get(i).ok_or("IndexError: list index out of range")?;
        sys2.push(if t == "rival" { Some("RIVAL".to_string()) } else { systems.get(i).ok_or("IndexError: list index out of range")?.clone() });
    }
    let codes: Vec<i64> = calls.iter().map(call_code).collect::<R<_>>()?;
    let f = active_features(&codes, dealer, viewer, vul_ns, vul_ew, cards, &types, &sys2, done)?;
    let mut idx = Vec::new();
    for i in f {
        if i < 0 || i as usize >= N_FEAT {
            return Err("IndexError: feature index out of range".into());
        }
        idx.push(i as usize);
    }
    let logits = m.forward_active(&idx)?;
    let lp = group_log_softmax(&logits)?;
    let mut out = Vec::new();
    for r in 1..=3usize {
        let g = &lp[(r - 1) * 5..(r - 1) * 5 + 5];
        let mut len = Vec::new();
        for s in 0..4 {
            len.extend(g[s].iter().map(|v| v.exp()));
        }
        let hcp: Vec<f32> = g[4].iter().map(|v| v.exp()).collect();
        out.push((r as i64, SeatPred { len, hcp }));
    }
    Ok(Some(out))
}

fn comb(n: u64, k: u64) -> f64 {
    if k > n {
        return 0.0;
    }
    let k = k.min(n - k);
    let mut r: u128 = 1;
    for i in 0..k as u128 {
        r = r * (n as u128 - i) / (i + 1);
    }
    r as f64
}

pub fn prior_tables(my_cards: &[i64]) -> (Vec<f64>, Vec<f64>) {
    let mine: std::collections::BTreeSet<i64> = my_cards.iter().cloned().collect();
    let unseen: Vec<i64> = (0..52).filter(|c| !mine.contains(c)).collect();
    let n = unseen.len() as i64;
    let mut lens = vec![0.0f64; 56];
    for s in 0..4usize {
        let u = unseen.iter().filter(|&&c| (c / 13) as usize == s).count() as i64;
        for k in 0..=(13.min(u)) {
            if 13 - k <= n - u {
                lens[s * 14 + k as usize] = comb(u as u64, k as u64) * comb((n - u) as u64, (13 - k) as u64);
            }
        }
        let sum = np_sum_f64(&lens[s * 14..s * 14 + 14]);
        for k in 0..14 {
            lens[s * 14 + k] /= sum;
        }
    }
    let pts: Vec<i64> = unseen.iter().map(|&c| HCP_OF_RANK[(c % 13) as usize]).filter(|&p| p > 0).collect();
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
    let mut hcp = vec![0.0f64; 38];
    for j in 0..=(13.min(np_ as i64)) {
        if 13 - j <= spots {
            let c = comb(spots as u64, (13 - j) as u64);
            for h in 0..38 {
                hcp[h] += ways[j as usize][h] * c;
            }
        }
    }
    let sum = np_sum_f64(&hcp);
    for h in hcp.iter_mut() {
        *h /= sum;
    }
    (lens, hcp)
}

#[derive(Clone, Debug)]
pub struct PredIn {
    pub len: Vec<f64>,
    pub hcp: Vec<f64>,
    pub f32: bool,
}

pub type Tab = (Vec<f64>, Vec<f64>);
pub type Tables = Vec<(i64, Tab)>;

pub fn logratio_tables(pred: &[(i64, PredIn)], prior: &Tab, eps: f64, lo: f64, hi: f64) -> Tables {
    let mut out = Vec::new();
    for (r, p) in pred {
        let mut tabs: Vec<Vec<f64>> = Vec::new();
        for (pk, qk) in [(&p.len, &prior.0), (&p.hcp, &prior.1)] {
            let omeps = 1.0 - eps;
            let v: Vec<f64> = pk
                .iter()
                .zip(qk.iter())
                .map(|(&pv, &q0)| {
                    let q = if q0.is_nan() { q0 } else if q0 < 1e-12 { 1e-12 } else { q0 };
                    let a: f64 = if p.f32 { ((omeps as f32) * (pv as f32)) as f64 } else { omeps * pv };
                    let m = a + eps * q;
                    let d = m.ln() - q.ln();
                    if d.is_nan() { d } else { d.max(lo).min(hi) }
                })
                .collect();
            tabs.push(v);
        }
        let h = tabs.pop().unwrap();
        let l = tabs.pop().unwrap();
        out.push((*r, (l, h)));
    }
    out
}

fn counts(h: &[i64]) -> R<([usize; 4], usize)> {
    let mut lens = [0usize; 4];
    let mut hcp = 0i64;
    for &c in h {
        if !(0..52).contains(&c) {
            return Err("IndexError: card code out of range".into());
        }
        lens[(c / 13) as usize] += 1;
        hcp += HCP_OF_RANK[(c % 13) as usize];
    }
    Ok((lens, hcp as usize))
}

fn seat_total(t: &Tab, h: &[i64]) -> R<f64> {
    let (lens, hcp) = counts(h)?;
    if lens.iter().any(|&l| l > 13) {
        return Err("IndexError: index out of bounds".into());
    }
    let hv = *t.1.get(hcp).ok_or("IndexError: index out of bounds")?;
    Ok(t.0[lens[0]] + t.0[14 + lens[1]] + t.0[28 + lens[2]] + t.0[42 + lens[3]] + hv)
}

pub fn layout_logratio(tables: &Tables, layout: &[(i64, Vec<i64>)], viewer: i64, alpha: f64) -> R<f64> {
    let mut tot = 0.0f64;
    for (r, t) in tables {
        let seat = (viewer + r).rem_euclid(4);
        let h = layout.iter().find(|(s, _)| *s == seat).map(|(_, h)| h).ok_or("KeyError")?;
        tot += seat_total(t, h)?;
    }
    Ok(alpha * tot)
}

#[allow(clippy::too_many_arguments)]
pub fn sample_layouts(tables: &Tables, my_cards: &[i64], viewer: i64, n: i64, rng: &mut PyRandom, burn: i64, thin: i64, alpha: f64) -> R<Vec<Vec<(i64, Vec<i64>)>>> {
    let mine: std::collections::BTreeSet<i64> = my_cards.iter().cloned().collect();
    let mut unseen: Vec<i64> = (0..52).filter(|c| !mine.contains(c)).collect();
    rng.shuffle(&mut unseen);
    let hidden: Vec<i64> = (1..=3i64).map(|r| (viewer + r).rem_euclid(4)).collect();
    let mut hands: Vec<Vec<i64>> = Vec::new();
    for i in 0..3usize {
        let a = (13 * i).min(unseen.len());
        let b = (13 * (i + 1)).min(unseen.len());
        hands.push(unseen[a..b].to_vec());
    }
    let tab_of = |s: i64| -> R<&Tab> {
        let rel = (s - viewer).rem_euclid(4);
        tables.iter().find(|(r, _)| *r == rel).map(|(_, t)| t).ok_or_else(|| "KeyError".to_string())
    };
    let seat_lr = |s: i64, h: &[i64]| -> R<f64> { Ok(alpha * seat_total(tab_of(s)?, h)?) };
    let mut cur: Vec<f64> = Vec::new();
    for i in 0..3 {
        cur.push(seat_lr(hidden[i], &hands[i])?);
    }
    let mut out = Vec::new();
    let mut steps: i64 = 0;
    let total = burn + n * thin;
    while steps < total {
        let pair = rng.sample(&hidden, 2);
        let ia = hidden.iter().position(|&x| x == pair[0]).unwrap();
        let ib = hidden.iter().position(|&x| x == pair[1]).unwrap();
        let i = rng.randrange(0, 13) as usize;
        let j = rng.randrange(0, 13) as usize;
        if i >= hands[ia].len() || j >= hands[ib].len() {
            return Err("IndexError: list index out of range".into());
        }
        let (x, y) = (hands[ia][i], hands[ib][j]);
        hands[ia][i] = y;
        hands[ib][j] = x;
        let na = seat_lr(pair[0], &hands[ia])?;
        let nb = seat_lr(pair[1], &hands[ib])?;
        let d = na + nb - cur[ia] - cur[ib];
        if d >= 0.0 || rng.random() < d.exp() {
            cur[ia] = na;
            cur[ib] = nb;
        } else {
            hands[ia][i] = x;
            hands[ib][j] = y;
        }
        steps += 1;
        if steps > burn {
            if thin == 0 {
                return Err("ZeroDivisionError".into());
            }
            if (steps - burn).rem_euclid(thin) == 0 {
                out.push((0..3).map(|k| (hidden[k], hands[k].clone())).collect());
            }
        }
    }
    Ok(out)
}
