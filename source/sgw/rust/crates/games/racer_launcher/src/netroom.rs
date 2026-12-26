// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use iq_lobby::{Controller, DisplayPanel, Member, Room, RoomView, StartRule, Task};
use slint::ComponentHandle;

use crate::model::{Drive, World, SEAT_NAMES, TRACK_NAMES};
use crate::ui::{DisplayLine, Launcher, RoomRow, State};
use racer_net::room::{self, Driver, SeatState};

pub const GAME: &str = "Sim Racing";
pub const BEACON_GAME: &str = "racer";

pub fn beacon_port() -> u16 {
    std::env::var("SGW_BEACON_PORT").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(iq_sgwplay::beacon::PORT)
}

const LOST_S: f64 = 5.0;
const NOT_ANSWERED: &str = "The host has not answered";
const CLOSED: &str = "The host has closed the race.";
const NOBODY: &str = "Nobody has joined yet: Start Game is on once a player has joined and pressed Ready.";

fn seat_name(k: usize) -> String {
    if k == 0 { "Grid 1 (pole)".into() } else { format!("Grid {}", k + 1) }
}

const SESSION_ROW: &str = "Joining the host's session";
const SESSION_ON: &str = "The host's practice or qualifying is under way: press Ready to join it (or Leave).";
const RACING: &str = "The host's race is under way: Ready comes back after the race (or Leave).";

pub const CAL_HEAD: &str = "Calibrate your controller:";

const NO_CAR: &str = "no car yet";
const TAKEN: &str = "is taken: another driver was first; choose another";

pub const TASKS: [&str; 4] = ["Practice", "Qualifying and race", "Race", "Skidpad"];
const TASK_HINT: &str = "Race settings for the rest";

fn skidpad_track() -> usize {
    TRACK_NAMES.iter().position(|t| t.starts_with("Skidpad")).unwrap_or(1)
}

pub fn task_of(d: &Drive, w: &World) -> Task {
    let track = TRACK_NAMES.get(d.track).copied().unwrap_or("?").to_string();
    let cars = if d.car_set(w) == "55" { "1955 cars" } else { "1967 cars" };
    let field = match d.computer_cars(w) { 0 => "no computer cars".to_string(), 1 => "1 computer car".to_string(), n => format!("{n} computer cars") };
    if track.starts_with("Skidpad") {
        return Task::new("Skidpad", &format!("The test area, {cars}, no computer cars"));
    }
    if d.mode != 1 {
        return Task::new("Practice", &format!("{track}, {cars}, {field}"));
    }
    let laps = d.laps.max(1);
    let detail = format!("{track}, {laps} lap{}, {cars}, {field}", if laps == 1 { "" } else { "s" });
    Task::new(if d.qual { "Qualifying and race" } else { "Race" }, &detail)
}

pub fn set_task(d: &mut Drive, w: &World, name: &str, before: &mut usize) {
    let skid = skidpad_track();
    if name == "Skidpad" {
        if d.track != skid { *before = d.track; }
        d.set_track(w, skid);
        return;
    }
    if d.track == skid { d.set_track(w, if *before == skid { 0 } else { *before }); }
    d.mode = if name == "Practice" { 0 } else { 1 };
    d.qual = name == "Qualifying and race";
}

fn views() -> Vec<(String, String)> {
    vec![("chase".into(), "chase view (behind the car)".into()), ("cockpit".into(), "cockpit view".into())]
}

pub fn room_for(d: &Drive) -> Option<Room> {
    if !d.locked { return None; }
    let port = d.net_port.clamp(1, 65535) as u16;
    let target = format!("{}:{}", d.net_host.trim(), d.net_port);
    let name = d.plan.as_ref().and_then(|p| p.name.clone()).unwrap_or_default();
    let mut r = match d.net_mode {
        1 => Room::host(GAME, StartRule::HostDecides, &name, &[SEAT_NAMES[0]], 0, None, port, vec![]),
        2 if d.net_watch => {
            let mut r = Room::watcher(GAME, StartRule::HostDecides, &name, &[], &format!("Looking for the host at {target}..."));
            r.target = Some(target);
            r
        }
        2 => {
            let mut r = Room::guest(GAME, StartRule::HostDecides, &name, &[], &format!("Looking for the host at {target}..."));
            r.target = Some(target);
            r.pick_seats = true;
            r
        }
        _ => return None,
    };
    r.guests_ready = true;
    r.confirm_open = true;
    let w = &mut r.words;
    w.free_host = "open: nobody yet".into();
    w.free_guest = "free: click to start from here".into();
    w.guest_head = "The host sets the race; check your own choices, then press Ready.".into();
    w.leave = "Leave".into();
    r.status_line = Some(if r.is_host { "Waiting for players to join...".into() } else { r.connecting.clone() });
    r.add_here = Some(iq_lobby::AddHere::new(vec![], iq_sgwplay::local::monitor_names()));
    Some(r)
}

pub fn settings_lines(d: &Drive, w: &World) -> Vec<(String, String)> {
    let track = TRACK_NAMES.get(d.track).copied().unwrap_or("?").to_string();
    let skidpad = track.starts_with("Skidpad");
    let race = d.mode == 1 && !skidpad;
    let mut v = vec![("Track".to_string(), track)];
    v.push(("Session".into(), if race { if d.qual { "Race, qualifying first".into() } else { "Race".into() } } else { "Practice".into() }));
    if race { v.push(("Laps".into(), d.laps.max(1).to_string())); }
    v.push(("Opponents".into(), format!("{} computer cars, pace {}%", d.computer_cars(w), d.ai_pct)));
    v.push(("AI style".into(), if d.ai_style == "racecraft" { format!("racecraft, aggression {}%", (d.aggr * 100.0).round() as i64) } else { "follow the line".into() }));
    let tyres = if w.crossply && w.radial { format!(", {}", crate::model::tyre_words(d.crossply_on(w))) } else { String::new() };
    v.push(("Cars".into(), format!("{}{tyres}", if d.car_set(w) == "55" { "1955" } else { "1967" })));
    v.push(("Weather".into(), format!("{}, {} pit repairs", if d.wet != 0 && w.radial && !skidpad { "wet" } else { "dry" }, d.pit_repairs_word())));
    v
}

