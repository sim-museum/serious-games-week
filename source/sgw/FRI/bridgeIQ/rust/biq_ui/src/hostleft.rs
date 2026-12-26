// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::together::{lan_on, retry_window, HostSide, Net, Role};
use crate::{Ctl, State};
use biq_core::game::Phase;
use biq_core::models::*;
use biq_net::client::Guest;
use biq_net::host::HostTable;
use biq_net::protocol::{self as proto, Heir, Message, MessageType, Succession};
use biq_net::server::{Server, ServerConfig, ServerEvent};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const SEAT_WORDS: [&str; 4] = ["North", "East", "South", "West"];

pub fn heir_wait() -> Duration {
    Duration::from_millis(std::env::var("BIQ_TAKEOVER_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(10_000))
}

pub fn gather_wait() -> Duration {
    Duration::from_millis(std::env::var("BIQ_TAKEOVER_GATHER_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(8_000))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gone {
    pub seat: Seat,
    pub name: String,
    pub words: String,
    pub host: bool,
    pub lost: bool,
}

impl Gone {
    pub fn who(&self) -> String {
        if self.name.trim().is_empty() { format!("The player at {}", SEAT_WORDS[self.seat as usize % 4]) } else { self.name.trim().to_string() }
    }

    pub fn line(&self) -> String {
        let role = if self.host { ", who was running this table," } else { "" };
        let how = if self.lost {
            format!("lost the connection {} and did not come back within {} seconds", self.words, retry_window().0.as_secs())
        } else {
            format!("left {}", self.words)
        };
        format!("{} ({}){role} {how}.", self.who(), SEAT_WORDS[self.seat as usize % 4])
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Prompt {
    pub gone: Vec<Gone>,
    pub abandoned: Option<i64>,
    pub goes_on: Option<i64>,
    pub runner: Option<(Seat, String)>,
    pub me_runs: bool,
    pub i_host: bool,
}

pub fn prompt_text(p: &Prompt) -> (String, String) {
    let names: Vec<String> = p.gone.iter().map(|g| g.who()).collect();
    let title = format!("{} {} left the table", and_list(&names), if names.len() == 1 { "has" } else { "have" });
    let mut t = String::new();
    for g in &p.gone {
        t += &g.line();
        t.push('\n');
    }
    t.push('\n');
    if let Some(n) = p.abandoned {
        t += &format!(
            "Board {n} cannot be finished: only the host's computer held all four hands, and no other computer may see the hidden cards. Board {n} is not scored and does not count in the match. The boards already played keep their scores.\n\n"
        );
    }
    let mut seats: Vec<Seat> = p.gone.iter().map(|g| g.seat).collect();
    seats.sort_unstable();
    seats.dedup();
    let seat_names: Vec<String> = seats.iter().map(|s| SEAT_WORDS[*s as usize % 4].to_string()).collect();
    let runner = if p.me_runs {
        " You now run the table: its rules, the deals and the scoring are yours.".to_string()
    } else if let Some((s, n)) = &p.runner {
        format!(" {} ({}) now runs the table: its rules, the deals and the scoring.", if n.trim().is_empty() { "Another player" } else { n.trim() }, SEAT_WORDS[*s as usize % 4])
    } else {
        String::new()
    };
    let next = match (p.abandoned, p.goes_on) {
        (Some(_), _) => " A new board is dealt.".to_string(),
        (None, Some(n)) => format!(" Board {n} goes on and is scored as usual."),
        _ => String::new(),
    };
    let back = if p.gone.iter().any(|g| !g.host) { format!(" Anyone who left can join again and take their seat back from the computer.") } else { String::new() };
    t += &format!("Continue with computer players: the computer plays {} from now on.{runner}{next}{back}\n\n", and_list(&seat_names));
    if p.i_host {
        t += "Quit to the menu: you leave, and the table closes on this computer. The players who stay are asked the same; whoever continues goes on, and one of them runs the table.\n\n";
    } else {
        t += "Quit to the menu: you leave this table. The others can go on without you.\n\n";
    }
    t += "Each player chooses for themselves: quitting ends only your own game.";
    (title, t)
}

fn and_list(v: &[String]) -> String {
    match v.len() {
        0 => String::new(),
        1 => v[0].clone(),
        n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]),
    }
}

#[derive(Clone, Debug)]
pub struct Takeover {
    pub net_id: u64,
    pub me: Seat,
    pub order: Vec<Heir>,
    pub idx: usize,
    pub until: Instant,
    pub out: Option<Instant>,
    pub failed: bool,
    pub port: u16,
    pub closed: Vec<Seat>,
    pub match_info: Option<Value>,
    pub old_host: (Seat, String),
    pub board_no: i64,
    pub abandoned: bool,
}

#[derive(Clone, Debug)]
pub struct NewHost {
    pub net_id: u64,
    pub chosen: bool,
    pub expect: Vec<Seat>,
    pub gather_until: Option<Instant>,
}

#[derive(Default)]
pub struct LeftUi {
    pub prompt: Option<Prompt>,
    pub notes: Vec<(i64, String)>,
    pub heirs: Option<(u64, Succession)>,
    pub takeover: Option<Takeover>,
    pub new_host: Option<NewHost>,
    pub away: Vec<(Seat, String, Instant)>,
    pub gone: Vec<(Seat, String)>,
}

impl LeftUi {
    pub fn note(&mut self, board: i64, text: String) {
        if !self.notes.iter().any(|(b, t)| *b == board && *t == text) {
            self.notes.push((board, text));
        }
        if self.notes.len() > 64 {
            self.notes.remove(0);
        }
    }

    pub fn notes_for(&self, board: i64) -> Vec<String> {
        self.notes.iter().filter(|(b, _)| *b == board).map(|(_, t)| t.clone()).collect()
    }

    pub fn clear_table(&mut self) {
        self.prompt = None;
        self.heirs = None;
        self.takeover = None;
        self.new_host = None;
        self.away.clear();
        self.gone.clear();
    }

    fn merge(&mut self, g: Gone, p: Prompt) {
        match self.prompt.as_mut() {
            Some(cur) => {
                if !cur.gone.iter().any(|x| x.seat == g.seat && x.name == g.name) {
                    cur.gone.push(g);
                }
                cur.abandoned = cur.abandoned.or(p.abandoned);
                if cur.abandoned.is_some() {
                    cur.goes_on = None;
                } else {
                    cur.goes_on = cur.goes_on.or(p.goes_on);
                }
                if p.runner.is_some() || p.me_runs {
                    cur.runner = p.runner;
                    cur.me_runs = p.me_runs;
                }
                cur.i_host |= p.i_host;
            }
            None => {
                let mut p = p;
                p.gone = vec![g];
                self.prompt = Some(p);
            }
        }
    }
}

pub fn where_words(s: &State) -> (i64, String) {
    let [_, _, _, hh, mm] = crate::annotate_ui::when_now();
    let at = format!("at {hh:02}:{mm:02}");
    match s.game.as_ref() {
        None => (s.board_no, format!("{at}, before the first board")),
        Some(g) => {
            let n = g.board.board_number;
            match g.phase {
                Phase::Bidding => (n, format!("{at}, during the auction of board {n}")),
                Phase::Play => (n, format!("{at}, during the play of board {n} (trick {})", (g.board.tricks.len() + 1).min(13))),
                Phase::Done => (n, format!("{at}, after board {n} was finished")),
            }
        }
    }
}

pub fn succession_match(s: &State) -> Value {
    use crate::matchctl::{Comparison, Scoring, Source};
    let mut v = json!({"serial": s.mc.serial, "scoring": s.table.method, "kept": s.mc.kept});
    if let Some(ss) = s.mc.session.as_ref().filter(|ss| ss.choices.source == Source::DealNumber) {
        let scoring = match ss.choices.scoring {
            Scoring::Rubber => "rubber",
            Scoring::Imp => "imp",
            Scoring::Mp => "mp",
        };
        v["session"] = json!({"total": ss.total, "played": ss.played, "first": ss.first, "num_boards": ss.choices.num_boards, "scoring": scoring, "closed": ss.choices.comparison == Comparison::Closed});
    }
    v
}

fn take_match(s: &mut State, t: &Takeover) {
    use crate::matchctl::{Choices, Comparison, Scoring, Session, Source};
    s.board_no = t.board_no;
    if let Some(serial) = s.mc.host_serial {
        s.mc.serial = serial;
    }
    s.mc.kept = true;
    s.mc.session = None;
    let Some(m) = t.match_info.as_ref().and_then(|m| m.get("session")) else { return };
    let int = |k: &str| m.get(k).and_then(Value::as_i64);
    let scoring = match m.get("scoring").and_then(Value::as_str) {
        Some("rubber") => Scoring::Rubber,
        Some("mp") => Scoring::Mp,
        _ => Scoring::Imp,
    };
    let first = int("first").unwrap_or(1);
    let choices = Choices {
        source: Source::DealNumber,
        start_number: first,
        num_boards: int("num_boards").unwrap_or(16).max(1) as usize,
        scoring,
        keep_table: true,
        comparison: if m.get("closed").and_then(Value::as_bool).unwrap_or(false) { Comparison::Closed } else { Comparison::None },
        ..Default::default()
    };
    let played = int("played").unwrap_or(0).max(0) as usize;
    let played = if t.abandoned { played.saturating_sub(1) } else { played };
    s.mc.choices = choices.clone();
    s.mc.session = Some(Session { choices, total: int("total").map(|x| x.max(0) as usize), played, deals: vec![], pos: 0, records: Default::default(), first });
}

impl Ctl {

    pub fn host_send_succession(&self) {
        let s = self.shared.lock().unwrap();
        let info = succession_match(&s);
        if let Some(Net { role: Role::Host(h), .. }) = s.net.as_ref() {
            h.table.send_succession(Some(info));
        }
    }

    pub fn left_on_host_event(&self, id: u64, ev: &ServerEvent) {
        match ev {
            ServerEvent::Seated { seat, name } => {
                {
                    let mut s = self.shared.lock().unwrap();
                    let started = matches!(s.net.as_ref().filter(|n| n.id == id).map(|n| &n.role), Some(Role::Host(h)) if h.started);
                    if !started {
                        return;
                    }
                    s.left.away.retain(|a| a.0 != *seat);
                    if let Some(i) = s.left.gone.iter().position(|g| g.0 == *seat) {
                        s.left.gone.remove(i);
                        let (board, words) = where_words(&s);
                        let who = if name.trim().is_empty() { "A player".to_string() } else { name.trim().to_string() };
                        let text = format!("{who} joined again {words} and played {} from then on.", SEAT_WORDS[*seat as usize % 4]);
                        s.left.note(board, text.clone());
                        s.note.hint = text;
                    }
                }
                self.host_send_succession();
                self.newhost_check();
            }
            ServerEvent::Left { seat, name, polite } => {
                let gathering = {
                    let mut s = self.shared.lock().unwrap();
                    crate::table_aids::gone(&mut s, *seat);
                    let started = matches!(s.net.as_ref().filter(|n| n.id == id).map(|n| &n.role), Some(Role::Host(h)) if h.started);
                    if !started || !s.children.is_empty() {
                        return;
                    }
                    match s.left.new_host.as_mut().filter(|n| n.net_id == id) {
                        Some(nh) => {
                            nh.expect.retain(|e| e != seat);
                            let (board, words) = where_words(&s);
                            let who = if name.trim().is_empty() { "A player".to_string() } else { name.trim().to_string() };
                            s.left.note(board + 1, format!("{who} ({}) left {words}, while the table changed hands.", SEAT_WORDS[*seat as usize % 4]));
                            s.left.gone.push((*seat, name.clone()));
                            true
                        }
                        None => false,
                    }
                };
                if gathering {
                    self.host_send_succession();
                    self.newhost_check();
                    self.show();
                    return;
                }
                if *polite {
                    self.player_gone(id, *seat, name, false);
                } else {
                    let (total, _) = retry_window();
                    {
                        let mut s = self.shared.lock().unwrap();
                        s.left.away.push((*seat, name.clone(), Instant::now() + total));
                        let who = if name.trim().is_empty() { "A player".to_string() } else { name.trim().to_string() };
                        s.note.hint = format!("{who} ({}) lost the connection: the computer plays that seat while we wait up to {} seconds for them to come back.", SEAT_WORDS[*seat as usize % 4], total.as_secs());
                    }
                    let (me, seat) = (self.clone(), *seat);
                    slint::Timer::single_shot(total, move || me.away_check(id, seat));
                    self.show();
                }
                self.host_send_succession();
            }
            _ => {}
        }
    }

    fn away_check(&self, id: u64, seat: Seat) {
        let name = {
            let mut s = self.shared.lock().unwrap();
            let back = match s.net.as_ref().filter(|n| n.id == id).map(|n| &n.role) {
                Some(Role::Host(h)) => h.table.server.guest_seats().contains(&seat),
                _ => return,
            };
            let Some(i) = s.left.away.iter().position(|a| a.0 == seat) else { return };
            let (_, name, _) = s.left.away.remove(i);
            if back {
                return;
            }
            name
        };
        self.player_gone(id, seat, &name, true);
    }

    fn player_gone(&self, id: u64, seat: Seat, name: &str, lost: bool) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.net.as_ref().map(|n| n.id) != Some(id) {
                return;
            }
            let (board, words) = where_words(&s);
            let going = s.game.as_ref().filter(|g| g.phase != Phase::Done).map(|g| g.board.board_number);
            let g = Gone { seat, name: name.to_string(), words: words.clone(), host: false, lost };
            s.left.note(board, format!("{} The computer played {} from then on.", g.line(), SEAT_WORDS[seat as usize % 4]));
            s.left.gone.push((seat, name.to_string()));
            if let Some(Net { role: Role::Host(h), .. }) = s.net.as_ref() {
                let m = proto::make_player_left(seat, name, &words, lost, true);
                for gs in h.table.server.guest_seats() {
                    if h.table.server.guest_is_rust(gs) {
                        h.table.server.send_to(gs, &m);
                    }
                }
            }
            s.left.merge(g, Prompt { goes_on: going, i_host: true, ..Default::default() });
        }
        self.show();
    }

    pub fn left_guest_message(&self, id: u64, m: &Message) -> bool {
        match m.ty {
            MessageType::Succession => {
                if let Ok(sc) = proto::succession_of(&m.payload) {
                    self.shared.lock().unwrap().left.heirs = Some((id, sc));
                }
                true
            }
            MessageType::PlayerLeft => {
                {
                    let mut s = self.shared.lock().unwrap();
                    if s.net.as_ref().map(|n| n.id) != Some(id) {
                        return true;
                    }
                    let Some(seat) = m.str_of("seat").chars().next().and_then(seat_from_char) else { return true };
                    let lost = m.payload.get("lost").and_then(Value::as_bool).unwrap_or(false);
                    let ask = m.payload.get("ask").and_then(Value::as_bool).unwrap_or(true);
                    let g = Gone { seat, name: m.str_of("name"), words: m.str_of("words"), host: false, lost };
                    crate::table_aids::gone(&mut s, seat);
                    let board = s.game.as_ref().map(|x| x.board.board_number).unwrap_or(s.board_no);
                    let going = s.game.as_ref().filter(|x| x.phase != Phase::Done).map(|x| x.board.board_number);
                    s.left.note(board, format!("{} The computer played {} from then on.", g.line(), SEAT_WORDS[seat as usize % 4]));
                    s.note.hint = g.line();
                    if ask {
                        s.left.merge(g, Prompt { goes_on: going, ..Default::default() });
                    }
                }
                self.show();
                true
            }
            _ => false,
        }
    }

    pub fn host_gone(&self, id: u64, lost: bool, seated: Option<(Seat, String)>) {
        let fallback: Option<String> = {
            let mut s = self.shared.lock().unwrap();
            let Some(net) = s.net.as_ref().filter(|n| n.id == id) else { return };
            let Role::Guest(g) = &net.role else { return };
            let host_name = g.host_name.clone();
            let host_seat = s.left.heirs.as_ref().filter(|(i, _)| *i == id).map(|(_, sc)| sc.host_seat);
            if let Some(hs) = host_seat {
                crate::table_aids::gone(&mut s, hs);
            }
            let Some(net) = s.net.as_ref().filter(|n| n.id == id) else { return };
            let Role::Guest(g) = &net.role else { return };
            let ok = s.child.is_none() && g.started && g.seat.is_some();
            let heirs = s.left.heirs.clone().filter(|(i, _)| *i == id).map(|(_, sc)| sc);
            match (ok, heirs) {
                (true, Some(sc)) if sc.order.iter().any(|h| Some(h.seat) == g.seat) => {
                    let me = g.seat.unwrap();
                    let host_addr = g.cfg.host.clone();
                    let order: Vec<Heir> = sc.order_for(&host_addr).into_iter().filter(|h| h.seat != sc.host_seat).collect();
                    let old_name = if sc.host_name.trim().is_empty() { host_name.clone() } else { sc.host_name.clone() };
                    let (board, words) = where_words(&s);
                    let abandoned = s.game.as_ref().filter(|x| x.phase != Phase::Done).map(|x| x.board.board_number);
                    let board_no = s.game.as_ref().map(|x| x.board.board_number).unwrap_or(s.board_no);
                    if abandoned.is_some() {
                        if let Some(Net { role: Role::Guest(g), .. }) = s.net.as_mut() {
                            g.table.game = None;
                        }
                        s.game = None;
                        s.rooms.cancel();
                        s.reset_board();
                    }
                    if let Some(Net { role: Role::Guest(g), .. }) = s.net.as_mut() {
                        for p in g.people.iter_mut().filter(|p| seat_from_char(p.0) == Some(sc.host_seat)) {
                            p.1 = None;
                        }
                    }
                    let gone = Gone { seat: sc.host_seat, name: old_name.clone(), words, host: true, lost };
                    let thrown = abandoned.map(|n| format!(" Board {n} was not finished: it was not scored and did not count in the match.")).unwrap_or_default();
                    s.left.note(board_no + 1, format!("{}{thrown}", gone.line()));
                    let _ = board;
                    let (runner, me_runs) = match &seated {
                        Some((rs, rn)) => (Some((*rs, rn.clone())), *rs == me),
                        None => (order.first().map(|h| (h.seat, h.name.clone())), order.first().is_some_and(|h| h.seat == me)),
                    };
                    s.left.merge(gone, Prompt { abandoned, runner, me_runs, ..Default::default() });
                    let who_left = if old_name.trim().is_empty() { "The host".to_string() } else { old_name.trim().to_string() };
                    s.note.status = match abandoned {
                        Some(n) => format!("{who_left} has left the table: board {n} cannot be finished."),
                        None => format!("{who_left} has left the table."),
                    };
                    s.note.thinking = false;
                    if seated.is_none() {
                        let net = s.net.as_mut().unwrap();
                        net.retry = None;
                        if let Role::Guest(g) = &mut net.role {
                            g.connected = false;
                        }
                        s.left.takeover = Some(Takeover {
                            net_id: id,
                            me,
                            order,
                            idx: 0,
                            until: Instant::now() + heir_wait(),
                            out: None,
                            failed: false,
                            port: sc.port,
                            closed: sc.closed.clone(),
                            match_info: sc.match_info.clone(),
                            old_host: (sc.host_seat, old_name),
                            board_no,
                            abandoned: abandoned.is_some(),
                        });
                    } else {
                        s.left.heirs = None;
                    }
                    None
                }
                _ => Some(host_name),
            }
        };
        match fallback {
            Some(h) => self.net_lost(id, &h),
            None => {
                self.show();
                if seated.is_none() {
                    self.takeover_step(id);
                }
            }
        }
    }

    fn takeover_step(&self, id: u64) {
        enum Do {
            Host(Takeover),
            Try(biq_net::client::GuestConfig),
            Wait,
            Lost(String),
            Nothing,
        }
        let d = {
            let mut s = self.shared.lock().unwrap();
            let Some(mut t) = s.left.takeover.clone().filter(|t| t.net_id == id) else { return };
            let net_ok = matches!(s.net.as_ref().filter(|n| n.id == id).map(|n| &n.role), Some(Role::Guest(_)));
            if !net_ok {
                s.left.takeover = None;
                return;
            }
            let d = loop {
                let Some(cand) = t.order.get(t.idx).cloned() else { break Do::Lost(t.old_host.1.clone()) };
                if cand.seat == t.me {
                    break Do::Host(t.clone());
                }
                if Instant::now() >= t.until {
                    t.idx += 1;
                    t.until = Instant::now() + heir_wait();
                    t.out = None;
                    t.failed = false;
                    continue;
                }
                if t.out.is_some_and(|at| !t.failed && at.elapsed() < Duration::from_secs(5)) {
                    break Do::Wait;
                }
                let Some(Net { role: Role::Guest(g), .. }) = s.net.as_mut() else { break Do::Nothing };
                let mut cfg = g.cfg.clone();
                cfg.host = cand.addr.clone();
                cfg.port = t.port;
                cfg.seat = Some(t.me);
                g.cfg = cfg.clone();
                t.out = Some(Instant::now());
                t.failed = false;
                break Do::Try(cfg);
            };
            if matches!(d, Do::Lost(_)) {
                s.left.takeover = None;
            } else {
                s.left.takeover = Some(t);
            }
            d
        };
        let again = |me: &Ctl, ms: u64| {
            let me = me.clone();
            slint::Timer::single_shot(Duration::from_millis(ms), move || me.takeover_step(id));
        };
        match d {
            Do::Nothing => {}
            Do::Lost(h) => self.net_lost(id, &h),
            Do::Wait => again(self, 300),
            Do::Try(cfg) => {
                let (guest, rx) = Guest::start(cfg);
                {
                    let mut s = self.shared.lock().unwrap();
                    if let Some(Net { role: Role::Guest(g), .. }) = s.net.as_mut().filter(|n| n.id == id) {
                        g.guest = guest;
                    }
                }
                self.spawn_guest_events(id, rx);
                again(self, 300);
            }
            Do::Host(t) => {
                if !self.become_host(&t) {
                    let mut s = self.shared.lock().unwrap();
                    if let Some(x) = s.left.takeover.as_mut() {
                        x.idx += 1;
                        x.until = Instant::now() + heir_wait();
                        x.out = None;
                    }
                    drop(s);
                    again(self, 0);
                }
            }
        }
    }

    pub(crate) fn takeover_attempt_failed(s: &mut State, id: u64) -> bool {
        match s.left.takeover.as_mut().filter(|t| t.net_id == id) {
            Some(t) => {
                t.failed = true;
                true
            }
            None => false,
        }
    }

    fn become_host(&self, t: &Takeover) -> bool {
        let (name, colour, env, settings) = {
            let s = self.shared.lock().unwrap();
            let Some(net) = s.net.as_ref().filter(|n| n.id == t.net_id) else { return true };
            let Ok(env) = s.env.clone() else { return false };
            (net.name.clone(), s.me_colour.clone(), env, s.settings.clone())
        };
        let mut cfg = ServerConfig::new(&name, t.me);
        cfg.port = t.port;
        cfg.address = None;
        cfg.closed = t.closed.clone();
        cfg.colour = colour;
        cfg.palette = iq_sgwplay::seats::PLAYER_COLOURS.iter().map(|c| c.0.to_string()).collect();
        let mut started = None;
        for _ in 0..20 {
            match Server::start(cfg.clone()) {
                Ok(x) => {
                    started = Some(x);
                    break;
                }
                Err(_) => std::thread::sleep(Duration::from_millis(50)),
            }
        }
        let Some((server, rx)) = started else { return false };
        let port = server.port();
        let server = Arc::new(server);
        let beacon = if lan_on() { crate::together::host_beacon(&server, &name, port) } else { None };
        let (nid, chosen) = {
            let mut s = self.shared.lock().unwrap();
            s.net_id += 1;
            let nid = s.net_id;
            take_match(&mut s, t);
            let table = HostTable::new(server, env, settings, Some(t.me));
            s.human = t.me;
            s.net = Some(Net {
                id: nid,
                name: name.clone(),
                role: Role::Host(Box::new(HostSide { table, beacon, votes: BTreeSet::new(), started: true, port, addresses: iq_sgwplay::browser::room_addresses(), closed: t.closed.clone(), local: false })),
                room: false,
                room_status: String::new(),
                room_error: String::new(),
                voted: false,
                vote_note: String::new(),
                clears: 0,
                retry: None,
                add: None,
            });
            s.left.takeover = None;
            s.left.heirs = None;
            s.left.away.clear();
            s.left.gone = vec![(t.old_host.0, t.old_host.1.clone())];
            let chosen = s.left.prompt.is_none();
            let expect: Vec<Seat> = t.order.iter().map(|h| h.seat).filter(|x| *x != t.me).collect();
            let nobody_else = expect.is_empty();
            s.left.new_host = Some(NewHost { net_id: nid, chosen, expect, gather_until: chosen.then(|| Instant::now() + gather_wait()) });
            if let Some(p) = s.left.prompt.as_mut() {
                p.me_runs = true;
                p.runner = Some((t.me, name.clone()));
            }
            let who = if name.trim().is_empty() { "A player".to_string() } else { name.trim().to_string() };
            s.left.note(t.board_no + 1, format!("{who} ({}) ran the table from then on, with the computer in the empty seats.", SEAT_WORDS[t.me as usize % 4]));
            if chosen {
                s.note.status = if nobody_else { "You run the table now.".into() } else { "You run the table now: waiting for the others to sit down again ...".into() };
            }
            (nid, chosen)
        };
        let me = self.clone();
        std::thread::spawn(move || {
            while let Ok(ev) = rx.recv() {
                let me = me.clone();
                if slint::invoke_from_event_loop(move || me.net_host_event_pub(nid, ev)).is_err() {
                    break;
                }
            }
        });
        if chosen {
            let me = self.clone();
            slint::Timer::single_shot(gather_wait(), move || me.newhost_check());
        }
        self.show();
        true
    }

    pub fn newhost_check(&self) {
        let go = {
            let mut s = self.shared.lock().unwrap();
            let Some(nh) = s.left.new_host.clone() else { return };
            let seated = match s.net.as_ref().filter(|n| n.id == nh.net_id).map(|n| &n.role) {
                Some(Role::Host(h)) => h.table.server.guest_seats(),
                _ => {
                    s.left.new_host = None;
                    return;
                }
            };
            if !nh.chosen {
                return;
            }
            let all = nh.expect.iter().all(|e| seated.contains(e));
            let late = nh.gather_until.is_some_and(|u| Instant::now() >= u);
            if all || late {
                s.left.new_host = None;
                true
            } else {
                false
            }
        };
        if go {
            self.net_deal_pub();
            self.host_send_succession();
        }
    }

    pub fn left_choose(&self, cont: bool) {
        let gather = {
            let mut s = self.shared.lock().unwrap();
            if s.left.prompt.take().is_none() {
                return;
            }
            let mut gather = false;
            if cont {
                if let Some(nh) = s.left.new_host.as_mut() {
                    nh.chosen = true;
                    nh.gather_until = Some(Instant::now() + gather_wait());
                    gather = true;
                }
                s.note.hint = "You play on: the computer has the empty seats.".into();
            }
            gather
        };
        if let Some(w) = self.win.upgrade() {
            w.set_lp_open(false);
            w.invoke_focus_host();
        }
        if !cont {
            self.net_leave();
            self.open_lobby(None);
            return;
        }
        if gather {
            let me = self.clone();
            slint::Timer::single_shot(gather_wait(), move || me.newhost_check());
            self.newhost_check();
        }
        self.net_drive();
    }

    pub fn show_left(&self, w: &crate::MainWindow, s: &State) {
        match s.left.prompt.as_ref() {
            Some(p) => {
                let (title, text) = prompt_text(p);
                if !w.get_lp_open() {
                    w.set_lp_focus(0);
                }
                w.set_lp_title(title.into());
                w.set_lp_text(biq_core::bidding_systems::display_text(&text).into());
                w.set_lp_open(true);
            }
            None => w.set_lp_open(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gone(seat: Seat, name: &str, host: bool) -> Gone {
        Gone { seat, name: name.into(), words: "at 21:04, during the play of board 5 (trick 6)".into(), host, lost: false }
    }

    #[test]
    fn the_host_leaving_mid_board_says_the_board_is_thrown_away_and_who_runs_the_table() {
        let p = Prompt { gone: vec![gone(EAST, "Ann", true)], abandoned: Some(5), runner: Some((NORTH, "Bob".into())), ..Default::default() };
        let (title, text) = prompt_text(&p);
        assert_eq!(title, "Ann has left the table");
        assert!(text.starts_with("Ann (East), who was running this table, left at 21:04, during the play of board 5 (trick 6)."), "{text}");
        assert!(text.contains("Board 5 cannot be finished") && text.contains("not scored and does not count in the match"), "{text}");
        assert!(text.contains("Continue with computer players: the computer plays East from now on. Bob (North) now runs the table"), "{text}");
        assert!(text.contains("A new board is dealt.") && text.contains("Quit to the menu: you leave this table."), "{text}");
        assert!(text.contains("quitting ends only your own game"), "{text}");
    }

    #[test]
    fn a_guest_leaving_lets_the_board_go_on_and_two_are_named() {
        let mut ui = LeftUi::default();
        ui.merge(gone(WEST, "Carl", false), Prompt { goes_on: Some(5), i_host: true, ..Default::default() });
        ui.merge(gone(SOUTH, "Dee", false), Prompt { goes_on: Some(5), ..Default::default() });
        let (title, text) = prompt_text(ui.prompt.as_ref().unwrap());
        assert_eq!(title, "Carl and Dee have left the table");
        assert!(text.contains("the computer plays South and West from now on. Board 5 goes on and is scored as usual."), "{text}");
        assert!(text.contains("take their seat back"), "{text}");
        assert!(text.contains("the table closes on this computer"), "{text}");
        assert!(!text.contains("cannot be finished"), "{text}");
    }

    #[test]
    fn notes_are_kept_per_board() {
        let mut ui = LeftUi::default();
        ui.note(5, "a".into());
        ui.note(5, "a".into());
        ui.note(6, "b".into());
        assert_eq!(ui.notes_for(5), vec!["a".to_string()]);
        assert_eq!(ui.notes_for(6), vec!["b".to_string()]);
    }
}
