// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::json::dumps;
use serde_json::{Value, json};
use std::path::PathBuf;

pub const KEYBOARD: &str = "keyboard";

#[derive(Clone, Debug, PartialEq)]
pub struct Rules {
    pub game: String,
    pub title: String,
    pub seat_names: Vec<String>,
    pub port: i64,
    pub max_here: usize,
    pub layout: String,
    pub ai_ok: bool,
    pub min_humans: usize,
    pub max_screens_shared: usize,
    pub one_device_per_seat: bool,
    pub names_required: bool,
    pub controllers: bool,
    pub host_seat_fixed: bool,
    pub computer_count: bool,
    pub watchers: bool,
    pub watch_join: bool,
    pub host_watch: bool,
}

impl Rules {
    pub fn new(game: &str, title: &str, seat_names: &[&str], port: i64) -> Rules {
        Rules { game: game.into(), title: title.into(), seat_names: seat_names.iter().map(|s| s.to_string()).collect(), port, max_here: 4, layout: "own_screen".into(), ai_ok: true, min_humans: 1, max_screens_shared: 2, one_device_per_seat: false, names_required: false, controllers: false, host_seat_fixed: false, computer_count: false, watchers: false, watch_join: false, host_watch: false }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Seat {
    pub index: i64,
    pub kind: String,
    pub device: String,
    pub screen: i64,
    pub name: String,
    pub sound: String,
    pub colour: String,
}

impl Seat {
    pub fn new(index: i64) -> Seat {
        Seat { index, kind: "ai".into(), device: String::new(), screen: 0, name: String::new(), sound: String::new(), colour: String::new() }
    }

    pub fn with(index: i64, kind: &str, device: &str, screen: i64) -> Seat {
        Seat { index, kind: kind.into(), device: device.into(), screen, name: String::new(), sound: String::new(), colour: String::new() }
    }

    pub fn to_json(&self) -> Value {
        let mut v = json!({"index": self.index, "kind": self.kind, "device": self.device, "screen": self.screen, "name": self.name});
        if !self.sound.is_empty() {
            v["sound"] = json!(self.sound);
        }
        if !self.colour.is_empty() {
            v["colour"] = json!(self.colour);
        }
        v
    }

    fn from_json(v: &Value) -> Result<Seat, String> {
        let m = v.as_object().ok_or("seat is not an object")?;
        let mut s = Seat::new(m.get("index").and_then(Value::as_i64).ok_or("seat needs an integer index")?);
        for (k, x) in m {
            match k.as_str() {
                "index" => {}
                "kind" => s.kind = x.as_str().ok_or("kind")?.into(),
                "device" => s.device = x.as_str().ok_or("device")?.into(),
                "screen" => s.screen = x.as_i64().ok_or("screen")?,
                "name" => s.name = x.as_str().ok_or("name")?.into(),
                "sound" => s.sound = x.as_str().ok_or("sound")?.into(),
                "colour" => s.colour = current_colour(x.as_str().ok_or("colour")?).into(),
                _ => return Err(format!("unexpected seat key {k}")),
            }
        }
        Ok(s)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub game: String,
    pub mode: String,
    pub seats: Vec<Seat>,
    pub address: String,
    pub port: i64,
    pub password: String,
    pub name: String,
    pub colour: String,
    pub extra: Vec<Seat>,
    pub share_screen: bool,
    pub computers: i64,
    pub watchers: Vec<Seat>,
    pub watch: i64,
    pub watch_only: bool,
    pub host_watch: bool,
}

impl Plan {
    pub fn new(game: &str, mode: &str, seats: Vec<Seat>) -> Plan {
        Plan { game: game.into(), mode: mode.into(), seats, address: String::new(), port: 0, password: String::new(), name: String::new(), colour: String::new(), extra: vec![], share_screen: false, computers: -1, watchers: vec![], watch: 0, watch_only: false, host_watch: false }
    }

    pub fn add_local(&mut self, device: &str, screen: i64, name: &str, colour: &str) -> Option<i64> {
        let mut s = Seat::with(-1, "here", device, screen);
        s.name = name.to_string();
        s.colour = colour.to_string();
        if self.mode == "join" {
            self.extra.push(s);
            return Some(-1);
        }
        let k = self.seats.iter().position(|x| x.kind == "net")?;
        s.index = self.seats[k].index;
        self.seats[k] = s;
        Some(self.seats[k].index)
    }

    pub fn here(&self) -> Vec<&Seat> {
        self.seats.iter().filter(|s| s.kind == "here").collect()
    }

    pub fn main_seat(&self) -> Option<&Seat> {
        let here = self.here();
        if let Some(s) = here.iter().find(|s| s.device == KEYBOARD) {
            return Some(s);
        }
        if let Some(s) = here.iter().find(|s| s.screen == 0) {
            return Some(s);
        }
        here.first().copied()
    }

    pub fn window_seats(&self) -> Vec<&Seat> {
        let Some(main) = self.main_seat() else { return vec![] };
        self.here().into_iter().filter(|s| std::ptr::eq(*s, main) || s.screen == main.screen).collect()
    }

    pub fn child_seats(&self) -> Vec<&Seat> {
        if self.share_screen {
            return vec![];
        }
        let main = self.main_seat();
        self.here().into_iter().filter(|s| main.map_or(false, |m| s.screen != m.screen)).collect()
    }

    pub fn humans(&self) -> Vec<&Seat> {
        self.seats.iter().filter(|s| s.kind == "here" || s.kind == "net").collect()
    }

    pub fn spare_computers(&self) -> Vec<usize> {
        let ai: Vec<usize> = (0..self.seats.len()).filter(|&i| self.seats[i].kind == "ai").collect();
        if self.computers < 0 || self.computers as usize >= ai.len() {
            return vec![];
        }
        ai[self.computers as usize..].to_vec()
    }

    pub fn seated(&self) -> Plan {
        let spare = self.spare_computers();
        let mut p = self.clone();
        p.seats = self.seats.iter().enumerate().filter(|(i, _)| !spare.contains(i)).map(|(_, s)| s.clone()).collect();
        for (i, s) in p.seats.iter_mut().enumerate() {
            s.index = i as i64;
        }
        p.computers = -1;
        p
    }

    pub fn to_value(&self) -> Value {
        let mut v = json!({"game": self.game, "mode": self.mode, "seats": self.seats.iter().map(Seat::to_json).collect::<Vec<_>>(),
            "address": self.address, "port": self.port, "password": self.password, "name": self.name,
            "extra": self.extra.iter().map(Seat::to_json).collect::<Vec<_>>()});
        if self.share_screen {
            v["share_screen"] = json!(true);
        }
        if !self.colour.is_empty() {
            v["colour"] = json!(self.colour);
        }
        if self.computers >= 0 {
            v["computers"] = json!(self.computers);
        }
        if !self.watchers.is_empty() {
            v["watchers"] = json!(self.watchers.iter().map(Seat::to_json).collect::<Vec<_>>());
        }
        if self.watch > 0 {
            v["watch"] = json!(self.watch);
        }
        if self.watch_only {
            v["watch_only"] = json!(true);
        }
        if self.host_watch {
            v["host_watch"] = json!(true);
        }
        v
    }

    pub fn for_rules(mut self, rules: &Rules) -> Plan {
        if !(rules.host_watch && rules.watchers) {
            self.host_watch = false;
        }
        self
    }

    pub fn to_json(&self) -> String {
        dumps(&self.to_value(), Some(1))
    }

    pub fn from_json(text: &str) -> Result<Plan, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let m = v.as_object().ok_or("a plan is a JSON object")?;
        let mut p = Plan::new("", "local", vec![]);
        let mut has_game = false;
        for (k, x) in m {
            match k.as_str() {
                "game" => {
                    p.game = x.as_str().ok_or("game")?.into();
                    has_game = true;
                }
                "mode" => p.mode = x.as_str().ok_or("mode")?.into(),
                "seats" => p.seats = x.as_array().ok_or("seats")?.iter().map(Seat::from_json).collect::<Result<_, _>>()?,
                "address" => p.address = x.as_str().ok_or("address")?.into(),
                "port" => p.port = x.as_i64().ok_or("port")?,
                "password" => p.password = x.as_str().ok_or("password")?.into(),
                "name" => p.name = x.as_str().ok_or("name")?.into(),
                "share_screen" => p.share_screen = x.as_bool().ok_or("share_screen")?,
                "colour" => p.colour = current_colour(x.as_str().ok_or("colour")?).into(),
                "computers" => p.computers = x.as_i64().ok_or("computers")?,
                "extra" => p.extra = x.as_array().ok_or("extra")?.iter().map(Seat::from_json).collect::<Result<_, _>>()?,
                "watchers" => p.watchers = x.as_array().ok_or("watchers")?.iter().map(Seat::from_json).collect::<Result<_, _>>()?,
                "watch" => p.watch = x.as_i64().ok_or("watch")?,
                "watch_only" => p.watch_only = x.as_bool().ok_or("watch_only")?,
                "host_watch" => p.host_watch = x.as_bool().ok_or("host_watch")?,
                _ => return Err(format!("unexpected plan key {k}")),
            }
        }
        if !has_game {
            return Err("a plan needs a game".into());
        }
        Ok(p)
    }
}

pub fn default_plan(rules: &Rules) -> Plan {
    let mut seats: Vec<Seat> = (0..rules.seat_names.len() as i64).map(Seat::new).collect();
    seats[0].kind = "here".into();
    seats[0].device = KEYBOARD.into();
    if !rules.ai_ok {
        for s in seats.iter_mut().skip(1) {
            s.kind = "net".into();
        }
    }
    let mut p = Plan::new(&rules.game, "local", seats);
    p.port = rules.port;
    p
}

pub fn own_monitors(plan: &Plan, rules: &Rules) -> bool {
    rules.layout == "own_screen" || (rules.layout == "either" && !plan.share_screen)
}

pub fn shared_screens(plan: &Plan, rules: &Rules) -> bool {
    rules.layout == "shared" || (rules.layout == "either" && plan.share_screen)
}

pub fn problems(plan: &Plan, rules: &Rules, n_screens: i64, pad_paths: &[String]) -> Vec<String> {
    let mut out = vec![];
    if rules.names_required {
        out.extend(name_problems(plan, rules));
    }
    let mut here: Vec<Seat> = plan.here().into_iter().cloned().collect();
    if plan.mode == "join" {
        let mut players = vec![Seat::with(-1, "here", KEYBOARD, 0)];
        players.extend(plan.extra.iter().cloned());
        if plan.address.trim().is_empty() {
            out.push("Give the host's address (or pick a game found on the local network).".to_string());
        }
        here = players;
    }
    let devices: Vec<&str> = here.iter().map(|s| s.device.as_str()).collect();
    let count = |d: &str| devices.iter().filter(|x| **x == d).count();
    if count(KEYBOARD) > 1 {
        out.push("Only one player can have the keyboard and mouse.".to_string());
    }
    let mut seen: Vec<&str> = vec![];
    for d in devices.iter().copied().filter(|d| *d != KEYBOARD) {
        if seen.contains(&d) {
            continue;
        }
        seen.push(d);
        if count(d) > 1 {
            out.push("A pad can play one seat only.".to_string());
            break;
        }
        if !d.is_empty() && !pad_paths.iter().any(|p| p == d) {
            out.push("A pad that was chosen is not plugged in.".to_string());
            break;
        }
    }
    if here.iter().any(|s| s.device.is_empty()) {
        out.push("A player here has no keyboard or game pad: plug in a game pad, or let one player use the game pad and the other the keyboard.".to_string());
    }
    if here.len() > rules.max_here {
        out.push(match rules.max_here {
            1 => format!("Only one player can play at this computer in {}.", rules.title),
            n => format!("At most {} players can play at this computer in {}.", n, rules.title),
        });
    }
    if here.iter().any(|s| !(0..n_screens).contains(&s.screen)) {
        out.push(format!("This computer has {} monitor{}.", n_screens, if n_screens == 1 { "" } else { "s" }));
    }
    let mut screens: Vec<i64> = here.iter().map(|s| s.screen).collect();
    let all = screens.len();
    screens.sort_unstable();
    screens.dedup();
    if own_monitors(plan, rules) && screens.len() < all {
        out.push("Each player here needs a monitor of their own (their cards are private).".to_string());
    }
    if shared_screens(plan, rules) && screens.len() > rules.max_screens_shared {
        out.push(format!("{} uses one or two monitors.", rules.title));
    }
    if plan.mode == "join" {
        return out;
    }
    if here.is_empty() {
        out.push("Nobody plays at this computer: give a seat to the keyboard or a game pad.".to_string());
    }
    let nets = plan.seats.iter().filter(|s| s.kind == "net").count();
    if plan.mode == "local" && nets > 0 {
        out.push("Network seats need hosting: choose Host, or give the seat to the computer or a player here.".to_string());
    }
    if plan.mode == "host" && nets == 0 && plan.watchers.is_empty() && plan.watch <= 0 {
        out.push("Hosting: open at least one seat for a network player.".to_string());
    }
    if plan.humans().len() < rules.min_humans {
        out.push(format!("{} needs at least {} players.", rules.title, rules.min_humans));
    }
    if !rules.ai_ok && plan.seats.iter().any(|s| s.kind == "ai") {
        out.push("Every seat needs a player.".to_string());
    }
    out
}

pub const PLAYER_COLOURS: [(&str, &str, (u8, u8, u8)); 7] = [
    ("orange", "Orange", (230, 159, 0)),
    ("sky", "Sky blue", (86, 180, 233)),
    ("yellow", "Yellow", (240, 228, 66)),
    ("violet", "Violet", (145, 115, 255)),
    ("magenta", "Magenta", (190, 10, 180)),
    ("pink", "Pink", (204, 121, 167)),
    ("red", "Red", (213, 94, 0)),
];

pub const RETIRED_COLOURS: [(&str, &str); 2] = [("green", "violet"), ("white", "magenta")];

pub fn current_colour(key: &str) -> &str {
    RETIRED_COLOURS.iter().find(|r| r.0 == key).map_or(key, |r| r.1)
}

pub fn colour_rgb(key: &str) -> Option<(u8, u8, u8)> {
    let key = current_colour(key);
    PLAYER_COLOURS.iter().find(|c| c.0 == key).map(|c| c.2)
}

pub fn colour_words(key: &str) -> &'static str {
    let key = current_colour(key);
    PLAYER_COLOURS.iter().find(|c| c.0 == key).map_or("", |c| c.1)
}

pub fn players_here(plan: &Plan, rules: &Rules) -> Vec<(String, String, String)> {
    if plan.mode == "join" {
        let mut v = vec![("You".to_string(), plan.name.clone(), plan.colour.clone())];
        v.extend(plan.extra.iter().enumerate().map(|(i, s)| (format!("More player {}", i + 1), s.name.clone(), s.colour.clone())));
        return v;
    }
    plan.here().into_iter().map(|s| (seat_label(rules, s.index), s.name.clone(), s.colour.clone())).collect()
}

pub fn seat_label(rules: &Rules, index: i64) -> String {
    usize::try_from(index).ok().and_then(|i| rules.seat_names.get(i)).cloned().unwrap_or_else(|| format!("Player {}", index.max(0) + 1))
}

pub fn names_here(plan: &Plan, rules: &Rules) -> Vec<(String, String)> {
    players_here(plan, rules).into_iter().map(|(w, n, _)| (w, n)).collect()
}

pub fn colours_taken(plan: &Plan, rules: &Rules, elsewhere: &[String]) -> Vec<String> {
    let mut v: Vec<String> = players_here(plan, rules).into_iter().map(|p| p.2).filter(|c| !c.is_empty()).collect();
    v.extend(elsewhere.iter().filter(|c| !c.is_empty()).cloned());
    v.iter().map(|c| current_colour(c).to_string()).collect()
}

pub fn own_or_free_colour(mine: &str, taken: &[String]) -> String {
    let mine = current_colour(mine);
    if colour_rgb(mine).is_some() && !taken.iter().any(|t| current_colour(t) == mine) {
        return mine.to_string();
    }
    free_colour(taken).unwrap_or("").to_string()
}

pub fn free_colour(taken: &[String]) -> Option<&'static str> {
    PLAYER_COLOURS.iter().map(|c| c.0).find(|k| !taken.iter().any(|t| current_colour(t) == *k))
}

