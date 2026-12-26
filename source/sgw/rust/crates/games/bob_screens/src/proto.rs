// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::{json, Map, Value};

pub const VERSION: i64 = 1;
pub const MAX_LINE: usize = 1 << 20;
pub const SCREENS: [&str; 42] = ["enddayreview", "orders", "debrief", "rafdirectives", "lwdirectives", "intercept", "planresults", "briefing", "campdebrief", "squadlist", "geschwaderlist", "squadrondetails", "bases", "weather", "logbook", "targetlist", "missionfolder", "hostiles", "acalloc", "review", "mapfilter", "loadsave", "strip", "zoomlevel", "dossier", "route", "takeover", "timecontrol", "message", "msgbox", "diary", "tote", "task", "taskunits", "textentry", "flight", "seats", "waypoint", "unitpick", "targetpick", "thumbnail", "pageform"];
pub const LIVE_FORMS: [&str; 13] = ["squadrondetails", "acalloc", "mapfilter", "zoomlevel", "dossier", "takeover", "timecontrol", "message", "task", "textentry", "flight", "waypoint", "pageform"];

#[derive(Debug, Clone, PartialEq)]
pub enum ToScreens {
    Hello { version: i64, pid: i64, seat: i64, screen: Option<i64> },
    Screen { id: u64, name: String, timeout: u64, live: bool, data: Value },
    Close { id: u64, reason: String },
    Bye,
    Error { id: Option<u64>, code: String, message: String },
    Update { id: u64, data: Value },
    Reserved { id: Option<u64> },
}

