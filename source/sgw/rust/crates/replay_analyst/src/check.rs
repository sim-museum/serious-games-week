// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::facts::{self, Kind};
use serde_json::{json, Value};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Num {
    pub value: f64,
    pub unit: String,
    pub text: String,
}

fn unit_after(chars: &[char], mut i: usize) -> String {
    if i < chars.len() && chars[i] == ' ' {
        i += 1;
    }
    let mut u = String::new();
    while i < chars.len() && (chars[i].is_alphabetic() || chars[i] == '%' || chars[i] == '°' || (chars[i] == '/' && !u.is_empty())) && u.len() < 12 {
        u.extend(chars[i].to_lowercase());
        i += 1;
    }
    if !u.is_empty() && !u.contains('/') {
        let rest: String = chars[i..].iter().take(16).collect::<String>().to_lowercase();
        for (p, q) in [(" per second", "/s"), (" per sec", "/s"), (" a second", "/s"), (" per hour", "/h"), (" an hour", "/h")] {
            if rest.starts_with(p) && rest[p.len()..].chars().next().is_none_or(|c| !c.is_alphabetic()) {
                u.push_str(q);
                break;
            }
        }
    }
    u
}

pub fn numbers_in(text: &str) -> Vec<Num> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let start = i;
        let glued = start > 0 && chars[start - 1].is_alphabetic();
        let mut s = String::new();
        let mut clock = false;
        while i < chars.len() {
            let c = chars[i];
            let next_digit = chars.get(i + 1).is_some_and(|d| d.is_ascii_digit());
            if c.is_ascii_digit() {
                s.push(c);
            } else if c == '.' && next_digit && !clock {
                s.push(c);
            } else if c == ',' && next_digit && chars.get(i + 2).is_some_and(|d| d.is_ascii_digit()) && chars.get(i + 3).is_some_and(|d| d.is_ascii_digit()) && !chars.get(i + 4).is_some_and(|d| d.is_ascii_digit()) {
            } else if c == ':' && next_digit && !s.contains('.') {
                clock = true;
                s.push(c);
            } else {
                break;
            }
            i += 1;
        }
        if glued {
            continue;
        }
        let text_tok: String = chars[start..i].iter().collect();
        let value = if clock {
            let mut v = 0.0;
            for p in s.split(':') {
                v = v * 60.0 + p.parse::<f64>().unwrap_or(0.0);
            }
            v
        } else {
            match s.parse::<f64>() {
                Ok(v) => v,
                Err(_) => continue,
            }
        };
        let unit = if clock { "clock".to_string() } else { unit_after(&chars, i) };
        out.push(Num { value, unit, text: text_tok });
    }
    out
}

