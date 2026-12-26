// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::session::Snap;
use poker::cards::Card;
use poker::game::Player;
use poker::net::client::Client;
use poker::net::guest::Table;

pub struct GuestSide {
    pub client: Client,
    pub t: Table,
    pub voted: bool,
    pub seat_pending: bool,
    pub mirror: poker::window::Window,
    rng: poker::rng::PyRandom,
    pub mirror_key: String,
    pub panel: Option<Vec<poker::window::PanelRow>>,
    pub panel_key: String,
    panel_rng: poker::rng::PyRandom,
    ev_key: String,
    ev_rng: poker::rng::PyRandom,
    pub rejoin: Option<(String, u16)>,
    pub god: bool,
    pub lost: Option<Lost>,
    pub ended: Option<String>,
    pub join_name: String,
    pub join_pw: String,
}

#[derive(Clone, Debug)]
pub struct Lost {
    pub since: std::time::Instant,
    pub next_try: std::time::Instant,
    pub tries: u32,
}

pub const RECONNECT_SECS: u64 = 300;
pub const SILENT_MS: u128 = 20_000;

pub fn style_from_name(name: &str) -> &'static str {
    match name.split_whitespace().next().unwrap_or("") {
        "Tight" => "tight",
        "Loose" => "loose",
        "Aggro" => "aggressive",
        "Sharkey" => "shark",
        "Fluid" => "tom",
        _ => "bot",
    }
}

pub fn bot_style(name: &str) -> Option<&'static str> {
    const IDS: [&str; 11] = ["optimal", "tight", "loose", "aggressive", "tom", "shark", "exploit", "icm", "piq_basic_equity", "piq_improved_equity", "piq_external_engine"];
    IDS.iter().copied().find(|id| poker::settings::bot_cute_name(id) == Some(name))
}

const N: usize = 6;

impl GuestSide {
    pub fn new(client: Client, personas: Vec<String>) -> GuestSide {
        let mut t = Table::default();
        t.view = poker::net::guest::View::with_names(&personas);
        t.personas = personas;
        let players: Vec<Player> = (0..N).map(|i| Player::new(&t.view.seats[i].name, if i == 0 { "human" } else { "bot" })).collect();
        let mirror = poker::window::Window::new(players);
        GuestSide { client, t, voted: false, seat_pending: false, mirror,
            rng: poker::rng::PyRandom::new(20261211),
            mirror_key: String::new(),
            panel: None,
            panel_key: String::new(),
            panel_rng: poker::rng::PyRandom::new(20261212),
            ev_key: String::new(),
            ev_rng: poker::rng::PyRandom::new(20261214),
            rejoin: None,
            god: false,
            lost: None,
            ended: None,
            join_name: String::new(),
            join_pw: String::new(),
        }
    }

    pub fn my_seat(&self) -> Option<usize> {
        self.t.view.my_seat
    }

    pub fn is_person(&self, seat: usize) -> bool {
        let named = self.t.names.get(&seat).and_then(|n| n.as_deref()).filter(|n| !n.is_empty());
        named.is_some_and(|n| bot_style(n).is_none())
    }

    pub fn acted_this_hand(&self, slot: usize) -> bool {
        let seat = (self.my_seat().unwrap_or(0) + slot) % N;
        self.t.view.in_hand && self.t.view.seats.get(seat).is_some_and(|s| s.active || !s.last_action.is_empty())
    }

    pub fn slot(&self, seat: usize) -> usize {
        let my = self.my_seat().unwrap_or(0);
        (seat + N - my) % N
    }

    pub fn snap(&self) -> Option<Snap> {
        let my = self.my_seat()?;
        let v = &self.t.view;
        let players: Vec<Player> = (0..N)
            .map(|k| {
                let s = &v.seats[(my + k) % N];
                let style = if k == 0 {
                    "human"
                } else if self.is_person((my + k) % N) {
                    "network_human"
                } else {
                    "bot"
                };
                let mut p = Player::new(&s.name, style);
                p.stack = s.stack;
                p.hand = s.hand.iter().filter_map(|c| Card::parse(c)).collect();
                p.active = s.active;
                p.bet_in_round = s.bet_in_round;
                p
            })
            .collect();
        let rot = |seat: usize| (seat + N - my) % N;
        Some(Snap {
            players,
            board: self.t.board.iter().filter_map(|c| Card::parse(c)).collect(),
            pot: v.pot_now,
            dealer_idx: rot(v.dealer),
            sb_idx: rot(v.sb),
            bb_idx: rot(v.bb),
            current_bet: v.current_bet,
            street_idx: v.street_idx,
            hand_number: self.t.hand_number,
            blind_level: v.blind_level,
            last_raise_size: v.last_raise_size,
            starting_stacks: (0..N).map(|k| v.start_stacks[(my + k) % N]).collect(),
            log: v.action_log.clone(),
            to_act: v.active_seat.map(rot),
            runout: false,
            dealt: v.dealt,
        })
    }

