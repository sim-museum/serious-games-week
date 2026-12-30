// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::collections::HashMap;

pub const SCHEMA: i64 = 1;

pub const SECTIONS: &[&str] =
    &["schema", "recording", "window", "combatants", "formations", "engagements", "phases", "shots", "outcomes", "telemetry_summary", "flags", "unknown"];

const LIST_SECTIONS: &[&str] = &["combatants", "formations", "engagements", "phases", "shots", "outcomes", "flags", "unknown"];
const OBJECT_SECTIONS: &[&str] = &["recording", "window", "telemetry_summary"];

pub fn validate(f: &Value) -> Result<(), String> {
    let Some(o) = f.as_object() else {
        return Err("The facts file is not a facts document (no JSON object).".into());
    };
    match o.get("schema").and_then(|s| s.as_i64()) {
        Some(SCHEMA) => {}
        Some(n) => return Err(format!("The facts file has schema {n}; this version reads schema {SCHEMA}.")),
        None => return Err("The facts file has no schema number; it was not written by replaylab-facts.".into()),
    }
    for k in LIST_SECTIONS {
        if o.get(*k).is_some_and(|v| !v.is_array()) {
            return Err(format!("The facts file's {k} section is not a list."));
        }
    }
    for k in OBJECT_SECTIONS {
        if o.get(*k).is_some_and(|v| !v.is_object()) {
            return Err(format!("The facts file's {k} section is not an object."));
        }
    }
    if o.get("combatants").and_then(|c| c.as_array()).is_none() {
        return Err("The facts file has no combatants list.".into());
    }
    Ok(())
}

pub fn missing_sections(f: &Value) -> Vec<&'static str> {
    SECTIONS.iter().copied().filter(|k| f.get(*k).is_none()).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Length,
    Time,
    Angle,
    Speed,
    Rate,
    G,
    Count,
    Fraction,
    Any,
}

pub fn kind_of_key(k: &str) -> Option<Kind> {
    let has = |suf: &str| k.ends_with(suf) || k.contains(&format!("{suf}_"));
    match k {
        "t" | "t0" | "t1" | "t_end" => return Some(Kind::Time),
        "max_g" => return Some(Kind::G),
        "hits" | "rounds_fired" | "size" | "target_size" | "hits_on_unit" | "unit_members_hit" | "hits_by_target" => return Some(Kind::Count),
        "fraction_within_3km" => return Some(Kind::Fraction),
        "schema" => return Some(Kind::Any),
        _ => {}
    }
    if has("_degs") {
        Some(Kind::Rate)
    } else if has("_deg") {
        Some(Kind::Angle)
    } else if has("_ms") {
        Some(Kind::Speed)
    } else if has("_m") || k.starts_with("e_m_") {
        Some(Kind::Length)
    } else if k.ends_with("_s") {
        Some(Kind::Time)
    } else {
        None
    }
}

pub fn show(v: &Value) -> String {
    match v {
        Value::Null => "UNKNOWN".into(),
        Value::String(s) if s.trim().is_empty() => "UNKNOWN".into(),
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Array(a) => format!("[{}]", a.iter().map(show).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!("{{{}}}", o.iter().map(|(k, v)| format!("{k}={}", show(v))).collect::<Vec<_>>().join(", ")),
    }
}

pub struct Rendered {
    pub core: String,
    pub telemetry: String,
    pub derived: Vec<(f64, Kind)>,
}
impl Rendered {
    pub fn text(&self, with_telemetry: bool) -> String {
        if with_telemetry && !self.telemetry.is_empty() {
            format!("{}\n\n{}", self.core, self.telemetry)
        } else {
            self.core.clone()
        }
    }
}

pub fn arr<'a>(f: &'a Value, key: &str) -> &'a [Value] {
    f.get(key).and_then(|v| v.as_array()).map(|a| a.as_slice()).unwrap_or(&[])
}

fn known(s: &str) -> Option<&str> {
    let t = s.trim();
    (!t.is_empty() && t != "UNKNOWN").then_some(t)
}