pub fn unit_kind(u: &str) -> Option<(Kind, f64, f64)> {
    Some(match u {
        "m" | "metre" | "metres" | "meter" | "meters" => (Kind::Length, 1.0, 0.0),
        "km" | "kilometre" | "kilometres" | "kilometer" | "kilometers" => (Kind::Length, 1000.0, 0.0),
        "ft" | "foot" | "feet" => (Kind::Length, 0.3048, 0.5),
        "s" | "sec" | "secs" | "second" | "seconds" | "clock" => (Kind::Time, 1.0, 0.0),
        "min" | "mins" | "minute" | "minutes" => (Kind::Time, 60.0, 0.0),
        "deg" | "degs" | "degree" | "degrees" | "°" => (Kind::Angle, 1.0, 0.0),
        "deg/s" | "degs/s" | "degree/s" | "degrees/s" | "deg/sec" | "°/s" => (Kind::Rate, 1.0, 0.0),
        "m/s" | "metre/s" | "metres/s" | "meter/s" | "meters/s" | "mps" => (Kind::Speed, 1.0, 0.0),
        "km/h" | "kmh" | "kph" | "kilometres/h" | "kilometers/h" | "km/hour" => (Kind::Speed, 1.0 / 3.6, 0.5),
        "mph" | "miles/h" => (Kind::Speed, 0.44704, 0.5),
        "kt" | "kts" | "knot" | "knots" => (Kind::Speed, 0.514444, 0.5),
        "g" => (Kind::G, 1.0, 0.0),
        "%" | "percent" => (Kind::Fraction, 0.01, 0.0),
        "round" | "rounds" | "hit" | "hits" | "burst" | "bursts" | "shot" | "shots" | "aircraft" | "fighter" | "fighters" | "bomber"
        | "bombers" | "outcome" | "outcomes" | "phase" | "phases" | "event" | "events" | "engagement" | "engagements" | "formation"
        | "formations" | "member" | "members" | "times" => (Kind::Count, 1.0, 0.0),
        _ => return None,
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fact {
    pub value: f64,
    pub kind: Kind,
}

pub struct Known {
    pub allowed: Vec<Fact>,
    pub ids: Vec<String>,
    pub aircraft_of: HashMap<String, String>,
    pub type_numbers: Vec<f64>,
    pub text: String,
}

pub fn normalise(s: &str) -> String {
    let c: Vec<char> = s.to_lowercase().chars().collect();
    let mut o = String::with_capacity(s.len());
    for (i, &ch) in c.iter().enumerate() {
        let joins = ch == '-' && i > 0 && c[i - 1].is_alphabetic() && c.get(i + 1).is_some_and(|d| d.is_ascii_digit());
        o.push(if joins { ' ' } else { ch });
    }
    o
}

fn is_hex_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 8 && s.chars().all(|c| c.is_ascii_hexdigit())
}

const ID_KEYS: &[&str] = &[
    "id", "shooter", "target", "object", "by", "attacker", "closest_member", "escort", "player_id", "lead", "who_has_angles", "angles_gained_by",
    "advantage_at_merge", "between", "members", "combatants", "escorts_at_start",
];

fn collect_ids(v: &Value, key_is_id: bool, out: &mut Vec<String>) {
    match v {
        Value::String(s) if key_is_id && is_hex_id(s) => out.push(s.to_lowercase()),
        Value::Array(a) => a.iter().for_each(|x| collect_ids(x, key_is_id, out)),
        Value::Object(o) => {
            for (k, x) in o {
                if is_hex_id(k) {
                    out.push(k.to_lowercase());
                }
                collect_ids(x, ID_KEYS.contains(&k.as_str()), out);
            }
        }
        _ => {}
    }
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric()
}

pub fn mask_ids(text: &str, ids: &[String]) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut o = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if !is_word(chars[i]) {
            o.push(chars[i]);
            i += 1;
            continue;
        }
        let s = i;
        while i < chars.len() && is_word(chars[i]) {
            i += 1;
        }
        let w: String = chars[s..i].iter().collect();
        let lw = w.to_lowercase();
        let unit_follows = chars.get(i) == Some(&' ') && unit_kind(&unit_after(&chars, i)).is_some_and(|(k, _, _)| k != Kind::Count);
        if ids.iter().any(|x| *x == lw) && !unit_follows {
            o.push_str("ID");
        } else {
            o.push_str(&w);
        }
    }
    o
}

pub fn known(f: &Value) -> Known {
    let mut ids = Vec::new();
    collect_ids(f, false, &mut ids);
    ids.sort();
    ids.dedup();
    let mut allowed = Vec::new();
    collect(f, Kind::Any, &ids, &mut allowed);
    allowed.extend(facts::render(f).derived.into_iter().map(|(value, kind)| Fact { value: value.abs(), kind }));
    let mut aircraft_of = HashMap::new();
    let mut type_numbers = Vec::new();
    for c in facts::arr(f, "combatants") {
        if let (Some(id), Some(a)) = (c.get("id").and_then(|x| x.as_str()), c.get("aircraft").and_then(|x| x.as_str())) {
            let a = normalise(a);
            type_numbers.extend(numbers_in(&a).into_iter().map(|n| n.value));
            aircraft_of.insert(id.to_lowercase(), a);
        }
    }
    type_numbers.sort_by(|a, b| a.total_cmp(b));
    type_numbers.dedup();
    Known { allowed, ids, aircraft_of, type_numbers, text: normalise(&f.to_string()) }
}

fn push_num(n: &Num, out: &mut Vec<Fact>) {
    match unit_kind(&n.unit) {
        Some((kind, mul, _)) => out.push(Fact { value: n.value * mul, kind }),
        None => out.push(Fact { value: n.value, kind: Kind::Any }),
    }
}

