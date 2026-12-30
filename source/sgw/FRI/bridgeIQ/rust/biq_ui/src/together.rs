// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{view, Ctl, MainWindow, RoomRow};
use biq_core::game::{self, Actor, Game, Phase};
use biq_core::models::*;
use biq_net::client::{Guest, GuestConfig, GuestEvent};
use biq_net::guest::{GuestTable, Update};
use biq_net::host::{Answer, Applied, HostTable, Job, Who};
use biq_net::protocol::{self as proto, Message, MessageType};
use biq_net::server::{Server, ServerConfig, ServerEvent};
use iq_sgwplay::beacon::{self, Beacon};
use iq_sgwplay::browser::Browser;
use iq_sgwplay::discovery::parse_address;
use iq_sgwplay::lobby::{LobbyModel, LobbyView};
use iq_sgwplay::seats::{plan_from_env, Plan, Rules, KEYBOARD};
use serde_json::json;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const GAME_ID: &str = "bridgeiq";
pub(crate) const COMPUTER: &str = "(computer)";

pub fn rules() -> Rules {
    crate::seating::rules()
}

#[derive(Clone, Debug, PartialEq)]
pub enum StartAction {
    ApplyPlan(Plan),
    OpenLobby,
    Nothing,
}

pub fn lobby_on_start() -> StartAction {
    lobby_on_start_with(plan_from_env(), std::env::var("SGW_LOBBY").is_ok_and(|v| !v.is_empty()))
}

pub fn lobby_on_start_with(plan: Option<Plan>, lobby_env: bool) -> StartAction {
    match plan {
        Some(p) => StartAction::ApplyPlan(p),
        None if lobby_env => StartAction::OpenLobby,
        None => StartAction::Nothing,
    }
}

pub(crate) fn lan_on() -> bool {
    std::env::var("BIQ_LAN").map_or(true, |v| v != "0")
}

pub struct HostSide {
    pub table: HostTable,
    pub beacon: Option<Beacon>,
    pub votes: BTreeSet<Seat>,
    pub started: bool,
    pub port: u16,
    pub addresses: Vec<(String, String)>,
    pub closed: Vec<Seat>,
    pub local: bool,
}

pub struct GuestSide {
    pub guest: Guest,
    pub table: GuestTable,
    pub seat: Option<Seat>,
    pub host_name: String,
    pub people: Vec<(char, Option<String>)>,
    pub colours: Vec<(char, String)>,
    pub started: bool,
    pub connected: bool,
    pub target: String,
    pub auto_seat: u8,
    pub cfg: GuestConfig,
}

#[derive(Clone, Debug)]
pub struct Retry {
    pub until: std::time::Instant,
    pub every: Duration,
    pub host: String,
    pub attempts: u32,
}

pub fn retry_window() -> (Duration, Duration) {
    let secs = std::env::var("BIQ_RETRY_SECONDS").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(30.0);
    let ms = std::env::var("BIQ_RETRY_MS").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(3000);
    (Duration::from_secs_f64(secs), Duration::from_millis(ms))
}

pub enum Role {
    Host(Box<HostSide>),
    Guest(Box<GuestSide>),
}

pub struct Net {
    pub id: u64,
    pub name: String,
    pub role: Role,
    pub room: bool,
    pub room_status: String,
    pub room_error: String,
    pub voted: bool,
    pub vote_note: String,
    pub clears: u32,
    pub retry: Option<Retry>,
    pub add: Option<AddState>,
}

pub struct AddState {
    pub here: iq_lobby::AddHere,
    pub host: String,
    pub port: i64,
    pub password: String,
    pub devices: Vec<String>,
}

impl Net {
    pub fn is_host(&self) -> bool {
        matches!(self.role, Role::Host(_))
    }

    pub fn who(&self) -> [String; 4] {
        let mut out: [String; 4] = Default::default();
        let map: Vec<(char, Option<String>)> = match &self.role {
            Role::Host(h) => h.table.server.seat_map(),
            Role::Guest(g) => g.people.clone(),
        };
        for (c, n) in map {
            if let (Some(s), Some(n)) = (seat_from_char(c), n) {
                if n != COMPUTER {
                    out[s as usize] = n;
                }
            }
        }
        if let Role::Host(h) = &self.role {
            if let Some(l) = h.table.local {
                out[l as usize] = self.name.clone();
            }
        }
        out
    }
}

fn names_of(who: &[String; 4], seats: &BTreeSet<Seat>) -> Vec<String> {
    seats.iter().map(|s| if who[*s as usize].is_empty() { seat_to_char(*s).to_string() } else { who[*s as usize].clone() }).collect()
}

fn mover(g: &Game) -> Seat {
    match (g.phase, g.contract) {
        (Phase::Play, Some(c)) if g.to_act == seat_partner(c.declarer) => c.declarer,
        _ => g.to_act,
    }
}

pub fn status_text(g: &Game, net: &Net, thinking: bool) -> String {
    let who = net.who();
    let name = |s: Seat| -> String {
        if who[s as usize].is_empty() { format!("the computer ({})", seat_to_char(s)) } else { format!("{} ({})", who[s as usize], seat_to_char(s)) }
    };
    let base = match (g.phase, g.actor()) {
        (Phase::Done, _) => {
            let vote = if net.vote_note.is_empty() { String::new() } else { format!(" {}", net.vote_note) };
            return if net.voted { format!("You are ready for the next board: waiting for the others.{vote}") } else { format!("Board finished. Press Ready for the next board.{vote}") };
        }
        (Phase::Bidding, Actor::Human(s)) => format!("Your bid ({})", seat_to_char(s)),
        (Phase::Play, Actor::Human(s)) => {
            if s == g.human { format!("Your play ({})", seat_to_char(s)) } else { format!("Your play from {} (dummy)", SEAT_WORDS[s as usize]) }
        }
        (Phase::Bidding, _) => format!("Waiting for {} to bid", name(g.to_act)),
        (Phase::Play, _) => format!("Waiting for {} to play{}", name(mover(g)), if mover(g) != g.to_act { " dummy" } else { "" }),
    };
    if thinking { format!("{base} ...") } else { base }
}

const SEAT_WORDS: [&str; 4] = ["North", "East", "South", "West"];

fn score_fn(env: &game::Env) -> impl Fn(&Contract, i32, bool) -> i64 {
    game::engine_score(env)
}

pub fn complete_original(g: &mut Game) {
    let mut per: [Vec<Card>; 4] = Default::default();
    for t in g.board.tricks.iter().chain(g.board.current_trick.iter()) {
        for (i, c) in t.cards.iter().enumerate() {
            per[(t.leader as usize + i) % 4].push(*c);
        }
    }
    for s in 0..4usize {
        let mut cards = per[s].clone();
        if let Some(h) = &g.board.hands[s] {
            for c in &h.cards {
                if !cards.contains(c) {
                    cards.push(*c);
                }
            }
        }
        if cards.len() > g.original[s].len() {
            g.original[s] = game::sorted_cards(&cards);
        }
    }
}

impl Ctl {

    pub fn my_name(&self) -> String {
        std::env::var("SGW_NAME").ok().filter(|n| !n.trim().is_empty()).unwrap_or_default()
    }

    pub fn net_active(&self) -> bool {
        self.shared.lock().unwrap().net.is_some()
    }

    pub fn open_lobby(&self, mode: Option<&str>) {
        let pads = crate::pad::pads();
        self.shared.lock().unwrap().pad.list = pads.clone();
        let mut m = LobbyModel::new(rules(), None, &self.my_name(), pads, iq_sgwplay::screens::labels().len() as i64).with_screen_labels(iq_sgwplay::screens::labels()).with_colours(vec![(0x33, 0x66, 0x33), (0x33, 0x44, 0x88), (0x33, 0x66, 0x33), (0x33, 0x44, 0x88)]).with_setup();
        if let Some(k) = mode {
            m.set_mode_key(k);
        }
        let browser = if lan_on() { Browser::new(Some(GAME_ID)) } else { Browser::silent(Some(GAME_ID)) };
        if !browser.error.is_empty() {
            m.seek_note = format!("Not listening for games on the local network: {}", browser.error);
        }
        {
            let mut s = self.shared.lock().unwrap();
            s.lobby_browser = Some(browser);
            s.lobby = Some(m);
        }
        self.show();
        self.lobby_tick();
    }

    fn lobby_tick(&self) {
        let changed = {
            let mut s = self.shared.lock().unwrap();
            let State { lobby, lobby_browser, .. } = &mut *s;
            let (Some(l), Some(b)) = (lobby.as_mut(), lobby_browser.as_mut()) else { return };
            if b.poll(Instant::now()) {
                l.set_found(b.games());
                true
            } else {
                false
            }
        };
        if changed {
            self.show();
        }
        let me = self.clone();
        slint::Timer::single_shot(Duration::from_millis(300), move || me.lobby_tick());
    }

