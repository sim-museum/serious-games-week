// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::cards::Card;
use poker::bots::make_random_bot_lineup;
use poker::game::{Player, BLIND_LEVELS, STREETS};
use poker::rng::PyRandom;
use poker::net::host::{Host, Turn};
use poker::net::server::{Server, ServerEvent};
use poker::window::{Need, Start, Window};

pub const HERO: usize = 0;

#[derive(Clone, Debug)]
pub struct Snap {
    pub players: Vec<Player>,
    pub board: Vec<Card>,
    pub pot: i64,
    pub dealer_idx: usize,
    pub sb_idx: usize,
    pub bb_idx: usize,
    pub current_bet: i64,
    pub street_idx: usize,
    pub hand_number: i64,
    pub blind_level: usize,
    pub last_raise_size: i64,
    pub starting_stacks: Vec<i64>,
    pub log: Vec<String>,
    pub to_act: Option<usize>,
    pub runout: bool,
    pub dealt: bool,
}

impl Snap {
    fn of(w: &Window, to_act: Option<usize>, runout: bool, dealt: bool) -> Snap {
        let g = &w.g;
        let mut log = w.messages.clone();
        if !w.hand_in_progress && dealt && !w.winner_nets.is_empty() && g.count_active() > 1 {
            let body = w.winner_message();
            let body = body.trim_start_matches("Winner: ");
            let names = body.split(" | ").next().unwrap_or(body);
            log.push(format!("WINNER: {names}!"));
            for p in w.last_pot_breakdown.iter().filter(|p| !p.uncalled) {
                log.push(format!("  {}: ${} -> {}", p.label, p.amount, p.winners.join(", ")));
            }
        }
        Snap {
            players: g.players.clone(),
            board: if g.hand_number == 0 { vec![] } else { g.board.clone() },
            pot: g.pot,
            dealer_idx: g.dealer_idx,
            sb_idx: g.sb_idx,
            bb_idx: g.bb_idx,
            current_bet: g.current_bet,
            street_idx: g.street_idx,
            hand_number: g.hand_number,
            blind_level: g.blind_level,
            last_raise_size: g.last_raise_size,
            starting_stacks: g.starting_stacks.clone(),
            log,
            to_act,
            runout,
            dealt,
        }
    }

    pub fn bb(&self) -> i64 {
        BLIND_LEVELS[self.blind_level].1
    }
    pub fn street(&self) -> &'static str {
        STREETS[self.street_idx.min(3)]
    }
    pub fn to_call(&self, seat: usize) -> i64 {
        (self.current_bet - self.players[seat].bet_in_round).max(0)
    }
    pub fn min_raise_above(&self) -> i64 {
        self.bb().max(self.last_raise_size)
    }
    pub fn hand_over(&self) -> bool {
        self.to_act.is_none() && !self.runout
    }
}

pub enum Event {
    Turn(Snap),
    HandOver(Snap),
    Table(Snap),
}

pub struct Session {
    host: Host,
    log: Option<LogFile>,
}

struct LogFile {
    path: std::path::PathBuf,
    closed: bool,
}

pub fn log_dir() -> std::path::PathBuf {
    if let Some(d) = std::env::var_os("POKERIQ_LOG_DIR").filter(|d| !d.is_empty()) {
        return d.into();
    }
    iq_common::files::player_dir("Poker").join("logs")
}

pub fn lineup(rng: &mut PyRandom) -> Vec<(String, String)> {
    let mut v = vec![("Host".to_string(), "human".to_string())];
    v.extend(make_random_bot_lineup(rng).into_iter().map(|(n, s)| (n.to_string(), s.to_string())));
    v
}

impl Session {
    pub fn start(seed: u128) -> (Session, Snap) {
        let mut rng = PyRandom::new(seed);
        let table = lineup(&mut rng);
        let w = Window::new(table.iter().map(|(n, s)| Player::new(n, s)).collect());
        let first = Snap::of(&w, None, false, false);
        let host = Host::new(w, rng, Server::new("", 6, 0, "", "", ""));
        (Session { host, log: None }, first)
    }

    pub fn start_logging(&mut self) -> Option<std::path::PathBuf> {
        self.start_logging_in(&log_dir())
    }

