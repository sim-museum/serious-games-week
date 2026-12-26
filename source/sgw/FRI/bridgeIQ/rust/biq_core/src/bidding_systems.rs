// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemFlag {
    pub name: String,
    pub enabled: bool,
    pub value: Option<i64>,
    pub raw: String,
}

impl SystemFlag {
    pub fn matches(&self, prefix: &str) -> bool {
        self.name == prefix
            || (self.name.starts_with(prefix) && self.name[prefix.len()..].starts_with('.'))
            || (self.name.starts_with(prefix) && self.name[prefix.len()..].starts_with('-'))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rules {
    pub items: Vec<SystemFlag>,
    index: HashMap<String, usize>,
}

impl Rules {
    pub fn insert(&mut self, f: SystemFlag) {
        if let Some(&i) = self.index.get(&f.name) {
            self.items[i] = f;
        } else {
            self.index.insert(f.name.clone(), self.items.len());
            self.items.push(f);
        }
    }
    pub fn get(&self, k: &str) -> Option<&SystemFlag> {
        self.index.get(k).map(|&i| &self.items[i])
    }
    pub fn contains(&self, k: &str) -> bool {
        self.index.contains_key(k)
    }
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.items.iter().map(|f| f.name.as_str())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BiddingSystem {
    pub name: String,
    pub description: String,
    pub one_nt_min_hcp: i64,
    pub one_nt_max_hcp: i64,
    pub one_nt_allow_five_card_heart: bool,
    pub one_nt_allow_five_card_spade: bool,
    pub one_nt_allow_six_card_minor: bool,
    pub two_nt_min_hcp: i64,
    pub two_nt_max_hcp: i64,
    pub strong_open_call: String,
    pub strong_open_min_hcp: i64,
    pub one_major_card_min: i64,
    pub weak_two_diamonds: bool,
    pub weak_two_majors: bool,
    pub strong_two_diamonds: bool,
    pub strong_two_majors: bool,
    pub benjamin: bool,
    pub weak_two_min_hcp: i64,
    pub weak_two_max_hcp: i64,
    pub one_diamond_min_hcp: i64,
    pub one_diamond_max_hcp: i64,
    pub precision_two_clubs_min_hcp: i64,
    pub precision_two_clubs_max_hcp: i64,
    pub precision_two_diamonds_shape: String,
    pub two_over_one_min_hcp: i64,
    pub one_nt_response_min_hcp: i64,
    pub one_nt_response_max_hcp: i64,
    pub rebid_one_nt_range: (i64, i64),
    pub jump_rebid_two_nt_range: (i64, i64),
    pub rkc_variant: String,
    pub conventions: BTreeSet<String>,
    pub raw_rules: Rules,
    pub source_path: String,
}

impl BiddingSystem {
    pub fn new(name: &str) -> Self {
        BiddingSystem {
            name: name.to_string(),
            description: String::new(),
            one_nt_min_hcp: 15,
            one_nt_max_hcp: 17,
            one_nt_allow_five_card_heart: false,
            one_nt_allow_five_card_spade: false,
            one_nt_allow_six_card_minor: false,
            two_nt_min_hcp: 20,
            two_nt_max_hcp: 21,
            strong_open_call: "2C".into(),
            strong_open_min_hcp: 22,
            one_major_card_min: 5,
            weak_two_diamonds: true,
            weak_two_majors: true,
            strong_two_diamonds: false,
            strong_two_majors: false,
            benjamin: false,
            weak_two_min_hcp: 6,
            weak_two_max_hcp: 11,
            one_diamond_min_hcp: 11,
            one_diamond_max_hcp: 15,
            precision_two_clubs_min_hcp: 11,
            precision_two_clubs_max_hcp: 15,
            precision_two_diamonds_shape: "4-4-1".into(),
            two_over_one_min_hcp: 10,
            one_nt_response_min_hcp: 6,
            one_nt_response_max_hcp: 9,
            rebid_one_nt_range: (12, 14),
            jump_rebid_two_nt_range: (18, 19),
            rkc_variant: "1430".into(),
            conventions: BTreeSet::new(),
            raw_rules: Rules::default(),
            source_path: String::new(),
        }
    }

    pub fn has(&self, flag: &str) -> bool {
        self.conventions.contains(flag)
    }

    pub fn value(&self, flag: &str, default: Option<i64>) -> Option<i64> {
        match self.raw_rules.get(flag) {
            Some(r) if r.value.is_some() => r.value,
            _ => default,
        }
    }
}

fn strip_dollar(s: &str) -> &str {
    s.strip_suffix('\n').unwrap_or(s)
}

fn parse_digits(s: &str) -> Option<i64> {
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

fn match_one(key: &str, prefix: &str) -> Option<i64> {
    parse_digits(strip_dollar(key.strip_prefix(prefix)?))
}

fn match_two(key: &str, prefix: &str) -> Option<(i64, i64)> {
    let rest = strip_dollar(key.strip_prefix(prefix)?);
    let (a, b) = rest.split_once('-')?;
    Some((parse_digits(a)?, parse_digits(b)?))
}

fn apply_one_nt_range(s: &mut BiddingSystem, rules: &Rules) {
    let mn = rules.get("open.1nt.min_hcp_nv").or_else(|| rules.get("open.1nt.min_hcp_vul"));
    let mx = rules.get("open.1nt.max_hcp_nv").or_else(|| rules.get("open.1nt.max_hcp_vul"));
    if let Some(v) = mn.and_then(|f| f.value) {
        s.one_nt_min_hcp = v;
    }
    if let Some(v) = mx.and_then(|f| f.value) {
        s.one_nt_max_hcp = v;
    }
}

fn apply_two_nt_range(s: &mut BiddingSystem, rules: &Rules) {
    for f in &rules.items {
        if let Some((a, b)) = match_two(&f.name, "open.2nt.range-") {
            if f.enabled {
                s.two_nt_min_hcp = a;
                s.two_nt_max_hcp = b;
                return;
            }
        }
    }
}

fn apply_strong_open(s: &mut BiddingSystem, rules: &Rules) {
    if rules.keys().any(|k| k.starts_with("open.strong_1c")) {
        s.strong_open_call = "1C".into();
        for k in rules.keys() {
            if let Some(v) = match_one(k, "open.strong_1c.min_hcp-") {
                s.strong_open_min_hcp = v;
                return;
            }
        }
        s.strong_open_min_hcp = 16;
    } else {
        s.strong_open_call = "2C".into();
        s.strong_open_min_hcp = 22.max(s.two_nt_max_hcp + 1);
    }
}

fn apply_two_diamonds(s: &mut BiddingSystem, rules: &Rules) {
    if rules.contains("open.2d.weak") {
        s.weak_two_diamonds = true;
    } else if rules.contains("open.2d.strong") {
        s.weak_two_diamonds = false;
        s.strong_two_diamonds = true;
    } else if rules.contains("open.strong_2c.benjamin") {
        s.weak_two_diamonds = false;
        s.benjamin = true;
    } else if rules.keys().any(|k| k.starts_with("open.2d.three_suiter")) {
        s.weak_two_diamonds = false;
        for k in rules.keys() {
            if let Some(rest) = k.strip_prefix("open.2d.three_suiter.majors-") {
                let rest = strip_dollar(rest);
                let b = rest.as_bytes();
                if b.len() == 3 && b[0].is_ascii_digit() && b[1] == b'-' && b[2].is_ascii_digit() {
                    s.precision_two_diamonds_shape = format!("{}-{}-1", b[0] as char, b[2] as char);
                }
            }
        }
    }
}

fn apply_rkc(s: &mut BiddingSystem, rules: &Rules) {
    let classic_bw = std::env::var("BIQ_CLASSIC_BW").unwrap_or_else(|_| "1".to_string()) == "1";
    if classic_bw && rules.contains("slam.blackwood_classic") {
        s.rkc_variant = "classic".into();
        return;
    }
    for k in rules.keys() {
        if k.starts_with("slam.rkc.") {
            let tail = k.rsplit('.').next().unwrap_or("");
            if tail.ends_with("1430") {
                s.rkc_variant = "1430".into();
                return;
            }
            if tail.ends_with("0314") {
                s.rkc_variant = "0314".into();
                return;
            }
        }
    }
    for f in &rules.items {
        let nm = f.name.to_lowercase();
        if nm.contains("blackwood") && nm.contains("ace-ask") {
            s.rkc_variant = "classic".into();
            return;
        }
    }
}

fn apply_two_over_one(s: &mut BiddingSystem, rules: &Rules) {
    for k in rules.keys() {
        if let Some(v) = match_one(k, "resp.two_over_one.min_hcp-") {
            s.two_over_one_min_hcp = v;
            return;
        }
    }
}

fn apply_rebid_1nt(s: &mut BiddingSystem, rules: &Rules) {
    for k in rules.keys() {
        if let Some(r) = match_two(k, "rebid.2nt_jump.range-") {
            s.jump_rebid_two_nt_range = r;
        }
    }
    if s.one_nt_max_hcp <= 14 {
        s.rebid_one_nt_range = (s.one_nt_max_hcp + 1, s.jump_rebid_two_nt_range.0 - 1);
        return;
    }
    for k in rules.keys() {
        if let Some(width) = match_one(k, "rebid.1nt_after_1_1.width-") {
            s.rebid_one_nt_range = (12, 12 + width - 1);
            return;
        }
    }
}

fn apply_major_open_card_min(s: &mut BiddingSystem, rules: &Rules) {
    if rules.contains("open.major.five_cards") || rules.contains("open.major.five_cards_always") {
        s.one_major_card_min = 5;
        return;
    }
    if rules.contains("open.major.five_cards_seats_1_2") || rules.contains("open.major.five_cards_unpassed") {
        s.one_major_card_min = 5;
        return;
    }
    s.one_major_card_min = 4;
}

fn apply_one_nt_style(s: &mut BiddingSystem, rules: &Rules) {
    s.one_nt_allow_five_card_heart = rules.contains("open.1nt.weak_five_heart") || rules.contains("open.1nt.five_heart");
    s.one_nt_allow_five_card_spade = rules.contains("open.1nt.weak_five_spade") || rules.contains("open.1nt.five_spade");
    s.one_nt_allow_six_card_minor = rules.contains("open.1nt.weak_six_minor");
}

fn apply_weak_two_majors(s: &mut BiddingSystem, rules: &Rules) {
    s.weak_two_majors = rules.contains("open.2major.weak");
    s.strong_two_majors = rules.contains("open.2major.strong");
}

pub fn synthesize_convention_aliases(s: &mut BiddingSystem) {
    if s.has("resp.major.2nt_four_card_gf") || s.has("resp.major.2nt_j2nt") {
        s.conventions.insert("resp.major.jacoby_2nt".to_string());
    }
}

pub fn build_from_rules(name: &str, rules: Rules, description: &str, source_path: &str) -> BiddingSystem {
    let mut s = BiddingSystem::new(name);
    s.description = description.to_string();
    s.conventions = rules.items.iter().filter(|r| r.enabled).map(|r| r.name.clone()).collect();
    s.source_path = source_path.to_string();
    apply_one_nt_range(&mut s, &rules);
    apply_two_nt_range(&mut s, &rules);
    apply_strong_open(&mut s, &rules);
    apply_two_diamonds(&mut s, &rules);
    apply_rkc(&mut s, &rules);
    apply_two_over_one(&mut s, &rules);
    apply_rebid_1nt(&mut s, &rules);
    apply_one_nt_style(&mut s, &rules);
    apply_major_open_card_min(&mut s, &rules);
    apply_weak_two_majors(&mut s, &rules);
    s.raw_rules = rules;
    synthesize_convention_aliases(&mut s);
    s
}

pub fn build_from_snapshot(dir: &Path, name: &str) -> Option<BiddingSystem> {
    let path = dir.join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).ok()?;
    let data: serde_json::Value = serde_json::from_str(&text).ok()?;
    let mut rules = Rules::default();
    if let Some(list) = data.get("settings").and_then(|v| v.as_array()) {
        for item in list {
            let a = item.as_array()?;
            let key = a.first()?.as_str()?.to_string();
            let on = match a.get(1)? {
                serde_json::Value::Bool(b) => *b,
                serde_json::Value::Null => false,
                serde_json::Value::Number(n) => n.as_f64() != Some(0.0),
                serde_json::Value::String(s) => !s.is_empty(),
                _ => true,
            };
            let value = a.get(2)?.as_i64();
            rules.insert(SystemFlag { name: key, enabled: on, value, raw: String::new() });
        }
    }
    let desc = data.get("description").and_then(|v| v.as_str()).unwrap_or("");
    Some(build_from_rules(name, rules, desc, &path.to_string_lossy()))
}

const FALLBACK_SAYC_CONVENTIONS: &[&str] = &[
    "nt.stayman",
    "nt.transfers.always",
    "nt.texas",
    "resp.major.splinters",
    "resp.major.truscott_2nt",
    "resp.major.jacoby_2nt",
    "resp.strong_2c.2d_negative",
    "comp.negative_double.through-2S",
    "gen.new_minor_forcing",
    "gen.fourth_suit_forcing",
    "def.michaels",
    "def.unusual_nt",
    "def.1nt.landy",
    "def.weak_jump_overcalls.all_suits",
    "slam.rkc.1430",
    "slam.gerber",
    "open.2nt.range-20-21",
    "open.2major.weak",
    "open.2d.weak",
];

fn set_of(v: &[&str]) -> BTreeSet<String> {
    v.iter().map(|s| s.to_string()).collect()
}

pub fn fallback_sayc() -> BiddingSystem {
    let mut s = BiddingSystem::new("SAYC");
    s.description = "Standard American Yellow Card (built-in fallback)".into();
    s.conventions = set_of(FALLBACK_SAYC_CONVENTIONS);
    s
}

pub fn fallback_precision90m() -> BiddingSystem {
    let mut s = BiddingSystem::new("Precision90M");
    s.description = "Precision Club 90 modern (built-in fallback)".into();
    s.one_nt_min_hcp = 14;
    s.one_nt_max_hcp = 16;
    s.strong_open_call = "1C".into();
    s.strong_open_min_hcp = 16;
    s.weak_two_diamonds = false;
    let mut c = set_of(FALLBACK_SAYC_CONVENTIONS);
    for k in [
        "open.strong_1c.min_hcp-16",
        "resp.strong_1c.switch_1h_1nt",
        "open.2d.three_suiter.majors-4-3",
        "def.strong_1c.double_majors",
    ] {
        c.insert(k.to_string());
    }
    c.remove("resp.strong_2c.2d_negative");
    c.remove("open.2d.weak");
    s.conventions = c;
    s
}

pub fn fallback_two_over_one() -> BiddingSystem {
    let mut s = fallback_sayc();
    s.name = "TwoOverOne".into();
    s.description = "2/1 game forcing (built-in fallback)".into();
    s.two_over_one_min_hcp = 11;
    s
}

pub fn fallback_acol() -> BiddingSystem {
    let mut s = fallback_sayc();
    s.name = "StandardAcol".into();
    s.description = "standard Acol (built-in fallback)".into();
    s.one_nt_min_hcp = 12;
    s.one_nt_max_hcp = 14;
    s.one_major_card_min = 4;
    s.two_over_one_min_hcp = 9;
    s
}

pub fn fallback_standard_french() -> BiddingSystem {
    let mut s = fallback_sayc();
    s.name = "StandardFrench".into();
    s.description = "modern Standard French (built-in fallback)".into();
    s
}

pub const CATALOG: &[(&str, &str, fn() -> BiddingSystem)] = &[
    ("SAYC", "A-SAYC-I", fallback_sayc),
    ("TwoOverOne", "A-2-1-A", fallback_two_over_one),
    ("StandardAcol", "B-ACL-S", fallback_acol),
    ("StandardFrench", "F-FRA-M", fallback_standard_french),
    ("Precision90M", "P-P90M-A", fallback_precision90m),
    ("Rival", "W-RIVAL", fallback_standard_french),
];

pub fn display_name(name: &str) -> String {
    match name {
        "Precision90M" => "Precision".into(),
        "Rival" => "Standard French (robot settings)".into(),
        _ => name.into(),
    }
}

pub fn display_text(text: &str) -> String {
    if text.contains("Precision90M") { text.replace("Precision90M", "Precision") } else { text.to_string() }
}

pub const ALIASES: &[(&str, &str)] = &[
    ("Precision", "Precision90M"),
    ("Precision Club", "Precision90M"),
    ("Precision Club 90 modern", "Precision90M"),
    ("Precision - Modern Precision", "Precision90M"),
    ("Modern Precision", "Precision90M"),
    ("Standard American", "SAYC"),
    ("Std. Amer.", "SAYC"),
    ("2/1", "TwoOverOne"),
    ("SEF", "StandardFrench"),
    ("ACOL", "StandardAcol"),
    ("Acol", "StandardAcol"),
    ("La Majeure 5eme", "StandardFrench"),
    ("La Majeure Cinquieme", "StandardFrench"),
];

fn alias(name: &str) -> &str {
    ALIASES.iter().find(|(a, _)| *a == name).map(|(_, c)| *c).unwrap_or(name)
}

pub fn list_systems() -> Vec<String> {
    CATALOG.iter().map(|(n, _, _)| n.to_string()).collect()
}

pub fn system_name_for_refprog_code(code: &str) -> Option<String> {
    if code.is_empty() {
        return None;
    }
    let key = code.trim().to_uppercase();
    for (name, c, _) in CATALOG {
        if c.to_uppercase() == key {
            return Some(name.to_string());
        }
    }
    if let Some((_, c)) = ALIASES.iter().find(|(a, _)| *a == key) {
        return Some(c.to_string());
    }
    let has = |p: &str| key.contains(p);
    if has("SAYC") {
        return Some("SAYC".into());
    }
    if has("2-1") || has("2/1") || has("TWO") {
        return Some("TwoOverOne".into());
    }
    if has("ACL") || has("ACOL") {
        return Some("StandardAcol".into());
    }
    if has("FRA") || has("FRENCH") {
        return Some("StandardFrench".into());
    }
    if key.starts_with("P-") || has("P90") || has("PREC") {
        return Some("Precision90M".into());
    }
    None
}

static CACHE: Mutex<Option<HashMap<String, BiddingSystem>>> = Mutex::new(None);

pub fn get_system(dir: &Path, name: &str) -> BiddingSystem {
    let canonical = alias(name);
    let mut guard = CACHE.lock().unwrap();
    let cache = guard.get_or_insert_with(HashMap::new);
    if let Some(s) = cache.get(canonical) {
        return s.clone();
    }
    for (cname, _, fallback) in CATALOG {
        if *cname == canonical {
            let s = build_from_snapshot(dir, cname).unwrap_or_else(fallback);
            cache.insert(cname.to_string(), s.clone());
            return s;
        }
    }
    drop(guard);
    get_system(dir, "SAYC")
}

pub fn clear_cache() {
    *CACHE.lock().unwrap() = None;
}