    pub fn lobby_without_setup(&self) {
        if let Some(l) = self.shared.lock().unwrap().lobby.as_mut() {
            l.without_setup();
        }
        self.show();
    }

    pub fn close_lobby(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            s.lobby = None;
            s.lobby_browser = None;
        }
        self.show();
    }

    pub fn lobby_finish(&self) {
        let plan = {
            let mut s = self.shared.lock().unwrap();
            match s.lobby.as_mut() {
                Some(l) => match l.accepted.clone() {
                    Some(p) => Ok(p),
                    None => l.accept(),
                },
                None => return,
            }
        };
        match plan {
            Ok(p) => {
                let ok = self.shared.lock().unwrap().lobby.as_mut().is_none_or(|l| l.check_join(&p));
                if !ok {
                    self.show();
                    return;
                }
                self.close_lobby();
                self.apply_plan(&p);
            }
            Err(_) => self.show(),
        }
    }

    pub fn run_start_action(&self, action: StartAction) {
        match action {
            StartAction::ApplyPlan(p) => self.apply_plan(&p),
            StartAction::OpenLobby => {
                self.start();
                self.open_lobby(None);
            }
            StartAction::Nothing => self.start(),
        }
    }

    pub fn apply_plan(&self, plan: &Plan) {
        self.net_leave_quiet();
        self.pad_detach_all();
        let me = if plan.name.is_empty() { self.my_name() } else { plan.name.clone() };
        {
            let mut s = self.shared.lock().unwrap();
            let main = plan.main_seat();
            let (n, c) = if plan.mode == "join" { (me.clone(), plan.colour.clone()) } else { (main.map(|m| m.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| me.clone()), main.map(|m| m.colour.clone()).unwrap_or_default()) };
            s.me_name = n;
            s.me_colour = c;
        }
        if let Some(main) = plan.main_seat() {
            if main.device != KEYBOARD && !main.device.is_empty() {
                self.pad_attach(&main.device);
            }
        }
        let copies = if plan.mode == "join" { !plan.extra.is_empty() } else { !plan.child_seats().is_empty() };
        if let (true, Some(main)) = (copies, plan.main_seat()) {
            self.seat_placed(main.screen);
            let copy_screens: Vec<i64> = if plan.mode == "join" { plan.extra.iter().map(|e| e.screen).collect() } else { plan.child_seats().iter().map(|s| s.screen).collect() };
            self.shared.lock().unwrap().wm.tile = crate::local::window_places(main.screen, &copy_screens).first().copied();
            self.place_seat_window(main.screen);
        }
        match plan.mode.as_str() {
            "join" => {
                let (h, p) = parse_address(&plan.address, crate::seating::DEFAULT_PORT);
                let (Some(h), Some(p)) = (h, p) else {
                    self.say("That address is not one I can read: host, or host:port.");
                    return;
                };
                self.net_join(&me, &h, p as u16, &plan.password);
                if !plan.extra.is_empty() {
                    let extras: Vec<iq_sgwplay::seats::Seat> = plan.extra.iter().map(|e| iq_sgwplay::seats::Seat { index: -1, ..e.clone() }).collect();
                    self.start_copies(&extras, &h, p, &plan.password);
                }
            }
            "host" => {
                let Some(main) = plan.main_seat().cloned() else { return };
                let seat = main.index as Seat;
                let name = if main.name.is_empty() { me } else { main.name.clone() };
                let children: Vec<iq_sgwplay::seats::Seat> = plan.child_seats().into_iter().cloned().collect();
                let is_child_seat = |i: i64| children.iter().any(|c| c.index == i);
                let closed: Vec<Seat> = plan.seats.iter().filter(|s| (s.kind == "ai" || (s.kind == "here" && s.index != main.index)) && s.index != main.index && !is_child_seat(s.index)).map(|s| s.index as Seat).collect();
                let port = if plan.port != 0 { plan.port } else { crate::seating::DEFAULT_PORT };
                self.net_host(&name, seat, port as u16, &plan.password, closed);
                if !children.is_empty() {
                    if let Some(real) = self.net_port() {
                        self.start_copies(&children, "127.0.0.1", real as i64, &plan.password);
                    }
                }
            }
            _ => {
                let children: Vec<iq_sgwplay::seats::Seat> = plan.child_seats().into_iter().cloned().collect();
                if children.is_empty() {
                    if let Some(sg) = crate::seating::from_plan(plan) {
                        self.set_seating(sg.seat, sg.partner_human);
                        self.set_partner_computer(sg.partner_computer);
                        self.new_deal();
                    }
                    return;
                }
                let Some(main) = plan.main_seat().cloned() else { return };
                let seat = main.index as Seat;
                let name = if main.name.is_empty() { me } else { main.name.clone() };
                let closed: Vec<Seat> = plan.seats.iter().filter(|s| s.kind == "ai").map(|s| s.index as Seat).collect();
                let token = crate::local::token();
                self.net_host_with(&name, seat, 0, &token, closed, true);
                let Some(port) = self.net_port() else { return };
                self.shared.lock().unwrap().local_wait = Some(children.iter().map(|c| c.index as Seat).collect());
                self.start_copies(&children, "127.0.0.1", port as i64, &token);
                self.say(&format!("Opening {} more player{} on their monitors ...", children.len(), if children.len() == 1 { "" } else { "s" }));
            }
        }
    }

    pub fn net_port(&self) -> Option<u16> {
        match self.shared.lock().unwrap().net.as_ref().map(|n| &n.role) {
            Some(Role::Host(h)) => Some(h.port),
            _ => None,
        }
    }

    pub fn say(&self, text: &str) {
        self.shared.lock().unwrap().note.status = text.to_string();
        self.show();
    }

    pub fn net_host(&self, name: &str, seat: Seat, port: u16, password: &str, closed: Vec<Seat>) {
        self.net_host_with(name, seat, port, password, closed, false);
    }

    pub fn net_host_with(&self, name: &str, seat: Seat, port: u16, password: &str, closed: Vec<Seat>, local: bool) {
        let env = match self.shared.lock().unwrap().env.clone() {
            Ok(e) => e,
            Err(e) => {
                self.say(&format!("Cannot host: {e}"));
                return;
            }
        };
        let mut cfg = ServerConfig::new(name, seat);
        cfg.port = port;
        cfg.address = if local { Some("127.0.0.1".into()) } else { None };
        cfg.password = password.into();
        cfg.closed = closed.clone();
        {
            let s = self.shared.lock().unwrap();
            cfg.colour = s.me_colour.clone();
        }
        cfg.palette = iq_sgwplay::seats::PLAYER_COLOURS.iter().map(|c| c.0.to_string()).collect();
        let (server, rx) = match Server::start(cfg) {
            Ok(x) => x,
            Err(e) => {
                self.say(&format!("Could not host: {e}"));
                return;
            }
        };
        let real_port = server.port();
        let server = Arc::new(server);
        let beacon = if lan_on() && !local { host_beacon(&server, name, real_port) } else { None };
        let id = {
            let mut s = self.shared.lock().unwrap();
            s.net_id += 1;
            let table = HostTable::new(server, env, s.settings.clone(), Some(seat));
            s.human = seat;
            s.partner_human = false;
            s.epoch += 1;
            s.game = None;
            s.history.clear();
            s.score_open = false;
            s.note = view::Note::default();
            let mut votes = BTreeSet::new();
            votes.clear();
            s.cx.chat.clear();
            s.net = Some(Net {
                id: s.net_id,
                name: name.to_string(),
                role: Role::Host(Box::new(HostSide { table, beacon, votes, started: false, port: real_port, addresses: iq_sgwplay::browser::room_addresses(), closed, local })),
                room: !local,
                room_status: "Waiting for guests to join...".into(),
                room_error: String::new(),
                voted: false,
                vote_note: String::new(),
                clears: 0,
                retry: None,
                add: (!local).then(|| AddState { here: iq_lobby::AddHere::new(vec![], vec![]), host: "127.0.0.1".into(), port: real_port as i64, password: password.to_string(), devices: vec![] }),
            });
            s.net_id
        };
        self.room_add_refresh();
        let me = self.clone();
        std::thread::spawn(move || {
            while let Ok(ev) = rx.recv() {
                let me = me.clone();
                if slint::invoke_from_event_loop(move || me.net_host_event(id, ev)).is_err() {
                    break;
                }
            }
        });
        self.show();
    }

    pub(crate) fn net_deal_pub(&self) {
        self.net_deal();
    }

    pub(crate) fn net_host_event_pub(&self, id: u64, ev: ServerEvent) {
        self.net_host_event(id, ev);
    }

    pub fn room_start(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(net) = s.net.as_mut() else { return };
            let Role::Host(h) = &mut net.role else { return };
            h.table.start_game();
            h.started = true;
            net.room = false;
        }
        self.net_deal();
    }

    fn net_deal(&self) {
        if crate::matchctl::guard_new_deal(self) {
            let mut s = self.shared.lock().unwrap();
            if let Some(net) = s.net.as_mut() {
                net.voted = false;
                if let Role::Host(h) = &mut net.role {
                    h.votes.clear();
                }
            }
            return;
        }
        {
            let mut s = self.shared.lock().unwrap();
            let Ok(env) = s.env.clone() else { return };
            let (n, made) = s.mc_next(&env, true);
            let g = match made {
                Ok(g) => g,
                Err(e) => {
                    s.note = view::Note { error: Some(format!("Could not deal board {n}: {e}")), ..Default::default() };
                    drop(s);
                    self.show();
                    return;
                }
            };
            s.reset_board();
            let log_to = s.ensure_log().map(|p| p.display().to_string());
            let swap = s.settings.swap_ns_declarer;
            let State { net, game, .. } = &mut *s;
            let Some(net) = net.as_mut() else { return };
            net.voted = false;
            net.vote_note.clear();
            let Role::Host(h) = &mut net.role else { return };
            h.votes.clear();
            h.table.settings.swap_ns_declarer = swap;
            h.table.log_to = log_to;
            h.table.deal(g);
            *game = h.table.game.clone();
        }
        self.host_send_succession();
        self.rooms_start();
        self.net_drive();
    }

    fn net_host_event(&self, id: u64, ev: ServerEvent) {
        if let ServerEvent::Message { msg, .. } = &ev {
            if msg.ty == MessageType::ChatMessage {
                self.chat_push(&crate::commands_extra::chat_line(msg));
            }
        }
        let mut claim_for: Option<Seat> = None;
        let mut relay_clear = false;
        let mut left: Option<String> = None;
        let notice = match &ev {
            ServerEvent::Seated { seat, name } => Some(format!("{} joined ({}).", if name.trim().is_empty() { "A player" } else { name.trim() }, SEAT_WORDS[*seat as usize % 4])),
            ServerEvent::Left { seat, name, .. } => Some(format!("{} ({}) left.", if name.trim().is_empty() { "A player" } else { name.trim() }, SEAT_WORDS[*seat as usize % 4])),
            _ => None,
        };
        {
            let mut s = self.shared.lock().unwrap();
            let State { net, game, .. } = &mut *s;
            let Some(net) = net.as_mut().filter(|n| n.id == id) else { return };
            let Role::Host(h) = &mut net.role else { return };
            if let ServerEvent::Refused { words } = &ev {
                left = Some(words.clone());
            }
            if let ServerEvent::Left { seat, name, .. } = &ev {
                let who = if name.trim().is_empty() { "A player".to_string() } else { name.trim().to_string() };
                left = Some(if h.started {
                    format!("{who} ({}) has left the table: the computer plays that seat from now on. The scores are kept.", SEAT_WORDS[*seat as usize % 4])
                } else {
                    format!("{who} ({}) has left the waiting room: the seat is free again.", SEAT_WORDS[*seat as usize % 4])
                });
            }
            match &ev {
                ServerEvent::Message { seat, msg } if msg.ty == MessageType::NextBoardVote => {
                    h.votes.insert(*seat);
                }
                ServerEvent::Message { seat, msg } if msg.ty == MessageType::ClaimMade => {
                    if msg.payload.get("request").and_then(|v| v.as_bool()).unwrap_or(false) {
                        claim_for = Some(*seat);
                    }
                }
                ServerEvent::Message { seat, msg } if msg.ty == MessageType::TrickClear => {
                    h.table.server.broadcast(msg, Some(*seat));
                    relay_clear = true;
                }
                ServerEvent::Left { .. } | ServerEvent::Seated { .. } => {
                    h.table.on_event(&ev);
                }
                _ => {
                    h.table.on_event(&ev);
                }
            }
            if matches!(ev, ServerEvent::Message { .. }) && !matches!(&ev, ServerEvent::Message { msg, .. } if msg.ty == MessageType::BidMade || msg.ty == MessageType::CardPlayed) {
            }
            if let Some(g) = h.table.game.as_ref() {
                let tricks_before = game.as_ref().map(|x| x.board.tricks.len()).unwrap_or(0);
                if g.board.tricks.len() > tricks_before && g.phase == Phase::Play {
                    s.pause_next = true;
                }
            }
            let State { net, game, .. } = &mut *s;
            if let Some(Net { role: Role::Host(h), .. }) = net.as_mut() {
                if h.table.game.is_some() {
                    *game = h.table.game.clone();
                }
            }
            if relay_clear {
                s.trick_hidden = true;
            }
            if matches!(ev, ServerEvent::Message { msg: Message { ty: MessageType::CardPlayed, .. }, .. }) {
                s.trick_hidden = false;
            }
        }
        if let Some(by) = claim_for {
            self.claim_run(Some(by));
        }
        if let Some(t) = notice.filter(|_| self.shared.lock().unwrap().net.as_ref().is_some_and(|n| n.id == id)) {
            self.chat_notice(&t);
        }
        self.left_on_host_event(id, &ev);
        if let Some(text) = left {
            let copies = {
                let mut s = self.shared.lock().unwrap();
                s.note.hint = text.clone();
                let in_room = matches!(s.net.as_ref().filter(|n| n.id == id).map(|n| (&n.role, n.room)), Some((Role::Host(h), true)) if !h.started);
                !s.children.is_empty() && !in_room
            };
            if copies {
                self.open_overlay("A player has left", &text);
            }
        }
        self.local_ready_check();
        self.host_check_votes();
        self.net_drive();
    }

    pub fn net_host_sync(&self) {
        let mut s = self.shared.lock().unwrap();
        if !s.net.as_ref().is_some_and(|n| n.is_host()) {
            return;
        }
        let (st, info) = (s.settings.clone(), s.match_info());
        if let Some(Net { role: Role::Host(h), .. }) = s.net.as_mut() {
            h.table.set_table(st, Some(info));
        }
    }

    fn host_check_votes(&self) {
        enum Next {
            Nothing,
            Deal,
        }
        let next = {
            let mut s = self.shared.lock().unwrap();
            let Some(net) = s.net.as_mut() else { return };
            let who = net.who();
            let Role::Host(h) = &mut net.role else { return };
            if !h.started {
                return;
            }
            let mut humans: BTreeSet<Seat> = h.table.server.guest_seats().into_iter().collect();
            if let Some(l) = h.table.local {
                humans.insert(l);
            }
            h.votes.retain(|v| humans.contains(v));
            if h.votes.is_empty() {
                net.vote_note.clear();
                Next::Nothing
            } else {
                let waiting: BTreeSet<Seat> = humans.difference(&h.votes).copied().collect();
                let (ready, wait) = (names_of(&who, &h.votes), names_of(&who, &waiting));
                if waiting.is_empty() {
                    h.table.server.broadcast(&Message::new(MessageType::NextBoardVotes, json!({"ready": [], "waiting": []})), None);
                    Next::Deal
                } else {
                    h.table.server.broadcast(&Message::new(MessageType::NextBoardVotes, json!({"ready": ready, "waiting": wait})), None);
                    net.vote_note = format!("Ready for the next board: {}. Waiting for: {}.", ready.join(", "), wait.join(", "));
                    Next::Nothing
                }
            }
        };
        if let Next::Deal = next {
            self.net_deal();
        }
    }

    pub fn net_join(&self, name: &str, host: &str, port: u16, password: &str) {
        self.net_join_seat(name, host, port, password, None);
    }

    pub fn net_join_seat(&self, name: &str, host: &str, port: u16, password: &str, seat: Option<Seat>) {
        let (is_copy, added) = {
            let s = self.shared.lock().unwrap();
            (s.child.is_some(), s.added_here)
        };
        let mut cfg = GuestConfig::new(host, port, name, seat);
        cfg.password = password.into();
        cfg.can_host = !is_copy;
        cfg.colour = self.shared.lock().unwrap().me_colour.clone();
        let (guest, rx) = Guest::start(cfg.clone());
        let id = {
            let mut s = self.shared.lock().unwrap();
            s.net_id += 1;
            s.epoch += 1;
            s.game = None;
            s.history.clear();
            s.score_open = false;
            s.partner_human = false;
            s.note = view::Note::default();
            s.mc.session = None;
            s.mc.entered = None;
            s.mc.end_open = false;
            s.mc.guest_over = false;
            s.mc.host_serial = None;
            s.mc.rubbers.clear();
            s.table = crate::scoretab::Table::default();
            s.cx.chat.clear();
            s.net = Some(Net {
                id: s.net_id,
                name: name.to_string(),
                role: Role::Guest(Box::new(GuestSide { guest, table: GuestTable::new(SOUTH), seat: None, host_name: String::new(), people: vec![], colours: vec![], started: false, connected: false, target: format!("{host}:{port}"), auto_seat: if !is_copy { 0 } else if seat.is_some() { 2 } else { 1 }, cfg: cfg.clone() })),
                room: true,
                room_status: format!("Connecting to {host}:{port} ..."),
                room_error: String::new(),
                voted: false,
                vote_note: String::new(),
                clears: 0,
                retry: None,
                add: (!is_copy && !added).then(|| AddState { here: iq_lobby::AddHere::new(vec![], vec![]), host: host.to_string(), port: port as i64, password: password.to_string(), devices: vec![] }),
            });
            s.net_id
        };
        self.room_add_refresh();
        self.spawn_guest_events(id, rx);
        self.show();
    }

    pub(crate) fn spawn_guest_events(&self, id: u64, rx: std::sync::mpsc::Receiver<GuestEvent>) {
        let me = self.clone();
        std::thread::spawn(move || {
            while let Ok(ev) = rx.recv() {
                let me = me.clone();
                if slint::invoke_from_event_loop(move || me.net_guest_event(id, ev)).is_err() {
                    break;
                }
            }
        });
    }

    fn net_retry_begin(&self, id: u64, host: &str) {
        let (total, every) = retry_window();
        {
            let mut s = self.shared.lock().unwrap();
            let Some(net) = s.net.as_mut().filter(|n| n.id == id) else { return };
            let who = if host.is_empty() { "the host".to_string() } else { host.to_string() };
            net.retry = Some(Retry { until: std::time::Instant::now() + total, every, host: who.clone(), attempts: 0 });
            if let Role::Guest(g) = &mut net.role {
                g.connected = false;
            }
            s.note.status = format!("Lost {who}'s game. Trying again...");
            s.note.hint = s.note.status.clone();
        }
        self.show();
        let me = self.clone();
        slint::Timer::single_shot(every, move || me.net_retry_step(id));
    }

    fn net_retry_step(&self, id: u64) {
        let step = {
            let mut s = self.shared.lock().unwrap();
            let Some(net) = s.net.as_mut().filter(|n| n.id == id) else { return };
            let Some(r) = net.retry.as_mut() else { return };
            if std::time::Instant::now() >= r.until {
                Err(r.host.clone())
            } else {
                r.attempts += 1;
                let every = r.every;
                let Role::Guest(g) = &mut net.role else { return };
                let mut cfg = g.cfg.clone();
                cfg.seat = g.seat.or(cfg.seat);
                let (guest, rx) = Guest::start(cfg);
                g.guest = guest;
                Ok((every, rx))
            }
        };
        match step {
            Err(host) => {
                {
                    let mut s = self.shared.lock().unwrap();
                    if let Some(n) = s.net.as_mut() {
                        n.retry = None;
                    }
                }
                let _ = host;
                self.host_gone(id, true, None);
            }
            Ok((every, rx)) => {
                self.spawn_guest_events(id, rx);
                let me = self.clone();
                slint::Timer::single_shot(every, move || me.net_retry_step(id));
            }
        }
    }

    pub fn room_seat(&self, i: usize) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(net) = s.net.as_mut() else { return };
            let Role::Guest(g) = &mut net.role else { return };
            net.room_error.clear();
            net.room_status = format!("Requesting seat {} ...", seat_to_char(i as Seat));
            g.guest.request_seat(i as Seat);
        }
        self.show();
    }

    fn net_guest_event(&self, id: u64, ev: GuestEvent) {
        if let GuestEvent::Message(m) = &ev {
            if m.ty == MessageType::ChatMessage {
                self.chat_push(&crate::commands_extra::chat_line(m));
            }
            if self.left_guest_message(id, m) {
                return;
            }
        }
        let mut host_left = false;
        let mut heir_table: Option<(Seat, String)> = None;
        let mut lost: Option<String> = None;
        let mut begin_retry: Option<String> = None;
        let mut deal_due: Option<i64> = None;
        let mut reset = false;
        {
            let mut s = self.shared.lock().unwrap();
            let taking_over = s.left.takeover.as_ref().is_some_and(|t| t.net_id == id);
            if taking_over && matches!(ev, GuestEvent::Failed { .. } | GuestEvent::Disconnected | GuestEvent::HostLeft) {
                Ctl::takeover_attempt_failed(&mut s, id);
                return;
            }
            let State { net, game, human, env, note, trick_hidden, rooms, settings, me_colour, own_systems, own_conv, left, .. } = &mut *s;
            let Some(net) = net.as_mut().filter(|n| n.id == id) else { return };
            let Net { role, room, room_status, room_error, voted, vote_note, clears, retry, .. } = net;
            let Role::Guest(g) = role else { return };
            g.table.swap = settings.swap_ns_declarer;
            match ev {
                GuestEvent::Connected { server_name, seat, host_seat, colour, .. } => {
                    if !colour.is_empty() {
                        me_colour.clone_from(&colour);
                    }
                    if let Some(r) = retry.take() {
                        note.status = format!("Back in {}'s game.", r.host);
                        note.hint = note.status.clone();
                        if r.host != server_name && !r.host.is_empty() && r.host != "the host" && left.heirs.as_ref().is_some_and(|(i, _)| *i == id) {
                            heir_table = Some((host_seat, server_name.clone()));
                        }
                    }
                    if left.takeover.as_ref().is_some_and(|t| t.net_id == id) {
                        left.takeover = None;
                        if let Some(p) = left.prompt.as_mut() {
                            p.runner = Some((host_seat, server_name.clone()));
                            p.me_runs = false;
                        }
                        note.status = format!("At {server_name}'s table now: waiting for the next board.");
                    }
                    g.connected = true;
                    g.seat = Some(seat);
                    g.host_name = server_name.clone();
                    g.table = GuestTable::new(seat);
                    if !g.people.iter().any(|(c, _)| seat_from_char(*c) == Some(host_seat)) {
                        g.people.push((seat_to_char(host_seat), Some(server_name)));
                    }
                    *human = seat;
                    *room_error = String::new();
                    *room_status = format!("Seated at {}. Waiting for the host to start the game...", seat_to_char(seat));
                }
                GuestEvent::SeatList { seats, host_seat, colours } => {
                    g.connected = true;
                    g.colours = colours;
                    g.people = seats;
                    if let Some(h) = host_seat.chars().next() {
                        if let Some((_, Some(n))) = g.people.iter().find(|(c, _)| *c == h) {
                            g.host_name = n.clone();
                        }
                    }
                    if g.seat.is_none() {
                        *room_status = "Connected. Click an empty seat to claim it.".into();
                        if g.auto_seat == 1 {
                            if let Some(free) = g.people.iter().find(|(_, n)| n.is_none()).and_then(|(c, _)| seat_from_char(*c)) {
                                g.auto_seat = 2;
                                g.guest.request_seat(free);
                                *room_status = format!("Taking seat {} ...", seat_to_char(free));
                            }
                        }
                    }
                }
                GuestEvent::GameStart => {
                    g.started = true;
                    *room = false;
                }
                GuestEvent::SeatTaken { reason, free } => {
                    if g.auto_seat != 0 {
                        match free.iter().find_map(|c| seat_from_char(*c)) {
                            Some(next) => {
                                g.auto_seat = 2;
                                g.guest.request_seat(next);
                            }
                            None => g.auto_seat = 1,
                        }
                    }
                    *room_error = if reason.is_empty() { "That seat is taken: pick another.".into() } else { reason };
                    *room_status = "Click an empty seat to claim it.".into();
                }
                GuestEvent::Failed { .. } if retry.is_some() => {}
                GuestEvent::Failed { reason, .. } if iq_sgwplay::joinauth::is_password_refusal(&reason) => {
                    *room_error = reason;
                    *room_status = String::new();
                    g.connected = false;
                }
                GuestEvent::Failed { reason, code } => {
                    *room_error = if code.is_empty() && (reason.starts_with("Cannot find") || reason.starts_with("Connection failed")) {
                        iq_lobby::unreachable(&g.target, &reason)
                    } else {
                        format!("Could not join {}: {}", g.target, reason)
                    };
                    *room_status = String::new();
                    g.connected = false;
                }
                GuestEvent::Disconnected if retry.is_some() => {}
                GuestEvent::HostLeft if retry.is_some() => {}
                GuestEvent::HostLeft => host_left = true,
                GuestEvent::Disconnected => {
                    if g.connected && g.seat.is_some() {
                        begin_retry = Some(g.host_name.clone());
                    } else {
                        lost = Some(g.host_name.clone());
                    }
                }
                GuestEvent::Message(m) => match m.ty {
                    MessageType::NextBoardVotes => {
                        let list = |k: &str| -> Vec<String> { m.payload.get(k).and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default() };
                        let (ready, waiting) = (list("ready"), list("waiting"));
                        if ready.is_empty() && waiting.is_empty() {
                            *vote_note = String::new();
                            deal_due = g.table.game.as_ref().filter(|gm| gm.phase == Phase::Done).map(|gm| gm.board.board_number);
                        } else {
                            *vote_note = format!("Ready for the next board: {}. Waiting for: {}.", ready.join(", "), waiting.join(", "));
                        }
                    }
                    MessageType::TrickClear => {
                        *trick_hidden = true;
                        *clears += 1;
                    }
                    MessageType::ClosedRoomIngested => {
                        if let Some(run) = m.payload.get("board_run").and_then(|v| biq_net::protocol::BoardRun::from_value(v).ok()) {
                            if g.table.game.as_ref().map(|gm| gm.board.board_number == run.board_number).unwrap_or(false) {
                                rooms.closed = Some(run);
                                rooms.running = false;
                            }
                        }
                    }
                    MessageType::ChatMessage => {}
                    MessageType::ClaimMade => {
                        let total = m.payload.get("declarer_tricks").and_then(|v| v.as_i64()).unwrap_or(-1);
                        if let (Some(gm), Ok(e)) = (g.table.game.as_mut(), env.as_ref()) {
                            if total >= 0 && gm.phase == Phase::Play {
                                let _ = gm.apply_claim(total, &score_fn(e));
                                note.hint = "Claim accepted: the rest of the tricks are settled.".into();
                            }
                        }
                    }
                    _ => match g.table.on_message(&m) {
                        Ok(ups) => {
                            for u in ups {
                                match u {
                                    Update::Dealt => {
                                        *voted = false;
                                        vote_note.clear();
                                        reset = true;
                                    }
                                    Update::Card { .. } => *trick_hidden = false,
                                    _ => {}
                                }
                            }
                        }
                        Err(_) => {
                            g.guest.send(&proto::make_state_request());
                        }
                    },
                },
            }
            if let Some((ns, ew)) = g.table.host_systems.clone() {
                if own_systems.is_none() {
                    *own_systems = Some(settings.side_names());
                }
                settings.prefs.ns_bidding_system = Some(ns);
                settings.prefs.ew_bidding_system = Some(ew);
                if let Ok(e) = env.as_ref() {
                    settings.begin_auction(e);
                }
            }
            let mut rules_match: Option<serde_json::Value> = None;
            if let Some(r) = g.table.rules.as_ref() {
                if (settings.udca, settings.conv) != (r.udca, r.conv) {
                    if own_conv.is_none() {
                        *own_conv = Some((settings.udca, settings.conv));
                    }
                    settings.udca = r.udca;
                    settings.conv = r.conv;
                    settings.apply_process();
                }
                rules_match = r.match_info.clone();
            }
            if let Some(gm) = g.table.game.as_ref() {
                *game = Some(gm.clone());
                if gm.phase == Phase::Done {
                    if let Some(gg) = game.as_mut() {
                        complete_original(gg);
                    }
                }
            }
            if reset {
                s.mc.guest_over = false;
                s.reset_board();
                let now = s.game.as_ref().map(|g| g.board.board_number);
                if s.rooms.closed.as_ref().map(|c| c.board_number) != now {
                    s.rooms.cancel();
                }
            }
            if let Some(m) = rules_match {
                s.guest_take_match(&m);
            }
            s.rooms_settle();
        }
        if let Some(host) = begin_retry {
            self.net_retry_begin(id, &host);
            return;
        }
        if host_left {
            self.host_gone(id, false, None);
            return;
        }
        if let Some(t) = heir_table {
            self.host_gone(id, true, Some(t));
        }
        if let Some(host) = lost {
            self.net_lost(id, &host);
            return;
        }
        if let Some(board) = deal_due {
            let me = self.clone();
            let wait = std::env::var("BIQ_GUEST_END_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(3000u64);
            slint::Timer::single_shot(Duration::from_millis(wait), move || me.guest_match_over_check(id, board));
        }
        self.net_drive();
    }

    fn guest_match_over_check(&self, id: u64, board: i64) {
        let over = {
            let mut s = self.shared.lock().unwrap();
            let same = s.net.as_ref().map(|n| n.id == id && !n.is_host()).unwrap_or(false)
                && s.game.as_ref().map(|g| g.phase == Phase::Done && g.board.board_number == board).unwrap_or(false);
            if same {
                s.mc.guest_over = true;
            }
            same
        };
        if over {
            self.open_match_end();
        }
    }

    pub(crate) fn net_lost(&self, id: u64, host: &str) {
        let who = if host.is_empty() { "The host".to_string() } else { format!("The host ({host})") };
        let text = format!("{who} has left or the network connection was lost, so this table is closed. The board cannot go on.\n\nChoose File > Host or join a game to join or host another table.");
        {
            let mut s = self.shared.lock().unwrap();
            if s.net.as_ref().map(|n| n.id) != Some(id) {
                return;
            }
            s.net = None;
            s.left.clear_table();
            s.restore_own_systems();
            s.frozen = true;
            s.epoch += 1;
            s.note.thinking = false;
            s.note.status = "Connection lost: the host has gone.".into();
            s.lost_text = text.clone();
        }
        self.show();
        self.open_overlay("Connection lost", &text);
        self.child_follow_host();
    }

    pub fn net_leave(&self) {
        self.net_leave_quiet();
        self.new_deal();
    }

    pub fn net_leave_quiet(&self) {
        let net = {
            let mut s = self.shared.lock().unwrap();
            s.epoch += 1;
            s.note.thinking = false;
            if s.net.is_some() {
                s.human = SOUTH;
                s.partner_human = true;
            }
            s.restore_own_systems();
            s.left.clear_table();
            s.net.take()
        };
        if let Some(mut n) = net {
            match &mut n.role {
                Role::Host(h) => {
                    if let Some(b) = h.beacon.as_mut() {
                        b.stop();
                    }
                    h.table.server.stop();
                }
                Role::Guest(g) => g.guest.leave(),
            }
        }
        self.stop_children();
        self.shared.lock().unwrap().local_wait = None;
    }

    pub fn set_aids_rule(&self, off: bool) {
        {
            let mut s = self.shared.lock().unwrap();
            crate::table_aids::set_rule(&mut s, off);
            s.note.status = if off { "Aids are off for everyone at this table.".into() } else { "Aids are allowed again at this table.".into() };
        }
        self.show();
    }

    pub fn room_password_retry(&self, password: &str) {
        let again = {
            let s = self.shared.lock().unwrap();
            match s.net.as_ref().map(|n| (&n.role, n.name.clone(), n.room_error.clone())) {
                Some((Role::Guest(g), name, why)) if !g.connected && iq_sgwplay::joinauth::is_password_refusal(&why) => Some((name, g.cfg.host.clone(), g.cfg.port)),
                _ => None,
            }
        };
        if let Some((name, host, port)) = again {
            self.net_leave_quiet();
            self.net_join_seat(&name, &host, port, password, None);
        }
    }

    pub fn room_cancel(&self) {
        let hosting_started = {
            let s = self.shared.lock().unwrap();
            matches!(s.net.as_ref().map(|n| &n.role), Some(Role::Host(h)) if h.started)
        };
        let _ = hosting_started;
        self.net_leave();
    }

    pub fn net_human_call(&self, b: Bid) -> bool {
        {
            let mut s = self.shared.lock().unwrap();
            let State { net, game, .. } = &mut *s;
            let Some(net) = net.as_mut() else { return false };
            match &mut net.role {
                Role::Host(h) => {
                    if h.table.local_call(b).is_err() {
                        return true;
                    }
                    *game = h.table.game.clone();
                }
                Role::Guest(g) => {
                    let Ok(m) = g.table.make_call(b) else { return true };
                    g.guest.send(&m);
                    *game = g.table.game.clone();
                }
            }
            s.note.hint.clear();
            s.ai_hint_on = false;
            s.eval_on = false;
        }
        self.net_after_move();
        true
    }

    pub fn net_human_card(&self, card: Card) -> bool {
        {
            let mut s = self.shared.lock().unwrap();
            let State { net, game, .. } = &mut *s;
            let Some(net) = net.as_mut() else { return false };
            let before = game.as_ref().map(|g| g.board.tricks.len()).unwrap_or(0);
            match &mut net.role {
                Role::Host(h) => {
                    if h.table.local_card(card).is_err() {
                        return true;
                    }
                    *game = h.table.game.clone();
                }
                Role::Guest(g) => {
                    let Ok(m) = g.table.make_card(card) else { return true };
                    g.guest.send(&m);
                    *game = g.table.game.clone();
                    if let Some(gg) = game.as_mut() {
                        if gg.phase == Phase::Done {
                            complete_original(gg);
                        }
                    }
                }
            }
            let (done, tricks, play) = game.as_ref().map(|g| (g.phase == Phase::Done, g.board.tricks.len(), g.phase == Phase::Play)).unwrap_or((false, 0, false));
            let _ = done;
            if tricks > before && play {
                s.pause_next = true;
            }
            s.trick_hidden = false;
            s.sel = None;
            s.note.hint.clear();
            s.ai_hint_on = false;
            s.eval_on = false;
        }
        self.net_after_move();
        true
    }

    fn net_after_move(&self) {
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
        self.net_drive();
    }

    pub fn net_next_board_vote(&self) -> bool {
        let guest_send = {
            let mut s = self.shared.lock().unwrap();
            let over = s.game.as_ref().is_some_and(|g| g.phase == Phase::Done);
            let Some(net) = s.net.as_mut() else { return false };
            if net.room {
                return true;
            }
            if !over {
                return true;
            }
            if net.voted {
                return true;
            }
            net.voted = true;
            match &mut net.role {
                Role::Host(h) => {
                    if let Some(l) = h.table.local {
                        h.votes.insert(l);
                    }
                    false
                }
                Role::Guest(g) => {
                    if let Some(seat) = g.seat {
                        g.guest.send(&Message::new(MessageType::NextBoardVote, json!({"seat": seat_to_char(seat).to_string()})));
                    }
                    true
                }
            }
        };
        if !guest_send {
            self.host_check_votes();
        }
        self.net_drive();
        true
    }

    pub fn net_trick_clear(&self) {
        let mut s = self.shared.lock().unwrap();
        s.trick_hidden = true;
        if let Some(net) = s.net.as_mut() {
            let m = Message::new(MessageType::TrickClear, json!({}));
            match &mut net.role {
                Role::Host(h) => h.table.server.broadcast(&m, None),
                Role::Guest(g) => {
                    g.guest.send(&m);
                }
            }
        }
    }

    pub fn claim_run(&self, by: Option<Seat>) {
        let job = {
            let mut s = self.shared.lock().unwrap();
            let State { net, game, env, epoch, note, .. } = &mut *s;
            let Some(net) = net.as_mut() else { return };
            match &mut net.role {
                Role::Guest(g) => {
                    let Some(seat) = g.seat else { return };
                    let ok = g.table.game.as_ref().is_some_and(|x| x.phase == Phase::Play && matches!(x.actor(), Actor::Human(_)));
                    if !ok {
                        return;
                    }
                    g.guest.send(&Message::new(MessageType::ClaimMade, json!({"request": true, "declarer_tricks": -1, "defense_tricks": -1, "by": seat_to_char(seat).to_string()})));
                    note.hint = "Claim: asking the host to check it ...".into();
                    None
                }
                Role::Host(h) => {
                    let Some(g) = h.table.game.as_ref() else { return };
                    let Ok(env) = env.clone() else { return };
                    let who = h.table.controller();
                    let asker = by.or(h.table.local);
                    if g.phase != Phase::Play || who != asker {
                        return;
                    }
                    let _ = game;
                    if by.is_none() {
                        note.hint = "Claim: checking double dummy ...".into();
                    }
                    let Some(claimer) = asker else { return };
                    Some((*epoch, env, g.snapshot(), claimer))
                }
            }
        };
        self.show();
        let Some((epoch, env, board, claimer)) = job else { return };
        let me = self.clone();
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game::claim_check_by(&env, &board, claimer))).unwrap_or(None);
            let _ = slint::invoke_from_event_loop(move || me.net_claim_done(epoch, by, r));
        });
    }

    fn net_claim_done(&self, epoch: u64, by: Option<Seat>, r: Option<(String, i64, i64)>) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.epoch != epoch {
                return;
            }
            let State { net, game, env, note, .. } = &mut *s;
            let Some(net) = net.as_mut() else { return };
            let Role::Host(h) = &mut net.role else { return };
            let Ok(env) = env.clone() else { return };
            match r {
                None => {
                    let text = "Claim refused: the claimer's side cannot be shown to take every remaining trick against best defence.";
                    match by {
                        None => note.hint = text.into(),
                        Some(seat) => {
                            h.table.server.send_to(seat, &proto::make_chat_message("Host", text));
                        }
                    }
                }
                Some((side, decl_total, _)) => {
                    let Some(g) = h.table.game.as_mut() else { return };
                    if g.apply_claim(decl_total, &game::engine_score(&env)).is_ok() {
                        let o = g.outcome.clone();
                        let by_char = by.or(h.table.local).map(|x| seat_to_char(x).to_string()).unwrap_or_default();
                        h.table.server.broadcast(&Message::new(MessageType::ClaimMade, json!({"declarer_tricks": decl_total, "defense_tricks": 13 - decl_total, "by": by_char})), None);
                        if let Some(o) = o {
                            h.table.server.broadcast(&h.table.board_complete_message(&o), None);
                        }
                        *game = h.table.game.clone();
                        note.hint = format!("Claim accepted: {} take the rest.", if side == "NS" { "North-South" } else { "East-West" });
                        note.thinking = false;
                    }
                }
            }
        }
        self.host_check_votes();
        self.net_drive();
    }

    pub fn net_drive(&self) {
        self.on_board_end();
        enum Todo {
            Show,
            Think(u64, u64, HostTableJob),
            Wait(u64, u64),
        }
        let todo = {
            let mut s = self.shared.lock().unwrap();
            let s_left_prompt_open = s.left.prompt.is_some();
            let State { net, game, note, epoch, pause_next, pause_enabled, trick_pause_ms, .. } = &mut *s;
            let Some(net) = net.as_mut() else { return };
            let (id, ep) = (net.id, *epoch);
            let mut job: Option<Job> = None;
            let asked = s_left_prompt_open;
            if let Role::Host(h) = &mut net.role {
                if h.started && !asked {
                    if let Some(g) = h.table.game.as_ref() {
                        if g.phase != Phase::Done {
                            job = h.table.computer_job();
                        }
                    }
                }
            }
            let thinking_now = note.thinking;
            let wait = job.is_some() && *pause_next && *pause_enabled && *trick_pause_ms > 0;
            let ms = *trick_pause_ms;
            if job.is_some() {
                *pause_next = false;
            }
            if let Some(g) = game.as_ref() {
                note.status = status_text(g, net, job.is_some());
            } else {
                note.status = String::new();
            }
            match job {
                Some(_) if thinking_now && !wait => Todo::Show,
                Some(_) if wait => {
                    note.thinking = false;
                    Todo::Wait(id, ms)
                }
                Some(j) => {
                    note.thinking = true;
                    Todo::Think(id, ep, HostTableJob(j))
                }
                None => {
                    note.thinking = false;
                    Todo::Show
                }
            }
        };
        self.show();
        match todo {
            Todo::Show => {}
            Todo::Wait(id, ms) => {
                let me = self.clone();
                slint::Timer::single_shot(Duration::from_millis(ms), move || {
                    let same = me.shared.lock().unwrap().net.as_ref().map(|n| n.id) == Some(id);
                    if same {
                        me.net_trick_clear();
                        me.net_drive();
                    }
                });
            }
            Todo::Think(id, ep, HostTableJob(job)) => {
                let (env, settings) = {
                    let s = self.shared.lock().unwrap();
                    match (&s.net, &s.env) {
                        (Some(Net { role: Role::Host(h), .. }), Ok(_)) => (h.table.env.clone(), h.table.settings.clone()),
                        _ => return,
                    }
                };
                let me = self.clone();
                std::thread::spawn(move || {
                    let ans = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| HostTable::think(&env, &settings, &job))).unwrap_or(None);
                    let _ = slint::invoke_from_event_loop(move || me.net_computer_done(id, ep, job, ans));
                });
            }
        }
    }

    fn net_computer_done(&self, id: u64, ep: u64, job: Job, ans: Option<Answer>) {
        {
            let mut s = self.shared.lock().unwrap();
            if s.epoch != ep {
                return;
            }
            let State { net, game, note, pause_next, trick_hidden, .. } = &mut *s;
            let Some(net) = net.as_mut().filter(|n| n.id == id) else { return };
            let Role::Host(h) = &mut net.role else { return };
            note.thinking = false;
            *trick_hidden = false;
            let tricks_before = h.table.game.as_ref().map(|g| g.board.tricks.len()).unwrap_or(0);
            let ans = ans.unwrap_or_else(|| {
                if job.bidding {
                    Answer::Call(game::pass())
                } else {
                    let first = h.table.game.as_ref().and_then(|g| g.legal_plays().first().copied()).unwrap_or(Card::new(0, 0));
                    Answer::Card(first)
                }
            });
            let r = h.table.apply_computer(&job, ans);
            if let Err(_) = r {
            }
            if let Some(g) = h.table.game.as_ref() {
                if g.board.tricks.len() > tricks_before && g.phase == Phase::Play {
                    *pause_next = true;
                }
                *game = Some(g.clone());
            }
        }
        self.host_check_votes();
        self.net_drive();
    }

    pub fn show_together(&self, w: &MainWindow) {
        let s = self.shared.lock().unwrap();
        match s.lobby.as_ref().map(|l| l.view()) {
            Some(v) => push_lobby(w, v),
            None => w.set_lobby_open(false),
        }
        match s.net.as_ref().filter(|n| n.room) {
            Some(net) => {
                let mut r = room_of(net);
                r.add_here = net.add.as_ref().map(|a| a.here.clone());
                r.task = iq_lobby::Task::new("Bridge", "");
                r.tasks = vec!["Bridge".into()];
                let v = r.view();
                iq_lobby::push_room_add!(w, &v);
                w.set_room_task(v.task.as_str().into());
                w.set_room_seats(iq_lobby::slint_rows!(RoomRow, v));
                w.set_room_host(v.host);
                w.set_room_pick(v.pick);
                w.set_room_error(v.error.into());
                w.set_room_status(v.status.into());
                w.set_room_title(v.title.into());
                w.set_room_head(v.head.into());
                w.set_room_addresses(v.addresses.into());
                w.set_room_can_start(v.can_start);
                w.set_room_start_text(v.start_text.into());
                w.set_room_leave_text(v.leave_text.into());
                w.set_room_ask_password(v.ask_password);
                w.set_room_password_why(v.password_why.into());
                w.set_room_open(true);
            }
            None => w.set_room_open(false),
        }
        self.show_left(w, &s);
        let text = match s.net.as_ref() {
            Some(n) if n.voted => "Ready (waiting)",
            Some(_) => "Ready for next board",
            None => "Next deal",
        };
        w.set_next_deal_text(text.into());
    }

    pub fn table_info(s: &State) -> Option<view::TableInfo> {
        s.net.as_ref().map(|n| view::TableInfo { who: n.who(), hide_trick: s.trick_hidden })
    }
}

