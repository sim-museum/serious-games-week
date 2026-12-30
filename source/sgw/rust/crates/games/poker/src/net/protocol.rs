// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::pystats::float_repr;
use serde_json::{Map, Value, json};

pub use super::sha::sha256_hex;

pub const DEFAULT_PORT: u16 = 7778;
pub const HEARTBEAT_INTERVAL_MS: u64 = 5000;
pub const CONNECTION_TIMEOUT_MS: u64 = 10000;
pub const MAX_NAME_LEN: usize = 12;

pub fn password_hash(password: &str) -> String {
    let p = password.trim();
    if p.is_empty() { String::new() } else { sha256_hex(p.as_bytes()) }
}

pub const TYPES: [&str; 34] = [
    "CONNECT_REQUEST", "CONNECT_ACCEPT", "CONNECT_REJECT", "DISCONNECT", "HEARTBEAT", "HEARTBEAT_ACK", "SEAT_LIST",
    "SEAT_REQUEST", "SEAT_CONFIRM", "SEAT_TAKEN", "PLAYER_JOINED", "PLAYER_LEFT", "GAME_START", "HAND_START",
    "HAND_END", "HOLE_CARDS", "COMMUNITY_CARDS", "ACTION_REQUEST", "PLAYER_ACTION", "ACTION_BROADCAST", "POT_UPDATE",
    "STACK_UPDATE", "BUTTON_MOVE", "BLINDS_POSTED", "ACTIVE_PLAYER", "FEATURE_TOGGLE", "TOM_ADVICE", "HAND_ANALYSIS",
    "ALL_HOLE_CARDS", "BOARD_SNAPSHOT", "HAND_INTERPRETATION", "CHAT_MESSAGE", "NEW_HAND_VOTE", "NEW_HAND_VOTES",
];

pub const EXTRA_TYPES: [&str; 11] = ["GOD_MODE_SEATS", "GOD_FIGURES", "PLAYER_COLOUR", "PLAYER_COLOURS", "WAITING_ROOM", "NEW_GAME", "SEAT_NAMES", "AUTH_CHALLENGE", "AIDS_RULE", "REBUY_OFFER", "REBUY"];

pub fn make_rebuy_offer(amount: i64, seconds: i64) -> Msg {
    Msg::new("REBUY_OFFER", obj(vec![("amount", json!(amount)), ("seconds", json!(seconds))]))
}

pub fn make_rebuy(amount: i64) -> Msg {
    Msg::new("REBUY", obj(vec![("amount", json!(amount))]))
}

pub fn make_aids_rule(off: bool) -> Msg {
    Msg::new("AIDS_RULE", obj(vec![("off", json!(off))]))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Msg {
    pub ty: String,
    pub payload: Map<String, Value>,
    pub sequence: Value,
}

fn obj(pairs: Vec<(&str, Value)>) -> Map<String, Value> {
    pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

pub fn dumps(v: &Value) -> String {
    let mut o = String::new();
    write(&mut o, v);
    o
}

fn write(o: &mut String, v: &Value) {
    match v {
        Value::Null => o.push_str("null"),
        Value::Bool(b) => o.push_str(if *b { "true" } else { "false" }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                o.push_str(&i.to_string());
            } else if let Some(u) = n.as_u64() {
                o.push_str(&u.to_string());
            } else {
                let f = n.as_f64().unwrap();
                o.push_str(&float_repr(f));
            }
        }
        Value::String(s) => o.push_str(&crate::logic::json_str(s)),
        Value::Array(a) => {
            o.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    o.push_str(", ");
                }
                write(o, x);
            }
            o.push(']');
        }
        Value::Object(m) => {
            o.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    o.push_str(", ");
                }
                o.push_str(&crate::logic::json_str(k));
                o.push_str(": ");
                write(o, x);
            }
            o.push('}');
        }
    }
}

