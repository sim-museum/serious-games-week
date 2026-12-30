// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::client::{Client, ClientEvent};
use super::protocol::Msg;
use crate::game::BLIND_LEVELS;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
pub struct Request {
    pub valid: Vec<String>,
    pub to_call: f64,
    pub min_raise: f64,
    pub max_raise: f64,
    pub pot: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Seat {
    pub name: String,
    pub style: String,
    pub stack: i64,
    pub hand: Vec<String>,
    pub active: bool,
    pub bet_in_round: i64,
    pub last_action: String,
}

#[derive(Clone, Debug)]
pub struct View {
    pub seats: Vec<Seat>,
    pub adopt_names: bool,
    pub n_seats: usize,
    pub my_seat: Option<usize>,
    pub in_hand: bool,
    pub street_idx: usize,
    pub current_bet: i64,
    pub last_raise_size: i64,
    pub blind_level: usize,
    pub dealer: usize,
    pub sb: usize,
    pub bb: usize,
    pub start_stacks: Vec<i64>,
    pub action_log: Vec<String>,
    pub status: String,
    pub pot_now: i64,
    pub active_seat: Option<usize>,
    pub dealt: bool,
    pub interpretation: String,
    pub assists_used: Value,
    pub advice: String,
    pub analyses: Vec<Value>,
    pub summary: Option<Value>,
    pub snapshots: Vec<(String, i64, Vec<String>, Vec<String>)>,
    pub god_seats: Vec<usize>,
    pub features: Vec<(String, std::collections::BTreeSet<String>)>,
    pub aids_off: Option<bool>,
    pub god_figs: Option<crate::window::GodFigures>,
    pub review: String,
    pub analysis_basis: Option<Value>,
    pub hand_log: Vec<String>,
    pub street_actions: Vec<(String, Vec<String>)>,
    pub acts: Vec<GuestAct>,
    pub shown: Vec<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuestAct {
    pub seat: usize,
    pub action: String,
    pub put: i64,
    pub street: usize,
}

impl Default for View {
    fn default() -> View {
        View::with_names(&[])
    }
}

impl View {
    pub fn with_names(names: &[String]) -> View {
        let seats = (0..6)
            .map(|i| Seat {
                name: names.get(i).cloned().unwrap_or_else(|| format!("Seat {}", i + 1)),
                style: "bot".into(),
                stack: 200,
                active: true,
                ..Seat::default()
            })
            .collect();
        View {
            seats,
            adopt_names: true,
            n_seats: 6,
            my_seat: None,
            in_hand: false,
            street_idx: 0,
            current_bet: 0,
            last_raise_size: 2,
            blind_level: 0,
            dealer: 0,
            sb: 0,
            bb: 0,
            start_stacks: vec![0; 6],
            action_log: vec![],
            status: String::new(),
            pot_now: 0,
            active_seat: None,
            dealt: false,
            interpretation: String::new(),
            assists_used: json!({}),
            advice: String::new(),
            analyses: vec![],
            summary: None,
            snapshots: vec![],
            god_seats: vec![],
            features: vec![],
            aids_off: None,
            god_figs: None,
            review: String::new(),
            analysis_basis: None,
            hand_log: vec![],
            street_actions: vec![],
            acts: vec![],
            shown: vec![],
        }
    }
}

#[derive(Default)]
pub struct Table {
    pub view: View,
    pub personas: Vec<String>,
    pub hand_number: i64,
    pub button: i64,
    pub blinds: (i64, i64),
    pub stacks: BTreeMap<usize, f64>,
    pub hole: Vec<String>,
    pub board: Vec<String>,
    pub street: String,
    pub pot: f64,
    pub active: i64,
    pub all_hole: BTreeMap<usize, Vec<String>>,
    pub log: Vec<String>,
    pub request: Option<Request>,
    pub hands_ended: usize,
    pub last_winners: Vec<i64>,
    pub ready: Vec<String>,
    pub waiting: Vec<String>,
    pub names: BTreeMap<usize, Option<String>>,
}

fn num(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(0.0)
}

fn strs(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

impl Table {
    pub fn apply(&mut self, m: &Msg) {
        self.apply_view(m);
        match m.ty.as_str() {
            "HAND_START" => {
                self.hand_number = m.int("hand_number", 0);
                self.button = m.int("button_seat", 0);
                self.blinds = (m.int("small_blind", 0), m.int("big_blind", 0));
                self.board.clear();
                self.hole.clear();
                self.all_hole.clear();
                self.street = "Preflop".into();
                self.request = None;
                self.stack_update(m.get("stacks"));
            }
            "NEW_GAME" => {
                self.hand_number = m.int("hand_number", 0);
                self.blinds = (m.int("small_blind", 0), m.int("big_blind", 0));
                self.board.clear();
                self.hole.clear();
                self.all_hole.clear();
                self.street.clear();
                self.pot = 0.0;
                self.request = None;
                self.last_winners.clear();
                self.ready.clear();
                self.waiting.clear();
                self.stack_update(m.get("stacks"));
            }
            "HOLE_CARDS" => self.hole = strs(m.get("cards")),
            "COMMUNITY_CARDS" => {
                self.board = strs(m.get("cards"));
                self.street = m.str("street").unwrap_or("").into();
            }
            "STACK_UPDATE" => self.stack_update(m.get("stacks")),
            "ACTION_BROADCAST" => {
                self.pot = num(m.get("pot"));
                self.log.push(format!("{} {} {}", m.str("player_name").unwrap_or(""), m.str("action").unwrap_or(""), num(m.get("amount"))));
            }
            "ACTIVE_PLAYER" => self.active = m.int("seat", -1),
            "ACTION_REQUEST" => {
                self.request = Some(Request {
                    valid: strs(m.get("valid_actions")),
                    to_call: num(m.get("to_call")),
                    min_raise: num(m.get("min_raise")),
                    max_raise: num(m.get("max_raise")),
                    pot: num(m.get("pot")),
                })
            }
            "ALL_HOLE_CARDS" => {
                if let Some(Value::Object(o)) = m.get("cards_by_seat") {
                    self.all_hole = o.iter().filter_map(|(k, v)| Some((k.parse().ok()?, strs(Some(v))))).collect();
                }
            }
            "HAND_END" => {
                self.hands_ended += 1;
                self.request = None;
                self.last_winners = m.get("winners").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
            }
            "NEW_HAND_VOTES" => {
                self.ready = strs(m.get("ready"));
                self.waiting = strs(m.get("waiting"));
            }
            "SEAT_LIST" => {
                if let Some(Value::Object(o)) = m.get("seats") {
                    self.names = o.iter().filter_map(|(k, v)| Some((k.parse().ok()?, v.as_str().map(String::from)))).collect();
                }
            }
            _ => {}
        }
    }

    fn apply_view(&mut self, m: &Msg) {
        let personas = self.personas.clone();
        let v = &mut self.view;
        let bb_of = |lvl: usize| BLIND_LEVELS[lvl.min(BLIND_LEVELS.len() - 1)].1;
        match m.ty.as_str() {
            "SEAT_CONFIRM" => {
                let seat = m.int("seat_index", 0) as usize;
                if seat < v.seats.len() {
                    v.my_seat = Some(seat);
                    v.seats[seat].style = "human".into();
                }
            }
            "SEAT_LIST" => {
                if let Some(Value::Object(o)) = m.get("seats") {
                    if !o.is_empty() {
                        v.n_seats = o.len();
                    }
                    for (k, x) in o {
                        let Ok(i) = k.parse::<usize>() else { continue };
                        if i >= v.seats.len() {
                            continue;
                        }
                        match x.as_str() {
                            Some(n) if !n.is_empty() => v.seats[i].name = n.to_string(),
                            _ => v.seats[i].name = personas.get(i).cloned().unwrap_or_else(|| format!("Seat {}", i + 1)),
                        }
                    }
                }
            }
            "HAND_START" => {
                let button = m.int("button_seat", 0) as usize;
                let (sbl, bbl) = (m.int("small_blind", 0), m.int("big_blind", 0));
                v.in_hand = true;
                v.dealt = true;
                v.street_idx = 0;
                v.current_bet = 0;
                v.last_raise_size = bbl.max(0);
                v.blind_level = BLIND_LEVELS.iter().position(|b| *b == (sbl, bbl)).unwrap_or(0);
                v.dealer = button;
                v.pot_now = sbl + bbl;
                v.action_log.clear();
                v.snapshots.clear();
                v.interpretation.clear();
                v.summary = None;
                v.analyses.clear();
                v.advice.clear();
                v.god_figs = None;
                v.active_seat = None;
                v.status.clear();
                v.review.clear();
                v.analysis_basis = None;
                v.hand_log = vec!["=== NEW HAND ===".to_string()];
                v.street_actions.clear();
                v.acts.clear();
                v.shown.clear();
                for p in &mut v.seats {
                    p.bet_in_round = 0;
                    p.last_action.clear();
                }
                if let Some(Value::Object(o)) = m.get("stacks") {
                    for (k, x) in o {
                        if let (Ok(i), Some(f)) = (k.parse::<usize>(), x.as_f64()) {
                            if i < v.seats.len() {
                                v.seats[i].stack = f as i64;
                                v.seats[i].active = f as i64 > 0;
                                v.seats[i].hand.clear();
                            }
                        }
                    }
                }
                let n = v.seats.len();
                let mut sb = (button + 1) % n;
                while !v.seats[sb].active && sb != button {
                    sb = (sb + 1) % n;
                }
                let mut bb = (sb + 1) % n;
                while !v.seats[bb].active && bb != sb {
                    bb = (bb + 1) % n;
                }
                v.sb = sb;
                v.bb = bb;
                v.start_stacks = v.seats.iter().map(|p| p.stack).collect();
                if sbl > 0 {
                    v.seats[sb].bet_in_round = sbl;
                    v.action_log.push(format!("{} posts ${sbl}", v.seats[sb].name));
                    v.hand_log.push(format!("{} posts ${sbl}", v.seats[sb].name));
                }
                if bbl > 0 {
                    v.seats[bb].bet_in_round = bbl;
                    v.action_log.push(format!("{} posts ${bbl}", v.seats[bb].name));
                    v.hand_log.push(format!("{} posts ${bbl}", v.seats[bb].name));
                    v.current_bet = bbl;
                    v.last_raise_size = bbl;
                }
                v.action_log.push(format!("Hand #{} starting...", m.int("hand_number", 0)));
            }
            "NEW_GAME" => {
                let (sbl, bbl) = (m.int("small_blind", 0), m.int("big_blind", 0));
                v.in_hand = false;
                v.dealt = false;
                v.street_idx = 0;
                v.current_bet = 0;
                v.pot_now = 0;
                v.blind_level = BLIND_LEVELS.iter().position(|b| *b == (sbl, bbl)).unwrap_or(v.blind_level);
                v.last_raise_size = bb_of(v.blind_level);
                v.active_seat = None;
                v.action_log.clear();
                v.snapshots.clear();
                v.interpretation.clear();
                v.summary = None;
                v.analyses.clear();
                v.advice.clear();
                v.god_figs = None;
                v.status.clear();
                v.review.clear();
                v.analysis_basis = None;
                v.hand_log.clear();
                v.street_actions.clear();
                v.acts.clear();
                v.shown.clear();
                for p in &mut v.seats {
                    p.bet_in_round = 0;
                    p.last_action.clear();
                    p.hand.clear();
                }
                if let Some(Value::Object(o)) = m.get("stacks") {
                    for (k, x) in o {
                        if let (Ok(i), Some(f)) = (k.parse::<usize>(), x.as_f64()) {
                            if i < v.seats.len() {
                                v.seats[i].stack = f as i64;
                                v.seats[i].active = f as i64 > 0;
                            }
                        }
                    }
                }
                v.start_stacks = v.seats.iter().map(|p| p.stack).collect();
            }
            "SEAT_NAMES" => {
                for (i, n) in strs(m.get("names")).into_iter().enumerate() {
                    if i < v.seats.len() && !n.is_empty() {
                        v.seats[i].name = n;
                    }
                }
            }
            "HOLE_CARDS" => {
                if let Some(my) = v.my_seat {
                    v.seats[my].hand = strs(m.get("cards"));
                }
            }
            "COMMUNITY_CARDS" => {
                let street = m.str("street").unwrap_or("").to_string();
                if let Some(i) = ["Flop", "Turn", "River"].iter().position(|s| *s == street) {
                    v.street_idx = i + 1;
                }
                for p in &mut v.seats {
                    p.bet_in_round = 0;
                }
                v.current_bet = 0;
                v.last_raise_size = bb_of(v.blind_level);
                v.action_log.clear();
                v.action_log.push(format!("--- {street} ---"));
                v.hand_log.push(format!("--- {street} ---"));
            }
            "ACTION_REQUEST" => {
                v.pot_now = num(m.get("pot")) as i64;
                if let Some(my) = v.my_seat {
                    v.current_bet = num(m.get("to_call")) as i64 + v.seats[my].bet_in_round;
                    v.active_seat = Some(my);
                }
            }
            "ACTION_BROADCAST" => {
                let seat = m.int("seat_index", -1);
                let pot = num(m.get("pot"));
                let amount = num(m.get("amount"));
                let action = m.str("action").unwrap_or("").to_string();
                let pname = m.str("player_name").unwrap_or("").to_string();
                v.pot_now = pot as i64;
                if seat >= 0 && (seat as usize) < v.seats.len() {
                    let bbl = bb_of(v.blind_level);
                    let v_adopt = v.adopt_names;
                    let street_now = v.street_idx.min(3);
                    let call_to = v.current_bet.max(v.seats.iter().map(|q| q.bet_in_round).max().unwrap_or(0));
                    let p = &mut v.seats[seat as usize];
                    if v_adopt && !pname.is_empty() {
                        p.name = pname.clone();
                    }
                    p.last_action = action.clone();
                    let a = action.to_lowercase();
                    let amt = amount as i64;
                    let before = p.stack;
                    match a.as_str() {
                        "fold" => p.active = false,
                        "call" => {
                            let c = if amt > 0 { amt.min(p.stack) } else { (call_to - p.bet_in_round).clamp(0, p.stack) };
                            if c > 0 {
                                p.stack -= c;
                                p.bet_in_round += c;
                            }
                        }
                        "bet" | "raise" => {
                            let actual = amt.min(p.stack);
                            if actual > 0 {
                                p.stack -= actual;
                                p.bet_in_round += actual;
                            }
                            v.last_raise_size = amt.max(bbl);
                        }
                        "all-in" => p.stack = 0,
                        _ => {}
                    }
                    v.active_seat = Some(seat as usize);
                    let bet = v.seats[seat as usize].bet_in_round;
                    let put = (before - v.seats[seat as usize].stack).max(0);
                    v.current_bet = v.current_bet.max(bet);
                    v.acts.push(GuestAct { seat: seat as usize, action: a.clone(), put, street: street_now });
                    let st = crate::game::STREETS[v.street_idx.min(3)];
                    let rec = match a.as_str() {
                        "fold" => format!("{pname}: Folds"),
                        "check" => format!("{pname}: Checks"),
                        "call" => format!("{pname}: Calls ${}", if amt > 0 { amt } else { put }),
                        "bet" | "raise" | "all-in" => format!("{pname}: Raises to ${bet}"),
                        _ => format!("{pname}: {action}"),
                    };
                    match v.street_actions.iter_mut().find(|(k, _)| k == st) {
                        Some((_, l)) => l.push(rec),
                        None => v.street_actions.push((st.to_string(), vec![rec])),
                    }
                    let amt_s = format!("${:.0}", amount);
                    let text = match a.as_str() {
                        "fold" => format!("{pname}: Folds"),
                        "check" => format!("{pname}: Checks"),
                        "call" => format!("{pname}: Calls {}", if amt > 0 { amt_s.clone() } else { format!("${put}") }),
                        "bet" => format!("{pname}: Bets {amt_s}"),
                        "raise" => format!("{pname}: Raises to ${bet}"),
                        "all-in" => format!("{pname}: All-in {amt_s}"),
                        _ => format!("{pname} {action}{}", if amount > 0.0 { format!(" {amt_s}") } else { String::new() }),
                    };
                    v.hand_log.push(text.clone());
                    v.action_log.push(text);
                }
            }
            "STACK_UPDATE" => {
                if let Some(Value::Object(o)) = m.get("stacks") {
                    for (k, x) in o {
                        if let (Ok(i), Some(f)) = (k.parse::<usize>(), x.as_f64()) {
                            if i < v.seats.len() {
                                if v.in_hand {
                                    let p = &mut v.seats[i];
                                    p.bet_in_round = (p.bet_in_round + p.stack - f as i64).max(0);
                                }
                                v.seats[i].stack = f as i64;
                            }
                        }
                    }
                    if v.in_hand {
                        v.current_bet = v.current_bet.max(v.seats.iter().map(|q| q.bet_in_round).max().unwrap_or(0));
                    }
                }
            }
            "ACTIVE_PLAYER" => v.active_seat = Some(m.int("seat", -1)).filter(|s| *s >= 0).map(|s| s as usize),
            "ALL_HOLE_CARDS" => {
                if let Some(Value::Object(o)) = m.get("cards_by_seat") {
                    for (k, x) in o {
                        if let Ok(i) = k.parse::<usize>() {
                            let c = strs(Some(x));
                            if i < v.seats.len() && !c.is_empty() {
                                v.seats[i].hand = c;
                            }
                        }
                    }
                }
            }
            "BOARD_SNAPSHOT" => {
                v.snapshots.push((m.str("street").unwrap_or("").to_string(), m.int("street_idx", 0), strs(m.get("board")), strs(m.get("action_log"))));
            }
            "HAND_END" => {
                v.in_hand = false;
                v.active_seat = None;
                if let Some(Value::Object(o)) = m.get("shown_hands") {
                    for (k, x) in o {
                        if let Ok(i) = k.parse::<usize>() {
                            if i < v.seats.len() {
                                v.seats[i].hand = strs(Some(x));
                            }
                        }
                    }
                }
                let winners: Vec<i64> = m.get("winners").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_i64).collect()).unwrap_or_default();
                let names: Vec<String> = winners.iter().filter(|&&w| w >= 0 && (w as usize) < v.seats.len()).map(|&w| v.seats[w as usize].name.clone()).collect();
                v.status = format!("Winners: {} - Pot: ${:.0}", names.join(", "), num(m.get("pot")));
                v.pot_now = num(m.get("pot")) as i64;
                v.summary = m.get("hand_summary").cloned();
                v.shown = m.get("shown_hands").and_then(Value::as_object).map(|o| o.keys().filter_map(|k| k.parse().ok()).collect()).unwrap_or_default();
            }
            "HAND_INTERPRETATION" => {
                v.interpretation = m.str("text").unwrap_or("").to_string();
                v.review = m.str("review").unwrap_or("").to_string();
                v.analysis_basis = m.get("analysis_basis").filter(|b| b.is_object()).cloned();
                v.assists_used = m.get("assists_used").cloned().unwrap_or(json!({}));
            }
"AIDS_RULE" => v.aids_off = m.get("off").and_then(Value::as_bool),
            "FEATURE_TOGGLE" => {
                if let (Some(n), Some(f)) = (m.str("player_name"), m.get("features")) {
                    let n = n.to_string();
                    v.features.retain(|(x, _)| *x != n);
                    v.features.push((n, crate::aids::ids_from_features(f)));
                }
            }
            "GOD_MODE_SEATS" => {
                v.god_seats = m.get("seats").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.as_u64().map(|s| s as usize)).collect()).unwrap_or_default();
                if !v.my_seat.is_some_and(|my| v.god_seats.contains(&my)) {
                    v.god_figs = None;
                }
            }
            "GOD_FIGURES" => {
                if let Some(f) = super::protocol::parse_god_figures(m).filter(|f| Some(f.seat) == v.my_seat) {
                    v.god_figs = Some(f);
                }
            }
            "TOM_ADVICE" => v.advice = m.str("advice").unwrap_or("").to_string(),
            "HAND_ANALYSIS" => v.analyses = m.get("analyses").and_then(Value::as_array).cloned().unwrap_or_default(),
            _ => {}
        }
    }

    fn stack_update(&mut self, v: Option<&Value>) {
        if let Some(Value::Object(o)) = v {
            for (k, x) in o {
                if let (Ok(s), Some(f)) = (k.parse::<usize>(), x.as_f64()) {
                    self.stacks.insert(s, f);
                }
            }
        }
    }
}

