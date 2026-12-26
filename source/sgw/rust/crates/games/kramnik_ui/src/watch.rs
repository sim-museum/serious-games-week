// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use iq_common::aids::AidBoard;
use kramnik::net::Event;
use kramnik::{Color, Game, Mode, Over};
use serde_json::{json, Value};

use crate::clock::{self, Clock};
use crate::App;

const RESEND: Duration = Duration::from_secs(3);

pub const NO_MOVE: &str = "You are watching: only the players move.";

#[derive(Clone, Debug, Default)]
pub struct WatchNet {
    pub on: bool,
    sent: String,
    sent_at: Option<Instant>,
    told: Option<Vec<String>>,
    pub names: Vec<String>,
    pub aids: Vec<(u64, String, Vec<String>)>,
    key: String,
    pub players: [(String, Option<iq_lobby::Rgb>, Vec<String>); 2],
    pub host_watch: bool,
    pub relay: Option<(u64, String)>,
    pub relay_key: String,
    pub relay_rule: Option<bool>,
    pub relay_told: Option<Vec<String>>,
    pub relay_aids: Vec<String>,
    pub relay_colour: String,
}

impl WatchNet {
    pub fn tell_again(&mut self) {
        self.told = None;
    }
}

fn strings(v: Option<&Value>, max: usize) -> Vec<String> {
    v.and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).take(max).map(|t| t.chars().take(120).collect()).collect()).unwrap_or_default()
}

fn rgb_json(c: Option<iq_lobby::Rgb>) -> Value {
    c.map_or(Value::Null, |(r, g, b)| json!([r, g, b]))
}

fn rgb_of(v: &Value) -> Option<iq_lobby::Rgb> {
    let a = v.as_array()?;
    let n = |i: usize| a.get(i).and_then(|x| x.as_u64()).map(|x| x.min(255) as u8);
    Some((n(0)?, n(1)?, n(2)?))
}

fn aid_list(v: Option<&Value>) -> Vec<(u64, String, Vec<String>)> {
    v.and_then(|v| v.as_array())
        .map(|a| {
            a.iter()
                .filter_map(|x| {
                    let p = x.as_array()?;
                    Some((0, p.first()?.as_str()?.chars().take(24).collect(), strings(p.get(1), 12)))
                })
                .take(iq_lobby::MAX_WATCHERS)
                .collect()
        })
        .unwrap_or_default()
}

fn control_of(v: Option<&Value>) -> Option<clock::Control> {
    let a = v?.as_array().filter(|a| !a.is_empty())?;
    let kind = a[0].as_str().unwrap_or("untimed").to_string();
    let args: Vec<i64> = a.iter().skip(1).filter_map(|x| x.as_i64()).collect();
    Some(clock::from_kind_args(&kind, &args))
}

