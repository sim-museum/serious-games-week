// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(non_snake_case)]

use super::side_systems::SysArg;
use super::Fun;
use crate::bidder_base::AuctionState;
use crate::models::{suit_to_char, Bid, NOTRUMP};
use serde_json::Value;
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub const MIN_N: [(&str, i64); 3] = [("K1", 20), ("K2", 30), ("K3", 40)];

static TABLES: Mutex<Option<HashMap<String, Arc<Value>>>> = Mutex::new(None);

pub fn path_for(data_dir: &Path, system: &str) -> PathBuf {
    if system == "SAYC" {
        data_dir.join("biq_partner_profiles.json.gz")
    } else {
        data_dir.join(format!("biq_partner_profiles_{system}.json.gz"))
    }
}

pub fn system_name(system: &SysArg) -> String {
    match system {
        SysArg::Obj(o) => o.name.clone(),
        SysArg::Name(n) if !n.is_empty() => n.clone(),
        _ => "SAYC".to_string(),
    }
}

pub fn call_key(b: &Bid) -> Result<String, String> {
    if b.is_pass {
        return Ok("P".into());
    }
    if b.is_double {
        return Ok("X".into());
    }
    if b.is_redouble {
        return Ok("XX".into());
    }
    let Some(suit) = b.suit else { return Err("AttributeError: 'NoneType' has no attribute 'value'".into()) };
    let s = if suit == NOTRUMP { "NT".to_string() } else { suit_to_char(suit).to_string() };
    Ok(format!("{}{}", b.level, s))
}

pub fn context(calls: &[String], dealer_value: i64, seat_value: i64) -> Vec<String> {
    let rel = ["M", "L", "P", "R"];
    let mut out = Vec::new();
    let mut s = dealer_value;
    for k in calls {
        out.push(format!("{}:{}", rel[(s - seat_value).rem_euclid(4) as usize], k));
        s = (s + 1).rem_euclid(4);
    }
    out
}

pub fn keys(ctx: &[String]) -> Vec<(String, String)> {
    let nonpass: Vec<&str> = ctx.iter().map(|s| s.as_str()).filter(|t| !t.ends_with(":P")).collect();
    let first = |t: &str| t.chars().next();
    let ours: Vec<&str> = nonpass.iter().copied().filter(|t| matches!(first(t), Some('M') | Some('P'))).collect();
    let n_opp = nonpass.iter().filter(|t| matches!(first(t), Some('L') | Some('R'))).count() as i64;
    let or_dash = |s: String| if s.is_empty() { "-".to_string() } else { s };
    let k1 = or_dash(ctx.join(" "));
    let k2 = or_dash(nonpass.join(" "));
    let k3 = format!("{} | opp {}", or_dash(ours.join(" ")), n_opp.min(2));
    vec![("K1".into(), k1), ("K2".into(), k2), ("K3".into(), k3)]
}

pub fn pack(hcp: i64, lens: &[i64]) -> i64 {
    (hcp << 16) | (lens[0] << 12) | (lens[1] << 8) | (lens[2] << 4) | lens[3]
}

pub fn unpack(v: i64) -> (i64, [i64; 4]) {
    (v >> 16, [(v >> 12) & 15, (v >> 8) & 15, (v >> 4) & 15, v & 15])
}

fn round1(x: f64) -> f64 {
    format!("{x:.1}").parse().unwrap()
}

pub struct Summary {
    pub n: i64,
    pub hcp: Vec<i64>,
    pub hcp_mean: f64,
    pub len: Vec<Vec<i64>>,
    pub len_mean: Vec<f64>,
}

pub fn summarize(samples: &[i64]) -> Result<Summary, String> {
    let mut hs: Vec<i64> = samples.iter().map(|v| v >> 16).collect();
    hs.sort();
    let n = hs.len();
    let pct = |v: &[i64], p: f64| -> Result<i64, String> {
        let i = ((p * n as f64) as i64).min(n as i64 - 1);
        if i < 0 || i >= n as i64 {
            return Err("IndexError".into());
        }
        Ok(v[i as usize])
    };
    let mut hcp = Vec::new();
    for p in [0.1, 0.25, 0.5, 0.75, 0.9] {
        hcp.push(pct(&hs, p)?);
    }
    let sum: i64 = hs.iter().sum();
    let hcp_mean = round1(sum as f64 / n as f64);
    let mut out = Summary { n: n as i64, hcp, hcp_mean, len: vec![], len_mean: vec![] };
    for i in 0..4 {
        let sh = 12 - 4 * i;
        let mut ls: Vec<i64> = samples.iter().map(|v| (v >> sh) & 15).collect();
        ls.sort();
        let mut row = Vec::new();
        for p in [0.1, 0.5, 0.9] {
            row.push(pct(&ls, p)?);
        }
        out.len.push(row);
        out.len_mean.push(round1(ls.iter().sum::<i64>() as f64 / n as f64));
    }
    Ok(out)
}

