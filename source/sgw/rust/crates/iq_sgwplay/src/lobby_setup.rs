// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Choose,
    Players,
    Network,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowKind {
    Me,
    Here,
    Net,
    Watch,
}

pub const ADD_HERE: &str = "+ Add another player on this PC (not common)";

pub const ADD_HERE_HINT: &str = "Only if two people share this PC and screen: each has their own controller or the keyboard.";

pub const UNDO_ADD: &str = "Undo the last add";

pub const NO_DEVICE_ROW: &str = "No keyboard or game pad";

pub fn per_pc_cap(n: usize, title: &str) -> String {
    match n {
        1 => format!("One player per PC in {title}."),
        2 => format!("Two players per PC at most in {title} (you count as one)."),
        n => format!("{n} players per PC at most in {title} (you count as one)."),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Added {
    Here(usize),
    Watch,
    Net(usize),
}

pub const HOST_WATCH: &str = "I only watch (two players join over the network)";

pub const MAX_WATCHERS: usize = 8;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetupRowView {
    pub kind: i32,
    pub label: String,
    pub name: String,
    pub nstate: i32,
    pub device: String,
    pub screen: String,
    pub count: String,
    pub pcolours: String,
    pub focus: bool,
    pub remove_focus: bool,
    pub typing: String,
    pub removable: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetupView {
    pub on: bool,
    pub rows: Vec<SetupRowView>,
    pub add_here: String,
    pub add_net: String,
    pub add_focus: i32,
    pub note: String,
    pub add_here_hint: String,
    pub undo: String,
    pub back: bool,
    pub summary: String,
    pub watch: String,
    pub watch_on: bool,
    pub choose: bool,
    pub choose_focus: i32,
    pub host_words: String,
    pub join_words: String,
}

impl LobbyModel {
    pub fn with_setup(mut self) -> LobbyModel {
        if self.solo || self.plan.seats.is_empty() {
            return self;
        }
        self.wanted_mode = None;
        let me = self.plan.seats.iter().position(|s| s.kind == "here").unwrap_or(0);
        self.me = me;
        for (i, s) in self.plan.seats.iter_mut().enumerate() {
            if i == me {
                s.kind = "here".into();
            } else if s.kind == "here" {
                s.kind = if self.rules.ai_ok { "ai".into() } else { "net".into() };
                s.device.clear();
                s.name.clear();
                s.colour.clear();
            }
        }
        self.plan.seats[me].device = self.default_device(&[]);
        let remembered = crate::me::load();
        let s = &mut self.plan.seats[me];
        if s.name.trim().is_empty() {
            s.name = remembered.name;
        }
        if seats::colour_rgb(&remembered.colour).is_some() || seats::colour_rgb(&s.colour).is_none() {
            s.colour = remembered.colour;
        }
        if seats::colour_rgb(&s.colour).is_none() {
            s.colour = seats::PLAYER_COLOURS[0].0.to_string();
        }
        self.extras.iter_mut().for_each(|e| e.dev.clear());
        self.plan.watchers.clear();
        self.plan.watch_only = false;
        self.plan.host_watch = false;
        self.adds.clear();
        self.colour_hint = self.plan.seats[me].colour.clone();
        if !self.rules.watchers {
            self.plan.watch = 0;
        }
        self.step = Some(Step::Choose);
        self.mode = if KEYS[self.mode.min(KEYS.len() - 1)] == "join" { mode_index("join") } else { mode_index("host") };
        self.focus = Focus::Mode;
        self.changed();
        self
    }

    pub fn choosing(&self) -> bool {
        self.step == Some(Step::Choose)
    }

    pub fn choose(&mut self, key: &str) {
        if !self.choosing() || !KEYS.contains(&key) {
            return;
        }
        let host = key != "join";
        let i = mode_index(if host { "host" } else { "join" });
        self.wanted_mode = Some(i);
        self.mode = i;
        self.join_error.clear();
        self.step = Some(Step::Players);
        self.adds.clear();
        if host {
            if self.can_add_net() {
                self.set_net_count(1);
            }
        } else if self.net_total() > 0 {
            self.set_net_count(0);
        }
        self.focus = Focus::Row(0);
        self.changed();
    }

    pub(super) fn chose_join(&self) -> bool {
        self.step.is_some() && self.wanted_mode == Some(mode_index("join"))
    }

    pub(super) fn choose_nav(&mut self, name: &str, repeat: bool) -> Outcome {
        match name {
            "left" | "right" | "up" | "down" => {
                self.mode = if KEYS[self.mode.min(KEYS.len() - 1)] == "host" { mode_index("join") } else { mode_index("host") };
                self.focus = Focus::Mode;
            }
            "a" | "start" if !repeat => {
                let k = KEYS[self.mode.min(KEYS.len() - 1)];
                self.choose(k);
            }
            "b" if !repeat => return Outcome::Cancel,
            _ => {}
        }
        Outcome::None
    }

    pub fn without_setup(&mut self) {
        if self.step.take().is_some() {
            self.wanted_mode = None;
            for s in self.plan.seats.iter_mut() {
                s.name.clear();
                s.colour.clear();
            }
            if let Some(m) = self.asked_mode.take() {
                self.mode = m;
            }
            self.focus = Focus::Mode;
            self.mode_changed();
        }
    }

    pub fn step(&self) -> Option<Step> {
        self.step
    }

    pub fn in_setup(&self) -> bool {
        self.step == Some(Step::Players)
    }

    pub fn me_seat(&self) -> usize {
        self.me.min(self.plan.seats.len().saturating_sub(1))
    }

    pub fn setup_rows(&self) -> Vec<(RowKind, Option<usize>)> {
        let me = self.me_seat();
        let mut v = vec![(RowKind::Me, Some(me))];
        v.extend((0..self.plan.seats.len()).filter(|&i| i != me && self.plan.seats[i].kind == "here").map(|i| (RowKind::Here, Some(i))));
        v.extend((0..self.plan.watchers.len()).map(|k| (RowKind::Watch, Some(k))));
        if self.net_total() > 0 {
            v.push((RowKind::Net, None));
        }
        v
    }

    pub fn net_total(&self) -> usize {
        self.net_count() + self.plan.watch.max(0) as usize
    }

    pub fn watch_count(&self) -> usize {
        self.plan.watchers.len() + self.plan.watch.max(0) as usize
    }

    fn can_watch_more(&self) -> bool {
        self.rules.watchers && self.watch_count() < MAX_WATCHERS
    }

    fn next_here_watches(&self) -> bool {
        !(self.here_count() < self.here_cap() && (!self.free_seats().is_empty() || self.net_count() > 0))
    }

    pub fn net_count(&self) -> usize {
        self.plan.seats.iter().filter(|s| s.kind == "net").count()
    }

    pub fn here_count(&self) -> usize {
        self.plan.seats.iter().filter(|s| s.kind == "here").count()
    }

    pub(super) fn free_seats(&self) -> Vec<usize> {
        let n = self.plan.seats.len();
        let me = self.me_seat();
        (1..n).map(|k| (me + k) % n).filter(|&i| self.plan.seats[i].kind == "ai").collect()
    }

    pub(super) fn here_cap(&self) -> usize {
        self.rules.max_here.min(self.plan.seats.len()).max(1)
    }

    pub fn can_add_here(&self) -> bool {
        !self.next_here_watches() || self.can_watch_more()
    }

    pub fn can_add_net(&self) -> bool {
        !self.chose_join() && self.net_total() == 0 && (!self.free_seats().is_empty() || self.can_watch_more())
    }

    pub(super) fn row_label(&self, row: usize) -> String {
        match self.setup_rows().get(row) {
            Some((RowKind::Me, _)) => "You".into(),
            Some((RowKind::Net, _)) => "Network".into(),
            Some((RowKind::Watch, _)) => "Watching".into(),
            _ => format!("Player {}", row + 1),
        }
    }

    pub(super) fn seat_row_label(&self, seat: usize) -> String {
        self.setup_rows().iter().position(|r| r.1 == Some(seat)).map_or(String::new(), |k| self.row_label(k))
    }

    pub(super) fn setup_rules(&self) -> Rules {
        let mut r = self.rules.clone();
        if self.step.is_none() {
            return r;
        }
        for (k, (kind, seat)) in self.setup_rows().iter().enumerate() {
            if *kind == RowKind::Watch {
                continue;
            }
            if let Some(i) = seat {
                if let Some(n) = r.seat_names.get_mut(*i) {
                    *n = self.row_label(k);
                }
            }
        }
        r
    }

    pub(super) fn here_devices(&self) -> Vec<(String, String)> {
        let mut v = vec![(KEYBOARD.to_string(), "Keyboard".to_string())];
        v.extend((0..self.pads.len()).map(|i| (self.pads[i].path.clone(), label(i, &self.pads))));
        v
    }

    pub(super) fn free_device(&self) -> String {
        let held: Vec<String> = self.plan.seats.iter().filter(|s| s.kind == "here").chain(self.plan.watchers.iter()).map(|s| s.device.clone()).collect();
        self.default_device(&held)
    }

    pub fn add_here(&mut self) {
        if !self.can_add_here() {
            return;
        }
        if self.next_here_watches() {
            self.add_watcher();
            self.adds.push(Added::Watch);
            return;
        }
        let seat = match self.free_seats().first() {
            Some(&i) => i,
            None => match (0..self.plan.seats.len()).rev().find(|&i| self.plan.seats[i].kind == "net") {
                Some(i) => i,
                None => return,
            },
        };
        let used: Vec<i64> = self.plan.seats.iter().filter(|s| s.kind == "here").map(|s| s.screen).collect();
        let screen = self.new_seat_screen(&used);
        let device = self.free_device();
        let taken = seats::colours_taken(&self.plan, &self.rules, &self.taken_elsewhere);
        let colour = seats::free_colour(&taken).unwrap_or("").to_string();
        let s = &mut self.plan.seats[seat];
        s.kind = "here".into();
        s.device = device;
        s.screen = screen;
        s.name.clear();
        s.colour = colour;
        self.adds.push(Added::Here(seat));
        if let Some(k) = self.setup_rows().iter().position(|r| r.1 == Some(seat)) {
            self.focus = Focus::Row(k);
        }
        self.changed();
    }

    fn add_watcher(&mut self) {
        let mut used: Vec<i64> = self.plan.seats.iter().filter(|s| s.kind == "here").map(|s| s.screen).collect();
        used.extend(self.plan.watchers.iter().map(|s| s.screen));
        let screen = (0..self.n_screens).find(|k| !used.contains(k)).unwrap_or(0);
        let device = self.free_device();
        self.plan.watchers.push(Seat::with(-1, "watch", &device, screen));
        let k = self.plan.watchers.len() - 1;
        if let Some(r) = self.setup_rows().iter().position(|r| *r == (RowKind::Watch, Some(k))) {
            self.focus = Focus::Row(r);
        }
        self.changed();
    }

    pub fn add_net(&mut self) {
        if !self.can_add_net() {
            return;
        }
        self.adds.push(Added::Net(self.net_total()));
        self.set_net_count(1);
        self.focus = Focus::Row(self.setup_rows().len() - 1);
    }

    pub fn step_net(&mut self, d: i64) {
        let n = (self.net_total() as i64 + d.signum()).max(0) as usize;
        self.set_net_count(n);
    }

    pub fn set_net_count(&mut self, n: usize) {
        let room = if self.rules.watchers { MAX_WATCHERS.saturating_sub(self.plan.watchers.len()) } else { 0 };
        let seats = n.min(self.net_count() + self.free_seats().len());
        self.plan.watch = n.saturating_sub(seats).min(room) as i64;
        let n = seats;
        let mut have = self.net_count();
        while have < n {
            let Some(&i) = self.free_seats().first() else { break };
            self.plan.seats[i].kind = "net".into();
            self.plan.seats[i].device.clear();
            have += 1;
        }
        while have > n {
            let Some(i) = (0..self.plan.seats.len()).rev().find(|&i| self.plan.seats[i].kind == "net") else { break };
            self.plan.seats[i].kind = "ai".into();
            have -= 1;
        }
        self.keep_focus();
        self.changed();
    }

    pub fn remove_row(&mut self, row: usize) {
        match self.setup_rows().get(row).copied() {
            Some((RowKind::Here, Some(i))) => {
                let s = &mut self.plan.seats[i];
                s.kind = "ai".into();
                s.device.clear();
                s.name.clear();
                s.colour.clear();
                s.sound.clear();
            }
            Some((RowKind::Net, _)) => {
                self.set_net_count(0);
                return;
            }
            Some((RowKind::Watch, Some(k))) if k < self.plan.watchers.len() => {
                self.plan.watchers.remove(k);
            }
            _ => return,
        }
        self.keep_focus();
        self.changed();
    }

    fn undo_at(&self) -> Option<usize> {
        let me = self.me_seat();
        self.adds.iter().rposition(|a| match *a {
            Added::Here(i) => i != me && self.plan.seats.get(i).is_some_and(|s| s.kind == "here"),
            Added::Watch => !self.plan.watchers.is_empty(),
            Added::Net(n) => self.net_total() != n,
        })
    }

    pub fn can_undo_add(&self) -> bool {
        self.undo_at().is_some()
    }

    pub fn undo_add(&mut self) {
        let Some(k) = self.undo_at() else {
            self.adds.clear();
            return;
        };
        let a = self.adds[k];
        self.adds.truncate(k);
        match a {
            Added::Here(i) => {
                if let Some(r) = self.setup_rows().iter().position(|r| *r == (RowKind::Here, Some(i))) {
                    self.remove_row(r);
                }
            }
            Added::Watch => {
                let r = self.setup_rows().iter().position(|r| *r == (RowKind::Watch, Some(self.plan.watchers.len() - 1)));
                if let Some(r) = r {
                    self.remove_row(r);
                }
            }
            Added::Net(n) => self.set_net_count(n),
        }
    }

    fn remove_framed(&mut self) -> bool {
        let k = match self.focus {
            Focus::Row(k) | Focus::Remove(k) => k,
            _ => return false,
        };
        if !self.setup_rows().get(k).is_some_and(|r| r.0 != RowKind::Me) {
            return false;
        }
        self.remove_row(k);
        true
    }

    pub(super) fn keep_focus(&mut self) {
        let n = self.setup_rows().len();
        match self.focus {
            Focus::Row(k) | Focus::Remove(k) if k >= n => self.focus = Focus::Row(n - 1),
            Focus::Remove(k) if !self.setup_rows().get(k).is_some_and(|r| r.0 != RowKind::Me) => self.focus = Focus::Row(k),
            _ => {}
        }
    }

    pub fn step_row_device(&mut self, row: usize, d: i64) {
        let Some((kind, Some(i))) = self.setup_rows().get(row).copied() else { return };
        let devs = self.here_devices();
        if kind == RowKind::Watch {
            let held: Vec<String> = self.plan.seats.iter().filter(|s| s.kind == "here").map(|s| s.device.clone()).chain(self.plan.watchers.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, s)| s.device.clone())).collect();
            let at = devs.iter().position(|x| x.0 == self.plan.watchers[i].device).map_or(-1, |k| k as i64);
            for step in 1..=devs.len() as i64 {
                let k = (at + d.signum() * step).rem_euclid(devs.len() as i64) as usize;
                if !held.contains(&devs[k].0) {
                    self.plan.watchers[i].device = devs[k].0.clone();
                    break;
                }
            }
            self.changed();
            return;
        }
        let at = devs.iter().position(|x| x.0 == self.plan.seats[i].device).map_or(-1, |k| k as i64);
        let k = (at + d.signum()).rem_euclid(devs.len() as i64) as usize;
        let new = devs[k].0.clone();
        let old = self.plan.seats[i].device.clone();
        for j in 0..self.plan.seats.len() {
            if j != i && self.plan.seats[j].kind == "here" && self.plan.seats[j].device == new {
                self.plan.seats[j].device = old.clone();
            }
        }
        self.plan.seats[i].device = new;
        self.changed();
    }

    pub fn step_row_screen(&mut self, row: usize, d: i64) {
        let Some((kind, Some(i))) = self.setup_rows().get(row).copied() else { return };
        let n = self.n_screens.max(1);
        if kind == RowKind::Watch {
            let s = &mut self.plan.watchers[i];
            s.screen = (s.screen + d.signum()).rem_euclid(n);
            self.changed();
            return;
        }
        let s = (self.plan.seats[i].screen + d.signum()).rem_euclid(n);
        self.set_screen(i, s);
    }

    pub fn set_row_name(&mut self, row: usize, text: &str) {
        match self.setup_rows().get(row).copied() {
            Some((RowKind::Watch, Some(k))) => self.set_watcher_name(k, text),
            Some((_, Some(i))) => self.set_name(i, text),
            _ => {}
        }
    }

    pub(super) fn set_watcher_name(&mut self, k: usize, text: &str) {
        if let Some(s) = self.plan.watchers.get_mut(k) {
            s.name = text.trim().chars().take(12).collect();
            self.changed();
        }
    }

    pub(super) fn watcher_problems(&self) -> Vec<String> {
        let mut out = vec![];
        let players: Vec<&Seat> = self.plan.seats.iter().filter(|s| s.kind == "here").collect();
        for (k, w) in self.plan.watchers.iter().enumerate() {
            let name = w.name.trim();
            if name.is_empty() {
                if self.rules.names_required {
                    out.push("Watching: type a name for each person who watches.".to_string());
                }
            } else if players.iter().any(|s| s.name.trim().eq_ignore_ascii_case(name)) || self.plan.watchers[..k].iter().any(|o| o.name.trim().eq_ignore_ascii_case(name)) {
                out.push(format!("Two people here are called {name}: give each a name of their own."));
            }
            if !w.device.is_empty() && (players.iter().any(|s| s.device == w.device) || self.plan.watchers[..k].iter().any(|o| o.device == w.device)) {
                out.push(format!("Watching ({}) has a keyboard or game pad another row has: choose another.", if name.is_empty() { "no name yet" } else { name }));
            }
        }
        out.dedup();
        out
    }

    pub fn toggle_watch_only(&mut self) {
        if self.step != Some(Step::Network) {
            return;
        }
        if (self.rules.watchers || self.rules.watch_join) && KEYS[self.mode.min(KEYS.len() - 1)] == "join" {
            self.plan.watch_only = !self.plan.watch_only;
            self.changed();
        } else if self.host_watch_offered() {
            self.plan.host_watch = !self.plan.host_watch;
            self.changed();
        }
    }

    pub fn host_watch_offered(&self) -> bool {
        self.rules.watchers && self.rules.host_watch && KEYS[self.mode.min(KEYS.len() - 1)] != "join" && self.here_count() <= 1
    }

    pub fn set_row_colour(&mut self, row: usize, k: usize) {
        if let Some((RowKind::Me | RowKind::Here, Some(i))) = self.setup_rows().get(row).copied() {
            self.set_colour(i, k);
        }
    }

    pub fn next(&mut self) -> bool {
        if self.step != Some(Step::Players) {
            return false;
        }
        self.changed();
        if !self.trouble.is_empty() {
            return false;
        }
        self.step = Some(Step::Network);
        let host = self.net_total() > 0 || self.here_count() > 1 || !self.plan.watchers.is_empty();
        self.mode = self.wanted_mode.unwrap_or(mode_index(if host { "host" } else { "join" }));
        self.focus = Focus::Mode;
        self.ok_focused = true;
        self.mode_changed();
        true
    }

    pub fn back(&mut self) {
        self.join_error.clear();
        if self.step == Some(Step::Network) {
            self.step = Some(Step::Players);
            self.focus = Focus::Row(0);
            self.changed();
        } else if self.step == Some(Step::Players) {
            self.step = Some(Step::Choose);
            self.focus = Focus::Mode;
            self.changed();
        }
    }

    pub(super) fn setup_plan_mode(&self) -> &'static str {
        let host = self.net_total() > 0 || !self.plan.watchers.is_empty();
        match self.step {
            Some(Step::Network) if KEYS[self.mode.min(KEYS.len() - 1)] == "join" => "join",
            _ if host => "host",
            _ => "local",
        }
    }

    pub(super) fn setup_extra(&self) -> Vec<Seat> {
        let me = self.me_seat();
        self.plan.seats.iter().enumerate().filter(|(i, s)| *i != me && s.kind == "here").map(|(_, s)| {
            let mut x = s.clone();
            x.index = -1;
            x
        }).collect()
    }

    pub(super) fn swap_my_seat(&mut self, i: usize) {
        let me = self.me_seat();
        if i >= self.plan.seats.len() || i == me {
            return;
        }
        let (a, b) = (self.plan.seats[me].index, self.plan.seats[i].index);
        self.plan.seats.swap(me, i);
        self.plan.seats[me].index = a;
        self.plan.seats[i].index = b;
        self.me = i;
        self.changed();
    }

    pub(super) fn setup_stops(&self) -> Vec<Focus> {
        let mut v = vec![];
        for (k, r) in self.setup_rows().iter().enumerate() {
            v.push(Focus::Row(k));
            if r.0 != RowKind::Me {
                v.push(Focus::Remove(k));
            }
        }
        if self.can_add_here() {
            v.push(Focus::AddHere);
        }
        if self.can_add_net() {
            v.push(Focus::AddNet);
        }
        if self.layout_offered() {
            v.push(Focus::Layout);
        }
        if self.table_offered() {
            v.push(Focus::Table);
        }
        v.push(Focus::Buttons);
        v
    }

    pub(super) fn setup_pad(&mut self, path: &str, name: &str, repeat: bool) -> Outcome {
        if !repeat {
            self.note_press(path, name);
        }
        if self.typing.as_ref().is_some_and(|t| t.path == path) {
            self.type_press(name);
            return Outcome::None;
        }
        if self.typing.is_some() {
            return Outcome::None;
        }
        let rows = self.setup_rows();
        let own = self.plan.seats.iter().position(|s| s.kind == "here" && s.device == path);
        let at_row = |f: Focus| match f {
            Focus::Row(k) => rows.get(k).and_then(|r| r.1),
            _ => None,
        };
        let seat = own.or_else(|| at_row(self.focus)).unwrap_or(self.me_seat());
        if let Some(k) = self.plan.watchers.iter().position(|s| s.device == path) {
            if name == "y" && !repeat {
                self.start_typing(Focus::Watch(k), path);
                return Outcome::None;
            }
        }
        match name {
            "y" if !repeat => {
                if self.rules.names_required {
                    self.start_typing(Focus::Who(seat), path);
                }
                return Outcome::None;
            }
            "x" if !repeat => {
                self.cycle_colour_at(Focus::Who(seat), 1);
                return Outcome::None;
            }
            "x" | "y" => return Outcome::None,
            _ => {}
        }
        self.setup_nav(name, repeat, path)
    }

    pub(super) fn setup_nav(&mut self, name: &str, repeat: bool, path: &str) -> Outcome {
        let rows = self.setup_rows();
        let stops = self.setup_stops();
        let at = stops.iter().position(|s| *s == self.focus).unwrap_or(0);
        match name {
            "up" => self.focus = stops[at.saturating_sub(1)],
            "down" => self.focus = stops[(at + 1).min(stops.len() - 1)],
            "left" | "right" => {
                let d: i64 = if name == "left" { -1 } else { 1 };
                match self.focus {
                    Focus::Row(k) => match rows.get(k).map(|r| r.0) {
                        Some(RowKind::Net) => self.step_net(d),
                        Some(_) => self.step_row_device(k, d),
                        None => {}
                    },
                    Focus::Layout => self.step_layout(d),
                    Focus::Table => self.step_table(d),
                    Focus::Buttons => self.ok_focused = d < 0,
                    _ => {}
                }
            }
            "a" if !repeat => match self.focus {
                Focus::Row(k) => match rows.get(k) {
                    Some((RowKind::Watch, Some(w))) => self.start_typing(Focus::Watch(*w), path),
                    Some((_, Some(i))) if self.rules.names_required => self.start_typing(Focus::Who(*i), path),
                    _ => {}
                },
                Focus::Remove(k) => self.remove_row(k),
                Focus::AddHere => self.add_here(),
                Focus::AddNet => self.add_net(),
                Focus::Layout => self.step_layout(1),
                Focus::Table => self.step_table(1),
                Focus::Buttons => return if self.ok_focused { self.try_accept() } else { Outcome::Cancel },
                _ => {}
            },
            "b" if !repeat => {
                if !self.remove_framed() {
                    self.back();
                }
            }
            "delete" if !repeat => {
                self.remove_framed();
            }
            "undo" if !repeat => self.undo_add(),
            "back" if !repeat => self.back(),
            "start" if !repeat => return self.try_accept(),
            _ => {}
        }
        Outcome::None
    }

    pub fn setup_view(&self) -> SetupView {
        let Some(step) = self.step else { return SetupView::default() };
        if step == Step::Choose {
            let host = KEYS[self.mode.min(KEYS.len() - 1)] != "join";
            return SetupView {
                choose: true,
                choose_focus: if self.focus == Focus::Mode { if host { 0 } else { 1 } } else { -1 },
                host_words: "Other PCs join a game on this PC.".into(),
                join_words: "Play in a game another PC hosts.".into(),
                add_focus: -1,
                ..SetupView::default()
            };
        }
        if step == Step::Network {
            let join = KEYS[self.mode.min(KEYS.len() - 1)] == "join";
            let watch = if (self.rules.watchers || self.rules.watch_join) && join {
                "Only watch (do not play)".to_string()
            } else if !join && self.host_watch_offered() {
                HOST_WATCH.to_string()
            } else {
                String::new()
            };
            let on = if join { self.plan.watch_only } else { self.plan.host_watch && self.host_watch_offered() };
            return SetupView { back: true, summary: self.setup_summary(), add_focus: -1, watch, watch_on: on, ..SetupView::default() };
        }
        let rows = self.setup_rows();
        let devs = self.here_devices();
        let first = self.first_to_fill();
        let rows: Vec<SetupRowView> = rows.iter().enumerate().map(|(k, (kind, seat))| {
            let focus = self.focus == Focus::Row(k);
            let remove_focus = self.focus == Focus::Remove(k);
            match (kind, seat) {
                (RowKind::Net, _) => {
                    let n = self.net_total();
                    let count = if self.rules.watchers { format!("up to {n} may join: watch or play") } else { format!("up to {n} player{}", if n == 1 { "" } else { "s" }) };
                    SetupRowView { kind: 2, label: "Network".into(), nstate: -1, count, focus, remove_focus, removable: true, ..SetupRowView::default() }
                }
                (RowKind::Watch, Some(w)) => {
                    let s = &self.plan.watchers[*w];
                    let st = NAME_BOX | if s.name.trim().is_empty() { NAME_BLANK } else { 0 };
                    let device = devs.iter().find(|d| d.0 == s.device).map_or_else(|| NO_DEVICE_ROW.to_string(), |d| d.1.clone());
                    let screen = if self.n_screens > 1 { self.screen_labels.get(s.screen.max(0) as usize).cloned().unwrap_or_else(|| format!("Monitor {}", s.screen + 1)) } else { String::new() };
                    SetupRowView {
                        kind: 3,
                        label: "Watching".into(),
                        name: s.name.clone(),
                        nstate: st,
                        device,
                        screen,
                        focus,
                        remove_focus,
                        typing: self.typing.as_ref().filter(|t| t.at == NameAt::Row(Focus::Watch(*w))).map_or(String::new(), |t| t.board.shown()),
                        removable: true,
                        ..SetupRowView::default()
                    }
                }
                (_, Some(i)) => {
                    let s = &self.plan.seats[*i];
                    let mut st = NAME_BOX;
                    if self.rules.names_required {
                        if s.name.trim().is_empty() {
                            st |= NAME_BLANK;
                        }
                        if seats::colour_rgb(&s.colour).is_none() {
                            st |= COLOUR_NONE;
                        }
                        if first == Some(Focus::Who(*i)) {
                            st |= NAME_FIRST;
                        }
                    }
                    let device = devs.iter().find(|d| d.0 == s.device).map_or_else(|| NO_DEVICE_ROW.to_string(), |d| d.1.clone());
                    let screen = if self.n_screens > 1 { self.screen_labels.get(s.screen.max(0) as usize).cloned().unwrap_or_else(|| format!("Monitor {}", s.screen + 1)) } else { String::new() };
                    SetupRowView {
                        kind: if *kind == RowKind::Me { 0 } else { 1 },
                        label: self.row_label(k),
                        name: s.name.clone(),
                        nstate: st,
                        device,
                        screen,
                        count: String::new(),
                        pcolours: if self.rules.names_required { self.pcolours(&s.colour) } else { String::new() },
                        focus,
                        remove_focus,
                        typing: self.typing.as_ref().filter(|t| t.at == NameAt::Row(Focus::Who(*i))).map_or(String::new(), |t| t.board.shown()),
                        removable: *kind != RowKind::Me,
                    }
                }
                _ => SetupRowView::default(),
            }
        }).collect();
        let seats_taken = self.free_seats().is_empty() && self.net_count() + self.here_count() >= self.plan.seats.len();
        let note = if self.rules.watchers && seats_taken && self.can_watch_more() {
            format!("{} has {} seats: anyone more watches (up to {MAX_WATCHERS}).", self.rules.title, self.plan.seats.len())
        } else if self.rules.watchers && seats_taken {
            format!("{} has {} seats, and {MAX_WATCHERS} people watch: that is everyone.", self.rules.title, self.plan.seats.len())
        } else if self.can_add_here() || self.can_add_net() {
            String::new()
        } else if self.free_seats().is_empty() && self.net_count() == 0 && self.here_count() >= self.plan.seats.len() {
            format!("{} has {} seats: all are taken.", self.rules.title, self.plan.seats.len())
        } else if self.here_count() >= self.here_cap() && self.net_count() > 0 && self.free_seats().is_empty() {
            format!("Every seat of {} is taken.", self.rules.title)
        } else if self.here_count() >= self.here_cap() {
            per_pc_cap(self.here_cap(), &self.rules.title)
        } else {
            format!("Every seat of {} is taken.", self.rules.title)
        };
        SetupView {
            on: true,
            rows,
            add_here: match (self.can_add_here(), self.next_here_watches()) {
                (false, _) => String::new(),
                (true, false) => ADD_HERE.into(),
                (true, true) => "+ Someone on this PC to watch".into(),
            },
            add_net: if self.can_add_net() { "+ Players over the network".into() } else { String::new() },
            add_focus: match self.focus {
                Focus::AddHere => 0,
                Focus::AddNet => 1,
                _ => -1,
            },
            note,
            add_here_hint: if self.can_add_here() && !self.next_here_watches() { ADD_HERE_HINT.into() } else { String::new() },
            undo: if self.can_undo_add() { UNDO_ADD.into() } else { String::new() },
            back: true,
            summary: String::new(),
            watch: String::new(),
            watch_on: false,
            ..SetupView::default()
        }
    }

    pub(super) fn setup_summary(&self) -> String {
        let me = self.me_seat();
        let mut names = vec![];
        let mine = self.plan.seats.get(me).map(|s| s.name.trim().to_string()).unwrap_or_default();
        names.push(if mine.is_empty() { "you".to_string() } else { format!("{mine} (you)") });
        for (kind, seat) in self.setup_rows().iter().skip(1) {
            if let (RowKind::Me | RowKind::Here, Some(i)) = (kind, seat) {
                names.push(self.plan.seats[*i].name.trim().to_string());
            }
        }
        let watching: Vec<String> = self.plan.watchers.iter().map(|s| s.name.trim().to_string()).collect();
        let watching = if watching.is_empty() { String::new() } else { format!("; watching: {}", watching.join(", ")) };
        let n = self.net_count();
        if KEYS[self.mode.min(KEYS.len() - 1)] == "join" {
            if self.plan.watch_only && (self.rules.watchers || self.rules.watch_join) {
                return format!("Joining to watch: {}{}.", names.join(", ").replace(" (you)", ""), watching.replace("; watching: ", ", "));
            }
            let more = if self.rules.watchers { " (once the seats are taken, the others watch)" } else { "" };
            return if names.len() == 1 && watching.is_empty() { format!("Joining as {}.", names[0].replace(" (you)", "")) } else { format!("Joining together from this PC: {}{watching}{more}.", names.join(", ")) };
        }
        let w = self.plan.watch.max(0) as usize;
        if self.plan.host_watch && self.host_watch_offered() {
            let more = if w > 0 { format!(", and up to {w} more to watch") } else { String::new() };
            return format!("You only watch: two players join over the network and play{more}. You keep the host's controls and the chat.");
        }
        let net = match (n, w) {
            (0, 0) => "Nobody joins over the network.".to_string(),
            (0, _) => format!("Over the network: up to {w} may join to watch."),
            (1, 0) => "Over the network: 1 more player may join.".to_string(),
            (_, 0) => format!("Over the network: up to {n} more players may join."),
            (1, _) => format!("Over the network: 1 more player may join, and up to {w} to watch."),
            (_, _) => format!("Over the network: up to {n} more players may join, and up to {w} to watch."),
        };
        format!("On this PC: {}{watching}. {net}", names.join(", "))
    }
}