impl App {
    pub fn watching(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.watch.on || (n.is_host && n.watch.host_watch))
    }

    pub fn watcher_names(&self) -> Vec<String> {
        self.net.as_ref().map(|n| n.watch.names.clone()).unwrap_or_default()
    }

    pub fn watching_text(&self) -> String {
        iq_lobby::watch::watching_text(self.watcher_names().len())
    }

    pub(crate) fn watch_event(&mut self, e: &Event) -> bool {
        match e {
            Event::Watcher(id, name) => {
                if let Some(r) = self.net.as_mut().and_then(|n| n.room.as_mut()) {
                    let _ = r.watcher_joined(*id, name);
                }
                self.watch_names_changed();
                self.note = format!("{name} is watching ({}).", self.watching_text());
                self.chat_log_to(*id);
                self.table_line(format!("{name} is watching."));
            }
            Event::WatcherLeft(id, name) => {
                if let Some(n) = self.net.as_mut() {
                    if let Some(r) = n.room.as_mut() {
                        r.watcher_left(*id);
                    }
                    n.watch.aids.retain(|a| a.0 != *id);
                }
                self.watch_names_changed();
                self.note = format!("{name} stopped watching.");
                self.table_line(format!("{name} stopped watching."));
            }
            Event::WatcherAids(id, ids) => {
                let off = self.aids_rule_off;
                if let Some(n) = self.net.as_mut() {
                    let name = n.link.watcher_list().into_iter().find(|w| w.0 == *id).map(|w| w.1).unwrap_or_default();
                    n.watch.aids.retain(|a| a.0 != *id);
                    if !off && !ids.is_empty() {
                        n.watch.aids.push((*id, name, ids.clone()));
                    }
                    n.watch.sent.clear();
                    n.watch.told = None;
                }
            }
            Event::Watchers(v) => self.watchers_from_host(v),
            Event::Watch(v) => self.watch_from_host(v),
            Event::Refused(why) => {
                if why == crate::netplay::WATCHER_CHAT_OFF {
                    if let Some(n) = self.net.as_mut() {
                        n.watcher_chat = false;
                    }
                }
                self.note = why.clone();
            }
            _ => return false,
        }
        true
    }

    fn watch_names_changed(&mut self) {
        if let Some(n) = self.net.as_mut() {
            let relay = n.link.relay();
            n.watch.names = n.link.watcher_list().into_iter().filter(|w| relay == 0 || w.0 != relay).map(|w| w.1).collect();
            n.watch.sent.clear();
        }
    }

    pub(crate) fn watcher_takes_seat(&mut self, seat: usize) -> bool {
        let Some(n) = self.net.as_mut() else { return false };
        let Some(w) = n.room.as_mut().and_then(|r| r.promote_watcher(seat)) else { return false };
        if !n.link.promote_watcher(w.id) {
            if let Some(r) = n.room.as_mut() {
                r.set_member(seat, None);
            }
            return false;
        }
        n.connected = true;
        n.room_sent_clear();
        self.watch_names_changed();
        self.note = format!("{} was watching and takes the free seat.", w.name);
        true
    }

    pub(crate) fn watch_sync(&mut self) {
        let Some(n) = self.net.as_ref().filter(|n| n.is_host) else { return };
        let names = n.watch.names.clone();
        if n.watch.told.as_ref() != Some(&names) && n.connected {
            let aids: Vec<Value> = n.watch.aids.iter().map(|a| json!([a.1, a.2])).collect();
            n.link.send(&[("t", json!("watchers")), ("names", json!(names)), ("aids", json!(aids))]);
            if let Some(n) = self.net.as_mut() {
                n.watch.told = Some(names.clone());
            }
        }
        if names.is_empty() {
            return;
        }
        let snap = self.watch_snapshot();
        let mut bare = snap.clone();
        if let Some(o) = bare.as_object_mut() {
            o.remove("left");
        }
        let bare = bare.to_string();
        let Some(n) = self.net.as_mut() else { return };
        if bare != n.watch.sent || n.watch.sent_at.is_none_or(|t| t.elapsed() >= RESEND) {
            let fields: Vec<(&str, Value)> = snap.as_object().map(|o| o.iter().map(|(k, v)| (k.as_str(), v.clone())).collect()).unwrap_or_default();
            n.link.send_watchers(&fields);
            n.watch.sent = bare;
            n.watch.sent_at = Some(Instant::now());
        }
    }

    pub fn watch_snapshot(&self) -> Value {
        let Some(n) = self.net.as_ref() else { return Value::Null };
        let waids: Vec<Value> = n.watch.aids.iter().map(|a| json!([a.1, a.2])).collect();
        let host_seat = if n.host_colour == Color::W { 0 } else { 1 };
        let sides = if n.room.is_some() { self.table_sides() } else { n.sides() };
        let (kind, args) = clock::kind_args(sides[0]);
        let clock_b = if sides[0] != sides[1] {
            let (k, a) = clock::kind_args(sides[1]);
            let mut v = vec![json!(k)];
            v.extend(a.iter().map(|x| json!(x)));
            Value::Array(v)
        } else {
            Value::Null
        };
        let mut ck = vec![json!(kind)];
        ck.extend(args.iter().map(|x| json!(x)));
        let mut v = json!({"t": "watch", "build": iq_common::release::version(), "watchers": n.watch.names, "watcher_aids": waids,
            "aid_off": self.aids_rule_off, "chat": n.watcher_chat, "host": n.my_name, "host_seat": host_seat, "clock": ck, "clock_b": clock_b});
        let mine = iq_sgwplay::seats::colour_rgb(if self.host_watches() { &n.watch.relay_colour } else { &self.seat_colour });
        let theirs = iq_sgwplay::seats::colour_rgb(&self.peer_colour);
        if let Some(r) = n.room.as_ref() {
            let players: Vec<Value> = r.who.iter().enumerate().map(|(i, m)| match m {
                Some(m) => json!([m.name, rgb_json(if Some(i) == r.host_seat { mine } else { theirs }), m.ready]),
                None => json!(["", null, false]),
            }).collect();
            v["phase"] = json!("room");
            v["players"] = json!(players);
            v["settings"] = json!(self.room_view().map(|rv| rv.settings.lines().map(String::from).collect::<Vec<_>>()).unwrap_or_default());
            return v;
        }
        let g = &self.game;
        let me = g.human;
        let (peer, my) = (self.peer_name(), self.host_side_name());
        let (w, b) = if me == Color::W { ((my, mine), (peer, theirs)) } else { ((peer, theirs), (my, mine)) };
        let now = self.now();
        let left = [self.clock.remaining(0, now).unwrap_or(0.0).round(), self.clock.remaining(1, now).unwrap_or(0.0).round()];
        let over = match g.over {
            Some(Over::Resign { winner }) => json!(["resign", if winner == Color::W { "w" } else { "b" }]),
            Some(Over::Time { winner }) => json!(["time", if winner == Color::W { "w" } else { "b" }]),
            Some(Over::Draw { reason: "by agreement" }) => json!(["draw", "by agreement"]),
            _ => Value::Null,
        };
        let my_ids = if self.host_watches() { n.watch.relay_aids.clone() } else { self.my_aid_ids() };
        let peer_ids = n.peer_aids.clone().unwrap_or_default();
        let (wa, ba) = if me == Color::W { (my_ids, peer_ids) } else { (peer_ids, my_ids) };
        v["phase"] = json!("game");
        v["players"] = json!([[w.0, rgb_json(w.1), true], [b.0, rgb_json(b.1), true]]);
        v["sans"] = json!(g.history.iter().map(|h| h.san.clone()).collect::<Vec<_>>());
        v["left"] = json!(left);
        v["moves"] = json!(self.clock.snapshot().1);
        v["running"] = self.clock.running().map_or(Value::Null, |c| json!(c));
        v["over"] = over;
        v["view"] = if g.over.is_some() { json!(self.review.unwrap_or(g.history.len())) } else { Value::Null };
        v["aids"] = json!({"w": wa, "b": ba});
        v
    }

    fn watchers_from_host(&mut self, v: &Value) {
        let names = strings(v.get("names"), iq_lobby::MAX_WATCHERS);
        let before = self.watcher_names().len();
        if let Some(n) = self.net.as_mut() {
            if let Some(r) = n.room.as_mut() {
                r.set_watchers(&names);
            }
            n.watch.names = names.clone();
            n.watch.aids = aid_list(v.get("aids"));
        }
        if names.len() != before {
            let w = self.watching_text();
            self.note = if w.is_empty() { "Nobody is watching now.".into() } else { format!("{w}: {}.", names.join(", ")) };
        }
    }

    fn watch_from_host(&mut self, v: &Value) {
        let Some(n) = self.net.as_mut() else { return };
        n.connected = true;
        if !n.watch.on {
            n.watch.on = true;
            if let Some(r) = n.room.as_mut() {
                r.become_watcher();
            }
            self.note = "Both seats are taken: you are watching.".into();
        }
        let Some(n) = self.net.as_mut() else { return };
        n.watch.names = strings(v.get("watchers"), iq_lobby::MAX_WATCHERS);
        n.watcher_chat = v.get("chat").and_then(|x| x.as_bool()).unwrap_or(true);
        n.watch.aids = aid_list(v.get("watcher_aids"));
        let names = n.watch.names.clone();
        let host_seat = v.get("host_seat").and_then(|x| x.as_u64()).unwrap_or(0).min(1) as usize;
        n.host_colour = if host_seat == 0 { Color::W } else { Color::B };
        let control = control_of(v.get("clock")).unwrap_or(clock::Control::Untimed);
        let control_b = control_of(v.get("clock_b"));
        n.set_sides([control, control_b.unwrap_or(control)]);
        let players: Vec<(String, Option<iq_lobby::Rgb>, bool)> = v.get("players").and_then(|x| x.as_array()).map(|a| {
            a.iter().take(2).map(|p| (
                p.get(0).and_then(|x| x.as_str()).unwrap_or("").chars().take(24).collect(),
                p.get(1).and_then(rgb_of),
                p.get(2).and_then(|x| x.as_bool()).unwrap_or(false),
            )).collect()
        }).unwrap_or_default();
        self.aids_rule_known = true;
        self.apply_aids_rule(v.get("aid_off").and_then(|x| x.as_bool()).unwrap_or(false));
        if v.get("phase").and_then(|x| x.as_str()) == Some("room") {
            let who: Vec<Option<iq_lobby::Member>> = players.iter().map(|(name, c, ready)| (!name.is_empty()).then(|| iq_lobby::Member { name: name.clone(), colour: *c, ready: *ready, ..Default::default() })).collect();
            if let Some(r) = self.net.as_mut().and_then(|n| n.room.as_mut()) {
                r.watch_said(who, host_seat, &names);
            }
            return;
        }
        if let Some(n) = self.net.as_mut() {
            n.room = None;
        }
        self.watch_game(v, &players);
    }

    fn watch_game(&mut self, v: &Value, players: &[(String, Option<iq_lobby::Rgb>, bool)]) {
        let sans = strings(v.get("sans"), 1200);
        let names: Vec<String> = players.iter().map(|p| p.0.clone()).collect();
        let key = names.join("|");
        let mine: Vec<String> = self.game.history.iter().map(|h| h.san.clone()).collect();
        let Some(n) = self.net.as_ref() else { return };
        let fresh = n.watch.key != key || self.game.mode != Mode::Net || !sans.starts_with(&mine);
        let sides = n.sides();
        if fresh {
            self.bump_token();
            self.review = None;
            self.keep_aids_record();
            self.aid_board = crate::table_aids::chess_board();
            self.aid_board.restart(0);
            self.aid_ply = 0;
            self.aid_moves.clear();
            self.game = Game::new(Mode::Net, Color::W);
            self.orient = Color::W;
            self.selected = None;
            self.targets.clear();
            self.pending.clear();
            self.offer = None;
            self.two_players = false;
            self.rated = None;
            self.multiplayer_aids_off();
            if let Some(n) = self.net.as_mut() {
                n.watch.key = key;
            }
            let side = |i: usize| names.get(i).cloned().unwrap_or_default();
            self.note = format!("You are watching {} (White) and {} (Black).", side(0), side(1));
        }
        let have = if fresh { 0 } else { mine.len() };
        let looking = self.review;
        for s in sans.iter().skip(have) {
            match self.game.move_from_san(s) {
                Some(m) => {
                    self.game.do_move(m);
                }
                None => {
                    if let Some(n) = self.net.as_mut() {
                        n.watch.key.clear();
                    }
                    return;
                }
            }
        }
        let now = self.now();
        let f = |k: &str, i: usize| v.get(k).and_then(|a| a.get(i)).and_then(|x| x.as_f64()).unwrap_or(0.0);
        self.clock = Clock::with_sides(sides);
        self.clock.restore([f("left", 0), f("left", 1)], [f("moves", 0) as u32, f("moves", 1) as u32]);
        let side = |c: Option<&Value>| if c.and_then(|x| x.as_str()) == Some("b") { Color::B } else { Color::W };
        if self.game.over.is_none() {
            let o = v.get("over").and_then(|x| x.as_array());
            self.game.over = match o.and_then(|a| a.first()).and_then(|x| x.as_str()) {
                Some("resign") => Some(Over::Resign { winner: side(o.and_then(|a| a.get(1))) }),
                Some("time") => Some(Over::Time { winner: side(o.and_then(|a| a.get(1))) }),
                Some("draw") => Some(Over::Draw { reason: "by agreement" }),
                _ => None,
            };
        }
        if self.game.over.is_none() {
            if let Some(c) = v.get("running").and_then(|x| x.as_u64()) {
                self.clock.start(c.min(1) as usize, now);
            }
        }
        match v.get("view").and_then(|x| x.as_u64()) {
            Some(ply) if self.game.over.is_some() => {
                let ply = (ply as usize).min(self.game.history.len());
                if self.review.unwrap_or(self.game.history.len()) != ply {
                    self.go_to(ply);
                }
            }
            _ => self.review = if fresh { None } else { looking },
        }
        let aids = v.get("aids");
        if let Some(n) = self.net.as_mut() {
            for (i, k) in ["w", "b"].iter().enumerate() {
                let (name, c, _) = players.get(i).cloned().unwrap_or_default();
                n.watch.players[i] = (name, c, strings(aids.and_then(|a| a.get(*k)), 12));
            }
        }
    }

    pub fn shown_aid_board(&self) -> AidBoard {
        self.aid_board.clone()
    }

    pub fn shown_aid_viewer(&self) -> &'static str {
        if self.watching() { "me" } else { self.aid_viewer() }
    }
}