pub fn name_problems(plan: &Plan, rules: &Rules) -> Vec<String> {
    let names = names_here(plan, rules);
    let mut out = vec![];
    let blank: Vec<&str> = names.iter().filter(|(_, n)| n.trim().is_empty()).map(|(w, _)| w.as_str()).collect();
    if !blank.is_empty() {
        out.push(if blank.len() == 1 {
            format!("Type a name in the highlighted box: {} (it is shown at the top of their window).", blank[0])
        } else {
            format!("Type a name in each highlighted box: {} (each is shown at the top of that player's window).", blank.join(", "))
        });
    }
    let key = |n: &str| n.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let filled: Vec<String> = names.iter().map(|(_, n)| key(n)).filter(|n| !n.is_empty()).collect();
    if let Some(d) = filled.iter().enumerate().find(|(i, n)| filled[..*i].contains(n)).map(|(_, n)| n) {
        let shown = names.iter().find(|(_, n)| key(n) == *d).map(|(_, n)| n.trim().to_string()).unwrap_or_default();
        out.push(format!("Two players at this computer are both called \"{shown}\": give each a name of their own."));
    }
    out.extend(colour_problems(plan, rules, &[]));
    out
}

pub fn colour_problems(plan: &Plan, rules: &Rules, elsewhere: &[String]) -> Vec<String> {
    let players = players_here(plan, rules);
    let mut out = vec![];
    let none: Vec<&str> = players.iter().filter(|p| colour_rgb(&p.2).is_none()).map(|p| p.0.as_str()).collect();
    if !none.is_empty() {
        out.push(format!("Click a colour in the row of round swatches next to the name: {}.", none.join(", ")));
    }
    let chosen: Vec<&str> = players.iter().map(|p| p.2.as_str()).filter(|c| !c.is_empty()).collect();
    if let Some(d) = chosen.iter().enumerate().find(|(i, c)| chosen[..*i].contains(c)).map(|(_, c)| *c) {
        out.push(format!("Two players at this computer chose {}: each needs a colour of their own.", colour_words(d).to_lowercase()));
    }
    if let Some(c) = chosen.iter().find(|c| elsewhere.iter().any(|e| e == *c)) {
        out.push(format!("{} is taken by a player at the host: choose another colour.", colour_words(c)));
    }
    out
}