fn collect(v: &Value, kind: Kind, ids: &[String], out: &mut Vec<Fact>) {
    match v {
        Value::Number(n) => out.extend(n.as_f64().map(|x| Fact { value: x.abs(), kind })),
        Value::String(s) => {
            if !ids.iter().any(|x| x.eq_ignore_ascii_case(s)) {
                for n in numbers_in(&mask_aircraft(&normalise(&mask_ids(s, ids)))) {
                    push_num(&n, out);
                }
            }
        }
        Value::Array(a) => {
            out.push(Fact { value: a.len() as f64, kind: Kind::Count });
            a.iter().for_each(|x| collect(x, kind, ids, out));
            diffs(a.iter().filter_map(|x| x.as_f64()).collect(), kind, out);
        }
        Value::Object(o) => {
            for (k, x) in o {
                collect(x, facts::kind_of_key(k).unwrap_or(kind), ids, out);
            }
            if !o.is_empty() && o.keys().all(|k| is_hex_id(k)) {
                diffs(o.values().filter_map(|x| x.as_f64()).collect(), kind, out);
            }
            for (a, b) in [("t0", "t1"), ("t", "t_end"), ("from_s", "to_s"), ("first_s", "last_s")] {
                if let (Some(a), Some(b)) = (o.get(a).and_then(|x| x.as_f64()), o.get(b).and_then(|x| x.as_f64())) {
                    out.push(Fact { value: (b - a).abs(), kind: Kind::Time });
                }
            }
        }
        _ => {}
    }
}

fn diffs(v: Vec<f64>, kind: Kind, out: &mut Vec<Fact>) {
    if v.len() < 2 || v.len() > 8 {
        return;
    }
    for (i, a) in v.iter().enumerate() {
        for b in &v[i + 1..] {
            out.push(Fact { value: (a - b).abs(), kind });
        }
    }
}

fn rounding(n: &Num) -> f64 {
    if let Some(d) = n.text.split_once('.').map(|(_, d)| d.len()) {
        return 0.5 * 10f64.powi(-(d as i32)) + 1e-9;
    }
    let v = n.value;
    if n.unit != "clock" && v >= 100.0 && v % 100.0 == 0.0 {
        50.0
    } else if n.unit != "clock" && v >= 10.0 && v % 10.0 == 0.0 {
        5.0
    } else {
        0.5
    }
}

fn kinds_match(stated: Kind, fact: Kind) -> bool {
    stated == fact || fact == Kind::Any || (stated == Kind::Angle && fact == Kind::Rate)
}

pub fn number_ok(n: &Num, allowed: &[Fact]) -> bool {
    let unit = unit_kind(&n.unit);
    if unit.is_none() && n.value.fract() == 0.0 && n.value.abs() <= 4.0 {
        return true;
    }
    let (kind, mul, tol) = unit.map(|(k, m, t)| (Some(k), m, t)).unwrap_or((None, 1.0, 0.0));
    let v = n.value * mul;
    let within = rounding(n) * mul + tol;
    allowed.iter().any(|f| kind.is_none_or(|k| kinds_match(k, f.kind)) && (f.value - v).abs() <= within)
}

pub const AIRCRAFT_VOCAB: &[(&str, &[&str])] = &[
    ("spitfire", &["spitfire"]),
    ("hurricane", &["hurricane"]),
    ("defiant", &["defiant"]),
    ("blenheim", &["blenheim"]),
    ("gladiator", &["gladiator"]),
    ("bf 109", &["bf 109"]),
    ("me 109", &["bf 109"]),
    ("bf 110", &["bf 110"]),
    ("me 110", &["bf 110"]),
    ("he 111", &["he 111"]),
    ("he 115", &["he 115"]),
    ("ju 87", &["ju 87"]),
    ("ju 88", &["ju 88"]),
    ("do 17", &["do 17"]),
    ("do 215", &["do 215"]),
    ("stuka", &["ju 87"]),
    ("messerschmitt", &["bf 109", "bf 110"]),
    ("heinkel", &["he 111", "he 115"]),
    ("dornier", &["do 17", "do 215"]),
    ("junkers", &["ju 87", "ju 88"]),
];

fn find_word(hay: &str, needle: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = hay[from..].find(needle) {
        let s = from + i;
        let mut e = s + needle.len();
        let before = hay[..s].chars().next_back().is_none_or(|c| !is_word(c));
        let rest = &hay[e..];
        let ends_digit = needle.chars().last().is_some_and(|c| c.is_ascii_digit());
        let after_ok = match rest.chars().next() {
            None => true,
            Some(c) if !is_word(c) => true,
            Some('s') => rest[1..].chars().next().is_none_or(|c| !is_word(c)),
            Some(c) if ends_digit && c.is_alphabetic() => {
                e += rest.chars().take_while(|c| c.is_alphanumeric()).map(|c| c.len_utf8()).sum::<usize>();
                true
            }
            _ => false,
        };
        if before && after_ok {
            out.push((s, e));
        }
        from = s + needle.len();
    }
    out
}