struct HostTableJob(Job);

fn room_of(net: &Net) -> iq_lobby::Room {
    use iq_lobby::{Member, Room, StartRule};
    match &net.role {
        Role::Host(h) => {
            let local = h.table.local.map(|s| s as usize);
            let mut r = Room::host("Bridge", StartRule::HostDecides, &net.name, &SEAT_WORDS, local.unwrap_or(0), None, h.port, h.addresses.clone());
            r.who = vec![None; 4];
            r.me = local;
            r.host_seat = local;
            for (c, n) in h.table.server.seat_map() {
                let seat = seat_from_char(c).unwrap_or(NORTH) as usize;
                let m = if Some(seat) == local {
                    Some(Member::person(&net.name, None))
                } else if h.closed.contains(&(seat as Seat)) {
                    Some(Member::computer("the computer (the lobby gave it this seat)"))
                } else {
                    n.map(|n| Member::person(&n, None))
                };
                r.set_member(seat, m);
            }
            r.note.clone_from(&net.room_error);
            r.set_announce(h.beacon.is_some() && !h.started);
            r
        }
        Role::Guest(g) => {
            let mut r = Room::guest("Bridge", StartRule::HostDecides, &net.name, &SEAT_WORDS, "");
            r.target = Some(g.target.clone());
            r.pick_seats = true;
            r.set_connected(g.connected);
            for seat in 0..4u8 {
                let entry = g.people.iter().find(|(c, _)| seat_from_char(*c) == Some(seat)).and_then(|(_, n)| n.clone());
                match entry {
                    Some(n) if n == COMPUTER => r.set_member(seat as usize, Some(Member::computer("the computer"))),
                    Some(n) => {
                        if n == g.host_name && g.seat != Some(seat) {
                            r.host_seat = Some(seat as usize);
                        }
                        r.set_member(seat as usize, Some(Member::person(&n, None)));
                    }
                    None => {}
                }
            }
            if let Some(s) = g.seat {
                r.set_member(s as usize, Some(Member::person(&net.name, None)));
                r.seat_me(Some(s as usize));
            }
            r.status_line = Some(net.room_status.clone());
            r.note.clone_from(&net.room_error);
            r
        }
    }
}