fn kind_word(class: crate::evdev::DevClass) -> &'static str {
    match class {
        crate::evdev::DevClass::Wheel => "wheel",
        crate::evdev::DevClass::Stick => "joystick",
        crate::evdev::DevClass::Pad => "gamepad",
        crate::evdev::DevClass::Unknown => "controller",
    }
}

pub fn drivers_here(d: &Drive, w: &World) -> Vec<Driver> {
    let cars = d.cars(w);
    let label = |key: &str| cars.iter().find(|c| c.1 == key).map_or(key.to_string(), |c| c.0.clone());
    let players = d.plan.as_ref().map(|p| p.players()).unwrap_or_default();
    players.iter().enumerate().map(|(k, p)| Driver { name: p.1.trim().to_string(), colour: p.2.clone(), car: label(&d.seat_car(w, k)), slot: if k == 0 && d.net_mode == 2 { d.net_slot_want } else { 0 }, ctl: String::new() }).collect()
}

pub fn start_aids(d: &Drive) -> String {
    if d.aids_off || d.gearbox != 0 { String::new() } else { racer_net::AID_AUTO_GEARS.to_string() }
}

fn palette() -> Vec<String> { iq_sgwplay::seats::PLAYER_COLOURS.iter().map(|c| c.0.to_string()).collect() }

const NEAREST: &str = "the nearest free colour";

pub fn colour_taken_note(wants: &[Driver], seats: &[room::Seat], me: u32) -> Option<String> {
    use iq_sgwplay::seats::colour_words;
    let mine: Vec<&room::Seat> = seats.iter().filter(|s| s.id == me).collect();
    let mut out: Vec<String> = vec![];
    for (k, (d, s)) in wants.iter().zip(mine.iter()).enumerate() {
        let want = d.colour.trim();
        if colour_words(want).is_empty() || s.colour.eq_ignore_ascii_case(want) || s.colour.is_empty() {
            continue;
        }
        let holder = seats.iter().find(|o| o.colour.eq_ignore_ascii_case(want) && !(o.id == me && o.slot == s.slot)).map_or("another driver".to_string(), |o| o.name.trim().to_string());
        let who = if k == 0 && wants.len() == 1 { "you drive".to_string() } else { format!("{} drives", d.name.trim()) };
        out.push(format!("{} is already {holder}'s (they joined first), so {who} in {}, {NEAREST}.", colour_words(want), colour_words(&s.colour)));
    }
    if out.is_empty() { None } else { Some(out.join(" ")) }
}

fn settings_box(host: bool, lines: &[(String, String)]) -> Vec<String> {
    let mut v = vec![if host { "Your settings (every player gets them):".to_string() } else { "Set by the host:".to_string() }];
    v.extend(lines.iter().map(|(a, b)| format!("{a}: {b}")));
    v
}

fn names(r: &Room) -> Vec<String> {
    r.who.iter().flatten().filter(|m| !m.computer).map(|m| m.name.clone()).collect()
}

fn fill(r: &mut Room, seats: &[room::Seat], open: usize, me: Option<u32>, my_ready: bool) {
    let before = names(r);
    let n = (seats.len() + open).max(seats.iter().map(|s| s.slot as usize).max().unwrap_or(0));
    r.seats = (0..n).map(seat_name).collect();
    let mut rows: Vec<Option<usize>> = vec![None; n];
    for (k, s) in seats.iter().enumerate() {
        let i = s.slot as usize;
        if i >= 1 && i <= n && rows[i - 1].is_none() { rows[i - 1] = Some(k); }
    }
    let unplaced: Vec<usize> = (0..seats.len()).filter(|k| !rows.contains(&Some(*k))).collect();
    for k in unplaced {
        if let Some(e) = rows.iter_mut().find(|e| e.is_none()) { *e = Some(k); }
    }
    r.who = rows
        .iter()
        .map(|e| {
            e.map(|k| {
                let s = &seats[k];
                let ready = match me { Some(id) if s.id == id => my_ready, _ => matches!(s.state, SeatState::Ready | SeatState::HostHere) };
                Member { name: s.name.clone(), colour: iq_sgwplay::seats::colour_rgb(&s.colour), ready, computer: false, extra: if s.car.is_empty() { NO_CAR.into() } else { s.car.clone() }, controller: Controller::from_wire(&s.ctl) }
            })
        })
        .collect();
    let row_of = |k: Option<usize>| k.and_then(|k| rows.iter().position(|e| *e == Some(k)));
    r.host_seat = row_of(seats.iter().position(|s| s.state == SeatState::Host));
    r.me = match me { None => row_of((!seats.is_empty()).then_some(0)), Some(id) => row_of(seats.iter().position(|s| s.id == id)) };
    if r.is_host {
        let after = names(r);
        for i in 0..r.who.len() {
            if let Some(m) = r.who[i].clone().filter(|m| !before.contains(&m.name)) {
                r.joined(i, &m.name, m.colour);
                r.set_member(i, Some(m));
            }
        }
        for b in before.iter().filter(|b| !after.contains(b)) {
            r.left(None, &format!("{b} left"));
        }
    }
}

