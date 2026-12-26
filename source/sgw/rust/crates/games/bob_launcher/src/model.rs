// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

use iq_common::palette::{mnemonic_parts, MenuNode};
use iq_sgwplay::seats::Plan;

use crate::data::{self, Mission};
use crate::env::{self, Campaign, Env, Quick};
use crate::files::{self, SaveFile};
use crate::settings::{self, Joy, Store};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Quick,
    Campaign,
    Load,
    Replay,
    Settings,
    Menu,
    Seat,
    Running,
    Controls,
}

pub const MP_KINDS: [&str; 2] = ["Quick mission, flown together", "Campaign, flown together"];

pub const CAMP_PERIODS: [(&str, &str); 4] = [
    ("Convoys", "10 July - 11 August 1940: the convoys in the Channel"),
    ("Eagle Attack", "12 - 23 August 1940: the radar stations and the coastal airfields"),
    ("Critical Period", "24 August - 6 September 1940: the fighter airfields round London"),
    ("Blitz", "7 - 15 September 1940: London"),
];

pub const QUICK_DEFAULT: u32 = 12;

pub const TABS: [Screen; 5] = [Screen::Quick, Screen::Campaign, Screen::Load, Screen::Replay, Screen::Settings];

impl Screen {
    pub fn title(self) -> &'static str {
        match self {
            Screen::Quick => "Quick mission",
            Screen::Campaign => "Campaign",
            Screen::Load => "Load",
            Screen::Replay => "Replay",
            Screen::Settings => "Settings",
            Screen::Menu => "Menu",
            Screen::Seat => "Your seat",
            Screen::Running => "Running",
            Screen::Controls => "Controllers",
        }
    }
    pub fn from_name(n: &str) -> Option<Screen> {
        Some(match n {
            "quick" => Screen::Quick,
            "campaign" => Screen::Campaign,
            "load" => Screen::Load,
            "replay" => Screen::Replay,
            "settings" => Screen::Settings,
            "menu" => Screen::Menu,
            "seat" => Screen::Seat,
            "controls" => Screen::Controls,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowKind {
    Choice,
    Text,
    Action,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub id: String,
    pub label: String,
    pub value: String,
    pub kind: RowKind,
    pub chosen: bool,
}


fn row(id: &str, label: &str, value: impl Into<String>, kind: RowKind) -> Row {
    Row { id: id.into(), label: label.into(), value: value.into(), kind, chosen: false }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub id: &'static str,
    pub label: &'static str,
    pub key: char,
    pub enabled: bool,
}

impl Button {
    fn marked(&self) -> String {
        match self.label.to_lowercase().find(self.key) {
            Some(at) => format!("{}&{}", &self.label[..at], &self.label[at..]),
            None => self.label.to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cur {
    Tab(usize),
    Row(usize),
    Bottom,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cmd {
    Start(Launch),
    Stop,
    Spawn { program: PathBuf, args: Vec<String>, env: Vec<(String, String)> },
    Zoom(i32),
    FullScreen,
    WindowSize(i32),
    Quit,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Launch {
    pub what: String,
    pub env: Env,
    pub plan: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub what: String,
    pub back: Screen,
    pub stopping: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GameEnd {
    Refused(String),
    Ended { code: i32, back: bool },
}

pub struct State {
    pub get: Box<dyn Fn(&str) -> Option<String>>,
    pub guest: bool,
    pub screen: Screen,
    back_to: Screen,
    pub cur: Cur,
    pub first: usize,
    pub visible: usize,
    pub free_view: bool,
    pub wheel_acc: f32,
    pub missions: Vec<Mission>,
    pub quick: Quick,
    pub camp: Campaign,
    pub store: Store,
    pub joys: Vec<Joy>,
    pub saves: Vec<SaveFile>,
    pub save_sel: usize,
    pub replays: Vec<(String, PathBuf)>,
    pub game_replays: Vec<(String, PathBuf)>,
    pub viewer: Option<PathBuf>,
    pub plan: Option<Plan>,
    pub aids_off: bool,
    pub editing: Option<String>,
    pub note: String,
    pub card_open: bool,
    pub full_screen: bool,
    pub window_size: String,
    pub desktop: Option<(u32, u32)>,
    pub hooks: bool,
    pub cmd: Option<Cmd>,
    pub running: Option<Run>,
    pub controls: Option<iq_pad::bind::Session>,
    pub controls_return: Option<Screen>,
    pub camp_step: u8,
    pub pad_hints: bool,
}

impl State {
    pub fn new(get: Box<dyn Fn(&str) -> Option<String>>, guest: bool, plan: Option<Plan>) -> State {
        let dir = settings::own_dir(&*get);
        let mut store = Store::load(&dir);
        if let Some(v) = files::folders(&*get, "VIDEOS").into_iter().next().and_then(|v| v.parent().map(|p| p.to_path_buf())) {
            store.adopt_game_choices(&v);
        }
        let joys = settings::joysticks(std::path::Path::new("/dev/input"), std::path::Path::new("/sys"));
        let mut camp = Campaign::default();
        camp.pilot = store.conf.pilot_name.clone();
        camp.commander = store.conf.camp_role != "pilot";
        if camp.pilot.trim().is_empty() {
            if let Some(p) = &plan {
                let n = p.main_seat().map(|s| s.name.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| p.name.trim().to_string());
                camp.pilot = n.chars().take(20).collect();
            }
        }
        let mut s = State {
            pad_hints: false,
            aids_off: false,
            guest,
            screen: if guest { Screen::Seat } else { Screen::Quick },
            back_to: Screen::Quick,
            cur: Cur::Row(0),
            first: 0,
            visible: 8,
            free_view: false,
            wheel_acc: 0.0,
            missions: data::missions(&*get),
            quick: Quick::default(),
            camp,
            store,
            joys,
            saves: files::saves(&*get),
            save_sel: 0,
            replays: files::replays(&*get),
            game_replays: files::game_replays(&*get),
            viewer: files::replay_viewer(&*get),
            plan,
            editing: None,
            note: String::new(),
            card_open: false,
            full_screen: false,
            window_size: "Remember last size".into(),
            desktop: None,
            hooks: env::hooks_present(&*get),
            cmd: None,
            running: None,
            controls: None,
            controls_return: None,
            camp_step: 0,
            get,
        };
        if let Some(k) = s.missions.iter().position(|m| m.idx == QUICK_DEFAULT) {
            s.quick.mission = k;
        }
        if s.screen == Screen::Quick && s.bottom_active() {
            s.cur = Cur::Bottom;
        }
        s
    }

    pub fn tabs(&self) -> Vec<Screen> {
        if self.running.is_some() {
            return vec![];
        }
        if self.guest { vec![Screen::Seat] } else { TABS.to_vec() }
    }

    pub fn tab_index(&self) -> Option<usize> {
        self.tabs().iter().position(|t| *t == self.screen)
    }

    pub fn plan_is_multiplayer(&self) -> bool {
        self.plan.as_ref().is_some_and(|p| matches!(p.mode.as_str(), "host" | "join") || p.here().len() + p.extra.len() > 1)
    }

    pub fn plan_hosts(&self) -> bool {
        self.plan.as_ref().is_some_and(|p| p.mode == "host")
    }

    pub fn plan_port(&self) -> i64 {
        self.plan.as_ref().map(|p| p.port).filter(|p| *p > 0).unwrap_or(bob::BOB_PORT)
    }

    pub fn plan_chooses_game(&self) -> bool {
        self.plan_is_multiplayer() && self.plan.as_ref().is_some_and(|p| p.mode != "join")
    }

    pub fn mp_game(&self) -> bob::MpGame {
        bob::MpGame::parse(&self.store.conf.mp_game).filter(|g| self.mp_game_fits(*g)).unwrap_or(bob::MpGame::Quick(bob::MP_QUICK_DEFAULT))
    }

    pub fn mp_pilots_planned(&self) -> usize {
        self.plan.as_ref().map_or(1, |p| (p.seats.iter().filter(|s| s.kind == "here" || s.kind == "net").count() + p.extra.len()).max(1))
    }

    pub fn mp_game_fits(&self, g: bob::MpGame) -> bool {
        match g {
            bob::MpGame::Quick(q) => bob::mp_quick_places(q) >= self.mp_pilots_planned(),
            bob::MpGame::Campaign(_) => true,
        }
    }

    pub fn mp_side(&self) -> u8 {
        u8::from(self.store.conf.mp_side == "luftwaffe")
    }

    pub fn mp_others_here(&self) -> Vec<String> {
        self.plan.as_ref().map_or(vec![], bob::other_pilots_here)
    }

    pub fn mp_side_of(&self, i: usize) -> u8 {
        match self.store.conf.mp_sides.split(',').nth(i).map(str::trim) {
            Some("luftwaffe") => 1,
            Some("raf") => 0,
            _ => self.mp_side(),
        }
    }

    pub fn mp_rule(&self) -> bob::MpSideRule {
        match self.mp_game() {
            bob::MpGame::Quick(q) if self.plan_chooses_game() => bob::mp_side_rule(q),
            _ => bob::MpSideRule::Any,
        }
    }

    pub fn mp_side_flown_of(&self, i: usize) -> Option<u8> {
        match self.mp_game() {
            bob::MpGame::Quick(q) if self.plan_chooses_game() => bob::mp_rule_side(q, self.mp_side(), i + 1, self.mp_side_of(i)),
            _ => Some(self.mp_side_of(i)),
        }
    }

    pub fn mp_game_words(&self) -> (usize, String) {
        match self.mp_game() {
            bob::MpGame::Quick(i) => {
                let title = self.missions.iter().find(|m| m.idx == i).map_or_else(|| format!("mission {i}"), |m| format!("{}: {}", m.family, m.title));
                (0, title)
            }
            bob::MpGame::Campaign(p) => (1, format!("{} phase", bob::CAMPAIGN_PHASES[p.min(3) as usize])),
        }
    }

    pub fn mp_launch(&self) -> Launch {
        let mut e = vec![];
        env::push_live_replaylab(&mut e, &self.store.prefs);
        if self.plan_chooses_game() {
            e.extend(bob::mp_game_env(self.mp_game(), self.mp_side()));
            if bob::mp_side_rule_of_game(self.mp_game()) == Some(bob::MpSideRule::Opposite) {
                e.push(("BOB_MP_FLY_WHEN_READY".into(), "1".into()));
            }
            if matches!(self.mp_game(), bob::MpGame::Campaign(_)) {
                e.push(("BOB_CAMP_AUTOSCRAMBLE".into(), "1".into()));
            }
        } else if self.plan_is_multiplayer() {
            e.push(("BOB_MP_SIDE".into(), if self.mp_side() == 1 { "luftwaffe" } else { "raf" }.into()));
        }
        if self.plan_is_multiplayer() {
            for i in 0..self.mp_others_here().len() {
                let side = self.mp_side_flown_of(i).unwrap_or_else(|| self.mp_side_of(i));
                e.push((format!("BOB_MP_SIDE_{}", i + 2), if side == 1 { "luftwaffe" } else { "raf" }.into()));
            }
        }
        if self.plan_is_multiplayer() {
            let get = |k: &str| (self.get)(k);
            let sock = bob_screens::launch::socket_path(&get, std::process::id(), &std::env::temp_dir());
            e.push(("BOB_AIDS_FILE".into(), crate::aids::aids_file(&sock).display().to_string()));
            if self.aids_off {
                e.push(("BOB_AIDS_OFF".into(), "1".into()));
                e.retain(|(k, _)| k != env::BOB_LIVE_REPLAYLAB);
                e.push((env::BOB_LIVE_REPLAYLAB.into(), "0".into()));
            }
        }
        Launch { what: "multiplayer".into(), env: e, plan: true }
    }

    pub fn mp_live_lab_on(&self) -> bool {
        !self.aids_off
            && match self.store.prefs.get(settings::LIVE_REPLAYLAB) {
                "on" => true,
                "off" => false,
                _ => iq_sgwplay::screens::labels().len() >= 2,
            }
    }

    pub fn mp_settings(&self) -> Vec<String> {
        let (kind, what) = self.mp_game_words();
        let mut v = vec![format!("Game: {}", self.plan_summary()), format!("{}: {what}", MP_KINDS[kind])];
        v.push(format!("The host flies for the {}", if self.mp_side() == 1 { "Luftwaffe" } else { "RAF" }));
        let other = if self.mp_side() == 1 { "RAF" } else { "Luftwaffe" };
        match self.mp_rule() {
            bob::MpSideRule::Opposite => v.push(format!("One on One: two pilots, one a side; the other pilot flies for the {other}; no place for a third")),
            bob::MpSideRule::Same => v.push(format!("Every pilot flies for the {} with the host", if other == "RAF" { "Luftwaffe" } else { "RAF" })),
            bob::MpSideRule::Any => {}
        }
        v.extend(settings::TABLE.iter().filter(|d| d.difficulty).map(|d| format!("{}: {}", d.label, self.store.prefs.shown(d))));
        v.push(if self.aids_off { crate::aids::RULE_LINE.into() } else { crate::aids::ALLOWED_LINE.into() });
        v
    }

    fn plan_summary(&self) -> String {
        let Some(p) = &self.plan else { return String::new() };
        match bob::setup_for(p) {
            Ok(s) => {
                let mode = if p.mode.is_empty() { "local" } else { p.mode.as_str() };
                match mode {
                    "join" => format!("Join {}", p.address),
                    "host" => format!("Host a game ({} pilot{})", 1 + s.guests.len(), if s.guests.is_empty() { "" } else { "s here" }),
                    _ => format!("{} pilots at this computer", 1 + s.guests.len()),
                }
            }
            Err(e) => format!("The lobby's plan cannot be used: {e}"),
        }
    }

    fn joy_choices(&self) -> Vec<(String, String)> {
        let mut v = vec![(String::new(), "Automatic".to_string()), ("none".to_string(), "None".to_string())];
        v.extend(self.joys.iter().map(|j| (j.path.clone(), j.name.clone())));
        v
    }

    fn quick_lists(&self) -> (u8, Vec<&'static str>, Vec<&'static str>) {
        let side = self.quick.effective_side(&self.missions);
        (side, env::aircraft_for(side).iter().map(|a| a.0).collect(), env::airfields_for(side).iter().map(|a| a.0).collect())
    }

    pub fn rows_for(&self, screen: Screen) -> Vec<Row> {
        use RowKind::*;
        let toggle = |key: &str| {
            let d = settings::def(key).unwrap();
            let mut v = self.store.prefs.shown(d);
            if key == settings::GAME_SIZE && !settings::game_size_fits(self.store.prefs.get(key), self.desktop) {
                v.push_str(" (larger than this display: the game uses the desktop size)");
            }
            row(key, d.label, v, Choice)
        };
        match screen {
            Screen::Quick => {
                let (side, ac, af) = self.quick_lists();
                let q = &self.quick;
                let pick = |i: usize, list: &[&str], default: &str| if i == 0 { default.to_string() } else { list.get(i - 1).map_or(default.to_string(), |s| s.to_string()) };
                let side_name = if side == 0 { "RAF" } else { "Luftwaffe" };
                vec![
                    row("category", "Category", self.family_now(), Choice),
                    row("mission", "Mission", self.missions.get(q.mission).map_or("", |m| m.title.as_str()), Choice),
                    row("side", "Side", ["Mission default (".to_string() + side_name + ")", "RAF".into(), "Luftwaffe".into()][q.side.min(2)].clone(), Choice),
                    row("aircraft", "Aircraft", pick(q.aircraft, &ac, "Mission default"), Choice),
                    row("airfield", "Airfield", pick(q.airfield, &af, "Mission default"), Choice),
                    row("time", "Time of day", if q.time == 0 { "Mission default".to_string() } else { data::TIMES[q.time - 1].0.to_string() }, Choice),
                    row("weather", "Weather", if q.weather == 0 { "Mission default".to_string() } else { data::WEATHER[q.weather - 1].0.to_string() }, Choice),
                ]
            }
            Screen::Campaign => {
                if self.camp_step == 0 {
                    vec![
                        Row { chosen: self.camp.side == 0, ..row("c_raf", "RAF", "Defend Britain: Spitfires and Hurricanes", Action) },
                        Row { chosen: self.camp.side == 1, ..row("c_lw", "Luftwaffe", "Attack Britain: Bf 109s, bombers and Stukas", Action) },
                    ]
                } else {
                    CAMP_PERIODS
                        .iter()
                        .enumerate()
                        .map(|(i, (n, d))| Row { chosen: i == self.camp.phase as usize, ..row(&format!("c_period:{i}"), n, *d, Action) })
                        .collect()
                }
            }
            Screen::Load => self
                .saves
                .iter()
                .enumerate()
                .map(|(i, s)| Row { chosen: i == self.save_sel.min(self.saves.len() - 1), ..row(&format!("save:{i}"), &s.name, s.side_name(), Action) })
                .collect(),
            Screen::Replay => self
                .replays
                .iter()
                .enumerate()
                .map(|(i, (n, _))| row(&format!("replay:{i}"), n, "Replay Lab", Action))
                .chain(self.game_replays.iter().enumerate().map(|(i, (n, _))| row(&format!("cam:{i}"), n, "in the game", Action)))
                .collect(),
            Screen::Settings => {
                let mut v: Vec<Row> = settings::TABLE.iter().map(|d| toggle(d.key)).collect();
                let jc = self.joy_choices();
                let jn = jc.iter().find(|(p, _)| *p == self.store.conf.joystick).map_or("Automatic".to_string(), |(_, n)| n.clone());
                let assigned = iq_pad::bind::summary(&crate::controls::conf_path(&self.store.dir));
                v.push(row("ctl_wizard", "Controllers: the wizard", "one control after the other", Action));
                let state = match crate::controls::calibration(&self.store.dir) {
                    crate::controls::Calib::Problem(p) => format!("check them: {p}"),
                    _ => assigned.clone().map_or("not set: automatic".to_string(), |t| format!("in use: {t}")),
                };
                v.push(row("ctl_assign", "Controllers: calibrate axes and assign", state, Action));
                v.push(row("joystick", "Joystick", if assigned.is_some() { format!("{jn} (the assigned controls come first)") } else { jn }, Choice));
                v.push(row("winsize", "Launcher window size (F11: full screen)", self.window_size.clone(), Choice));
                v.push(row("c_role", "Campaign: who plans the day", if self.camp.commander { "You: you set the missions (Commander)" } else { "The computer: you only fly (Pilot)" }, Choice));
                v.push(row("reset", "Reset the settings", "", Action));
                v
            }
            Screen::Controls => match &self.controls {
                Some(c) => c.rows().iter().enumerate().filter(|(_, r)| r.id != iq_pad::bind::RowId::Note && !(r.heading && r.label.chars().count() > 40)).map(|(k, r)| {
                    let bar = r.bar.map(|b| format!("{}  ", iq_pad::bind::bar_text(&b, 15))).unwrap_or_default();
                    let busy = if r.busy { "\u{25b6} " } else { "" };
                    let label = if r.heading { format!("\u{2014} {} \u{2014}", r.label.trim()) } else { format!("{busy}{}", r.label.trim_start()) };
                    let kind = if r.adjustable { Choice } else { Action };
                    let act = if r.act.is_empty() || r.heading { String::new() } else { format!("   [{}]", r.act) };
                    row(&format!("ctl:{k}"), &label, format!("{bar}{}{act}", r.value), kind)
                }).collect(),
                None => vec![],
            },
            Screen::Running => {
                let stopping = self.running.as_ref().is_some_and(|r| r.stopping);
                vec![row("stop", "Stop the game", if stopping { "stopping" } else { "" }, Action)]
            }
            Screen::Menu | Screen::Seat => {
                let mut v = vec![];
                if screen == Screen::Menu {
                    v.extend(TABS.iter().map(|t| row(&format!("go:{}", t.title()), t.title(), "", Action)));
                }
                v.push(row("card", "Controls card", "", Action));
                v.push(row("zoom_up", "Larger text", "", Action));
                v.push(row("zoom_down", "Smaller text", "", Action));
                v.push(row("zoom_zero", "Normal text size", "", Action));
                v.push(row("full", "Full screen (F11)", if self.full_screen { "on" } else { "off" }, Action));
                v.push(row("leave", "Leave", "", Action));
                v
            }
        }
    }

    pub fn families(&self) -> Vec<String> {
        let mut v: Vec<String> = vec![];
        for m in &self.missions {
            if !v.contains(&m.family) {
                v.push(m.family.clone());
            }
        }
        v
    }

    pub fn family_now(&self) -> String {
        self.missions.get(self.quick.mission).map_or(String::new(), |m| m.family.clone())
    }

    pub fn bottom_for(&self, screen: Screen) -> Option<Button> {
        Some(match screen {
            Screen::Quick => Button { id: "start", label: "Fly the mission", key: 'f', enabled: !self.missions.is_empty() },
            Screen::Load => Button { id: "load", label: "Load the game", key: 'l', enabled: !self.saves.is_empty() },
            _ => return None,
        })
    }

    pub fn bottom(&self) -> Option<Button> {
        self.bottom_for(self.screen)
    }

    fn bottom_active(&self) -> bool {
        self.bottom().is_some_and(|b| b.enabled)
    }

    pub fn rows(&self) -> Vec<Row> {
        self.rows_for(self.screen)
    }

    pub fn bar(&self) -> Vec<MenuNode> {
        let mut bar: Vec<MenuNode> = self
            .tabs()
            .into_iter()
            .map(|t| {
                let rows = self.rows_for(t);
                let mut items: Vec<MenuNode> = rows.iter().enumerate().map(|(i, r)| MenuNode::item(i, &r.label, "")).collect();
                if let Some(b) = self.bottom_for(t) {
                    items.push(MenuNode::item(rows.len(), &b.marked(), ""));
                }
                MenuNode::menu(t.title(), items)
            })
            .collect();
        iq_pad::menu::assign_bar(&mut bar);
        bar
    }

    pub fn marks(&self) -> (Vec<(String, String, String)>, Vec<(String, String, String)>) {
        let bar = self.bar();
        let tabs = bar.iter().map(|m| mnemonic_parts(&m.text)).collect();
        let rows = match self.tab_index() {
            Some(t) => bar[t].submenu.iter().flatten().map(|n| mnemonic_parts(&n.text)).collect(),
            None => {
                let mut items: Vec<MenuNode> = self.rows().iter().enumerate().map(|(i, r)| MenuNode::item(i, &r.label, "")).collect();
                iq_pad::menu::assign(&mut items);
                items.iter().map(|n| mnemonic_parts(&n.text)).collect()
            }
        };
        (tabs, rows)
    }

    fn letter_of(parts: &(String, String, String)) -> Option<char> {
        parts.1.chars().next().map(|c| c.to_lowercase().next().unwrap_or(c))
    }

    pub fn alt_letter(&mut self, c: char) -> bool {
        if self.editing.is_some() {
            return false;
        }
        let (tabs, _) = self.marks();
        let c = c.to_lowercase().next().unwrap_or(c);
        let Some(i) = tabs.iter().position(|p| Self::letter_of(p) == Some(c)) else { return false };
        let t = self.tabs()[i];
        self.set_screen(t);
        true
    }

    pub fn letter(&mut self, c: char) -> bool {
        if self.editing.is_some() || self.card_open {
            return false;
        }
        let (_, rows) = self.marks();
        let c = c.to_lowercase().next().unwrap_or(c);
        let Some(i) = rows.iter().position(|p| Self::letter_of(p) == Some(c)) else { return false };
        self.free_view = false;
        if i >= self.rows().len() {
            if !self.bottom_active() {
                return false;
            }
            self.cur = Cur::Bottom;
            self.use_button();
            return true;
        }
        self.cur = Cur::Row(i);
        self.use_row(i);
        true
    }

    pub fn set_screen(&mut self, s: Screen) {
        self.free_view = false;
        if s != Screen::Controls {
            self.controls = None;
        }
        if matches!(s, Screen::Replay | Screen::Load) {
            self.refresh_files();
        }
        if s != Screen::Menu {
            self.back_to = s;
        }
        self.screen = s;
        self.editing = None;
        self.note.clear();
        self.first = 0;
        if s == Screen::Campaign {
            self.camp_step = 0;
        }
        self.cur = if s == Screen::Quick && self.bottom_active() {
            Cur::Bottom
        } else if s == Screen::Campaign {
            Cur::Row(self.camp.side as usize)
        } else if !self.rows().is_empty() {
            Cur::Row(0)
        } else if self.bottom_active() {
            Cur::Bottom
        } else {
            Cur::Tab(self.tab_index().unwrap_or(0))
        };
    }

    pub fn camp_back(&mut self) -> bool {
        if self.screen != Screen::Campaign || self.camp_step == 0 {
            return false;
        }
        self.camp_step = 0;
        self.first = 0;
        self.cur = Cur::Row(self.camp.side as usize);
        true
    }

    pub fn toggle_menu(&mut self) {
        if self.guest || self.running.is_some() {
            return;
        }
        if self.screen == Screen::Menu {
            let b = self.back_to;
            self.set_screen(b);
        } else {
            self.set_screen(Screen::Menu);
        }
    }

    pub fn wheel(&mut self, dy: f32) -> bool {
        self.wheel_acc -= dy;
        let steps = (self.wheel_acc / WHEEL_ROW_PX).trunc();
        self.wheel_acc -= steps * WHEEL_ROW_PX;
        if steps == 0.0 {
            return false;
        }
        let max = self.rows().len().saturating_sub(self.visible) as i64;
        let first = (self.first as i64 + steps as i64).clamp(0, max) as usize;
        let moved = first != self.first;
        self.first = first;
        self.free_view = true;
        moved
    }

    pub fn hidden(&self) -> (usize, usize) {
        let n = self.rows().len();
        let end = (self.first + self.visible).min(n);
        (self.first.min(n), n - end)
    }

    pub fn fit(&mut self, visible: usize) {
        self.visible = visible.max(1);
        let n = self.rows().len();
        if self.free_view {
            self.first = self.first.min(n.saturating_sub(self.visible));
            return;
        }
        if self.cur == Cur::Bottom && !self.bottom_active() {
            self.cur = if n == 0 { Cur::Tab(self.tab_index().unwrap_or(0)) } else { Cur::Row(n - 1) };
        }
        if self.cur == Cur::Bottom {
            self.first = n.saturating_sub(self.visible);
            return;
        }
        if let Cur::Row(i) = self.cur {
            let i = i.min(n.saturating_sub(1));
            self.cur = if n == 0 { Cur::Tab(self.tab_index().unwrap_or(0)) } else { Cur::Row(i) };
            if i < self.first {
                self.first = i;
            } else if i >= self.first + self.visible {
                self.first = i + 1 - self.visible;
            }
        }
        self.first = self.first.min(n.saturating_sub(self.visible));
    }

    pub fn point_id(&self) -> Option<String> {
        match self.cur {
            Cur::Tab(t) => Some(format!("tab:{t}")),
            Cur::Row(i) => self.rows().get(i).map(|r| format!("row:{}", r.id)),
            Cur::Bottom => self.bottom().map(|b| format!("btn:{}", b.id)),
        }
    }

    pub fn use_point(&mut self, id: &str) {
        self.free_view = false;
        if let Some(t) = id.strip_prefix("tab:").and_then(|t| t.parse::<usize>().ok()) {
            if let Some(s) = self.tabs().get(t).copied() {
                self.set_screen(s);
            }
        } else if id.starts_with("btn:") {
            if self.bottom().is_some_and(|b| format!("btn:{}", b.id) == id) && self.bottom_active() {
                self.cur = Cur::Bottom;
                self.use_button();
            }
        } else if let Some(r) = id.strip_prefix("row:") {
            if let Some(i) = self.rows().iter().position(|x| x.id == r) {
                self.cur = Cur::Row(i);
                self.use_row(i);
            }
        } else if let Some((d, r)) = id.strip_prefix("dec:").map(|r| (-1, r)).or_else(|| id.strip_prefix("inc:").map(|r| (1, r))) {
            if let Some(i) = self.rows().iter().position(|x| x.id == r) {
                self.cur = Cur::Row(i);
                self.adjust(i, d);
            }
        }
    }

    pub fn nav(&mut self, name: &str) -> bool {
        self.free_view = false;
        let n = self.rows().len();
        let ntabs = self.tabs().len();
        match (name, self.cur) {
            ("up", Cur::Row(0)) if ntabs == 0 => {}
            ("up", Cur::Row(0)) => self.cur = Cur::Tab(self.tab_index().unwrap_or(0)),
            ("up", Cur::Row(i)) => self.cur = Cur::Row(i - 1),
            ("up", Cur::Bottom) => self.cur = if n > 0 { Cur::Row(n - 1) } else { Cur::Tab(self.tab_index().unwrap_or(0)) },
            ("down", Cur::Tab(_)) if n > 0 => self.cur = Cur::Row(0),
            ("down", Cur::Tab(_)) if self.bottom_active() => self.cur = Cur::Bottom,
            ("down", Cur::Row(i)) if i + 1 >= n && self.bottom_active() => self.cur = Cur::Bottom,
            ("down", Cur::Row(i)) => self.cur = Cur::Row((i + 1).min(n - 1)),
            ("left", Cur::Tab(t)) => self.cur = Cur::Tab(t.saturating_sub(1)),
            ("right", Cur::Tab(t)) => self.cur = Cur::Tab((t + 1).min(ntabs - 1)),
            ("left", Cur::Row(i)) => self.adjust(i, -1),
            ("right", Cur::Row(i)) => self.adjust(i, 1),
            ("lt", Cur::Row(i)) => self.cur = Cur::Row(i.saturating_sub(8)),
            ("rt", Cur::Row(i)) => self.cur = Cur::Row((i + 8).min(n.saturating_sub(1))),
            _ => {}
        }
        matches!(name, "up" | "down" | "left" | "right" | "lt" | "rt")
    }

    pub fn adjust(&mut self, i: usize, d: i32) {
        let Some(r) = self.rows().get(i).cloned() else { return };
        if let (Some(c), Some(k)) = (self.controls.as_mut(), r.id.strip_prefix("ctl:").and_then(|k| k.parse::<usize>().ok())) {
            c.adjust(k, d);
            return;
        }
        if r.kind != RowKind::Choice {
            return;
        }
        let step = |cur: usize, n: usize| (cur as i32 + d.signum()).rem_euclid(n as i32) as usize;
        let id = r.id.as_str();
        match id {
            "category" => {
                let fams = self.families();
                let at = fams.iter().position(|f| *f == self.family_now()).unwrap_or(0);
                let to = &fams[step(at, fams.len().max(1))];
                self.quick.mission = self.missions.iter().position(|m| m.family == *to).unwrap_or(0);
            }
            "mission" => {
                let same: Vec<usize> = (0..self.missions.len()).filter(|&k| self.missions[k].family == self.family_now()).collect();
                let at = same.iter().position(|&k| k == self.quick.mission).unwrap_or(0);
                self.quick.mission = same.get(step(at, same.len().max(1))).copied().unwrap_or(0);
            }
            "side" => {
                self.quick.side = step(self.quick.side, 3);
                self.quick.aircraft = 0;
                self.quick.airfield = 0;
            }
            "aircraft" => {
                let n = self.quick_lists().1.len() + 1;
                self.quick.aircraft = step(self.quick.aircraft, n);
            }
            "airfield" => {
                let n = self.quick_lists().2.len() + 1;
                self.quick.airfield = step(self.quick.airfield, n);
            }
            "time" => self.quick.time = step(self.quick.time, data::TIMES.len() + 1),
            "weather" => self.quick.weather = step(self.quick.weather, data::WEATHER.len() + 1),
            "c_role" => {
                self.camp.commander = !self.camp.commander;
                self.store.conf.camp_role = if self.camp.commander { "commander" } else { "pilot" }.into();
                self.save();
            }
            "winsize" => self.cmd = Some(Cmd::WindowSize(d.signum())),
            "joystick" => {
                let jc = self.joy_choices();
                let cur = jc.iter().position(|(p, _)| *p == self.store.conf.joystick).unwrap_or(0);
                self.store.conf.joystick = jc[step(cur, jc.len())].0.clone();
                self.save();
            }
            key if settings::def(key).is_some() => {
                self.store.prefs.step_on(key, d, self.desktop);
                self.save();
            }
            _ => {}
        }
        if id == "mission" || id == "category" {
            self.quick.aircraft = 0;
            self.quick.airfield = 0;
        }
    }

    pub fn refresh_files(&mut self) {
        self.saves = files::saves(&*self.get);
        self.replays = files::replays(&*self.get);
        self.game_replays = files::game_replays(&*self.get);
        if let Some(p) = files::folders(&*self.get, "VIDEOS").into_iter().next().and_then(|v| v.parent().map(|p| p.to_path_buf())) {
            self.store.adopt_game_choices(&p);
        }
    }

    pub fn recordings_line(&self) -> String {
        let (dir, n, bytes) = files::recordings_room(&*self.get);
        let mb = (bytes as f64 / 1048576.0).round() as u64;
        let rec = if self.store.prefs.get(settings::RECORD_FLIGHTS) == "off" { "Recording is off (Settings)" } else { "Every flight is recorded" };
        format!("{rec}. The recordings are in {}: {n} files, {mb} MB of about 2048 MB; the oldest flights go first.", dir.display())
    }

    pub(crate) fn save(&mut self) {
        if !self.store.save() {
            self.note = format!("The settings could not be saved in {}", self.store.dir.display());
        }
    }

    fn joy(&self) -> &str {
        joy_or_automatic(&self.store.conf.joystick, |p| match iq_pad::sdl::num_of(p) { Some(n) => iq_pad::sdl::hub().is_some_and(|h| h.attached(n)), None => std::path::Path::new(p).exists() })
    }

    pub fn use_row(&mut self, i: usize) {
        let Some(r) = self.rows().get(i).cloned() else { return };
        self.note.clear();
        if let (Some(c), Some(k)) = (self.controls.as_mut(), r.id.strip_prefix("ctl:").and_then(|k| k.parse::<usize>().ok())) {
            c.act(k);
            return;
        }
        if r.id == "ctl_wizard" || r.id == "ctl_assign" {
            let mut c = crate::controls::open(&self.store.dir);
            if r.id == "ctl_wizard" {
                c.wizard();
            }
            self.set_screen(Screen::Controls);
            self.controls = Some(c);
            self.controls_return = None;
            self.cur = Cur::Row(0);
            return;
        }
        match r.kind {
            RowKind::Choice => return self.adjust(i, 1),
            RowKind::Text => {
                self.editing = Some(r.id);
                return;
            }
            RowKind::Action => {}
        }
        let id = r.id.as_str();
        match id {
            "c_raf" | "c_lw" => {
                self.camp.side = u8::from(id == "c_lw");
                self.camp_step = 1;
                self.first = 0;
                self.cur = Cur::Row(self.camp.phase as usize);
            }
            "stop" => self.cmd = Some(Cmd::Stop),
            "reset" => {
                self.store.prefs = settings::Prefs::default();
                self.save();
                self.note = "The settings are back to their defaults.".into();
            }
            "card" => self.card_open = true,
            "zoom_up" => self.cmd = Some(Cmd::Zoom(1)),
            "zoom_down" => self.cmd = Some(Cmd::Zoom(-1)),
            "zoom_zero" => self.cmd = Some(Cmd::Zoom(0)),
            "full" => self.cmd = Some(Cmd::FullScreen),
            "leave" => self.cmd = Some(Cmd::Quit),
            _ => {
                if let Some(k) = id.strip_prefix("c_period:").and_then(|k| k.parse::<u8>().ok()) {
                    self.camp.phase = k.min(3);
                    self.start_campaign();
                } else if let Some(s) = id.strip_prefix("go:").and_then(|n| TABS.iter().find(|t| t.title() == n)) {
                    self.set_screen(*s);
                } else if let Some(k) = id.strip_prefix("save:").and_then(|k| k.parse::<usize>().ok()) {
                    if k < self.saves.len() {
                        self.save_sel = k;
                    }
                } else if let Some(k) = id.strip_prefix("cam:").and_then(|k| k.parse::<usize>().ok()) {
                    let Some((n, _)) = self.game_replays.get(k).cloned() else { return };
                    let mut e = env::replay_env(&n, &Store::prefs_path(&self.store.dir), self.joy());
                    env::push_display(&mut e, &self.store.prefs);
                    self.cmd = Some(Cmd::Start(Launch { what: format!("replay {n}"), env: e, plan: false }));
                } else if let Some(k) = id.strip_prefix("replay:").and_then(|k| k.parse::<usize>().ok()) {
                    let Some((_, path)) = self.replays.get(k) else { return };
                    match &self.viewer {
                        Some(v) => {
                            let (args, env) = files::viewer_command(v, path, &|k| std::env::var(k).ok());
                            self.cmd = Some(Cmd::Spawn { program: v.clone(), args, env });
                        }
                        None => self.note = "No Replay Lab viewer is installed here: the list is only for reading.".into(),
                    }
                }
            }
        }
    }

    pub fn use_button(&mut self) {
        let Some(b) = self.bottom().filter(|b| b.enabled) else { return };
        self.note.clear();
        let prefs = Store::prefs_path(&self.store.dir);
        match b.id {
            "start" => {
                self.save();
                let mut e = env::with_common(env::quick_env(&self.quick, &self.missions), &prefs, self.joy());
                env::push_display(&mut e, &self.store.prefs);
                self.cmd = Some(Cmd::Start(Launch { what: "quick mission".into(), env: e, plan: false }));
            }
            "load" => {
                if let Some(f) = self.saves.get(self.save_sel.min(self.saves.len().saturating_sub(1))) {
                    let mut e = env::load_env(&f.name, &prefs, self.joy());
                    env::push_display(&mut e, &self.store.prefs);
                    if !self.hooks {
                        self.note = "Loads through the engine's load screen until the BoB start hooks arrive.".into();
                    }
                    self.cmd = Some(Cmd::Start(Launch { what: format!("load {}", f.name), env: e, plan: false }));
                }
            }
            _ => {}
        }
    }

    pub fn start_campaign(&mut self) {
        self.note.clear();
        self.save();
        let prefs = Store::prefs_path(&self.store.dir);
        let mut e = env::campaign_env(&self.camp, &prefs, self.joy());
        env::push_display(&mut e, &self.store.prefs);
        if !self.hooks {
            self.note = "This BoB does not have the campaign start yet; the game opens at its own menus.".into();
        }
        self.cmd = Some(Cmd::Start(Launch { what: "campaign".into(), env: e, plan: false }));
    }

    pub fn type_char(&mut self, c: char) {
        if c.is_control() {
            return;
        }
        if let Some(t) = self.text_mut() {
            if t.chars().count() < 24 {
                t.push(c);
            }
        }
    }

    pub fn backspace(&mut self) {
        if self.controls.is_some() {
            if let Cur::Row(i) = self.cur {
                if let Some(k) = self.rows().get(i).and_then(|r| r.id.strip_prefix("ctl:").and_then(|k| k.parse::<usize>().ok())) {
                    if let Some(c) = self.controls.as_mut() { c.clear(k); }
                }
            }
            return;
        }
        if let Some(t) = self.text_mut() {
            t.pop();
        }
    }

    fn text_mut(&mut self) -> Option<&mut String> {
        match self.editing.as_deref()? {
            "c_pilot" => Some(&mut self.camp.pilot),
            "c_name" => Some(&mut self.camp.name),
            _ => None,
        }
    }

    pub fn finish_edit(&mut self) {
        if self.editing.take().as_deref() == Some("c_pilot") {
            self.store.conf.pilot_name = self.camp.pilot.trim().to_string();
            self.save();
        }
    }

    pub fn controls_back(&mut self) -> bool {
        if self.screen != Screen::Controls {
            return false;
        }
        if !self.controls.as_mut().is_some_and(|c| c.escape()) {
            let said = self.controls.as_mut().and_then(|c| c.save_changes().map(|_| c.panel.msg.clone()));
            let back = self.controls_return.take().unwrap_or(Screen::Settings);
            self.set_screen(back);
            if let Some(msg) = said {
                self.note = msg;
            }
        }
        true
    }

    pub fn game_started(&mut self, what: &str) {
        let back = match &self.running {
            Some(r) => r.back,
            None => self.screen,
        };
        let note = std::mem::take(&mut self.note);
        self.running = Some(Run { what: what.to_string(), back, stopping: false });
        self.set_screen(Screen::Running);
        self.note = note;
    }

    pub fn stop_asked(&mut self) -> bool {
        match &mut self.running {
            Some(r) if !r.stopping => {
                r.stopping = true;
                self.note = "Stopping the game...".into();
                true
            }
            _ => false,
        }
    }

    pub fn game_ended(&mut self, end: GameEnd) -> Option<i32> {
        let r = self.running.take()?;
        let (note, exit) = match end {
            GameEnd::Refused(m) => (m, None),
            GameEnd::Ended { .. } if r.stopping => ("The game was stopped.".to_string(), None),
            GameEnd::Ended { back: true, .. } => ("The game ended.".to_string(), None),
            GameEnd::Ended { code: bob::NO_SCREENS, .. } => ("The game ended because its screens window could not be shown or stopped answering. Start the game again.".to_string(), None),
            GameEnd::Ended { code, back: false } if cfg!(unix) && (129..160).contains(&code) => {
                (format!("The game stopped with an error (exit code {code}: signal {}{}). Its messages are in the flight log.", code - 128, bob::signal_name(code - 128)), None)
            }
            GameEnd::Ended { code, back: false } if code != 0 => (format!("The game stopped with an error (exit code {code})."), None),
            GameEnd::Ended { code, back: false } => (String::new(), Some(code)),
        };
        self.refresh_files();
        self.set_screen(r.back);
        self.note = note;
        exit
    }

    pub fn info(&self) -> String {
        if self.screen == Screen::Running {
            let base = "This window comes back when the game ends; closing it only hides it until then.";
            return if self.note.is_empty() { base.into() } else { format!("{} {base}", self.note) };
        }
        if !self.note.is_empty() {
            return self.note.clone();
        }
        let first = |d: Vec<PathBuf>| d.first().map(|p| p.display().to_string()).unwrap_or_default();
        match self.screen {
            Screen::Quick if self.missions.get(self.quick.mission).is_some_and(|m| m.idx == QUICK_DEFAULT) && self.quick.side != 2 => {
                "One on One: your Spitfire against a Bf 109 over the cliffs of Dover. Enter flies; left and right change a value.".into()
            }
            Screen::Quick => "Left and right change a value; the button below (or F) flies. The game opens in the cockpit.".into(),
            Screen::Campaign if !self.hooks => "Needs the BoB campaign hooks: this BoB does not have them yet.".into(),
            Screen::Campaign if self.camp_step == 0 => "Step 1 of 2: your side. Enter takes it.".into(),
            Screen::Campaign => format!(
                "Step 2 of 2: the period, flying for the {}. Enter starts the campaign: {} Esc: back to the side.",
                if self.camp.side == 1 { "Luftwaffe" } else { "RAF" },
                if self.camp.commander { "you set the day's missions, then speed up the map and Fly." } else { "the computer sets the missions; speed up the map and Fly." }
            ),
            Screen::Load if self.saves.is_empty() => format!("No saved games found in {}", first(files::folders(&*self.get, "SAVEGAME"))),
            Screen::Load => "Enter chooses a saved game, the button below loads it: .BSR is the RAF, .BSL the Luftwaffe.".into(),
            Screen::Replay if self.replays.is_empty() && self.game_replays.is_empty() => format!("No recordings yet. {}", self.recordings_line()),
            Screen::Replay if self.viewer.is_none() && self.replays.is_empty() => format!("Enter plays the replay in the game: P starts it, Esc ends it. {}", self.recordings_line()),
            Screen::Replay if self.viewer.is_none() => format!("No Replay Lab viewer is installed here: only the \"in the game\" rows open. {}", self.recordings_line()),
            Screen::Replay => format!("Enter opens it (Replay Lab, or in the game: P starts, Esc ends). {}", self.recordings_line()),
            Screen::Settings => format!("Saved for {} in {}", bob::TITLE, self.store.dir.display()),
            Screen::Menu => "Choose a screen, or leave.".into(),
            Screen::Seat => "This copy is a guest's: the host's settings are not here.".into(),
            Screen::Running => String::new(),
            Screen::Controls => {
                let note = self.controls.as_ref().map(|c| c.rows().into_iter().filter(|r| r.id == iq_pad::bind::RowId::Note || (r.heading && r.label.chars().count() > 40)).map(|r| r.label).collect::<Vec<_>>().join("  ")).unwrap_or_default();
                let (hint, clear) = if self.pad_hints {
                    ("A: use \u{b7} D-pad left / right: from the list \u{b7} X: clear \u{b7} B: stop, back", "X: clear.")
                } else {
                    ("Enter: use \u{b7} Left / Right: from the list \u{b7} Backspace: clear \u{b7} Esc: stop, back", "Backspace: clear.")
                };
                if note.is_empty() { hint.into() } else { format!("{note}  {clear}") }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAct {
    Press(&'static str),
    Letter(char),
    Alt(char),
    Zoom(i32),
    Char(char),
    Backspace,
    Card,
    Ignore,
}

pub const WHEEL_ROW_PX: f32 = 20.0;

pub fn translate(text: &str, ctrl: bool, alt: bool, editing: bool) -> KeyAct {
    use slint::platform::Key;
    let is = |k: Key| text == String::from(char::from(k));
    if ctrl && !alt {
        return match text {
            "+" | "=" => KeyAct::Zoom(1),
            "-" | "_" => KeyAct::Zoom(-1),
            "0" => KeyAct::Zoom(0),
            _ => KeyAct::Ignore,
        };
    }
    if is(Key::F1) {
        return KeyAct::Card;
    }
    if alt {
        return text.chars().next().filter(|c| c.is_alphanumeric()).map_or(KeyAct::Ignore, KeyAct::Alt);
    }
    if editing {
        return if is(Key::Return) || text == "\r" { KeyAct::Press("a") } else if is(Key::Escape) { KeyAct::Press("b") } else if is(Key::Backspace) { KeyAct::Backspace } else {
            text.chars().next().filter(|c| !c.is_control() && text.chars().count() == 1).map_or(KeyAct::Ignore, KeyAct::Char)
        };
    }
    if is(Key::UpArrow) { KeyAct::Press("up") }
    else if is(Key::DownArrow) { KeyAct::Press("down") }
    else if is(Key::LeftArrow) { KeyAct::Press("left") }
    else if is(Key::RightArrow) { KeyAct::Press("right") }
    else if is(Key::PageUp) { KeyAct::Press("lt") }
    else if is(Key::PageDown) { KeyAct::Press("rt") }
    else if is(Key::Return) || text == "\r" || text == " " { KeyAct::Press("a") }
    else if is(Key::Escape) { KeyAct::Press("b") }
    else if is(Key::Backspace) || is(Key::Delete) { KeyAct::Backspace }
    else if is(Key::Tab) { KeyAct::Press("rb") }
    else if is(Key::Backtab) { KeyAct::Press("lb") }
    else { text.chars().next().filter(|c| c.is_alphanumeric() && text.chars().count() == 1).map_or(KeyAct::Ignore, KeyAct::Letter) }
}

fn joy_or_automatic(joy: &str, present: impl Fn(&str) -> bool) -> &str {
    if (joy.starts_with('/') || joy.starts_with("sdl:")) && !present(joy) { "" } else { joy }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with(extra: &[(&str, String)]) -> State {
        let pairs: Vec<(String, String)> = extra.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
        State::new(Box::new(move |k| pairs.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone())), false, None)
    }

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bobl_model_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn quiet(tag: &str) -> (State, PathBuf) {
        let x = scratch(tag);
        let xs = x.to_string_lossy().to_string();
        let s = state_with(&[("XDG_CONFIG_HOME", xs.clone()), ("HOME", xs.clone()), ("BOB_PLAYER_DIR", format!("{xs}/player")), ("BOB_DRIVE_C", format!("{xs}/c"))]);
        (s, x)
    }

    #[test]
    fn alt_letters_of_the_screens_and_of_each_screens_rows_are_unique() {
        let (s, x) = quiet("alt");
        let bar = s.bar();
        let head: Vec<char> = bar.iter().map(|m| mnemonic_parts(&m.text).1.chars().next().unwrap().to_ascii_lowercase()).collect();
        let mut u = head.clone();
        u.sort();
        u.dedup();
        assert_eq!(u.len(), head.len(), "{head:?}");
        for m in &bar {
            let l: Vec<char> = m.submenu.iter().flatten().map(|n| mnemonic_parts(&n.text).1.chars().next().expect(&n.text).to_ascii_lowercase()).collect();
            let mut u = l.clone();
            u.sort();
            u.dedup();
            assert_eq!(u.len(), l.len(), "{}: {l:?}", m.text);
        }
        assert!(s.bottom_for(Screen::Campaign).is_none());
        for (scr, id, letter) in [(Screen::Quick, "start", 'f'), (Screen::Load, "load", 'l')] {
            let b = s.bottom_for(scr).unwrap();
            assert_eq!((b.id, b.key), (id, letter));
            let t = s.tabs().iter().position(|t| *t == scr).unwrap();
            let last = bar[t].submenu.iter().flatten().last().unwrap();
            assert_eq!(mnemonic_parts(&last.text).1.to_ascii_lowercase(), letter.to_string(), "{}", last.text);
        }
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn alt_letter_opens_a_screen_and_a_letter_runs_a_row() {
        let (mut s, x) = quiet("altuse");
        assert!(s.alt_letter('s') && s.screen == Screen::Settings);
        assert!(s.alt_letter('Q') && s.screen == Screen::Quick);
        let (_, rows) = s.marks();
        let weather = s.rows().iter().position(|r| r.id == "weather").unwrap();
        let c = rows[weather].1.chars().next().unwrap();
        assert!(s.letter(c));
        assert_eq!(s.quick.weather, 1, "a choice steps on");
        assert_eq!(rows[s.rows().len()].1, "F", "Fly the mission is the last item, with F");
        assert!(s.letter('f'));
        assert!(matches!(s.cmd, Some(Cmd::Start(_))));
        assert!(!s.alt_letter('z'));
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_game_window_size_row_offers_what_fits_and_reaches_the_games_settings_file() {
        let (mut s, x) = quiet("gamesize");
        s.desktop = Some((1920, 1080));
        s.set_screen(Screen::Settings);
        let rows = s.rows();
        let label = |id: &str| rows.iter().find(|r| r.id == id).map(|r| (r.label.clone(), r.value.clone()));
        assert_eq!(label(settings::GAME_SIZE), Some(("Game window size (the flight)".to_string(), "Desktop size (full screen)".to_string())));
        assert_eq!(label("winsize").unwrap().0, "Launcher window size (F11: full screen)");
        assert!(label("full").is_none(), "full screen: F11 and the menu's row");
        let i = rows.iter().position(|r| r.id == settings::GAME_SIZE).unwrap();
        let mut seen = vec![];
        for _ in 0..6 {
            s.adjust(i, 1);
            seen.push(s.store.prefs.get(settings::GAME_SIZE).to_string());
        }
        assert_eq!(seen, ["1280x720", "1366x768", "1600x900", "1920x1080", "desktop", "1280x720"]);
        s.adjust(i, 1);
        let f = std::fs::read_to_string(Store::prefs_path(&s.store.dir)).unwrap();
        assert!(f.contains("gfx_resolution=1366x768\n"), "{f}");
        s.set_screen(Screen::Quick);
        s.use_button();
        let Some(Cmd::Start(l)) = s.cmd.clone() else { panic!("no start") };
        let prefs = l.env.iter().find(|(k, _)| k == "BOB_PREFS").map(|(_, v)| v.clone()).unwrap();
        assert!(std::fs::read_to_string(prefs).unwrap().contains("gfx_resolution=1366x768\n"));
        s.store.prefs.0.insert(settings::GAME_SIZE.into(), "2560x1440".into());
        s.set_screen(Screen::Settings);
        let v = s.rows().iter().find(|r| r.id == settings::GAME_SIZE).unwrap().value.clone();
        assert_eq!(v, "2560 x 1440 (larger than this display: the game uses the desktop size)");
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn quick_start_builds_the_boot_and_qm_environment() {
        let (mut s, x) = quiet("quick");
        s.quick = Quick { mission: 12, side: 2, aircraft: 2, airfield: 0, time: 1, weather: 2 };
        assert!(s.rows().iter().all(|r| r.id != "start"), "the start is a button, not a row");
        s.use_button();
        let Some(Cmd::Start(l)) = s.cmd.clone() else { panic!("no start") };
        let g = |k: &str| l.env.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str());
        assert_eq!((g("BOB_START"), g("BOB_QM_INDEX"), g("BOB_QM_SIDE"), g("BOB_QM_ACTYPE")), (Some("quick"), Some("12"), Some("1"), Some("7")));
        assert_eq!((g("BOB_QM_TIME"), g("BOB_QM_WEATHER"), g("BOB_QM_TARGET")), (Some("0"), Some("1"), None));
        assert!(!l.plan);
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn campaign_start_builds_the_hook_environment_and_says_it_needs_them() {
        let (mut s, x) = quiet("camp");
        s.set_screen(Screen::Campaign);
        assert!(!s.info().contains("Needs the BoB campaign hooks"), "BoB has the hooks now");
        s.camp = Campaign { side: 0, commander: true, phase: 0, pilot: "Hans".into(), name: "Adler".into() };
        let lw = s.rows().iter().position(|r| r.id == "c_lw").unwrap();
        s.use_row(lw);
        assert!(s.cmd.is_none() && s.camp.side == 1 && s.camp_step == 1);
        s.use_point("row:c_period:3");
        let Some(Cmd::Start(l)) = s.cmd.clone() else { panic!() };
        let g = |k: &str| l.env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        assert_eq!(g("BOB_START").as_deref(), Some("campaign"));
        assert_eq!(g("BOB_ROLE").as_deref(), Some("commander"));
        assert_eq!(g("BOB_CAMP_PHASE").as_deref(), Some("3"));
        assert!(g("BOB_PREFS").unwrap().ends_with("sgw/bob_launcher/bob_prefs.ini"));
        assert!(Store::prefs_path(&s.store.dir).is_file(), "the settings file is written before the start");
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_campaign_is_two_steps_side_then_period() {
        let (mut s, x) = quiet("steps");
        s.set_screen(Screen::Campaign);
        let ids = |s: &State| s.rows().into_iter().map(|r| r.id).collect::<Vec<_>>();
        assert_eq!(ids(&s), ["c_raf", "c_lw"]);
        assert_eq!((s.cur, s.info().starts_with("Step 1 of 2")), (Cur::Row(0), true));
        s.nav("down");
        s.use_row(1);
        assert_eq!(ids(&s), ["c_period:0", "c_period:1", "c_period:2", "c_period:3"]);
        assert_eq!(s.rows()[2].label, "Critical Period");
        assert!(s.rows()[0].value.starts_with("10 July - 11 August 1940"), "{}", s.rows()[0].value);
        assert!(s.info().starts_with("Step 2 of 2: the period, flying for the Luftwaffe"), "{}", s.info());
        assert!(s.camp_back() && s.camp_step == 0 && s.cur == Cur::Row(1), "Esc: back to the side, on the side taken");
        assert!(!s.camp_back());
        s.set_screen(Screen::Settings);
        let i = s.rows().iter().position(|r| r.id == "diff_tactical_range").unwrap();
        s.use_row(i);
        assert_eq!(s.store.prefs.get("diff_tactical_range"), "on");
        let role = s.rows().iter().position(|r| r.id == "c_role").unwrap();
        assert_eq!(s.rows()[role].value, "You: you set the missions (Commander)");
        s.use_row(role);
        assert_eq!((s.camp.commander, Store::load(&s.store.dir).conf.camp_role.as_str()), (false, "pilot"));
        let s2 = State::new(Box::new({ let xs = x.to_string_lossy().to_string(); move |k: &str| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), _ => None } }), false, None);
        assert!(!s2.camp.commander, "kept");
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn a_kept_flight_shows_on_the_replay_tab_both_ways_with_the_folder_and_its_size() {
        let (mut s, x) = quiet("kept");
        s.set_screen(Screen::Replay);
        assert!(s.info().starts_with("No recordings yet. Every flight is recorded. The recordings are in "), "{}", s.info());
        std::fs::create_dir_all(x.join("player/VIDEOS")).unwrap();
        std::fs::write(x.join("player/VIDEOS/2026-12-11 1549 Campaign 10 Jul Hurricane.cam"), vec![0u8; 2 << 20]).unwrap();
        std::fs::write(x.join("player/VIDEOS/2026-12-11 1549 Campaign 10 Jul Hurricane.acmi"), vec![0u8; 1 << 20]).unwrap();
        s.set_screen(Screen::Quick);
        s.set_screen(Screen::Replay);
        let rows: Vec<(String, String)> = s.rows().into_iter().map(|r| (r.label, r.value)).collect();
        assert!(rows.contains(&("2026-12-11 1549 Campaign 10 Jul Hurricane.acmi".into(), "Replay Lab".into())), "{rows:?}");
        assert!(rows.contains(&("2026-12-11 1549 Campaign 10 Jul Hurricane.cam".into(), "in the game".into())), "{rows:?}");
        let i = s.info();
        assert!(i.contains(&format!("The recordings are in {}: 2 files, 3 MB of about 2048 MB", x.join("player/VIDEOS").display())), "{i}");
        std::thread::sleep(std::time::Duration::from_millis(1100));
        std::fs::write(x.join("player/recording.cfg"), "replaylab_window=on\nrecord_flights=off\n").unwrap();
        s.set_screen(Screen::Quick);
        s.set_screen(Screen::Replay);
        assert!(s.info().contains("Recording is off (Settings)"), "{}", s.info());
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_replay_screen_plays_a_games_own_replay_in_the_game() {
        let (mut s0, x) = quiet("cam");
        std::fs::create_dir_all(x.join("player/VIDEOS")).unwrap();
        std::fs::write(x.join("player/VIDEOS/Raid.cam"), "r").unwrap();
        s0.replays = vec![];
        s0.game_replays = files::game_replays(&*s0.get);
        s0.set_screen(Screen::Replay);
        let rows = s0.rows();
        let k = rows.iter().position(|r| r.label == "Raid.cam").unwrap();
        assert_eq!(rows[k].value, "in the game");
        s0.use_row(k);
        let Some(Cmd::Start(l)) = s0.cmd.clone() else { panic!("no start") };
        assert!(l.env.contains(&("BOB_START".to_string(), "replay".to_string())));
        assert!(l.env.contains(&("BOB_REPLAY_FILE".to_string(), "Raid.cam".to_string())));
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_load_screen_lists_the_saves_and_starts_one() {
        let (mut s0, x) = quiet("load");
        std::fs::create_dir_all(x.join("player/SAVEGAME")).unwrap();
        std::fs::write(x.join("player/SAVEGAME/Kenley.BSR"), "s").unwrap();
        std::fs::write(x.join("player/SAVEGAME/Adler.BSL"), "s").unwrap();
        s0.saves = files::saves(&*s0.get);
        s0.set_screen(Screen::Load);
        let rows = s0.rows();
        assert_eq!(rows.len(), 2);
        let k = rows.iter().position(|r| r.label == "Kenley.BSR").unwrap();
        assert_eq!(rows[k].value, "RAF");
        assert!(rows[k].chosen || rows.iter().any(|r| r.chosen), "one save is chosen by default");
        assert!(s0.rows()[0].chosen, "the first save is the default");
        s0.use_row(k);
        assert!(s0.cmd.is_none(), "a row only chooses");
        assert!(s0.rows()[k].chosen && s0.rows().iter().filter(|r| r.chosen).count() == 1);
        s0.use_button();
        let Some(Cmd::Start(l)) = s0.cmd.clone() else { panic!() };
        assert!(l.env.contains(&("BOB_SAVE_NAME".to_string(), "Kenley.BSR".to_string())));
        assert!(l.env.contains(&("BOB_START".to_string(), "load".to_string())));
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_dpad_moves_the_cursor_and_scrolls_a_long_list() {
        let (mut s, x) = quiet("nav");
        assert_eq!(s.cur, Cur::Bottom);
        s.cur = Cur::Row(0);
        s.fit(4);
        assert_eq!(s.cur, Cur::Row(0));
        for _ in 0..6 {
            s.nav("down");
            s.fit(4);
        }
        assert_eq!(s.cur, Cur::Row(6));
        assert_eq!(s.first, 3, "the list scrolled to keep row 6 on show");
        for _ in 0..7 {
            s.nav("up");
            s.fit(4);
        }
        assert_eq!(s.cur, Cur::Tab(0));
        s.nav("right");
        assert_eq!(s.point_id().as_deref(), Some("tab:1"));
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn a_guest_has_no_settings_only_the_seat_things() {
        let g = State::new(Box::new(|_| None), true, None);
        assert_eq!(g.tabs(), vec![Screen::Seat]);
        assert_eq!(g.screen, Screen::Seat);
        let ids: Vec<String> = g.rows().into_iter().map(|r| r.id).collect();
        assert_eq!(ids, ["card", "zoom_up", "zoom_down", "zoom_zero", "full", "leave"]);
        let bar = g.bar();
        assert_eq!(bar.len(), 1);
        let mut g = g;
        g.toggle_menu();
        assert_eq!(g.screen, Screen::Seat, "Start never opens the host's menu");
        g.alt_letter('s');
        assert_eq!(g.screen, Screen::Seat);
    }

    #[test]
    fn keys_translate_to_the_same_presses_as_the_pad() {
        use slint::platform::Key;
        let k = |k: Key| String::from(char::from(k));
        assert_eq!(translate(&k(Key::DownArrow), false, false, false), KeyAct::Press("down"));
        assert_eq!(translate("\n", false, false, false), KeyAct::Press("a"));
        assert_eq!(translate(&k(Key::Escape), false, false, false), KeyAct::Press("b"));
        assert_eq!(translate("c", false, true, false), KeyAct::Alt('c'));
        assert_eq!(translate("+", true, false, false), KeyAct::Zoom(1));
        assert_eq!(translate("q", false, false, false), KeyAct::Letter('q'));
        assert_eq!(translate("q", false, false, true), KeyAct::Char('q'));
        assert_eq!(translate(&k(Key::F1), false, false, false), KeyAct::Card);
    }

    #[test]
    fn a_plan_for_a_hosted_game_has_no_multiplayer_screen_and_starts_with_the_plan() {
        let (q, x) = quiet("mphost");
        let plan = Plan::from_json(r#"{"game":"bob","mode":"host","seats":[],"address":"","port":0,"password":"","name":"Ann","extra":[]}"#).unwrap();
        let s = State::new(q.get, false, Some(plan));
        assert_eq!(s.screen, Screen::Quick);
        assert!(s.tabs().iter().all(|t| t.title() != "Multiplayer"), "{:?}", s.tabs());
        assert_eq!(Screen::from_name("multiplayer"), None);
        assert!(s.bar().iter().all(|m| !m.text.contains("ultiplayer")), "no Alt+M screen");
        assert_eq!(joy_or_automatic("/dev/input/js1", |_| true), "/dev/input/js1");
        assert_eq!(joy_or_automatic("/dev/input/js1", |_| false), "");
        assert_eq!(joy_or_automatic("none", |_| false), "none");
        assert_eq!(joy_or_automatic("", |_| false), "");
        let mut l = s.mp_launch();
        assert!(l.env.iter().any(|e| e.0 == "BOB_AIDS_FILE" && e.1.ends_with(".sock.aids")), "{:?}", l.env);
        l.env.retain(|e| e.0 != "BOB_AIDS_FILE" && e.0 != env::BOB_LIVE_REPLAYLAB && e.0 != "BOB_RECORD_FLIGHTS");
        let env: Vec<(String, String)> = [("BOB_MP_GAME", format!("quick:{}", bob::MP_QUICK_DEFAULT)), ("BOB_MP_SIDE", "raf".into())].iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
        assert_eq!(l, Launch { what: "multiplayer".into(), env, plan: true });
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_lobbys_name_is_the_pilots_until_one_is_typed() {
        let (q, x) = quiet("lobbyname");
        let plan = Plan::from_json(r#"{"game":"bob","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann"}],"address":"","port":0,"password":"","name":"Ann","extra":[]}"#).unwrap();
        let s = State::new(q.get, false, Some(plan));
        assert_eq!(s.camp.pilot, "Ann");
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn each_pilot_here_has_a_side_of_his_own() {
        let (q, x) = quiet("mpsides");
        let plan = Plan::from_json(r#"{"game":"bob","mode":"host","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann"},{"index":1,"kind":"here","device":"/dev/input/js0","screen":1,"name":"Bob"},{"index":2,"kind":"net","name":""}],"address":"","port":0,"password":"","name":"Ann","extra":[]}"#).unwrap();
        let mut s = State::new(q.get, false, Some(plan));
        s.store.conf.mp_game = "quick:28".into();
        assert_eq!(s.mp_others_here(), ["Bob"]);
        assert_eq!(s.mp_side_of(0), 0, "the other pilot starts on this computer's side");
        s.store.conf.mp_sides = "luftwaffe".into();
        s.save();
        let l = s.mp_launch();
        assert!(l.env.contains(&("BOB_MP_SIDE".into(), "raf".into())) && l.env.contains(&("BOB_MP_SIDE_2".into(), "luftwaffe".into())), "{:?}", l.env);
        assert_eq!(bob::copy_side(&l.env, 2), Some(("BOB_MP_SIDE".into(), "luftwaffe".into())));
        assert_eq!(bob::copy_side(&l.env, 3), Some(("BOB_MP_SIDE".into(), "raf".into())), "no own side: the first copy's");
        let s2 = State::new(Box::new({ let xs = x.to_string_lossy().to_string(); move |k: &str| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), _ => None } }), false, s.plan.clone());
        assert_eq!(s2.mp_side_of(0), 1);
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_hosts_rule_turns_the_live_replay_lab_window_off() {
        let (q, x) = quiet("mplivelab");
        let plan = Plan::from_json(r#"{"game":"bob","mode":"host","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann"},{"index":1,"kind":"net","name":""}],"address":"","port":0,"password":"","name":"Ann","extra":[]}"#).unwrap();
        let mut s = State::new(q.get, false, Some(plan));
        s.store.prefs.0.insert(settings::LIVE_REPLAYLAB.into(), "on".into());
        let lab = |s: &State| s.mp_launch().env.iter().filter(|(k, _)| k == env::BOB_LIVE_REPLAYLAB).map(|(_, v)| v.clone()).collect::<Vec<_>>();
        assert_eq!(lab(&s), ["1"]);
        assert!(s.mp_live_lab_on());
        s.aids_off = true;
        assert_eq!(lab(&s), ["0"], "one value, off");
        assert!(!s.mp_live_lab_on());
        assert!(s.mp_settings().iter().any(|l| l.contains("no live Replay Lab window")), "{:?}", s.mp_settings());
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn one_on_one_and_the_training_flights_set_the_other_pilots_sides() {
        let (q, x) = quiet("mprule");
        let two = Plan::from_json(r#"{"game":"bob","mode":"host","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann"},{"index":1,"kind":"here","device":"/dev/input/js0","screen":1,"name":"Bob"}],"address":"","port":0,"password":"","name":"Ann","extra":[]}"#).unwrap();
        let mut s = State::new(q.get, false, Some(two));
        s.store.conf.mp_game = "quick:12".into();
        assert_eq!((s.mp_pilots_planned(), s.mp_game()), (2, bob::MpGame::Quick(12)));
        assert_eq!(s.mp_rule(), bob::MpSideRule::Opposite);
        assert_eq!(s.mp_side_flown_of(0), Some(1), "One on One: the other side");
        let l = s.mp_launch();
        assert!(l.env.contains(&("BOB_MP_GAME".into(), "quick:12".into())) && l.env.contains(&("BOB_MP_SIDE".into(), "raf".into())), "{:?}", l.env);
        assert!(l.env.contains(&("BOB_MP_SIDE_2".into(), "luftwaffe".into())), "{:?}", l.env);
        assert!(s.mp_settings().iter().any(|l| l.contains("the other pilot flies for the Luftwaffe")), "{:?}", s.mp_settings());
        s.store.conf.mp_side = "luftwaffe".into();
        assert_eq!(s.mp_side_flown_of(0), Some(0));
        s.store.conf.mp_game = "quick:7".into();
        assert_eq!(s.mp_side_flown_of(0), Some(1));
        let three = Plan::from_json(r#"{"game":"bob","mode":"host","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann"},{"index":1,"kind":"net","name":""},{"index":2,"kind":"net","name":""}],"address":"","port":0,"password":"","name":"Ann","extra":[]}"#).unwrap();
        let mut t = State::new(Box::new(|_| None), false, Some(three));
        t.store.conf.mp_game = "quick:12".into();
        assert_eq!((t.mp_pilots_planned(), t.mp_game()), (3, bob::MpGame::Quick(bob::MP_QUICK_DEFAULT)));
        assert!(!t.mp_game_fits(bob::MpGame::Quick(12)) && t.mp_game_fits(bob::MpGame::Quick(13)) && t.mp_game_fits(bob::MpGame::Campaign(0)));
        t.store.conf.mp_game = "quick:13".into();
        assert_eq!(t.mp_rule(), bob::MpSideRule::Any);
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_host_chooses_the_game_and_side_and_a_joiner_its_side() {
        let (q, x) = quiet("mpgame");
        let plan = Plan::from_json(r#"{"game":"bob","mode":"host","seats":[],"address":"","port":0,"password":"","name":"Ann","extra":[]}"#).unwrap();
        let mut s = State::new(q.get, false, Some(plan));
        assert_eq!(s.mp_game(), bob::MpGame::Quick(bob::MP_QUICK_DEFAULT), "SUNMP-1221: the many-on-many mission first");
        s.store.conf.mp_game = "campaign:2".into();
        s.store.conf.mp_side = "luftwaffe".into();
        s.save();
        let lines = s.mp_settings();
        assert!(lines.iter().any(|l| l == "Campaign, flown together: Critical Period phase"), "{lines:?}");
        assert!(lines.iter().any(|l| l == "The host flies for the Luftwaffe"), "{lines:?}");
        let l = s.mp_launch();
        assert!(l.env.contains(&("BOB_MP_GAME".into(), "campaign:2".into())) && l.env.contains(&("BOB_MP_SIDE".into(), "luftwaffe".into())), "{:?}", l.env);
        assert!(l.env.contains(&("BOB_CAMP_AUTOSCRAMBLE".into(), "1".into())), "PO 12-15: no intercept question per raid: {:?}", l.env);
        let s2 = State::new(Box::new({ let xs = x.to_string_lossy().to_string(); move |k: &str| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), _ => None } }), false, None);
        assert_eq!((s2.mp_game(), s2.mp_side()), (bob::MpGame::Campaign(2), 1));
        s.store.conf.mp_game = "deathmatch:3".into();
        assert_eq!(s.mp_game(), bob::MpGame::Quick(bob::MP_QUICK_DEFAULT));
        assert!(!s.mp_launch().env.iter().any(|(_, v)| v.contains("deathmatch") || v.contains("teamplay")));
        assert!(bob::MP_QUICK.iter().any(|q| q.0 == 19) && bob::MP_QUICK.iter().any(|q| q.0 == 2) && bob::MP_QUICK.iter().any(|q| q.0 == 12), "PO 12-15: any quick mission");
        let jp = Plan::from_json(r#"{"game":"bob","mode":"join","seats":[],"address":"192.168.1.5","port":0,"password":"","name":"Bob","extra":[]}"#).unwrap();
        let j = State::new(Box::new(|_| None), false, Some(jp));
        assert!(j.mp_launch().env.contains(&("BOB_MP_SIDE".into(), "raf".into())) && !j.mp_launch().env.iter().any(|(k, _)| k == "BOB_MP_GAME"));
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_quick_screen_has_a_category_row_over_a_mission_row() {
        let (mut s, x) = quiet("twolevel");
        let r = s.rows();
        assert_eq!((r[0].id.as_str(), r[0].value.as_str()), ("category", "Dogfighting"));
        assert_eq!((r[1].id.as_str(), r[1].value.as_str()), ("mission", "One on One"));
        assert!(s.info().starts_with("One on One: your Spitfire against a Bf 109 over the cliffs of Dover."), "{}", s.info());
        s.quick.mission = 0;
        let r = s.rows();
        assert_eq!((r[0].id.as_str(), r[0].value.as_str()), ("category", "Basic Training"));
        assert_eq!((r[1].id.as_str(), r[1].value.as_str()), ("mission", "Take-off"));
        assert_eq!(s.families(), vec!["Basic Training", "Advanced Training", "Dogfighting", "Ground Attack", "Interceptions", "Historic"]);
        s.adjust(0, 1);
        s.adjust(0, 1);
        assert_eq!((s.rows()[0].value.clone(), s.rows()[1].value.clone()), ("Dogfighting".to_string(), "Turkey Shoot".to_string()));
        assert_eq!(s.quick.mission, 11);
        s.adjust(1, 1);
        assert_eq!(s.rows()[1].value, "One on One");
        for _ in 0..4 {
            s.adjust(1, 1);
        }
        assert_eq!(s.quick.mission, 11, "five missions in the family: a wrap");
        s.adjust(1, -1);
        assert_eq!(s.quick.mission, 15);
        s.quick.mission = 0;
        s.adjust(0, -1);
        assert_eq!((s.rows()[0].value.clone(), s.quick.mission), ("Historic".to_string(), 23));
        s.quick.mission = 12;
        s.use_button();
        let Some(Cmd::Start(l)) = s.cmd.clone() else { panic!() };
        assert!(l.env.contains(&("BOB_QM_INDEX".to_string(), "12".to_string())));
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn a_family_with_no_missions_is_not_offered() {
        let (mut s, x) = quiet("fams");
        s.missions.retain(|m| m.family != "Ground Attack");
        assert_eq!(s.families().len(), 5);
        s.quick.mission = s.missions.iter().position(|m| m.family == "Dogfighting").unwrap() + 4;
        s.adjust(0, 1);
        assert_eq!(s.rows()[0].value, "Interceptions", "Ground Attack is skipped");
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn each_built_in_mission_shows_its_family_on_the_category_row() {
        let (mut s, x) = quiet("famrow");
        for i in 0..s.missions.len() {
            s.quick.mission = i;
            assert_eq!(s.rows()[0].value, data::family_of_index(i as u32), "mission {i}");
        }
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_bottom_buttons_fly_start_and_load_and_the_load_one_waits_for_a_save() {
        let (mut s, x) = quiet("buttons");
        assert_eq!(s.bottom().map(|b| (b.label, b.enabled)), Some(("Fly the mission", true)));
        s.use_point("btn:start");
        assert!(matches!(s.cmd, Some(Cmd::Start(_))));
        s.cmd = None;
        s.set_screen(Screen::Campaign);
        assert!(s.bottom().is_none(), "PO 12-15: the campaign's rows start it");
        s.use_point("row:c_raf");
        s.use_point("row:c_period:0");
        let Some(Cmd::Start(l)) = s.cmd.take() else { panic!() };
        assert_eq!(l.what, "campaign");
        s.saves.clear();
        s.set_screen(Screen::Load);
        assert_eq!(s.bottom().map(|b| (b.label, b.enabled)), Some(("Load the game", false)));
        assert_eq!(s.cur, Cur::Tab(2), "nothing to reach on an empty Load screen");
        s.use_point("btn:load");
        assert!(s.cmd.is_none());
        s.set_screen(Screen::Menu);
        assert!(s.bottom().is_none());
        let g = State::new(Box::new(|_| None), true, None);
        assert!(g.bottom().is_none());
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn a_start_runs_until_the_game_ends_then_the_screen_comes_back() {
        let (mut s, x) = quiet("run");
        std::fs::create_dir_all(x.join("player/VIDEOS")).unwrap();
        std::fs::write(x.join("player/VIDEOS/a.cam"), "r").unwrap();
        for (screen, point) in [(Screen::Quick, "btn:start"), (Screen::Campaign, "row:c_period:1"), (Screen::Replay, "row:cam:0")] {
            s.set_screen(screen);
            if screen == Screen::Campaign {
                s.use_point("row:c_raf");
            }
            s.use_point(point);
            assert!(matches!(s.cmd.take(), Some(Cmd::Start(_))), "{point} starts the game");
            s.game_started("x");
            assert_eq!(s.screen, Screen::Running);
            assert!(s.tabs().is_empty(), "no other screen while the game runs");
            assert_eq!(s.rows().iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), vec!["stop"]);
            assert!(s.info().contains("comes back when the game ends"), "{}", s.info());
            s.toggle_menu();
            assert_eq!(s.screen, Screen::Running, "Start's menu stays shut");
            assert!(!s.alt_letter('q'));
            s.nav("up");
            assert_eq!(s.cur, Cur::Row(0), "up has no tab to go to");
            assert_eq!(s.game_ended(GameEnd::Ended { code: 0, back: true }), None);
            assert_eq!((s.screen, s.note.as_str()), (screen, "The game ended."));
            assert_eq!(s.tabs().len(), 5);
        }
        s.set_screen(Screen::Campaign);
        s.game_started("campaign");
        s.use_point("row:stop");
        assert_eq!(s.cmd.take(), Some(Cmd::Stop));
        assert!(s.stop_asked());
        assert!(!s.stop_asked(), "a second Stop does nothing more");
        assert_eq!(s.rows()[0].value, "stopping");
        assert_eq!(s.game_ended(GameEnd::Ended { code: 1, back: false }), None);
        assert_eq!((s.screen, s.note.as_str()), (Screen::Campaign, "The game was stopped."));
        s.game_started("multiplayer");
        assert_eq!(s.game_ended(GameEnd::Refused("No game at 10.0.0.9".into())), None);
        assert_eq!(s.note, "No game at 10.0.0.9");
        s.game_started("multiplayer");
        assert_eq!(s.game_ended(GameEnd::Ended { code: 0, back: false }), Some(0));
        s.game_started("multiplayer");
        assert_eq!(s.game_ended(GameEnd::Ended { code: 3, back: false }), None);
        assert_eq!(s.note, "The game stopped with an error (exit code 3).");
        s.game_started("multiplayer");
        assert_eq!(s.game_ended(GameEnd::Ended { code: 139, back: false }), None);
        if cfg!(unix) {
            assert_eq!(s.note, "The game stopped with an error (exit code 139: signal 11 (SIGSEGV, a crash)). Its messages are in the flight log.");
        }
        assert_eq!(s.game_ended(GameEnd::Ended { code: 0, back: true }), None, "no game, nothing to end");
        s.viewer = Some(x.join("viewer"));
        std::fs::write(x.join("player/VIDEOS/b.acmi"), "r").unwrap();
        s.set_screen(Screen::Replay);
        s.use_point("row:replay:0");
        assert!(matches!(s.cmd.take(), Some(Cmd::Spawn { .. })));
        assert!(s.running.is_none());
        let _ = std::fs::remove_dir_all(&x);
    }
}
