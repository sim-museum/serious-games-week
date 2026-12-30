// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cards::Card;
use crate::game::{Player, BLIND_LEVELS, STARTING_STACK};
use crate::pystats::float_repr;
use crate::window::{Need, Window};
use serde_json::{Map, Value, json};

pub const SAVE_VERSION: i64 = 1;

pub fn dumps_indent2(v: &Value) -> String {
    let mut o = String::new();
    write(&mut o, v, 0);
    o
}

fn write(o: &mut String, v: &Value, level: usize) {
    let pad = |o: &mut String, l: usize| {
        o.push('\n');
        o.push_str(&"  ".repeat(l));
    };
    match v {
        Value::Array(a) if !a.is_empty() => {
            o.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                pad(o, level + 1);
                write(o, x, level + 1);
            }
            pad(o, level);
            o.push(']');
        }
        Value::Object(m) if !m.is_empty() => {
            o.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                pad(o, level + 1);
                o.push_str(&crate::logic::json_str(k));
                o.push_str(": ");
                write(o, x, level + 1);
            }
            pad(o, level);
            o.push('}');
        }
        Value::Number(n) if n.as_i64().is_none() && n.as_u64().is_none() => o.push_str(&float_repr(n.as_f64().unwrap())),
        other => o.push_str(&crate::net::protocol::dumps(other)),
    }
}

fn cards(c: &[Card]) -> Value {
    json!(c.iter().map(|x| x.to_string()).collect::<Vec<_>>())
}

pub fn build(w: &Window, hands: &[Value], saved_at: &str) -> Value {
    let g = &w.g;
    let mut m = Map::new();
    m.insert("hands".into(), Value::Array(hands.to_vec()));
    m.insert("pokerIQ_save_version".into(), json!(SAVE_VERSION));
    m.insert("saved_at".into(), json!(saved_at));
    let players: Vec<Value> = g
        .players
        .iter()
        .map(|p| {
            json!({"name": p.name, "style": p.style, "stack": p.stack, "hand": cards(&p.hand), "active": p.active,
                   "bet_in_round": p.bet_in_round, "actions_this_round": p.actions_this_round, "total_invested": p.total_invested})
        })
        .collect();
    m.insert("players".into(), Value::Array(players));
    m.insert("board".into(), cards(&g.board));
    m.insert("pot".into(), json!(g.pot));
    m.insert("dealer_idx".into(), json!(g.dealer_idx));
    m.insert("current_bet".into(), json!(g.current_bet));
    m.insert("street_idx".into(), json!(g.street_idx));
    m.insert("current_player_idx".into(), json!(g.current_player_idx));
    m.insert("last_raiser".into(), json!(w.last_raiser));
    m.insert("last_raise_size".into(), json!(g.last_raise_size));
    m.insert("raises_this_round".into(), json!(g.raises_this_round));
    m.insert("hand_number".into(), json!(g.hand_number));
    m.insert("blind_level".into(), json!(g.blind_level));
    m.insert("at_showdown".into(), json!(w.at_showdown));
    let last5: Vec<&String> = w.messages.iter().rev().take(5).collect::<Vec<_>>().into_iter().rev().collect();
    m.insert("action_log".into(), json!(last5));
    m.insert("action_history".into(), json!(w.action_history));
    let mut ss = Map::new();
    if !g.starting_stacks.is_empty() {
        for (i, p) in g.players.iter().enumerate() {
            ss.insert(p.name.clone(), json!(g.starting_stacks.get(i).copied().unwrap_or(p.stack)));
        }
    }
    m.insert("starting_stacks".into(), Value::Object(ss));
    m.insert("hand_history".into(), hand_history(w));
    Value::Object(m)
}

