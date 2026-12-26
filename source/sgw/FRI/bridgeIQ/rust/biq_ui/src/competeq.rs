// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::Value;
use std::path::PathBuf;

const T: [i64; 24] = [20, 50, 90, 130, 170, 220, 270, 320, 370, 430, 500, 600, 750, 900, 1100, 1300, 1500, 1750, 2000, 2250, 2500, 3000, 3500, 4000];

pub fn imp(d: i64) -> i64 {
    let n = T.iter().filter(|t| d.abs() >= **t).count() as i64;
    n * if d > 0 { 1 } else { -1 }
}

fn sym(strain: &str) -> &'static str {
    match strain {
        "S" => "♠",
        "H" => "♥",
        "D" => "♦",
        "C" => "♣",
        _ => "NT",
    }
}

fn seat_name(c: &str) -> &'static str {
    match c {
        "N" => "North",
        "E" => "East",
        "S" => "South",
        _ => "West",
    }
}

pub fn tools_dir() -> PathBuf {
    match std::env::var_os("BIQ_TOOLS_DIR").filter(|v| !v.is_empty()) {
        Some(d) => PathBuf::from(d),
        None => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join("bridge_data").join("tools"),
    }
}

pub fn pack_path() -> PathBuf {
    tools_dir().join("runs").join("mine").join("compete_pack.jsonl")
}

pub fn load_pack(path: &std::path::Path, seed: Option<u128>) -> Vec<Value> {
    let Ok(text) = std::fs::read_to_string(path) else { return vec![] };
    let mut rows: Vec<Value> = text.lines().filter(|l| !l.trim().is_empty()).filter_map(|l| serde_json::from_str(l).ok()).collect();
    let seed = seed.unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1));
    iq_common::pyrandom::PyRandom::new(seed).shuffle(&mut rows);
    rows
}

pub fn contract_text(level: i64, strain: &str, decl: &str, dbl: i64) -> String {
    let x = match dbl {
        0 => "",
        1 => " doubled",
        _ => " redoubled",
    };
    format!("{level}{}{x} by {}", sym(strain), seat_name(decl))
}

pub fn hand_text(hand: &str) -> String {
    let mut parts = hand.split('.');
    ["♠", "♥", "♦", "♣"]
        .iter()
        .map(|s| {
            let h = parts.next().unwrap_or("");
            format!("{s}{}", if h.is_empty() { "-" } else { h })
        })
        .collect::<Vec<_>>()
        .join("  ")
}

pub fn auction_text(p: &Value) -> String {
    p["auction"].as_array().map(|a| a.iter().map(|t| {
        let t = t.as_str().unwrap_or("").to_uppercase();
        if t == "P" || t == "PASS" { "Pass".to_string() } else { t }
    }).collect::<Vec<_>>().join(" ")).unwrap_or_default()
}

fn int(v: &Value) -> i64 {
    v.as_i64().unwrap_or(0)
}

fn signed(n: i64) -> String {
    format!("{n:+}")
}

pub fn answer_text(p: &Value, choice: &str) -> String {
    let ours = p["ours"].as_array().cloned().unwrap_or_default();
    let theirs = p["theirs"].as_array().cloned().unwrap_or_default();
    let (lv, st, decl, tr) = (int(&ours[0]), ours[1].as_str().unwrap_or(""), ours[2].as_str().unwrap_or(""), int(&ours[3]));
    let (tlv, tst, tdecl, ttr) = (int(&theirs[0]), theirs[1].as_str().unwrap_or(""), theirs[2].as_str().unwrap_or(""), int(&theirs[3]));
    let tdbl = if theirs.len() > 4 { int(&theirs[4]) } else { 0 };
    let (bid_score, pass_score) = (int(&p["bid_score"]), int(&p["pass_score"]));
    let best = if bid_score > pass_score { "bid" } else if pass_score > bid_score { "pass" } else { "either" };
    let you = if choice == "bid" { bid_score } else { pass_score };
    let other = if choice == "bid" { pass_score } else { bid_score };
    let d = imp(you - other);
    let verdict = if best == choice || best == "either" { "Right." } else { "Wrong." };
    format!(
        "{verdict} Double dummy: {} takes {tr} tricks ({} for your side); defending {} it takes {ttr} ({}). Your choice scores {} IMP against the other.",
        contract_text(lv, st, decl, 1),
        signed(bid_score),
        contract_text(tlv, tst, tdecl, tdbl),
        signed(pass_score),
        signed(d)
    )
}

pub fn head_lines(p: &Value) -> Vec<String> {
    let s = |k: &str| p[k].as_str().unwrap_or("").to_string();
    vec![
        format!("You are {}. Dealer {}, vulnerable: {}.", seat_name(&s("seat")), seat_name(&s("dealer")), s("vul")),
        format!("Auction: {} - your call", auction_text(p)),
        format!("Your hand: {}", hand_text(&s("hand"))),
        "The opponents have the contract. Bid on, or pass and defend?".to_string(),
    ]
}

#[derive(Clone, Debug, Default)]
pub struct Quiz {
    pub pack: Vec<Value>,
    pub idx: i64,
    pub tried: i64,
    pub right: i64,
    pub imps: i64,
    pub answered: Option<String>,
    pub result: String,
}

impl Quiz {
    pub fn new(pack: Vec<Value>) -> Quiz {
        let mut q = Quiz { pack, idx: -1, ..Default::default() };
        q.next();
        q
    }
    pub fn next(&mut self) {
        if self.pack.is_empty() {
            return;
        }
        self.idx = (self.idx + 1) % self.pack.len() as i64;
        self.answered = None;
        self.result.clear();
    }
    pub fn answer(&mut self, choice: &str) {
        if self.answered.is_some() || self.pack.is_empty() {
            return;
        }
        let p = &self.pack[self.idx as usize];
        let txt = answer_text(p, choice);
        self.tried += 1;
        if txt.starts_with("Right") {
            self.right += 1;
        }
        let (b, s) = (int(&p["bid_score"]), int(&p["pass_score"]));
        let (you, other) = if choice == "bid" { (b, s) } else { (s, b) };
        self.imps += imp(you - other);
        self.result = format!("{txt}\n\n(Double dummy, as if the auction ended there: after a pass the opponents could still bid on, and real defence and declarer play vary.)");
        self.answered = Some(choice.to_string());
    }
    pub fn score_line(&self) -> String {
        if self.tried > 0 { format!("{} answered, {} right, {} IMP", self.tried, self.right, signed(self.imps)) } else { format!("{} problems", self.pack.len()) }
    }
}