use crate::{LobbyData, LobbyRow, SetupData, SetupRowData, State};

fn push_lobby(win: &MainWindow, v: LobbyView) {
    let row = |r: &iq_sgwplay::lobby::RowView| LobbyRow {
        seat: r.seat.as_str().into(),
        who: r.who.as_str().into(),
        name: r.name.as_str().into(),
        screen: r.screen.as_str().into(),
        colour: slint::Color::from_rgb_u8(r.colour.0, r.colour.1, r.colour.2),
        focus: r.focus,
        pad: r.pad,
    };
    let strings = |v: &[String]| ModelRc::new(VecModel::from(v.iter().map(|s| SharedString::from(s.as_str())).collect::<Vec<_>>()));
    let ints = |v: Vec<i32>| ModelRc::new(VecModel::from(v));
    win.set_lobby_pcolours(ints(iq_sgwplay::lobby::pcolour_states(&v.rows)));
    win.set_lobby_extra_pcolours(ints(iq_sgwplay::lobby::pcolour_states(&v.extras)));
    win.set_lobby_join_pcolours(ints(iq_sgwplay::lobby::pcolour_ints(&v.join_pcolours)));
    win.set_lobby_mode_words(v.mode_words.as_str().into());
    win.set_lobby_tell(v.tell.as_str().into());
    win.set_lobby_setup(iq_ui::lobby_setup_data!(&v.setup, win.get_lobby_setup().rows, SetupData, SetupRowData));
    win.set_lobby_join_name_need(v.join_name_need);
    win.set_lobby_ok_why(v.ok_why.as_str().into());
    win.set_lobby_name_states(ModelRc::new(VecModel::from(v.name_states.clone())));
    win.set_lobby_extra_name_states(ModelRc::new(VecModel::from(v.extra_name_states.clone())));
    win.set_lobby(LobbyData {
        title: v.title.as_str().into(),
        head: v.head.as_str().into(),
        mode: v.mode as i32,
        modes: strings(&v.modes),
        rows: ModelRc::new(VecModel::from(v.rows.iter().map(row).collect::<Vec<_>>())),
        extras: ModelRc::new(VecModel::from(if v.join { vec![] } else { v.extras.iter().map(row).collect::<Vec<_>>() })),
        join: v.join,
        host: v.host,
        addresses: v.addresses.as_str().into(),
        found: strings(&v.found),
        found_sel: v.found_sel,
        found_focus: v.found_focus,
        seek_note: v.seek_note.as_str().into(),
        trouble: v.trouble.as_str().into(),
        hint: if v.hint.is_empty() { "Seats: the computer plays any seat nobody takes.".into() } else { format!("{} Seats: the computer plays any seat nobody takes.", v.hint).into() },
        pad_seen: v.pad_seen.as_str().into(),
        ok_text: v.ok_text.as_str().into(),
        ok_enabled: v.ok_enabled,
        mode_focus: v.mode_focus,
        buttons_focus: v.buttons_focus,
        ok_focus: v.ok_focus,
    });
    if !win.get_lobby_open() {
        win.set_lobby_port(v.port.as_str().into());
        win.set_lobby_password(v.password.as_str().into());
        win.set_lobby_address(v.address.as_str().into());
        win.set_lobby_join_name(v.join_name.as_str().into());
        win.set_lobby_join_password(v.join_password.as_str().into());
    }
    win.set_lobby_open(true);
}