fn guest_status(r: &Room) -> Option<String> {
    if r.started() {
        Some("The host has started: starting the game...".into())
    } else if !r.connected {
        (r.note.is_empty() || r.note.starts_with(NOT_ANSWERED)).then(|| r.connecting.clone())
    } else if r.me_ready() {
        Some("You are ready: waiting for the host to start.".into())
    } else {
        Some("Press Ready when you are set; the host starts the game.".into())
    }
}

impl State {
    fn room_id(&self) -> u32 {
        if self.room_id.get() == 0 {
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos());
            self.room_id.set(((t ^ std::process::id().rotate_left(16)) | 1) & 0x7fff_ffff);
        }
        self.room_id.get()
    }

    fn here_n(&self) -> usize {
        self.drive.plan.as_ref().map_or(1, |p| p.local.len().max(1))
    }

    pub fn room_joined(&self) -> usize {
        self.room.as_ref().map_or(0, |r| r.people().saturating_sub(self.here_n()))
    }

    pub fn room_tick(&mut self) -> bool {
        let Some(before) = self.room_view() else { return false };
        let aids_before = self.drive.aids_off;
        let w = self.world.clone();
        let host = self.room.as_ref().is_some_and(|r| r.is_host);
        let lobby_changed = if host { self.host_room_tick(&w) } else { self.guest_room_tick(&w); false };
        let lines = settings_lines(&self.drive, &w);
        let cal = self.controller_problem();
        let (task, ctl) = (task_of(&self.drive, &w), self.my_controller());
        let players: Vec<String> = self.drive.plan.as_ref().map(|p| p.players().into_iter().map(|p| p.1.trim().to_string()).collect()).unwrap_or_default();
        if let Some(r) = self.room.as_mut() {
            if host {
                r.tasks = TASKS.iter().map(|t| t.to_string()).collect();
                r.words.task_hint = TASK_HINT.into();
                r.choose_task(task);
            } else if r.connected {
                r.host_task(task);
            }
            r.set_my_controller(ctl);
            if r.display.is_none() {
                let who = if players.is_empty() { vec![r.my_name().to_string()] } else { players };
                let mut p = DisplayPanel::new(GAME, &who, views(), iq_sgwplay::screens::labels());
                p.no_text = true;
                r.display = Some(p);
            }
            r.settings = settings_box(host, &lines);
            match &cal {
                Some(why) if r.note.is_empty() && !r.started() => r.note = format!("{CAL_HEAD} {why}. Press Calibrate controller (Back to the waiting room returns here)."),
                None if r.note.starts_with(CAL_HEAD) => r.note.clear(),
                _ => {}
            }
        }
        lobby_changed || self.room_view() != Some(before) || self.drive.aids_off != aids_before
    }

    fn host_room_tick(&mut self, w: &World) -> bool {
        if self.running || !self.room.as_ref().is_some_and(|r| r.announcing()) { self.room_beacon = None; }
        if self.running { return false; }
        if self.room_go_at.is_some_and(|t| Instant::now() >= t) {
            self.room_go_at = None;
            self.room_launch = true;
            return false;
        }
        let changed = self.poll_host_lobby();
        let mut here = drivers_here(&self.drive, w);
        if let Some(d) = here.first_mut() { d.ctl = self.my_controller().wire(); }
        for (d, c) in here.iter_mut().skip(1).zip(self.other_seat_controllers()) { d.ctl = c.wire(); }
        let slots = self.here_n() + self.drive.remote_places();
        let Some(l) = self.host_lobby.as_mut() else {
            if let Some(r) = self.room.as_mut() { r.note = format!("Cannot listen on port {}: is another race hosted on this computer?", self.drive.net_port); }
            return changed;
        };
        l.room_host = here;
        l.palette = palette();
        l.room_aids_off = self.drive.aids_off;
        l.room_host_aids = Some(start_aids(&self.drive));
        l.room_slots = slots;
        l.room_task = task_of(&self.drive, w).name;
        l.room_cars = self.drive.cars(w).into_iter().map(|c| c.0).collect();
        l.watchers_ok = self.drive.watchers_ok;
        let watchers = l.room_watchers();
        let refused = std::mem::take(&mut l.refused);
        let seats = l.room_seats();
        let of: BTreeMap<u32, Option<String>> = l.room_aids().into_iter().collect();
        self.room_aids = of;
        self.room_aid_names = seats.iter().map(|s| (s.name.clone(), self.room_aids.get(&s.id).cloned().flatten())).collect();
        let want = self.drive.remote_places();
        let here_n = self.here_n();
        let r = self.room.as_mut().unwrap();
        for why in &refused {
            r.left(None, why);
        }
        let joiners: Vec<&room::Seat> = seats.iter().filter(|s| s.id != 0).collect();
        let (joined, ready) = (joiners.len(), joiners.iter().filter(|s| s.state == SeatState::Ready).count());
        let free = want.saturating_sub(joined);
        if r.watcher_names() != watchers { r.set_watchers(&watchers); }
        if !r.started() {
            fill(r, &seats, free, None, false);
            r.status_line = Some(if joined == 0 {
                "Waiting for players to join...".into()
            } else {
                format!("{ready} of {joined} joined player{} ready. Start Game is on when everybody who joined has pressed Ready.", if joined == 1 { "" } else { "s" })
            });
        }
        if r.addresses.is_empty() { r.addresses = iq_sgwplay::browser::room_addresses(); }
        r.port = self.drive.net_port.clamp(1, 65535) as u16;
        let taken: Vec<String> = seats.iter().map(|s| s.colour.clone()).filter(|c| !c.is_empty()).collect();
        if let Ok(mut m) = self.room_beacon_info.lock() {
            *m = serde_json::json!({"title": GAME, "seats": joined + free + here_n, "free": free, "joined": joined, "colours": taken, "version": env!("CARGO_PKG_VERSION"), "locked": !iq_sgwplay::joinauth::clean(&self.drive.net_pw).is_empty()}).as_object().cloned().unwrap_or_default();
        }
        if r.announcing() && self.room_beacon.is_none() {
            let name = self.drive.plan.as_ref().and_then(|p| p.name.clone()).unwrap_or_else(|| "Sim Racing".into());
            let info = self.room_beacon_info.clone();
            let f: Box<dyn Fn() -> serde_json::Map<String, serde_json::Value> + Send> = Box::new(move || info.lock().map(|m| m.clone()).unwrap_or_default());
            self.room_beacon = iq_sgwplay::beacon::Beacon::start(BEACON_GAME, &name, self.drive.net_port, Some(f), iq_sgwplay::beacon::broadcast_addresses(&[]), beacon_port(), Duration::from_secs(1)).ok();
        }
        let r = self.room.as_mut().unwrap();
        if (r.note.starts_with("Waiting for") && r.guests_not_ready().is_empty()) || (r.note == NOBODY && joined > 0) { r.note.clear(); }
        changed
    }

    fn guest_room_tick(&mut self, w: &World) {
        if self.running { return; }
        if self.room.as_ref().is_some_and(|r| r.asking_password()) { return; }
        let mut here = drivers_here(&self.drive, w);
        if let Some(d) = here.first_mut() { d.ctl = self.my_controller().wire(); }
        for (d, c) in here.iter_mut().skip(1).zip(self.other_seat_controllers()) { d.ctl = c.wire(); }
        if self.room_probe.is_none() {
            let mut cfg = racer_net::Config::from_env();
            cfg.password = self.drive.net_pw.trim().to_string();
            let hello = room::Hello { id: self.room_id(), ..Default::default() };
            match room::RoomProbe::open(self.drive.net_host.trim(), self.drive.net_port.clamp(1, 65535) as u16, &cfg, hello) {
                Ok(p) => self.room_probe = Some(p),
                Err(e) => { if let Some(r) = self.room.as_mut() { r.note = iq_lobby::unreachable(&format!("{}:{}", self.drive.net_host.trim(), self.drive.net_port), &e.to_string()); } return; }
            }
        }
        let watching = self.drive.net_watch;
        let ready_now = watching || self.room.as_ref().is_some_and(|r| r.me_ready());
        let ready = ready_now || self.room_ready_again;
        let p = self.room_probe.as_mut().unwrap();
        p.hello.watch = watching;
        p.hello.drivers = if watching { here.into_iter().take(1).map(|d| Driver { name: d.name, ..Default::default() }).collect() } else { here };
        p.hello.ready = ready;
        p.hello.task = self.room.as_ref().map(|r| r.task.name.clone()).unwrap_or_default();
        p.hello.aids = Some(start_aids(&self.drive));
        let me = p.hello.id;
        let got = p.tick();
        let silent = p.silent_s();
        let mut go = false;
        let r = self.room.as_mut().unwrap();
        match got {
            Some(Err(why)) => match racer_net::codec::password_words(&why) {
                Some(words) => { r.ask_password(&words); self.room_probe = None; }
                None if racer_net::is_lobby_full(&why) || why == racer_net::RACE_FULL => { r.connected = false; r.note = why; }
                None => { r.connected = false; r.note = format!("The host refused this computer: {why}"); }
            },
            Some(Ok(text)) => match room::parse_room(&text) {
                None => {
                    self.drive.apply_host_race(w, &text);
                    r.connected = true;
                    let racing = racer_net::host_racing(&text).unwrap_or(false);
                    self.room_host_racing = racing;
                    if watching {
                        r.connected = true;
                        r.note.clear();
                        r.status_line = Some("The host's race is under way: starting to watch...".into());
                        r.started_by_host();
                        self.room_launch = true;
                        return;
                    }
                    let mine: Vec<room::Seat> = p.hello.drivers.iter().enumerate()
                        .map(|(k, d)| room::Seat { id: me, name: d.name.clone(), colour: d.colour.clone(), car: d.car.clone(), state: SeatState::Waiting, slot: k as u8 + 1, ctl: d.ctl.clone() })
                        .collect();
                    fill(r, &mine, 0, Some(me), ready_now && !racing);
                    for s in r.seats.iter_mut() { *s = SESSION_ROW.into(); }
                    go = ready_now && !racing;
                    let say = if racing { RACING } else { SESSION_ON };
                    if !go && (r.note.is_empty() || r.note == RACING || r.note == SESSION_ON) { r.note = say.into(); }
                }
                Some((state, seats)) => {
                    self.room_host_racing = false;
                    if r.note == RACING || r.note == SESSION_ON { r.note.clear(); }
                    self.drive.apply_host_race(w, &text);
                    r.connected = true;
                    let (rule, of) = room::parse_room_aids(&text);
                    self.drive.aids_off = rule.unwrap_or(false);
                    self.room_aid_names = seats.iter().map(|s| (s.name.clone(), if rule.is_none() { None } else { of.get(&s.id).cloned().flatten() })).collect();
                    self.room_aids = of;
                    let open = room::parse_room_slots(&text).saturating_sub(seats.len());
                    fill(r, &seats, open, Some(me), ready && state != "closed" && !watching);
                    r.set_watchers(&room::parse_room_watchers(&text));
                    if watching { r.me = None; r.watching = true; }
                    let mine = seats.iter().find(|s| s.id == me);
                    self.drive.net_slot = mine.map_or(0, |s| s.slot);
                    let want_car = p.hello.drivers.first().map(|d| d.car.clone()).unwrap_or_default();
                    let want_slot = p.hello.drivers.first().map_or(0, |d| d.slot);
                    if let Some(key) = mine.filter(|s| !s.car.is_empty() && s.car != want_car).and_then(|s| self.drive.cars(w).into_iter().find(|c| c.0 == s.car)).map(|c| c.1) {
                        self.drive.take_room_car(w, &key);
                    }
                    let taken = match mine.filter(|_| !watching) {
                        Some(s) if s.car.is_empty() && !want_car.is_empty() => Some(format!("The {want_car} {TAKEN} car (Your car).")),
                        Some(s) if want_slot >= 1 && s.slot != want_slot => Some(format!("Grid {want_slot} {TAKEN} slot: you start from grid {} now.", s.slot)),
                        _ => None,
                    };
                    self.room_colour_note = if watching { None } else { colour_taken_note(&p.hello.drivers, &seats, me) };
                    match taken {
                        Some(t) => r.note = t,
                        None if r.note.contains(TAKEN) => r.note.clear(),
                        None => {}
                    }
                    self.room_ready_again = false;
                    if r.note == CLOSED || r.note.starts_with(NOT_ANSWERED) || racer_net::is_lobby_full(&r.note) || r.note == racer_net::RACE_FULL { r.note.clear(); }
                    match state.as_str() {
                        "closed" => { r.note = CLOSED.into(); r.connected = false; }
                        "go" => { go = ready; if !ready { r.note = "The host has started without you (you had not pressed Ready).".into(); } }
                        _ => {}
                    }
                    if go {
                        let mine: Vec<String> = seats.iter().filter(|s| s.id == me).map(|s| s.colour.clone()).collect();
                        for (k, c) in mine.iter().enumerate() {
                            if let Some(i) = iq_sgwplay::seats::PLAYER_COLOURS.iter().position(|p| p.0 == c) { self.drive.set_player_colour(k, i); }
                        }
                    }
                }
            },
            None => {
                if r.connected && silent > LOST_S { r.connected = false; r.note = format!("{NOT_ANSWERED} for {} s.", silent as i64); }
            }
        }
        if go {
            r.started_by_host();
            r.note.clear();
            self.room_launch = true;
        }
        r.status_line = guest_status(r);
        if let Some(c) = self.room_colour_note.clone().filter(|_| !r.started() && r.connected) {
            r.status_line = Some(match r.status_line.take() { Some(st) => format!("{c} {st}"), None => c });
        }
    }

    pub fn room_password_retry(&mut self, password: &str) {
        let Some(r) = self.room.as_mut().filter(|r| !r.is_host) else { return };
        if r.password_retry().is_none() { return; }
        r.status_line = Some(r.connecting.clone());
        self.drive.net_pw = password.trim().to_string();
        self.room_probe = None;
    }

    pub fn room_seat(&mut self, row: usize) {
        let Some(r) = self.room.as_ref().filter(|r| !r.is_host && !r.started()) else { return };
        if r.who.get(row).is_some_and(|w| w.is_none()) {
            self.drive.net_slot_want = (row + 1).min(u8::MAX as usize) as u8;
        }
    }

    pub fn room_aids_rule(&mut self, off: bool) {
        if !self.room.as_ref().is_some_and(|r| r.is_host && !r.started()) { return; }
        self.drive.aids_off = off;
        if let Some(l) = self.host_lobby.as_mut() { l.room_aids_off = off; l.room_host_aids = Some(start_aids(&self.drive)); l.tell_room(); }
    }

    pub fn room_watch_rule(&mut self, off: bool) {
        if !self.room.as_ref().is_some_and(|r| r.is_host && !r.started()) { return; }
        self.drive.watchers_ok = !off;
        if let Some(l) = self.host_lobby.as_mut() { l.watchers_ok = !off; }
    }

    pub fn room_cars_taken(&self) -> Vec<String> {
        let Some(r) = self.room.as_ref() else { return vec![] };
        r.who.iter().enumerate().filter(|(i, _)| Some(*i) != r.me).filter_map(|(_, w)| w.as_ref()).map(|m| m.extra.clone()).filter(|c| !c.is_empty() && c != NO_CAR).collect()
    }

    pub fn controller_problem(&self) -> Option<String> {
        let c = self.calib.as_ref().filter(|c| c.step == 0)?;
        let name = if c.joy.present { c.joy.name.as_str() } else { "" };
        if c.paths.assigned_on(name) { return None; }
        let (m, src) = c.paths.resolve_rest(name, &c.default_match, c.joy.class, &c.joy.axes);
        crate::calib::needs_calibration(&c.joy, &m, &src)
    }

    fn other_seat_controllers(&mut self) -> Vec<Controller> {
        let devs: Vec<String> = self.drive.plan.as_ref().map(|p| p.local.iter().map(|l| l.device.clone()).collect()).unwrap_or_default();
        if devs.len() < 2 { return vec![]; }
        if let Some((t, v)) = &self.room_seat_ctl { if t.elapsed() < Duration::from_secs(3) && v.len() == devs.len() - 1 { return v.clone(); } }
        let Some(c) = self.calib.as_ref() else { return vec![] };
        let lives = iq_pad::bind::open_all(std::path::Path::new("/dev/input"), crate::controls::TEST_ENVS);
        let out: Vec<Controller> = devs.iter().enumerate().skip(1).map(|(k, id)| {
            if id == iq_sgwplay::seats::KEYBOARD { return Controller::Keyboard; }
            let Some(l) = lives.iter().find(|l| &l.id == id) else { return Controller::default() };
            let axes: Vec<f64> = l.axes.iter().map(|a| a.code).filter(|c| !(0x10..=0x17).contains(c)).map(|c| l.rest.get(&c).copied().unwrap_or(0.0)).collect();
            let joy = crate::calib::Joy { present: true, name: l.name.clone(), class: l.class, axes, buttons: vec![0; l.buttons.len()] };
            let paths = c.paths.for_seat(k + 1, &l.name);
            let (m, src) = paths.resolve_rest(&l.name, &c.default_match, l.class, &joy.axes);
            Controller::device(kind_word(l.class), crate::calib::needs_calibration(&joy, &m, &src).is_none())
        }).collect();
        self.room_seat_ctl = Some((Instant::now(), out.clone()));
        out
    }

    pub fn room_no_clutch(&mut self) {
        if let Some(c) = self.calib.as_mut() { c.no_clutch(); }
        if let Some(r) = self.room.as_mut() { if r.note.starts_with(CAL_HEAD) { r.note.clear(); } }
        self.room_cal_warned = None;
    }

    pub fn room_shows_no_clutch(&self) -> bool {
        self.controller_problem().is_some_and(|w| crate::calib::clutch_problem(&w))
    }

    pub fn my_controller(&self) -> Controller {
        let Some(c) = self.calib.as_ref() else { return Controller::Keyboard };
        if !c.joy.present { return Controller::Keyboard; }
        let kind = kind_word(c.joy.class);
        Controller::device(kind, c.step == 0 && self.controller_problem().is_none())
    }

    pub fn room_task_step(&mut self, d: i32) {
        let w = self.world.clone();
        let Some(r) = self.room.as_mut().filter(|r| r.is_host && !r.started()) else { return };
        r.tasks = TASKS.iter().map(|t| t.to_string()).collect();
        r.task = task_of(&self.drive, &w);
        let Some(i) = r.step_task(d) else { return };
        let mut before = self.room_track_before;
        set_task(&mut self.drive, &w, TASKS[i], &mut before);
        self.room_track_before = before;
        if let Some(r) = self.room.as_mut() { r.task = task_of(&self.drive, &w); }
        self.room_tick();
    }

    pub fn room_display(&mut self, what: &str, row: i32, d: i32) {
        let Some(p) = self.room.as_mut().and_then(|r| r.display.as_mut()) else { return };
        match what {
            "open" => p.open(),
            "step" => p.step(row.max(0) as usize, d),
            "move" => p.move_row(d),
            _ => p.close(),
        }
    }

    pub fn room_display_now(&self) -> Option<iq_lobby::Display> {
        let p = self.room.as_ref()?.display.as_ref()?;
        Some(if p.at_player == 0 { p.display.clone() } else { iq_lobby::Display::load(GAME, &p.players[0]) })
    }

    pub fn room_start(&mut self) {
        let joined = self.room_joined();
        let here = self.here_n();
        let cal = self.controller_problem();
        if let (Some(why), Some(r)) = (cal, self.room.as_mut()) {
            let readying = if r.is_host { !r.started() } else { !r.started() && !r.me_ready() };
            if readying && self.room_cal_warned.as_deref() != Some(why.as_str()) {
                let again = if r.is_host { "Start Game" } else { "Ready" };
                r.note = format!("{CAL_HEAD} {why}. Press Calibrate controller, or press {again} again to race as it is: the car may not answer your pedals as you expect.");
                self.room_cal_warned = Some(why);
                return;
            }
        }
        let Some(r) = self.room.as_mut() else { return };
        if !r.is_host {
            if !r.started() { r.toggle_ready(); }
            r.status_line = guest_status(r);
            return;
        }
        if joined == 0 && here < 2 && !r.started() { r.note = NOBODY.into(); return; }
        let Ok(open) = r.start() else { return };
        self.room_open_left = !open.is_empty();
        r.status_line = Some("Starting the game for everybody...".into());
        self.room_go_at = Some(Instant::now() + Duration::from_secs_f64(room::GO_HOLD_S));
        if let Some(l) = self.host_lobby.as_mut() { l.room_state = "go".into(); l.tell_room(); }
    }

    pub fn room_leave(&mut self) {
        if let Some(r) = self.room.as_mut() { r.leave(); }
        if let Some(l) = self.host_lobby.as_mut() { l.close_room(); }
        if let Some(p) = self.room_probe.as_mut() { p.leave(); }
        self.host_lobby = None;
        self.room_probe = None;
        self.room = None;
        self.room_beacon = None;
    }

    pub fn room_after_game(&mut self) {
        self.room_ready_again = self.room.as_ref().is_some_and(|r| !r.is_host && r.started());
        if self.drive.net_mode == 2 && self.drive.net_slot_want == 0 { self.drive.net_slot_want = self.drive.net_slot; }
        if let Some(old) = self.room.take() {
            let mut r = room_for(&self.drive).unwrap_or(old.clone());
            r.addresses = old.addresses;
            r.task = old.task;
            r.display = old.display.map(|mut p| { p.open = false; p });
            self.room = Some(r);
        }
        self.room_probe = None;
        if let Some(l) = self.host_lobby.as_mut() { l.room_state = "wait".into(); }
    }

    pub fn room_view(&self) -> Option<RoomView> {
        let r = self.room.as_ref()?;
        let mut v = r.view();
        if let Some(row) = r.host_seat.and_then(|h| v.rows.get_mut(h)).filter(|row| row.badge.is_empty()) {
            row.badge = "Host".into();
        }
        if !r.is_host && self.room_host_racing && !r.me_ready() { v.can_start = false; }
        if r.is_host {
            v.head = format!("Hosting on port {}. Players on this local network see this race in their lobby under Join a Game; over Tailscale, or if the list stays empty, give them an address:", r.port);
            v.can_start &= self.room_joined() > 0 || self.here_n() > 1;
        }
        Some(v)
    }

    pub(crate) fn sync_room(&self, win: &Launcher) {
        let Some(v) = self.room_view() else { return };
        win.set_room_setup_text(if v.host { "Race settings" } else { "Your car" }.into());
        win.set_room_aids_rule(if self.drive.aids_off { 2 } else { 1 });
        win.set_room_show_no_clutch(self.room_shows_no_clutch());
        win.set_room_watch_rule(if !v.host { 0 } else if self.drive.watchers_ok { 1 } else { 2 });
        iq_lobby::push_room!(win, RoomRow, Some(v.clone()));
        iq_lobby::push_room_plus!(win, DisplayLine, &v);
        iq_lobby::push_room_add!(win, &v);
    }

    fn add_devices(&mut self) -> Vec<(String, String)> {
        let taken: Vec<String> = iq_sgwplay::seats::Plan::from_json(&self.drive.plan.as_ref().map(|p| p.raw.clone()).unwrap_or_default())
            .map(|p| p.here().into_iter().chain(p.extra.iter()).map(|s| s.device.clone()).collect())
            .unwrap_or_default();
        let devs = self.pad.source.devices();
        let mut out = vec![];
        for (k, (p, kind)) in devs.iter().enumerate() {
            if !iq_pad::kind::offered(*kind, true) {
                continue;
            }
            let id = iq_pad::seat::stable_id(&mut *self.pad.source, &p.path);
            if !taken.contains(&id) && !taken.contains(&p.path) {
                let pads: Vec<iq_pad::dev::PadInfo> = devs.iter().map(|d| d.0.clone()).collect();
                out.push((id, iq_pad::dev::label(k, &pads)));
            }
        }
        out
    }

    pub fn room_add_toggle(&mut self) {
        let devs = self.add_devices();
        if let Some(r) = self.room.as_mut() {
            if let Some(a) = r.add_here.as_mut() {
                a.set_devices(devs);
            }
            r.add_toggle();
        }
    }

    pub fn room_add_step(&mut self, which: i32, d: i32) {
        if let Some(r) = self.room.as_mut() { r.add_step(which, d); }
    }

    pub fn room_add_name(&mut self, text: &str) {
        if let Some(r) = self.room.as_mut() { r.add_name(text); }
    }

    pub fn room_add_confirm(&mut self) {
        let Some(req) = self.room.as_mut().and_then(|r| r.add_confirm()) else { return };
        let raw = self.drive.plan.as_ref().map(|p| p.raw.clone()).unwrap_or_default();
        let Ok(mut plan) = iq_sgwplay::seats::Plan::from_json(&raw) else { return };
        let rules = iq_sgwplay::seats::require_names(iq_sgwplay::seats::Rules::new("racer", "Sim Racing", &crate::model::SEAT_NAMES, 0));
        let taken = iq_sgwplay::seats::colours_taken(&plan, &rules, &[]);
        let colour = iq_sgwplay::seats::free_colour(&taken).unwrap_or("").to_string();
        if plan.add_local(&req.device, req.screen, &req.name, &colour).is_none() {
            if let Some(a) = self.room.as_mut().and_then(|r| r.add_here.as_mut()) { a.failed("No place is open for another driver."); }
            return;
        }
        self.drive.apply_plan(&plan.to_json());
    }
}

