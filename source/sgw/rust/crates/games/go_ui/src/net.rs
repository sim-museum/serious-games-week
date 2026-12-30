// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::mpsc::Receiver;
use std::time::Duration;

use go::game::Game;
use go::netplay::{Message, NetLink};
use go::sgf::{Colour, Move, NodeId};
use serde_json::{json, Value};

use crate::App;

pub const DEFAULT_PORT: u16 = 47830;

pub struct Net {
    pub link: NetLink,
    pub rx: Receiver<Message>,
    pub colour: Option<Colour>,
    pub tip: NodeId,
    pub ply: usize,
    pub host_colour: String,
    pub name: String,
    pub wanted_port: Option<u16>,
    pub clock_cfg: Option<crate::settings::Config>,
    pub peer_aids: Option<Vec<String>>,
    pub sent_aids: Option<Vec<String>>,
    pub sent_rule: Option<bool>,
    pub sent_view: Option<usize>,
    pub addr: Option<(String, u16)>,
    pub watch: crate::watch::WatchNet,
}

pub const NET_DEFAULT_SIZE: &str = "7";
pub const NET_DEFAULT_KOMI: f64 = 7.5;

#[derive(Clone, Debug, PartialEq)]
pub struct TableSettings {
    pub size: String,
    pub komi: f64,
    pub rules: String,
    pub handicap: i64,
    pub main_time: f64,
    pub byo_length: f64,
    pub byo_periods: i64,
    pub canadian: Option<(i64, f64)>,
    pub time_handicap: Option<(String, [f64; 3], Option<(i64, f64)>)>,
}

impl TableSettings {
    pub fn from_cfg(cfg: &crate::settings::Config) -> TableSettings {
        TableSettings {
            size: cfg.s("net/size", NET_DEFAULT_SIZE),
            komi: cfg.f("net/komi", NET_DEFAULT_KOMI),
            rules: cfg.s("net/rules", "japanese"),
            handicap: cfg.f("net/handicap", 0.0) as i64,
            main_time: cfg.f("timer/main_time", 0.0),
            byo_length: cfg.f("timer/byo_length", 30.0),
            byo_periods: cfg.f("timer/byo_periods", 5.0) as i64,
            canadian: crate::clock::canadian(cfg).then(|| (cfg.f("timer/canadian_stones", 10.0) as i64, cfg.f("timer/canadian_minutes", 5.0))),
            time_handicap: go::timelimit::handicap_colour(cfg).map(|c| {
                let h = |key: &str, default: f64| cfg.f(&format!("timer/handicap_{key}"), cfg.f(&format!("timer/{key}"), default));
                let canadian = crate::clock::canadian(cfg).then(|| (h("canadian_stones", 10.0) as i64, h("canadian_minutes", 5.0)));
                ((if c == 0 { "B" } else { "W" }).to_string(), [h("main_time", 0.0), h("byo_length", 30.0), h("byo_periods", 5.0).trunc()], canadian)
            }),
        }
    }

    pub fn time_handicap_json(&self) -> Value {
        match &self.time_handicap {
            Some((c, clock, canadian)) => json!({
                "colour": c,
                "clock": [clock[0], clock[1], clock[2] as i64],
                "overtime": match canadian {
                    Some((stones, minutes)) => json!(["canadian", stones, minutes]),
                    None => json!(["byoyomi"]),
                },
            }),
            None => Value::Null,
        }
    }

    pub fn side_limits(&self) -> Option<[String; 2]> {
        let mut c = crate::settings::Config::default();
        self.to_cfg(&mut c);
        let l = go::timelimit::TimeLimit::both(&c);
        go::timelimit::differ(&l).then(|| [l[0].text(), l[1].text()])
    }

    pub fn to_cfg(&self, cc: &mut crate::settings::Config) {
        cc.set("timer/main_time", json!(self.main_time));
        cc.set("timer/byo_length", json!(self.byo_length));
        cc.set("timer/byo_periods", json!(self.byo_periods));
        match self.canadian {
            Some((stones, minutes)) => {
                cc.set("timer/kind", json!("canadian"));
                cc.set("timer/canadian_stones", json!(stones.max(1)));
                cc.set("timer/canadian_minutes", json!(minutes.max(0.1)));
            }
            None => cc.set("timer/kind", json!("byoyomi")),
        }
        cc.set("timer/handicap_on", json!(self.time_handicap.is_some()));
        if let Some((c, clock, canadian)) = &self.time_handicap {
            cc.set("timer/handicap_colour", json!(c));
            cc.set("timer/handicap_main_time", json!(clock[0]));
            cc.set("timer/handicap_byo_length", json!(clock[1]));
            cc.set("timer/handicap_byo_periods", json!(clock[2] as i64));
            if let Some((stones, minutes)) = canadian {
                cc.set("timer/handicap_canadian_stones", json!((*stones).max(1)));
                cc.set("timer/handicap_canadian_minutes", json!(minutes.max(0.1)));
            }
        }
    }

