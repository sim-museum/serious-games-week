// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::browser::{FoundGame, addresses};
use crate::discovery::parse_address;
use crate::pads::{PadInfo, label};
use crate::seats::{self, KEYBOARD, Plan, Rules, Seat};

#[path = "lobby_setup.rs"]
mod setup;
pub use setup::{per_pc_cap, RowKind, SetupRowView, SetupView, Step, ADD_HERE, ADD_HERE_HINT, HOST_WATCH, NO_DEVICE_ROW, UNDO_ADD};

pub const MODES: [(&str, &str); 2] = [("join", "Join"), ("host", "Host")];

pub const KEYS: [&str; 3] = ["join", "host", "local"];

pub fn mode_index(key: &str) -> usize {
    KEYS.iter().position(|m| *m == key).unwrap_or(0)
}

pub const LAYOUTS: [&str; 2] = ["Each player on their own monitor", "Share one screen"];

pub const SEAT_COLOURS: [(u8, u8, u8); 4] = [(0x2e, 0x9d, 0x48), (0x2f, 0x6f, 0xd6), (0xd9, 0xa4, 0x00), (0xd2, 0x3c, 0x3c)];

pub fn seat_colours(game: &str) -> Vec<(u8, u8, u8)> {
    match game {
        "go" => vec![(0x33, 0x33, 0x33), (0xf2, 0xf2, 0xf2)],
        "kramnikchess" => vec![(0xf2, 0xf2, 0xf2), (0x33, 0x33, 0x33)],
        _ => SEAT_COLOURS.to_vec(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub kind: String,
    pub dev: String,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
struct ExtraRow {
    dev: String,
    name: String,
    screen: i64,
    colour: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outcome {
    None,
    Accept,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Focus {
    Mode,
    Layout,
    Table,
    Who(usize),
    Found(usize),
    Extra(usize),
    Buttons,
    Row(usize),
    Remove(usize),
    AddHere,
    AddNet,
    Watch(usize),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RowView {
    pub seat: String,
    pub who: String,
    pub name: String,
    pub screen: String,
    pub colour: (u8, u8, u8),
    pub focus: bool,
    pub pad: bool,
    pub sound: String,
    pub pcolours: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LobbyView {
    pub title: String,
    pub head: String,
    pub mode: usize,
    pub modes: Vec<String>,
    pub rows: Vec<RowView>,
    pub extras: Vec<RowView>,
    pub join: bool,
    pub host: bool,
    pub port: String,
    pub password: String,
    pub addresses: String,
    pub found: Vec<String>,
    pub found_sel: i32,
    pub found_focus: i32,
    pub seek_note: String,
    pub address: String,
    pub join_name: String,
    pub join_password: String,
    pub trouble: String,
    pub hint: String,
    pub pad_seen: String,
    pub ok_text: String,
    pub ok_enabled: bool,
    pub mode_focus: bool,
    pub buttons_focus: bool,
    pub ok_focus: bool,
    pub layout_text: String,
    pub layout_focus: bool,
    pub table_text: String,
    pub table_focus: bool,
    pub join_pcolours: String,
    pub name_states: Vec<i32>,
    pub extra_name_states: Vec<i32>,
    pub name_typing: Vec<String>,
    pub extra_name_typing: Vec<String>,
    pub board: BoardView,
    pub join_name_need: bool,
    pub ok_why: String,
    pub solo: bool,
    pub saved_from: i32,
    pub tell: String,
    pub mode_words: String,
    pub setup: SetupView,
    pub join_error: String,
}

pub const OPEN_FIRST: &str = "Press Open lobby so others can join. This PC's addresses (on the local network and over Tailscale) show in the waiting room once the lobby is open.";

pub const NAME_BOX: i32 = 8;
pub const NAME_BLANK: i32 = 1;
pub const NAME_FIRST: i32 = 2;
pub const COLOUR_NONE: i32 = 4;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoardView {
    pub open: bool,
    pub title: String,
    pub text: String,
    pub sel: i32,
    pub labels: Vec<String>,
    pub hint: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum NameAt {
    Row(Focus),
    Join,
}

#[derive(Clone, Debug)]
struct Typing {
    at: NameAt,
    path: String,
    board: iq_pad::letters::LetterBoard,
    old: String,
}

pub struct LobbyModel {
    pub rules: Rules,
    pub plan: Plan,
    address_fill: Option<String>,
    pub pads: Vec<PadInfo>,
    pub n_screens: i64,
    pub screen_labels: Vec<String>,
    pub mode: usize,
    pub found: Vec<FoundGame>,
    pub found_sel: Option<usize>,
    pub addresses: Vec<(String, String)>,
    pub trouble: Vec<String>,
    pub pad_seen: String,
    pub seek_note: String,
    pub focus: Focus,
    pub ok_focused: bool,
    pub colours: Vec<(u8, u8, u8)>,
    extras: Vec<ExtraRow>,
    pub accepted: Option<Plan>,
    pub taken_elsewhere: Vec<String>,
    pub sinks: Vec<crate::sound::Sink>,
    pub solo: bool,
    typing: Option<Typing>,
    pub saved: Vec<String>,
    pub tailscale: Option<crate::tailscale::SelfInfo>,
    ts_asked: bool,
    step: Option<Step>,
    me: usize,
    wanted_mode: Option<usize>,
    asked_mode: Option<usize>,
    kinds: Vec<(String, iq_pad::kind::DeviceKind)>,
    join_error: String,
    adds: Vec<setup::Added>,
    colour_hint: String,
}

fn spread_screens(seats: &mut [Seat], n_screens: i64) {
    let here: Vec<usize> = (0..seats.len()).filter(|&i| seats[i].kind == "here").collect();
    let mut order = here.clone();
    if let Some(k) = order.iter().position(|&i| seats[i].device == KEYBOARD) {
        let m = order.remove(k);
        order.insert(0, m);
    }
    let mut used: Vec<i64> = vec![];
    for i in order {
        let want = seats[i].screen;
        let free = if (0..n_screens).contains(&want) && !used.contains(&want) { Some(want) } else { (0..n_screens).find(|k| !used.contains(k)) };
        seats[i].screen = free.unwrap_or(0);
        used.push(seats[i].screen);
    }
}

fn clip(text: &str) -> String {
    text.trim().chars().take(12).collect()
}

pub fn pcolour_states(rows: &[RowView]) -> Vec<i32> {
    let n = crate::seats::PLAYER_COLOURS.len();
    rows.iter().flat_map(|r| if r.pcolours.is_empty() { vec![-1; n] } else { pcolour_ints(&r.pcolours) }).collect()
}

pub fn pcolour_ints(s: &str) -> Vec<i32> {
    s.chars().map(|c| match c { 'c' => 1, 't' => 2, 'a' => 3, '-' => -1, _ => 0 }).collect()
}

impl LobbyModel {
    pub fn new(rules: Rules, plan: Option<Plan>, name: &str, pads: Vec<PadInfo>, n_screens: i64) -> LobbyModel {
        let restored = plan.is_none();
        let fresh = restored && !seats::plan_path(&rules.game).exists();
        let mut plan = plan.unwrap_or_else(|| seats::load(&rules));
        if fresh {
            plan.mode = "join".into();
        }
        if restored {
            for s in plan.seats.iter_mut().chain(plan.extra.iter_mut()) {
                s.name.clear();
                s.colour.clear();
            }
            plan.name.clear();
            plan.colour.clear();
        }
        if !name.is_empty() && plan.name.is_empty() && !rules.names_required {
            plan.name = name.to_string();
        }
        if plan.port == 0 {
            plan.port = rules.port;
        }
        let n_extra = (rules.max_here.min(rules.seat_names.len().saturating_sub(1)).saturating_sub(1)) as usize;
        let mut extras: Vec<ExtraRow> = if restored { vec![] } else { plan.extra.iter().take(n_extra).map(|s| ExtraRow { dev: s.device.clone(), name: s.name.clone(), screen: s.screen, colour: s.colour.clone() }).collect() };
        extras.resize(n_extra, ExtraRow::default());
        let last = n_screens.max(1) - 1;
        for s in &mut plan.seats {
            s.screen = s.screen.clamp(0, last);
        }
        for e in &mut extras {
            e.screen = e.screen.clamp(0, last);
        }
        let mode = if restored && plan.mode == "local" { mode_index("host") } else { mode_index(&plan.mode) };
        if rules.layout == "either" && !plan.share_screen {
            spread_screens(&mut plan.seats, n_screens.max(1));
        }
        let colours = seat_colours(&rules.game);
        let mut m = LobbyModel {
            rules,
            plan,
            address_fill: None,
            pads,
            n_screens: n_screens.max(1),
            screen_labels: vec![],
            mode,
            found: vec![],
            found_sel: None,
            addresses: vec![],
            trouble: vec![],
            pad_seen: String::new(),
            seek_note: String::new(),
            focus: Focus::Mode,
            ok_focused: true,
            colours,
            extras,
            accepted: None,
            sinks: vec![],
            taken_elsewhere: vec![],
            solo: false,
            typing: None,
            saved: crate::hosts::load(),
            tailscale: None,
            ts_asked: false,
            step: None,
            me: 0,
            wanted_mode: None,
            asked_mode: None,
            kinds: vec![],
            join_error: String::new(),
            adds: vec![],
            colour_hint: String::new(),
        };
        m.mode_changed();
        m
    }

    pub fn with_screen_labels(mut self, labels: Vec<String>) -> LobbyModel {
        self.screen_labels = labels;
        self
    }

    pub fn into_solo(mut self) -> LobbyModel {
        self.solo = true;
        self.mode = mode_index("local");
        for (i, s) in self.plan.seats.iter_mut().enumerate() {
            if i > 0 && s.kind == "here" {
                s.kind = if self.rules.ai_ok { "ai".into() } else { "net".into() };
                s.device.clear();
            }
        }
        if self.plan.seats.first().is_some_and(|s| s.kind != "here") {
            self.plan.seats[0].kind = "here".into();
        }
        let dev = self.default_device(&[]);
        if let Some(s) = self.plan.seats.iter_mut().find(|s| s.kind == "here") {
            s.device = dev;
        }
        self.focus = Focus::Who(0);
        let remembered = crate::me::load();
        if let Some(s) = self.plan.seats.iter_mut().find(|s| s.kind == "here") {
            if s.name.trim().is_empty() {
                s.name = remembered.name;
            }
            if seats::colour_rgb(&remembered.colour).is_some() || seats::colour_rgb(&s.colour).is_none() {
                s.colour = remembered.colour;
            }
            if seats::colour_rgb(&s.colour).is_none() {
                s.colour = seats::PLAYER_COLOURS[0].0.to_string();
            }
            if !s.name.trim().is_empty() {
                self.focus = Focus::Buttons;
                self.ok_focused = true;
            }
        }
        self.mode_changed();
        self
    }

    pub fn with_device_kinds(mut self, kinds: Vec<(String, iq_pad::kind::DeviceKind)>) -> LobbyModel {
        self.kinds = kinds;
        self
    }

    pub fn device_kinds(&self) -> Vec<(String, iq_pad::kind::DeviceKind)> {
        self.pads.iter().map(|p| (p.path.clone(), self.kinds.iter().find(|(a, _)| *a == p.path).map_or(iq_pad::kind::DeviceKind::Gamepad, |(_, k)| *k))).collect()
    }

    pub fn default_device(&self, taken: &[String]) -> String {
        let devs = self.device_kinds();
        if let Some(d) = iq_pad::default_controller::default_controller(iq_pad::default_controller::preferred_kinds(&self.rules.game), &devs, taken) {
            return d;
        }
        if !taken.iter().any(|t| t == KEYBOARD) {
            return KEYBOARD.into();
        }
        devs.into_iter().map(|(d, _)| d).find(|d| !taken.contains(d)).unwrap_or_default()
    }

    pub fn with_colours(mut self, colours: Vec<(u8, u8, u8)>) -> LobbyModel {
        self.colours = colours;
        self
    }

    pub fn mode_key(&self) -> &'static str {
        if self.solo { "local" } else if self.choosing() { "choose" } else if self.in_setup() { "setup" } else { KEYS[self.mode.min(KEYS.len() - 1)] }
    }

    pub fn choices(&self, mode: &str) -> Vec<Choice> {
        let mut out = vec![];
        if self.rules.ai_ok {
            out.push(Choice { kind: "ai".into(), dev: String::new(), text: "The computer".into() });
        }
        out.push(Choice { kind: "here".into(), dev: KEYBOARD.into(), text: "Keyboard and mouse".into() });
        for (i, p) in self.pads.iter().enumerate() {
            out.push(Choice { kind: "here".into(), dev: p.path.clone(), text: label(i, &self.pads) });
        }
        if mode == "host" {
            out.push(Choice { kind: "net".into(), dev: String::new(), text: "A network player (joins)".into() });
        }
        out
    }

    pub fn who_index(&self, seat: usize) -> usize {
        let s = &self.plan.seats[seat];
        let want = (s.kind.as_str(), if s.kind == "here" { s.device.as_str() } else { "" });
        self.choices(self.mode_key()).iter().position(|c| (c.kind.as_str(), c.dev.as_str()) == want).unwrap_or(0)
    }

    fn normalise(&mut self) {
        if self.mode_key() == "join" {
            return;
        }
        if self.step.is_some() {
            let paths: Vec<String> = self.pads.iter().map(|p| p.path.clone()).collect();
            for s in self.plan.seats.iter_mut().filter(|s| s.kind == "here") {
                if s.device != KEYBOARD && !paths.contains(&s.device) {
                    s.device.clear();
                }
            }
            return;
        }
        let choices = self.choices(self.mode_key());
        for i in 0..self.plan.seats.len() {
            let c = choices[self.who_index(i)].clone();
            if self.solo && self.plan.seats[i].kind == "here" && c.kind != "here" {
                self.plan.seats[i].device = KEYBOARD.into();
                continue;
            }
            self.plan.seats[i].kind = c.kind;
            self.plan.seats[i].device = c.dev;
        }
        if self.rules.one_device_per_seat {
            let mut held: Vec<String> = vec![];
            for i in 0..self.plan.seats.len() {
                if self.plan.seats[i].kind != "here" { continue; }
                if held.contains(&self.plan.seats[i].device) { self.give_up_seat(i); } else { held.push(self.plan.seats[i].device.clone()); }
            }
        }
        let paths: Vec<String> = self.pads.iter().map(|p| p.path.clone()).collect();
        for e in &mut self.extras {
            if !e.dev.is_empty() && !paths.contains(&e.dev) {
                e.dev.clear();
            }
        }
    }

    fn read(&mut self) {
        if self.step.is_some() {
            self.plan.mode = self.setup_plan_mode().to_string();
            let joining = self.plan.mode == "join";
            self.plan.extra = if joining { self.setup_extra() } else { vec![] };
            if !joining {
                self.plan.watch_only = false;
            } else {
                self.plan.host_watch = false;
            }
            if !self.host_watch_offered() {
                self.plan.host_watch = false;
            }
            let me = self.me_seat();
            if let Some(s) = self.plan.seats.get(me) {
                self.plan.name = s.name.trim().to_string();
                self.plan.colour = s.colour.clone();
            }
            return;
        }
        self.plan.extra = self.extras.iter().filter(|e| !e.dev.is_empty()).map(|e| Seat { index: -1, kind: "here".into(), device: e.dev.clone(), screen: e.screen, name: e.name.clone(), sound: String::new(), colour: e.colour.clone() }).collect();
        self.plan.mode = self.mode_key().to_string();
    }

    fn changed(&mut self) {
        self.assign_colours();
        self.read();
        let paths: Vec<String> = self.pads.iter().map(|p| p.path.clone()).collect();
        self.trouble = if self.step.is_some() {
            let mut p = self.plan.clone();
            if p.mode == "join" {
                p.extra.clear();
            }
            let mut t = seats::problems(&p, &self.setup_rules(), self.n_screens, &paths);
            t.extend(self.watcher_problems());
            t
        } else {
            seats::problems(&self.plan, &self.rules, self.n_screens, &paths)
        };
        if self.plan.mode == "join" {
            let at = self.plan.address.trim().to_string();
            if let Some(t) = self.found.iter().find(|g| format!("{}:{}", g.address, g.port) == at || g.address == at).and_then(FoundGame::release_problem) {
                self.trouble.push(t);
            }
        }
        if self.rules.names_required && !self.taken_elsewhere.is_empty() && !self.assigns_colours() {
            for t in seats::colour_problems(&self.plan, &self.setup_rules(), &self.taken_elsewhere) {
                if !self.trouble.contains(&t) {
                    self.trouble.push(t);
                }
            }
        }
        let short = format!("This computer has {} monitor{}.", self.n_screens, if self.n_screens == 1 { "" } else { "s" });
        if let Some(t) = self.trouble.iter_mut().find(|t| **t == short) {
            if let Some(s) = self.plan.here().into_iter().find(|s| !(0..self.n_screens).contains(&s.screen)) {
                let who = usize::try_from(s.index).ok().and_then(|i| self.rules.seat_names.get(i)).cloned().unwrap_or_else(|| "A player".into());
                *t = format!("{who} is set to Monitor {}, but {}", s.screen + 1, short.replacen("This", "this", 1));
            }
        }
        let here = self.plan.here().len();
        if let Some(w) = iq_pad::seat::monitor_warning(here, self.n_screens as usize) {
            if let Some(t) = self.trouble.iter_mut().find(|t| t.starts_with("Each player here needs a monitor of their own")) {
                *t = w;
            }
        }
    }

    pub fn ok_enabled(&self) -> bool {
        self.trouble.is_empty() && !self.choosing()
    }

    pub fn join_failed(&mut self, why: &str) {
        self.accepted = None;
        if self.step.is_some() {
            self.step = Some(Step::Network);
            self.wanted_mode = Some(mode_index("join"));
        }
        if self.mode_key() != "join" {
            self.mode = mode_index("join");
            self.mode_changed();
        }
        self.focus = Focus::Buttons;
        self.ok_focused = true;
        self.join_error = why.to_string();
    }

    pub fn check_join(&mut self, plan: &Plan) -> bool {
        if plan.mode != "join" {
            return true;
        }
        match crate::joinprobe::probe_tcp(&plan.address, self.rules.port, crate::joinprobe::WAIT) {
            Ok(()) => true,
            Err(why) => {
                self.join_failed(&why);
                false
            }
        }
    }

    pub fn join_error(&self) -> &str {
        &self.join_error
    }

    pub fn set_mode(&mut self, i: usize) {
        if self.choosing() && i < KEYS.len() {
            self.asked_mode = Some(i);
            self.choose(KEYS[i]);
            return;
        }
        if self.in_setup() && i < KEYS.len() {
            self.asked_mode = Some(i);
            let i = if KEYS[i] == "local" { mode_index("host") } else { i };
            self.wanted_mode = Some(i);
            self.mode = i;
            return;
        }
        if i < KEYS.len() && i != self.mode && !self.solo {
            self.mode = i;
            self.mode_changed();
        }
    }

    pub fn set_mode_key(&mut self, key: &str) {
        if KEYS.contains(&key) {
            self.set_mode(mode_index(key));
        }
    }

    fn mode_changed(&mut self) {
        let mode = self.mode_key();
        self.plan.mode = mode.to_string();
        if mode == "local" {
            for s in &mut self.plan.seats {
                if s.kind == "net" {
                    s.kind = if self.rules.ai_ok { "ai".into() } else { "net".into() };
                }
            }
        }
        if mode == "setup" {
            self.changed();
            return;
        }
        if mode != "join" {
            self.normalise();
            self.addresses = addresses();
        }
        if mode == "host" {
            if self.step.is_none() {
                self.tidy_host();
            }
            if !self.ts_asked {
                self.ts_asked = true;
                self.tailscale = crate::tailscale::self_info();
            }
        }
        self.changed();
    }

    pub fn tell_lines(&self) -> Vec<String> {
        let suffix = if self.plan.port == self.rules.port { String::new() } else { format!(":{}", self.plan.port) };
        let lan: Vec<String> = self.addresses.iter().filter(|(_, w)| w != "Tailscale").map(|(a, _)| format!("{a}{suffix}")).collect();
        let mut v = vec![if lan.is_empty() {
            "On this local network: it is in their Join list (this computer has no local-network address now)".to_string()
        } else {
            format!("On this local network: it is in their Join list (or they type {})", lan.join(" or "))
        }];
        let ts = self.tailscale.clone().or_else(|| self.addresses.iter().find(|(_, w)| w == "Tailscale").map(|(a, _)| crate::tailscale::SelfInfo { addr: a.clone(), ..Default::default() }));
        v.push(match ts {
            Some(t) => {
                let n = t.name();
                let addr = format!("{}{suffix}", t.addr);
                if n.is_empty() { format!("From further away, over Tailscale: they type {addr}") } else { format!("From further away, over Tailscale: they type {n}{suffix} (or {addr})") }
            }
            None => "Tailscale is not running on this computer (needed only for players outside this local network)".to_string(),
        });
        v
    }

    pub fn host_seat(&self) -> usize {
        if self.step.is_some() {
            return self.me_seat();
        }
        self.plan.seats.iter().position(|s| s.kind == "here").unwrap_or(0)
    }

    pub fn others(&self) -> usize {
        self.plan.seats.iter().filter(|s| s.kind == "net").count()
    }

    pub fn max_others(&self) -> usize {
        self.plan.seats.len().saturating_sub(1)
    }

    fn tidy_host(&mut self) {
        let n = self.plan.seats.len();
        if n == 0 {
            return;
        }
        let me = if self.rules.host_seat_fixed { 0 } else { self.host_seat() };
        if self.plan.seats[me].kind != "here" {
            self.plan.seats[me].kind = "here".into();
            self.plan.seats[me].device = KEYBOARD.into();
        }
        let want = if self.rules.ai_ok { self.others().clamp(1, self.max_others().max(1)) } else { self.max_others() };
        for k in 1..n {
            let i = (me + k) % n;
            let s = &mut self.plan.seats[i];
            s.kind = if k <= want { "net".into() } else { "ai".into() };
            s.device.clear();
        }
    }

    pub fn set_others(&mut self, n: usize) {
        if self.mode_key() != "host" {
            return;
        }
        let n = n.clamp(1, self.max_others().max(1));
        let me = self.host_seat();
        let len = self.plan.seats.len();
        for k in 1..len {
            let i = (me + k) % len;
            self.plan.seats[i].kind = if k <= n { "net".into() } else { "ai".into() };
        }
        self.tidy_host();
        self.changed();
    }

    pub fn set_host_seat(&mut self, i: usize) {
        if self.step.is_some() {
            if self.mode_key() == "host" && !self.rules.host_seat_fixed {
                self.swap_my_seat(i);
            }
            return;
        }
        let me = self.host_seat();
        if self.mode_key() != "host" || self.rules.host_seat_fixed || i >= self.plan.seats.len() || i == me {
            return;
        }
        let others = self.others();
        let mine = self.plan.seats[me].clone();
        let mut moved = mine.clone();
        moved.index = self.plan.seats[i].index;
        let mut left = Seat::new(self.plan.seats[me].index);
        left.kind = "net".into();
        self.plan.seats[i] = moved;
        self.plan.seats[me] = left;
        let len = self.plan.seats.len();
        for k in 1..len {
            let j = (i + k) % len;
            self.plan.seats[j].kind = if k <= others { "net".into() } else { "ai".into() };
            self.plan.seats[j].device.clear();
        }
        self.tidy_host();
        if self.focus == Focus::Who(me) {
            self.focus = Focus::Who(i);
        }
        self.changed();
    }

    fn new_seat_screen(&self, used: &[i64]) -> i64 {
        if seats::own_monitors(&self.plan, &self.rules) {
            (0..self.n_screens).find(|k| !used.contains(k)).unwrap_or(0)
        } else if self.rules.layout == "either" {
            used.first().copied().unwrap_or(0)
        } else {
            0
        }
    }

    pub fn layout_offered(&self) -> bool {
        if self.step.is_some() {
            return self.in_setup() && self.rules.layout == "either" && self.plan.here().len() >= 2;
        }
        (self.mode_key() == "host" && !self.solo) || (self.rules.layout == "either" && self.mode_key() != "join" && self.plan.here().len() >= 2)
    }

    pub fn set_share_screen(&mut self, share: bool) {
        if self.rules.layout != "either" || share == self.plan.share_screen {
            return;
        }
        self.plan.share_screen = share;
        if share {
            if let Some(main) = self.plan.main_seat().map(|m| m.screen) {
                for s in self.plan.seats.iter_mut().filter(|s| s.kind == "here") {
                    s.screen = main;
                }
            }
        } else {
            spread_screens(&mut self.plan.seats, self.n_screens);
        }
        self.changed();
    }

    pub fn step_layout(&mut self, d: i64) {
        if self.mode_key() == "host" && !self.solo && self.step.is_none() {
            let n = (self.others() as i64 + if d < 0 { -1 } else { 1 }).clamp(1, self.max_others().max(1) as i64);
            self.set_others(n as usize);
            return;
        }
        if self.layout_offered() {
            self.set_share_screen(!self.plan.share_screen);
        }
    }

    pub fn layout_text(&self) -> String {
        if self.mode_key() == "host" && !self.solo && self.step.is_none() {
            let (n, m) = (self.others(), self.max_others());
            return if n == m && !self.rules.ai_ok {
                format!("Other players: {n}")
            } else {
                format!("Other players who may join: {n} (at most {m}{})", if self.rules.ai_ok { "; the computer plays the rest" } else { "" })
            };
        }
        if !self.layout_offered() {
            return String::new();
        }
        LAYOUTS[usize::from(self.plan.share_screen)].to_string()
    }

    pub fn table_offered(&self) -> bool {
        if !self.rules.computer_count || !self.rules.ai_ok {
            return false;
        }
        match self.step {
            Some(Step::Choose) => false,
            Some(Step::Players) => !self.chose_join() && (self.net_total() > 0 || self.here_count() > 1 || !self.plan.watchers.is_empty()),
            Some(Step::Network) => KEYS[self.mode.min(KEYS.len() - 1)] == "host",
            None => self.mode_key() != "join",
        }
    }

    fn ai_seats(&self) -> usize {
        self.plan.seats.iter().filter(|s| s.kind == "ai").count()
    }

    fn min_computers(&self) -> usize {
        2usize.saturating_sub(self.plan.humans().len()).min(self.ai_seats())
    }

    pub fn computers(&self) -> usize {
        let ai = self.ai_seats();
        let n = if self.plan.computers < 0 { ai } else { (self.plan.computers as usize).min(ai) };
        n.max(self.min_computers())
    }

    pub fn table_seats(&self) -> usize {
        self.plan.humans().len() + self.computers()
    }

    pub fn set_computers(&mut self, n: usize) {
        if !self.table_offered() {
            return;
        }
        let n = n.clamp(self.min_computers(), self.ai_seats());
        self.plan.computers = if n >= self.ai_seats() { -1 } else { n as i64 };
        self.changed();
    }

    pub fn step_table(&mut self, d: i64) {
        let n = (self.computers() as i64 + if d < 0 { -1 } else { 1 }).max(0) as usize;
        self.set_computers(n);
    }

    pub fn table_text(&self) -> String {
        if !self.table_offered() {
            return String::new();
        }
        let (c, t) = (self.computers(), self.table_seats());
        let who = match c {
            0 => "no computer players".to_string(),
            1 => "1 computer player".to_string(),
            _ => format!("{c} computer players"),
        };
        format!("At the table: {t} seats, {who}")
    }

    fn spare_seat(&self, i: usize) -> bool {
        if !self.table_offered() {
            return false;
        }
        let mut p = self.plan.clone();
        p.computers = self.computers() as i64;
        p.spare_computers().contains(&i)
    }

    fn give_up_seat(&mut self, i: usize) {
        let kind = if self.mode_key() == "host" { "net" } else if self.rules.ai_ok { "ai" } else { return };
        self.plan.seats[i].kind = kind.into();
        self.plan.seats[i].device = String::new();
    }

    pub fn set_who(&mut self, seat: usize, idx: usize) {
        let choices = self.choices(self.mode_key());
        if let (Some(c), true) = (choices.get(idx), seat < self.plan.seats.len()) {
            if self.solo && c.kind != "here" {
                return;
            }
            if self.rules.one_device_per_seat && c.kind == "here" {
                let prev = (self.plan.seats[seat].kind.clone(), self.plan.seats[seat].device.clone());
                for k in 0..self.plan.seats.len() {
                    if k == seat || self.plan.seats[k].kind != "here" || self.plan.seats[k].device != c.dev { continue; }
                    if prev.0 == "here" && prev.1 != c.dev { self.plan.seats[k].device = prev.1.clone(); } else { self.give_up_seat(k); }
                }
            }
            let was_here = self.plan.seats[seat].kind == "here";
            self.plan.seats[seat].kind = c.kind.clone();
            self.plan.seats[seat].device = c.dev.clone();
            if c.kind == "here" && !was_here {
                let used: Vec<i64> = self.plan.seats.iter().enumerate().filter(|(k, s)| *k != seat && s.kind == "here").map(|(_, s)| s.screen).collect();
                let screen = self.new_seat_screen(&used);
                self.plan.seats[seat].screen = screen;
            }
            self.changed();
        }
    }

    pub fn set_name(&mut self, seat: usize, text: &str) {
        if let Some(s) = self.plan.seats.get_mut(seat) {
            s.name = clip(text);
        }
        self.changed();
    }

    pub fn set_screen(&mut self, seat: usize, screen: i64) {
        if let Some(s) = self.plan.seats.get_mut(seat) {
            s.screen = screen.clamp(0, self.n_screens - 1);
        }
        self.changed();
    }

    pub fn set_port(&mut self, text: &str) {
        if let Some(p) = crate::py_int(text).filter(|p| (1024..=65535).contains(p)) {
            self.plan.port = p;
        }
        self.changed();
    }

    pub fn set_host_password(&mut self, text: &str) {
        if self.mode_key() != "join" {
            self.plan.password = text.to_string();
        }
    }

    pub fn set_address(&mut self, text: &str) {
        if self.plan.address != text.trim() {
            self.join_error.clear();
        }
        self.plan.address = text.trim().to_string();
        self.changed();
    }

    pub fn set_join_name(&mut self, text: &str) {
        let t = clip(text);
        if !t.is_empty() || self.rules.names_required {
            self.plan.name = t;
        }
        self.changed();
    }

    fn pcolours(&self, own: &str) -> String {
        if self.assigns_colours() {
            return seats::PLAYER_COLOURS.iter().map(|c| if c.0 == seats::current_colour(own) { 'a' } else { '-' }).collect();
        }
        let taken = seats::colours_taken(&self.plan, &self.rules, &self.taken_elsewhere);
        seats::PLAYER_COLOURS.iter().map(|c| if c.0 == own { 'c' } else if taken.iter().any(|t| t == c.0) { 't' } else { '.' }).collect()
    }

    fn colour_free(&self, own: &str, k: usize) -> Option<String> {
        if self.assigns_colours() {
            return None;
        }
        let c = seats::PLAYER_COLOURS.get(k)?.0;
        (self.pcolours(own).chars().nth(k) != Some('t')).then(|| c.to_string())
    }

    fn next_colour(&self, own: &str, d: i64) -> Option<String> {
        let n = seats::PLAYER_COLOURS.len() as i64;
        let at = seats::PLAYER_COLOURS.iter().position(|c| c.0 == own).map_or(if d > 0 { -1 } else { n }, |p| p as i64);
        (1..=n).map(|i| (at + d.signum() * i).rem_euclid(n) as usize).find_map(|k| self.colour_free(own, k))
    }

    pub fn set_colour(&mut self, seat: usize, k: usize) {
        let own = self.plan.seats.get(seat).map(|s| s.colour.clone()).unwrap_or_default();
        if let Some(c) = self.colour_free(&own, k) {
            self.plan.seats[seat].colour = c;
        }
        self.changed();
    }

    pub fn set_join_colour(&mut self, k: usize) {
        let own = self.plan.colour.clone();
        if let Some(c) = self.colour_free(&own, k) {
            self.plan.colour = c;
        }
        self.changed();
    }

    pub fn set_extra_colour(&mut self, i: usize, k: usize) {
        let own = self.extras.get(i).map(|e| e.colour.clone()).unwrap_or_default();
        if let (Some(c), true) = (self.colour_free(&own, k), i < self.extras.len()) {
            self.extras[i].colour = c;
        }
        self.changed();
    }

    fn cycle_colour(&mut self, d: i64) {
        self.cycle_colour_at(self.focus, d);
    }

    fn cycle_colour_at(&mut self, at: Focus, d: i64) {
        match at {
            Focus::Who(i) if self.plan.seats.get(i).is_some_and(|s| s.kind == "here") => {
                if let Some(c) = self.next_colour(&self.plan.seats[i].colour.clone(), d) {
                    self.plan.seats[i].colour = c;
                }
            }
            Focus::Extra(i) if self.extras.get(i).is_some_and(|e| !e.dev.is_empty()) => {
                if let Some(c) = self.next_colour(&self.extras[i].colour.clone(), d) {
                    self.extras[i].colour = c;
                }
            }
            _ if self.mode_key() == "join" => {
                if let Some(c) = self.next_colour(&self.plan.colour.clone(), d) {
                    self.plan.colour = c;
                }
            }
            _ => return,
        }
        self.changed();
    }

    pub fn assigns_colours(&self) -> bool {
        !self.solo && self.rules.names_required && (self.step.is_some() || matches!(self.mode_key(), "host" | "join"))
    }

    fn assign_colours(&mut self) {
        if !self.assigns_colours() {
            return;
        }
        #[derive(Clone, Copy)]
        enum Who {
            Seat(usize),
            Mine,
            Extra(usize),
        }
        let order: Vec<Who> = if self.step.is_some() {
            self.setup_rows().into_iter().filter(|r| matches!(r.0, RowKind::Me | RowKind::Here)).filter_map(|r| r.1).map(Who::Seat).collect()
        } else if self.mode_key() == "join" {
            std::iter::once(Who::Mine).chain((0..self.extras.len()).filter(|&i| !self.extras[i].dev.is_empty()).map(Who::Extra)).collect()
        } else {
            (0..self.plan.seats.len()).filter(|&i| self.plan.seats[i].kind == "here").map(Who::Seat).collect()
        };
        let get = |m: &LobbyModel, w: Who| match w {
            Who::Seat(i) => m.plan.seats[i].colour.clone(),
            Who::Mine => m.plan.colour.clone(),
            Who::Extra(i) => m.extras[i].colour.clone(),
        };
        let mut taken: Vec<String> = self.taken_elsewhere.iter().map(|c| seats::current_colour(c).to_string()).collect();
        let free = |c: &str, taken: &[String]| seats::colour_rgb(c).is_some() && !taken.iter().any(|t| t == seats::current_colour(c));
        let mut given: Vec<Option<String>> = vec![];
        for (k, w) in order.iter().enumerate() {
            let own = get(self, *w);
            let wish = if k == 0 && free(&self.colour_hint, &taken) { self.colour_hint.clone() } else { own };
            if free(&wish, &taken) {
                let c = seats::current_colour(&wish).to_string();
                taken.push(c.clone());
                given.push(Some(c));
            } else {
                given.push(None);
            }
        }
        for (w, g) in order.into_iter().zip(given) {
            let c = g.unwrap_or_else(|| {
                let c = seats::free_colour(&taken).unwrap_or("").to_string();
                if !c.is_empty() {
                    taken.push(c.clone());
                }
                c
            });
            match w {
                Who::Seat(i) => self.plan.seats[i].colour = c,
                Who::Mine => self.plan.colour = c,
                Who::Extra(i) => self.extras[i].colour = c,
            }
        }
    }

    pub fn set_taken_elsewhere(&mut self, colours: Vec<String>) {
        self.taken_elsewhere = colours;
        self.changed();
    }

    pub fn set_extra_name(&mut self, i: usize, text: &str) {
        if let Some(e) = self.extras.get_mut(i) {
            e.name = clip(text);
        }
        self.changed();
    }

    pub fn set_join_password(&mut self, text: &str) {
        if self.mode_key() == "join" {
            self.plan.password = text.to_string();
        }
    }

    pub fn set_extra(&mut self, i: usize, idx: usize) {
        let dev = if idx == 0 { String::new() } else { self.pads.get(idx - 1).map(|p| p.path.clone()).unwrap_or_default() };
        let screens = self.n_screens;
        if let Some(e) = self.extras.get_mut(i) {
            if e.dev.is_empty() && !dev.is_empty() {
                e.screen = if screens > i as i64 + 1 { i as i64 + 1 } else { 0 };
            }
            e.dev = dev;
        }
        self.changed();
    }

    fn extra_index(&self, i: usize) -> usize {
        self.pads.iter().position(|p| p.path == self.extras[i].dev).map_or(0, |k| k + 1)
    }

    pub fn pick_found(&mut self, i: usize) {
        if let Some(g) = self.found.get(i) {
            self.found_sel = Some(i);
            self.taken_elsewhere = g.colours.clone();
            self.plan.address = format!("{}:{}", g.address, g.port);
            self.address_fill = Some(self.plan.address.clone());
            self.changed();
        } else if let Some(a) = self.saved.get(i - self.found.len()).cloned() {
            self.found_sel = Some(i);
            self.taken_elsewhere.clear();
            self.plan.address = a;
            self.address_fill = Some(self.plan.address.clone());
            self.changed();
        }
    }

    pub fn list_len(&self) -> usize {
        self.found.len() + self.saved.len()
    }

    fn line_key(&self, i: usize) -> Option<String> {
        match self.found.get(i) {
            Some(g) => Some(format!("{}:{}", g.address, g.port)),
            None => self.saved.get(i - self.found.len()).map(|a| format!("saved {a}")),
        }
    }

    pub fn forget_saved(&mut self, i: usize) {
        if let Some(a) = i.checked_sub(self.found.len()).and_then(|k| self.saved.get(k)).cloned() {
            self.saved = crate::hosts::forget(&a);
            self.found_sel = None;
        }
    }

    pub fn take_address_fill(&mut self) -> Option<String> {
        self.address_fill.take()
    }

    pub fn set_found(&mut self, games: Vec<FoundGame>) {
        let keep = self.found_sel.and_then(|i| self.line_key(i));
        self.found = games;
        self.found_sel = keep.and_then(|k| (0..self.list_len()).find(|&i| self.line_key(i).as_deref() == Some(k.as_str())));
    }

    pub fn set_pads(&mut self, pads: Vec<PadInfo>) {
        if pads == self.pads {
            return;
        }
        self.pads = pads;
        self.normalise();
        self.changed();
    }

    pub fn pad_pressed(&mut self, path: &str, name: &str, repeat: bool) -> Outcome {
        if name.starts_with(iq_pad::dev::STICK_PREFIX) {
            return Outcome::None;
        }
        if self.choosing() {
            return self.choose_nav(name, repeat);
        }
        if self.in_setup() {
            return self.setup_pad(path, name, repeat);
        }
        if !repeat {
            self.note_press(path, name);
        }
        let mut has_seat = self.has_seat(path);
        if self.step.is_some() {
            if matches!(name, "x" | "y") {
                return Outcome::None;
            }
            return self.nav(name);
        }
        if self.mode_key() == "join" {
            has_seat = true;
        }
        if !has_seat && self.mode_key() == "host" && !self.solo && !repeat {
            self.give_seat(path);
            has_seat = true;
        }
        if !has_seat {
            if !repeat && !crate::pads::DIRECTIONS.contains(&name) {
                self.give_seat(path);
            }
            return Outcome::None;
        }
        if self.typing.as_ref().is_some_and(|t| t.path == path) {
            self.type_press(name);
            return Outcome::None;
        }
        if self.typing.is_some() {
            return Outcome::None;
        }
        if name == "y" && self.rules.names_required {
            if !repeat {
                let join = self.mode_key() == "join";
                if join {
                    self.start_typing_at(NameAt::Join, path);
                } else {
                    let own = if join { self.extras.iter().position(|e| e.dev == path).map(Focus::Extra) } else { self.plan.seats.iter().position(|s| s.kind == "here" && s.device == path).map(Focus::Who) };
                    if let Some(f) = own {
                        self.start_typing(f, path);
                    }
                }
            }
            return Outcome::None;
        }
        if name == "x" {
            if !repeat && self.mode_key() == "join" {
                self.cycle_colour_at(Focus::Mode, 1);
                return Outcome::None;
            }
            if !repeat {
                let own = if self.mode_key() == "join" { self.extras.iter().position(|e| e.dev == path).map(Focus::Extra) } else { self.plan.seats.iter().position(|s| s.kind == "here" && s.device == path).map(Focus::Who) };
                if let Some(f) = own {
                    self.cycle_colour_at(f, 1);
                }
            }
            return Outcome::None;
        }
        if self.solo && name == "a" && matches!(self.focus, Focus::Who(_)) {
            if !repeat && self.rules.names_required {
                if let Some(i) = self.plan.seats.iter().position(|s| s.kind == "here" && s.device == path) {
                    self.start_typing(Focus::Who(i), path);
                }
            }
            return Outcome::None;
        }
        self.nav(name)
    }

    fn note_press(&mut self, path: &str, name: &str) {
        let idx = self.pads.iter().position(|p| p.path == path);
        let lab = idx.map_or_else(|| path.to_string(), |i| label(i, &self.pads));
        let seat = self.plan.seats.iter().find(|s| s.kind == "here" && s.device == path).map(|s| self.rules.seat_names[s.index as usize].clone());
        self.pad_seen = format!("{} pressed {}{}", lab, name.to_uppercase(), seat.map_or(String::new(), |s| format!(" (it plays {s})")));
    }

    fn has_seat(&self, path: &str) -> bool {
        if self.mode_key() == "join" { self.extras.iter().any(|e| e.dev == path) } else { self.plan.seats.iter().any(|s| s.kind == "here" && s.device == path) }
    }

    pub fn controller_pressed(&mut self, path: &str, name: &str, repeat: bool) -> Outcome {
        if !self.rules.controllers || repeat || name.starts_with(iq_pad::dev::STICK_PREFIX) || crate::pads::DIRECTIONS.contains(&name) {
            return Outcome::None;
        }
        if !self.pads.iter().any(|p| p.path == path) {
            return Outcome::None;
        }
        if !self.has_seat(path) {
            self.give_seat(path);
        }
        self.note_press(path, name);
        Outcome::None
    }

    fn give_seat(&mut self, path: &str) {
        if self.solo {
            if let Some(s) = self.plan.seats.iter_mut().find(|s| s.kind == "here") {
                s.device = path.to_string();
                self.normalise();
                self.changed();
            }
            return;
        }
        if self.mode_key() == "host" {
            let me = self.host_seat();
            self.plan.seats[me].device = path.to_string();
            self.changed();
            return;
        }
        if self.mode_key() == "join" {
            return;
        }
        let free: Vec<usize> = {
            let ai: Vec<usize> = (0..self.plan.seats.len()).filter(|&i| self.plan.seats[i].kind == "ai").collect();
            if ai.is_empty() { (0..self.plan.seats.len()).filter(|&i| self.plan.seats[i].kind == "net").collect() } else { ai }
        };
        let Some(&i) = free.first() else { return };
        if self.plan.seats.iter().filter(|s| s.kind == "here").count() >= self.rules.max_here {
            if let Some(i) = self.plan.seats.iter().position(|s| s.kind == "here" && s.device == KEYBOARD) {
                self.plan.seats[i].device = path.to_string();
                self.normalise();
                self.changed();
                return;
            }
        }
        let used: Vec<i64> = self.plan.seats.iter().enumerate().filter(|(k, s)| *k != i && s.kind == "here").map(|(_, s)| s.screen).collect();
        let screen = self.new_seat_screen(&used);
        let s = &mut self.plan.seats[i];
        s.kind = "here".into();
        s.device = path.to_string();
        s.screen = screen;
        self.normalise();
        self.changed();
    }

    fn row_name(&self, at: Focus) -> Option<String> {
        match at {
            Focus::Who(i) => self.plan.seats.get(i).filter(|s| s.kind == "here").map(|s| s.name.clone()),
            Focus::Extra(i) => self.extras.get(i).filter(|e| !e.dev.is_empty()).map(|e| e.name.clone()),
            Focus::Watch(k) => self.plan.watchers.get(k).map(|s| s.name.clone()),
            _ => None,
        }
    }

    fn put_row_name(&mut self, at: Focus, text: &str) {
        match at {
            Focus::Who(i) => self.set_name(i, text),
            Focus::Extra(i) => self.set_extra_name(i, text),
            Focus::Watch(k) => self.set_watcher_name(k, text),
            _ => {}
        }
    }

    pub fn start_typing(&mut self, at: Focus, path: &str) {
        if self.row_name(at).is_none() {
            return;
        }
        self.focus = at;
        self.start_typing_at(NameAt::Row(at), path);
    }

    pub fn start_typing_join_name(&mut self, path: &str) {
        if self.mode_key() == "join" {
            self.start_typing_at(NameAt::Join, path);
        }
    }

    fn start_typing_at(&mut self, at: NameAt, path: &str) {
        let old = match at {
            NameAt::Row(f) => match self.row_name(f) {
                Some(n) => n,
                None => return,
            },
            NameAt::Join => self.plan.name.clone(),
        };
        self.typing = Some(Typing { at, path: path.to_string(), board: iq_pad::letters::LetterBoard::new(&old), old });
    }

    pub fn typing(&self) -> bool {
        self.typing.is_some()
    }

    fn put_name(&mut self, at: NameAt, text: &str) {
        match at {
            NameAt::Row(f) => self.put_row_name(f, text),
            NameAt::Join => self.set_join_name(text),
        }
    }

    fn type_press(&mut self, name: &str) {
        let Some(mut t) = self.typing.as_ref().cloned() else { return };
        let out = t.board.press(name);
        self.typing = Some(t);
        self.board_out(out);
    }

    pub fn board_click(&mut self, i: usize) -> Outcome {
        let Some(mut t) = self.typing.as_ref().cloned() else { return Outcome::None };
        let out = t.board.click(i);
        self.typing = Some(t);
        self.board_out(out);
        Outcome::None
    }

    fn board_out(&mut self, out: iq_pad::letters::BoardOut) {
        use iq_pad::letters::BoardOut;
        let Some(t) = self.typing.clone() else { return };
        match out {
            BoardOut::Done(name) => {
                self.typing = None;
                self.put_name(t.at, &name);
            }
            BoardOut::Cancelled => {
                self.typing = None;
                self.put_name(t.at, &t.old);
            }
            BoardOut::Typing => self.put_name(t.at, &t.board.text()),
        }
    }

    fn board_view(&self) -> BoardView {
        let Some(t) = &self.typing else { return BoardView::default() };
        let whose = match t.at {
            NameAt::Row(Focus::Who(i)) if self.in_setup() => self.seat_row_label(i),
            NameAt::Row(Focus::Who(i)) => self.rules.seat_names.get(self.plan.seats.get(i).map_or(i, |s| s.index as usize)).cloned().unwrap_or_default(),
            NameAt::Row(Focus::Extra(i)) => format!("More player {}", i + 1),
            NameAt::Row(_) => String::new(),
            NameAt::Join => "you".to_string(),
        };
        BoardView {
            open: true,
            title: if whose.is_empty() { "Name".to_string() } else { format!("Name for {whose}") },
            text: t.board.shown(),
            sel: t.board.sel as i32,
            labels: t.board.labels(),
            hint: iq_pad::letters::LetterBoard::HINT.to_string(),
        }
    }

    fn name_states(&self, extras: bool) -> Vec<i32> {
        let first = self.first_to_fill();
        let blank = |n: &str| n.trim().is_empty();
        let st = |name: &str, colour: &str, at: Focus| -> i32 {
            let mut v = NAME_BOX;
            if self.rules.names_required {
                if blank(name) {
                    v |= NAME_BLANK;
                }
                if seats::colour_rgb(colour).is_none() {
                    v |= COLOUR_NONE;
                }
                if first == Some(at) {
                    v |= NAME_FIRST;
                }
            }
            v
        };
        if self.step.is_some() && !extras {
            let show = self.step == Some(Step::Network) && self.mode_key() == "host" && !self.rules.host_seat_fixed;
            return (0..self.plan.seats.len()).map(|i| if show && i == self.me_seat() { -1 } else { -2 }).collect();
        }
        if extras {
            return self.extras.iter().enumerate().map(|(i, e)| if e.dev.is_empty() { -2 } else { st(&e.name, &e.colour, Focus::Extra(i)) }).collect();
        }
        self.plan.seats.iter().enumerate().map(|(i, s)| {
            if s.kind != "here" {
                if self.solo || self.mode_key() == "host" { -2 } else { -1 }
            } else {
                st(&s.name, &s.colour, Focus::Who(i))
            }
        }).collect()
    }

    fn first_to_fill(&self) -> Option<Focus> {
        if !self.rules.names_required {
            return None;
        }
        let rows: Vec<(Focus, String, String)> = if self.mode_key() == "join" {
            self.extras.iter().enumerate().filter(|(_, e)| !e.dev.is_empty()).map(|(i, e)| (Focus::Extra(i), e.name.clone(), e.colour.clone())).collect()
        } else {
            self.plan.seats.iter().enumerate().filter(|(_, s)| s.kind == "here").map(|(i, s)| (Focus::Who(i), s.name.clone(), s.colour.clone())).collect()
        };
        rows.iter().find(|r| r.1.trim().is_empty()).or_else(|| rows.iter().find(|r| seats::colour_rgb(&r.2).is_none())).map(|r| r.0)
    }

    pub fn ok_why(&self) -> String {
        if self.trouble.is_empty() {
            return String::new();
        }
        if self.rules.names_required {
            let mut need = vec![];
            for (who, name, colour) in seats::players_here(&self.plan, &self.setup_rules()) {
                let n = name.trim().is_empty();
                let c = seats::colour_rgb(&colour).is_none();
                match (n, c) {
                    (true, true) => need.push(format!("a name and a colour for {who}")),
                    (true, false) => need.push(format!("a name for {who}")),
                    (false, true) => need.push(format!("a colour for {who}")),
                    _ => {}
                }
            }
            if !need.is_empty() {
                return format!("{} needs {}.", self.ok_words(), need.join("; "));
            }
        }
        format!("{} is off: {}", self.ok_words(), self.trouble[0])
    }

    fn ok_words(&self) -> &'static str {
        match self.mode_key() {
            _ if self.solo => "Start",
            "choose" => "Host or Join",
            "setup" => "Next",
            "host" if self.step.is_some() && self.net_count() == 0 => "Start",
            "host" => "Open the lobby",
            "join" => "Join",
            _ => "Start",
        }
    }

    pub fn stops(&self) -> Vec<Focus> {
        if self.in_setup() {
            return self.setup_stops();
        }
        if self.step.is_some() {
            let mut v = vec![Focus::Mode];
            if self.mode_key() == "host" && !self.rules.host_seat_fixed {
                v.push(Focus::Who(self.me_seat()));
            }
            if self.mode_key() == "join" {
                v.extend((0..self.list_len()).map(Focus::Found));
            }
            v.push(Focus::Buttons);
            return v;
        }
        if self.solo {
            let mut v: Vec<Focus> = (0..self.plan.seats.len()).filter(|&i| self.plan.seats[i].kind == "here").map(Focus::Who).collect();
            if self.table_offered() {
                v.push(Focus::Table);
            }
            v.push(Focus::Buttons);
            return v;
        }
        let mut v = vec![Focus::Mode];
        if self.mode_key() == "host" {
            v.extend([Focus::Who(self.host_seat()), Focus::Layout]);
            if self.table_offered() {
                v.push(Focus::Table);
            }
            v.push(Focus::Buttons);
            return v;
        }
        if self.layout_offered() {
            v.push(Focus::Layout);
        }
        if self.table_offered() {
            v.push(Focus::Table);
        }
        if self.mode_key() == "join" {
            v.extend((0..self.list_len()).map(Focus::Found));
            v.extend((0..self.extras.len()).filter(|&i| !self.extras[i].dev.is_empty()).map(Focus::Extra));
        } else {
            v.extend((0..self.plan.seats.len()).map(Focus::Who));
        }
        v.push(Focus::Buttons);
        v
    }

    pub fn nav(&mut self, name: &str) -> Outcome {
        if self.choosing() {
            return self.choose_nav(name, false);
        }
        if self.in_setup() {
            return self.setup_nav(name, false, KEYBOARD);
        }
        let stops = self.stops();
        let at = stops.iter().position(|s| *s == self.focus).unwrap_or(0);
        match name {
            "up" => self.focus = stops[at.saturating_sub(1)],
            "down" => self.focus = stops[(at + 1).min(stops.len() - 1)],
            "left" | "right" => {
                let d: i64 = if name == "left" { -1 } else { 1 };
                match self.focus {
                    Focus::Mode => {
                        let m = (self.mode as i64 + d).clamp(0, MODES.len() as i64 - 1) as usize;
                        self.set_mode(m);
                        self.focus = Focus::Mode;
                    }
                    Focus::Layout => self.step_layout(d),
                    Focus::Table => self.step_table(d),
                    Focus::Who(i) => self.cycle_who(i, d),
                    Focus::Extra(i) => self.cycle_extra(i, d),
                    Focus::Buttons => self.ok_focused = d > 0 && false || d < 0,
                    _ => {}
                }
            }
            "a" => match self.focus {
                Focus::Mode => {}
                Focus::Layout => self.step_layout(1),
                Focus::Table => self.step_table(1),
                Focus::Who(i) => self.cycle_who(i, 1),
                Focus::Extra(i) => self.cycle_extra(i, 1),
                Focus::Found(i) => {
                    if self.found_sel == Some(i) {
                        return self.try_accept();
                    }
                    self.pick_found(i);
                }
                Focus::Buttons => {
                    return if self.ok_focused { self.try_accept() } else { Outcome::Cancel };
                }
                _ => {}
            },
            "b" if self.step == Some(Step::Network) => self.back(),
            "b" => return Outcome::Cancel,
            "x" => self.cycle_colour(1),
            "start" => return self.try_accept(),
            _ => {}
        }
        Outcome::None
    }

    pub fn step_who(&mut self, seat: usize, d: i64) {
        self.cycle_who(seat, d);
    }

    pub fn set_sinks(&mut self, sinks: Vec<crate::sound::Sink>) {
        self.sinks = sinks;
    }

    pub fn sound_text(&self, i: usize) -> String {
        let Some(s) = self.plan.seats.get(i) else { return String::new() };
        if self.sinks.is_empty() || s.kind != "here" {
            return String::new();
        }
        if s.sound.is_empty() {
            return "Sound: this computer's default".into();
        }
        let d = self.sinks.iter().find(|k| k.name == s.sound).map_or(s.sound.clone(), |k| k.description.clone());
        format!("Sound: {d}")
    }

    pub fn step_sound(&mut self, i: usize, d: i64) {
        if self.sinks.is_empty() || self.plan.seats.get(i).is_none_or(|s| s.kind != "here") {
            return;
        }
        let opts: Vec<String> = std::iter::once(String::new()).chain(self.sinks.iter().map(|k| k.name.clone())).collect();
        let at = opts.iter().position(|o| *o == self.plan.seats[i].sound).unwrap_or(0) as i64;
        let k = (at + d.signum()).rem_euclid(opts.len() as i64) as usize;
        self.plan.seats[i].sound = opts[k].clone();
        self.changed();
    }

    pub fn step_extra(&mut self, i: usize, d: i64) {
        self.cycle_extra(i, d);
    }

    fn cycle_who(&mut self, seat: usize, d: i64) {
        if self.mode_key() == "host" && !self.solo {
            let n = self.plan.seats.len() as i64;
            if n > 0 && seat == self.host_seat() {
                self.set_host_seat((seat as i64 + d.signum()).rem_euclid(n) as usize);
            }
            return;
        }
        let choices = self.choices(self.mode_key());
        let n = choices.len() as i64;
        let mut k = (self.who_index(seat) as i64 + d).rem_euclid(n) as usize;
        if self.solo {
            let step = if d < 0 { -1 } else { 1 };
            for _ in 0..n {
                if choices[k].kind == "here" {
                    break;
                }
                k = (k as i64 + step).rem_euclid(n) as usize;
            }
        }
        self.set_who(seat, k);
    }

    fn cycle_extra(&mut self, i: usize, d: i64) {
        let n = self.pads.len() as i64 + 1;
        let k = (self.extra_index(i) as i64 + d).rem_euclid(n) as usize;
        self.set_extra(i, k);
    }

    fn try_accept(&mut self) -> Outcome {
        if self.accept().is_ok() { Outcome::Accept } else { Outcome::None }
    }

    pub fn accept(&mut self) -> Result<Plan, String> {
        if self.choosing() {
            return Err("Choose Host or Join first.".to_string());
        }
        if self.in_setup() {
            self.next();
            return Err(self.trouble.join("\n"));
        }
        self.changed();
        if !self.trouble.is_empty() {
            return Err(self.trouble.join("\n"));
        }
        if self.mode_key() == "join" && parse_address(&self.plan.address, self.rules.port).0.is_none() {
            let t = "That address is not one I can read: host, or host:port.".to_string();
            self.trouble = vec![t.clone()];
            return Err(t);
        }
        if self.mode_key() == "join" {
            let at = self.plan.address.trim().to_string();
            let heard = self.found.iter().any(|g| format!("{}:{}", g.address, g.port) == at || g.address == at);
            if !heard && !at.is_empty() {
                self.saved = crate::hosts::remember(&at);
            }
        }
        if self.solo {
            if let Some(n) = self.plan.main_seat().map(|s| s.name.trim().to_string()) {
                self.plan.name = n;
            }
        } else {
            seats::save(&self.plan);
        }
        if self.rules.names_required {
            let me = if self.mode_key() == "join" && self.step.is_none() { Some((self.plan.name.clone(), self.plan.colour.clone())) } else { self.plan.seats.get(self.host_seat()).filter(|s| s.kind == "here").map(|s| (s.name.clone(), s.colour.clone())) };
            if let Some((n, c)) = me {
                crate::me::remember(&n, &c);
            }
        }
        self.accepted = Some(self.plan.clone());
        Ok(self.plan.clone())
    }

    fn seat_colour(&self, i: usize) -> (u8, u8, u8) {
        self.colours.get(i).copied().unwrap_or((0x66, 0x66, 0x66))
    }

    pub fn view(&self) -> LobbyView {
        let choices = self.choices(self.mode_key());
        let n = self.rules.seat_names.len();
        let screen_text = |s: i64| self.screen_labels.get(s.max(0) as usize).cloned().unwrap_or_else(|| format!("Monitor {}", s + 1));
        let rows = (0..n.min(self.plan.seats.len()))
            .map(|i| {
                let s = &self.plan.seats[i];
                RowView {
                    seat: self.rules.seat_names[i].clone(),
                    who: if self.mode_key() == "host" && s.kind == "here" {
                        if self.rules.host_seat_fixed { "You (the host)".to_string() } else { format!("Your seat: {}", self.rules.seat_names[i]) }
                    } else if s.kind == "ai" && self.spare_seat(i) {
                        "Nobody (empty seat)".to_string()
                    } else {
                        choices[self.who_index(i)].text.clone()
                    },
                    name: s.name.clone(),
                    screen: screen_text(s.screen),
                    colour: self.seat_colour(i),
                    focus: self.focus == Focus::Who(i),
                    pad: s.kind == "here" && s.device != KEYBOARD,
                    sound: self.sound_text(i),
                    pcolours: if s.kind == "here" && self.rules.names_required && self.step.is_none() { self.pcolours(&s.colour) } else { String::new() },
                }
            })
            .collect();
        let set = self.step.is_some();
        let hosting = self.mode_key() == "host" && !(set && self.net_count() == 0);
        let extras = (0..self.extras.len())
            .map(|i| {
                let e = &self.extras[i];
                let who = if e.dev.is_empty() { "nobody".to_string() } else { self.pads.iter().position(|p| p.path == e.dev).map_or(e.dev.clone(), |k| label(k, &self.pads)) };
                RowView { seat: format!("More player {}", i + 1), who, name: e.name.clone(), screen: screen_text(e.screen), colour: (0x66, 0x66, 0x66), focus: self.focus == Focus::Extra(i), pad: !e.dev.is_empty(), sound: String::new(), pcolours: if !e.dev.is_empty() && self.rules.names_required { self.pcolours(&e.colour) } else { String::new() } }
            })
            .collect();
        let suffix = if self.plan.port == self.rules.port { String::new() } else { format!(":{}", self.plan.port) };
        let ts_name = self.tailscale.as_ref().map(|t| t.name()).filter(|n| !n.is_empty());
        let addr_lines = crate::browser::share_lines(&self.addresses, ts_name.as_deref(), &suffix);
        let pads = self.pads.len();
        let ok_text = match self.mode_key() {
            "choose" => "",
            "local" => "Start",
            "setup" => "Next",
            "host" if !hosting => "Start",
            "host" => "Open the lobby",
            _ => "Join",
        };
        LobbyView {
            title: if self.solo { format!("{}: single player", self.rules.title) } else if self.choosing() {
                format!("{}: multiplayer", self.rules.title)
            } else if set && !self.in_setup() && self.chose_join() {
                format!("{}: join a game", self.rules.title)
            } else if set && !self.in_setup() && self.mode_key() == "host" {
                format!("{}: host a game", self.rules.title)
            } else if set && !self.in_setup() { format!("{}: join or host", self.rules.title) } else { format!("{}: who is playing", self.rules.title) },
            head: if self.choosing() {
                "Host or join a game over the network. Either way you can add more players on this PC next.".to_string()
            } else if self.in_setup() && self.chose_join() {
                "Row 1 is you. Add each player on this PC who joins with you.".to_string()
            } else if self.in_setup() && self.rules.watchers {
                "Row 1 is you. Add each player on this PC, and how many may join over the network; anyone beyond the two seats watches.".to_string()
            } else if self.in_setup() { "Row 1 is you. Add each player on this PC, and how many may join over the network.".to_string() } else if self.solo { format!("{}: one person against the computer.", self.rules.title) } else if self.mode_key() != "local" { format!("{}   {} seat{}", self.rules.title, n, if n == 1 { "" } else { "s" }) } else { format!("{}   {} seat{}; this computer: {} monitor{}, {}", self.rules.title, n, if n == 1 { "" } else { "s" }, self.n_screens, if self.n_screens == 1 { "" } else { "s" }, if pads == 0 { "no pads".to_string() } else { format!("{} pad{}", pads, if pads == 1 { "" } else { "s" }) }) },
            mode: self.mode,
            modes: if self.solo || set { vec![] } else { MODES.iter().map(|m| m.1.to_string()).collect() },
            mode_words: if self.solo || set { String::new() } else if set && self.mode_key() == "host" && !hosting {
                "Host: everyone plays on this PC; nobody joins over the network.".to_string()
            } else if set && self.mode_key() == "host" {
                "Host: open the lobby here; the others join from their own computers.".to_string()
            } else if set {
                "Join: pick a game from the list, or type the host's address.".to_string()
            } else if self.mode_key() == "host" {
                "Host: you choose your seat, how many others may join and a password, then open the lobby.".to_string()
            } else {
                "Join: pick a game from the list, or type the host's address.".to_string()
            },
            rows,
            extras,
            join: self.mode_key() == "join",
            host: hosting,
            port: self.plan.port.to_string(),
            password: self.plan.password.clone(),
            addresses: if addr_lines.is_empty() { "no network found".to_string() } else { addr_lines.join("\n") },
            found: self.found.iter().map(FoundGame::line).chain(self.saved.iter().map(|a| format!("{a}   (typed before)"))).collect(),
            saved_from: self.found.len() as i32,
            tell: if hosting && !self.solo { OPEN_FIRST.to_string() } else { String::new() },
            found_sel: self.found_sel.map_or(-1, |i| i as i32),
            found_focus: if let Focus::Found(i) = self.focus { i as i32 } else { -1 },
            seek_note: if self.seek_note.is_empty() && self.found.is_empty() { "Listening on this local network…".to_string() } else { self.seek_note.clone() },
            address: self.plan.address.clone(),
            join_name: self.plan.name.clone(),
            join_password: if self.mode_key() == "join" { self.plan.password.clone() } else { String::new() },
            trouble: if self.choosing() { String::new() } else if self.join_error.is_empty() { self.trouble.join("\n") } else { std::iter::once(self.join_error.clone()).chain(self.trouble.iter().cloned()).collect::<Vec<_>>().join("\n") },
            join_error: self.join_error.clone(),
            hint: if self.typing.is_some() {
                "Typing with the pad on the letter board: the D-pad moves, A picks, B rubs out, X Shift, Start done.".to_string()
            } else if self.choosing() {
                "Host: the others join from their own PCs. Join: you join a game another PC hosts. Click one; keys: Left / Right and Enter.".to_string()
            } else if self.in_setup() && self.chose_join() {
                "A player on this PC needs a name (colours are given). Remove takes a row away again (pad B on the row, or the Delete key). Next: the host's address. Back: Host or Join.".to_string()
            } else if self.in_setup() {
                if self.pads.is_empty() {
                    "A player on this PC needs a name (colours are given); players over the network name themselves when they join. Remove takes a row away again (or the Delete key). Next: the password, the port and Open lobby.".to_string()
                } else {
                    "A player on this PC needs a name (colours are given); players over the network name themselves when they join. Pad: Up / Down choose, Left / Right the game pad or how many, A presses, B on a row removes it, Y name.".to_string()
                }
            } else if set && self.mode_key() == "join" {
                "Joining: pick a game, or type a local-network address or the host's Tailscale name or address; a password only if the host gave one. Back changes the players.".to_string()
            } else if set && !hosting {
                "Start: the game opens on this PC. Back changes the players.".to_string()
            } else if set {
                "Back changes the players. In the waiting room you press Start when everyone is there.".to_string()
            } else if self.plan.seats.iter().any(|s| s.kind == "here" && !s.device.is_empty() && s.device != KEYBOARD) && matches!(self.mode_key(), "host" | "join") {
                if self.mode_key() == "host" {
                    "Hosting: Y opens the letter board for your name, X gives the next colour; then how many others may join and, if you like, a password. Open the lobby: the others join from their own computers, and you press Start in the waiting room.".to_string()
                } else {
                    "Joining: pick a game from the list; Y opens the letter board for your name, X gives the next colour. You choose your seat in the waiting room.".to_string()
                }
            } else if self.mode_key() == "host" && self.rules.host_seat_fixed {
                "Hosting: type your name and click a colour; then how many others may join and, if you like, a password. Open the lobby: the others join from their own computers, and you press Start in the waiting room.".to_string()
            } else if self.mode_key() == "host" {
                "Hosting: type your name and choose your seat (each player is given a colour) with the arrows; then how many others may join and, if you like, a password. Open the lobby: the others join from their own computers, each takes a seat that is still free, and you press Start in the waiting room.".to_string()
            } else if self.mode_key() == "join" {
                "Joining: pick a game from the list, or type the host's address (a local-network address, or the host's Tailscale name or address); type your name (you are given a colour nobody else has); a password only if the host gave you one. You choose your seat in the waiting room.".to_string()
            } else if self.solo && self.rules.names_required {
                if self.plan.seats.iter().any(|s| s.kind == "here" && !s.name.trim().is_empty()) && self.trouble.is_empty() {
                    "You play against the computer. Start, or change your name or colour first.".to_string()
                } else if self.plan.seats.iter().any(|s| s.kind == "here" && !s.device.is_empty() && s.device != KEYBOARD) {
                    "You play against the computer. Y opens the letter board for your name, X gives the next colour, Start starts.".to_string()
                } else {
                    "You play against the computer. Type your name and click a colour, then Start.".to_string()
                }
            } else if self.rules.names_required {
                "Press a button on a game pad or joystick to give it a seat. Any button shows which one it is. Each player types a name; with a game pad: Y opens the letter board for its player's name.".to_string()
            } else {
                "Press a button on a game pad or joystick to give it a seat. Any button shows which one it is.".to_string()
            },
            pad_seen: self.pad_seen.clone(),
            ok_text: ok_text.to_string(),
            ok_enabled: self.ok_enabled(),
            mode_focus: self.focus == Focus::Mode,
            buttons_focus: self.focus == Focus::Buttons,
            ok_focus: self.focus == Focus::Buttons && self.ok_focused,
            layout_text: self.layout_text(),
            layout_focus: self.focus == Focus::Layout && self.layout_offered(),
            table_text: self.table_text(),
            table_focus: self.focus == Focus::Table && self.table_offered(),
            join_pcolours: if self.mode_key() == "join" && self.rules.names_required && !set { self.pcolours(&self.plan.colour) } else { String::new() },
            name_states: self.name_states(false),
            extra_name_states: self.name_states(true),
            name_typing: (0..self.plan.seats.len()).map(|i| self.typing.as_ref().filter(|t| t.at == NameAt::Row(Focus::Who(i))).map_or(String::new(), |t| t.board.shown())).collect(),
            extra_name_typing: (0..self.extras.len()).map(|i| self.typing.as_ref().filter(|t| t.at == NameAt::Row(Focus::Extra(i))).map_or(String::new(), |t| t.board.shown())).collect(),
            board: self.board_view(),
            join_name_need: self.rules.names_required && self.mode_key() == "join" && self.plan.name.trim().is_empty() && !set,
            ok_why: if self.choosing() { String::new() } else { self.ok_why() },
            solo: self.solo,
            setup: self.setup_view(),
        }
    }
}