pub struct Names {
    labels: HashMap<String, String>,
}
impl Names {
    pub fn of(f: &Value) -> Names {
        let mut labels = HashMap::new();
        for c in arr(f, "combatants") {
            let Some(id) = c.get("id").and_then(|x| x.as_str()) else { continue };
            let s = |k: &str| c.get(k).and_then(|x| x.as_str()).and_then(known).map(String::from);
            let mut l = s("aircraft").or_else(|| s("call")).unwrap_or_else(|| "UNKNOWN aircraft".into());
            if c.get("player").and_then(|p| p.as_bool()) == Some(true) {
                l.push_str(", player");
            }
            labels.insert(id.to_string(), l);
        }
        for fo in arr(f, "formations") {
            let Some(id) = fo.get("id").and_then(|x| x.as_str()) else { continue };
            let g = |k: &str| fo.get(k).map(show).unwrap_or_else(|| "UNKNOWN".into());
            labels.insert(id.to_string(), format!("{} of {} {}, {}", g("kind"), g("size"), g("aircraft"), g("side")));
        }
        Names { labels }
    }
    pub fn is_id(&self, s: &str) -> bool {
        self.labels.contains_key(s)
    }
    pub fn label(&self, id: &str) -> String {
        match self.labels.get(id) {
            Some(l) => format!("{id} ({l})"),
            None => known(id).map(String::from).unwrap_or_else(|| "UNKNOWN".into()),
        }
    }
    pub fn fmt(&self, v: &Value) -> String {
        match v {
            Value::String(s) if self.is_id(s) => self.label(s),
            Value::Array(a) => format!("[{}]", a.iter().map(|x| self.fmt(x)).collect::<Vec<_>>().join(", ")),
            Value::Object(o) => format!(
                "{{{}}}",
                o.iter()
                    .map(|(k, v)| if self.is_id(k) { format!("{}: {}", self.label(k), self.fmt(v)) } else { format!("{k}={}", self.fmt(v)) })
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            _ => show(v),
        }
    }
}

fn get(o: &Map<String, Value>, k: &str) -> String {
    o.get(k).map(show).unwrap_or_else(|| "UNKNOWN".into())
}

fn rest(o: &Map<String, Value>, skip: &[&str], nm: &Names) -> String {
    o.iter().filter(|(k, _)| !skip.contains(&k.as_str())).map(|(k, v)| format!(", {k}={}", nm.fmt(v))).collect()
}

fn num(v: Option<&Value>) -> Option<f64> {
    v.and_then(|x| x.as_f64())
}

pub fn trim_num(d: f64) -> String {
    let r = (d * 10.0).round() / 10.0;
    if r.fract() == 0.0 { format!("{}", r as i64) } else { format!("{r}") }
}

fn span(o: &Map<String, Value>, a: &str, b: &str, derived: &mut Vec<(f64, Kind)>) -> String {
    match (num(o.get(a)), num(o.get(b))) {
        (Some(x), Some(y)) => {
            derived.push(((y - x).abs(), Kind::Time));
            format!(" ({} s)", trim_num(y - x))
        }
        _ => String::new(),
    }
}

fn lead_line(label: &str, m: &Value, nm: &Names, derived: &mut Vec<(f64, Kind)>) -> Option<String> {
    let o = m.as_object()?;
    if o.len() != 2 {
        return None;
    }
    let mut it = o.iter();
    let (ka, va) = it.next()?;
    let (kb, vb) = it.next()?;
    let (a, b) = (va.as_f64()?, vb.as_f64()?);
    let (hi, lo, d) = if a >= b { (ka, kb, a - b) } else { (kb, ka, b - a) };
    derived.push((d, Kind::Length));
    Some(format!("    (derived) {label}: {} is ahead of {} by {} m", nm.label(hi), nm.label(lo), trim_num(d)))
}

fn tally(items: &[Value], key: &str, derived: &mut Vec<(f64, Kind)>) -> String {
    let mut order: Vec<String> = Vec::new();
    let mut n: HashMap<String, usize> = HashMap::new();
    for x in items {
        let v = x.get(key).map(show).unwrap_or_else(|| "UNKNOWN".into());
        if !n.contains_key(&v) {
            order.push(v.clone());
        }
        *n.entry(v).or_default() += 1;
    }
    order
        .iter()
        .map(|k| {
            derived.push((n[k] as f64, Kind::Count));
            format!("{} {k}", n[k])
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn count(n: usize, derived: &mut Vec<(f64, Kind)>) -> usize {
    derived.push((n as f64, Kind::Count));
    n
}

fn player(f: &Value) -> Option<&str> {
    f.pointer("/recording/player_id").and_then(|x| x.as_str()).and_then(known)
}

pub fn render(f: &Value) -> Rendered {
    let nm = Names::of(f);
    let mut d: Vec<(f64, Kind)> = Vec::new();
    let mut o = String::new();
    o.push_str(
        "FACTS (schema 1 from the recording; times are seconds on the recording clock; the unit is in each key name: \
_m metres, _s seconds, _deg degrees, _ms metres per second, _degs degrees per second, energy e_m = metres of specific \
energy height; every UNKNOWN is something the recording does not give: do not fill it in)\n",
    );
    let missing = missing_sections(f);
    if !missing.is_empty() {
        o.push_str(&format!("Sections missing from this facts file (all UNKNOWN): {}\n", missing.join(", ")));
    }
    match f.get("recording").and_then(|r| r.as_object()) {
        Some(r) => {
            let keys = ["file", "game", "date", "duration_s", "player_id"];
            let items: Vec<String> = keys.iter().map(|k| format!("{k}={}", get(r, k))).collect();
            o.push_str(&format!("Recording: {}{}\n", items.join(", "), rest(r, &keys, &nm)));
        }
        None => o.push_str("Recording: UNKNOWN\n"),
    }
    match f.get("window").and_then(|r| r.as_object()) {
        Some(w) => {
            let s = span(w, "from_s", "to_s", &mut d);
            o.push_str(&format!("Window analysed: from_s={}, to_s={}{s}\n", get(w, "from_s"), get(w, "to_s")));
        }
        None => o.push_str("Window analysed: UNKNOWN\n"),
    }
    let shots = arr(f, "shots");
    match player(f) {
        Some(p) => {
            let fired: Vec<&Value> = shots.iter().filter(|s| s.get("shooter").and_then(|x| x.as_str()) == Some(p)).collect();
            let scored: f64 = fired.iter().filter_map(|s| num(s.get("hits"))).sum();
            let taken: f64 = shots.iter().filter_map(|s| num(s.pointer(&format!("/hits_by_target/{p}")))).sum();
            d.push((fired.len() as f64, Kind::Count));
            d.push((scored, Kind::Count));
            d.push((taken, Kind::Count));
            o.push_str(&format!(
                "Player: {}; (derived) bursts fired {}, hits scored {}, hits taken {}\n",
                nm.label(p),
                fired.len(),
                trim_num(scored),
                trim_num(taken)
            ));
        }
        None => o.push_str("Player: UNKNOWN\n"),
    }

    let cs = arr(f, "combatants");
    o.push_str(&format!("\nCOMBATANTS ({}", count(cs.len(), &mut d)));
    if !cs.is_empty() {
        o.push_str(&format!(": {}", tally(cs, "side", &mut d)));
    }
    o.push_str(")\n");
    if cs.is_empty() {
        o.push_str("  UNKNOWN: no combatants listed\n");
    }
    for c in cs {
        let Some(c) = c.as_object() else { continue };
        let mut line = format!(
            "  {}: call {}, side {}, aircraft {} ({}), flight {}, role {}, first_s={}, last_s={}, removed_at_s={}, fuel_pct_end={}",
            get(c, "id"),
            get(c, "call"),
            get(c, "side"),
            get(c, "aircraft"),
            get(c, "type_role"),
            get(c, "flight"),
            get(c, "role"),
            get(c, "first_s"),
            get(c, "last_s"),
            get(c, "removed_at_s"),
            get(c, "fuel_pct_end")
        );
        if c.get("player").and_then(|p| p.as_bool()) == Some(true) {
            line.push_str(", THE PLAYER");
        }
        let skip = ["id", "call", "side", "aircraft", "type_role", "flight", "role", "player", "fuel_pct_end", "first_s", "last_s", "removed_at_s"];
        line.push_str(&rest(c, &skip, &nm));
        o.push_str(&line);
        o.push('\n');
    }

    let fs = arr(f, "formations");
    o.push_str(&format!("\nFORMATIONS ({})\n", count(fs.len(), &mut d)));
    if f.get("formations").is_none() {
        o.push_str("  UNKNOWN\n");
    } else if fs.is_empty() {
        o.push_str("  none detected\n");
    }
    for fo in fs {
        let Some(fo) = fo.as_object() else { continue };
        let dur = span(fo, "t0", "t1", &mut d);
        let mut line = format!(
            "  {} {} of {} {} {} ({}) t={}-{} s{dur}, lead {}, members {}, spacing_m_median={}, heading_deg={}",
            get(fo, "id"),
            get(fo, "kind"),
            get(fo, "size"),
            get(fo, "side"),
            get(fo, "aircraft"),
            get(fo, "type_role"),
            get(fo, "t0"),
            get(fo, "t1"),
            fo.get("lead").map(|v| nm.fmt(v)).unwrap_or_else(|| "UNKNOWN".into()),
            fo.get("members").map(show).unwrap_or_else(|| "UNKNOWN".into()),
            get(fo, "spacing_m_median"),
            get(fo, "heading_deg")
        );
        let skip = ["id", "kind", "size", "side", "aircraft", "type_role", "t0", "t1", "lead", "members", "spacing_m_median", "heading_deg"];
        line.push_str(&rest(fo, &skip, &nm));
        o.push_str(&line);
        o.push('\n');
    }

    let es = arr(f, "engagements");
    o.push_str(&format!("\nENGAGEMENTS ({})\n", count(es.len(), &mut d)));
    if f.get("engagements").is_none() {
        o.push_str("  UNKNOWN\n");
    } else if es.is_empty() {
        o.push_str("  none detected (no opposed fighters came inside merge range)\n");
    }
    for e in es {
        let Some(e) = e.as_object() else { continue };
        let dur = span(e, "t0", "t1", &mut d);
        let between = e.get("combatants").map(|v| nm.fmt(v)).unwrap_or_else(|| "UNKNOWN".into());
        o.push_str(&format!("  {} t={}-{} s{dur} between: {between}", get(e, "id"), get(e, "t0"), get(e, "t1")));
        o.push_str(&rest(e, &["id", "t0", "t1", "combatants", "start_state", "advantage_at_start", "events"], &nm));
        o.push('\n');
        match e.get("start_state").and_then(|s| s.as_object()) {
            Some(ss) => {
                for (id, st) in ss {
                    let line = match st.as_object() {
                        Some(st) => ["alt_m", "tas_ms", "energy_m", "ata_to_nearest_opponent_deg"]
                            .iter()
                            .map(|k| format!("{k}={}", get(st, k)))
                            .collect::<Vec<_>>()
                            .join(", ")
                            + &rest(st, &["alt_m", "tas_ms", "energy_m", "ata_to_nearest_opponent_deg"], &nm),
                        None => show(st),
                    };
                    o.push_str(&format!("    start state {}: {line}\n", nm.label(id)));
                }
                let vals: Vec<&Map<String, Value>> = ss.values().filter_map(|v| v.as_object()).collect();
                if vals.len() == 2 {
                    for k in ["alt_m", "tas_ms", "energy_m"] {
                        if let (Some(a), Some(b)) = (num(vals[0].get(k)), num(vals[1].get(k))) {
                            d.push(((a - b).abs(), kind_of_key(k).unwrap_or(Kind::Any)));
                        }
                    }
                }
            }
            None => o.push_str("    start state: UNKNOWN\n"),
        }
        match e.get("advantage_at_start").and_then(|s| s.as_object()) {
            Some(a) => {
                let keys = ["altitude", "speed", "energy", "position"];
                let items: Vec<String> = keys.iter().map(|k| format!("{k} {}", a.get(*k).map(|v| nm.fmt(v)).unwrap_or_else(|| "UNKNOWN".into()))).collect();
                o.push_str(&format!("    advantage at start: {}{}\n", items.join(", "), rest(a, &keys, &nm)));
            }
            None => o.push_str("    advantage at start: UNKNOWN\n"),
        }
        let evs: &[Value] = e.get("events").and_then(|v| v.as_array()).map(|a| a.as_slice()).unwrap_or(&[]);
        let evs_s: Vec<String> = evs
            .iter()
            .filter_map(|v| v.as_object())
            .map(|v| {
                let mut s = format!("t={} s {}", get(v, "t"), v.get("what").map(show).unwrap_or_default());
                if let Some(r) = v.get("ref") {
                    s.push_str(&format!(" {}", show(r)));
                }
                s + &rest(v, &["t", "what", "ref"], &nm)
            })
            .collect();
        o.push_str(&format!("    events ({}): {}\n", count(evs.len(), &mut d), if evs_s.is_empty() { "none".into() } else { evs_s.join("; ") }));
    }

    let ps = arr(f, "phases");
    o.push_str(&format!("\nPHASES ({}", count(ps.len(), &mut d)));
    if !ps.is_empty() {
        o.push_str(&format!(": {}", tally(ps, "kind", &mut d)));
    }
    o.push_str(")\n");
    if ps.is_empty() {
        o.push_str("  none detected (UNKNOWN how the fight developed)\n");
    }
    for p in ps {
        let Some(p) = p.as_object() else { continue };
        let dur = span(p, "t0", "t1", &mut d);
        let between = p.get("between").map(|v| nm.fmt(v)).unwrap_or_else(|| "UNKNOWN".into());
        let mut line = format!("  {} t={}-{} s{dur} {} between: {between}, confidence {}", get(p, "id"), get(p, "t0"), get(p, "t1"), get(p, "kind"), get(p, "confidence"));
        line.push_str(&rest(p, &["id", "t0", "t1", "kind", "between", "confidence"], &nm));
        if p.keys().any(|k| k.contains("first_minus_second")) {
            let b: Vec<&str> = p.get("between").and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).collect()).unwrap_or_default();
            if b.len() == 2 {
                line.push_str(&format!(" (first = {}, second = {})", b[0], b[1]));
            }
        }
        if p.get("confidence").and_then(|c| c.as_str()) == Some("low") {
            line.push_str(" [LOW CONFIDENCE: do not over-interpret this phase]");
        }
        o.push_str(&line);
        o.push('\n');
        for (key, label) in [
            ("e_m_start", "energy height at phase start"),
            ("e_m_merge", "energy height at the merge"),
            ("e_m_end", "energy height at phase end"),
        ] {
            if let Some(l) = p.get(key).and_then(|m| lead_line(label, m, &nm, &mut d)) {
                o.push_str(&l);
                o.push('\n');
            }
        }
        for (k, v) in p {
            if let (Some(kind), Some(m)) = (kind_of_key(k), v.as_object()) {
                let xs: Vec<f64> = m.values().filter_map(|x| x.as_f64()).collect();
                if xs.len() == 2 && !k.starts_with("e_m_") {
                    d.push(((xs[0] - xs[1]).abs(), kind));
                }
            }
        }
    }

    o.push_str(&format!("\nSHOTS ({} bursts", count(shots.len(), &mut d)));
    if !shots.is_empty() {
        let rounds: f64 = shots.iter().filter_map(|s| num(s.get("rounds_fired"))).sum();
        let hits: f64 = shots.iter().filter_map(|s| num(s.get("hits"))).sum();
        let unk = shots.iter().filter(|s| num(s.get("rounds_fired")).is_none()).count();
        d.push((rounds, Kind::Count));
        d.push((hits, Kind::Count));
        d.push((unk as f64, Kind::Count));
        o.push_str(&format!(
            ": {}; (derived) rounds recorded {}, rounds UNKNOWN in {} bursts, hits {}",
            tally(shots, "result", &mut d),
            trim_num(rounds),
            unk,
            trim_num(hits)
        ));
    }
    o.push_str(")\n");
    if f.get("shots").is_none() {
        o.push_str("  UNKNOWN whether any shots were fired\n");
    } else if shots.is_empty() {
        o.push_str("  none recorded\n");
    }
    for (i, s) in shots.iter().enumerate() {
        let Some(s) = s.as_object() else { continue };
        let w = |k: &str| s.get(k).map(|v| nm.fmt(v)).unwrap_or_else(|| "UNKNOWN".into());
        let dur = span(s, "t", "t_end", &mut d);
        let mut line = format!("  S{} t={}-{} s{dur} {} -> {}", i + 1, get(s, "t"), get(s, "t_end"), w("shooter"), w("target"));
        let fixed = ["target_source", "rounds_fired", "hits", "hits_by_target", "range_m", "ata_deg", "angle_off_deg", "deflection_deg", "result"];
        for k in fixed {
            line.push_str(&format!(", {k}={}", w(k)));
        }
        let mut skip = vec!["t", "t_end", "shooter", "target"];
        skip.extend(fixed);
        line.push_str(&rest(s, &skip, &nm));
        o.push_str(&line);
        o.push('\n');
    }

    let os = arr(f, "outcomes");
    o.push_str(&format!("\nOUTCOMES ({}", count(os.len(), &mut d)));
    if !os.is_empty() {
        o.push_str(&format!(": {}", tally(os, "event", &mut d)));
    }
    o.push_str("; the recording has no kill event)\n");
    if f.get("outcomes").is_none() {
        o.push_str("  UNKNOWN whether any aircraft was damaged or lost\n");
    } else if os.is_empty() {
        o.push_str("  none recorded (UNKNOWN whether any aircraft was damaged or lost)\n");
    }
    for (i, s) in os.iter().enumerate() {
        let Some(s) = s.as_object() else { continue };
        let w = |k: &str| s.get(k).map(|v| nm.fmt(v)).unwrap_or_else(|| "UNKNOWN".into());
        let mut line = format!("  O{} t={} s {}", i + 1, get(s, "t"), get(s, "event"));
        if s.contains_key("object") {
            line.push_str(&format!(" of {}", w("object")));
        }
        if s.contains_key("by") {
            line.push_str(&format!(" by {}", w("by")));
        }
        line.push_str(&rest(s, &["t", "event", "object", "by", "confidence"], &nm));
        if s.get("confidence").and_then(|c| c.as_str()) == Some("low") {
            line.push_str(" [LOW CONFIDENCE: inferred, not a recorded kill]");
        }
        o.push_str(&line);
        o.push('\n');
    }

    o.push_str("\nFLAGS (detector remarks)\n");
    if f.get("flags").is_none() {
        o.push_str("  UNKNOWN\n");
    } else if arr(f, "flags").is_empty() {
        o.push_str("  none\n");
    }
    for (i, s) in arr(f, "flags").iter().enumerate() {
        o.push_str(&format!("  F{} {}\n", i + 1, show(s)));
    }
    o.push_str("\nNOT IN THE RECORDING (UNKNOWN by nature)\n");
    if f.get("unknown").is_none() {
        o.push_str("  UNKNOWN (list missing)\n");
    } else if arr(f, "unknown").is_empty() {
        o.push_str("  none listed\n");
    }
    for s in arr(f, "unknown") {
        o.push_str(&format!("  - {}\n", show(s)));
    }

    let mut tel = String::new();
    if let Some(t) = f.get("telemetry_summary").and_then(|t| t.as_object()) {
        tel.push_str(&format!("TELEMETRY SUMMARY ({} aircraft)\n", count(t.len(), &mut d)));
        let sorted: BTreeMap<&String, &Value> = t.iter().collect();
        for (id, v) in sorted {
            let line = match v.as_object() {
                Some(m) => {
                    if let Some([lo, hi]) = m.get("alt_m").and_then(|a| a.as_array()).map(|a| a.as_slice()) {
                        if let (Some(lo), Some(hi)) = (lo.as_f64(), hi.as_f64()) {
                            d.push(((hi - lo).abs(), Kind::Length));
                        }
                    }
                    let keys = ["max_g", "min_ias_ms", "alt_m", "energy_loss_m"];
                    keys.iter().map(|k| format!("{k}={}", get(m, k))).collect::<Vec<_>>().join(", ") + &rest(m, &keys, &nm)
                }
                None => show(v),
            };
            tel.push_str(&format!("  {}: {line}\n", nm.label(id)));
        }
    } else {
        tel.push_str("TELEMETRY SUMMARY: UNKNOWN\n");
    }
    Rendered { core: o.trim_end().to_string(), telemetry: tel.trim_end().to_string(), derived: d }
}

fn strs(f: &Value, key: &str) -> Vec<String> {
    let mut v: Vec<String> = arr(f, "combatants")
        .iter()
        .filter_map(|c| c.get(key).and_then(|x| x.as_str()).and_then(known))
        .map(|s| s.to_string())
        .collect();
    v.sort();
    v.dedup();
    v
}

pub fn sides(f: &Value) -> Vec<String> {
    strs(f, "side")
}
pub fn aircraft(f: &Value) -> Vec<String> {
    strs(f, "aircraft")
}

fn side_of<'a>(f: &'a Value, id: &str) -> Option<&'a str> {
    arr(f, "combatants")
        .iter()
        .find(|c| c.get("id").and_then(|x| x.as_str()) == Some(id))
        .and_then(|c| c.get("side").and_then(|x| x.as_str()))
        .and_then(known)
}