pub fn wire_lobby(ctl: &Ctl, win: &MainWindow) {
    fn fields(l: &mut LobbyModel, win: &MainWindow) {
        l.set_port(win.get_lobby_port().as_str());
        l.set_host_password(win.get_lobby_password().as_str());
        l.set_address(win.get_lobby_address().as_str());
        l.set_join_name(win.get_lobby_join_name().as_str());
        l.set_join_password(win.get_lobby_join_password().as_str());
    }
    macro_rules! with_lobby {
        ($ctl:expr, $win:expr, $body:expr) => {{
            let c = $ctl.clone();
            let w = $win.as_weak();
            #[allow(clippy::redundant_closure_call)]
            move |args| {
                if let Some(l) = c.shared.lock().unwrap().lobby.as_mut() {
                    if let Some(win) = w.upgrade() {
                        fields(l, &win);
                    }
                    ($body)(l, args);
                }
                c.show();
            }
        }};
    }
    let f = with_lobby!(ctl, win, |l: &mut LobbyModel, i: i32| l.set_mode(i as usize));
    win.on_lobby_mode(f);
    let f = with_lobby!(ctl, win, |l: &mut LobbyModel, (r, d): (i32, i32)| l.step_who(r as usize, d as i64));
    win.on_lobby_who(move |r, d| f((r, d)));
    let f = with_lobby!(ctl, win, |l: &mut LobbyModel, (r, t): (i32, SharedString)| l.set_name(r as usize, t.as_str()));
    win.on_lobby_name(move |r, t| f((r, t)));
    let f = with_lobby!(ctl, win, |l: &mut LobbyModel, (r, d): (i32, i32)| l.step_extra(r as usize, d as i64));
    win.on_lobby_extra(move |r, d| f((r, d)));
    let c = ctl.clone();
    let w = win.as_weak();
    win.on_lobby_found(move |i| {
        if let (Some(l), Some(win)) = (c.shared.lock().unwrap().lobby.as_mut(), w.upgrade()) {
            fields(l, &win);
            l.pick_found(i as usize);
            win.set_lobby_address(l.view().address.as_str().into());
        }
        c.show();
    });
    let f = with_lobby!(ctl, win, |_l: &mut LobbyModel, _a: ()| {});
    win.on_lobby_fields(move || f(()));
    let f = with_lobby!(ctl, win, |l: &mut LobbyModel, (r, k): (i32, i32)| l.set_colour(r as usize, k as usize));
    win.on_lobby_colour(move |r, k| f((r, k)));
    let f = with_lobby!(ctl, win, |l: &mut LobbyModel, (r, k): (i32, i32)| l.set_extra_colour(r as usize, k as usize));
    win.on_lobby_extra_colour(move |r, k| f((r, k)));
    let f = with_lobby!(ctl, win, |l: &mut LobbyModel, k: i32| l.set_join_colour(k as usize));
    win.on_lobby_join_colour(move |k| f(k));
    let f = with_lobby!(ctl, win, |l: &mut LobbyModel, (r, t): (i32, SharedString)| l.set_extra_name(r as usize, t.as_str()));
    win.on_lobby_extra_name(move |r, t| f((r, t)));
    let c = ctl.clone();
    let w = win.as_weak();
    win.on_lobby_ok(move || {
        if let (Some(l), Some(win)) = (c.shared.lock().unwrap().lobby.as_mut(), w.upgrade()) {
            fields(l, &win);
        }
        c.lobby_finish();
    });
    let c = ctl.clone();
    win.on_lobby_cancel(move || c.close_lobby());
    let f = with_lobby!(ctl, win, |l: &mut LobbyModel, (a, r, v, t): (SharedString, i32, i32, SharedString)| {
        iq_ui::lobby_setup_act(l, a.as_str(), r, v, t.as_str());
    });
    win.on_lobby_setup_act(move |a, r, v, t| f((a, r, v, t)));
    let c = ctl.clone();
    win.on_room_start(move || c.room_start());
    let c = ctl.clone();
    win.on_room_seat(move |i| c.room_seat(i as usize));
    let c = ctl.clone();
    win.on_room_cancel(move || c.room_cancel());
    let c = ctl.clone();
    win.on_room_password_retry(move |pw| c.room_password_retry(pw.as_str()));
    let c = ctl.clone();
    win.on_lp_choose(move |i| c.left_choose(i == 0));
    let c = ctl.clone();
    win.on_room_aids_toggled(move |off| c.set_aids_rule(off));
    let c = ctl.clone();
    win.on_room_add_toggle(move || c.room_add_toggle());
    let c = ctl.clone();
    win.on_room_add_step(move |which, d| c.room_add_step(which, d));
    let c = ctl.clone();
    win.on_room_add_name_edited(move |t| c.room_add_name(t.as_str()));
    let c = ctl.clone();
    win.on_room_add_confirm(move || c.room_add_confirm());
}