    pub fn time_handicap_from_json(v: Option<&Value>) -> Option<(String, [f64; 3], Option<(i64, f64)>)> {
    let o = v?.as_object()?;
    let c = o.get("colour")?.as_str().filter(|c| *c == "B" || *c == "W")?.to_string();
    let clock: Vec<f64> = o.get("clock")?.as_array().filter(|a| a.len() == 3)?.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect();
    let clock = [clock[0].max(0.0), clock[1].max(1.0), clock[2].max(1.0).trunc()];
    let canadian = o
        .get("overtime")
        .and_then(|v| v.as_array())
        .filter(|a| a.len() == 3 && a[0].as_str() == Some("canadian"))
        .map(|a| (a[1].as_i64().unwrap_or(10).max(1), a[2].as_f64().unwrap_or(5.0).max(0.1)));
    Some((c, clock, canadian))
    }

    pub fn text(&self) -> String {
        let size = size_text(Some(&Value::String(self.size.clone())));
        let size = match size.split_once(':') {
            Some((x, y)) => format!("{x}x{y}"),
            None => format!("{size}x{size}"),
        };
        let mut rules = self.rules.clone();
        if let Some(f) = rules.get(0..1) {
            rules = f.to_uppercase() + &rules[1..];
        }
        let mut t = format!("{size}, komi {}", self.komi);
        if self.handicap >= 2 {
            t.push_str(&format!(", handicap {}", self.handicap));
        }
        t.push_str(&format!(", {rules} rules, clock "));
        if self.main_time > 0.0 {
            t.push_str(&format!("{} min + ", self.main_time));
        }
        match self.canadian {
            Some((stones, minutes)) => t.push_str(&format!("{stones} stones in {minutes} min")),
            None => t.push_str(&format!("{} x {} s", self.byo_periods, self.byo_length)),
        }
        if let Some([b, w]) = self.side_limits() {
            let at = t.rfind(", clock ").unwrap_or(t.len());
            t.truncate(at);
            t.push_str(&format!(", time handicap: Black {b}, White {w}"));
        }
        t
    }
}

fn other(c: Colour) -> Colour {
    c.opponent()
}

fn size_text(v: Option<&Value>) -> String {
    match v {
        Some(Value::Array(a)) if a.len() >= 2 => {
            let (x, y) = (a[0].as_i64().unwrap_or(19), a[1].as_i64().unwrap_or(19));
            if x == y { x.to_string() } else { format!("{x}:{y}") }
        }
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::String(s)) if !s.trim().is_empty() => s.trim().to_string(),
        _ => "19".into(),
    }
}

