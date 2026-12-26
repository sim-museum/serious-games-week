// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::{json, Map, Value};

#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub key: String,
    pub label: String,
    pub num: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Filter {
    pub key: String,
    pub label: String,
    pub options: Vec<String>,
    pub value: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TRow {
    pub id: i64,
    pub cells: Vec<String>,
    pub detail: Vec<String>,
    pub acts: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tab {
    pub name: String,
    pub columns: Vec<Column>,
    pub rows: Vec<TRow>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub name: String,
    pub side: String,
    pub title: String,
    pub date: String,
    pub intro: String,
    pub open: bool,
    pub filters: Vec<Filter>,
    pub tabs: Vec<Tab>,
    pub tab: usize,
    pub actions: Vec<(String, String)>,
    pub confirm: Vec<(String, String)>,
    pub buttons: Vec<String>,
    pub commands: Vec<Command>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub key: String,
    pub mn: char,
    pub row: i64,
}

pub const MENU_TAKEN: &str = "OPLFTC";

pub const ACTIONS: [&str; 27] = ["authorize", "frag", "intell", "route", "task", "revector", "delete", "rtb", "gruppe", "squadron", "respond", "patrol", "missionfolder", "load", "save", "overwrite", "tote", "afdossier", "pick", "take", "leave", "wpinsert", "wpdelete", "applyalt", "newdogleg", "wpcentre", "picktarget"];

pub const BUTTONS: [&str; 34] = ["pause", "play", "fastforward", "timecontrol", "sqdiary", "airfield", "gamewin", "centre", "zoom", "photo", "reconn", "fighters", "raid", "patrolhere", "bombers", "flyit", "favourite", "details", "units", "rename", "savename", "flyflight", "msnfolder", "hostlist", "flynow", "chat", "mine", "unassign", "leavegame", "prev", "next", "insert", "delete", "route"];

pub fn buttons_for(name: &str) -> &'static [&'static str] {
    match name {
        "strip" => &BUTTONS[..4],
        "squadrondetails" => &BUTTONS[4..6],
        "logbook" => &["gamewin", "rename"],
        "loadsave" => &["gamewin", "savename"],
        "dossier" => &BUTTONS[7..15],
        "takeover" => &["pause", "play", "flyit"],
        "timecontrol" => &[],
        "message" => &["details"],
        "task" => &BUTTONS[18..19],
        "flight" => &BUTTONS[21..24],
        "seats" => &BUTTONS[24..29],
        "waypoint" => &["prev", "next", "insert", "delete", "centre", "route"],
        _ => &[],
    }
}

pub fn parse_buttons(name: &str, o: &Map<String, Value>) -> Result<Vec<String>, String> {
    let mut v = vec![];
    for b in o.get("buttons").and_then(Value::as_array).map_or(&[][..], |a| &a[..]) {
        let k = b.as_object().and_then(|b| b.get("key")).and_then(Value::as_str).ok_or("buttons holds an entry with no key")?;
        if !buttons_for(name).contains(&k) {
            return Err(format!("button \"{k}\" is not one of {:?}", buttons_for(name)));
        }
        if !v.iter().any(|x| x == k) {
            v.push(k.to_string());
        }
    }
    Ok(v)
}

pub fn actions_for(name: &str) -> &'static [&'static str] {
    match name {
        "targetlist" => &ACTIONS[..1],
        "missionfolder" => &ACTIONS[1..10],
        "hostiles" => &["respond", "patrol", "intell", "missionfolder"],
        "loadsave" => &ACTIONS[13..16],
        "bases" => &ACTIONS[16..18],
        "taskunits" => &["pick", "picktarget"],
        "seats" => &ACTIONS[19..21],
        "route" => &ACTIONS[21..26],
        _ => &[],
    }
}

pub const NAMES: [&str; 18] = ["squadlist", "geschwaderlist", "bases", "weather", "logbook", "targetlist", "missionfolder", "hostiles", "review", "loadsave", "strip", "route", "diary", "tote", "taskunits", "seats", "unitpick", "targetpick"];

const MULTITAB: [&str; 8] = ["bases", "targetlist", "review", "strip", "route", "taskunits", "seats", "targetpick"];

impl Table {
    pub fn confirm_text(&self, key: &str, id: i64) -> Option<String> {
        let q = self.confirm.iter().find(|(k, _)| k == key)?.1.clone();
        let first = self.cur_tab().rows.iter().find(|r| r.id == id).and_then(|r| r.cells.first().cloned()).unwrap_or_default();
        Some(q.replace("{row}", &first))
    }
}

fn text(m: &Map<String, Value>, k: &str, need: bool) -> Result<String, String> {
    match m.get(k) {
        Some(Value::String(x)) => Ok(x.clone()),
        None | Some(Value::Null) if !need => Ok(String::new()),
        Some(_) => Err(format!("{k} is not a string")),
        None => Err(format!("{k} is missing")),
    }
}