pub(crate) fn host_beacon(server: &Arc<Server>, name: &str, port: u16) -> Option<Beacon> {
    let sv = server.clone();
    let locked = sv.locked();
    let info = move || {
        let map = sv.seat_map();
        let free = map.iter().filter(|(_, n)| n.is_none()).count();
        let joined = map.iter().filter(|(_, n)| n.as_ref().is_some_and(|n| n != COMPUTER)).count().saturating_sub(1);
        json!({"title": "Bridge", "seats": 4, "free": free, "joined": joined, "colours": sv.colours_taken(), "version": env!("CARGO_PKG_VERSION"), "locked": locked}).as_object().cloned().unwrap_or_default()
    };
    Beacon::start(GAME_ID, name, port as i64, Some(Box::new(info)), beacon::broadcast_addresses(&[]), beacon::PORT, Duration::from_secs(1)).ok()
}

pub fn who_is_computer(w: Who) -> bool {
    w == Who::Computer
}

#[allow(dead_code)]
fn unused(_: Applied) {}

impl State {
    pub fn restore_own_systems(&mut self) {
        if let Some((ns, ew)) = self.own_systems.take() {
            self.settings.prefs.ns_bidding_system = Some(ns);
            self.settings.prefs.ew_bidding_system = Some(ew);
        }
        if let Some((udca, conv)) = self.own_conv.take() {
            self.settings.udca = udca;
            self.settings.conv = conv;
            self.settings.apply_process();
        }
        self.mc.host_serial = None;
    }