pub struct Guest {
    pub client: Client,
    pub table: Table,
    pub received: Vec<Msg>,
}

impl Guest {
    pub fn new(client: Client) -> Guest {
        Guest { client, table: Table::default(), received: vec![] }
    }

    pub fn step(&mut self, policy: &mut dyn FnMut(&Table, &Request) -> (String, Value)) -> Vec<ClientEvent> {
        let evs = self.client.poll();
        for e in &evs {
            if let ClientEvent::Message(m) = e {
                self.table.apply(m);
                self.received.push(m.clone());
                if m.ty == "ACTION_REQUEST" {
                    let r = self.table.request.clone().unwrap_or_default();
                    let (a, amt) = policy(&self.table, &r);
                    self.table.request = None;
                    self.client.send_action(&a, amt);
                }
            }
        }
        evs
    }
}

pub fn caller(_t: &Table, r: &Request) -> (String, Value) {
    if r.to_call > 20.0 && r.valid.iter().any(|v| v == "fold") {
        return ("fold".into(), json!(0));
    }
    if r.valid.iter().any(|v| v == "call") { ("call".into(), json!(0)) } else { ("check".into(), json!(0)) }
}

pub fn wire_action(action: char, current_bet: i64, to_call: i64, fixes: &crate::window::Fixes) -> &'static str {
    match action {
        'f' => "fold",
        'r' => "raise",
        'c' => {
            let free = if fixes.guest_check { to_call <= 0 } else { current_bet == 0 };
            if free { "check" } else { "call" }
        }
        _ => "call",
    }
}
