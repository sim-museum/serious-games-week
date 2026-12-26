// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod left;

pub type Rgb = (u8, u8, u8);

pub mod addhere;
pub mod addr;
pub use addhere::{join_failed, unreachable, AddHere, AddRequest};

pub mod watch;
pub use watch::{Watcher, MAX_WATCHERS};

pub mod plus;
pub use plus::{Controller, Display, DisplayPanel, DisplayRow, Task};

pub fn slint_dir() -> &'static str {
    concat!(env!("CARGO_MANIFEST_DIR"), "/ui")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StartRule {
    #[default]
    HostDecides,
    EveryoneReady,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Member {
    pub name: String,
    pub colour: Option<Rgb>,
    pub ready: bool,
    pub computer: bool,
    pub extra: String,
    pub controller: Controller,
}

impl Member {
    pub fn person(name: &str, colour: Option<Rgb>) -> Member {
        Member { name: name.into(), colour, ..Default::default() }
    }

    pub fn computer(label: &str) -> Member {
        Member { name: label.into(), computer: true, ..Default::default() }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum RowState {
    #[default]
    Free = 0,
    Person = 1,
    You = 2,
    Computer = 3,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RowView {
    pub seat: String,
    pub who: String,
    pub state: RowState,
    pub badge: String,
    pub ready: bool,
    pub colour: Option<Rgb>,
    pub extra: String,
    pub controller: String,
    pub controller_ok: bool,
    pub kick: bool,
}

pub const KICK_TEXT: &str = "Send away";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KickTarget {
    Seat(usize),
    Watcher(u64),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoomView {
    pub title: String,
    pub head: String,
    pub addresses: String,
    pub rows: Vec<RowView>,
    pub settings: String,
    pub status: String,
    pub error: String,
    pub host: bool,
    pub pick: bool,
    pub start_text: String,
    pub can_start: bool,
    pub leave_text: String,
    pub show_colour: bool,
    pub show_extra: bool,
    pub ask_password: bool,
    pub password_why: String,
    pub task: String,
    pub task_detail: String,
    pub task_choose: bool,
    pub task_hint: String,
    pub calibrate_text: String,
    pub controller_text: String,
    pub controller_change: String,
    pub display_text: String,
    pub display_open: bool,
    pub display_lines: Vec<(String, String)>,
    pub display_at: usize,
    pub display_keys: String,
    pub add_text: String,
    pub add_open: bool,
    pub add_device: String,
    pub add_screen: String,
    pub add_name: String,
    pub add_note: String,
}

pub const DISPLAY_KEYS: &str = "For this computer or this player's own window: applied when the game starts, and kept. Up / Down: a row, Left / Right: change it, Enter: done.";
pub const DISPLAY_KEYS_PAD: &str = "For this computer or this player's own window: applied when the game starts, and kept. D-pad up / down: a row, D-pad left / right: change it, A: done.";

#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    pub free_host: String,
    pub free_guest: String,
    pub ready: String,
    pub guest_head: String,
    pub start: String,
    pub not_ready: String,
    pub cancel: String,
    pub leave: String,
    pub host_mark: String,
    pub calibrate: String,
    pub display: String,
    pub task_hint: String,
    pub stop_watching: String,
}

impl Words {
    pub fn for_rule(rule: StartRule) -> Words {
        match rule {
            StartRule::HostDecides => Words {
                free_host: "open: nobody yet (the computer plays it if left empty)".into(),
                free_guest: "free: click to sit here".into(),
                ready: "Ready".into(),
                guest_head: "Click an empty seat to sit there; the host starts the game.".into(),
                start: "Start Game".into(),
                not_ready: "Not ready".into(),
                cancel: "Cancel".into(),
                leave: "Leave Table".into(),
                host_mark: "(host)".into(),
                calibrate: "Calibrate controller".into(),
                display: "Display".into(),
                task_hint: String::new(),
                stop_watching: "Stop watching".into(),
            },
            StartRule::EveryoneReady => Words {
                free_host: "free: waiting for a player to join…".into(),
                free_guest: "free: waiting for a player to join…".into(),
                ready: "Ready".into(),
                guest_head: "The host sets the game. It starts when every player has pressed Start.".into(),
                start: "Start".into(),
                not_ready: "Not ready".into(),
                cancel: "Cancel".into(),
                leave: "Leave Table".into(),
                host_mark: "(host)".into(),
                calibrate: "Calibrate controller".into(),
                display: "Display".into(),
                task_hint: String::new(),
                stop_watching: "Stop watching".into(),
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaving {
    CloseTable,
    LeaveTable,
}

#[derive(Clone, Debug, Default)]
pub struct Room {
    pub game: String,
    pub rule: StartRule,
    pub is_host: bool,
    pub seats: Vec<String>,
    pub who: Vec<Option<Member>>,
    pub me: Option<usize>,
    pub host_seat: Option<usize>,
    pub connected: bool,
    pub note: String,
    pub connecting: String,
    pub port: u16,
    pub addresses: Vec<(String, String)>,
    pub settings: Vec<String>,
    pub target: Option<String>,
    pub status_line: Option<String>,
    pub pick_seats: bool,
    pub host_picks: bool,
    pub guests_ready: bool,
    pub confirm_open: bool,
    pub rejoin: Option<(String, u16)>,
    pub task: Task,
    pub tasks: Vec<String>,
    pub display: Option<DisplayPanel>,
    pub add_here: Option<AddHere>,
    pub watchers: Vec<Watcher>,
    pub watching: bool,
    start_armed: bool,
    pub words: Words,
    pub on_pad: bool,
    pub controller_choices: Vec<(String, String)>,
    pub controller_at: usize,
    pub pads_here: bool,
    pub kick: bool,
    pub host_watching: bool,
    announce: bool,
    started: bool,
    closed: bool,
    my_name: String,
}

impl Default for Words {
    fn default() -> Self {
        Words::for_rule(StartRule::HostDecides)
    }
}

impl Room {
    #[allow(clippy::too_many_arguments)]
    pub fn host(game: &str, rule: StartRule, name: &str, seats: &[&str], my_seat: usize, colour: Option<Rgb>, port: u16, addresses: Vec<(String, String)>) -> Room {
        let mut who = vec![None; seats.len()];
        who[my_seat] = Some(Member::person(name, colour));
        Room {
            game: game.into(),
            rule,
            is_host: true,
            seats: seats.iter().map(|s| s.to_string()).collect(),
            who,
            me: Some(my_seat),
            host_seat: Some(my_seat),
            connected: true,
            port,
            addresses,
            words: Words::for_rule(rule),
            announce: true,
            my_name: name.into(),
            ..Default::default()
        }
    }

    pub fn guest(game: &str, rule: StartRule, name: &str, seats: &[&str], connecting: &str) -> Room {
        Room {
            game: game.into(),
            rule,
            is_host: false,
            seats: seats.iter().map(|s| s.to_string()).collect(),
            who: vec![None; seats.len()],
            connecting: connecting.into(),
            words: Words::for_rule(rule),
            my_name: name.into(),
            ..Default::default()
        }
    }

    pub fn my_name(&self) -> &str {
        &self.my_name
    }

    fn my_seat_member(&mut self) -> Option<&mut Member> {
        self.me.and_then(|i| self.who.get_mut(i)).and_then(|m| m.as_mut())
    }

    pub fn host_said(&mut self, host_name: &str, host_seat: usize, my_seat: usize, colour: Option<Rgb>) {
        let ready = self.my_seat_member().is_some_and(|m| m.ready);
        let host_ready = self.host_seat.and_then(|h| self.who[h].as_ref()).is_some_and(|m| m.ready);
        let host_colour = self.host_seat.and_then(|h| self.who[h].as_ref()).and_then(|m| m.colour);
        let (mine, host_ctl) = (self.my_controller(), self.host_seat.and_then(|h| self.who[h].as_ref()).map(|m| m.controller.clone()).unwrap_or_default());
        self.who = vec![None; self.seats.len()];
        self.who[host_seat] = Some(Member { name: host_name.into(), colour: host_colour, ready: host_ready, controller: host_ctl, ..Default::default() });
        self.who[my_seat] = Some(Member { name: self.my_name.clone(), colour, ready, controller: mine, ..Default::default() });
        self.host_seat = Some(host_seat);
        self.me = Some(my_seat);
        self.connected = true;
        self.note.clear();
    }

    pub fn set_member(&mut self, seat: usize, m: Option<Member>) {
        if let Some(w) = self.who.get_mut(seat) {
            *w = m;
        }
    }

    pub fn set_my_controller(&mut self, c: Controller) {
        if let Some(m) = self.my_seat_member() {
            m.controller = c;
        }
    }

    pub fn pad_words(&self) -> bool {
        self.on_pad || matches!(self.my_controller(), Controller::Device { ref kind, .. } | Controller::Kind(ref kind) if kind == "gamepad" || kind == "pad")
    }

    pub fn set_controller_choices(&mut self, choices: Vec<(String, String)>, current: &str) {
        self.controller_at = choices.iter().position(|(k, _)| k == current).unwrap_or(0);
        self.controller_choices = choices;
    }

    pub fn step_controller(&mut self, d: i32) -> Option<String> {
        let n = self.controller_choices.len();
        if n < 2 {
            return None;
        }
        self.controller_at = (self.controller_at as i64 + d.signum() as i64).rem_euclid(n as i64) as usize;
        self.controller_choices.get(self.controller_at).map(|(k, _)| k.clone())
    }

    pub fn set_pads_here(&mut self, on: bool) {
        self.pads_here = on;
    }

    pub fn my_controller(&self) -> Controller {
        self.me.and_then(|i| self.who.get(i)).and_then(|w| w.as_ref()).map(|m| m.controller.clone()).unwrap_or_default()
    }

    pub fn set_controller(&mut self, seat: usize, c: Controller) {
        if let Some(Some(m)) = self.who.get_mut(seat) {
            m.controller = c;
        }
    }

    pub fn not_calibrated(&self) -> Vec<String> {
        self.who.iter().filter_map(|w| w.as_ref()).filter(|m| !m.computer && !m.controller.ok()).map(|m| m.name.clone()).collect()
    }

    pub fn task_index(&self) -> Option<usize> {
        self.tasks.iter().position(|t| *t == self.task.name)
    }

    pub fn step_task(&mut self, d: i32) -> Option<usize> {
        if !self.is_host || self.tasks.len() < 2 || self.started || self.closed {
            return None;
        }
        let n = self.tasks.len() as i32;
        let i = self.task_index().unwrap_or(0) as i32;
        let j = (((i + d.signum()) % n + n) % n) as usize;
        self.task = Task::new(&self.tasks[j], "");
        self.unready_guests();
        Some(j)
    }

    pub fn choose_task(&mut self, t: Task) -> bool {
        let changed = t.name != self.task.name;
        if changed && self.is_host {
            self.unready_guests();
        }
        self.task = t;
        changed
    }

    fn unready_guests(&mut self) {
        let host = self.host_seat;
        for (i, w) in self.who.iter_mut().enumerate() {
            if Some(i) != host {
                if let Some(m) = w.as_mut() {
                    m.ready = false;
                }
            }
        }
        self.start_armed = false;
    }

    pub fn host_task(&mut self, t: Task) -> bool {
        let changed = !self.task.name.is_empty() && t.name != self.task.name;
        if changed {
            if let Some(m) = self.my_seat_member() {
                m.ready = false;
            }
            self.note = format!("The host chose another task: {}. Press {} again when you are.", t.name, plain(&self.words.ready));
        }
        self.task = t;
        changed
    }

    pub fn back_to_room(&mut self, t: Option<Task>) {
        self.started = false;
        self.closed = false;
        self.start_armed = false;
        for w in self.who.iter_mut() {
            if w.as_ref().is_some_and(|m| m.computer) {
                *w = None;
            } else if let Some(m) = w.as_mut() {
                m.ready = false;
            }
        }
        if let Some(t) = t {
            self.task = t;
        }
        self.note.clear();
    }

    pub fn set_connected(&mut self, on: bool) {
        self.connected = on;
    }

    pub fn seat_me(&mut self, seat: Option<usize>) {
        self.me = seat;
        if let Some(s) = seat {
            if self.who.get(s).is_some_and(|w| w.is_none()) {
                self.who[s] = Some(Member::person(&self.my_name.clone(), None));
            }
        }
    }

    pub fn joined(&mut self, seat: usize, name: &str, colour: Option<Rgb>) {
        if let Some(w) = self.who.get_mut(seat) {
            *w = Some(Member::person(name, colour));
        }
        self.start_armed = false;
        self.note.clear();
    }

    pub fn join_first_free(&mut self, name: &str, colour: Option<Rgb>) -> Option<usize> {
        let seat = self.who.iter().position(|w| w.is_none())?;
        self.joined(seat, name, colour);
        Some(seat)
    }

    pub fn left(&mut self, seat: Option<usize>, why: &str) {
        let mut w = why.trim().to_string();
        if !w.is_empty() && !w.ends_with('.') {
            w.push('.');
        }
        let mut c = w.chars();
        self.start_armed = false;
        self.note = c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default();
        if self.is_host {
            if let Some(s) = seat.filter(|s| Some(*s) != self.me) {
                if let Some(w) = self.who.get_mut(s) {
                    *w = None;
                }
            }
        } else {
            self.connected = false;
            for (i, w) in self.who.iter_mut().enumerate() {
                if Some(i) != self.me {
                    if let Some(m) = w.as_mut() {
                        m.ready = false;
                    }
                }
            }
        }
    }

    pub fn ask_password(&mut self, why: &str) {
        self.left(None, why);
    }

    pub fn asking_password(&self) -> bool {
        !self.is_host && !self.connected && !self.started && !self.closed && iq_joinauth::is_password_refusal(&self.note)
    }

    pub fn password_retry(&mut self) -> Option<(String, u16)> {
        if !self.asking_password() {
            return None;
        }
        self.note.clear();
        if let Some((h, p)) = &self.rejoin {
            self.connecting = format!("Connecting to {h}:{p} ...");
        }
        Some(self.rejoin.clone().unwrap_or_default())
    }

    pub fn ready_from(&mut self, seat: usize, on: bool) {
        if let Some(Some(m)) = self.who.get_mut(seat) {
            m.ready = on;
        }
    }

    pub fn set_colour(&mut self, seat: usize, colour: Option<Rgb>) {
        if let Some(Some(m)) = self.who.get_mut(seat) {
            m.colour = colour;
        }
    }

    pub fn colour_taken(&self, colour: Rgb, except: Option<usize>) -> bool {
        self.who.iter().enumerate().any(|(i, w)| Some(i) != except && w.as_ref().is_some_and(|m| m.colour == Some(colour)))
    }

    pub fn free_colour(&self, palette: &[Rgb], wanted: Option<Rgb>, except: Option<usize>) -> Option<Rgb> {
        wanted.filter(|c| !self.colour_taken(*c, except)).or_else(|| palette.iter().copied().find(|c| !self.colour_taken(*c, except)))
    }

    fn has_ready(&self) -> bool {
        self.rule == StartRule::EveryoneReady || (self.guests_ready && !self.is_host)
    }

    pub fn guests_not_ready(&self) -> Vec<String> {
        self.who.iter().enumerate().filter(|(i, _)| Some(*i) != self.host_seat).filter_map(|(_, w)| w.as_ref()).filter(|m| !m.computer && !m.ready).map(|m| m.name.clone()).collect()
    }

    pub fn toggle_ready(&mut self) -> Option<bool> {
        if !self.connected || !self.has_ready() || self.watching {
            return None;
        }
        let m = self.my_seat_member()?;
        m.ready = !m.ready;
        Some(m.ready)
    }

    pub fn me_ready(&self) -> bool {
        self.me.and_then(|i| self.who[i].as_ref()).is_some_and(|m| m.ready)
    }

    pub fn everyone_ready(&self) -> bool {
        self.connected && self.who.iter().all(|w| w.as_ref().is_some_and(|m| m.ready || m.computer))
    }

    pub fn can_start(&self) -> bool {
        self.is_host
            && !self.closed
            && !self.started
            && match self.rule {
                StartRule::HostDecides => self.connected && (!self.guests_ready || (self.people() > 1 && self.guests_not_ready().is_empty())),
                StartRule::EveryoneReady => self.everyone_ready(),
            }
    }

    pub fn start(&mut self) -> Result<Vec<usize>, String> {
        if !self.is_host {
            return Err("Only the host starts the game.".into());
        }
        let free: Vec<usize> = (0..self.who.len()).filter(|i| self.who[*i].is_none()).collect();
        if !self.can_start() {
            let why = if self.closed || self.started {
                String::new()
            } else if self.rule == StartRule::HostDecides && self.people() <= 1 {
                format!("Nobody has joined yet: {} is on once a player has joined and pressed {}.", plain(&self.words.start), plain(&self.words.ready))
            } else if self.rule == StartRule::HostDecides {
                format!("Waiting for {} to press {}.", self.guests_not_ready().join(", "), plain(&self.words.ready))
            } else {
                "Not every player is ready.".into()
            };
            self.note.clone_from(&why);
            return Err(why);
        }
        if self.rule == StartRule::HostDecides && self.confirm_open && !free.is_empty() && !self.start_armed {
            self.start_armed = true;
            let open: Vec<&str> = free.iter().map(|i| self.seats[*i].as_str()).collect();
            let why = format!("{} still open: press {} again to start without {}.", open.join(", "), plain(&self.words.start), if open.len() == 1 { "it" } else { "them" });
            self.note.clone_from(&why);
            return Err(why);
        }
        self.note.clear();
        for &i in &free {
            self.who[i] = Some(Member::computer("the computer"));
        }
        self.started = true;
        Ok(free)
    }

    pub fn started_by_host(&mut self) {
        self.started = true;
    }

    pub fn started(&self) -> bool {
        self.started
    }

    pub fn leave(&mut self) -> Leaving {
        self.closed = true;
        if self.is_host { Leaving::CloseTable } else { Leaving::LeaveTable }
    }

    pub fn closed(&self) -> bool {
        self.closed
    }

    pub fn set_announce(&mut self, on: bool) {
        self.announce = on;
    }

    pub fn announcing(&self) -> bool {
        self.is_host && self.announce && !self.started && !self.closed
    }

    pub fn people(&self) -> usize {
        self.who.iter().filter(|w| w.as_ref().is_some_and(|m| !m.computer)).count()
    }

    fn name_in(&self, seat: Option<usize>) -> Option<String> {
        seat.and_then(|i| self.who.get(i)).and_then(|w| w.as_ref()).map(|m| m.name.clone())
    }

    fn for_player(&self, t: &str) -> String {
        let device = self.pad_words() || matches!(self.my_controller(), Controller::Device { .. } | Controller::Kind(_));
        if device { t.replace("Click", "Pick").replace("click", "pick") } else { t.to_string() }
    }

    fn row(&self, i: usize, seat: &str) -> RowView {
        let badged = self.rule == StartRule::EveryoneReady || (self.guests_ready && Some(i) != self.host_seat);
        match &self.who[i] {
            Some(m) if m.computer => RowView { seat: seat.into(), who: m.name.clone(), state: RowState::Computer, colour: m.colour, extra: m.extra.clone(), controller_ok: true, ..Default::default() },
            Some(m) => {
                let (me, host) = (Some(i) == self.me && !self.host_watching, Some(i) == self.host_seat);
                let who = match (me, host) {
                    (true, true) => format!("{} (you, the host)", m.name),
                    (true, false) => format!("{} (you)", m.name),
                    (false, true) if !self.is_host => format!("{} {}", m.name, self.words.host_mark),
                    _ => m.name.clone(),
                };
                let ready = badged && m.ready && self.connected;
                RowView {
                    seat: seat.into(),
                    who,
                    state: if me { RowState::You } else { RowState::Person },
                    badge: if badged { if ready { "Ready" } else { "Not ready" }.into() } else { String::new() },
                    ready,
                    colour: m.colour,
                    extra: m.extra.clone(),
                    controller: m.controller.words(),
                    controller_ok: m.controller.ok(),
                    kick: self.may_kick() && !me,
                }
            }
            None if !self.is_host && !self.connected => RowView { seat: seat.into(), state: RowState::Computer, controller_ok: true, ..Default::default() },
            None => RowView { seat: seat.into(), who: self.for_player(if self.is_host { &self.words.free_host } else { &self.words.free_guest }), state: RowState::Free, controller_ok: true, ..Default::default() },
        }
    }

    fn rule_status(&self) -> String {
        let free = self.who.iter().any(|w| w.is_none());
        if !self.is_host && !self.connected {
            return if self.note.is_empty() { self.connecting.clone() } else { format!("Press {} to go back.", plain(&self.words.leave)) };
        }
        match self.rule {
            StartRule::HostDecides if self.is_host && self.guests_ready && self.people() > 1 && !self.guests_not_ready().is_empty() => {
                format!("Waiting for {} to press {}.", self.guests_not_ready().join(", "), plain(&self.words.ready))
            }
            StartRule::HostDecides if self.is_host => {
                format!("{}/{} seats have people. {} fills the empty seats with the computer.", self.people(), self.seats.len(), plain(&self.words.start))
            }
            StartRule::HostDecides => match self.me {
                Some(s) => format!("Seated at {}. Waiting for the host to start the game...", self.seats[s]),
                None if self.pick_seats => "Connected. Click an empty seat to claim it.".into(),
                None => "Connected. Waiting for the host to start the game...".into(),
            },
            StartRule::EveryoneReady => {
                let others = |want: bool| -> Vec<String> {
                    self.who.iter().enumerate().filter(|(i, _)| Some(*i) != self.me).filter_map(|(_, w)| w.as_ref()).filter(|m| !m.computer && m.ready == want).map(|m| m.name.clone()).collect()
                };
                let (waiting, others_ready) = (others(false), others(true));
                let me_ready = self.me_ready();
                if free {
                    if me_ready { "Ready: waiting for a player to join…".into() } else { "Waiting for a player to join…".into() }
                } else if me_ready && waiting.is_empty() {
                    "Everyone is ready: the game starts.".into()
                } else if me_ready {
                    format!("Ready: waiting for {}.", waiting.join(", "))
                } else if !others_ready.is_empty() && waiting.is_empty() {
                    format!("{} {} ready: press {} to begin.", others_ready.join(", "), if others_ready.len() == 1 { "is" } else { "are" }, plain(&self.words.start))
                } else {
                    format!("Press {} when you are ready.", plain(&self.words.start))
                }
            }
        }
    }

    pub fn add_offered(&self) -> bool {
        self.add_could_be_offered() && !self.add_here.as_ref().is_some_and(AddHere::full)
    }

    fn add_could_be_offered(&self) -> bool {
        self.add_here.is_some()
            && !self.started
            && !self.closed
            && !self.asking_password()
            && (self.who.iter().any(|w| w.is_none()) || self.add_here.as_ref().is_some_and(|a| a.any_time))
            && (self.is_host || (self.connected && self.me.is_some()))
            && !self.watching
    }

    pub fn add_toggle(&mut self) {
        if let Some(a) = self.add_here.as_mut() {
            a.toggle();
        }
    }

    pub fn add_step(&mut self, which: i32, d: i32) {
        if let Some(a) = self.add_here.as_mut() {
            a.step(which, d);
        }
    }

    pub fn add_name(&mut self, text: &str) {
        if let Some(a) = self.add_here.as_mut() {
            a.set_name(text);
        }
    }

    pub fn add_confirm(&mut self) -> Option<AddRequest> {
        if !self.add_offered() {
            return None;
        }
        self.add_here.as_mut()?.confirm()
    }

    pub(crate) fn may_kick(&self) -> bool {
        self.kick && self.is_host && !self.started && !self.closed
    }

    pub fn kick_target(&self, row: usize) -> Option<KickTarget> {
        let v = self.view();
        if !v.rows.get(row).is_some_and(|r| r.kick) {
            return None;
        }
        if row < self.seats.len() {
            return Some(KickTarget::Seat(row));
        }
        self.watchers.get(row - self.seats.len()).map(|w| KickTarget::Watcher(w.id))
    }

    pub fn view(&self) -> RoomView {
        let mut rows: Vec<RowView> = self.seats.iter().enumerate().map(|(i, s)| self.row(i, s)).collect();
        rows.extend(self.watcher_rows());
        let (head, addresses) = if self.is_host {
            let port = self.port;
            let lines = addr::share_lines(&self.addresses, None, &format!(":{port}"));
            (
                format!("Hosting on port {port}. Players on this local network see this table in their lobby; or they type one of these:"),
                if lines.is_empty() { "no network found".to_string() } else { lines.join("\n") },
            )
        } else {
            (self.for_player(&self.words.guest_head), String::new())
        };
        let title = if self.is_host {
            format!("{}: waiting room (host)", self.game)
        } else {
            match (&self.target, self.name_in(self.host_seat)) {
                (_, Some(h)) if self.watching && self.connected => format!("{}: watching {h}'s table", self.game),
                (Some(t), _) => format!("{}: joining {t}", self.game),
                (None, Some(h)) if self.connected => format!("{}: joining {h}'s table", self.game),
                _ => format!("{}: joining a table", self.game),
            }
        };
        let everyone = self.rule == StartRule::EveryoneReady;
        let asking = self.asking_password();
        let (start_text, can_start) = match self.rule {
            _ if self.watching => (String::new(), false),
            StartRule::HostDecides if self.is_host => (self.words.start.clone(), self.can_start()),
            StartRule::HostDecides if self.guests_ready => (if self.me_ready() { self.words.not_ready.clone() } else { self.words.ready.clone() }, self.connected && self.me.is_some()),
            StartRule::HostDecides => (String::new(), false),
            StartRule::EveryoneReady => (if self.me_ready() { self.words.not_ready.clone() } else { self.words.start.clone() }, self.connected),
        };
        let task_choose = self.is_host && self.tasks.len() > 1 && !self.started && !self.closed;
        let mut status = if asking {
            format!("Type the password the host gave you and press Try again, or {} to go back.", plain(&self.words.leave))
        } else {
            let s = if self.watching && self.connected { watch::WATCHER_STATUS.to_string() } else { self.status_line.clone().unwrap_or_else(|| self.rule_status()) };
            match self.watching_text() {
                w if w.is_empty() => s,
                w => format!("{s} {w}."),
            }
        };
        let nc = self.not_calibrated();
        if self.is_host && !nc.is_empty() && !asking {
            status.push_str(&format!(" Controller not calibrated yet: {}.", nc.join(", ")));
        }
        let status = self.for_player(&status);
        let panel = self.display.as_ref();
        let add = self.add_here.as_ref().filter(|_| self.add_offered());
        RoomView {
            add_text: if add.is_some() { addhere::LINK.to_string() } else { String::new() },
            add_open: add.is_some_and(|a| a.open),
            add_device: add.map(AddHere::device_text).unwrap_or_default(),
            add_screen: add.map(AddHere::screen_text).unwrap_or_default(),
            add_name: add.map(|a| a.name.clone()).unwrap_or_default(),
            add_note: match add {
                Some(a) => a.note.clone(),
                None => self.add_here.as_ref().filter(|a| a.full() && self.add_could_be_offered()).map(|a| a.limit_note.clone()).unwrap_or_default(),
            },
            task: if self.task.name.is_empty() { String::new() } else { format!("Task: {}", self.task.name) },
            task_detail: self.task.detail.clone(),
            task_choose,
            task_hint: if task_choose { self.words.task_hint.clone() } else { String::new() },
            calibrate_text: if (self.my_controller().calibratable() || self.pads_here) && !asking && !self.watching { self.words.calibrate.clone() } else { String::new() },
            controller_text: match self.controller_choices.get(self.controller_at) {
                Some((_, w)) if !asking && !self.watching => format!("Controller: {w}"),
                _ => String::new(),
            },
            controller_change: if self.controller_choices.len() >= 2 && !asking && !self.watching { "Change controller".into() } else { String::new() },
            display_text: if panel.is_some() && !asking { self.words.display.clone() } else { String::new() },
            display_open: panel.is_some_and(|p| p.open),
            display_lines: panel.map(|p| p.lines()).unwrap_or_default(),
            display_at: panel.map_or(0, |p| p.at),
            display_keys: if self.pad_words() { DISPLAY_KEYS_PAD } else { DISPLAY_KEYS }.into(),
            title,
            head,
            addresses,
            show_colour: rows.iter().any(|r| r.colour.is_some()),
            show_extra: rows.iter().any(|r| !r.extra.is_empty()),
            rows,
            settings: self.settings.join("\n"),
            status,
            error: if asking { String::new() } else { self.note.clone() },
            ask_password: asking,
            password_why: if asking { self.note.clone() } else { String::new() },
            host: self.is_host,
            pick: self.pick_seats && (if self.is_host { self.host_picks } else { self.connected }) && !everyone,
            start_text,
            can_start,
            leave_text: if self.is_host {
                self.words.cancel.clone()
            } else if self.watching {
                self.words.stop_watching.clone()
            } else {
                self.words.leave.clone()
            },
        }
    }
}

fn plain(s: &str) -> &str {
    s.split(" (").next().unwrap_or(s)
}

#[macro_export]
macro_rules! slint_rows {
    ($Row:ident, $view:expr) => {{
        let rows: ::std::vec::Vec<$Row> = $view
            .rows
            .iter()
            .map(|r: &$crate::RowView| {
                let (cr, cg, cb) = r.colour.unwrap_or((0, 0, 0));
                $Row {
                    seat: r.seat.as_str().into(),
                    who: r.who.as_str().into(),
                    state: r.state as i32,
                    badge: r.badge.as_str().into(),
                    ready: r.ready,
                    colour: slint::Color::from_rgb_u8(cr, cg, cb),
                    has_colour: r.colour.is_some(),
                    extra: r.extra.as_str().into(),
                    controller: r.controller.as_str().into(),
                    controller_ok: r.controller_ok,
                    kick: r.kick,
                }
            })
            .collect();
        slint::ModelRc::new(slint::VecModel::from(rows))
    }};
}

#[macro_export]
macro_rules! push_room {
    ($win:expr, $Row:ident, $view:expr) => {{
        let v: ::std::option::Option<$crate::RoomView> = $view;
        $win.set_room_open(v.is_some());
        if let Some(v) = v {
            $win.set_room_rows($crate::slint_rows!($Row, v));
            $win.set_room_title(v.title.into());
            $win.set_room_head(v.head.into());
            $win.set_room_addresses(v.addresses.into());
            $win.set_room_settings(v.settings.into());
            $win.set_room_status(v.status.into());
            $win.set_room_error(v.error.into());
            $win.set_room_host(v.host);
            $win.set_room_pick(v.pick);
            $win.set_room_start_text(v.start_text.into());
            $win.set_room_leave_text(v.leave_text.into());
            $win.set_room_can_start(v.can_start);
            $win.set_room_show_colour(v.show_colour);
            $win.set_room_show_extra(v.show_extra);
            $win.set_room_ask_password(v.ask_password);
            $win.set_room_password_why(v.password_why.into());
        }
    }};
}

#[macro_export]
macro_rules! push_room_plus {
    ($win:expr, $Line:ident, $view:expr) => {{
        let v: &$crate::RoomView = $view;
        $win.set_room_task(v.task.as_str().into());
        $win.set_room_task_detail(v.task_detail.as_str().into());
        $win.set_room_task_choose(v.task_choose);
        $win.set_room_task_hint(v.task_hint.as_str().into());
        $win.set_room_calibrate_text(v.calibrate_text.as_str().into());
        $win.set_room_display_text(v.display_text.as_str().into());
        $win.set_room_display_open(v.display_open);
        let lines: ::std::vec::Vec<$Line> = v.display_lines.iter().map(|(l, val)| $Line { label: l.as_str().into(), value: val.as_str().into() }).collect();
        $win.set_room_display_rows(slint::ModelRc::new(slint::VecModel::from(lines)));
        $win.set_room_display_at(v.display_at as i32);
        $win.set_room_display_keys(v.display_keys.as_str().into());
    }};
}

#[macro_export]
macro_rules! push_room_controller {
    ($win:expr, $view:expr) => {{
        let v: &$crate::RoomView = $view;
        $win.set_room_controller_text(v.controller_text.as_str().into());
        $win.set_room_controller_change(v.controller_change.as_str().into());
    }};
}

#[macro_export]
macro_rules! push_room_add {
    ($win:expr, $view:expr) => {{
        let v: &$crate::RoomView = $view;
        $win.set_room_add_text(v.add_text.as_str().into());
        $win.set_room_add_open(v.add_open);
        $win.set_room_add_device(v.add_device.as_str().into());
        $win.set_room_add_screen(v.add_screen.as_str().into());
        $win.set_room_add_name(v.add_name.as_str().into());
        $win.set_room_add_note(v.add_note.as_str().into());
    }};
}

#[cfg(test)]
mod tests;
