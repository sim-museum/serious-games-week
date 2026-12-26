// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use go::game::Game;
use go::sgf::{Colour, Move};
use iq_common::aids::AidBoard;
use serde_json::{json, Value};

use crate::net::TableSettings;
use crate::room::{SEATS, GAME};
use crate::App;

const RESEND: Duration = Duration::from_secs(3);

pub const NO_MOVE: &str = "You are watching: only the players move.";

#[derive(Clone, Debug, Default)]
pub struct WatchNet {
    pub on: bool,
    sent: String,
    sent_at: Option<Instant>,
    told: Option<String>,
    pub names: Vec<String>,
    pub aids: Vec<(u64, String, Vec<String>)>,
    key: String,
    moves: Vec<String>,
    pub players: [(String, String, Vec<String>); 2],
    pub host_watch: bool,
    pub relay: Option<(u64, String)>,
    pub vacant: Option<crate::host_watch::Vacant>,
    pub opponent: Option<String>,
}

fn rgb_json(c: Option<iq_lobby::Rgb>) -> Value {
    c.map_or(Value::Null, |(r, g, b)| json!([r, g, b]))
}

fn rgb_of(v: &Value) -> Option<iq_lobby::Rgb> {
    let a = v.as_array()?;
    let n = |i: usize| a.get(i).and_then(|x| x.as_u64()).map(|x| x.min(255) as u8);
    Some((n(0)?, n(1)?, n(2)?))
}

impl WatchNet {
    pub fn tell_again(&mut self) {
        self.told = None;
    }
}

fn strings(v: Option<&Value>, max: usize) -> Vec<String> {
    v.and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).take(max).map(|t| t.chars().take(120).collect()).collect()).unwrap_or_default()
}

