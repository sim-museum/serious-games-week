// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::{BoardState, Seat, Suit};
use crate::play::disc_read::{self, DiscRec};
use crate::play::signal_read::{self, SigRec};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

type R<T> = Result<T, String>;

const WARN_AT: f64 = 3.0;
const DISABLE_AT: f64 = 5.0;
const RANKS: &str = "AKQJT98765432";
const SUIT_SYM: [&str; 4] = ["♠", "♥", "♦", "♣"];

pub type Callback = Arc<dyn Fn(&str) + Send + Sync>;

fn card_text(c52: i32) -> R<String> {
    let s = c52.div_euclid(13);
    let sym = if (0..4).contains(&s) { SUIT_SYM[s as usize] } else { return Err("KeyError".into()) };
    let r = RANKS.chars().nth(c52.rem_euclid(13) as usize).unwrap();
    Ok(format!("{}{}", sym, r))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Disc {
    pub pressure: f64,
    pub disabled: bool,
    pub total: i64,
    pub hands: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiscBy {
    pub pressure: f64,
    pub disabled: bool,
    pub total: i64,
    pub hands: i64,
    pub c: f64,
    pub n: i64,
}

#[derive(Clone, Debug)]
pub struct DiscTrust {
    pub mode: String,
    pub k: f64,
    pub h: f64,
}

#[derive(Default)]
struct Trust {
    pressure: f64,
    disabled: bool,
    total_mis: i64,
    hands: i64,
    last_mis: Vec<(i64, i32, i32, i32)>,
    on_message: Option<Callback>,
}

struct Globals {
    trust: Trust,
    disc: Disc,
    disc_by: BTreeMap<(i64, String), DiscBy>,
    disc_trust: Option<DiscTrust>,
}

static G: Mutex<Option<Globals>> = Mutex::new(None);

fn default_disc_trust() -> DiscTrust {
    let m = std::env::var("BIQ_DISC_TRUST").unwrap_or_else(|_| "auto".into());
    let m = crate::play::learned_infer::py_strip(&m).to_lowercase();
    DiscTrust { mode: if m.is_empty() { "auto".into() } else { m }, k: env_ff("BIQ_DISC_TRUST_K", 0.3), h: env_ff("BIQ_DISC_TRUST_H", 6.0) }
}

fn env_ff(env: &str, default: f64) -> f64 {
    match std::env::var(env) {
        Ok(v) => disc_read::py_float(&v).unwrap_or(default),
        Err(_) => default,
    }
}

fn with_g<T>(f: impl FnOnce(&mut Globals) -> T) -> T {
    let mut g = G.lock().unwrap();
    let gl = g.get_or_insert_with(|| Globals { trust: Trust::default(), disc: Disc::default(), disc_by: BTreeMap::new(), disc_trust: None });
    if gl.disc_trust.is_none() {
        gl.disc_trust = Some(default_disc_trust());
    }
    f(gl)
}

pub fn disc_trust() -> DiscTrust {
    with_g(|g| g.disc_trust.clone().unwrap())
}
pub fn set_disc_trust(mode: Option<&str>, k: Option<f64>, h: Option<f64>) {
    with_g(|g| {
        let d = g.disc_trust.as_mut().unwrap();
        if let Some(m) = mode {
            d.mode = m.to_string();
        }
        if let Some(k) = k {
            d.k = k;
        }
        if let Some(h) = h {
            d.h = h;
        }
    })
}

pub fn reset(on_message: Option<Callback>) {
    with_g(|g| {
        g.trust.on_message = on_message;
        g.trust.pressure = 0.0;
        g.trust.disabled = false;
        g.trust.total_mis = 0;
        g.trust.hands = 0;
        g.disc = Disc::default();
        g.disc_by.clear();
    })
}

pub fn reading_active() -> bool {
    with_g(|g| !g.trust.disabled)
}

pub fn status_flag() -> Option<String> {
    with_g(|g| if g.trust.disabled { Some("⛔ Not reading partner signals (unreliable carding)".to_string()) } else { None })
}

pub fn trust_state() -> (f64, bool, i64, i64) {
    with_g(|g| (g.trust.pressure, g.trust.disabled, g.trust.total_mis, g.trust.hands))
}

pub fn last_mis_signals() -> Vec<(i64, i32, i32, i32)> {
    with_g(|g| g.trust.last_mis.clone())
}

pub fn disc_state() -> Disc {
    with_g(|g| g.disc.clone())
}

pub fn disc_by_state() -> Vec<((i64, String), DiscBy)> {
    with_g(|g| g.disc_by.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
}

fn pymax0(v: f64) -> f64 {
    if v > 0.0 { v } else { 0.0 }
}

pub fn review_hand(records: &[SigRec], partner_actual_remaining: &BTreeSet<i32>) -> R<(String, Vec<String>)> {
    let mis = signal_read::mis_signals(records, partner_actual_remaining);
    let (level, msgs, cb) = with_g(|g| -> R<(String, Vec<String>, Option<Callback>)> {
        let t = &mut g.trust;
        t.hands += 1;
        t.last_mis = mis.clone();
        let mut msgs: Vec<String> = Vec::new();
        if !mis.is_empty() {
            t.total_mis += mis.len() as i64;
            t.pressure += mis.len() as f64;
        } else if !records.is_empty() {
            t.pressure = pymax0(t.pressure - 1.0);
        }
        let was_disabled = t.disabled;
        if t.pressure >= DISABLE_AT {
            t.disabled = true;
        } else if t.disabled && t.pressure == 0.0 {
            t.disabled = false;
            msgs.push("✅ Your signals look reliable again — the computer will read them once more.".to_string());
        }
        let level;
        if !mis.is_empty() {
            let mut parts = Vec::new();
            for m in mis.iter().take(3) {
                parts.push(format!("trick {} you played {}, standard is {}", m.0 + 1, card_text(m.2)?, card_text(m.3)?));
            }
            let detail = parts.join("; ");
            if t.disabled && !was_disabled {
                level = "DISABLED";
                msgs.push(format!("⛔ Signals off: too many mis-signals ({}). The computer will stop reading your carding until it's reliable. Latest — {}.", t.total_mis, detail));
            } else if t.pressure >= WARN_AT {
                level = "WARN";
                msgs.push(format!("⚠ Watch your signals — {}. If this keeps up the computer will stop trusting them.", detail));
            } else {
                level = "COMPLAIN";
                msgs.push(format!("Note: {}. (Standard attitude/count signals.)", detail));
            }
        } else {
            level = if t.disabled { "DISABLED" } else { "TRUSTING" };
        }
        Ok((level.to_string(), msgs, t.on_message.clone()))
    })?;
    if let Some(cb) = cb {
        for m in &msgs {
            cb(m);
        }
    }
    Ok((level, msgs))
}

pub fn review_discards(records: &[DiscRec], partner_actual_remaining: &[i64]) -> R<i64> {
    let miss = if !records.is_empty() { disc_read::consistent_misses(records, partner_actual_remaining)? } else { 0 };
    with_g(|g| {
        let d = &mut g.disc;
        d.hands += 1;
        if miss != 0 {
            d.total += miss;
            d.pressure += miss as f64;
        } else if !records.is_empty() {
            d.pressure = pymax0(d.pressure - 1.0);
        }
        if d.pressure >= DISABLE_AT {
            d.disabled = true;
        } else if d.disabled && d.pressure == 0.0 {
            d.disabled = false;
        }
    });
    Ok(miss)
}

pub fn trust_method(ptype: Option<&str>) -> &'static str {
    let mode = disc_trust().mode;
    if mode == "model" {
        return "model";
    }
    if mode == "auto" && matches!(ptype, Some("refprog") | Some("rival")) {
        return "model";
    }
    "emitter"
}

fn key(partner: i64, ptype: Option<&str>) -> (i64, String) {
    (partner, ptype.map(|s| s.to_string()).unwrap_or_else(|| "None".to_string()))
}

pub fn discard_reading_active(partner: Option<i64>, ptype: Option<&str>) -> bool {
    let dt = disc_trust();
    let partner = match partner {
        Some(p) if dt.mode != "emitter" => p,
        _ => return with_g(|g| !g.disc.disabled),
    };
    let st = with_g(|g| g.disc_by.get(&key(partner, ptype)).cloned());
    match st {
        None => true,
        Some(st) => {
            if trust_method(ptype) == "model" {
                st.c < dt.h
            } else {
                !st.disabled
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Int(i64),
    Float(f64),
}

pub fn review_partner_discards(records: &[DiscRec], remaining: &[i64], partner: i64, ptype: &str) -> R<Step> {
    let dt = disc_trust();
    if dt.mode == "emitter" {
        return Ok(Step::Int(review_discards(records, remaining)?));
    }
    let k = key(partner, Some(ptype));
    with_g(|g| {
        g.disc_by.entry(k.clone()).or_default().hands += 1;
    });
    if trust_method(Some(ptype)) == "emitter" {
        let miss = if !records.is_empty() { disc_read::consistent_misses(records, remaining)? } else { 0 };
        with_g(|g| {
            let st = g.disc_by.get_mut(&k).unwrap();
            if miss != 0 {
                st.total += miss;
                st.pressure += miss as f64;
            } else if !records.is_empty() {
                st.pressure = pymax0(st.pressure - 1.0);
            }
            if st.pressure >= DISABLE_AT {
                st.disabled = true;
            } else if st.disabled && st.pressure == 0.0 {
                st.disabled = false;
            }
        });
        return Ok(Step::Int(miss));
    }
    let w = disc_read::trust_weights(ptype);
    if w.is_none() || records.is_empty() {
        return Ok(Step::Float(0.0));
    }
    let (x, n) = disc_read::surprise(records, remaining, w.as_deref(), dt.k)?;
    with_g(|g| {
        let st = g.disc_by.get_mut(&k).unwrap();
        st.c = pymax0(st.c + x);
        st.n += n;
    });
    Ok(Step::Float(x))
}

fn fmt_step(s: Step) -> String {
    match s {
        Step::Int(i) => format!("{:+.2}", i as f64),
        Step::Float(f) => {
            if f.is_nan() {
                "+nan".to_string()
            } else {
                format!("{:+.2}", f)
            }
        }
    }
}

pub fn review_board(board: &BoardState, seat: Seat, declarer: Seat, trump: Option<Suit>, measure: bool) -> R<Option<String>> {
    if matches!(disc_read::cfg().mode.as_str(), "" | "off" | "0") && !measure {
        return Ok(None);
    }
    let partner = (seat + 2) & 3;
    let ptype = disc_read::partner_type(partner);
    if !matches!(ptype.as_str(), "biq" | "refprog" | "rival") {
        return Ok(None);
    }
    if disc_trust().mode != "emitter" && !measure && disc_read::reader_for(&ptype, None).is_none() {
        return Ok(None);
    }
    let recs = disc_read::records(board, seat, declarer, trump, &[]);
    let r = review_partner_discards(&recs, &[], partner as i64, &ptype)?;
    let on = discard_reading_active(Some(partner as i64), Some(&ptype));
    let name = ["north", "east", "south", "west"][partner as usize];
    Ok(Some(format!(
        "discards of {} ({}, {} trust): {} reviewed, step {}, reading {}",
        name,
        ptype,
        trust_method(Some(&ptype)),
        recs.len(),
        fmt_step(r),
        if on { "on" } else { "OFF" }
    )))
}