pub fn wire(state: &std::rc::Rc<std::cell::RefCell<State>>, win: &Launcher) -> slint::Timer {
    let has = state.borrow().room.is_some();
    if has { win.set_page("room".into()); }
    win.global::<crate::ui::DriveState>().set_in_room(has);
    let resync = |st: &std::rc::Rc<std::cell::RefCell<State>>, wk: &slint::Weak<Launcher>| { if let Some(w) = wk.upgrade() { st.borrow().sync(&w); st.borrow().sync_room(&w); } };
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_start(move || { st.borrow_mut().room_start(); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_seat(move |i| { st.borrow_mut().room_seat(i.max(0) as usize); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_password_retry(move |pw| { st.borrow_mut().room_password_retry(pw.as_str()); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_aids_toggled(move |off| { st.borrow_mut().room_aids_rule(off); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_watch_toggled(move |off| { st.borrow_mut().room_watch_rule(off); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_add_toggle(move || { st.borrow_mut().room_add_toggle(); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_add_step(move |which, d| { st.borrow_mut().room_add_step(which, d); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_add_name_edited(move |t| { st.borrow_mut().room_add_name(t.as_str()); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_add_confirm(move || { st.borrow_mut().room_add_confirm(); resync(&st, &wk); });
    let wk = win.as_weak();
    win.on_room_calibrate(move || { if let Some(w) = wk.upgrade() { w.set_page("calibrate".into()); } });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_no_clutch(move || { st.borrow_mut().room_no_clutch(); st.borrow_mut().room_tick(); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_task_step(move |d| { st.borrow_mut().room_task_step(d); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_display(move || { st.borrow_mut().room_display("open", 0, 0); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_display_step(move |i, d| { st.borrow_mut().room_display("step", i, d); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_display_move(move |d| { st.borrow_mut().room_display("move", 0, d); resync(&st, &wk); });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_display_done(move || { st.borrow_mut().room_display("done", 0, 0); resync(&st, &wk); });
    let wk = win.as_weak();
    win.on_room_setup(move || { if let Some(w) = wk.upgrade() { w.set_page("drive".into()); } });
    let (st, wk) = (state.clone(), win.as_weak());
    win.on_room_leave(move || {
        st.borrow_mut().room_leave();
        if let Some(w) = wk.upgrade() { let _ = w.hide(); }
    });
    let wk = win.as_weak();
    win.global::<crate::ui::DriveState>().on_to_room(move || { if let Some(w) = wk.upgrade() { w.set_page("room".into()); } });
    state.borrow().sync_room(win);
    let t = slint::Timer::default();
    let (st, wk) = (state.clone(), win.as_weak());
    let was_running = std::cell::Cell::new(false);
    t.start(slint::TimerMode::Repeated, Duration::from_millis(200), move || {
        let running = st.borrow().running;
        let ended = was_running.replace(running) && !running;
        if ended {
            let mut s = st.borrow_mut();
            s.room_after_game();
            let why = s.status.clone();
            if why.starts_with("The 3D view could not start") { if let Some(r) = s.room.as_mut() { r.note = why; } }
        }
        let mut changed = st.borrow_mut().room_tick();
        if std::mem::take(&mut st.borrow_mut().room_launch) {
            let disp = st.borrow().room_display_now();
            st.borrow_mut().drive.display = disp;
            st.borrow_mut().room_go = true;
            crate::ui::press_start(&st);
            let mut s = st.borrow_mut();
            s.room_go = false;
            if !s.running { let why = s.status.clone(); s.room_after_game(); if let Some(r) = s.room.as_mut() { r.note = why; } }
            changed = true;
        }
        if let Some(w) = wk.upgrade() {
            if ended && st.borrow().room.is_some() { w.set_page("room".into()); }
            if changed || ended { st.borrow().sync(&w); st.borrow().sync_room(&w); }
        }
    });
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seat(id: u32, name: &str, state: SeatState) -> room::Seat {
        room::Seat { id, name: name.into(), colour: "sky".into(), car: "Lotus 49".into(), state, slot: 0, ctl: String::new() }
    }

    fn host_room() -> Room {
        let mut r = Room::host(GAME, StartRule::HostDecides, "Ann", &[SEAT_NAMES[0]], 0, None, 47700, vec![]);
        r.guests_ready = true;
        r.confirm_open = true;
        r
    }

    #[test]
    fn tyres_are_period_accurate_or_modern_and_old_saves_still_load() {
        use crate::qsettings::Store;
        let mut w = World::default();
        w.has55 = true;
        w.cars55 = (0..9).map(|k| (format!("Car {k}"), format!("55s{k}"))).collect();
        for (saved, period) in [("crossply", true), ("radial", false), ("period", true), ("modern", false)] {
            let mut st = Store::default();
            st.set("car/tyre", saved);
            let mut d = Drive::load(st, &w);
            d.carset = "55".into();
            assert_eq!(d.crossply_on(&w), period, "saved {saved}");
            let cars = settings_lines(&d, &w).into_iter().find(|l| l.0 == "Cars").unwrap().1;
            assert_eq!(cars, if period { "1955, period-accurate tyres" } else { "1955, modern tyres" });
            assert!(!cars.contains("ply") && !cars.contains("radial"));
        }
        let mut d = Drive::load(Store::default(), &w);
        d.carset = "55".into();
        assert!(!d.crossply_on(&w));
        assert_eq!(settings_lines(&d, &w).into_iter().find(|l| l.0 == "Cars").unwrap().1, "1955, modern tyres");
        d.set_tyre(&w, "period");
        assert_eq!(d.tyre, "crossply");
        let slint = include_str!("../ui/main.slint");
        assert!(slint.contains(r#"model: ["Modern", "Period accurate"]"#) && !slint.contains("Cross-ply"));
    }

    #[test]
    fn a_second_start_with_open_places_is_asked_again_after_a_join_or_a_leave() {
        let mut r = host_room();
        let ann = seat(0, "Ann", SeatState::Host);
        fill(&mut r, &[ann.clone(), seat(7, "Bob", SeatState::Waiting)], 2, None, false);
        assert_eq!(r.start(), Err("Waiting for Bob to press Ready.".into()));
        fill(&mut r, &[ann.clone(), seat(7, "Bob", SeatState::Ready)], 2, None, false);
        assert!(r.start().unwrap_err().starts_with("Grid 3, Grid 4 still open: press Start Game again"));
        fill(&mut r, &[ann.clone(), seat(7, "Bob", SeatState::Ready), seat(9, "Cy", SeatState::Ready)], 1, None, false);
        assert!(r.start().unwrap_err().starts_with("Grid 4 still open"));
        fill(&mut r, &[ann.clone(), seat(7, "Bob", SeatState::Ready)], 2, None, false);
        assert_eq!(r.note, "Cy left.");
        assert!(r.start().is_err());
        assert_eq!(r.start(), Ok(vec![2, 3]));
        let v = r.view();
        assert_eq!((v.rows[1].who.as_str(), v.rows[1].extra.as_str(), v.rows[1].badge.as_str()), ("Bob", "Lotus 49", "Ready"));
    }

    #[test]
    fn a_joiners_ready_is_its_own_until_it_takes_it_back() {
        let mut r = Room::guest(GAME, StartRule::HostDecides, "Bob", &[], "Looking for the host at 10.0.0.1:47700...");
        r.guests_ready = true;
        r.connected = true;
        let seats = [seat(0, "Ann", SeatState::Host), seat(7, "Bob", SeatState::Waiting)];
        fill(&mut r, &seats, 0, Some(7), false);
        assert_eq!(r.toggle_ready(), Some(true));
        let ready = r.me_ready();
        fill(&mut r, &seats, 0, Some(7), ready);
        assert!(r.me_ready());
        assert_eq!(guest_status(&r).as_deref(), Some("You are ready: waiting for the host to start."));
        let v = r.view();
        assert_eq!((v.rows[0].who.as_str(), v.rows[1].who.as_str(), v.start_text.as_str()), ("Ann (host)", "Bob (you)", "Not ready"));
    }
}