fn keyok(k: &str) -> bool {
    !k.is_empty() && k.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

impl Table {
    pub fn parse(name: &str, o: &Map<String, Value>) -> Result<Table, String> {
        let side = text(o, "side", true)?;
        let want = match name { "squadlist" => Some("raf"), "geschwaderlist" => Some("lw"), _ => None };
        if side != "raf" && side != "lw" || want.is_some_and(|w| w != side) {
            return Err(format!("side is \"{side}\" but the screen is {name}"));
        }
        let open = o.get("open").and_then(Value::as_bool).unwrap_or(false);
        let mut filters = vec![];
        for f in o.get("filters").and_then(Value::as_array).map_or(&[][..], |a| &a[..]) {
            let f = f.as_object().ok_or("filters holds a non-object")?;
            let key = text(f, "key", true)?;
            if !keyok(&key) {
                return Err(format!("filter key \"{key}\" is not a-z 0-9 _"));
            }
            let options: Vec<String> = f.get("options").and_then(Value::as_array).ok_or_else(|| format!("filter {key}: options is missing"))?.iter().map(|x| x.as_str().map(String::from).ok_or_else(|| format!("filter {key}: options holds a non-string"))).collect::<Result<_, _>>()?;
            if options.len() < 2 || options.len() > 64 {
                return Err(format!("filter {key}: {} options (2 to 64)", options.len()));
            }
            let value = f.get("value").and_then(Value::as_i64).ok_or_else(|| format!("filter {key}: value is missing"))?;
            if value < 0 || value as usize >= options.len() {
                return Err(format!("filter {key}: value {value} is outside the {} options", options.len()));
            }
            filters.push(Filter { key, label: text(f, "label", true)?, options, value: value as usize });
        }
        if filters.len() > 8 {
            return Err(format!("filters has {} entries (at most 8)", filters.len()));
        }
        let tabs_in = o.get("tabs").and_then(Value::as_array).ok_or("tabs is missing or not an array")?;
        if tabs_in.is_empty() || tabs_in.len() > 8 || (!MULTITAB.contains(&name) && tabs_in.len() != 1) {
            return Err(format!("tabs has {} entries", tabs_in.len()));
        }
        let mut tabs = vec![];
        for t in tabs_in {
            let t = t.as_object().ok_or("tabs holds a non-object")?;
            let cols_in = t.get("columns").and_then(Value::as_array).ok_or("tabs[].columns is missing")?;
            if cols_in.is_empty() || cols_in.len() > 12 {
                return Err(format!("a tab has {} columns (1 to 12)", cols_in.len()));
            }
            let columns = cols_in
                .iter()
                .map(|c| {
                    let c = c.as_object().ok_or("columns holds a non-object")?;
                    Ok(Column { key: text(c, "key", true)?, label: text(c, "label", true)?, num: c.get("num").and_then(Value::as_bool).unwrap_or(false) })
                })
                .collect::<Result<Vec<_>, String>>()?;
            let rows_in = t.get("rows").and_then(Value::as_array).ok_or("tabs[].rows is missing")?;
            if rows_in.len() > 400 {
                return Err(format!("a tab has {} rows (at most 400)", rows_in.len()));
            }
            let mut ids = std::collections::HashSet::new();
            let mut rows = vec![];
            for r in rows_in {
                let r = r.as_object().ok_or("rows holds a non-object")?;
                let id = r.get("id").and_then(Value::as_i64).ok_or("a row has no integer id")?;
                if !ids.insert(id) {
                    return Err(format!("duplicate row id {id}"));
                }
                let cells: Vec<String> = r.get("cells").and_then(Value::as_array).ok_or("a row has no cells")?.iter().map(|x| x.as_str().map(String::from).ok_or("cells holds a non-string")).collect::<Result<_, _>>()?;
                if cells.len() != columns.len() {
                    return Err(format!("row {id} has {} cells for {} columns", cells.len(), columns.len()));
                }
                let detail: Vec<String> = r.get("detail").and_then(Value::as_array).map_or(Ok(vec![]), |a| a.iter().map(|x| x.as_str().map(String::from).ok_or("detail holds a non-string")).collect())?;
                if detail.len() > 40 {
                    return Err(format!("row {id}: {} detail lines (at most 40)", detail.len()));
                }
                let acts = match r.get("acts") {
                    None | Some(Value::Null) => None,
                    Some(Value::Array(a)) => Some(a.iter().map(|x| x.as_str().map(String::from).ok_or(format!("row {id}: acts holds a non-string"))).collect::<Result<Vec<_>, _>>()?),
                    Some(_) => return Err(format!("row {id}: acts is not an array")),
                };
                rows.push(TRow { id, cells, detail, acts });
            }
            tabs.push(Tab { name: text(t, "name", false)?, columns, rows });
        }
        let tab = o.get("tab").and_then(Value::as_u64).unwrap_or(0) as usize;
        let mut actions = vec![];
        let mut confirm = vec![];
        for a in o.get("actions").and_then(Value::as_array).map_or(&[][..], |a| &a[..]) {
            let a = a.as_object().ok_or("actions holds a non-object")?;
            let key = text(a, "key", true)?;
            if !keyok(&key) || !actions_for(name).contains(&key.as_str()) {
                return Err(format!("action \"{key}\" is not one of {:?}", actions_for(name)));
            }
            let q = text(a, "confirm", false)?;
            if !q.is_empty() {
                confirm.push((key.clone(), q));
            }
            actions.push((key, text(a, "label", false)?));
        }
        let buttons = parse_buttons(name, o)?;
        for t in &tabs {
            for r in &t.rows {
                if let Some(k) = r.acts.iter().flatten().find(|k| !actions.iter().any(|(a, _)| a == *k)) {
                    return Err(format!("row {}: act \"{k}\" is not one of the table's actions", r.id));
                }
            }
        }
        let commands = parse_commands(name, o, &tabs)?;
        Ok(Table { name: name.to_string(), side, title: text(o, "title", false)?, date: text(o, "date", false)?, intro: text(o, "intro", false)?, open, filters, tabs, tab: tab.min(tabs_in.len() - 1), actions, confirm, buttons, commands })
    }
}

fn parse_commands(name: &str, o: &Map<String, Value>, tabs: &[Tab]) -> Result<Vec<Command>, String> {
    let Some(a) = o.get("commands") else { return Ok(vec![]) };
    let a = a.as_array().ok_or("commands is not an array")?;
    if name != "strip" && !a.is_empty() {
        return Err(format!("{name} has no commands"));
    }
    let mut v: Vec<Command> = vec![];
    for c in a {
        let c = c.as_object().ok_or("commands holds a non-object")?;
        let key = text(c, "key", true)?;
        if !keyok(&key) {
            return Err(format!("command key \"{key}\" is not a-z 0-9 _"));
        }
        let mn = text(c, "mn", true)?;
        let mut ch = mn.chars();
        let m = match (ch.next(), ch.next()) {
            (Some(m), None) if m.is_ascii_alphabetic() => m.to_ascii_uppercase(),
            _ => return Err(format!("command {key}: mn \"{mn}\" is not one letter")),
        };
        if MENU_TAKEN.contains(m) {
            return Err(format!("command {key}: Alt+{m} is a button of the screen"));
        }
        let row = c.get("id").and_then(Value::as_i64).ok_or_else(|| format!("command {key}: id is missing"))?;
        if !tabs.iter().any(|t| t.rows.iter().any(|r| r.id == row)) {
            return Err(format!("command {key}: no row has id {row}"));
        }
        if v.iter().any(|x| x.key == key || x.mn == m || x.row == row) {
            return Err(format!("command {key}: its key, letter or row is used twice"));
        }
        v.push(Command { key, mn: m, row });
    }
    Ok(v)
}

pub fn number(s: &str) -> i64 {
    let t: String = s.trim_start_matches(|c: char| !c.is_ascii_digit() && c != '-').chars().take_while(|c| c.is_ascii_digit() || *c == '-').collect();
    t.parse().unwrap_or(-1)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Zone {
    Tabs,
    Filters,
    Header,
    Rows,
    Btn,
}

#[derive(Debug, Clone, PartialEq)]
pub struct View {
    pub zone: Zone,
    pub filter: usize,
    pub col: usize,
    pub sort: Option<(usize, bool)>,
    pub row: Option<i64>,
    pub dossier: bool,
}

impl Default for View {
    fn default() -> View {
        View { zone: Zone::Rows, filter: 0, col: 0, sort: None, row: None, dossier: false }
    }
}

impl Table {
    pub fn row_actions(&self, id: i64) -> Vec<&str> {
        let Some(r) = self.cur_tab().rows.iter().find(|r| r.id == id) else { return vec![] };
        self.actions.iter().map(|(k, _)| k.as_str()).filter(|k| r.acts.as_ref().is_none_or(|a| a.iter().any(|x| x == k))).collect()
    }

    pub fn cur_tab(&self) -> &Tab {
        &self.tabs[self.tab.min(self.tabs.len() - 1)]
    }

    pub fn ordered(&self, v: &View) -> Vec<&TRow> {
        let t = self.cur_tab();
        let mut r: Vec<&TRow> = t.rows.iter().collect();
        if let Some((c, desc)) = v.sort.filter(|(c, _)| *c < t.columns.len()) {
            if t.columns[c].num {
                r.sort_by_key(|x| number(&x.cells[c]));
            } else {
                r.sort_by_key(|x| x.cells[c].to_lowercase());
            }
            if desc {
                r.reverse();
            }
        }
        r
    }

    pub fn keep_view(&self, old: &Table, v: &mut View) {
        let _ = old;
        if v.sort.is_some_and(|(c, _)| c >= self.cur_tab().columns.len()) {
            v.sort = None;
        }
        v.col = v.col.min(self.cur_tab().columns.len() - 1);
        v.filter = v.filter.min(self.filters.len().saturating_sub(1));
        let rows = self.ordered(v);
        if v.row.is_none_or(|id| !rows.iter().any(|r| r.id == id)) {
            v.row = rows.first().map(|r| r.id);
            v.dossier = false;
        }
        if rows.is_empty() && v.zone == Zone::Rows {
            v.zone = Zone::Header;
        }
    }
}

fn cols(l: &[(&str, &str, bool)]) -> Value {
    Value::Array(l.iter().map(|(k, n, num)| json!({"key": k, "label": n, "num": num})).collect())
}

fn filt(key: &str, label: &str, value: usize, options: &[&str]) -> Value {
    json!({"key": key, "label": label, "value": value, "options": options})
}

pub fn sample(name: &str) -> Option<Value> {
    Some(match name {
        "squadlist" => {
            let sq = [(0, "32", "Hurricane", "Hawkinge", "A", "Ready", 14, 18), (1, "54", "Spitfire", "Hornchurch", "A", "Ready", 12, 16), (2, "56", "Hurricane", "North Weald", "B", "Ready", 11, 14), (3, "64", "Spitfire", "Kenley", "B", "Ready", 13, 15), (4, "65", "Spitfire", "Hornchurch", "A", "Ready", 15, 19), (5, "74", "Spitfire", "Hornchurch", "A", "Ready", 16, 20), (6, "79", "Hurricane", "Biggin Hill", "B", "Ready", 9, 12), (7, "85", "Hurricane", "Croydon", "A", "Ready", 14, 17), (8, "111", "Hurricane", "Croydon", "A", "Ready", 17, 21), (9, "151", "Hurricane", "North Weald", "B", "Ready", 10, 13), (10, "213", "Hurricane", "Tangmere", "C", "Ready", 8, 11), (11, "601", "Hurricane", "Northolt", "A", "Ready", 15, 18), (12, "610", "Spitfire", "Biggin Hill", "B", "Ready", 12, 14), (13, "615", "Hurricane", "Kenley", "C", "Ready", 7, 10)];
            json!({"side": "raf", "title": "RAF squadrons", "date": "15 August 1940", "intro": "Up and Down choose a squadron. A opens it. The column titles sort the list.", "open": true,
                "filters": [filt("ac", "Aircraft", 2, &["Spitfire", "Hurricane", "Any"]), filt("group", "Group", 5, &["10 Group", "11 Group", "12 Group", "13 Group", "All but 13", "All"]), filt("min_ac", "Aircraft at least", 0, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"]), filt("min_pilots", "Pilots at least", 0, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"]), filt("category", "Category at least", 0, &["C", "B", "A"])],
                "tabs": [{"name": "", "columns": cols(&[("squadron", "Squadron", false), ("type", "Type", false), ("base", "Base", false), ("category", "Cat", false), ("state", "State", false), ("aircraft", "Aircraft", true), ("pilots", "Pilots", true)]),
                    "rows": sq.iter().map(|(i, a, b, c, d, e, f, g)| json!({"id": i, "cells": [a, b, c, d, e, f.to_string(), g.to_string()]})).collect::<Vec<_>>()}]})
        }
        "geschwaderlist" => {
            let g = [(0, "JG 26", "I", "Bf 109 E", "Caffiers", "A", "Ready", 28, 30), (1, "JG 26", "II", "Bf 109 E", "Marquise", "A", "Ready", 26, 29), (2, "JG 27", "I", "Bf 109 E", "Cherbourg", "B", "Ready", 24, 27), (3, "JG 51", "II", "Bf 109 E", "Pihen", "B", "Ready", 25, 28), (4, "KG 2", "I", "Do 17 Z", "Arras", "A", "Ready", 30, 33), (5, "KG 53", "II", "He 111 H", "Lille", "B", "Ready", 27, 30), (6, "StG 77", "I", "Ju 87 B", "Caen", "A", "Ready", 31, 34), (7, "ZG 26", "III", "Bf 110 C", "Barley", "C", "Ready", 20, 24)];
            json!({"side": "lw", "title": "Luftwaffe Geschwader", "date": "15 August 1940", "intro": "Up and Down choose a Gruppe. A opens it. The column titles sort the list.", "open": true,
                "filters": [filt("flotte", "Luftflotte", 2, &["Luftflotte 2", "Luftflotte 3", "Both"]), filt("geschwader", "Geschwader", 0, &["Any", "Jagd", "Stuka", "Zerstorer", "Kampf"]), filt("min_ac", "Aircraft at least", 0, &["0", "2", "4", "6", "8", "10", "12"]), filt("min_pilots", "Pilots at least", 0, &["0", "2", "4", "6", "8", "10", "12"]), filt("category", "Category at least", 2, &["A", "B", "C"])],
                "tabs": [{"name": "", "columns": cols(&[("geschwader", "Geschwader", false), ("gruppe", "Gruppe", false), ("type", "Type", false), ("base", "Base", false), ("category", "Cat", false), ("state", "State", false), ("aircraft", "Aircraft", true), ("pilots", "Pilots", true)]),
                    "rows": g.iter().map(|(i, a, b, c, d, e, f, h, k)| json!({"id": i, "cells": [a, b, c, d, e, f, h.to_string(), k.to_string()]})).collect::<Vec<_>>()}]})
        }
        "bases" => json!({"side": "raf", "title": "RAF resources: bases", "date": "15 August 1940", "intro": "Left and Right choose the group. Up and Down choose an airfield. A shows its dossier.", "open": false, "filters": [], "tab": 1,
            "tabs": [
                {"name": "10 Group", "columns": cols(&[("sector", "Sector", false), ("airfield", "Airfield", false), ("squadrons", "Squadrons", true), ("aircraft", "Aircraft", true), ("pilots", "Pilots", true)]), "rows": [
                    {"id": 1, "cells": ["A", "Filton", "1/2", "13", "17"], "detail": ["Filton, sector A", "Squadrons based: 1 of 2", "87 Squadron, Hurricane, 13 aircraft, 17 pilots"]},
                    {"id": 2, "cells": ["B", "Middle Wallop", "2/3", "26", "33"], "detail": ["Middle Wallop, sector B", "Squadrons based: 2 of 3", "609 Squadron, Spitfire, 12 aircraft, 15 pilots", "234 Squadron, Spitfire, 14 aircraft, 18 pilots"]}]},
                {"name": "11 Group", "columns": cols(&[("sector", "Sector", false), ("airfield", "Airfield", false), ("squadrons", "Squadrons", true), ("aircraft", "Aircraft", true), ("pilots", "Pilots", true)]), "rows": [
                    {"id": 10, "cells": ["A", "Kenley", "2/2", "20", "25"], "detail": ["Kenley, sector A", "Squadrons based: 2 of 2", "64 Squadron, Spitfire, 13 aircraft, 15 pilots", "615 Squadron, Hurricane, 7 aircraft, 10 pilots"]},
                    {"id": 11, "cells": ["B", "Biggin Hill", "2/2", "21", "26"], "detail": ["Biggin Hill, sector B", "Squadrons based: 2 of 2", "79 Squadron, Hurricane, 9 aircraft, 12 pilots", "610 Squadron, Spitfire, 12 aircraft, 14 pilots"]},
                    {"id": 12, "cells": ["C", "Hornchurch", "3/3", "43", "55"], "detail": ["Hornchurch, sector C", "Squadrons based: 3 of 3", "54 Squadron, Spitfire, 12 aircraft, 16 pilots", "65 Squadron, Spitfire, 15 aircraft, 19 pilots", "74 Squadron, Spitfire, 16 aircraft, 20 pilots"]},
                    {"id": 13, "cells": ["D", "Hawkinge", "1/2", "14", "18"], "detail": ["Hawkinge, sector D", "Squadrons based: 1 of 2", "32 Squadron, Hurricane, 14 aircraft, 18 pilots"]}]},
                {"name": "12 Group", "columns": cols(&[("sector", "Sector", false), ("airfield", "Airfield", false), ("squadrons", "Squadrons", true), ("aircraft", "Aircraft", true), ("pilots", "Pilots", true)]), "rows": [
                    {"id": 20, "cells": ["A", "Duxford", "2/2", "22", "27"], "detail": ["Duxford, sector A", "Squadrons based: 2 of 2"]}]},
                {"name": "13 Group", "columns": cols(&[("sector", "Sector", false), ("airfield", "Airfield", false), ("squadrons", "Squadrons", true), ("aircraft", "Aircraft", true), ("pilots", "Pilots", true)]), "rows": []}]}),
        "bases_lw" => json!({"side": "lw", "title": "Luftwaffe resources", "date": "15 August 1940", "intro": "Left and Right choose the Geschwader type. A shows the Gruppen.", "open": false, "filters": [],
            "tabs": [
                {"name": "Jagd", "columns": cols(&[("geschwader", "Geschwader", false), ("flotte", "Luftflotte", false), ("gruppen", "Gruppen: aircraft", false), ("aircraft", "Aircraft", true), ("type", "Type", false)]), "rows": [
                    {"id": 1, "cells": ["JG 26", "2", "28, 26, 25", "79", "Bf 109 E"], "detail": ["JG 26, Luftflotte 2", "I Gruppe: 28 aircraft, 30 pilots, ready", "II Gruppe: 26 aircraft, 29 pilots, ready", "III Gruppe: 25 aircraft, 27 pilots, ready"]},
                    {"id": 2, "cells": ["JG 27", "3", "24, (22)", "46", "Bf 109 E"], "detail": ["JG 27, Luftflotte 3", "I Gruppe: 24 aircraft, ready", "II Gruppe: 22 aircraft, ready in 2 periods"]}]},
                {"name": "Stuka", "columns": cols(&[("geschwader", "Geschwader", false), ("flotte", "Luftflotte", false), ("gruppen", "Gruppen: aircraft", false), ("aircraft", "Aircraft", true), ("type", "Type", false)]), "rows": [
                    {"id": 3, "cells": ["StG 77", "3", "31, 29", "60", "Ju 87 B"], "detail": ["StG 77, Luftflotte 3"]}]},
                {"name": "Zerstorer", "columns": cols(&[("geschwader", "Geschwader", false), ("flotte", "Luftflotte", false), ("gruppen", "Gruppen: aircraft", false), ("aircraft", "Aircraft", true), ("type", "Type", false)]), "rows": []},
                {"name": "Kampf", "columns": cols(&[("geschwader", "Geschwader", false), ("flotte", "Luftflotte", false), ("gruppen", "Gruppen: aircraft", false), ("aircraft", "Aircraft", true), ("type", "Type", false)]), "rows": [
                    {"id": 4, "cells": ["KG 2", "2", "30, 28, 26", "84", "Do 17 Z"], "detail": ["KG 2, Luftflotte 2"]}]}]}),
        "weather" => {
            let w = [("Conditions", "Overcast"), ("Temperature, C", "15"), ("Pressure, mb", "998"), ("Cloud base, layer 1 (cover)", "4700ft (4/8)"), ("Cloud base, layer 2 (cover)", "24700ft (4/8)")];
            json!({"side": "lw", "title": "Weather", "date": "24 August 1940", "intro": "Today's weather over the Channel, as the game's own weather box gives it.", "open": false, "filters": [],
                "tabs": [{"name": "", "columns": cols(&[("item", "Weather", false), ("value", "Value", false)]),
                    "rows": w.iter().enumerate().map(|(i, (a, b))| json!({"id": i, "cells": [a, b]})).collect::<Vec<_>>()}]})
        }
        "logbook" => {
            let l = [("24 August 1940", "07:36", "Me109", "Free Hunt", "No damage.", "1"), ("24 August 1940", "12:10", "Me109", "Escort", "Canopy disintegrated.", "0"), ("25 August 1940", "09:05", "Me109", "Free Hunt", "Landed with damage.", "2")];
            json!({"side": "lw", "title": "Log Book", "date": "25 August 1940", "intro": "Pilot: Bob.  A opens the flight's combat report. To rename, use the game's own Log Book.", "open": true, "filters": [],
                "tabs": [{"name": "", "columns": cols(&[("date", "Date", false), ("hour", "Hour", false), ("aircraft", "A/C Type", false), ("duty", "Duty", false), ("remarks", "Remarks", false), ("claims", "Claims", true)]),
                    "rows": l.iter().enumerate().map(|(i, (a, b, c, d, e, f))| json!({"id": i + 1, "cells": [a, b, c, d, e, f]})).collect::<Vec<_>>()}]})
        }
        "targetlist" | "targetlist_raf" => {
            let lw = name == "targetlist";
            let col = cols(&[("target", if lw { "Targets" } else { "Assets" }, false), ("type", "Type", false), ("status", "Status", false)]);
            let tab = |n: &str, rows: &[(i64, &str, &str, &str)]| json!({"name": n, "columns": col, "rows": rows.iter().map(|(i, a, b, c)| json!({"id": i, "cells": [a, b, c]})).collect::<Vec<_>>()});
            json!({"side": if lw { "lw" } else { "raf" }, "title": if lw { "Target List" } else { "Asset List" }, "date": "24 August 1940", "open": true, "filters": [],
                "intro": if lw { "A shows the target on the map with its details (the list closes)." } else { "A shows the asset on the map with its details (the list closes)." },
                "actions": if lw { json!([{"key": "authorize", "label": "Authorize"}]) } else { json!([]) },
                "tabs": [tab("Airfields", &[(1201, "Tangmere AF", "Fighter", "Heavy Damage"), (1202, "Manston AF", "Fighter", "Heavy Damage"), (1203, "Hawkinge AF", "Fighter", "Heavy Damage"), (1204, "Shoreham AF", "Fighter", "Unknown"), (1205, "Kenley AF", "Fighter", "Unknown")]),
                    tab("Docks", &[(1301, "Tilbury Docks", "Docks", "Undamaged")]), tab("RDF", &[(1401, "Ventnor CH", "RDF", "Light Damage")]), tab("Convoys", &[]),
                    tab("London", &[(1501, "Battersea Power Station", "Power", "Undamaged")]), tab("Factories", &[(1601, "Woolston Spitfire Factory", "Fighter Factory", "Unknown")])]})
        }
        "missionfolder" | "missionfolder_raf" => {
            let lw = name == "missionfolder";
            let hs = || json!(["Hidden", "Shown"]);
            let filt = |l: &[(&str, &str, i64)]| l.iter().map(|(k, n, v)| json!({"key": k, "label": n, "value": v, "options": hs()})).collect::<Vec<_>>();
            if lw {
                json!({"side": "lw", "title": "Mission Folder", "date": "24 August 1940", "open": true,
                    "intro": "M shows the raid on the map. Intell, Route, Task, Frag and Gruppe open the game's own windows; Delete removes the whole raid.",
                    "filters": filt(&[("strike", "Strike", 1), ("escort", "Escort", 1), ("sweep", "Sweep", 1), ("recon", "Recon", 1), ("planned", "Planned", 1), ("active", "Active", 1), ("complete", "Complete", 0)]),
                    "actions": [{"key": "frag", "label": "Frag"}, {"key": "intell", "label": "Intell"}, {"key": "route", "label": "Route"}, {"key": "task", "label": "Task"}, {"key": "delete", "label": "Delete"}, {"key": "gruppe", "label": "Gruppe"}],
                    "tabs": [{"name": "", "columns": cols(&[("raid", "Raid", false), ("size", "Size", true), ("type", "Type", false), ("takeoff", "T/O", false), ("tot", "TOT", false), ("status", "Status", false), ("target", "Target", false), ("raf", "RAF", true), ("tally", "Tally", false)]),
                        "rows": [
                            {"id": 1, "cells": ["R002", "54", "Strike", "07:36", "08:41", "Incoming", "Tangmere AF", "12", "+3 -1"], "acts": ["intell", "route", "gruppe", "frag"]},
                            {"id": 2, "cells": ["", "40", "Escort", "07:50", "", "", "", "", ""], "acts": ["intell", "route", "gruppe", "frag"]},
                            {"id": 3, "cells": ["R007", "27", "Strike", "11:05", "12:10", "Planned", "Manston AF", "", ""], "acts": ["intell", "route", "gruppe", "task", "delete"]}]}]})
            } else {
                json!({"side": "raf", "title": "Mission Folder", "date": "24 August 1940", "open": true,
                    "intro": "M shows the squadron on the map. Intell, Route, Task or Revector, Frag and Squadron open the game's own windows; Delete removes the patrol, RTB calls it home.",
                    "filters": filt(&[("planned", "Planned", 1), ("outgoing", "Outgoing", 1), ("engaging", "Engaging", 1), ("incoming", "Incoming", 1), ("landed", "Complete", 0), ("patrols", "Patrols", 1), ("intercepts", "Intercepts", 1)]),
                    "actions": [{"key": "frag", "label": "Frag"}, {"key": "intell", "label": "Intell"}, {"key": "route", "label": "Route"}, {"key": "task", "label": "Task"}, {"key": "revector", "label": "Revector"}, {"key": "delete", "label": "Delete"}, {"key": "rtb", "label": "RTB"}, {"key": "squadron", "label": "Squadron"}],
                    "tabs": [{"name": "", "columns": cols(&[("order", "Order", false), ("squadron", "Squadron", false), ("status", "Status", false), ("tally", "Tally", false), ("objective", "Objective (Size)", false), ("raidstatus", "Status", false), ("target", "Target", false), ("targetstatus", "Status", false)]),
                        "rows": [
                            {"id": 1, "cells": ["F012", "  32 (12)", "Engaging", "+2 -0", "R002     (54)", "Incoming", "Tangmere AF", "Undamaged"], "acts": ["intell", "route", "squadron", "revector", "rtb", "frag"]},
                            {"id": 2, "cells": ["F013", " 610 (12)", "Planned", "-", "Dover patrol", " ", " ", " "], "acts": ["intell", "route", "squadron", "task", "delete"]}]}]})
            }
        }
        "hostiles" => {
            let hs = json!(["Hidden", "Shown"]);
            let f: Vec<Value> = [("forming", "Forming"), ("incoming", "Incoming"), ("attarget", "At target"), ("outgoing", "Outgoing"), ("noresponse", "No response"), ("responses", "Responses"), ("engaged", "Engaged")]
                .iter().map(|(k, n)| json!({"key": k, "label": n, "value": 1, "options": hs})).collect();
            json!({"side": "raf", "title": "Hostiles List", "date": "24 August 1940", "open": true, "filters": f,
                "intro": "M shows the raid on the map. Authorize sends the planned response; Assign patrol sends the nearest patrol; Intell and Mission folder open the game's own windows.",
                "actions": [{"key": "respond", "label": "Authorize"}, {"key": "patrol", "label": "Assign patrol"}, {"key": "intell", "label": "Intell"}, {"key": "missionfolder", "label": "Mission folder"}],
                "tabs": [{"name": "", "columns": cols(&[("raid", "Raid", false), ("size", "Size", true), ("type", "Type", false), ("escort", "Escort", false), ("alt", "Alt", true), ("status", "Status", false), ("damage", "Damage", false), ("target", "Target", false), ("out", "Out", true), ("cmbt", "Cmbt", true), ("in", "In", true), ("tally", "Tally", false)]),
                    "rows": [
                        {"id": 1, "cells": ["R002", "54", "Ju 88", "Me 109", "15000ft", "Incoming", "Undamaged", "Tangmere AF", "54", "0", "0", "+0 -0"], "acts": ["respond", "patrol", "intell"]},
                        {"id": 2, "cells": ["R003", "30", "He 111", "None", "12000ft", "At target", "Light Damage", "Hawkinge AF", "0", "30", "0", "+4 -1"], "acts": ["respond", "patrol", "intell", "missionfolder"]}]}]})
        }
        "review" | "review_raf" => {
            let lw = name == "review";
            let c = |l: &[&str]| Value::Array(l.iter().enumerate().map(|(i, n)| json!({"key": format!("c{i}"), "label": n, "num": i > 0})).collect());
            let rows = |r: &[&[&str]]| r.iter().enumerate().map(|(i, x)| json!({"id": i + 1, "cells": x})).collect::<Vec<_>>();
            json!({"side": if lw { "lw" } else { "raf" }, "title": "Review", "date": "24 August 1940", "open": false, "filters": [],
                "intro": "This week's review, as the game's own Review shows it. Left and Right change the page.",
                "tabs": [
                    {"name": "Strength", "columns": c(&["", "Me109", "Me110", "Ju87", "Do17", "Ju88", "He111", "Total"]), "rows": rows(&[&["Gruppen", "", "", "", "", "", "", ""], &["   Cat A", "20", "8", "7", "9", "12", "10", "66"], &["   Combat ready", "640", "190", "220", "250", "330", "300", "1930"]])},
                    {"name": "Aircraft", "columns": c(&["", "Me109", "Me110"]), "rows": rows(&[&["Available at start", "700", "210"], &["Destroyed", "21", "9"]])},
                    {"name": if lw { "Targets" } else { "Assets" }, "columns": c(&["Asset", "Unknown", "OK", "Destroyed", "Damaged"]), "rows": rows(&[&["RDF (CH)", "0 (0%)", "17 (85%)", "1 (5%)", "2 (10%)"], &["All airfields", "3 (5%)", "48 (80%)", "2 (3%)", "7 (11%)"]])},
                    {"name": "Claims", "columns": c(&["", "Sorties", "Kills"]), "rows": rows(&[&["Fighters", "820", "41"]])},
                    {"name": "Enemy", "columns": c(&["", "Spitfire", "Hurricane", "Total"]), "rows": rows(&[&["Available at start", "285", "341", "626"]])}]})
        }
        "acalloc" | "acalloc_lw" => {
            let lw = name == "acalloc_lw";
            let line = |t: &str, n: usize, who: &[&str], af: &str, ready: &str, req: i64, eta: &str, rate: &str| json!({"title": t, "rows": [
                {"key": format!("recipient_{n}"), "label": if lw { "Gruppe" } else { "Squadron" }, "kind": "choice", "value": 0, "options": who},
                {"label": "Airfield", "kind": "info", "text": af},
                {"label": "Ready (total)", "kind": "info", "text": ready},
                {"key": format!("required_{n}"), "label": "Required", "kind": "num", "value": req, "min": 0, "max": if lw { 44 } else { 27 }},
                {"label": "ETA", "kind": "info", "text": eta},
                {"label": "Rate per week", "kind": "info", "text": rate}]});
            let secs = if lw {
                vec![line("Me109", 0, &["JG 26/I", "JG 26/II", "JG 51/III"], "Audembert", "31 (36)", 12, "09:40", "60")]
            } else {
                vec![line("Spitfire", 0, &["19", "41", "54", "65", "74", "92", "222", "234", "266", "602", "603", "609", "610", "611", "616", "152", "64", "72"], "Hornchurch", "12 (15)", 10, "08:15 (the next day)", "40"),
                     line("Hurricane", 1, &["1", "3", "17", "32", "43"], "Northolt", "14 (17)", 8, "10:05", "60")]
            };
            json!({"side": if lw { "lw" } else { "raf" }, "title": "Aircraft Allocation", "date": "24 August 1940", "editable": true,
                "intro": "New aircraft from the factories go to the unit chosen for each type. Left and Right change the receiver and the number required.", "sections": secs})
        }
        "mapfilter" | "mapfilter_lw" => {
            let lw = name == "mapfilter_lw";
            let fl = |l: &[(&str, &str, bool)]| l.iter().map(|(k, n, v)| json!({"key": k, "label": n, "kind": "bool", "value": v})).collect::<Vec<_>>();
            let mut air = if lw { fl(&[("lw_routes", "Route lines (all)", true), ("sweeps", "Fighter sweeps", true), ("bombers", "Bombers", true), ("targetlines", "Target lines", true)]) }
                          else { fl(&[("raf_routes", "Route lines (all)", false), ("lwarrows", "Luftwaffe raids", true), ("rafintercepts", "RAF interceptions", true), ("rafpatrols", "RAF patrols", false)]) };
            air.push(json!({"key": "plots", "label": "Raid plots", "kind": "choice", "value": 1, "options": ["Authentic plots", "Icons", "One plot per Geschwader", "One plot per Gruppe", "One plot per Staffel"]}));
            json!({"side": if lw { "lw" } else { "raf" }, "title": "Map Filter", "date": "24 August 1940", "editable": true,
                "intro": "Only display what is ticked. Each change shows on the map at once.", "sections": [
                {"title": if lw { "Targets" } else { "Assets" }, "rows": fl(&[("operational", "Operational items", true), ("damaged", "Damaged items", true), ("destroyed", "Destroyed items", false), ("convoys", "Convoys", true)])},
                {"title": "Airfields and defences", "rows": fl(&[("airfields", "Airfields (all)", true), ("af_fighter", "Fighter Command", true), ("af_bomber", "Bomber Command", true), ("af_coastal", "Coastal Command", true), ("defences", "Defences (all)", false), ("flak", "Flak zones", true), ("balloons", "Balloon zones", false)])},
                {"title": "RDF, docks and factories", "rows": fl(&[("rdf", "RDF sites (all)", true), ("ch", "Chain Home (CH)", true), ("chl", "Chain Home Low (CHL)", true), ("docks", "Docks (all)", true), ("dock_civ", "Civilian docks", true), ("dock_naval", "Naval bases", true), ("factories", "Factories (all)", false), ("f_fighter", "Fighter factories", true), ("f_bomber", "Bomber factories", true), ("f_other", "Other support factories", false), ("oil", "Oil refineries", true), ("power", "Power stations", true)])},
                {"title": "Navigation points", "rows": fl(&[("navpoints", "Navigation points (all)", false), ("city", "Cities", true), ("town", "Towns", false), ("villages", "Villages", false), ("lighthouses", "Others (lighthouses)", false)])},
                {"title": "Aircraft", "rows": air}]})
        }
        "zoomlevel" => {
            let z: Vec<&str> = vec![" 0.25", " 0.50", " 1.00", " 2.00", " 4.00", " 6.00", " 8.00", "10.00", "15.00", "20.00", "30.00", "40.00", "50.00", "60.00", "80.00", "100.00"];
            json!({"side": "lw", "title": "Zoom Level", "date": "24 August 1940", "editable": true,
                "intro": "The map's two zooms: Zoom in or out switches between them. A change shows on the map at once.", "sections": [
                {"title": "Zoom", "rows": [
                    {"key": "defaultzoom", "label": "Default zoom", "kind": "choice", "value": 2, "options": z},
                    {"key": "secondzoom", "label": "Second zoom", "kind": "choice", "value": 6, "options": z}]}]})
        }
        "loadsave" | "loadsave_raf" => {
            let lw = name == "loadsave";
            let side = if lw { "Luftwaffe" } else { "RAF" };
            json!({"side": if lw { "lw" } else { "raf" }, "title": "Load or save the campaign", "date": "24 August 1940", "open": false, "filters": [],
                "intro": "The first row is a new save under the name shown. Load replaces the campaign now running.",
                "actions": [{"key": "load", "label": "Load"}, {"key": "save", "label": "Save"}, {"key": "overwrite", "label": "Overwrite", "confirm": "Save over \"{row}\"? Press Overwrite again to replace it."}],
                "tabs": [{"name": "", "columns": cols(&[("name", "Name", false), ("saved", "Saved", false)]), "rows": [
                    {"id": 0, "cells": [format!("{side} 24 August 0930"), "(new save)"], "acts": ["save"]},
                    {"id": 1, "cells": ["Auto Save", "2026-12-08 09:12"], "acts": ["load", "overwrite"]},
                    {"id": 2, "cells": [format!("{side} 23 August 1810"), "2026-12-07 22:40"], "acts": ["load", "overwrite"]}]}]})
        }
        "strip" | "strip_raf" => {
            let raf = name == "strip_raf";
            let mut cmds: Vec<(&str, &str, &str, &str)> = vec![
                ("acalloc", "Aircraft allocation", "A", "plain screen"),
                ("bases", if raf { "RAF resources" } else { "Luftwaffe resources" }, "R", "plain screen"),
                ("unitlist", if raf { "Squadron list" } else { "Geschwader list" }, "U", "plain screen"),
                ("weather", "Weather", "W", "plain screen"),
                ("review", "Review", "V", "plain screen"),
                ("logbook", "Log book", "K", "plain screen"),
                ("targetlist", if raf { "Asset list" } else { "Target list" }, "G", "plain screen"),
                ("missionfolder", "Mission folder", "M", "plain screen"),
            ];
            if raf {
                cmds.push(("hostiles", "Hostiles list", "H", "plain screen"));
            }
            cmds.extend([("mapfilter", "Map filter", "I", "plain screen"), ("loadsave", "Load or save", "S", "plain screen"), ("zoomlevel", "Zoom level", "Z", "plain screen"),
                ("togglezoom", "Zoom in or out", "N", "the map"), ("directives", "Directives pop-up", "D", "on"), ("thumbnail", "Map overview (telephone)", "B", "plain screen"),
                ("replay", "Replay", "E", "the game's page")]);
            let rows: Vec<Value> = cmds.iter().enumerate().map(|(i, (_, l, m, w))| json!({"id": 1000 + i as i64, "cells": [l, format!("Alt+{m}"), w]})).collect();
            let commands: Vec<Value> = cmds.iter().enumerate().map(|(i, (k, _, m, _))| json!({"key": k, "mn": m, "id": 1000 + i as i64})).collect();
            json!({"side": if raf { "raf" } else { "lw" }, "title": "Map menu", "date": "24 August 1940 09:23   x20, fast forward", "open": true, "filters": [], "tab": 0,
                "intro": "A command opens its screen here; a message opens in the game's window.",
                "buttons": [{"key": "pause"}, {"key": "play"}, {"key": "fastforward"}, {"key": "timecontrol"}],
                "commands": commands,
                "tabs": [{"name": "Commands", "columns": cols(&[("command", "Command", false), ("keys", "Keys", false), ("opens", "Opens", false)]), "rows": rows},
                    {"name": "Messages", "columns": cols(&[("time", "Time", false), ("message", "Message", false), ("place", "Place", false)]), "rows": [
                    {"id": 7, "cells": ["09:23", "[R002] Geschwader Landed", "Arras"]},
                    {"id": 6, "cells": ["09:10", "[R003] Raid Engaged", "Hawkinge AF"]},
                    {"id": 5, "cells": ["08:41", "[R003] Crossing the Coast", "Dover"]}]}]})
        }
        "dossier" => json!({"side": "lw", "title": "Tangmere AF", "date": "24 August 1940", "editable": true,
            "intro": "The place's dossier. The buttons are the dossier's own (Photo: the 3D view of the place).",
            "buttons": [{"key": "centre"}, {"key": "zoom"}, {"key": "photo"}, {"key": "raid"}],
            "sections": [
                {"title": "General", "rows": [
                    {"label": "Name", "kind": "info", "text": "Tangmere AF"}, {"label": "Type", "kind": "info", "text": "Fighter"},
                    {"label": "AAA", "kind": "info", "text": "High activity"}, {"label": "Balloon", "kind": "info", "text": "No activity"},
                    {"label": "Status", "kind": "info", "text": "Heavy Damage"}, {"label": "Missions", "kind": "info", "text": "Level Bomb: Readying"}]},
                {"title": "Damage", "rows": [
                    {"key": "element", "label": "Element", "kind": "choice", "value": 0, "options": ["Tangmere AF:    3/12", "Hangar North:    1/2"]},
                    {"label": "Hangar North", "kind": "info", "text": "Destroyed"}, {"label": "Runway East", "kind": "info", "text": "Alive"}]}]}),
        "dossier_raf" => json!({"side": "raf", "title": "Tangmere AF", "date": "24 August 1940", "editable": true,
            "intro": "The airfield's dossier. A squadron opens its details. The buttons are the dossier's own (Photo: the 3D view).",
            "buttons": [{"key": "centre"}, {"key": "photo"}, {"key": "patrolhere"}],
            "sections": [
                {"title": "General", "rows": [
                    {"label": "Sector Ops", "kind": "info", "text": "Tangmere Airfield"}, {"label": "Repair Facilities", "kind": "info", "text": "Critically Damaged"},
                    {"label": "Maximum Squadrons", "kind": "info", "text": "3"}]},
                {"title": "Squadrons", "rows": [
                    {"label": "43 Squadron", "kind": "info", "text": "Hurricane, 12 ready, Readiness"},
                    {"label": "601 Squadron", "kind": "info", "text": "Hurricane, 10 ready, Released"},
                    {"key": "squadron", "label": "Squadron details", "kind": "choice", "value": 0, "options": ["Choose a squadron", "43 Squadron", "601 Squadron"]}]}]}),
        "takeover" => json!({"side": "raf", "title": "Take over?", "date": "24 August 1940", "editable": true,
            "intro": "Fly takes the flight over (the frag, then the briefing). Close declines; so does the offer itself when the time runs out.",
            "buttons": [{"key": "pause"}, {"key": "play"}, {"key": "flyit"}],
            "sections": [{"title": "Offer", "rows": [
                {"label": "Message", "kind": "info", "text": "43 Squadron: enemy sighted near Selsey Bill"},
                {"label": "Time left", "kind": "info", "text": "52"}]}]}),
        "flight" => json!({"side": "raf", "title": "Flight F002", "date": "10 July 1940", "editable": true,
            "intro": "Fly in this flight takes it over; the briefing follows.",
            "buttons": [{"key": "flyflight"}, {"key": "msnfolder"}],
            "sections": [
                {"title": "Flight", "rows": [
                    {"label": "Side", "kind": "info", "text": "RAF"}, {"label": "Unit", "kind": "info", "text": "56 Squadron"},
                    {"label": "Aircraft", "kind": "info", "text": "Hurricane 1A"}, {"label": "Number", "kind": "info", "text": "12 of 12"},
                    {"label": "Height", "kind": "info", "text": "15000 ft"}, {"label": "Heading", "kind": "info", "text": "135 degrees"},
                    {"label": "Task", "kind": "info", "text": "Intercept"}, {"label": "Target", "kind": "info", "text": "R002"},
                    {"label": "Status", "kind": "info", "text": "Incoming"}]},
                {"title": "Can you fly in it?", "rows": [{"label": "Fly in it", "kind": "info", "text": "Yes"}, {"label": "Fly in this flight takes it over.", "kind": "info", "text": ""}]}]}),
        "flight_lw" => json!({"side": "raf", "title": "Raid R002", "date": "10 July 1940", "editable": true,
            "intro": "You cannot fly in this one: see why below.",
            "buttons": [{"key": "hostlist"}],
            "sections": [
                {"title": "Raid", "rows": [
                    {"label": "Side", "kind": "info", "text": "Luftwaffe"}, {"label": "Aircraft", "kind": "info", "text": "Do 17 Z"},
                    {"label": "Number", "kind": "info", "text": "13 of 15"}, {"label": "Height", "kind": "info", "text": "12000 ft"},
                    {"label": "Status", "kind": "info", "text": "Incoming"}]},
                {"title": "Can you fly in it?", "rows": [{"label": "Fly in it", "kind": "info", "text": "No"},
                    {"label": "This is a Luftwaffe raid.", "kind": "info", "text": ""}, {"label": "You fly RAF flights only.", "kind": "info", "text": ""},
                    {"label": "Click an RAF flight instead.", "kind": "info", "text": ""}]}]}),
        "timecontrol" => json!({"side": "raf", "title": "Time controls", "date": "24 August 1940", "editable": true,
            "intro": "The game's fast forward runs at these speeds and drops back to normal time at the ticked events.",
            "sections": [
                {"title": "Fast forward speeds", "rows": [
                    {"key": "nonraid", "label": "With no raid about", "kind": "choice", "value": 2, "options": ["x1", "x2", "x300"]},
                    {"key": "raid", "label": "With raids about", "kind": "choice", "value": 1, "options": ["x1", "x20"]}]},
                {"title": "Back to normal time at", "rows": [
                    {"key": "slow_raidforming", "label": "A raid is forming", "kind": "bool", "value": true},
                    {"key": "slow_coast", "label": "A raid reaches the coast", "kind": "bool", "value": false}]},
                {"title": "Offer a flight at (any unit)", "rows": [
                    {"key": "flyall_largeengagement", "label": "A large engagement", "kind": "bool", "value": true}]},
                {"title": "Favourite unit", "rows": [
                    {"key": "fav_group", "label": "Group", "kind": "choice", "value": 1, "options": ["Any group", "10 Group", "11 Group", "12 Group"]},
                    {"key": "fav_ac", "label": "Aircraft", "kind": "choice", "value": 0, "options": ["Either", "Spitfire", "Hurricane"]},
                    {"key": "fav_squadron", "label": "Squadron", "kind": "choice", "value": 0, "options": ["Any", "32 Squadron", "56 Squadron"]}]}]}),
        "message" => json!({"side": "raf", "title": "Raid H101 crossing the coast", "date": "24 August 1940", "editable": true,
            "intro": "Details opens what the message is about (the raid's list or folder, or the place's dossier).",
            "buttons": [{"key": "details"}],
            "sections": [{"title": "Message", "rows": [
                {"label": "Time", "kind": "info", "text": "10:42"}, {"label": "Place", "kind": "info", "text": "Dover"},
                {"label": "Text", "kind": "info", "text": "Thirty plus bandits crossing the coast at Dover, angels fifteen."}]}]}),
        "route" | "route_raf" => {
            let raf = name == "route_raf";
            let c = cols(&[("c0", "Waypoint", false), ("c1", "Location", false), ("c2", "Alt", false), ("c3", "ETA", false), ("c4", "Rel. ToT", false)]);
            let names: Vec<&str> = if raf { vec!["Take-off", "Main route", "Landing"] } else { vec!["Take-off", "Main route", "Strike", "Air cover", "Landing"] };
            let tabs: Vec<Value> = names.iter().enumerate().map(|(k, n)| {
                let rows = if k == 1 {
                    json!([{"id": 1001, "cells": ["Rendezvous", "Calais", "15000ft", "09:40", "-00:35"], "acts": ["wpinsert", "applyalt", "wpcentre"]},
                           {"id": 1002, "cells": ["Crossing", "Dover", "15000ft", "09:55", "-00:20"], "acts": ["wpinsert", "wpdelete", "applyalt", "newdogleg", "wpcentre"]}])
                } else { json!([]) };
                json!({"name": n, "columns": c, "rows": rows})
            }).collect();
            json!({"side": if raf { "raf" } else { "lw" }, "title": "Route", "date": "24 August 1940", "open": true, "filters": [], "tab": 1,
                "intro": "Open shows the waypoint's own settings. The other buttons change the route at the chosen waypoint.",
                "actions": [{"key": "wpinsert", "label": "Insert after"}, {"key": "wpdelete", "label": "Delete"}, {"key": "applyalt", "label": "Apply this altitude to the whole route"}, {"key": "newdogleg", "label": "New dog-leg"}, {"key": "wpcentre", "label": "Centre on the map"}],
                "tabs": tabs})
        }
        "diary" => json!({"side": "raf", "title": "Squadron diary", "date": "15 August 1940", "open": false,
            "intro": "Group and Squadron choose the unit. Up and Down choose a sortie; its details are beside the list.",
            "filters": [filt("group", "Group", 1, &["10 Group", "11 Group", "12 Group", "13 Group", "All but 13", "All"]), filt("squadron", "Squadron", 0, &["32 Squadron", "56 Squadron", "74 Squadron"])],
            "tabs": [{"name": "", "columns": cols(&[("date", "Date", false), ("size", "Size", true), ("to", "T/O", false), ("mission", "Mission", false), ("target", "Target", false), ("tally", "Tally", false)]),
                "rows": [{"id": 1, "cells": ["15 August 1940", "12", "11:05", "Intercept", "-", "+3 -1"], "detail": ["15 August 1940, Intercept", "Over Dover Alt: 15000 ft", "Raid broken up", "Launched: Hurricanes 12/12, Spitfires 0, total 12", "Damaged 2, destroyed 1, aircrew lost 0", "Seen / claims: Bf 109 8 1/3, Do 17 12 2/5"]},
                         {"id": 2, "cells": ["14 August 1940", "9", "16:40", "Patrol", "-", "+0 -0"], "detail": ["14 August 1940, Patrol", "No contact"]}]}]}),
        "tote" => json!({"side": "raf", "title": "Tote board: Biggin Hill", "date": "15 August 1940", "open": false,
            "intro": "The sector's squadrons as the operations room's board shows them.",
            "tabs": [{"name": "", "columns": cols(&[("squadron", "Squadron", false), ("aircraft", "Aircraft", true), ("pilots", "Pilots", true), ("state", "Readiness", false), ("ready", "Can fly", true)]),
                "rows": [{"id": 1, "cells": ["32 Squadron", "14", "18", "Readiness", "12"]}, {"id": 2, "cells": ["79 Squadron", "9", "12", "Airborne", "0"]}]}]}),
        "task" => json!({"side": "raf", "title": "Task", "date": "15 August 1940", "editable": true,
            "intro": "The flight's numbers and tactics; changes count at once.", "buttons": [{"key": "units"}],
            "sections": [
                {"title": "Summary", "rows": [
                    {"label": "Mission", "kind": "info", "text": "Intercept: Raid H101"},
                    {"key": "type", "label": "Aircraft", "kind": "choice", "value": 2, "options": ["Spitfires", "Hurricanes", "Mixed"]},
                    {"key": "size", "label": "Size", "kind": "choice", "value": 3, "options": ["1 Aircraft", "1 Flight", "2 Flights", "1 Squadron", "2 Squadrons"]}]},
                {"title": "Hurricanes", "rows": [
                    {"key": "hurr_target", "label": "Preferred target", "kind": "choice", "value": 1, "options": ["Free", "Bombers", "Fighters"]},
                    {"label": "56", "kind": "info", "text": "Raid H101, Readiness"}]}]}),
        "textentry" => json!({"side": "raf", "title": "Pilot name", "date": "15 August 1940", "editable": true,
            "intro": "A or Enter starts typing; Enter or A again sets the name.",
            "sections": [{"title": "Log Book", "rows": [{"key": "name", "label": "Name", "kind": "text", "value": "Ann", "max": 19}]}]}),
        "seats" => {
            let r = |id: i64, side: &str, unit: &str, ac: &str, seat: &str, pilot: &str, acts: &[&str]| json!({"id": id, "cells": [side, unit, ac, "Free fighter sweep", seat, pilot], "acts": acts});
            json!({"side": "raf", "title": "Seats in this quick mission", "date": "", "open": false,
                "intro": "Your seat: Squadron 1, Leader (RAF). Take any free seat, on either side. Press Fly when every player has a seat.",
                "actions": [{"key": "take", "label": "Take this seat"}, {"key": "leave", "label": "Leave this seat"}], "buttons": [{"key": "flynow"}],
                "tabs": [{"name": "Seats", "columns": cols(&[("side", "Side", false), ("unit", "Unit", false), ("aircraft", "Aircraft", false), ("duty", "Duty", false), ("seat", "Seat", false), ("pilot", "Pilot", false)]),
                          "rows": [r(0, "RAF", "Squadron 1", "Spitfire IA", "Leader", "You (Ann)", &["leave"]), r(1, "RAF", "Squadron 1", "Spitfire IA", "No. 2", "Bob", &[]),
                                   r(2, "RAF", "Squadron 1", "Spitfire IA", "No. 3", "free", &["take"]), r(3, "Luftwaffe", "Gruppe 1", "ME 109 E4", "Leader", "Cy", &[]),
                                   r(4, "Luftwaffe", "Gruppe 1", "ME 109 E4", "No. 2", "free", &["take"])]}]})
        }
        "seatsroom" => {
            let r = |id: i64, side: &str, unit: &str, ac: &str, call: &str, seat: &str, pilot: &str, acts: &[&str]| json!({"id": id, "cells": [side, unit, ac, "Patrol", call, seat, pilot], "acts": acts});
            let p = |id: i64, who: &str, side: &str, seat: &str, state: &str| json!({"id": id, "cells": [who, side, seat, state], "acts": []});
            json!({"side": "raf", "title": "Seats in this quick mission", "date": "", "open": false,
                "intro": "Your seat: 1(Can) Squadron, Leader (RAF). Take any free seat, on either side. Press Fly when every player has a seat (the Players tab says who is ready).",
                "actions": [{"key": "take", "label": "Take this seat"}, {"key": "leave", "label": "Leave this seat"}],
                "buttons": [{"key": "flynow"}, {"key": "chat"}, {"key": "mine"}, {"key": "unassign"}, {"key": "leavegame"}],
                "tabs": [{"name": "Seats", "columns": cols(&[("side", "Side", false), ("unit", "Unit", false), ("aircraft", "Aircraft", false), ("duty", "Duty", false), ("callsign", "Callsign", false), ("seat", "Seat", false), ("pilot", "Pilot", false)]),
                          "rows": [r(0, "RAF", "1(Can) Squadron", "Hurricane 1A", "Hawk", "Leader", "You (Ann)", &["leave"]), r(1, "RAF", "1(Can) Squadron", "Hurricane 1A", "Hawk", "No. 2", "Bob", &[]),
                                   r(2, "RAF", "17 Squadron", "Hurricane 1A", "Mason", "Leader", "free", &["take"]), r(3, "Luftwaffe", "J3/I", "ME 109 E4", "-", "Leader", "free", &["take"])]},
                         {"name": "Players", "columns": cols(&[("player", "Player", false), ("side", "Side", false), ("seat", "Seat", false), ("state", "Ready?", false)]),
                          "rows": [p(1000, "Ann (you), host", "RAF", "1(Can) Squadron, Leader", "ready"), p(1001, "Bob", "RAF", "1(Can) Squadron, No. 2", "choosing a seat"), p(1100, "Cy", "-", "-", "not in the game yet")]},
                         {"name": "Chat", "columns": cols(&[("from", "From", false), ("text", "Message", false)]),
                          "rows": [{"id": 2000, "cells": ["Bob", "Ready in a minute"], "acts": []}]}]})
        }
        "taskunits" => json!({"side": "raf", "title": "Task: units", "date": "15 August 1940", "open": false,
            "intro": "Pick chooses the unit for the row; Choose the target, its target.",
            "actions": [{"key": "pick", "label": "Pick"}, {"key": "picktarget", "label": "Choose the target"}],
            "tabs": [{"name": "Hurricanes", "columns": cols(&[("c0", "Unit", false), ("c1", "Target", false), ("c2", "Status", false)]),
                      "rows": [{"id": 1, "cells": ["56", "Raid H101", "Readiness"], "acts": ["pick", "picktarget"]}, {"id": 2, "cells": ["Next available", "", ""], "acts": ["pick"]}]},
                     {"name": "Spitfires", "columns": cols(&[("c0", "Unit", false), ("c1", "Target", false), ("c2", "Status", false)]),
                      "rows": [{"id": 1001, "cells": ["Next available", "", ""]}]}]}),
        "squadrondetails" => json!({"side": "raf", "title": "32 Squadron", "date": "15 August 1940", "editable": true,
            "intro": "Left and Right change the orders. Close goes back to the list.",
            "buttons": [{"key": "sqdiary"}, {"key": "airfield"}],
            "sections": [
                {"title": "Squadron", "rows": [
                    {"key": "leader", "label": "Leader", "kind": "info", "text": "Sqn Ldr J. Worrall, morale high"},
                    {"key": "morale", "label": "Squadron morale", "kind": "info", "text": "Good"},
                    {"key": "aircraft", "label": "Aircraft", "kind": "info", "text": "Hurricane, 14 ready (17 with repairs)"},
                    {"key": "base", "label": "Base", "kind": "info", "text": "Hawkinge"},
                    {"key": "pilots", "label": "Pilots", "kind": "info", "text": "18 pilots, category A"}]},
                {"title": "Orders", "rows": [
                    {"label": "Current readiness", "kind": "info", "text": "Readiness (5 minutes)"},
                    {"key": "readiness", "label": "Readiness", "kind": "choice", "value": 0, "options": ["No order", "Released", "Ready in 30 minutes", "Readiness (5 minutes)", "Standby (2 minutes)"]},
                    {"key": "group", "label": "Move to group", "kind": "choice", "value": 1, "options": ["10 Group", "11 Group", "12 Group", "13 Group"]},
                    {"key": "move", "label": "Move to airfield", "kind": "choice", "value": 0, "options": ["Select airfield", "Hawkinge", "Lympne", "Manston"]}]}]}),
        "unitpick" => json!({"side": "raf", "title": "Pick a squadron", "date": "15 August 1940", "open": true,
            "intro": "Choose the squadron for the task. Esc or Cancel keeps the one it has.",
            "tabs": [{"name": "", "columns": cols(&[("unit", "Squadron", false), ("aircraft", "Aircraft", false), ("base", "Base", false), ("state", "State", false), ("ready", "Ready", true)]),
                "rows": [{"id": 1, "cells": ["56 Squadron", "Hurricane", "North Weald", "Readiness", "12"]}, {"id": 2, "cells": ["151 Squadron", "Hurricane", "North Weald", "Released", "9"]},
                         {"id": 3, "cells": ["74 Squadron", "Spitfire", "Hornchurch", "Standby", "14"]}]}]}),
        "targetpick" => json!({"side": "lw", "title": "Pick a target", "date": "24 August 1940", "open": true, "tab": 0,
            "intro": "Choose the target (a click on the map chooses one too), then the part of it on the second page. Esc or Cancel keeps the old target.",
            "tabs": [{"name": "Targets", "columns": cols(&[("target", "Target", false), ("type", "Type", false), ("status", "Status", false)]),
                      "rows": [{"id": 1, "cells": ["Manston AF", "Fighter", "Light Damage"]}, {"id": 2, "cells": ["Dover CH", "RDF", "Undamaged"]}, {"id": 3, "cells": ["Tilbury Docks", "Docks", "Undamaged"]}]},
                     {"name": "Parts of the target", "columns": cols(&[("part", "Part", false), ("status", "Status", false)]),
                      "rows": [{"id": 101, "cells": ["Runway East", "Alive"]}, {"id": 102, "cells": ["Hangar North", "Damaged"]}]}]}),
        _ => return None,
    })
}