pub fn situation_tags(f: &Value) -> Vec<String> {
    let mut all = String::new();
    for s in arr(f, "flags") {
        all.push_str(&show(s).to_lowercase());
        all.push('\n');
    }
    for o in arr(f, "outcomes") {
        if let Some(s) = o.get("text").and_then(|x| x.as_str()) {
            all.push_str(&s.to_lowercase());
            all.push('\n');
        }
    }
    let has = |w: &[&str]| w.iter().any(|x| all.contains(x));
    let kinds: Vec<&str> = arr(f, "phases").iter().filter_map(|p| p.get("kind").and_then(|k| k.as_str())).collect();
    let kind = |k: &str| kinds.contains(&k);
    let me = player(f);
    let my_side = me.and_then(|p| side_of(f, p));
    let mut tags: Vec<&str> = Vec::new();

    if has(&["overextend", "extended too", "extension"]) {
        tags.push("overextension");
    }
    let lower = |p: &Value, key: &str| -> bool {
        let (Some(me), Some(m)) = (me, p.get(key).and_then(|x| x.as_object())) else { return false };
        let Some(mine) = m.get(me).and_then(|x| x.as_f64()) else { return false };
        m.iter().any(|(k, v)| k != me && v.as_f64().is_some_and(|o| o - mine > 150.0))
    };
    let energy_flag = all.contains("energy") && has(&["below", "low energy", "deficit"]);
    let energy_phase = arr(f, "phases").iter().any(|p| lower(p, "e_m_merge") || lower(p, "e_m_end"));
    let energy_start = arr(f, "engagements").iter().any(|e| {
        let ids = e.get("combatants").and_then(|c| c.as_array());
        let mine = me.is_some_and(|p| ids.is_some_and(|a| a.iter().any(|x| x.as_str() == Some(p))));
        let adv = e.pointer("/advantage_at_start/energy").and_then(|x| x.as_str()).and_then(known);
        mine && adv.is_some_and(|a| a != "even" && Some(a) != my_side)
    });
    let fighting = kind("merge") || kind("turn_fight") || kind("energy_fight");
    let bled = fighting
        && me.and_then(|p| f.pointer(&format!("/telemetry_summary/{p}/energy_loss_m"))).and_then(|x| x.as_f64()).is_some_and(|x| x >= 500.0);
    if energy_flag || energy_phase || energy_start || bled {
        tags.push("low energy");
        tags.push("energy");
    }
    if kind("energy_fight") {
        tags.push("energy");
    }
    let miss_defl = arr(f, "shots").iter().any(|s| {
        s.get("result").and_then(|r| r.as_str()) != Some("hit") && s.get("deflection_deg").and_then(|d| d.as_f64()).is_some_and(|d| d >= 15.0)
    });
    if miss_defl || has(&["deflection"]) {
        tags.push("missed deflection");
        tags.push("deflection");
    }
    if has(&["separated", "split", "formation break", "left the formation", "lost the leader"]) {
        tags.push("formation break");
        tags.push("wingman");
    }
    let bombers = arr(f, "combatants").iter().any(|c| c.get("type_role").and_then(|x| x.as_str()) == Some("bomber"));
    let escorted = arr(f, "phases").iter().any(|p| p.get("escorts_at_start").and_then(|x| x.as_array()).is_some_and(|a| !a.is_empty()));
    if kind("escort") || escorted || has(&["escort"]) {
        tags.push("escort");
    }
    if kind("intercept") || has(&["intercept"]) {
        tags.push("intercept");
    }
    if bombers || has(&["bomber"]) {
        tags.push("bomber");
    }
    let head_on = arr(f, "phases").iter().any(|p| p.get("geometry").and_then(|g| g.as_str()) == Some("head_on"));
    if kind("merge") || head_on || has(&["merge", "head-on"]) {
        tags.push("merge");
    }
    if kind("turn_fight") || has(&["turn fight", "turning"]) {
        tags.push("turn fight");
    }
    let removed_after_hits = arr(f, "outcomes").iter().any(|o| o.get("event").and_then(|e| e.as_str()) == Some("removed_after_hits"));
    if removed_after_hits || has(&["shot down", "destroyed", "killed"]) {
        tags.push("kill");
    }
    if has(&["unseen", "not seen", "surprise", "bounce", "no warning"]) {
        tags.push("surprise");
        tags.push("awareness");
    }
    let mut seen: Vec<String> = Vec::new();
    for t in tags {
        if !seen.iter().any(|x| x == t) {
            seen.push(t.to_string());
        }
    }
    seen
}