impl Msg {
    pub fn new(ty: &str, payload: Map<String, Value>) -> Msg {
        Msg { ty: ty.to_string(), payload, sequence: json!(0) }
    }
    pub fn to_json(&self) -> String {
        let mut m = Map::new();
        m.insert("type".into(), json!(self.ty));
        m.insert("payload".into(), Value::Object(self.payload.clone()));
        m.insert("sequence".into(), self.sequence.clone());
        dumps(&Value::Object(m)) + "\n"
    }
    pub fn from_json(line: &str) -> Option<Msg> {
        let v: Value = serde_json::from_str(line.trim()).ok()?;
        let ty = v.get("type")?.as_str()?;
        if !TYPES.contains(&ty) && !EXTRA_TYPES.contains(&ty) {
            return None;
        }
        let payload = match v.get("payload") {
            None => Map::new(),
            Some(Value::Object(m)) => m.clone(),
            Some(_) => return None,
        };
        let sequence = v.get("sequence").cloned().unwrap_or(json!(0));
        Some(Msg { ty: ty.to_string(), payload, sequence })
    }
    pub fn str(&self, key: &str) -> Option<&str> {
        self.payload.get(key).and_then(Value::as_str)
    }
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.payload.get(key)
    }
    pub fn int(&self, key: &str, default: i64) -> i64 {
        self.payload.get(key).and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f as i64))).unwrap_or(default)
    }
}