fn hand_history(w: &Window) -> Value {
    let mut h = Map::new();
    let hero = &w.g.players[0].hand;
    h.insert("hero_cards".into(), json!(hero.iter().map(|c| c.to_string()).collect::<Vec<_>>()));
    h.insert("hero_actions".into(), json!([]));
    let eq: Map<String, Value> = w
        .street_equities
        .iter()
        .map(|(st, v)| (st.clone(), Value::Object(v.iter().map(|(n, e)| (n.clone(), json!(e))).collect())))
        .collect();
    h.insert("street_equities".into(), Value::Object(eq));
    h.insert("key_events".into(), json!([]));
    let bs: Map<String, Value> = w.board_by_street.iter().map(|(k, b)| (k.clone(), cards(b))).collect();
    h.insert("board_by_street".into(), Value::Object(bs));
    h.insert("villain_info".into(), json!({}));
    let ss: Map<String, Value> = w
        .street_stats
        .iter()
        .map(|(k, rows)| {
            let v: Vec<Value> = rows
                .iter()
                .map(|r| {
                    let mut row = vec![json!(r.name), r.true_eq.map(Value::from).unwrap_or(Value::Null), json!(r.perceived_eq), json!(r.pot_odds), json!(r.active), json!(r.hero)];
                    if let Some(e) = r.range_eq {
                        row.push(json!(e));
                    }
                    Value::Array(row)
                })
                .collect();
            (k.clone(), Value::Array(v))
        })
        .collect();
    h.insert("street_stats".into(), Value::Object(ss));
    let sa: Map<String, Value> = w.street_actions.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
    h.insert("street_actions".into(), Value::Object(sa));
    let pb: Map<String, Value> = w.pot_by_street.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
    h.insert("pot_by_street".into(), Value::Object(pb));
    if !hero.is_empty() {
        h.insert("hero_hand_name".into(), json!(crate::hand_text::start_name(hero)));
    }
    Value::Object(h)
}

pub fn local_iso_now() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (y, mo, d, h, mi, s) = local_fields(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}")
}

#[cfg(unix)]
pub fn local_fields(secs: i64) -> (i64, i64, i64, i64, i64, i64) {
    #[repr(C)]
    struct Tm {
        sec: i32,
        min: i32,
        hour: i32,
        mday: i32,
        mon: i32,
        year: i32,
        wday: i32,
        yday: i32,
        isdst: i32,
        gmtoff: i64,
        zone: *const u8,
    }
    unsafe extern "C" {
        fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
    }
    let mut tm = Tm { sec: 0, min: 0, hour: 0, mday: 0, mon: 0, year: 0, wday: 0, yday: 0, isdst: 0, gmtoff: 0, zone: std::ptr::null() };
    let r = unsafe { localtime_r(&secs, &mut tm) };
    if r.is_null() {
        return utc_fields(secs);
    }
    (tm.year as i64 + 1900, tm.mon as i64 + 1, tm.mday as i64, tm.hour as i64, tm.min as i64, tm.sec as i64)
}

#[cfg(not(unix))]
pub fn local_fields(secs: i64) -> (i64, i64, i64, i64, i64, i64) {
    let [y, mo, d, h, mi, s] = iq_common::localtime::local_parts(secs);
    (y as i64, mo as i64, d as i64, h as i64, mi as i64, s as i64)
}

fn utc_fields(secs: i64) -> (i64, i64, i64, i64, i64, i64) {
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d, rem / 3600, rem % 3600 / 60, rem % 60)
}