pub fn _table(data_dir: &Path, system: &str) -> Arc<Value> {
    let mut g = TABLES.lock().unwrap();
    let m = g.get_or_insert_with(HashMap::new);
    if let Some(t) = m.get(system) {
        return t.clone();
    }
    let path = match std::env::var("BIQ_PARTNER_PROFILES") {
        Ok(p) if !p.is_empty() => PathBuf::from(p),
        _ => path_for(data_dir, system),
    };
    let load = || -> Option<Value> {
        let raw = std::fs::read(&path).ok()?;
        let mut text = String::new();
        flate2::read::MultiGzDecoder::new(&raw[..]).read_to_string(&mut text).ok()?;
        serde_json::from_str(&text).ok()
    };
    let t = Arc::new(load().unwrap_or_else(|| serde_json::json!({"profiles": {}})));
    m.insert(system.to_string(), t.clone());
    t
}

pub fn set_table(table: Value, system: &str) {
    let mut g = TABLES.lock().unwrap();
    g.get_or_insert_with(HashMap::new).insert(system.to_string(), Arc::new(table));
}

pub fn reset() {
    *TABLES.lock().unwrap() = None;
}

pub fn sha1_hex(data: &[u8]) -> String {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

pub fn bidder_fingerprint(backend_dir: &Path) -> Result<String, String> {
    let bytes = std::fs::read(backend_dir.join("native_bidder.py")).map_err(|e| e.to_string())?;
    Ok(sha1_hex(&bytes)[..10].to_string())
}

pub fn built_with(data_dir: &Path, system: &str) -> Value {
    _table(data_dir, system).get("bidder").cloned().unwrap_or_else(|| Value::String(String::new()))
}

pub fn lookup(data_dir: &Path, ctx: &[String], system: &str) -> Result<Option<(Value, &'static str)>, String> {
    let t = _table(data_dir, system);
    let empty = serde_json::Map::new();
    let profs = t.get("profiles").and_then(|p| p.as_object()).unwrap_or(&empty);
    for (lvl, k) in keys(ctx) {
        if let Some(p) = profs.get(&format!("{lvl} {k}")) {
            let n = p.get("n").ok_or("KeyError: 'n'")?.as_f64().ok_or("TypeError")?;
            let min = MIN_N.iter().find(|(l, _)| *l == lvl).unwrap();
            if n >= min.1 as f64 {
                return Ok(Some((p.clone(), min.0)));
            }
        }
    }
    Ok(None)
}

fn with_level(p: &Value, level: &str) -> Value {
    let mut m = p.as_object().cloned().unwrap_or_default();
    m.insert("level".to_string(), Value::String(level.to_string()));
    Value::Object(m)
}

pub fn partner_view(data_dir: &Path, state: &AuctionState, system: &SysArg) -> Result<Option<Value>, String> {
    let calls: Result<Vec<String>, String> = state.bids.iter().map(|(_, b)| call_key(b)).collect();
    let Ok(calls) = calls else { return Ok(None) };
    let ctx = context(&calls, state.dealer as i64, state.seat as i64);
    Ok(lookup(data_dir, &ctx, &system_name(system))?.map(|(p, lvl)| with_level(&p, lvl)))
}

pub fn partner_range(data_dir: &Path, state: &AuctionState, system: &SysArg) -> Result<Option<Value>, String> {
    if let Some(pv) = partner_view(data_dir, state, system)? {
        return Ok(Some(pv));
    }
    let calls: Result<Vec<String>, String> = state.bids.iter().map(|(_, b)| call_key(b)).collect();
    let Ok(calls) = calls else { return Ok(None) };
    let name = system_name(system);
    let t = _table(data_dir, &name);
    let empty = serde_json::Map::new();
    let profs = t.get("profiles").and_then(|p| p.as_object()).unwrap_or(&empty);
    let n = calls.len() as i64;
    let mut k = n - 4;
    while k >= 0 {
        let ctx = context(&calls[..k as usize], state.dealer as i64, state.seat as i64);
        let k1 = keys(&ctx).into_iter().find(|(l, _)| l == "K1").map(|(_, v)| v).unwrap();
        if let Some(p) = profs.get(&format!("K1 {k1}")) {
            let Some(pn) = p.get("n").and_then(|v| v.as_f64()) else { return Ok(None) };
            if pn >= MIN_N[0].1 as f64 {
                return Ok(Some(with_level(p, &format!("prefix-{}", n - k))));
            }
        }
        k -= 4;
    }
    Ok(None)
}

pub const FNS: &[(&str, Fun)] = &[];