pub fn make_connect_request(player_name: &str, app_version: &str, pw: &str) -> Msg {
    Msg::new("CONNECT_REQUEST", obj(vec![("player_name", json!(player_name)), ("app_version", json!(app_version)), ("pw", json!(pw))]))
}
pub fn make_connect_request_auth(player_name: &str, app_version: &str, auth: &str) -> Msg {
    let mut m = make_connect_request(player_name, app_version, "");
    m.payload.insert("auth".into(), json!(auth));
    m
}
pub fn make_auth_challenge(challenge: &str) -> Msg {
    Msg::new("AUTH_CHALLENGE", obj(vec![("challenge", json!(challenge))]))
}
pub fn make_connect_accept(client_id: &str, server_name: &str) -> Msg {
    Msg::new("CONNECT_ACCEPT", obj(vec![("client_id", json!(client_id)), ("server_name", json!(server_name))]))
}
pub fn make_connect_reject(reason: &str, code: &str) -> Msg {
    Msg::new("CONNECT_REJECT", obj(vec![("reason", json!(reason)), ("code", json!(code))]))
}
pub fn make_hand_analysis(analyses: Vec<Value>, hand_number: i64) -> Msg {
    Msg::new("HAND_ANALYSIS", obj(vec![("analyses", Value::Array(analyses)), ("hand_number", json!(hand_number))]))
}
pub fn make_tom_advice(advice: &str, notation: &str, for_seat: i64) -> Msg {
    Msg::new("TOM_ADVICE", obj(vec![("advice", json!(advice)), ("notation", json!(notation)), ("for_seat", json!(for_seat))]))
}
pub fn make_seat_list(seats: &[(usize, Option<String>)]) -> Msg {
    let m: Map<String, Value> = seats.iter().map(|(k, v)| (k.to_string(), v.as_ref().map(|s| json!(s)).unwrap_or(Value::Null))).collect();
    Msg::new("SEAT_LIST", obj(vec![("seats", Value::Object(m))]))
}
pub fn make_seat_request(seat_index: i64) -> Msg {
    Msg::new("SEAT_REQUEST", obj(vec![("seat_index", json!(seat_index))]))
}
pub fn make_seat_confirm(seat_index: i64) -> Msg {
    Msg::new("SEAT_CONFIRM", obj(vec![("seat_index", json!(seat_index))]))
}
pub fn make_hole_cards(cards: &[String]) -> Msg {
    Msg::new("HOLE_CARDS", obj(vec![("cards", json!(cards))]))
}
pub fn make_community_cards(cards: &[String], street: &str) -> Msg {
    Msg::new("COMMUNITY_CARDS", obj(vec![("cards", json!(cards)), ("street", json!(street))]))
}
pub fn make_action_request(seat_index: i64, valid_actions: &[&str], to_call: Value, min_raise: Value, max_raise: Value, pot: Value) -> Msg {
    Msg::new(
        "ACTION_REQUEST",
        obj(vec![
            ("seat_index", json!(seat_index)),
            ("valid_actions", json!(valid_actions)),
            ("to_call", to_call),
            ("min_raise", min_raise),
            ("max_raise", max_raise),
            ("pot", pot),
            ("timeout_seconds", json!(30)),
        ]),
    )
}
pub fn make_player_action(action: &str, amount: Value) -> Msg {
    Msg::new("PLAYER_ACTION", obj(vec![("action", json!(action)), ("amount", amount)]))
}
pub fn make_action_broadcast(seat_index: i64, player_name: &str, action: &str, amount: Value, pot: Value) -> Msg {
    Msg::new(
        "ACTION_BROADCAST",
        obj(vec![("seat_index", json!(seat_index)), ("player_name", json!(player_name)), ("action", json!(action)), ("amount", amount), ("pot", pot)]),
    )
}
fn stacks_obj(stacks: &[(usize, i64)]) -> Value {
    Value::Object(stacks.iter().map(|(k, v)| (k.to_string(), json!(v))).collect())
}
pub fn make_hand_start(hand_number: i64, button_seat: i64, blinds: (i64, i64), stacks: &[(usize, i64)]) -> Msg {
    Msg::new(
        "HAND_START",
        obj(vec![
            ("hand_number", json!(hand_number)),
            ("button_seat", json!(button_seat)),
            ("small_blind", json!(blinds.0)),
            ("big_blind", json!(blinds.1)),
            ("stacks", stacks_obj(stacks)),
        ]),
    )
}
pub fn make_hand_end(winners: &[usize], pot: i64, shown_hands: &[(usize, Vec<String>)], hand_summary: Option<Value>) -> Msg {
    let shown: Map<String, Value> = shown_hands.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
    let mut p = obj(vec![("winners", json!(winners)), ("pot", json!(pot)), ("shown_hands", Value::Object(shown))]);
    if let Some(s) = hand_summary {
        if s.as_object().map(|o| !o.is_empty()).unwrap_or(!s.is_null()) {
            p.insert("hand_summary".into(), s);
        }
    }
    Msg::new("HAND_END", p)
}
pub fn make_stack_update(stacks: &[(usize, i64)]) -> Msg {
    Msg::new("STACK_UPDATE", obj(vec![("stacks", stacks_obj(stacks))]))
}
pub fn make_heartbeat() -> Msg {
    Msg::new("HEARTBEAT", Map::new())
}
pub fn make_heartbeat_ack() -> Msg {
    Msg::new("HEARTBEAT_ACK", Map::new())
}
pub fn make_all_hole_cards(cards_by_seat: &[(usize, Vec<String>)]) -> Msg {
    let m: Map<String, Value> = cards_by_seat.iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
    Msg::new("ALL_HOLE_CARDS", obj(vec![("cards_by_seat", Value::Object(m))]))
}
pub fn make_board_snapshot(street: &str, street_idx: i64, board: &[String], action_log: &[String]) -> Msg {
    Msg::new("BOARD_SNAPSHOT", obj(vec![("street", json!(street)), ("street_idx", json!(street_idx)), ("board", json!(board)), ("action_log", json!(action_log))]))
}
pub fn make_hand_interpretation(text: &str, hand_number: i64, assists_used: Value) -> Msg {
    Msg::new("HAND_INTERPRETATION", obj(vec![("text", json!(text)), ("hand_number", json!(hand_number)), ("assists_used", assists_used)]))
}
pub fn make_chat_message(sender: &str, text: &str) -> Msg {
    Msg::new("CHAT_MESSAGE", obj(vec![("sender", json!(sender)), ("text", json!(text))]))
}
pub fn make_active_player(seat: i64) -> Msg {
    Msg::new("ACTIVE_PLAYER", obj(vec![("seat", json!(seat))]))
}
pub fn make_feature_toggle(player_name: &str, features: Value) -> Msg {
    Msg::new("FEATURE_TOGGLE", obj(vec![("player_name", json!(player_name)), ("features", features)]))
}
pub fn make_new_hand_votes(ready: &[String], waiting: &[String]) -> Msg {
    Msg::new("NEW_HAND_VOTES", obj(vec![("ready", json!(ready)), ("waiting", json!(waiting))]))
}
pub fn make_new_hand_vote() -> Msg {
    Msg::new("NEW_HAND_VOTE", Map::new())
}
pub fn make_disconnect() -> Msg {
    Msg::new("DISCONNECT", Map::new())
}
pub fn make_player_left(name: &str) -> Msg {
    Msg::new("PLAYER_LEFT", obj(vec![("player_name", json!(name))]))
}
pub fn make_seat_taken(seat_index: i64, reason: &str) -> Msg {
    Msg::new("SEAT_TAKEN", obj(vec![("seat_index", json!(seat_index)), ("reason", json!(reason))]))
}