    pub fn update_mirror(&mut self, tom: bool) {
        let Some(snap) = self.snap() else { return };
        let my = self.my_seat().unwrap_or(0);
        let v = &self.t.view;
        let key = format!("{}|{}|{}|{}|{}|{}|{}|{}", self.t.hand_number, v.hand_log.len(), snap.board.len(), snap.players[0].hand.len(), self.mirror.tom.range_mode, v.in_hand, snap.current_bet, self.t.request.is_some());
        let people: Vec<bool> = (0..N).map(|s| self.is_person(s)).collect();
        let w = &mut self.mirror;
        for (k, p) in snap.players.iter().enumerate() {
            let seat = (my + k) % N;
            let style = if k == 0 {
                "human"
            } else if people[seat] {
                "network_human"
            } else {
                bot_style(&p.name).unwrap_or_else(|| style_from_name(&p.name))
            };
            let mut q = Player::new(&p.name, style);
            q.stack = p.stack;
            q.active = p.active;
            q.bet_in_round = p.bet_in_round;
            q.total_invested = (snap.starting_stacks.get(k).copied().unwrap_or(p.stack) - p.stack).max(0);
            if k == 0 {
                q.hand = p.hand.clone();
            }
            if k < w.g.players.len() {
                w.g.players[k] = q;
            }
        }
        w.g.board = snap.board.clone();
        w.g.pot = snap.pot;
        w.g.dealer_idx = snap.dealer_idx;
        w.g.sb_idx = snap.sb_idx;
        w.g.bb_idx = snap.bb_idx;
        w.g.current_bet = snap.current_bet;
        w.g.street_idx = snap.street_idx.min(3);
        w.g.hand_number = snap.hand_number;
        w.g.blind_level = snap.blind_level;
        w.g.last_raise_size = snap.last_raise_size;
        w.g.starting_stacks = snap.starting_stacks.clone();
        w.action_history = v.hand_log.clone();
        w.messages = v.hand_log.clone();
        w.street_actions = v.street_actions.clone();
        w.hand_in_progress = v.in_hand;
        w.tom_visible = tom;
        w.tom.use_visible_cards_only = true;
        if tom && key != self.mirror_key && !snap.players[0].hand.is_empty() {
            self.mirror.update_theory_of_mind(&mut self.rng);
            self.mirror_key = key.clone();
        }
        let turn = self.t.request.is_some() && v.in_hand;
        let ev_key = format!("{key}|{turn}|{tom}|{}", snap.players[0].bet_in_round);
        if ev_key != self.ev_key {
            self.mirror.seat0_ev_badges_now(turn, &mut self.ev_rng);
            self.ev_key = ev_key;
        }
        self.update_panel(&snap);
    }

    fn update_panel(&mut self, snap: &Snap) {
        if !self.spectating() && !(self.god && self.t.view.in_hand) {
            self.panel = None;
            self.panel_key.clear();
            return;
        }
        let shown: String = snap.players.iter().map(|p| format!("{}{:?}", p.active as u8, p.hand)).collect();
        let key = format!("{}|{}|{}|{}|{}", self.t.hand_number, self.t.view.hand_log.len(), snap.board.len(), snap.street_idx, shown);
        if key == self.panel_key {
            return;
        }
        let w = &mut self.mirror;
        for (k, p) in snap.players.iter().enumerate().skip(1) {
            if k < w.g.players.len() && p.hand.len() >= 2 {
                w.g.players[k].hand = p.hand.clone();
            }
        }
        w.spectating = true;
        self.panel = w.panel_rows_now(&mut self.panel_rng);
        w.spectating = false;
        for p in w.g.players.iter_mut().skip(1) {
            p.hand.clear();
        }
        self.panel_key = key;
    }

    pub fn lose(&mut self) {
        let now = std::time::Instant::now();
        self.t.request = None;
        if self.lost.is_none() {
            self.lost = Some(Lost { since: now, next_try: now + std::time::Duration::from_millis(500), tries: 0 });
        }
    }

    pub fn try_back(&mut self, host: &str, port: u16, now: bool) -> bool {
        let Some(l) = self.lost.as_mut() else { return false };
        let t = std::time::Instant::now();
        if l.since.elapsed().as_secs() >= RECONNECT_SECS && !now {
            self.lost = None;
            self.ended = Some("The host could not be reached for five minutes: the game has ended for you.".into());
            return false;
        }
        if t < l.next_try && !now {
            return false;
        }
        l.tries += 1;
        let wait = 2u64.saturating_pow(l.tries.min(5)).min(30);
        l.next_try = t + std::time::Duration::from_secs(wait);
        let mut c = Client::new(&self.join_name, &self.client.app_version, &self.join_pw);
        c.token = self.client.token.clone();
        if c.connect(host, port, 1500).is_ok() {
            self.client = c;
            return true;
        }
        false
    }

    pub fn my_turn(&self) -> bool {
        self.t.request.is_some()
    }

    pub fn spectating(&self) -> bool {
        match self.my_seat() {
            Some(s) => self.t.view.in_hand && !self.t.view.seats[s].active,
            None => false,
        }
    }
}