impl App {
    pub fn watching(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.watch.on || (n.link.is_host && n.watch.host_watch))
    }

    pub fn watcher_names(&self) -> Vec<String> {
        self.net.as_ref().map(|n| n.watch.names.clone()).unwrap_or_default()
    }

    pub fn watching_text(&self) -> String {
        iq_lobby::watch::watching_text(self.watcher_names().len())
    }

    pub fn net_watch(&mut self, name: &str, host: &str, port: u16, password: &str) -> Result<(), String> {
        let r = self.net_join_as(name, host, port, password, true, true);
        if r.is_ok() {
            if let Some(n) = self.net.as_mut() {
                n.watch.on = true;
            }
            let mut room = crate::room::go_room(iq_lobby::Room::watcher(GAME, iq_lobby::StartRule::EveryoneReady, name, &SEATS, &format!("Connecting to {host}:{port} ...")), self.pad_prompts());
            room.rejoin = Some((host.to_string(), port));
            self.room = Some(room);
            self.net_status(format!("Connected to {host}:{port}: you are watching."), false);
        }
        r
    }

    pub(crate) fn watcher_came(&mut self, id: u64, name: &str) {
        if let Some(r) = self.room.as_mut() {
            let _ = r.watcher_joined(id, name);
        }
        if let Some(n) = self.net.as_mut() {
            n.watch.names = n.link.watcher_list().into_iter().map(|w| w.1).collect();
            n.watch.sent.clear();
        }
        let w = self.watching_text();
        self.net_status(format!("{name} is watching ({w})."), false);
    }

    pub(crate) fn watcher_went(&mut self, id: u64, name: &str) {
        if let Some(r) = self.room.as_mut() {
            r.watcher_left(id);
        }
        if let Some(n) = self.net.as_mut() {
            n.watch.names = n.link.watcher_list().into_iter().map(|w| w.1).collect();
            n.watch.aids.retain(|a| a.0 != id);
            n.watch.sent.clear();
        }
        self.net_status(format!("{name} stopped watching."), false);
    }

    pub(crate) fn watcher_aids(&mut self, id: u64, ids: &Value) {
        let off = self.aids_rule_off;
        let Some(n) = self.net.as_mut() else { return };
        let Some(name) = n.link.watcher_list().into_iter().find(|w| w.0 == id).map(|w| w.1) else { return };
        let ids: Vec<String> = if off { vec![] } else { iq_common::aids::clean(strings(Some(ids), 8).iter().map(|s| s.as_str())).into_iter().collect() };
        n.watch.aids.retain(|a| a.0 != id);
        if !ids.is_empty() {
            n.watch.aids.push((id, name, ids));
        }
        n.watch.sent.clear();
    }

    pub(crate) fn watcher_takes_seat(&mut self, seat: usize) -> bool {
        let Some(w) = self.room.as_mut().and_then(|r| r.promote_watcher(seat)) else { return false };
        let ok = self.net.as_ref().is_some_and(|n| n.link.promote_watcher(w.id));
        if !ok {
            if let Some(r) = self.room.as_mut() {
                r.set_member(seat, None);
            }
            return false;
        }
        if let Some(n) = self.net.as_mut() {
            n.watch.names = n.link.watcher_list().into_iter().map(|w| w.1).collect();
            n.watch.sent.clear();
        }
        self.room_send(false);
        self.net_status(format!("{} was watching and takes the free seat.", w.name), false);
        true
    }

    pub(crate) fn watch_sync(&mut self) {
        let Some(n) = self.net.as_ref().filter(|n| n.link.is_host) else { return };
        let names = n.watch.names.clone();
        let aids: Vec<Value> = n.watch.aids.iter().map(|a| json!([a.1, a.2])).collect();
        let told = json!([names, aids]).to_string();
        if n.watch.told.as_ref() != Some(&told) && n.link.connected() {
            n.link.send(&[("t", json!("watchers")), ("names", json!(names)), ("aids", json!(aids))]);
            if let Some(n) = self.net.as_mut() {
                n.watch.told = Some(told);
            }
        }
        if names.is_empty() {
            return;
        }
        let snap = self.watch_snapshot();
        let Some(n) = self.net.as_mut() else { return };
        let due = n.watch.sent_at.is_none_or(|t| t.elapsed() >= RESEND);
        let mut bare = snap.clone();
        bare.as_object_mut().map(|o| o.remove("clock"));
        let bare = bare.to_string();
        if bare != n.watch.sent || due {
            let fields: Vec<(&str, Value)> = snap.as_object().map(|o| o.iter().map(|(k, v)| (k.as_str(), v.clone())).collect()).unwrap_or_default();
            n.link.send_watchers(&fields);
            n.watch.sent = bare;
            n.watch.sent_at = Some(Instant::now());
        }
    }

    pub fn watch_snapshot(&self) -> Value {
        let Some(n) = self.net.as_ref() else { return Value::Null };
        let names = n.watch.names.clone();
        let waids: Vec<Value> = n.watch.aids.iter().map(|a| json!([a.1, a.2])).collect();
        let mut v = json!({"t": "watch", "build": n.link.build(), "watchers": names, "watcher_aids": waids, "aid_off": self.aids_rule_off, "chat_ok": self.chat.watchers_may});
        if let Some(r) = self.room.as_ref() {
            let players: Vec<Value> = r.who.iter().map(|m| match m {
                Some(m) => json!([m.name, rgb_json(m.colour), m.ready]),
                None => json!(["", null, false]),
            }).collect();
            v["phase"] = json!("room");
            v["host"] = json!(r.my_name());
            v["host_seat"] = json!(r.host_seat.unwrap_or(0));
            v["players"] = json!(players);
            v["settings"] = json!(r.settings);
            return v;
        }
        let me = n.colour.unwrap_or(Colour::B);
        let tip = if n.colour.is_some() { n.tip } else { self.game.current };
        let t = &self.game.tree;
        let line = t.nodes_from_root(tip);
        let moves: Vec<String> = line.iter().skip(1).filter_map(|&id| t.single_move(id).ok().flatten().map(|m| m.gtp())).collect();
        let root = t.node(0);
        let prop = |k: &str| root.properties.get(k).and_then(|v| v.first()).cloned().unwrap_or_default();
        let ts = TableSettings::from_cfg(self.clock_cfg());
        let canadian = ts.canadian.map_or(Value::Null, |(s, m)| json!([s, m]));
        let mine: Vec<String> = self.aid_ids();
        let theirs: Vec<String> = n.peer_aids.clone().unwrap_or_default();
        let (b, w) = if me == Colour::B { (mine, theirs) } else { (theirs, mine) };
        let (bc, wc) = if me == Colour::B { (&self.seat_colour, &self.peer_colour) } else { (&self.peer_colour, &self.seat_colour) };
        let view = if self.net_game_over() { line.iter().position(|&id| id == self.game.current).map_or(Value::Null, |d| json!(d)) } else { Value::Null };
        let hc = |c: &str| rgb_json(iq_sgwplay::seats::colour_rgb(c));
        v["phase"] = json!("game");
        v["host"] = json!(n.name);
        v["host_seat"] = json!(if me == Colour::B { 0 } else { 1 });
        v["players"] = json!([[prop("PB"), hc(bc), true], [prop("PW"), hc(wc), true]]);
        v["size"] = json!(prop("SZ"));
        v["komi"] = json!(self.game.komi());
        v["rules"] = json!(prop("RU"));
        v["handicap"] = json!(prop("HA").parse::<i64>().unwrap_or(0));
        v["pb"] = json!(prop("PB"));
        v["pw"] = json!(prop("PW"));
        v["moves"] = json!(moves);
        v["clock"] = json!([self.timer.side_state(0), self.timer.side_state(1)]);
        v["clock_cfg"] = json!({"main": ts.main_time, "byo": ts.byo_length, "periods": ts.byo_periods, "canadian": canadian, "time_handicap": ts.time_handicap_json()});
        v["paused"] = json!(self.timer.paused);
        v["result"] = self.game.end_states.get(&tip).map_or(Value::Null, |r| json!(r));
        v["view"] = view;
        v["aids"] = json!({"B": b, "W": w});
        v
    }

    pub(crate) fn watchers_from_host(&mut self, msg: &go::netplay::Message) {
        let names = strings(msg.get("names"), iq_lobby::MAX_WATCHERS);
        let aids: Vec<(u64, String, Vec<String>)> = msg.get("aids").and_then(|v| v.as_array()).map(|a| {
            a.iter().filter_map(|x| {
                let p = x.as_array()?;
                Some((0, p.first()?.as_str()?.chars().take(24).collect(), strings(p.get(1), 8)))
            }).take(iq_lobby::MAX_WATCHERS).collect()
        }).unwrap_or_default();
        let before = self.watcher_names();
        if let Some(r) = self.room.as_mut() {
            r.set_watchers(&names);
        }
        if let Some(n) = self.net.as_mut() {
            n.watch.names = names.clone();
            n.watch.aids = aids;
        }
        if names.len() != before.len() {
            let w = self.watching_text();
            self.net_status(if w.is_empty() { "Nobody is watching now.".to_string() } else { format!("{w}: {}.", names.join(", ")) }, false);
        }
    }

    pub(crate) fn watch_from_host(&mut self, msg: &go::netplay::Message) {
        let Some(n) = self.net.as_mut() else { return };
        if !n.watch.on {
            n.watch.on = true;
            if let Some(r) = self.room.as_mut() {
                r.become_watcher();
            }
            self.net_status("Both seats are taken: you are watching.", false);
        }
        self.chat.host_lets_me = msg.get("chat_ok").and_then(|v| v.as_bool()).unwrap_or(true);
        let Some(n) = self.net.as_mut() else { return };
        n.watch.names = strings(msg.get("watchers"), iq_lobby::MAX_WATCHERS);
        n.watch.aids = msg.get("watcher_aids").and_then(|v| v.as_array()).map(|a| {
            a.iter().filter_map(|x| {
                let p = x.as_array()?;
                Some((0, p.first()?.as_str()?.chars().take(24).collect(), strings(p.get(1), 8)))
            }).take(iq_lobby::MAX_WATCHERS).collect()
        }).unwrap_or_default();
        let names = n.watch.names.clone();
        let host_seat = msg.get("host_seat").and_then(|v| v.as_u64()).unwrap_or(0).min(1) as usize;
        let players: Vec<(String, Option<iq_lobby::Rgb>, bool)> = msg.get("players").and_then(|v| v.as_array()).map(|a| {
            a.iter().take(2).map(|p| (
                p.get(0).and_then(|x| x.as_str()).unwrap_or("").chars().take(24).collect(),
                p.get(1).and_then(rgb_of),
                p.get(2).and_then(|x| x.as_bool()).unwrap_or(false),
            )).collect()
        }).unwrap_or_default();
        let off = msg.get("aid_off").and_then(|v| v.as_bool()).unwrap_or(false);
        self.aids_rule_known = true;
        self.apply_aids_rule(off);
        if msg.get("phase").and_then(|v| v.as_str()) == Some("room") {
            let who: Vec<Option<iq_lobby::Member>> = players.iter().map(|(name, c, ready)| (!name.is_empty()).then(|| iq_lobby::Member { name: name.clone(), colour: *c, ready: *ready, ..Default::default() })).collect();
            let me = self.room.as_ref().map(|r| r.my_name().to_string()).unwrap_or_default();
            let pad = self.pad_prompts();
            let r = self.room.get_or_insert_with(|| crate::room::go_room(iq_lobby::Room::watcher(GAME, iq_lobby::StartRule::EveryoneReady, &me, &SEATS, ""), pad));
            r.watch_said(who, host_seat, &names);
            r.settings = strings(msg.get("settings"), 8);
            return;
        }
        self.room = None;
        self.watch_game(msg, &players);
    }

    fn watch_game(&mut self, msg: &go::netplay::Message, players: &[(String, Option<iq_lobby::Rgb>, bool)]) {
        let s = |k: &str| msg.get(k).and_then(|v| v.as_str()).unwrap_or("").chars().take(60).collect::<String>();
        let size = if s("size").is_empty() { "19".to_string() } else { s("size") };
        let komi = msg.get("komi").and_then(|v| v.as_f64()).unwrap_or(6.5);
        let rules = if s("rules").is_empty() { "japanese".to_string() } else { s("rules") };
        let handicap = msg.get("handicap").and_then(|v| v.as_i64()).unwrap_or(0).clamp(0, 9);
        let (pb, pw) = (s("pb"), s("pw"));
        let moves = strings(msg.get("moves"), 2000);
        let key = format!("{size}|{komi}|{rules}|{handicap}|{pb}|{pw}");
        let Some(n) = self.net.as_ref() else { return };
        let fresh = n.watch.key != key || !moves.starts_with(&n.watch.moves);
        let at_tip = self.game.current == n.tip;
        let looking = self.game.current;
        if fresh {
            let km = format!("{komi}");
            let props = [("SZ", size.as_str()), ("KM", km.as_str()), ("RU", rules.as_str()), ("PB", pb.as_str()), ("PW", pw.as_str())];
            let Ok(g) = Game::new_game(&props, if handicap >= 2 { handicap } else { 0 }) else { return };
            self.multiplayer_aids_off();
            self.replace_game(g);
            self.players = Default::default();
            self.set_play_mode(0);
            self.timer.reset();
            if let Some(n) = self.net.as_mut() {
                n.watch.key = key;
                n.watch.moves.clear();
                n.tip = 0;
                n.ply = 0;
            }
            let side = |i: usize| players.get(i).map(|p| p.0.clone()).unwrap_or_default();
            self.net_status(format!("You are watching {} (Black) and {} (White).", side(0), side(1)), false);
        }
        let (mut tip, have) = self.net.as_ref().map_or((0, 0), |n| (n.tip, n.watch.moves.len()));
        for gtp in moves.iter().skip(have) {
            let colour = self.game.tree.next_player(tip);
            let ok = Move::from_gtp(gtp, colour).is_some_and(|mv| self.game.set_current_node(tip).is_ok() && self.game.play(mv, false).is_ok());
            if !ok {
                if let Some(n) = self.net.as_mut() {
                    n.watch.key.clear();
                }
                return;
            }
            tip = self.game.current;
            if let Some(n) = self.net.as_mut() {
                n.watch.moves.push(gtp.clone());
                n.tip = tip;
                n.ply += 1;
            }
        }
        let _ = self.game.set_current_node(if fresh || at_tip { tip } else { looking });
        if let Some(c) = msg.get("clock_cfg") {
            let mut cc = self.cfg.clone();
            let canadian = c.get("canadian").and_then(|v| v.as_array()).filter(|a| a.len() == 2).map(|a| (a[0].as_i64().unwrap_or(10).max(1), a[1].as_f64().unwrap_or(5.0).max(0.1)));
            let ts = TableSettings {
                size: size.clone(),
                komi,
                rules: rules.clone(),
                handicap,
                main_time: c.get("main").and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0),
                byo_length: c.get("byo").and_then(|v| v.as_f64()).unwrap_or(30.0).max(1.0),
                byo_periods: c.get("periods").and_then(|v| v.as_i64()).unwrap_or(5).max(1),
                canadian,
                time_handicap: TableSettings::time_handicap_from_json(c.get("time_handicap")),
            };
            ts.to_cfg(&mut cc);
            if let Some(n) = self.net.as_mut() {
                n.clock_cfg = Some(cc);
            }
        }
        if let Some(c) = msg.get("clock").and_then(|v| v.as_array()) {
            for (i, side) in c.iter().take(2).enumerate() {
                if let Some(a) = side.as_array() {
                    let v: Vec<f64> = a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect();
                    self.timer.set_side_state(i, &v);
                }
            }
        }
        self.timer.paused = msg.get("paused").and_then(|v| v.as_bool()).unwrap_or(false);
        if let Some(r) = msg.get("result").and_then(|v| v.as_str()) {
            let r: String = r.chars().take(16).collect();
            if self.game.end_states.get(&tip) != Some(&r) {
                self.game.end_states.insert(tip, r.clone());
                self.timer.paused = true;
                self.net_status(format!("The game is over: {r}."), false);
            }
        }
        if let Some(d) = msg.get("view").and_then(|v| v.as_u64()) {
            let line = self.game.tree.nodes_from_root(tip);
            if let Some(&node) = line.get(d as usize) {
                if node != self.game.current {
                    let _ = self.game.set_current_node(node);
                }
            }
        }
        let aids = msg.get("aids");
        if let Some(n) = self.net.as_mut() {
            for (i, k) in ["B", "W"].iter().enumerate() {
                let (name, c, _) = players.get(i).cloned().unwrap_or_default();
                let key = c.map(|(r, g, b)| format!("{r},{g},{b}")).unwrap_or_default();
                n.watch.players[i] = (name, key, strings(aids.and_then(|a| a.get(*k)), 8));
            }
        }
        self.after_position_change_inner();
    }

    pub fn shown_aid_board(&self) -> AidBoard {
        self.aid_board.clone()
    }

    pub fn shown_aid_viewer(&self) -> &'static str {
        if self.watching() { "me" } else { self.aid_viewer() }
    }
}