pub fn make_new_game(hand_number: i64, blinds: (i64, i64), stacks: &[(usize, i64)]) -> Msg {
    Msg::new(
        "NEW_GAME",
        obj(vec![("hand_number", json!(hand_number)), ("small_blind", json!(blinds.0)), ("big_blind", json!(blinds.1)), ("stacks", stacks_obj(stacks))]),
    )
}

pub fn make_seat_names(names: &[String]) -> Msg {
    Msg::new("SEAT_NAMES", obj(vec![("names", json!(names))]))
}

pub fn make_player_colour(key: &str) -> Msg {
    Msg::new("PLAYER_COLOUR", obj(vec![("pc", json!(key))]))
}

pub fn make_player_colours(colours: &std::collections::BTreeMap<usize, String>) -> Msg {
    let seats: Vec<usize> = colours.keys().copied().collect();
    let keys: Vec<&String> = colours.values().collect();
    Msg::new("PLAYER_COLOURS", obj(vec![("seats", json!(seats)), ("colours", json!(keys))]))
}

pub fn parse_player_colours(m: &Msg) -> std::collections::BTreeMap<usize, String> {
    let seats = m.get("seats").and_then(Value::as_array).cloned().unwrap_or_default();
    let keys = m.get("colours").and_then(Value::as_array).cloned().unwrap_or_default();
    seats.iter().zip(keys.iter()).filter_map(|(s, k)| Some((s.as_u64()? as usize, k.as_str()?.chars().take(12).collect()))).collect()
}

pub fn make_god_mode_seats(seats: &[usize], names: &[String]) -> Msg {
    Msg::new("GOD_MODE_SEATS", obj(vec![("seats", json!(seats)), ("names", json!(names))]))
}

fn opt(v: Option<f64>) -> Value {
    v.map(|x| json!(x)).unwrap_or(Value::Null)
}

pub fn make_god_figures(f: &crate::window::GodFigures) -> Msg {
    Msg::new(
        "GOD_FIGURES",
        obj(vec![
            ("seat", json!(f.seat)),
            ("hand_number", json!(f.hand_number)),
            ("true_equity", opt(f.true_eq)),
            ("thinks", opt(f.thinks)),
            ("pot_odds", json!(f.pot_odds)),
            ("price", json!(f.price)),
            ("active", json!(f.active)),
        ]),
    )
}

pub fn parse_god_figures(m: &Msg) -> Option<crate::window::GodFigures> {
    if m.ty != "GOD_FIGURES" {
        return None;
    }
    let f = |k: &str| m.get(k).and_then(Value::as_f64);
    Some(crate::window::GodFigures {
        seat: m.get("seat").and_then(Value::as_u64)? as usize,
        hand_number: m.int("hand_number", 0),
        true_eq: f("true_equity"),
        thinks: f("thinks"),
        pot_odds: f("pot_odds").unwrap_or(0.0),
        price: m.str("price").unwrap_or("").to_string(),
        active: m.get("active").and_then(Value::as_bool).unwrap_or(false),
    })
}