pub fn mask_aircraft(normalised: &str) -> String {
    let mut s = normalised.to_string();
    for (name, _) in AIRCRAFT_VOCAB {
        if !name.chars().any(|c| c.is_ascii_digit()) {
            continue;
        }
        let hits = find_word(&s, name);
        for (a, b) in hits.into_iter().rev() {
            s.replace_range(a..b, "aircrafttype");
        }
    }
    s
}

fn sentences(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = s.chars().collect();
    for (i, &c) in chars.iter().enumerate() {
        cur.push(c);
        if matches!(c, '.' | '!' | '?') && chars.get(i + 1).is_none_or(|n| n.is_whitespace()) {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur);
    }
    out
}

pub fn checked_numbers(sentence: &str, k: &Known) -> Vec<Num> {
    numbers_in(&mask_aircraft(&normalise(&mask_ids(sentence, &k.ids))))
}

pub fn unsupported_in(sentence: &str, k: &Known, extra_lower: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let extra = normalise(extra_lower);
    for n in checked_numbers(sentence, k) {
        let mut ok = number_ok(&n, &k.allowed);
        if !ok && unit_kind(&n.unit).is_none() && k.type_numbers.contains(&n.value) {
            ok = true;
        }
        if !ok && !extra.is_empty() {
            ok = numbers_in(&extra).iter().any(|e| (e.value - n.value).abs() < 0.051);
        }
        if !ok {
            bad.push(format!("number {} {}", n.text, n.unit).trim().to_string());
        }
    }
    let low = normalise(sentence);
    for (name, forms) in AIRCRAFT_VOCAB {
        if find_word(&low, name).is_empty() {
            continue;
        }
        let in_facts = forms.iter().any(|f| !find_word(&k.text, f).is_empty());
        if !in_facts && find_word(&extra, name).is_empty() {
            bad.push(format!("aircraft {name}"));
        }
    }
    for id in &k.ids {
        let Some(own) = k.aircraft_of.get(id) else { continue };
        for (_, e) in find_word(&low, id) {
            let rest = low[e..].trim_start();
            let Some(inner) = rest.strip_prefix('(').and_then(|r| r.split(')').next()) else { continue };
            for (name, forms) in AIRCRAFT_VOCAB {
                if !find_word(inner, name).is_empty() && !forms.iter().any(|f| !find_word(own, f).is_empty()) {
                    bad.push(format!("aircraft {name} for {id}, which is a {own}"));
                }
            }
        }
    }
    bad.dedup();
    bad
}

pub fn run(analysis: &mut Value, facts: &Value, culture_text: &str, strip: bool) -> Value {
    let k = known(facts);
    let culture_lower = culture_text.to_lowercase();
    let mut found: Vec<Value> = Vec::new();
    let mut checked = 0usize;
    walk(analysis, "", &mut |path, s| {
        let extra = if path.starts_with("closing") { culture_lower.as_str() } else { "" };
        let mut kept = String::new();
        let mut changed = false;
        for sent in sentences(s) {
            checked += checked_numbers(&sent, &k).len();
            let bad = unsupported_in(&sent, &k, extra);
            if bad.is_empty() {
                kept.push_str(&sent);
            } else {
                for b in &bad {
                    found.push(json!({"field": path, "what": b, "sentence": sent.trim(), "removed": strip}));
                }
                if strip {
                    changed = true;
                } else {
                    kept.push_str(&sent);
                }
            }
        }
        if changed {
            let kept = kept.trim().to_string();
            Some(if kept.is_empty() { "(removed: unsupported specifics not found in the facts)".to_string() } else { kept })
        } else {
            None
        }
    });
    let status = if found.is_empty() { "ok" } else if strip { "stripped" } else { "flagged" };
    json!({"status": status, "numbers_checked": checked, "unsupported": found})
}

fn walk(v: &mut Value, path: &str, f: &mut dyn FnMut(&str, &str) -> Option<String>) {
    match v {
        Value::String(s) => {
            if let Some(n) = f(path, s) {
                *s = n;
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter_mut().enumerate() {
                walk(x, &format!("{path}[{i}]"), f);
            }
        }
        Value::Object(o) => {
            for (k, x) in o.iter_mut() {
                let p = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
                walk(x, &p, f);
            }
        }
        _ => {}
    }
}