    pub fn host_rules(&self) -> Option<&proto::TableRules> {
        match self.net.as_ref().map(|n| &n.role) {
            Some(Role::Guest(g)) => g.table.rules.as_ref(),
            _ => None,
        }
    }
}

impl Ctl {
    pub fn room_add_refresh(&self) {
        let pads = crate::pad::pads();
        let mut s = self.shared.lock().unwrap();
        s.pad.list = pads.clone();
        let mut taken = s.pad.drivers.clone();
        let Some(add) = s.net.as_mut().and_then(|n| n.add.as_mut()) else { return };
        taken.extend(add.devices.iter().cloned());
        add.here.set_devices(iq_sgwplay::local::free_devices(&pads, &taken));
        if add.here.screens.is_empty() {
            let screens = iq_sgwplay::local::monitor_names();
            add.here.screen_at = usize::from(screens.len() > 1);
            add.here.screens = screens;
        }
    }

    fn with_add(&self, f: impl FnOnce(&mut iq_lobby::AddHere)) {
        if let Some(a) = self.shared.lock().unwrap().net.as_mut().and_then(|n| n.add.as_mut()) {
            f(&mut a.here);
        }
        self.show();
    }

    pub fn room_add_toggle(&self) {
        self.room_add_refresh();
        self.with_add(|a| a.toggle());
    }