    pub fn start_logging_in(&mut self, dir: &std::path::Path) -> Option<std::path::PathBuf> {
        std::fs::create_dir_all(dir).ok()?;
        let path = dir.join(poker::textmode::log_file_name());
        self.host.w.enable_log();
        let header = self.host.w.take_log();
        std::fs::write(&path, header).ok()?;
        self.log = Some(LogFile { path: path.clone(), closed: false });
        Some(path)
    }

    pub fn log_path(&self) -> Option<&std::path::Path> {
        self.log.as_ref().map(|l| l.path.as_path())
    }

    fn flush_log(&mut self) {
        let Some(l) = &self.log else { return };
        let text = self.host.w.take_log();
        if text.is_empty() {
            return;
        }
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).open(&l.path) {
            let _ = f.write_all(text.as_bytes());
        }
    }

    pub fn close_log(&mut self) {
        if self.log.as_ref().is_some_and(|l| !l.closed) {
            self.flush_log();
            self.host.w.log_session_summary();
            self.flush_log();
            if let Some(l) = &mut self.log {
                l.closed = true;
            }
        }
    }

    pub fn set_visible_only_quiet(&mut self, on: bool) {
        self.host.w.tom.use_visible_cards_only = on;
    }

    pub fn buy(&mut self, amount: i64) -> Option<String> {
        let r = self.host.buy(amount);
        if r.is_some() {
            let (name, stack) = (self.host.w.g.players[0].name.clone(), self.host.w.g.players[0].stack);
            self.host.w.log_buy_in(&name, amount, stack);
        }
        self.flush_log();
        r
    }

    pub fn bot_preferences(&self) -> Vec<String> {
        self.host.w.bot_preferences.clone()
    }

    pub fn set_bot_preferences(&mut self, prefs: Vec<String>) -> Event {
        for (i, p) in prefs.into_iter().enumerate() {
            if i < self.host.w.bot_preferences.len() {
                self.host.w.bot_preferences[i] = p;
            }
        }
        self.host.w.apply_bot_preferences();
        self.host.sync_names(false);
        self.flush_log();
        if self.host.w.hand_in_progress { self.event(true) } else { Event::Table(Snap::of(&self.host.w, None, false, false)) }
    }

    pub fn idle_snap(&self) -> Snap {
        Snap::of(&self.host.w, None, false, false)
    }

    pub fn window(&self) -> &Window {
        &self.host.w
    }

    fn event(&self, dealt: bool) -> Event {
        match self.host.w.need() {
            Need::Human => Event::Turn(Snap::of(&self.host.w, Some(HERO), false, true)),
            Need::Bot(s) => Event::Turn(Snap::of(&self.host.w, Some(s), false, true)),
            Need::NextCard => Event::Turn(Snap::of(&self.host.w, None, true, true)),
            Need::HandOver | Need::None => Event::HandOver(Snap::of(&self.host.w, None, false, dealt)),
        }
    }

    pub fn deal(&mut self) -> Event {
        let r = self.host.deal();
        self.flush_log();
        match r {
            Start::Dealt => self.event(true),
            _ => Event::HandOver(Snap::of(&self.host.w, None, false, false)),
        }
    }
    pub fn act(&mut self, action: char, amount: i64) -> Event {
        self.host.hero_act(action, amount);
        self.flush_log();
        self.event(true)
    }
    pub fn act_local(&mut self, action: char, amount: i64, to_call: i64) -> Event {
        let word = match action {
            'f' => "fold",
            'c' if to_call > 0 => "call",
            'c' => "check",
            _ => "raise",
        };
        self.host.local_act(word, serde_json::json!(amount));
        self.flush_log();
        self.event(true)
    }
    pub fn set_local_seats(&mut self, seats: &[(usize, String)]) {
        let w = &mut self.host.w;
        w.local_seats = seats.iter().map(|(s, _)| *s).collect();
        for (s, name) in seats {
            if *s < w.g.players.len() {
                w.g.players[*s].name = name.clone();
                w.g.players[*s].style = "network_human".into();
            }
        }
    }
    pub fn local_seats(&self) -> &[usize] {
        &self.host.w.local_seats
    }
    pub fn clear_local_seats(&mut self) {
        let w = &mut self.host.w;
        for s in std::mem::take(&mut w.local_seats) {
            if let Some((n, st)) = self.host.original.get(s).cloned() {
                w.g.players[s].name = n;
                w.g.players[s].style = st;
            }
        }
    }
    pub fn go(&mut self) -> Event {
        self.host.bot_go();
        self.flush_log();
        self.event(true)
    }
    pub fn toggle_god(&mut self, on: bool) {
        self.host.toggle_god(on);
        self.flush_log();
    }
    pub fn toggle_tells(&mut self, on: bool) {
        self.host.toggle_tells(on);
        self.flush_log();
    }
    pub fn toggle_tom(&mut self, on: bool) {
        self.host.toggle_tom(on);
        self.flush_log();
    }
    pub fn set_range_mode(&mut self, mode: &str) {
        self.host.set_range_mode(mode);
    }
    pub fn set_visible_only(&mut self, on: bool) {
        self.host.w.tom.use_visible_cards_only = on;
        self.host.w.update_theory_of_mind(&mut self.host.rng);
        self.flush_log();
    }
    pub fn record_decision(&mut self, seat: usize, secs: f64) {
        let name = self.host.w.g.players[seat].name.clone();
        self.host.w.record_decision_time(&name, secs);
    }
    pub fn set_table_seats(&mut self, n: usize) -> bool {
        self.host.set_table_seats(n)
    }
    pub fn table_seats(&self) -> usize {
        self.host.table_seats()
    }
    pub fn new_game(&mut self) -> Event {
        self.host.new_game();
        self.host.w.messages.clear();
        self.flush_log();
        Event::Table(Snap::of(&self.host.w, None, false, false))
    }
    pub fn set_lineup(&mut self, l: Vec<(String, String)>) -> Event {
        self.host.set_lineup(&l);
        Event::Table(Snap::of(&self.host.w, None, false, false))
    }
    pub fn reset_bots(&mut self) -> Event {
        let l: Vec<(String, String)> = make_random_bot_lineup(&mut self.host.rng).into_iter().map(|(n, s)| (n.to_string(), s.to_string())).collect();
        self.set_lineup(l)
    }
    pub fn rng_mut(&mut self) -> &mut PyRandom {
        &mut self.host.rng
    }
    pub fn window_mut(&mut self) -> &mut Window {
        &mut self.host.w
    }
    pub fn vote(&mut self) -> Option<Event> {
        let r = self.host.vote_host();
        self.flush_log();
        match r {
            Some(Start::Dealt) => Some(self.event(true)),
            Some(_) => Some(Event::HandOver(Snap::of(&self.host.w, None, false, false))),
            None => None,
        }
    }

    pub fn vote_lists(&self) -> Option<(Vec<String>, Vec<String>, bool)> {
        if !self.host.server.is_running() {
            return None;
        }
        let humans = self.host.humans();
        let ready: Vec<String> = humans.iter().filter(|(s, _)| self.host.votes.contains(s)).map(|(_, n)| n.clone()).collect();
        let waiting: Vec<String> = humans.iter().filter(|(s, _)| !self.host.votes.contains(s)).map(|(_, n)| n.clone()).collect();
        if ready.is_empty() || waiting.is_empty() {
            return None;
        }
        Some((ready, waiting, self.host.votes.contains(&self.host.server.host_seat)))
    }

    pub fn awaiting_guest(&self) -> bool {
        matches!(self.host.turn(), Turn::Guest(_))
    }
    pub fn open_table(&mut self, server: Server) {
        self.host.server = server;
        self.host.w.network_host = true;
    }
    pub fn server(&self) -> &Server {
        &self.host.server
    }
    pub fn host_mut(&mut self) -> &mut Host {
        &mut self.host
    }
    pub fn host(&self) -> &Host {
        &self.host
    }
    pub fn set_seat_god(&mut self, seat: usize, on: bool) {
        self.host.set_seat_god(seat, on);
        self.flush_log();
    }
    pub fn pump(&mut self) -> Option<Event> {
        let stacks = |w: &Window| w.g.players.iter().map(|p| p.stack).collect::<Vec<_>>();
        let before = (self.host.w.g.hand_number, self.host.w.hand_in_progress, self.host.w.need(), self.host.w.g.pot, self.host.w.messages.len(), stacks(&self.host.w));
        let evs = self.host.pump();
        self.flush_log();
        let after = (self.host.w.g.hand_number, self.host.w.hand_in_progress, self.host.w.need(), self.host.w.g.pot, self.host.w.messages.len(), stacks(&self.host.w));
        let seat_change = evs.iter().any(|e| matches!(e, ServerEvent::SeatAssigned(..) | ServerEvent::ClientDisconnected(_)));
        if before != after || seat_change {
            Some(self.event(true))
        } else {
            None
        }
    }
}