pub fn require_names(mut rules: Rules) -> Rules {
    rules.names_required = true;
    rules
}

pub fn window_label(name: &str, seat: &str) -> String {
    match (name.trim(), seat.trim()) {
        ("", s) => s.to_string(),
        (n, "") => n.to_string(),
        (n, s) => format!("{n}: {s}"),
    }
}

pub fn plan_from_text(text: &str) -> Option<Plan> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let body = if text.starts_with('{') { Ok(text.to_string()) } else { std::fs::read_to_string(text) };
    match body.map_err(|e| e.to_string()).and_then(|b| Plan::from_json(&b)) {
        Ok(p) => Some(p),
        Err(_) => {
            println!("[sgwplay] SGW_PLAN is not a plan");
            None
        }
    }
}

pub fn plan_from_env() -> Option<Plan> {
    plan_from_text(&std::env::var("SGW_PLAN").unwrap_or_default())
}

pub fn plan_path(game: &str) -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config/sgw").join(format!("lobby_{game}.json"))
}

pub fn load(rules: &Rules) -> Plan {
    if let Ok(t) = std::fs::read_to_string(plan_path(&rules.game)) {
        if let Ok(p) = Plan::from_json(&t) {
            if p.seats.len() == rules.seat_names.len() {
                return p.for_rules(rules);
            }
        }
    }
    default_plan(rules)
}

pub fn save(plan: &Plan) {
    if std::env::var("SGW_CHILD").map_or(false, |v| !v.is_empty()) {
        return;
    }
    let mut keep = plan.clone();
    keep.password.clear();
    let p = plan_path(&plan.game);
    let _ = (|| -> std::io::Result<()> {
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(&p, keep.to_json())
    })();
}