#[derive(Debug, Clone, PartialEq)]
pub enum ToBob {
    Hello { version: i64, screens: Vec<String> },
    Result { id: u64, action: String, extra: Map<String, Value> },
    Cancel { id: u64 },
    Closed { id: u64 },
    Event { id: u64, event: Value },
    Error { id: Option<u64>, code: String, message: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bad {
    pub id: Option<u64>,
    pub code: &'static str,
    pub message: String,
}

fn bad(id: Option<u64>, code: &'static str, message: impl Into<String>) -> Bad {
    Bad { id, code, message: message.into() }
}

fn object(line: &str) -> Result<Map<String, Value>, Bad> {
    if line.len() > MAX_LINE {
        return Err(bad(None, "too_long", format!("line of {} bytes (limit {MAX_LINE})", line.len())));
    }
    match serde_json::from_str::<Value>(line) {
        Ok(Value::Object(m)) => Ok(m),
        Ok(_) => Err(bad(None, "protocol", "not a JSON object")),
        Err(e) => Err(bad(None, "protocol", format!("not JSON: {e}"))),
    }
}

fn id_of(m: &Map<String, Value>) -> Option<u64> {
    m.get("id").and_then(Value::as_u64).filter(|i| *i > 0)
}

fn err_fields(m: &Map<String, Value>) -> (String, String) {
    let e = m.get("error");
    let s = |k: &str| e.and_then(|e| e.get(k)).and_then(Value::as_str).unwrap_or("").to_string();
    (s("code"), s("message"))
}

pub fn parse_from_bob(line: &str) -> Result<ToScreens, Bad> {
    let m = object(line)?;
    let id = id_of(&m);
    if let Some(h) = m.get("hello") {
        let g = |k: &str| h.get(k).and_then(Value::as_i64);
        if h.get("from").and_then(Value::as_str) != Some("bob") {
            return Err(bad(None, "protocol", "hello.from is not \"bob\""));
        }
        let version = g("version").ok_or_else(|| bad(None, "protocol", "hello.version missing"))?;
        return Ok(ToScreens::Hello { version, pid: g("pid").unwrap_or(0), seat: g("seat").unwrap_or(0), screen: g("screen") });
    }
    if let Some(s) = m.get("screen") {
        let id = id.ok_or_else(|| bad(None, "protocol", "screen without a positive id"))?;
        let name = s.as_str().ok_or_else(|| bad(Some(id), "protocol", "screen is not a string"))?.to_string();
        let timeout = m.get("timeout").and_then(Value::as_u64).unwrap_or(0);
        let data = m.get("data").cloned().unwrap_or(Value::Null);
        let live = m.get("live").and_then(Value::as_bool).unwrap_or(false);
        return Ok(ToScreens::Screen { id, name, timeout, live, data });
    }
    if m.get("close").is_some() {
        let id = id.ok_or_else(|| bad(None, "protocol", "close without a positive id"))?;
        return Ok(ToScreens::Close { id, reason: m.get("reason").and_then(Value::as_str).unwrap_or("fallback").to_string() });
    }
    if m.contains_key("bye") {
        return Ok(ToScreens::Bye);
    }
    if m.contains_key("error") {
        let (code, message) = err_fields(&m);
        return Ok(ToScreens::Error { id, code, message });
    }
    if let Some(u) = m.get("update") {
        let id = id.ok_or_else(|| bad(None, "protocol", "update without a positive id"))?;
        return Ok(ToScreens::Update { id, data: u.clone() });
    }
    if m.contains_key("event") {
        return Ok(ToScreens::Reserved { id });
    }
    Err(bad(id, "protocol", "no known kind (hello, screen, close, bye, error)"))
}

pub fn parse_from_screens(line: &str) -> Result<ToBob, Bad> {
    let m = object(line)?;
    let id = id_of(&m);
    if let Some(h) = m.get("hello") {
        let version = h.get("version").and_then(Value::as_i64).ok_or_else(|| bad(None, "protocol", "hello.version missing"))?;
        let screens = h.get("screens").and_then(Value::as_array).map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_default();
        return Ok(ToBob::Hello { version, screens });
    }
    if let Some(r) = m.get("result") {
        let id = id.ok_or_else(|| bad(None, "protocol", "result without a positive id"))?;
        let action = r.get("action").and_then(Value::as_str).ok_or_else(|| bad(Some(id), "protocol", "result.action missing"))?;
        let extra = r.as_object().map(|o| o.iter().filter(|(k, _)| k.as_str() != "action").map(|(k, v)| (k.clone(), v.clone())).collect()).unwrap_or_default();
        return Ok(ToBob::Result { id, action: action.to_string(), extra });
    }
    if m.contains_key("cancel") {
        return Ok(ToBob::Cancel { id: id.ok_or_else(|| bad(None, "protocol", "cancel without a positive id"))? });
    }
    if let Some(e) = m.get("event") {
        let id = id.ok_or_else(|| bad(None, "protocol", "event without a positive id"))?;
        return Ok(ToBob::Event { id, event: e.clone() });
    }
    if m.contains_key("closed") {
        return Ok(ToBob::Closed { id: id.ok_or_else(|| bad(None, "protocol", "closed without a positive id"))? });
    }
    if m.contains_key("error") {
        let (code, message) = err_fields(&m);
        return Ok(ToBob::Error { id, code, message });
    }
    Err(bad(id, "protocol", "no known kind (hello, result, cancel, closed, error)"))
}

fn line(v: Value) -> String {
    let mut s = v.to_string();
    s.push('\n');
    s
}

pub fn enc_bob_hello(pid: i64, seat: i64, screen: Option<i64>) -> String {
    let mut h = json!({"from": "bob", "version": VERSION, "pid": pid, "seat": seat});
    if let Some(s) = screen {
        h["screen"] = json!(s);
    }
    line(json!({ "hello": h }))
}

pub fn enc_screens_hello(version: i64) -> String {
    line(json!({"hello": {"from": "bob-screens", "version": version, "screens": &SCREENS[..]}}))
}

pub fn enc_screen(id: u64, name: &str, timeout: u64, data: &Value) -> String {
    let mut v = json!({"id": id, "screen": name});
    if timeout > 0 {
        v["timeout"] = json!(timeout);
    }
    v["data"] = data.clone();
    line(v)
}

pub fn enc_screen_live(id: u64, name: &str, data: &Value) -> String {
    line(json!({"id": id, "screen": name, "live": true, "data": data}))
}

pub fn enc_update(id: u64, data: &Value) -> String {
    line(json!({"id": id, "update": data}))
}

pub fn enc_event(id: u64, event: &Value) -> String {
    line(json!({"id": id, "event": event}))
}

pub fn enc_result(id: u64, action: &str) -> String {
    enc_result_with(id, action, &Map::new())
}

pub fn enc_result_with(id: u64, action: &str, extra: &Map<String, Value>) -> String {
    let mut r = Map::new();
    r.insert("action".into(), json!(action));
    for (k, v) in extra {
        r.insert(k.clone(), v.clone());
    }
    line(json!({"id": id, "result": r}))
}

pub fn enc_cancel(id: u64) -> String {
    line(json!({"id": id, "cancel": true}))
}

pub fn enc_menu() -> String {
    line(json!({"menu": {}}))
}

pub fn enc_menu_key(key: &str) -> String {
    line(json!({"menu": {"key": key}}))
}

pub fn enc_close(id: u64, reason: &str) -> String {
    line(json!({"id": id, "close": true, "reason": reason}))
}

pub fn enc_closed(id: u64) -> String {
    line(json!({"id": id, "closed": true}))
}

pub fn enc_bye() -> String {
    line(json!({"bye": true}))
}

pub fn enc_error(id: Option<u64>, code: &str, message: &str) -> String {
    let mut v = json!({"error": {"code": code, "message": message}});
    if let Some(i) = id {
        v["id"] = json!(i);
    }
    line(v)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub date: String,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EndDay {
    pub date: String,
    pub side: String,
    pub is_final: bool,
    pub selected: usize,
    pub messages: Vec<Message>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Raid {
    pub id: String,
    pub size: i64,
    pub target: String,
    pub time: String,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Orders {
    pub date: String,
    pub time: String,
    pub side: String,
    pub phase: String,
    pub pilot: String,
    pub raids: Vec<Raid>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Debrief {
    pub date: String,
    pub side: String,
    pub unit: String,
    pub enemy_count: String,
    pub enemy_type: String,
    pub enemy_formation: String,
    pub attack_time: String,
    pub attack_place: String,
    pub attack_height: String,
    pub lost_aircraft: String,
    pub lost_pilots: String,
    pub diary: String,
    pub log_hour: String,
    pub log_aircraft: String,
    pub log_duty: String,
    pub log_remarks: String,
    pub log_claims: String,
    pub campaign: bool,
    pub replay: bool,
    pub view: bool,
    pub note: String,
    pub analyse: bool,
    pub report: bool,
    pub diarytab: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlanResults {
    pub side: String,
    pub date: String,
    pub title: String,
    pub intro: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    pub unit: String,
    pub aircraft: String,
    pub duty: String,
    pub callsign: String,
    pub slots: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Briefing {
    pub side: String,
    pub date: String,
    pub mission_title: String,
    pub mission_text: String,
    pub units: Vec<Unit>,
    pub selected: usize,
    pub seat: usize,
    pub ret: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Num { value: i64, min: i64, max: i64, step: i64, unit: String },
    Choice { value: usize, options: Vec<String> },
    Bool { value: bool },
    Info { text: String },
    Text { value: String, max: usize, caret: Option<usize> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct FormRow {
    pub key: String,
    pub label: String,
    pub kind: Kind,
    pub readonly: bool,
    pub note: String,
}

impl FormRow {
    pub fn editable(&self) -> bool {
        !self.readonly && !matches!(self.kind, Kind::Info { .. })
    }

    pub fn text(&self) -> String {
        match &self.kind {
            Kind::Num { value, unit, .. } => if unit.is_empty() { value.to_string() } else { format!("{value} {unit}") },
            Kind::Choice { value, options } => options.get(*value).cloned().unwrap_or_default(),
            Kind::Bool { value } => if *value { "Yes".into() } else { "No".into() },
            Kind::Info { text } => text.clone(),
            Kind::Text { value, caret: Some(c), .. } => {
                let mut v: Vec<char> = value.chars().collect();
                v.insert((*c).min(v.len()), '|');
                v.into_iter().collect()
            }
            Kind::Text { value, .. } => if value.is_empty() { "(none)".into() } else { value.clone() },
        }
    }

    pub fn json(&self) -> Option<Value> {
        match &self.kind {
            Kind::Num { value, .. } => Some(json!(value)),
            Kind::Choice { value, .. } => Some(json!(value)),
            Kind::Bool { value } => Some(json!(value)),
            Kind::Info { .. } => None,
            Kind::Text { value, .. } => Some(json!(value)),
        }
    }

    pub fn step(&mut self, d: i64) -> bool {
        if !self.editable() || d == 0 {
            return false;
        }
        match &mut self.kind {
            Kind::Num { value, min, max, step, .. } => {
                let n = (*value + d * *step).clamp(*min, *max);
                let c = n != *value;
                *value = n;
                c
            }
            Kind::Choice { value, options } => {
                let n = (*value as i64 + d).rem_euclid(options.len() as i64) as usize;
                *value = n;
                true
            }
            Kind::Bool { value } => {
                *value = !*value;
                true
            }
            Kind::Info { .. } | Kind::Text { .. } => false,
        }
    }

    pub fn cycle(&mut self) -> bool {
        if let Kind::Num { value, min, max, step, .. } = &mut self.kind {
            if !self.readonly {
                *value = if *value + *step > *max { *min } else { *value + *step };
                return true;
            }
            return false;
        }
        self.step(1)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    pub title: String,
    pub rows: Vec<FormRow>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Directives {
    pub side: String,
    pub commander: bool,
    pub date: String,
    pub title: String,
    pub intro: String,
    pub sections: Vec<Section>,
    pub live: bool,
    pub name: String,
    pub buttons: Vec<String>,
    pub labels: Vec<(String, String)>,
    pub default: String,
}

impl Directives {
    pub fn settings(&self) -> Map<String, Value> {
        self.sections.iter().flat_map(|s| s.rows.iter()).filter(|r| r.editable()).filter_map(|r| r.json().map(|v| (r.key.clone(), v))).collect()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Intercept {
    pub raid: String,
    pub n: i64,
    pub of: i64,
    pub text: String,
    pub countdown: i64,
    pub dontshow: bool,
}

#[derive(Clone)]
pub struct Pixels(pub std::sync::Arc<Vec<u8>>);

impl std::fmt::Debug for Pixels {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pixels({} bytes)", self.0.len())
    }
}

impl PartialEq for Pixels {
    fn eq(&self, o: &Pixels) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &o.0) || self.0 == o.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Thumbnail {
    pub side: String,
    pub title: String,
    pub date: String,
    pub intro: String,
    pub w: i64,
    pub h: i64,
    pub rgb: Pixels,
    pub view: Option<[i64; 4]>,
}

impl Thumbnail {
    pub fn centre(&self) -> (i64, i64) {
        match self.view {
            Some([x, y, w, h]) => (x + w / 2, y + h / 2),
            None => (self.w / 2, self.h / 2),
        }
    }

    pub fn clamp(&self, x: i64, y: i64) -> (i64, i64) {
        (x.clamp(0, self.w - 1), y.clamp(0, self.h - 1))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScreenData {
    EndDay(EndDay),
    Orders(Orders),
    Debrief(Debrief),
    Directives(Directives),
    Intercept(Intercept),
    PlanResults(PlanResults),
    Briefing(Briefing),
    Table(crate::tables::Table),
    Thumbnail(Thumbnail),
}

impl ScreenData {
    pub fn is_live(&self) -> bool {
        matches!(self, ScreenData::Table(_) | ScreenData::Thumbnail(_)) || matches!(self, ScreenData::Directives(d) if d.live)
    }

    pub fn name(&self) -> &'static str {
        match self {
            ScreenData::EndDay(_) => "enddayreview",
            ScreenData::Orders(_) => "orders",
            ScreenData::Debrief(d) => if d.campaign { "campdebrief" } else { "debrief" },
            ScreenData::PlanResults(_) => "planresults",
            ScreenData::Briefing(_) => "briefing",
            ScreenData::Directives(d) => if d.name == "msgbox" { "msgbox" } else if d.live { LIVE_FORMS.iter().find(|n| **n == d.name).copied().unwrap_or("squadrondetails") } else if d.side == "raf" { "rafdirectives" } else { "lwdirectives" },
            ScreenData::Table(t) => crate::tables::NAMES.iter().find(|n| **n == t.name).copied().unwrap_or("bases"),
            ScreenData::Intercept(_) => "intercept",
            ScreenData::Thumbnail(_) => "thumbnail",
        }
    }

    pub fn ok_action(&self) -> &'static str {
        match self {
            ScreenData::Debrief(d) => if d.campaign { "map" } else { "ok" },
            ScreenData::Intercept(_) | ScreenData::PlanResults(_) => "ok",
            ScreenData::Briefing(_) => "fly",
            ScreenData::Directives(d) => if d.name == "msgbox" { d.labels.first().map_or("esc", |(k, _)| if k == "b1" { "b1" } else if k == "b2" { "b2" } else { "b0" }) } else if d.live { "close" } else if d.commander { "accept" } else { "ok" },
            ScreenData::Table(_) | ScreenData::Thumbnail(_) => "close",
            _ => "continue",
        }
    }

    pub fn parse(name: &str, data: &Value) -> Result<ScreenData, String> {
        let o = data.as_object().ok_or("data is not an object")?;
        let s = |m: &Map<String, Value>, k: &str| -> Result<String, String> {
            match m.get(k) {
                Some(Value::String(x)) => Ok(x.clone()),
                Some(_) => Err(format!("{k} is not a string")),
                None => Err(format!("{k} is missing")),
            }
        };
        let opt = |m: &Map<String, Value>, k: &str| -> Result<String, String> {
            match m.get(k) {
                None | Some(Value::Null) => Ok(String::new()),
                Some(Value::String(x)) => Ok(x.clone()),
                Some(_) => Err(format!("{k} is not a string")),
            }
        };
        let side = |m: &Map<String, Value>| -> Result<String, String> {
            let v = s(m, "side")?;
            if v == "raf" || v == "lw" { Ok(v) } else { Err(format!("side is \"{v}\" (raf or lw)")) }
        };
        let arr = |m: &Map<String, Value>, k: &str, max: usize| -> Result<Vec<Map<String, Value>>, String> {
            let a = m.get(k).and_then(Value::as_array).ok_or_else(|| format!("{k} is missing or not an array"))?;
            if a.len() > max {
                return Err(format!("{k} has {} entries (at most {max})", a.len()));
            }
            a.iter().map(|x| x.as_object().cloned().ok_or_else(|| format!("{k} holds a non-object"))).collect()
        };
        match name {
            "enddayreview" => {
                let ms = arr(o, "messages", 64)?;
                if ms.is_empty() {
                    return Err("messages is empty".into());
                }
                let messages = ms.iter().map(|m| Ok(Message { date: opt(m, "date")?, title: s(m, "title")?, body: s(m, "body")? })).collect::<Result<Vec<_>, String>>()?;
                let selected = o.get("selected").and_then(Value::as_u64).unwrap_or(0) as usize;
                if selected >= messages.len() {
                    return Err(format!("selected {selected} is not below {}", messages.len()));
                }
                Ok(ScreenData::EndDay(EndDay { date: s(o, "date")?, side: side(o)?, is_final: o.get("final").and_then(Value::as_bool).unwrap_or(false), selected, messages }))
            }
            "orders" => {
                let rs = arr(o, "raids", 64)?;
                let raids = rs.iter().map(|r| {
                    Ok(Raid { id: s(r, "id")?, size: r.get("size").and_then(Value::as_i64).ok_or("raids[].size is missing or not an integer")?, target: opt(r, "target")?, time: opt(r, "time")?, status: opt(r, "status")? })
                }).collect::<Result<Vec<_>, String>>()?;
                Ok(ScreenData::Orders(Orders { date: s(o, "date")?, time: opt(o, "time")?, side: side(o)?, phase: opt(o, "phase")?, pilot: opt(o, "pilot")?, raids, note: opt(o, "note")? }))
            }
            "planresults" => {
                let columns: Vec<String> = o.get("columns").and_then(Value::as_array).ok_or("columns is missing or not an array")?.iter().map(|c| c.as_str().map(str::to_string).ok_or("columns holds a non-string")).collect::<Result<_, _>>()?;
                if !(2..=5).contains(&columns.len()) {
                    return Err(format!("columns has {} entries (2 to 5)", columns.len()));
                }
                let ra = o.get("rows").and_then(Value::as_array).ok_or("rows is missing or not an array")?;
                if ra.len() > 64 {
                    return Err(format!("rows has {} entries (at most 64)", ra.len()));
                }
                let rows = ra.iter().enumerate().map(|(i, r)| {
                    let cells: Vec<String> = r.as_array().ok_or_else(|| format!("rows[{i}] is not an array"))?.iter().map(|c| c.as_str().map(str::to_string).ok_or_else(|| format!("rows[{i}] holds a non-string"))).collect::<Result<_, _>>()?;
                    if cells.len() != columns.len() {
                        return Err(format!("rows[{i}] has {} cells but there are {} columns", cells.len(), columns.len()));
                    }
                    Ok(cells)
                }).collect::<Result<Vec<_>, String>>()?;
                Ok(ScreenData::PlanResults(PlanResults { side: side(o)?, date: opt(o, "date")?, title: s(o, "title")?, intro: opt(o, "intro")?, columns, rows, note: opt(o, "note")? }))
            }
            "briefing" => {
                let us = arr(o, "units", 64)?;
                if us.is_empty() {
                    return Err("units is empty".into());
                }
                let units = us.iter().enumerate().map(|(i, u)| {
                    let slots: Vec<String> = match u.get("slots") {
                        None | Some(Value::Null) => vec![],
                        Some(Value::Array(a)) => {
                            if a.len() > 15 {
                                return Err(format!("units[{i}].slots has {} entries (at most 15)", a.len()));
                            }
                            a.iter().map(|x| x.as_str().map(str::to_string).ok_or_else(|| format!("units[{i}].slots holds a non-string"))).collect::<Result<_, _>>()?
                        }
                        Some(_) => return Err(format!("units[{i}].slots is not an array")),
                    };
                    Ok(Unit { unit: s(u, "unit")?, aircraft: opt(u, "aircraft")?, duty: opt(u, "duty")?, callsign: opt(u, "callsign")?, slots })
                }).collect::<Result<Vec<_>, String>>()?;
                let selected = o.get("selected").and_then(Value::as_u64).unwrap_or(0) as usize;
                if selected >= units.len() {
                    return Err(format!("selected {selected} is not below {}", units.len()));
                }
                let seat = o.get("seat").and_then(Value::as_u64).unwrap_or(0) as usize;
                if seat > 0 && seat >= units[selected].slots.len() {
                    return Err(format!("seat {seat} is not below the selected unit's {} slots", units[selected].slots.len()));
                }
                let (mt, mx) = match o.get("mission") {
                    None | Some(Value::Null) => (String::new(), String::new()),
                    Some(Value::Object(m)) => (opt(m, "title")?, opt(m, "text")?),
                    Some(_) => return Err("mission is not an object".into()),
                };
                Ok(ScreenData::Briefing(Briefing { side: side(o)?, date: opt(o, "date")?, mission_title: mt, mission_text: mx, units, selected, seat, ret: o.get("return").and_then(Value::as_bool).unwrap_or(false) }))
            }
            "debrief" | "campdebrief" => {
                let obj = |k: &str| o.get(k).and_then(Value::as_object).ok_or_else(|| format!("{k} is missing or not an object"));
                let (en, at, lo) = (obj("enemy")?, obj("attack")?, obj("lost")?);
                let lb = match o.get("logbook") {
                    None | Some(Value::Null) => Map::new(),
                    Some(Value::Object(m)) => m.clone(),
                    Some(_) => return Err("logbook is not an object".into()),
                };
                Ok(ScreenData::Debrief(Debrief {
                    date: opt(o, "date")?,
                    side: side(o)?,
                    unit: s(o, "unit")?,
                    enemy_count: s(en, "count")?,
                    enemy_type: s(en, "type")?,
                    enemy_formation: opt(en, "formation")?,
                    attack_time: opt(at, "time")?,
                    attack_place: opt(at, "place")?,
                    attack_height: opt(at, "height")?,
                    lost_aircraft: s(lo, "aircraft")?,
                    lost_pilots: s(lo, "pilots")?,
                    diary: opt(o, "diary")?,
                    log_hour: opt(&lb, "hour")?,
                    log_aircraft: opt(&lb, "aircraft")?,
                    log_duty: opt(&lb, "duty")?,
                    log_remarks: opt(&lb, "remarks")?,
                    log_claims: opt(&lb, "claims")?,
                    campaign: name == "campdebrief",
                    replay: name == "debrief" && o.get("replay").and_then(Value::as_bool).unwrap_or(false),
                    view: name == "debrief" && o.get("replay").and_then(Value::as_bool).unwrap_or(false) && o.get("view").and_then(Value::as_bool).unwrap_or(false),
                    note: opt(o, "note")?,
                    analyse: o.get("analyse").and_then(Value::as_bool).unwrap_or(false),
                    report: o.get("report").and_then(Value::as_bool).unwrap_or(false),
                    diarytab: o.get("diarytab").and_then(Value::as_bool).unwrap_or(false),
                }))
            }
            "msgbox" => parse_msgbox(o),
            "thumbnail" => parse_thumbnail(o),
            "rafdirectives" | "lwdirectives" | "squadrondetails" | "acalloc" | "mapfilter" | "zoomlevel" | "dossier" | "takeover" | "timecontrol" | "message" | "task" | "textentry" | "flight" | "waypoint" | "pageform" => parse_directives(name, o),
            n if crate::tables::NAMES.contains(&n) => crate::tables::Table::parse(name, o).map(ScreenData::Table),
            "intercept" => {
                let int = |k: &str| o.get(k).and_then(Value::as_i64).ok_or_else(|| format!("{k} is missing or not an integer"));
                let (n, of, countdown) = (int("n")?, int("of")?, int("countdown")?);
                if of < 1 || n < 1 || n > of {
                    return Err(format!("n {n} must be from 1 to of {of}"));
                }
                if !(0..=600).contains(&countdown) {
                    return Err(format!("countdown {countdown} is not from 0 to 600"));
                }
                Ok(ScreenData::Intercept(Intercept { raid: opt(o, "raid")?, n, of, text: s(o, "text")?, countdown, dontshow: o.get("dontshow").and_then(Value::as_bool).unwrap_or(false) }))
            }
            other => Err(format!("unknown screen {other}")),
        }
    }
}

fn parse_directives(name: &str, o: &Map<String, Value>) -> Result<ScreenData, String> {
    let st = |m: &Map<String, Value>, k: &str, need: bool| -> Result<String, String> {
        match m.get(k) {
            Some(Value::String(x)) => Ok(x.clone()),
            None | Some(Value::Null) if !need => Ok(String::new()),
            Some(_) => Err(format!("{k} is not a string")),
            None => Err(format!("{k} is missing")),
        }
    };
    let side = st(o, "side", true)?;
    let live = LIVE_FORMS.contains(&name);
    let want = if name == "rafdirectives" { "raf" } else { "lw" };
    let commander;
    if live {
        if side != "raf" && side != "lw" {
            return Err(format!("side is \"{side}\" (raf or lw)"));
        }
        commander = o.get("editable").and_then(Value::as_bool).ok_or("editable is missing or not a bool")?;
    } else {
        if side != want {
            return Err(format!("side is \"{side}\" but the screen is {name}"));
        }
        let mode = st(o, "mode", true)?;
        if mode != "commander" && mode != "pilot" {
            return Err(format!("mode is \"{mode}\" (commander or pilot)"));
        }
        commander = mode == "commander";
        if o.get("editable").and_then(Value::as_bool) != Some(commander) {
            return Err("editable must be true exactly when mode is commander".into());
        }
    }
    let secs = o.get("sections").and_then(Value::as_array).ok_or("sections is missing or not an array")?;
    if secs.is_empty() || secs.len() > 16 {
        return Err(format!("sections has {} entries (1 to 16)", secs.len()));
    }
    let mut keys = std::collections::HashSet::new();
    let mut sections = vec![];
    for sec in secs {
        let sec = sec.as_object().ok_or("sections holds a non-object")?;
        let rows = sec.get("rows").and_then(Value::as_array).ok_or("sections[].rows is missing or not an array")?;
        if rows.is_empty() || rows.len() > 64 {
            return Err(format!("a section has {} rows (1 to 64)", rows.len()));
        }
        let mut out = vec![];
        for r in rows {
            let r = r.as_object().ok_or("rows holds a non-object")?;
            let kind_s = st(r, "kind", true)?;
            let label = st(r, "label", true)?;
            let key = st(r, "key", false)?;
            if kind_s != "info" {
                if key.is_empty() || !key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '.') {
                    return Err(format!("row \"{label}\": key \"{key}\" is missing or has characters outside a-z 0-9 _ ."));
                }
                if !keys.insert(key.clone()) {
                    return Err(format!("duplicate key {key}"));
                }
            }
            let int = |k: &str| r.get(k).and_then(Value::as_i64).ok_or_else(|| format!("row {key}: {k} is missing or not an integer"));
            let kind = match kind_s.as_str() {
                "num" => {
                    let (value, min, max) = (int("value")?, int("min")?, int("max")?);
                    let step = r.get("step").and_then(Value::as_i64).unwrap_or(1);
                    if min > max || value < min || value > max || step < 1 {
                        return Err(format!("row {key}: value {value}, min {min}, max {max}, step {step} do not fit"));
                    }
                    Kind::Num { value, min, max, step, unit: st(r, "unit", false)? }
                }
                "choice" => {
                    let options: Vec<String> = r.get("options").and_then(Value::as_array).ok_or_else(|| format!("row {key}: options is missing"))?.iter().map(|x| x.as_str().map(String::from).ok_or_else(|| format!("row {key}: options holds a non-string"))).collect::<Result<_, _>>()?;
                    if options.len() < 2 || options.len() > 64 {
                        return Err(format!("row {key}: {} options (2 to 64)", options.len()));
                    }
                    let value = int("value")?;
                    if value < 0 || value as usize >= options.len() {
                        return Err(format!("row {key}: choice {value} is outside the {} options", options.len()));
                    }
                    Kind::Choice { value: value as usize, options }
                }
                "bool" => Kind::Bool { value: r.get("value").and_then(Value::as_bool).ok_or_else(|| format!("row {key}: value is missing or not a bool"))? },
                "info" => Kind::Info { text: st(r, "text", true)? },
                "text" => {
                    let max = r.get("max").and_then(Value::as_u64).unwrap_or(31).clamp(1, 400) as usize;
                    let value = st(r, "value", false)?;
                    if value.chars().count() > max {
                        return Err(format!("row {key}: value is longer than max {max}"));
                    }
                    Kind::Text { value, max, caret: None }
                }
                other => return Err(format!("row {key}: unknown kind {other}")),
            };
            out.push(FormRow { key, label, kind, readonly: r.get("readonly").and_then(Value::as_bool).unwrap_or(false), note: st(r, "note", false)? });
        }
        sections.push(Section { title: st(sec, "title", true)?, rows: out });
    }
    let (buttons, labels, default) = if name == "pageform" {
        let labels = if o.get("buttons").is_none_or(Value::is_null) { vec![] } else { parse_labels(o, 0)? };
        let default = st(o, "default", false)?;
        if !default.is_empty() && !labels.iter().any(|(k, _)| *k == default) {
            return Err(format!("default \"{default}\" is not one of the buttons"));
        }
        (vec![], labels, default)
    } else {
        (crate::tables::parse_buttons(name, o)?, vec![], String::new())
    };
    Ok(ScreenData::Directives(Directives { side, commander, date: st(o, "date", false)?, title: st(o, "title", false)?, intro: st(o, "intro", false)?, sections, live, name: if live { name.to_string() } else { String::new() }, buttons, labels, default }))
}

fn parse_labels(o: &Map<String, Value>, min: usize) -> Result<Vec<(String, String)>, String> {
    let bs = o.get("buttons").and_then(Value::as_array).ok_or("buttons is missing or not an array")?;
    if bs.len() < min || bs.len() > MSGBOX_KEYS.len() {
        return Err(format!("buttons has {} entries ({min} to {})", bs.len(), MSGBOX_KEYS.len()));
    }
    let mut labels: Vec<(String, String)> = vec![];
    for b in bs {
        let b = b.as_object().ok_or("buttons holds a non-object")?;
        let key = b.get("key").and_then(Value::as_str).ok_or("a button has no key")?;
        if !MSGBOX_KEYS.contains(&key) || labels.iter().any(|(k, _)| k == key) {
            return Err(format!("button key \"{key}\" is not b0 to b9 (each once)"));
        }
        let label = b.get("label").and_then(Value::as_str).ok_or_else(|| format!("button {key} has no label"))?;
        labels.push((key.to_string(), if label.trim().is_empty() { "OK".to_string() } else { label.to_string() }));
    }
    Ok(labels)
}

pub const MSGBOX_KEYS: [&str; 10] = ["b0", "b1", "b2", "b3", "b4", "b5", "b6", "b7", "b8", "b9"];

fn parse_msgbox(o: &Map<String, Value>) -> Result<ScreenData, String> {
    let st = |k: &str| -> Result<String, String> {
        match o.get(k) {
            Some(Value::String(x)) => Ok(x.clone()),
            None | Some(Value::Null) => Ok(String::new()),
            Some(_) => Err(format!("{k} is not a string")),
        }
    };
    let side = st("side")?;
    if side != "raf" && side != "lw" {
        return Err(format!("side is \"{side}\" (raf or lw)"));
    }
    let labels = parse_labels(o, 1)?;
    let default = st("default")?;
    if !default.is_empty() && !labels.iter().any(|(k, _)| *k == default) {
        return Err(format!("default \"{default}\" is not one of the buttons"));
    }
    let rows: Vec<FormRow> = wrap_lines(&st("text")?, 64)
        .into_iter()
        .map(|l| FormRow { key: String::new(), label: l, kind: Kind::Info { text: String::new() }, readonly: true, note: String::new() })
        .collect();
    Ok(ScreenData::Directives(Directives { side, commander: false, date: st("date")?, title: st("title")?, intro: String::new(), sections: vec![Section { title: String::new(), rows }], live: false, name: "msgbox".into(), buttons: vec![], labels, default }))
}

fn parse_thumbnail(o: &Map<String, Value>) -> Result<ScreenData, String> {
    let st = |k: &str| -> Result<String, String> {
        match o.get(k) {
            Some(Value::String(x)) => Ok(x.clone()),
            None | Some(Value::Null) => Ok(String::new()),
            Some(_) => Err(format!("{k} is not a string")),
        }
    };
    let side = st("side")?;
    if side != "raf" && side != "lw" {
        return Err(format!("side is \"{side}\" (raf or lw)"));
    }
    let m = o.get("map").and_then(Value::as_object).ok_or("map is missing or not an object")?;
    let int = |m: &Map<String, Value>, what: &str, k: &str| m.get(k).and_then(Value::as_i64).ok_or_else(|| format!("{what}.{k} is missing or not an integer"));
    let (w, h) = (int(m, "map", "w")?, int(m, "map", "h")?);
    if !(16..=1024).contains(&w) || !(16..=1024).contains(&h) {
        return Err(format!("map is {w} x {h} (each 16 to 1024)"));
    }
    let b64 = m.get("rgb").and_then(Value::as_str).ok_or("map.rgb is missing or not a string")?;
    let rgb = decode_cached(b64)?;
    if rgb.0.len() != (w * h * 3) as usize {
        return Err(format!("map.rgb holds {} bytes, not {w} x {h} x 3 = {}", rgb.0.len(), w * h * 3));
    }
    let view = match o.get("view") {
        None | Some(Value::Null) => None,
        Some(Value::Object(v)) => {
            let (x, y, vw, vh) = (int(v, "view", "x")?, int(v, "view", "y")?, int(v, "view", "w")?, int(v, "view", "h")?);
            if vw < 0 || vh < 0 {
                return Err(format!("view is {vw} x {vh} (no negative size)"));
            }
            Some([x, y, vw, vh])
        }
        Some(_) => return Err("view is not an object".into()),
    };
    Ok(ScreenData::Thumbnail(Thumbnail { side, title: st("title")?, date: st("date")?, intro: st("intro")?, w, h, rgb, view }))
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            s.push(if i <= c.len() { B64[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

pub fn b64_decode(s: &str) -> Result<Vec<u8>, String> {
    let b = s.as_bytes();
    if b.len() % 4 != 0 {
        return Err(format!("map.rgb is not base64: {} characters (a multiple of 4)", b.len()));
    }
    let mut val = [255u8; 256];
    for (i, c) in B64.iter().enumerate() {
        val[*c as usize] = i as u8;
    }
    let mut out = Vec::with_capacity(b.len() / 4 * 3);
    for (q, c) in b.chunks(4).enumerate() {
        let last = q + 1 == b.len() / 4;
        let pad = c.iter().rev().take_while(|x| **x == b'=').count();
        if pad > 2 || (pad > 0 && !last) {
            return Err("map.rgb is not base64: '=' inside".into());
        }
        let mut n = 0u32;
        for (i, x) in c.iter().enumerate() {
            let v = if i >= 4 - pad { 0 } else { val[*x as usize] };
            if v == 255 {
                return Err(format!("map.rgb is not base64: character {:?}", *x as char));
            }
            n = n << 6 | v as u32;
        }
        out.extend_from_slice(&[(n >> 16) as u8, (n >> 8) as u8, n as u8][..3 - pad]);
    }
    Ok(out)
}

fn decode_cached(s: &str) -> Result<Pixels, String> {
    use std::sync::{Arc, Mutex};
    static LAST: Mutex<Option<(String, Arc<Vec<u8>>)>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((k, p)) = last.as_ref() {
        if k == s {
            return Ok(Pixels(p.clone()));
        }
    }
    let p = Arc::new(b64_decode(s)?);
    *last = Some((s.to_string(), p.clone()));
    Ok(Pixels(p))
}

pub fn wrap_lines(text: &str, width: usize) -> Vec<String> {
    let mut out = vec![];
    for para in text.split('\n') {
        let mut line = String::new();
        for w in para.split_whitespace() {
            if !line.is_empty() && line.chars().count() + 1 + w.chars().count() > width {
                out.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(w);
        }
        if !line.is_empty() {
            out.push(line);
        }
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

pub fn sample(name: &str) -> Option<Value> {
    Some(match name {
        "enddayreview" => json!({
            "date": "2 September 1940", "side": "raf", "final": false, "selected": 0,
            "messages": [
                {"date": "2 September 1940", "title": "Heavy raids on the Kent airfields",
                 "body": "Three large formations crossed the coast between Dover and Dungeness during the afternoon. Biggin Hill and Kenley were bombed; the operations room at Biggin Hill was damaged but kept working.\n\nFighter Command flew 1,040 sorties. Eleven of our fighters were lost and six pilots are safe. The enemy lost about twenty-five aircraft.\n\nAir Vice-Marshal Park asks that every squadron of 11 Group be ready at dawn."},
                {"date": "1 September 1940", "title": "Squadrons rest and refit", "body": "Two squadrons of 11 Group were withdrawn to quieter airfields. Replacement pilots have arrived at Hornchurch and Northolt."},
                {"date": "31 August 1940", "title": "Report on aircraft strength", "body": "Serviceable fighters: 626. Spitfires 285, Hurricanes 341. Pilots fit for operations: 840."}
            ]}),
        "orders" => json!({
            "date": "10 July 1940", "time": "05:30", "side": "raf", "phase": "Convoys", "pilot": "Ann",
            "raids": [
                {"id": "F012", "size": 12, "target": "Convoy CW 6, off Dover", "time": "07:45", "status": "Forming"},
                {"id": "F013", "size": 9, "target": "Dover patrol", "time": "08:30", "status": "Ready"},
                {"id": "F014", "size": 12, "target": "Manston", "time": "11:05", "status": "Planned"}
            ], "note": ""}),
        "debrief" => json!({
            "date": "", "side": "raf", "unit": "56 Squadron",
            "enemy": {"count": "24", "type": "Ju 88", "formation": "Three vics of eight, stepped up"},
            "attack": {"time": "15:20", "place": "Over Dover", "height": "12000 ft"},
            "lost": {"aircraft": "1 aircraft", "pilots": "No pilots"},
            "diary": "", "replay": true, "view": false, "note": ""}),
        "rafdirectives" => raf_sample(true),
        "rafdirectives_pilot" => raf_sample(false),
        "lwdirectives" => lw_sample(true),
        "lwdirectives_pilot" => lw_sample(false),
        "campdebrief" => json!({
            "date": "15 August 1940", "side": "raf", "unit": "56 Squadron",
            "enemy": {"count": "24", "type": "16 Ju 88 and 8 Bf 110", "formation": "1/2 Ju 88"},
            "attack": {"time": "15:20", "place": "Over Dover", "height": "12000 ft"},
            "lost": {"aircraft": "None", "pilots": "None"},
            "logbook": {"hour": "15:20", "aircraft": "Defiant", "duty": "Intercept", "remarks": "Canopy disintegrated.", "claims": "1"},
            "diary": ""}),
        "planresults" => json!({
            "side": "raf", "date": "13 August 1940", "title": "RAF patrols planned",
            "intro": "This is what the planner made from your directives. OK starts these patrols; Back returns to the directives.",
            "columns": ["Size", "Target"],
            "rows": [["Squadron or less", "Kenley"], ["Paired squadrons", "Biggin Hill"], ["Squadron or less", "Convoy CW 9, off Dover"], ["Squadron or less", "Radar hole, Ventnor"]],
            "note": ""}),
        "planresults_lw" => json!({
            "side": "lw", "date": "13 August 1940", "title": "Luftwaffe raids planned",
            "intro": "This is what the planner made from your directives. OK launches these raids; Back returns to the directives.",
            "columns": ["Size", "Type", "Escort", "Target"],
            "rows": [["60", "Level bombing", "108", "Manston; Eastchurch"], ["30", "Dive bombing", "72", "Dover radar"], ["40", "Level bombing", "108", "Portland docks"], ["0", "Sweep", "36", "Over Kent"]],
            "note": ""}),
        "briefing" => json!({
            "side": "raf", "date": "13 August 1940",
            "mission": {"title": "Your mission", "text": "Target: Raid 042 over Dover\nTime over target: 11:05\nScramble when told; climb to 15000 ft and attack the bombers before they reach the coast."},
            "units": [
                {"unit": "56 Squadron", "aircraft": "Hurricane 1A", "duty": "Intercept bombers", "callsign": "Red", "slots": ["Flt Lt Smith", "Plt Off Jones", "Sgt Brown"]},
                {"unit": "74 Squadron", "aircraft": "Spitfire IA", "duty": "Escort", "callsign": "Blue", "slots": ["Sqn Ldr Malan", "Plt Off Stevens", "Sgt Hill"]},
                {"unit": "111 Squadron", "aircraft": "Hurricane 1B", "duty": "Intercept fighters", "callsign": "Green", "slots": ["Sqn Ldr Thompson", "Fg Off Wood", "Sgt Reid"]}],
            "selected": 0, "seat": 0}),
        "msgbox" => json!({"side": "raf", "title": "Quit game", "text": "Are you sure?", "buttons": [{"key": "b0", "label": "Save"}, {"key": "b1", "label": "Yes"}, {"key": "b2", "label": "Cancel"}]}),
        "intercept" => json!({"raid": "042", "n": 1, "of": 2, "text": "Raid 042: a large raid is crossing the coast near Dover. Intercept it?", "countdown": 60, "dontshow": false}),
        "thumbnail" => {
            let (w, h) = (256usize, 192usize);
            let mut rgb = Vec::with_capacity(w * h * 3);
            for y in 0..h {
                for x in 0..w {
                    rgb.extend_from_slice(&[(x * 255 / (w - 1)) as u8 / 2 + 40, (y * 255 / (h - 1)) as u8 / 2 + 60, 120]);
                }
            }
            json!({"side": "lw", "title": "Map overview", "date": "24 August 1940",
                "intro": "The red box is the map window. Click the picture, or use the arrows, to move the map there.",
                "map": {"w": w, "h": h, "rgb": b64_encode(&rgb)}, "view": {"x": 96, "y": 60, "w": 64, "h": 48}})
        }
        "waypoint" => json!({"side": "lw", "title": "Waypoint 2 of 4: Crossing", "date": "24 August 1940", "editable": true,
            "intro": "The waypoint's height and time over the target. The buttons are the waypoint window's own.",
            "buttons": [{"key": "prev"}, {"key": "next"}, {"key": "insert"}, {"key": "delete"}, {"key": "centre"}, {"key": "route"}],
            "sections": [{"title": "Waypoint", "rows": [
                {"label": "Place", "kind": "info", "text": "Dover"},
                {"label": "Applies to", "kind": "info", "text": "KG 2/I"},
                {"key": "alt", "label": "Altitude", "kind": "choice", "value": 5, "options": ["5000 ft", "7500 ft", "10000 ft", "12500 ft", "14000 ft", "15000 ft", "17500 ft", "20000 ft"]},
                {"key": "eta", "label": "Time over target", "kind": "choice", "value": 2, "options": ["09:45", "09:50", "09:55", "10:00", "10:05"]},
                {"label": "Relative to the time over target", "kind": "info", "text": "-00:20"}]}]}),
        "pageform" => json!({"side": "raf", "title": "Preferences", "date": "", "editable": true,
            "intro": "Left and Right change a row; it counts at once. The buttons are the page's own.",
            "buttons": [{"key": "b0", "label": "3D"}, {"key": "b1", "label": "Sound"}, {"key": "b7", "label": "Continue"}], "default": "b7",
            "sections": [{"title": "Game", "rows": [
                {"key": "difficulty", "label": "Difficulty", "kind": "choice", "value": 1, "options": ["Easy", "Normal", "Hard"]},
                {"key": "units", "label": "Units", "kind": "choice", "value": 0, "options": ["Imperial", "Metric"]},
                {"key": "autopilot", "label": "Autopilot", "kind": "choice", "value": 2, "options": ["Off", "Cruise only", "Always"]},
                {"key": "subtitles", "label": "Radio subtitles", "kind": "bool", "value": true}]}]}),
        _ => return crate::tables::sample(name),
    })
}

fn num(key: &str, label: &str, value: i64, min: i64, max: i64, unit: &str) -> Value {
    json!({"key": key, "label": label, "kind": "num", "value": value, "min": min, "max": max, "unit": unit})
}

fn choice(key: &str, label: &str, value: i64, options: &[&str]) -> Value {
    json!({"key": key, "label": label, "kind": "choice", "value": value, "options": options})
}

fn flag(key: &str, label: &str, value: bool) -> Value {
    json!({"key": key, "label": label, "kind": "bool", "value": value})
}

fn info(label: &str, text: &str) -> Value {
    json!({"label": label, "kind": "info", "text": text})
}

fn raf_sample(commander: bool) -> Value {
    json!({
        "side": "raf", "mode": if commander { "commander" } else { "pilot" }, "editable": commander,
        "date": "13 August 1940", "title": if commander { "RAF directives" } else { "RAF directives: today's plan" },
        "intro": if commander { "Set the day's patrols. Left and right change a value; the numbers are patrols." } else { "The computer plans the RAF's day. This is what it has set; you cannot change it in Pilot mode." },
        "sections": [
            {"title": "Resting squadrons", "rows": [
                choice("rest_cat", "Rest a squadron whose category is below", 1, &["C", "B", "A"]),
                num("rest_avail", "Rest a squadron with fewer aircraft than", 6, 0, 19, "aircraft")]},
            {"title": "11 Group patrols", "rows": [
                info("Squadrons free to intercept", "9"),
                num("gr11_radar", "Patrols over radar holes", 1, 0, 4, ""),
                num("gr11_convoy", "Patrols over convoys", 2, 0, 5, ""),
                num("gr11_coast", "Patrols along the coast", 1, 0, 4, "")]},
            {"title": "10 and 12 Group patrols", "rows": [
                info("Squadrons free to intercept", "6"),
                num("gr1012_af", "Patrols over 11 Group airfields", 2, 0, 5, ""),
                num("gr1012_acfact", "Patrols over aircraft factories", 0, 0, 3, ""),
                num("gr1012_supply", "Patrols over supply factories", 0, 0, 3, "")]},
            {"title": "Patrol size and support", "rows": [
                choice("unit_size", "Patrol size", 0, &["Squadron or less", "Paired squadrons", "Big wing"]),
                choice("convoy_support", "Convoy support", 1, &["None", "30%", "60%", "Matched"]),
                choice("frontline", "Front-line airfields", 1, &["Coastal", "South London", "North London"])]},
            {"title": "Responses", "rows": [
                flag("sr_sweep", "Respond to fighter sweeps", true),
                flag("sr_single", "Respond to single raiders", false),
                flag("sr_unesc", "Respond to unescorted bombers", true),
                flag("sr_esc", "Respond to escorted bombers", true),
                flag("sr_big", "Respond to big raids", true),
                flag("intercept_before", "Intercept before the target", true),
                json!({"key": "auto_scramble", "label": "Scramble automatically", "kind": "bool", "value": false, "note": "On: no intercept offers are shown; the squadrons scramble by themselves."})]}
        ]})
}

const LW_LINES: [(&str, &str); 7] = [("airfields", "Airfields"), ("docks", "Docks"), ("radars", "Radar stations"), ("convoys", "Convoys"), ("london", "London"), ("factories", "Factories"), ("sweeps", "Sweeps and decoys")];
const LW_TYPES: [(&str, &str, i64); 6] = [("ju87", "Ju 87", 18), ("ju88", "Ju 88", 24), ("he111", "He 111", 30), ("do17", "Do 17", 20), ("bf109", "Bf 109", 36), ("bf110", "Bf 110", 14)];

fn lw_sample(commander: bool) -> Value {
    let mut sections = vec![json!({"title": "The day", "rows": [
        num("quota_morning", "Morning quota", 4, 0, 10, "/ 10"),
        num("quota_midday", "Midday quota", 3, 0, 10, "/ 10"),
        choice("arrival", "Arrival separation", 0, &["15 minutes apart", "2 minutes apart"]),
        choice("ju87_period", "Ju 87 usage", 4, &["No aircraft", "Morning", "Noon", "Afternoon", "Maintain percentage"]),
        choice("escort_ratio", "Escort proportion", 1, &["1:2", "1:1", "2:1", "3:1"]),
        flag("recon_am", "Reconnaissance in the morning only", false),
        flag("recon_escort", "Escort the reconnaissance", true)]})];
    for (li, (k, name)) in LW_LINES.iter().enumerate() {
        let mut rows = vec![];
        for (ti, (t, tn, avail)) in LW_TYPES.iter().enumerate() {
            let v = if (li + ti) % 3 == 0 { (avail / 4).min(avail - 1) } else { 0 };
            rows.push(num(&format!("{k}.{t}"), &format!("{tn} aircraft"), v, 0, *avail, "aircraft"));
        }
        rows.push(json!({"key": format!("{k}.size"), "label": "Raid size", "kind": "choice", "value": 3, "options": ["1 Staffel", "2 Staffeln", "1 Gruppe", "2 Gruppen", "3 Gruppen"], "note": "How many aircraft go in one raid on this line."}));
        rows.push(num(&format!("{k}.tied"), "Escort tied to the bombers", 3, 0, 10, "/ 10"));
        rows.push(num(&format!("{k}.free"), "Escort flying free", 4, 0, 7, "/ 10"));
        rows.push(num(&format!("{k}.second"), "Secondary targets allowed", 2, 0, 5, ""));
        rows.push(flag(&format!("{k}.strafe"), "Fighters strafe", li % 2 == 0));
        sections.push(json!({"title": format!("Target line: {name}"), "rows": rows}));
    }
    json!({
        "side": "lw", "mode": if commander { "commander" } else { "pilot" }, "editable": commander,
        "date": "13 August 1940", "title": if commander { "Luftwaffe directives" } else { "Luftwaffe directives: today's plan" },
        "intro": if commander { "Plan the day's raids. Up and down choose a row, left and right change it." } else { "The computer plans the Luftwaffe's day. This is what it has set; you cannot change it in Pilot mode." },
        "sections": sections})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_encoder_ends_in_one_newline_and_parses_back() {
        for l in [enc_bob_hello(7, 1, Some(2)), enc_screens_hello(1), enc_screen(3, "orders", 60, &sample("orders").unwrap()), enc_result(3, "continue"), enc_cancel(4), enc_close(5, "timeout"), enc_closed(5), enc_bye(), enc_error(Some(9), "bad_data", "x \"quoted\"\nline")] {
            assert!(l.ends_with('\n') && !l[..l.len() - 1].contains('\n'), "{l:?}");
            assert!(parse_from_bob(&l).is_ok() || parse_from_screens(&l).is_ok(), "{l}");
        }
    }

    #[test]
    fn bob_lines_parse_to_their_kinds() {
        assert_eq!(parse_from_bob(&enc_bob_hello(7, 1, Some(2))).unwrap(), ToScreens::Hello { version: 1, pid: 7, seat: 1, screen: Some(2) });
        assert_eq!(parse_from_bob(&enc_bob_hello(7, 0, None)).unwrap(), ToScreens::Hello { version: 1, pid: 7, seat: 0, screen: None });
        assert!(matches!(parse_from_bob(&enc_screen(3, "debrief", 0, &json!({}))).unwrap(), ToScreens::Screen { id: 3, timeout: 0, .. }));
        assert_eq!(parse_from_bob(&enc_close(5, "timeout")).unwrap(), ToScreens::Close { id: 5, reason: "timeout".into() });
        assert_eq!(parse_from_bob(&enc_bye()).unwrap(), ToScreens::Bye);
        assert_eq!(parse_from_bob("{\"id\":4,\"event\":{}}").unwrap(), ToScreens::Reserved { id: Some(4) });
        assert_eq!(parse_from_bob(&enc_error(Some(2), "internal", "m")).unwrap(), ToScreens::Error { id: Some(2), code: "internal".into(), message: "m".into() });
    }

    #[test]
    fn screens_lines_parse_to_their_kinds() {
        assert_eq!(parse_from_screens(&enc_screens_hello(1)).unwrap(), ToBob::Hello { version: 1, screens: SCREENS.iter().map(|s| s.to_string()).collect() });
        assert_eq!(parse_from_screens(&enc_result(17, "continue")).unwrap(), ToBob::Result { id: 17, action: "continue".into(), extra: Default::default() });
        assert_eq!(parse_from_screens(&enc_cancel(17)).unwrap(), ToBob::Cancel { id: 17 });
        assert_eq!(parse_from_screens(&enc_closed(17)).unwrap(), ToBob::Closed { id: 17 });
    }

    #[test]
    fn bad_lines_get_a_code() {
        assert_eq!(parse_from_bob("nope").unwrap_err().code, "protocol");
        assert_eq!(parse_from_bob("[1]").unwrap_err().code, "protocol");
        assert_eq!(parse_from_bob("{\"x\":1}").unwrap_err().code, "protocol");
        assert_eq!(parse_from_bob("{\"screen\":\"orders\"}").unwrap_err().code, "protocol", "no id");
        assert_eq!(parse_from_bob("{\"id\":0,\"screen\":\"orders\"}").unwrap_err().code, "protocol", "id must be positive");
        assert_eq!(parse_from_bob(&format!("{{\"id\":1,\"screen\":\"orders\",\"x\":\"{}\"}}", "a".repeat(MAX_LINE))).unwrap_err().code, "too_long");
        assert_eq!(parse_from_bob("{\"hello\":{\"from\":\"x\",\"version\":1}}").unwrap_err().code, "protocol");
    }

    #[test]
    fn the_samples_are_valid_and_bad_data_says_what_is_wrong() {
        for n in SCREENS {
            let d = ScreenData::parse(n, &sample(n).unwrap()).unwrap();
            assert_eq!(d.name(), n);
        }
        let mut d = sample("enddayreview").unwrap();
        d["messages"] = json!([]);
        assert_eq!(ScreenData::parse("enddayreview", &d).unwrap_err(), "messages is empty");
        let mut d = sample("enddayreview").unwrap();
        d["selected"] = json!(9);
        assert!(ScreenData::parse("enddayreview", &d).unwrap_err().contains("selected"));
        let mut d = sample("orders").unwrap();
        d["side"] = json!("navy");
        assert!(ScreenData::parse("orders", &d).unwrap_err().contains("side"));
        let mut d = sample("debrief").unwrap();
        d["enemy"] = json!(3);
        assert!(ScreenData::parse("debrief", &d).unwrap_err().contains("enemy"));
        assert!(ScreenData::parse("orders", &json!([1])).is_err());
        assert!(ScreenData::parse("map", &json!({})).unwrap_err().contains("unknown screen"));
        let o = ScreenData::parse("orders", &json!({"date": "d", "side": "lw", "raids": []})).unwrap();
        assert!(matches!(o, ScreenData::Orders(ref o) if o.raids.is_empty() && o.phase.is_empty()), "optional fields default to empty");
    }

    #[test]
    fn the_new_samples_are_valid_in_commander_and_pilot_form() {
        for (n, key, commander) in [("rafdirectives", "rafdirectives", true), ("rafdirectives", "rafdirectives_pilot", false), ("lwdirectives", "lwdirectives", true), ("lwdirectives", "lwdirectives_pilot", false)] {
            let d = ScreenData::parse(n, &sample(key).unwrap()).unwrap();
            let ScreenData::Directives(d) = d else { panic!() };
            assert_eq!(d.commander, commander, "{key}");
            assert_eq!(d.side, if n == "rafdirectives" { "raf" } else { "lw" });
        }
        let ScreenData::Directives(lw) = ScreenData::parse("lwdirectives", &sample("lwdirectives").unwrap()).unwrap() else { panic!() };
        assert_eq!(lw.sections.len(), 8, "the day and seven target lines");
        assert_eq!(lw.sections[1].rows.len(), 11, "six aircraft types, the raid size, tied, free, secondary targets and strafe");
        assert!(lw.settings().contains_key("airfields.ju87") && lw.settings().contains_key("sweeps.strafe") && lw.settings().contains_key("quota_morning"));
        let ScreenData::Directives(raf) = ScreenData::parse("rafdirectives", &sample("rafdirectives").unwrap()).unwrap() else { panic!() };
        assert_eq!(raf.settings().len(), 18, "info rows are not settings: {:?}", raf.settings().keys());
        assert_eq!(ScreenData::Directives(raf.clone()).name(), "rafdirectives");
        assert_eq!(ScreenData::Directives(raf).ok_action(), "accept");
        let ScreenData::Directives(p) = ScreenData::parse("rafdirectives", &sample("rafdirectives_pilot").unwrap()).unwrap() else { panic!() };
        assert_eq!(ScreenData::Directives(p).ok_action(), "ok", "a read-only form is closed with ok");
        let i = ScreenData::parse("intercept", &sample("intercept").unwrap()).unwrap();
        assert_eq!((i.name(), i.ok_action()), ("intercept", "ok"));
    }

    #[test]
    fn bad_directives_say_which_row_is_wrong() {
        let bad = |f: &dyn Fn(&mut Value)| {
            let mut d = sample("rafdirectives").unwrap();
            f(&mut d);
            ScreenData::parse("rafdirectives", &d).unwrap_err()
        };
        assert!(bad(&|d| d["sections"][0]["rows"][1]["key"] = json!("rest_cat")).contains("duplicate key rest_cat"));
        assert!(bad(&|d| d["sections"][0]["rows"][1]["value"] = json!(99)).contains("rest_avail"));
        assert!(bad(&|d| d["sections"][0]["rows"][0]["value"] = json!(3)).contains("outside the 3 options"));
        assert!(bad(&|d| d["editable"] = json!(false)).contains("editable"));
        assert!(bad(&|d| d["mode"] = json!("admiral")).contains("mode"));
        assert!(bad(&|d| d["side"] = json!("lw")).contains("side"));
        assert!(bad(&|d| d["sections"][0]["rows"][1]["key"] = json!("Rest Avail")).contains("characters"));
        assert!(bad(&|d| d["sections"][0]["rows"][1]["kind"] = json!("slider")).contains("unknown kind"));
        assert!(bad(&|d| d["sections"] = json!([])).contains("sections"));
        assert!(bad(&|d| d["sections"][0]["rows"][1]["min"] = json!(30)).contains("rest_avail"));
        let mut i = sample("intercept").unwrap();
        i["n"] = json!(3);
        assert!(ScreenData::parse("intercept", &i).unwrap_err().contains("n 3"));
        let mut i = sample("intercept").unwrap();
        i["countdown"] = json!(9000);
        assert!(ScreenData::parse("intercept", &i).unwrap_err().contains("countdown"));
        assert!(ScreenData::parse("intercept", &json!({"n": 1, "of": 1, "countdown": 5})).unwrap_err().contains("text"));
    }

    #[test]
    fn a_result_carries_its_extra_fields_both_ways() {
        let mut extra = Map::new();
        extra.insert("settings".into(), json!({"a": 1, "b": true}));
        let l = enc_result_with(4, "accept", &extra);
        assert_eq!(parse_from_screens(&l).unwrap(), ToBob::Result { id: 4, action: "accept".into(), extra });
        assert!(l.contains("\"settings\":{\"a\":1,\"b\":true}"), "{l}");
    }

    #[test]
    fn ok_action_is_continue_except_for_the_debrief() {
        assert_eq!(ScreenData::parse("orders", &sample("orders").unwrap()).unwrap().ok_action(), "continue");
        assert_eq!(ScreenData::parse("debrief", &sample("debrief").unwrap()).unwrap().ok_action(), "ok");
        assert_eq!(ScreenData::parse("campdebrief", &sample("campdebrief").unwrap()).unwrap().ok_action(), "map");
        assert_eq!(ScreenData::parse("planresults", &sample("planresults").unwrap()).unwrap().ok_action(), "ok");
        assert_eq!(ScreenData::parse("briefing", &sample("briefing").unwrap()).unwrap().ok_action(), "fly");
    }

    #[test]
    fn planresults_rows_must_match_the_columns() {
        let mut d = sample("planresults").unwrap();
        d["rows"][1] = json!(["only one"]);
        assert!(ScreenData::parse("planresults", &d).unwrap_err().contains("rows[1]"));
        let mut d = sample("planresults").unwrap();
        d["columns"] = json!(["one"]);
        assert!(ScreenData::parse("planresults", &d).unwrap_err().contains("columns"));
        let mut d = sample("planresults").unwrap();
        d["rows"] = json!([]);
        assert!(matches!(ScreenData::parse("planresults", &d).unwrap(), ScreenData::PlanResults(p) if p.rows.is_empty()), "no rows is a plan of nothing");
        assert!(ScreenData::parse("planresults", &sample("planresults_lw").unwrap()).is_ok());
    }

    #[test]
    fn planmap_screens_parse_and_bad_data_says_what_is_wrong() {
        let ScreenData::Directives(w) = ScreenData::parse("waypoint", &sample("waypoint").unwrap()).unwrap() else { panic!() };
        assert!(w.live && w.commander);
        assert_eq!(w.buttons, ["prev", "next", "insert", "delete", "centre", "route"]);
        let mut d = sample("waypoint").unwrap();
        d["buttons"] = json!([{"key": "b0"}]);
        assert!(ScreenData::parse("waypoint", &d).unwrap_err().contains("button \"b0\""));
        let mut d = sample("waypoint").unwrap();
        d["editable"] = json!("yes");
        assert!(ScreenData::parse("waypoint", &d).unwrap_err().contains("editable"));
        let ScreenData::Directives(p) = ScreenData::parse("pageform", &sample("pageform").unwrap()).unwrap() else { panic!() };
        assert_eq!(p.labels, vec![("b0".to_string(), "3D".to_string()), ("b1".into(), "Sound".into()), ("b7".into(), "Continue".into())]);
        assert_eq!((p.default.as_str(), p.buttons.len(), p.live), ("b7", 0, true));
        let bad = |f: &dyn Fn(&mut Value)| {
            let mut d = sample("pageform").unwrap();
            f(&mut d);
            ScreenData::parse("pageform", &d).unwrap_err()
        };
        assert!(bad(&|d| d["buttons"][1]["key"] = json!("b0")).contains("each once"));
        assert!(bad(&|d| d["buttons"][1]["key"] = json!("b10")).contains("b0 to b9"));
        assert!(bad(&|d| d["default"] = json!("b3")).contains("default"));
        assert!(bad(&|d| d["buttons"] = json!((0..11).map(|i| json!({"key": format!("b{i}"), "label": "x"})).collect::<Vec<_>>())).contains("buttons has 11"));
        assert!(bad(&|d| d["sections"][0]["rows"][0]["value"] = json!(7)).contains("difficulty"));
        let mut d = sample("pageform").unwrap();
        d.as_object_mut().unwrap().remove("buttons");
        d.as_object_mut().unwrap().remove("default");
        assert!(ScreenData::parse("pageform", &d).is_ok(), "a page with no items");
        let ScreenData::Table(u) = ScreenData::parse("unitpick", &sample("unitpick").unwrap()).unwrap() else { panic!() };
        assert!(u.open && u.tabs.len() == 1);
        let ScreenData::Table(t) = ScreenData::parse("targetpick", &sample("targetpick").unwrap()).unwrap() else { panic!() };
        assert_eq!(t.tabs.len(), 2);
        let mut d = sample("unitpick").unwrap();
        d["tabs"] = json!([d["tabs"][0].clone(), d["tabs"][0].clone()]);
        assert!(ScreenData::parse("unitpick", &d).unwrap_err().contains("tabs has 2"));
    }

    #[test]
    fn the_thumbnail_reads_its_picture_once_and_checks_it() {
        let ScreenData::Thumbnail(t) = ScreenData::parse("thumbnail", &sample("thumbnail").unwrap()).unwrap() else { panic!() };
        assert_eq!((t.w, t.h, t.rgb.0.len(), t.view), (256, 192, 256 * 192 * 3, Some([96, 60, 64, 48])));
        assert_eq!(t.centre(), (128, 84));
        let ScreenData::Thumbnail(t2) = ScreenData::parse("thumbnail", &sample("thumbnail").unwrap()).unwrap() else { panic!() };
        assert!(std::sync::Arc::ptr_eq(&t.rgb.0, &t2.rgb.0));
        for (b, s) in [(&b""[..], ""), (b"f", "Zg=="), (b"fo", "Zm8="), (b"foo", "Zm9v"), (b"foob", "Zm9vYg==")] {
            assert_eq!(b64_encode(b), s);
            assert_eq!(b64_decode(s).unwrap(), b);
        }
        assert!(b64_decode("Zm9").is_err() && b64_decode("Zm=v").is_err() && b64_decode("Zm9*").is_err());
        let bad = |f: &dyn Fn(&mut Value)| {
            let mut d = sample("thumbnail").unwrap();
            f(&mut d);
            ScreenData::parse("thumbnail", &d).unwrap_err()
        };
        assert!(bad(&|d| d["map"]["w"] = json!(8)).contains("16 to 1024"));
        assert!(bad(&|d| d["map"]["h"] = json!(2000)).contains("16 to 1024"));
        assert!(bad(&|d| d["map"]["w"] = json!(255)).contains("bytes"));
        assert!(bad(&|d| d["map"]["rgb"] = json!("Zm9v!!!!")).contains("base64"));
        assert!(bad(&|d| d["map"] = json!(3)).contains("map is missing"));
        assert!(bad(&|d| d["view"]["w"] = json!(-1)).contains("view"));
        assert!(bad(&|d| d["view"]["x"] = json!("a")).contains("view.x"));
        assert!(bad(&|d| d["side"] = json!("navy")).contains("side"));
        let mut d = sample("thumbnail").unwrap();
        d.as_object_mut().unwrap().remove("view");
        let ScreenData::Thumbnail(n) = ScreenData::parse("thumbnail", &d).unwrap() else { panic!() };
        assert_eq!((n.view, n.centre()), (None, (128, 96)));
    }

    #[test]
    fn briefing_checks_its_selection_and_seat() {
        let mut d = sample("briefing").unwrap();
        d["selected"] = json!(3);
        assert!(ScreenData::parse("briefing", &d).unwrap_err().contains("selected 3"));
        let mut d = sample("briefing").unwrap();
        d["seat"] = json!(3);
        assert!(ScreenData::parse("briefing", &d).unwrap_err().contains("seat 3"));
        let mut d = sample("briefing").unwrap();
        d["units"] = json!([]);
        assert!(ScreenData::parse("briefing", &d).unwrap_err().contains("units"));
        let mut d = sample("briefing").unwrap();
        d.as_object_mut().unwrap().remove("mission");
        assert!(ScreenData::parse("briefing", &d).is_ok(), "the mission is optional");
    }
}