    pub fn room_add_step(&self, which: i32, d: i32) {
        self.with_add(|a| a.step(which, d));
    }

    pub fn room_add_name(&self, text: &str) {
        self.with_add(|a| a.set_name(text));
    }

    pub fn room_add_confirm(&self) {
        let (env, k, name) = {
            let mut s = self.shared.lock().unwrap();
            let Some(net) = s.net.as_ref().filter(|n| n.room) else { return };
            let mut r = room_of(net);
            r.add_here = net.add.as_ref().map(|a| a.here.clone());
            let Some(req) = r.add_confirm() else {
                if let (Some(a), Some(h)) = (s.net.as_mut().and_then(|n| n.add.as_mut()), r.add_here) {
                    a.here = h;
                }
                drop(s);
                self.show();
                return;
            };
            s.pad.owners.give(&req.device);
            let Some(a) = s.net.as_mut().and_then(|n| n.add.as_mut()) else { return };
            if let Some(h) = r.add_here {
                a.here = h;
            }
            a.devices.push(req.device.clone());
            let env = iq_sgwplay::local::add_env(&crate::pad::stable_pad_id(&req.device), req.screen, &req.name, "", &a.host, a.port, &a.password);
            s.added_envs.push(env.clone());
            (env, s.added_envs.len(), req.name)
        };
        match crate::local::spawn_added(&env, k) {
            Ok(c) => self.shared.lock().unwrap().children.push(c),
            Err(e) => self.with_add(|a| a.failed(&format!("The window for {name} could not be started: {e}"))),
        }
        self.show();
    }
}