impl App {
    pub fn net_in_game(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.colour.is_some())
    }

    pub fn net_guest(&self) -> bool {
        self.net.as_ref().is_some_and(|n| !n.link.is_host)
    }

    pub fn net_status(&mut self, text: impl Into<String>, error: bool) {
        self.net_log.push(text.into());
        let t = self.net_log.last().cloned().unwrap_or_default();
        self.say(t, error);
    }

    pub fn net_host(&mut self, name: &str, port: u16, colour: &str, password: &str, address: &str) -> Result<u16, String> {
        self.net_leave();
        let (mut link, rx) = NetLink::with_channel(if name.is_empty() { "Host" } else { name }, password, None);
        let mut wanted_port = None;
        let mut res = link.host(port, address);
        if port != 0 {
            for _ in 0..10 {
                match &res {
                    Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
                        std::thread::sleep(Duration::from_millis(50));
                        res = link.host(port, address);
                    }
                    _ => break,
                }
            }
            if res.as_ref().is_err_and(|e| e.kind() == std::io::ErrorKind::AddrInUse) {
                wanted_port = Some(port);
                res = link.host(0, address);
            }
        }
        if let Err(e) = res {
            let m = format!("Could not host on TCP {port}: {e}");
            self.net_status(m.clone(), true);
            return Err(m);
        }
        let port = link.port;
        self.chat_reset();
        self.net = Some(Net { link, rx, colour: None, tip: 0, ply: 0, host_colour: colour.to_string(), name: name.to_string(), wanted_port, clock_cfg: None, peer_aids: None, sent_aids: None, sent_view: None, sent_rule: None, addr: None, watch: Default::default() });
        self.add_target = Some(("127.0.0.1".into(), port as i64, password.to_string()));
        self.room = None;
        self.host_board();
        Ok(port)
    }

    pub fn host_board(&mut self) {
        let ts = TableSettings::from_cfg(&self.cfg);
        let km = format!("{}", ts.komi);
        let props = [("SZ", ts.size.as_str()), ("KM", km.as_str()), ("RU", ts.rules.as_str())];
        if let Ok(g) = Game::new_game(&props, if ts.handicap >= 2 { ts.handicap } else { 0 }) {
            self.replace_game(g);
            self.set_play_mode(0);
        }
        self.room_settings_changed();
        let Some(n) = &self.net else { return };
        let port = n.link.port;
        let busy = match n.wanted_port {
            Some(w) => format!("TCP {w} is busy (another program is using it), so this game is on TCP {port}: the guest must add :{port} to this computer's address. "),
            None => String::new(),
        };
        self.net_status(format!("{busy}Hosting a Go game on TCP {port}: {}. Waiting for an opponent; New Game changes the board.", ts.text()), false);
    }

    pub fn net_join(&mut self, name: &str, host: &str, port: u16, password: &str) -> Result<(), String> {
        self.net_join_room(name, host, port, password, false)
    }

    pub fn net_join_room(&mut self, name: &str, host: &str, port: u16, password: &str, room: bool) -> Result<(), String> {
        self.net_join_as(name, host, port, password, room, false)
    }

    pub(crate) fn net_join_as(&mut self, name: &str, host: &str, port: u16, password: &str, room: bool, watch: bool) -> Result<(), String> {
        self.net_leave();
        self.room = None;
        let (mut link, rx) = NetLink::with_channel(if name.is_empty() { "Guest" } else { name }, password, None);
        if room {
            link.offer_room();
        }
        if watch {
            link.offer_watch();
        }
        if let Err(e) = link.join(host, port, Duration::from_secs(5)) {
            let m = iq_lobby::join_failed(&format!("{host}:{port}"), &e.to_string());
            self.net_status(m.clone(), true);
            return Err(m);
        }
        self.chat_reset();
        self.net = Some(Net { link, rx, colour: None, tip: 0, ply: 0, host_colour: "B".into(), name: name.to_string(), wanted_port: None, clock_cfg: None, peer_aids: None, sent_aids: None, sent_view: None, sent_rule: None, addr: Some((host.to_string(), port)), watch: Default::default() });
        self.net_status(format!("Connected to {host}:{port} -- waiting for the host to start the game"), false);
        self.add_target = Some((host.to_string(), port as i64, password.to_string()));
        Ok(())
    }

    pub fn net_leave(&mut self) {
        self.left = None;
        self.annotated_game_cut("the player on this computer left the table");
        self.save_on_leaving();
        if let Some(mut n) = self.net.take() {
            n.link.close();
        }
        self.room = None;
        self.add_target = None;
        self.added_devices.clear();
        self.multiplayer_aids_back();
    }

    pub fn net_state_text(&self) -> String {
        match &self.net {
            None => "Not in a network game.".into(),
            Some(n) if n.colour.is_some() => format!("Playing {}.", n.link.peer_name()),
            Some(n) if n.link.is_host => match n.wanted_port {
                Some(w) => format!("Hosting on TCP {} (TCP {w} was busy), waiting for an opponent.", n.link.port),
                None => format!("Hosting on TCP {}, waiting for an opponent.", n.link.port),
            },
            Some(_) => "Connected, waiting for the host.".into(),
        }
    }

    pub fn poll_net(&mut self) -> bool {
        let stepped = self.left_step();
        let Some(n) = &self.net else { return stepped };
        let msgs: Vec<Message> = n.rx.try_iter().collect();
        let any = stepped || !msgs.is_empty();
        for m in msgs {
            self.net_message(m);
        }
        self.watch_sync();
        any
    }

    pub(crate) fn net_message(&mut self, msg: Message) {
        let t = msg.get("t").and_then(|t| t.as_str()).unwrap_or("").to_string();
        let Some(n) = &self.net else { return };
        let is_host = n.link.is_host;
        if is_host {
            self.relay_from_peer(&msg);
        }
        match t.as_str() {
            "hello" if is_host && self.host_watch_rejoin(&msg) => {}
            "hello" if is_host && self.left_rejoin(&Value::Object(msg.clone())) => {}
            "resume" if !is_host => self.left_resume_from_host(&msg),
            "hello" if is_host => {
                if self.room_hello(msg.get("room").and_then(|v| v.as_bool()).unwrap_or(false)) {
                    return;
                }
                let Some(n) = &self.net else { return };
                let mut c = n.host_colour.clone();
                if c != "B" && c != "W" {
                    c = if std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos()) % 2 == 0 { "B".into() } else { "W".into() };
                }
                self.net_start(if c == "W" { Colour::W } else { Colour::B });
            }
            "watch" if !is_host => self.watch_from_host(&msg),
            "watchers" if !is_host => self.watchers_from_host(&msg),
            "refused" if !is_host => {
                let why = msg.get("why").and_then(|v| v.as_str()).unwrap_or(crate::watch::NO_MOVE).chars().take(120).collect::<String>();
                self.net_status(why, false);
            }
            "watcher" if is_host => {
                let (id, name) = (msg.get("id").and_then(|v| v.as_u64()).unwrap_or(0), msg.get("name").and_then(|v| v.as_str()).unwrap_or("Guest").to_string());
                let asked = msg.get("asked").and_then(|v| v.as_bool()).unwrap_or(true);
                if !self.seat_player_came(id, &name, asked) {
                    self.watcher_came(id, &name);
                }
            }
            "watcher_left" if is_host => {
                let (id, name) = (msg.get("id").and_then(|v| v.as_u64()).unwrap_or(0), msg.get("name").and_then(|v| v.as_str()).unwrap_or("Guest").to_string());
                if !self.seat_player_went(id) {
                    self.watcher_went(id, &name);
                }
            }
            "relay" if is_host => self.relay_from_seat(&msg),
            "watcher_aids" if is_host => {
                let id = msg.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                self.watcher_aids(id, msg.get("ids").unwrap_or(&Value::Null));
            }
            "room" if !is_host => {
                if self.watching() {
                    if let Some(n) = self.net.as_mut() {
                        n.watch.on = false;
                    }
                    if let Some(r) = self.room.as_mut() {
                        r.become_player();
                    }
                    self.net_status("A seat came free: you play now.", false);
                }
                self.room_from_host(&msg)
            }
            "ready" => self.room_ready_from_peer(msg.get("on").and_then(|v| v.as_bool()).unwrap_or(false)),
            "start" if !is_host => {
                let from_room = self.room.take().is_some();
                let you = if msg.get("you").and_then(|v| v.as_str()) == Some("W") { Colour::W } else { Colour::B };
                let opponent = msg.get("opponent").and_then(|v| v.as_str()).map(|s| s.chars().take(24).collect::<String>()).filter(|s| !s.trim().is_empty());
                if let Some(n) = self.net.as_mut() {
                    n.watch.opponent = opponent;
                }
                let size = size_text(msg.get("size"));
                let komi = msg.get("komi").and_then(|v| v.as_f64()).unwrap_or(6.5);
                let rules = msg.get("rules").and_then(|v| v.as_str()).unwrap_or("japanese").to_string();
                let ha = msg.get("handicap").and_then(|v| v.as_i64()).unwrap_or(0);
                let clock = msg.get("clock").and_then(|v| v.as_array()).filter(|a| a.len() == 3).map(|a| a.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect::<Vec<f64>>());
                let mut cc = self.cfg.clone();
                let th = TableSettings::time_handicap_from_json(msg.get("time_handicap"));
                cc.set("timer/handicap_on", json!(false));
                if let Some(c) = &clock {
                    cc.set("timer/main_time", json!(c[0]));
                    cc.set("timer/byo_length", json!(c[1]));
                    cc.set("timer/byo_periods", json!(c[2] as i64));
                    let ot = msg.get("overtime").and_then(|v| v.as_array());
                    match ot.filter(|a| a.len() == 3 && a[0].as_str() == Some("canadian")) {
                        Some(a) => {
                            cc.set("timer/kind", json!("canadian"));
                            cc.set("timer/canadian_stones", json!(a[1].as_i64().unwrap_or(10).max(1)));
                            cc.set("timer/canadian_minutes", json!(a[2].as_f64().unwrap_or(5.0).max(0.1)));
                        }
                        None => cc.set("timer/kind", json!("byoyomi")),
                    }
                    if th.is_some() {
                        let ts = TableSettings { time_handicap: th, ..TableSettings::from_cfg(&cc) };
                        ts.to_cfg(&mut cc);
                    }
                }
                if let Some(n) = self.net.as_mut() {
                    n.clock_cfg = Some(cc);
                }
                let host_pc = msg.get("pc").and_then(|v| v.as_str()).unwrap_or("").to_string();
                self.seat_colour = guest_colour(&self.seat_colour, &host_pc);
                self.peer_colour = host_pc;
                if let Some(n) = &self.net {
                    n.link.send(&[("t", json!("pc")), ("pc", json!(self.seat_colour))]);
                }
                self.net_new_game(you, &size, komi, &rules, ha);
                if from_room {
                    self.timer.paused = false;
                }
            }
            "pc" if is_host => {
                self.peer_colour = msg.get("pc").and_then(|v| v.as_str()).unwrap_or("").to_string();
                self.room_guest_colour();
            }
            "move" => self.net_remote_move(&msg),
            "pause" => {
                let on = msg.get("on").and_then(|v| v.as_bool()).unwrap_or(true);
                let peer = self.net.as_ref().map(|n| n.link.peer_name()).unwrap_or_default();
                if self.timer.paused != on {
                    self.timer.paused = on;
                    self.net_status(format!("{peer} {} the clock", if on { "paused" } else { "started" }), false);
                }
            }
            "timeout" if self.net_in_game() => {
                let tip = self.net.as_ref().map_or(0, |n| n.tip);
                let me = self.net.as_ref().and_then(|n| n.colour).unwrap_or(Colour::B);
                let peer = self.net.as_ref().map(|n| n.link.peer_name()).unwrap_or_default();
                if !self.game.end_states.contains_key(&tip) {
                    self.game.end_states.insert(tip, format!("{}+T", me.str()));
                }
                self.timer.flagged = Some(crate::play::idx(other(me)));
                self.timer.flag_noted = true;
                self.timer.paused = true;
                self.net_status(format!("{peer} ran out of time -- you win ({}+T)", me.str()), false);
            }
            "aids" => {
                let list = |k: &str| msg.get(k).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str()).map(|t| t.replace(' ', "_")).collect::<Vec<String>>());
                let ids = list("ids").or_else(|| list("on")).unwrap_or_default();
                let ids: Vec<String> = iq_common::aids::clean(ids.iter().map(|s| s.as_str())).into_iter().collect();
                if let Some(n) = self.net.as_mut() {
                    n.peer_aids = Some(ids);
                }
            }
            "aid_rule" if self.net_guest() => {
                let off = msg.get("off").and_then(|v| v.as_bool()).unwrap_or(false);
                self.aids_rule_known = true;
                self.apply_aids_rule(off);
            }
            "resign" if self.net_in_game() => {
                let tip = self.net.as_ref().map_or(0, |n| n.tip);
                let me = self.net.as_ref().and_then(|n| n.colour).unwrap_or(Colour::B);
                let peer = self.net.as_ref().map(|n| n.link.peer_name()).unwrap_or_default();
                self.game.end_states.insert(tip, format!("{}+R", me.str()));
                self.net_status(format!("{peer} resigns -- you win"), false);
            }
            "info" if !is_host => self.net_info_from_host(&msg),
            "view" if !is_host => self.net_view_from_host(&msg),
            "chat" => self.chat_heard(&msg),
            "watcher_chat" if is_host => self.chat_from_watcher(&msg),
            "closed" if is_host && self.host_watch_player_left(true, &self.net.as_ref().map(|n| n.link.peer_name()).unwrap_or_default()) => {}
            "closed" if msg.get("lost").and_then(|v| v.as_bool()).unwrap_or(false) && self.left_lost() => {}
            "closed" if self.left_closed() => {}
            "closed" if self.watching() && self.room.is_none() => {
                let why = msg.get("why").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).unwrap_or("the host closed the table").to_string();
                self.net = None;
                self.multiplayer_aids_back();
                self.net_status(format!("You stopped watching: {why}."), false);
            }
            "closed" => {
                let why = msg.get("why").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).unwrap_or("the other player left").to_string();
                if self.room_closed(&why) {
                    return;
                }
                self.annotated_game_cut(&why);
                if let Some(n) = self.net.as_mut() {
                    n.colour = None;
                }
                if is_host {
                    self.net_status(format!("{why} -- waiting for another opponent"), false);
                } else {
                    self.net = None;
                    self.net_status(why, false);
                }
            }
            _ => {}
        }
    }

    pub fn net_start(&mut self, colour: Colour) {
        let ts = TableSettings::from_cfg(&self.cfg);
        if let Some(n) = &self.net {
            let me = if n.name.is_empty() { "Host".to_string() } else { n.name.clone() };
            let clock = json!([ts.main_time, ts.byo_length, ts.byo_periods]);
            let overtime = match ts.canadian {
                Some((stones, minutes)) => json!(["canadian", stones, minutes]),
                None => json!(["byoyomi"]),
            };
            let mut start = vec![("t", json!("start")), ("name", json!(me)), ("pc", json!(self.seat_colour)), ("you", json!(other(colour).str())), ("size", json!(ts.size)), ("komi", json!(ts.komi)), ("rules", json!(ts.rules)), ("handicap", json!(ts.handicap)), ("clock", clock), ("overtime", overtime), ("time_handicap", ts.time_handicap_json()), ("build", json!(n.link.build()))];
            if let Some((_, p)) = self.seat_player().filter(|_| self.host_watches()) {
                start.push(("opponent", json!(p)));
                self.start_seat_player(&start, colour);
            }
            n.link.send(&start);
        }
        let snap = self.cfg.clone();
        if let Some(n) = self.net.as_mut() {
            n.clock_cfg = Some(snap);
        }
        self.net_new_game(colour, &ts.size, ts.komi, &ts.rules, ts.handicap);
    }

    pub fn clock_cfg(&self) -> &crate::settings::Config {
        self.net.as_ref().filter(|n| n.colour.is_some() || n.watch.on).and_then(|n| n.clock_cfg.as_ref()).or(self.left_clock.as_ref()).unwrap_or(&self.cfg)
    }

    fn net_new_game(&mut self, colour: Colour, size: &str, komi: f64, rules: &str, handicap: i64) {
        let peer = self.net.as_ref().map(|n| n.watch.opponent.clone().unwrap_or_else(|| n.link.peer_name())).unwrap_or_default();
        let me = match self.seat_player().filter(|_| self.host_watches()) {
            Some((_, p)) => p,
            None => self.net.as_ref().map(|n| n.name.clone()).unwrap_or_default(),
        };
        let me = if me.is_empty() { if self.net.as_ref().is_some_and(|n| n.link.is_host) { "Host".into() } else { "Guest".into() } } else { me };
        let peer = if peer.is_empty() { "Opponent".to_string() } else { peer };
        let (pb, pw) = if colour == Colour::B { (me.clone(), peer.clone()) } else { (peer.clone(), me.clone()) };
        let km = format!("{komi}");
        let props = [("SZ", size), ("KM", km.as_str()), ("RU", rules), ("PB", pb.as_str()), ("PW", pw.as_str())];
        let g = match Game::new_game(&props, if handicap >= 2 { handicap } else { 0 }) {
            Ok(g) => g,
            Err(e) => {
                self.net_status(format!("Could not start the game: {e}"), true);
                return;
            }
        };
        self.multiplayer_aids_off();
        self.replace_game(g);
        self.players = Default::default();
        self.set_play_mode(0);
        if let Some(n) = self.net.as_mut() {
            n.colour = Some(colour);
            n.tip = 0;
            n.ply = 0;
            n.sent_aids = None;
            n.sent_rule = None;
            n.sent_view = None;
        }
        self.restart_aid_board();
        self.stamp_clock();
        self.timer.paused = false;
        let ts = TableSettings { size: size.to_string(), komi, rules: rules.to_string(), handicap, ..TableSettings::from_cfg(self.clock_cfg()) };
        let side = if colour == Colour::B { "Black" } else { "White" };
        let line = if self.net.as_ref().is_some_and(|n| n.link.is_host) { format!("You are {side}, playing {peer}: {}.", ts.text()) } else { format!("You are {side}. The host chose {}.", ts.text()) };
        self.net_status(line, false);
    }

    pub fn net_check_local_play(&mut self) -> bool {
        if self.watching() {
            self.net_status(crate::watch::NO_MOVE, false);
            return false;
        }
        let Some(n) = &self.net else { return true };
        let Some(me) = n.colour else { return true };
        if self.left.is_some() {
            return false;
        }
        if !n.link.connected() {
            self.net_status("Not connected -- this network game is over", true);
            return false;
        }
        let tip = n.tip;
        let peer = n.link.peer_name();
        if self.game.current != tip {
            self.net_status("Go to the latest move to play", true);
            return false;
        }
        if self.end_result().is_some() {
            return false;
        }
        if self.game.tree.next_player(tip) != me {
            self.net_status(format!("Waiting for {peer}"), false);
            return false;
        }
        true
    }

    pub fn net_after_local_play(&mut self) {
        let node = self.game.current;
        let gtp = self.game.tree.single_move(node).ok().flatten().map(|m| m.gtp()).unwrap_or_default();
        let clock = self.net.as_ref().and_then(|n| n.colour).map(|c| self.timer.side_state(crate::play::idx(c)));
        if let Some(n) = self.net.as_mut() {
            let ply = n.ply;
            n.tip = node;
            n.ply += 1;
            n.link.send(&[("t", json!("move")), ("n", json!(ply)), ("gtp", json!(gtp)), ("clock", json!(clock))]);
        }
    }

    fn net_remote_move(&mut self, msg: &Message) {
        let Some(n) = &self.net else { return };
        let Some(me) = n.colour else { return };
        let remote = other(me);
        let (ply, tip) = (n.ply, n.tip);
        let peer = n.link.peer_name();
        let num = msg.get("n").and_then(|v| v.as_i64());
        let gtp = msg.get("gtp").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let mut ok = num == Some(ply as i64) && self.game.tree.next_player(tip) == remote && !self.game.end_states.contains_key(&tip);
        if ok {
            ok = match Move::from_gtp(&gtp, remote) {
                Some(mv) => self.game.set_current_node(tip).is_ok() && self.game.play(mv, false).is_ok(),
                None => false,
            };
        }
        if !ok {
            if let Some(n) = self.net.as_mut() {
                n.link.drop_peer(&format!("move {gtp} at {} could not be played on the other board", num.unwrap_or(-1)));
                n.colour = None;
            }
            self.net_status(format!("{peer} sent a move this board cannot play ({gtp} at move {}); disconnected", num.unwrap_or(-1)), true);
            return;
        }
        let cur = self.game.current;
        if let Some(n) = self.net.as_mut() {
            n.tip = cur;
            n.ply += 1;
        }
        if let Some(c) = msg.get("clock").and_then(|v| v.as_array()) {
            let v: Vec<f64> = c.iter().map(|x| x.as_f64().unwrap_or(0.0)).collect();
            self.timer.set_side_state(crate::play::idx(remote), &v);
        }
        self.after_position_change_inner();
        self.note_game_end();
    }

    pub fn net_resign(&mut self) {
        let Some(n) = &self.net else { return };
        let Some(me) = n.colour else { return };
        let tip = n.tip;
        if !self.game.end_states.contains_key(&tip) {
            self.game.end_states.insert(tip, format!("{}+R", other(me).str()));
            if let Some(n) = &self.net {
                n.link.send(&[("t", json!("resign"))]);
            }
            self.net_status("You resigned", false);
        }
    }

    pub fn net_chat(&mut self, text: &str) {
        self.chat_send(text);
    }

    pub fn net_new_game_settings(&mut self, size: &str, komi: f64, handicap: i64, rules: &str) -> Result<(), String> {
        let Some((is_host, connected)) = self.net.as_ref().map(|n| (n.link.is_host, n.link.connected())) else { return Ok(()) };
        if !is_host {
            let m = "In a network game the host sets the board, komi, handicap, rules and clock; leave the game (Network menu) to start your own".to_string();
            self.net_status(m.clone(), false);
            return Err(m);
        }
        self.cfg.set("net/size", json!(size));
        self.cfg.set("net/komi", json!(komi));
        self.cfg.set("net/handicap", json!(handicap));
        self.cfg.set("net/rules", json!(rules));
        let _ = self.cfg.save();
        if self.net_in_game() && connected {
            self.net_new_game_requested();
        } else {
            self.host_board();
        }
        Ok(())
    }

    pub fn net_game_over(&self) -> bool {
        let Some(n) = self.net.as_ref().filter(|n| n.colour.is_some()) else { return false };
        let t = &self.game.tree;
        if n.tip >= t.nodes.len() {
            return false;
        }
        self.game.end_states.contains_key(&n.tip) || (t.is_pass(n.tip).unwrap_or(false) && t.node(n.tip).parent.is_some_and(|p| t.is_pass(p).unwrap_or(false)))
    }

    pub fn net_send_info(&mut self) {
        let Some(n) = self.net.as_ref().filter(|n| n.link.is_host && n.colour.is_some() && n.link.connected()) else { return };
        let root = self.game.tree.node(0);
        let prop = |k: &str| root.properties.get(k).and_then(|v| v.first()).cloned().unwrap_or_default();
        n.link.send(&[("t", json!("info")), ("komi", json!(self.game.komi())), ("rules", json!(prop("RU"))), ("pb", json!(prop("PB"))), ("pw", json!(prop("PW")))]);
    }

    fn net_info_from_host(&mut self, msg: &Message) {
        if !self.net_in_game() {
            return;
        }
        let mut changed = false;
        if let Some(k) = msg.get("komi").and_then(|v| v.as_f64()) {
            if (self.game.komi() - k).abs() > 1e-9 {
                self.game.tree.set_property(0, "KM", vec![format!("{k}")]);
                changed = true;
            }
        }
        if let Some(r) = msg.get("rules").and_then(|v| v.as_str()).filter(|r| !r.is_empty()) {
            let r: String = r.chars().take(40).collect();
            if self.game.tree.node(0).properties.get("RU").and_then(|v| v.first()) != Some(&r) {
                self.game.tree.set_property(0, "RU", vec![r]);
                changed = true;
            }
        }
        for (k, prop) in [("pb", "PB"), ("pw", "PW")] {
            if let Some(name) = msg.get(k).and_then(|v| v.as_str()) {
                let name: String = name.chars().take(60).collect();
                if name.is_empty() {
                    self.game.tree.nodes[0].properties.shift_remove(prop);
                } else {
                    self.game.tree.set_property(0, prop, vec![name]);
                }
            }
        }
        if changed {
            for id in 0..self.game.tree.nodes.len() {
                self.game.tree.clear_analysis(id);
            }
            if let Some(an) = &self.analyzer {
                an.new_game();
            }
            self.request_analysis();
            let peer = self.net.as_ref().map(|n| n.link.peer_name()).unwrap_or_default();
            self.net_status(format!("{peer} changed the game: komi {}, {} rules.", self.game.komi(), self.game.tree.node(0).properties.get("RU").and_then(|v| v.first()).cloned().unwrap_or_default()), false);
        }
    }

    pub(crate) fn net_send_view(&mut self) {
        if !self.net_game_over() {
            return;
        }
        let Some(n) = self.net.as_mut().filter(|n| n.link.is_host && n.link.connected()) else { return };
        let line = self.game.tree.nodes_from_root(n.tip);
        let Some(depth) = line.iter().position(|&id| id == self.game.current) else { return };
        if n.sent_view == Some(depth) {
            return;
        }
        n.sent_view = Some(depth);
        n.link.send(&[("t", json!("view")), ("n", json!(depth))]);
    }

    fn net_view_from_host(&mut self, msg: &Message) {
        if !self.net_game_over() {
            return;
        }
        let Some(tip) = self.net.as_ref().map(|n| n.tip) else { return };
        let Some(depth) = msg.get("n").and_then(|v| v.as_u64()) else { return };
        let line = self.game.tree.nodes_from_root(tip);
        let Some(&node) = line.get(depth as usize) else { return };
        if node != self.game.current && self.game.set_current_node(node).is_ok() {
            self.after_position_change_inner();
        }
    }

    pub fn net_new_game_requested(&mut self) {
        let Some(n) = &self.net else { return };
        if n.link.is_host && n.link.connected() {
            let me = n.colour.unwrap_or(Colour::B);
            self.net_start(other(me));
        } else {
            self.net_status("In a network game only the host starts games -- leave it from the Network menu first", false);
        }
    }
}

pub fn guest_colour(mine: &str, host: &str) -> String {
    if !mine.is_empty() && mine != host && iq_sgwplay::seats::colour_rgb(mine).is_some() {
        return mine.to_string();
    }
    let taken: Vec<String> = [host.to_string()].into_iter().filter(|c| !c.is_empty()).collect();
    iq_sgwplay::seats::free_colour(&taken).unwrap_or("").to_string()
}