pub fn hand_log_block(w: &Window, hms: &str) -> String {
    let g = &w.g;
    let rule = "=".repeat(60);
    let mut l: Vec<String> = vec![rule.clone(), format!("HAND #{} - {hms}", g.hand_number), rule];
    let (sb, bb) = BLIND_LEVELS[g.blind_level];
    l.push(format!("Blinds: ${sb}/${bb}"));
    l.push("Stacks:".into());
    for (i, p) in g.players.iter().enumerate() {
        l.push(format!("  {}: ${}", p.name, g.starting_stacks.get(i).copied().unwrap_or(p.stack)));
    }
    l.push("Hole Cards Dealt:".into());
    for p in g.players.iter().filter(|p| !p.hand.is_empty()) {
        l.push(format!("  {}: {}", p.name, p.hand.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")));
    }
    for (st, b) in &w.board_by_street {
        if !b.is_empty() {
            l.push(format!("Board ({st}): {}", b.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ")));
        }
    }
    l.extend(w.messages.iter().cloned());
    for p in w.last_pot_breakdown.iter().filter(|p| !p.uncalled) {
        l.push(format!("  {}: ${} -> {}", p.label, p.amount, p.winners.join(", ")));
    }
    if !w.winner_nets.is_empty() {
        let names: Vec<String> = w.winner_nets.iter().map(|(n, net)| format!("{n} (${net})")).collect();
        l.push(format!("WINNER: {}!", names.join(", ")));
    }
    l.push("Final Stacks:".into());
    for p in &g.players {
        l.push(format!("  {}: ${}", p.name, p.stack));
    }
    l.push("Hand Results (Gain/Loss):".into());
    for (i, p) in g.players.iter().enumerate() {
        let change = p.stack - g.starting_stacks.get(i).copied().unwrap_or(p.stack);
        l.push(match change {
            c if c > 0 => format!("  {}: +${c}", p.name),
            c if c < 0 => format!("  {}: -${}", p.name, -c),
            _ => format!("  {}: $0 (broke even)", p.name),
        });
    }
    l.join("\n")
}

pub fn archive_finished_hand(w: &Window, hands: &mut Vec<Value>, floor: i64, hms: &str) {
    let n = w.g.hand_number;
    if n <= 0 || w.hand_in_progress || n <= floor {
        return;
    }
    if hands.last().and_then(|h| h.get("hand")).and_then(Value::as_i64) == Some(n) {
        return;
    }
    hands.push(json!({"hand": n, "log": hand_log_block(w, hms)}));
}

fn int(p: &Value, key: &str, default: i64) -> i64 {
    match p.get(key) {
        None | Some(Value::Null) => default,
        Some(v) => v.as_i64().or_else(|| v.as_f64().map(|f| f as i64)).or_else(|| v.as_bool().map(i64::from)).unwrap_or(default),
    }
}

pub fn apply(w: &mut Window, payload: &Value) -> Result<Vec<Value>, String> {
    let ver = int(payload, "pokerIQ_save_version", 0);
    if ver < 1 {
        return Err("missing or unrecognised save version".into());
    }
    let mut new_players: Vec<Player> = vec![];
    for sp in payload.get("players").and_then(Value::as_array).cloned().unwrap_or_default() {
        let name = sp.get("name").and_then(Value::as_str).unwrap_or("?");
        let style = sp.get("style").and_then(Value::as_str).unwrap_or("tight");
        let mut p = Player::new(name, style);
        p.stack = int(&sp, "stack", 0);
        p.hand = sp
            .get("hand")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(|c| c.as_str().and_then(Card::parse)).collect())
            .unwrap_or_default();
        p.active = sp.get("active").map(|v| v.as_bool().unwrap_or(true)).unwrap_or(true);
        p.bet_in_round = int(&sp, "bet_in_round", 0);
        p.actions_this_round = int(&sp, "actions_this_round", 0);
        p.total_invested = int(&sp, "total_invested", 0);
        new_players.push(p);
    }
    if new_players.is_empty() {
        return Err("save has no players".into());
    }
    w.g.players = new_players;
    w.apply_bot_preferences();
    w.g.board = payload.get("board").and_then(Value::as_array).map(|a| a.iter().filter_map(|c| c.as_str().and_then(Card::parse)).collect()).unwrap_or_default();
    w.g.pot = int(payload, "pot", 0);
    w.g.dealer_idx = int(payload, "dealer_idx", 0).max(0) as usize;
    w.g.current_bet = int(payload, "current_bet", 0);
    w.g.street_idx = int(payload, "street_idx", 0).max(0) as usize;
    w.g.current_player_idx = int(payload, "current_player_idx", 0).max(0) as usize;
    w.last_raiser = int(payload, "last_raiser", -1);
    w.g.last_raise_size = int(payload, "last_raise_size", 0);
    w.g.raises_this_round = int(payload, "raises_this_round", 0);
    w.g.hand_number = int(payload, "hand_number", 0);
    w.g.blind_level = (int(payload, "blind_level", 0).max(0) as usize).min(BLIND_LEVELS.len() - 1);
    w.at_showdown = payload.get("at_showdown").and_then(Value::as_bool).unwrap_or(false);
    let strs = |k: &str| -> Vec<String> { payload.get(k).and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default() };
    w.messages = strs("action_log");
    w.action_history = strs("action_history");
    let ss = payload.get("starting_stacks").and_then(Value::as_object).cloned().unwrap_or_default();
    w.g.starting_stacks = if ss.is_empty() { vec![] } else { w.g.players.iter().map(|p| ss.get(&p.name).and_then(Value::as_i64).unwrap_or(p.stack)).collect() };
    restore_hand_history(w, payload.get("hand_history"));
    w.waiting_for_human = false;
    w.hand_in_progress = false;
    w.pending = Need::None;
    w.spectating = false;
    Ok(payload.get("hands").and_then(Value::as_array).cloned().unwrap_or_default())
}

fn restore_hand_history(w: &mut Window, h: Option<&Value>) {
    use crate::window::SummaryRow;
    w.board_by_street.clear();
    w.street_stats.clear();
    w.street_actions.clear();
    w.pot_by_street.clear();
    w.street_equities.clear();
    let Some(h) = h.and_then(Value::as_object) else { return };
    if let Some(o) = h.get("board_by_street").and_then(Value::as_object) {
        for (k, v) in o {
            let b: Vec<Card> = v.as_array().map(|a| a.iter().filter_map(|c| c.as_str().and_then(Card::parse)).collect()).unwrap_or_default();
            w.board_by_street.push((k.clone(), b));
        }
    }
    if let Some(o) = h.get("street_stats").and_then(Value::as_object) {
        for (k, v) in o {
            let rows: Vec<SummaryRow> = v
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|r| {
                            let r = r.as_array()?;
                            Some(SummaryRow {
                                name: r.first()?.as_str()?.to_string(),
                                true_eq: r.get(1).and_then(Value::as_f64),
                                perceived_eq: r.get(2).and_then(Value::as_f64).unwrap_or(0.0),
                                pot_odds: r.get(3).and_then(Value::as_f64).unwrap_or(0.0),
                                active: r.get(4).and_then(Value::as_bool).unwrap_or(false),
                                hero: r.get(5).and_then(Value::as_bool).unwrap_or(false),
                                range_eq: r.get(6).and_then(Value::as_f64),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            w.street_stats.push((k.clone(), rows));
        }
    }
    if let Some(o) = h.get("street_actions").and_then(Value::as_object) {
        for (k, v) in o {
            let a: Vec<String> = v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            w.street_actions.push((k.clone(), a));
        }
    }
    if let Some(o) = h.get("pot_by_street").and_then(Value::as_object) {
        for (k, v) in o {
            if let Some(n) = v.as_i64() {
                w.pot_by_street.push((k.clone(), n));
            }
        }
    }
    if let Some(o) = h.get("street_equities").and_then(Value::as_object) {
        for (k, v) in o {
            let e: Vec<(String, f64)> = v.as_object().map(|m| m.iter().filter_map(|(n, x)| Some((n.clone(), x.as_f64()?))).collect()).unwrap_or_default();
            w.street_equities.push((k.clone(), e));
        }
    }
}

pub fn buy_prompt(stack: i64, blind_level: usize) -> (i64, String) {
    let bb = BLIND_LEVELS[blind_level].1;
    let target = STARTING_STACK.max(100 * bb);
    let suggested = bb.max(target - stack);
    (suggested, format!("Current stack: ${stack}\nBig blind: ${bb}\n\nAdd how many chips?"))
}

pub const BUY_WAIT: &str = "Wait until the current hand ends — adding chips mid-hand would mess up the pot / side-pot math.";

pub fn buy_chips(w: &mut Window, amount: i64) -> Option<String> {
    if w.hand_in_progress || amount <= 0 {
        return None;
    }
    let p = &mut w.g.players[0];
    p.stack += amount.min(1_000_000);
    let (name, stack) = (p.name.clone(), p.stack);
    if let Some(s) = w.g.starting_stacks.get_mut(0) {
        *s = stack;
    }
    Some(format!("Added ${} to {name}.\nNew stack: ${stack}", amount.min(1_000_000)))
}
