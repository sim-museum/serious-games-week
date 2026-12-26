// SPDX-License-Identifier: MPL-2.0

use super::canvas::{measure, Align, Canvas};
use super::*;
use crate::bindings::{Bindings, CONTROLS};
use crate::camera::CAMERAS;
use bevy::prelude::Color;
use iq_pad::hints::{self, Ctl, InputKind};
use std::collections::HashMap;
use vu_sim::match_::consts::{PR_WINDS, SESSIONS, TP_LEVELS, WIND_MAXES, WIND_MODES};
use vu_sim::match_::{Match, Phase};

type L = &'static [(&'static str, &'static str)];

pub const MAIN: L = &[
    ("practice", "Practice"), ("pickup", "Pickup in the park"), ("match", "Play a match"),
    ("multiplayer", "Multiplayer"), ("last_game", "The last game"),
    ("replay_now", "Instant replay (R)"), ("defender_view", "Your defender: a window of its own (F4)"), ("analysis", "Analysis: this moment"), ("watch", "Replay"), ("settings", "Settings"), ("help", "Help"), ("quit", "Quit"),
];
pub const NET_OFF: (&str, &str) = ("net_off", "Play on this computer only");
pub const SEAT_JOINED: L = &[
    ("resume", "Back to the game"), ("replay_now", "Instant replay (R)"), ("defender_view", "Your defender: a window of its own (F4)"),
    ("help_sheet", "Controls card: all the commands"), ("text_size", "Text size"), ("my_settings", "Your settings (this computer only)"), ("leave_net", "Leave this game"),
];
pub const GUEST_SETTINGS: L = &[
    ("device", "Controls"), ("throw_press", "Throw on press"), ("path", "Show throw path"), ("keyboard", "Keyboard (arrows + number pad, the mouse aims)"),
    ("auto_def", "Computer runs my defender"),
    ("text_size", "Text size"), ("numbers", "Player numbers overhead"), ("face_xy", "Face buttons X / Y"), ("face_ab", "Face buttons A / B"),
    ("key_chart", "Keyboard chart on screen"), ("fkeys", "Keyboard: number pad or function keys"), ("cam_fixed", "Camera: up and down the field"),
    ("headset", "First-person view (C)"), (super::headpage::ROW, super::headpage::ROW_LABEL), ("bindings", "Gamepad bindings"),
    ("calibrate", "Calibrate the controllers"), ("back", "Back"),
];
pub const SHARED: &[&str] = &[
    "match", "match2", "pickup", "pickup2", "practice", "practice2", "practice_go", "practice_adv", "ttb", "ttb_adv", "resume_match",
    "watch", "speed", "speed_d", "wind", "wind_max", "wind_dir", "no_hammers_game", "no_hammers_pickup", "realism", "own_slot", "own_line", "cs_time", "goal_chalk", "auto_replays",
    "thrower_ctrl", "pull_self", "udbh", "pause_throw", "two_pads", "intro", "intro_start", "demo", "quit", "net_host",
    "save_games", "controls", "local_groups", "players", "multiplayer", "net_game", "aids_rule",
];
pub const SEAT_LOCAL: L = &[
    ("resume", "Back to the game"), ("replay_now", "Instant replay (R)"), ("help_sheet", "Controls card: all the commands"), ("text_size", "Text size"),
    ("leave_seat", "Leave this game"),
];
pub const HELP: L = &[
    ("help_sheet", "All the commands"), ("demo", "The disc physics demo"), ("pad_test", "Gamepad test"),
    ("log", "The log: what has happened"), ("back", "Back"),
];
pub const SETTINGS: L = &[
    ("device", "Controls"), ("text_size", "Text size"), ("path", "Show throw path"), ("numbers", "Player numbers overhead"), ("speed", "Speed on offence"), ("speed_d", "Speed on defence"),
    ("wind", "Wind"), ("wind_max", "Max wind"), ("wind_dir", "Wind from"), ("realism", "Realism"),
    ("no_hammers_game", "No hammers in a match"), ("no_hammers_pickup", "No hammers in pickup"), ("two_pads", "Two game pads"), ("monitors", "Monitors"),
    ("two_view", "Two players' view"), ("save_games", "Save each game (replay + stats)"), ("save_dir", "Saved games folder"),
    ("face_xy", "Face buttons X / Y"), ("face_ab", "Face buttons A / B"), ("controls", "Control scheme"),
    ("keyboard", "Keyboard (arrows + number pad, the mouse aims)"), ("throw_press", "Throw on press"), ("pause_throw", "Pause while throwing"),
    ("variety", "Variety throw challenge"), ("intro_start", "The intro as the game opens"), ("own_slot", "Your player in a match"), ("own_line", "Your line in a match"),
    ("cs_time", "You cut: time to get open"), ("goal_chalk", "Pickup: chalk round the attack's end zone"),
    ("auto_replays", "Instant replays after a goal"), ("thrower_ctrl", "Always control the thrower"), ("pull_self", "Pull: aim it yourself"),
    ("auto_def", "Computer runs my defender"), ("auto_def2", "Second player: computer runs her defender"),
    ("calibrate", "Calibrate the controllers"), ("udbh", "The upside-down backhand"), ("key_chart", "Keyboard chart on screen"),
    ("fkeys", "Keyboard: number pad or function keys"), ("local_groups", "This computer's players (hosting)"),
    ("net_game", "Hosting: the game starts with"), ("aids_rule", "Hosting: aids for everyone"),
    ("cam_fixed", "Camera: up and down the field"),
    ("headset", "First-person view (C)"), (super::headpage::ROW, super::headpage::ROW_LABEL), ("bindings", "Gamepad bindings"),
    ("scores", "Your scores"), ("back", "Back"),
];
pub const TEAM_LINES: L = &[
    ("p_defence_drill", "Defence 1: a thrower and a receiver"), ("p_mark_drill", "Mark: keep the thrower to the open side"),
    ("p_leg_cut", "Cuts: throw the leg that is open"), ("p_you_cut", "You cut: deep, under, across; get open"),
    ("p_deep_time", "You cut: time the deep cut to her catch"), ("p_walk_def", "Walking, defence: see the thrower and your receiver"),
    ("p_moving_recv", "You receive: walk to where the mark is not"), ("p_breakaway", "Breakaway: three on three, throw on the catch"),
    ("p_swings", "Swings: forehands out, backhands back"), ("p_cup_pop", "Against the cup: get it to the popper"),
    ("p_cup_def", "In the cup: keep it from the popper"), ("p_wall", "The wall: how far apart, and still stop it"),
    ("p_wall_throw", "Through the wall: find the gap"), ("p_deep_def", "Deep defence: play off her, still make the play"),
    ("p_deep_cut", "Deep cut: beat the defender playing off you"), ("p_trap", "Sideline trap: hold it on the line"),
    ("p_trap_o", "Out of the trap: off the line and across"), ("p_lanes", "In the lanes: keep the disc behind you"),
    ("p_lanes_o", "Up the line: gain ground past the lanes"), ("p_pepper", "Peppermill: back under, or away"),
    ("p_triangle", "Triangle cuts: three cutters, hit the open one"), ("p_gates", "Gates: two against three, hold till the third"),
    ("p_gates_o", "Through the gates: beat the two before the third"), ("p_box3", "Three boxes: held to your box, slow them as one"),
    ("p_box3_o", "Past the boxes: a defender in each box"), ("p_game4", "Beginners' game: four a side, a small pitch"),
    ("p_cupmove", "Cup movement: across with it, trap it again"), ("p_cupmove_o", "Out of the trap: off the line, keep it moving"),
    ("p_wzone", "Whole zone game: seven a side, wait for the zone"), ("p_defence", "Defence 2: two whole teams"),
    ("p_offence", "Offence: two whole teams"),
];
pub const TWO_LINES: L = &[
    ("ttb", "The throw bundle: forehand, backhand, each low, each outside-in hook (either pad)"),
    ("ttb_adv", "The throw bundle, advanced: every throw (either pad)"), ("p2_throw", "Throws: take turns, a throw each"),
    ("p2_offence", "Offence: pad 1 attacks, pad 2 defends"), ("p2_defence_drill", "Defence 1: pad 2 throws to her receiver, pad 1 guards"),
    ("p2_mark_drill", "Mark: pad 2 throws, pad 1 marks"), ("p2_leg_cut", "Cuts: pad 1 throws, pad 2 guards the cutter"),
    ("p2_you_cut", "You cut: pad 1 cuts, pad 2 guards her"), ("p2_deep_time", "Deep timing: pad 1 cuts, pad 2 marks the thrower"),
    ("p2_moving_recv", "Moving receiver: pad 1 receives, pad 2 marks"), ("p2_breakaway", "Breakaway: pad 1 attacks, pad 2 chases"),
    ("p2_swings", "Swings: take turns, a lap each"), ("p2_cup_pop", "Against the cup: pad 1 handles, pad 2 is in the cup"),
    ("p2_cup_def", "In the cup: pad 1 is in the cup, pad 2 handles"), ("p2_wall", "The wall: pad 1 is its middle, pad 2 throws"),
    ("p2_wall_throw", "Through the wall: pad 1 throws, pad 2 is its middle"), ("p2_deep_def", "Deep defence: pad 1 defends, pad 2 cuts deep"),
    ("p2_deep_cut", "Deep cut: pad 1 cuts deep, pad 2 defends"), ("p2_trap", "Sideline trap: pad 1 defends, pad 2 handles"),
    ("p2_trap_o", "Out of the trap: pad 1 handles, pad 2 defends"), ("p2_lanes", "In the lanes: pad 1 defends, pad 2 handles"),
    ("p2_lanes_o", "Up the line: pad 1 handles, pad 2 defends"), ("p2_pepper", "Peppermill: pad 1 throws, pad 2 marks"),
    ("p2_triangle", "Triangle cuts: pad 1 throws, pad 2 marks"), ("p2_gates", "Gates: pad 1 defends, pad 2 attacks"),
    ("p2_gates_o", "Through the gates: pad 1 attacks, pad 2 defends"), ("p2_box3", "Three boxes: pad 1 defends a box, pad 2 attacks"),
    ("p2_box3_o", "Past the boxes: pad 1 attacks, pad 2 defends a box"), ("p2_game4", "Beginners' game: pad 1 against pad 2"),
    ("p2_cupmove", "Cup movement: pad 1 in the zone, pad 2 attacks"), ("p2_cupmove_o", "Out of the trap: pad 1 attacks, pad 2 in the zone"),
    ("p2_wzone", "Whole zone game: pad 1 against pad 2"), ("p2_defence", "Defence 2: pad 2 attacks, pad 1 defends"),
    ("swap_pads", "Swap pads (who plays White)"), ("back", "Back"),
];
pub const MODE_LINES: L = &[
    ("pickup", "Pickup: an informal game in the park, five a side, to 5 points; the computer's players use every throw"),
    ("match", "A match: the full game in the stadium, seven a side, to 15 points with half time at 8"),
    ("practice", "Practice: the throws and the drills, one skill at a time, with a score to beat"),
];

pub fn mode_line(id: &str) -> Option<&'static str> {
    MODE_LINES.iter().find(|l| l.0 == id).map(|l| l.1)
}
const SIMPLE_PRACTICE: [&str; 2] = ["p_defence_drill", "p_breakaway"];
const TTB_SIMPLE: &str = "The throw bundle: forehand, backhand, each low, each outside-in hook";
pub const W: f32 = 620.0;
pub const ROWS: usize = 12;

type Items = Vec<(String, String)>;

fn items_of(l: L) -> Items {
    l.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

#[derive(Default)]
pub struct GameMenu {
    pub visible: bool,
    pub items: Items,
    pub extra_main: Items,
    pub page: String,
    pub levels: bool,
    pub selected: usize,
    pub note: String,
    pub session: String,
    pub records: HashMap<String, (i64, i64)>,
    pub labels: HashMap<String, String>,
    pub prompt: String,
    pub report: Vec<String>,
    pub scores: HashMap<String, String>,
    pub net_on: bool,
    pub top: usize,
    pub folder: String,
    pub folder_from: String,
    pub guest: bool,
}

impl GameMenu {
    fn page_to(&mut self, p: &str, at: usize) {
        self.page = p.to_string();
        self.levels = p == "levels" || p == "advanced";
        self.selected = at;
        self.top = 0;
        self.prompt.clear();
    }
    pub fn show_main(&mut self) {
        if !crate::netplay::not_joiner() || self.guest {
            self.items = items_of(if crate::netplay::not_joiner() { SEAT_LOCAL } else { SEAT_JOINED });
            self.page_to("main", 0);
            return;
        }
        let mut v = items_of(&MAIN[..3]);
        v.extend(self.extra_main.clone());
        v.extend(items_of(&MAIN[3..4]));
        if self.net_on {
            v.push((NET_OFF.0.to_string(), NET_OFF.1.to_string()));
        }
        v.extend(items_of(&MAIN[4..]));
        self.items = v;
        self.page_to("main", 0);
    }
    pub fn show_levels(&mut self) {
        let mut v: Items = vec![("ttb".into(), TTB_SIMPLE.into())];
        v.push(("level_1".into(), format!("Throws 1: {}", TP_LEVELS[0].0)));
        for (a, b) in TEAM_LINES {
            if SIMPLE_PRACTICE.contains(a) {
                v.push((a.to_string(), b.to_string()));
            }
        }
        v.push(("practice_adv".into(), "Advanced: every throw, every drill".into()));
        v.push(("back".into(), "Back".into()));
        self.items = v;
        self.page_to("levels", 0);
    }
    pub fn show_advanced(&mut self) {
        let mut v: Items = vec![("ttb_adv".into(), "The throw bundle, advanced: every throw".into())];
        for (a, b) in TEAM_LINES {
            if !SIMPLE_PRACTICE.contains(a) {
                v.push((a.to_string(), b.to_string()));
            }
        }
        v.push(("back".into(), "Back".into()));
        self.items = v;
        self.page_to("advanced", 0);
    }
    pub fn show_lines(&mut self, p: &str, lines: Vec<String>) {
        let mut v: Items = lines.into_iter().map(|l| ("noop".to_string(), l)).collect();
        v.push(("back".into(), "Back".into()));
        let at = if p == "scores" { v.len() - 1 } else { 0 };
        self.items = v;
        self.page_to(p, at);
    }
    pub fn show_two(&mut self) {
        self.items = items_of(TWO_LINES);
        self.page_to("two", 0);
    }
    pub fn show_help_page(&mut self) {
        self.items = items_of(HELP);
        self.page_to("help", 0);
    }
    pub fn show_watch(&mut self, games: Vec<(String, String)>) {
        let mut v: Items = games.into_iter().map(|(p, l)| (format!("watch:{p}"), l)).collect();
        v.push(("back".into(), "Back".into()));
        self.items = v;
        self.page_to("watch", 0);
    }
    pub fn show_settings(&mut self, at: usize) {
        self.items = items_of(if crate::netplay::not_joiner() && !self.guest { SETTINGS } else { GUEST_SETTINGS });
        self.page_to("settings", at);
    }
    pub fn show_settings_at(&mut self, id: &str) {
        self.show_settings(0);
        self.selected = self.items.iter().position(|(i, _)| i == id).unwrap_or(0);
    }
    pub fn show_rows(&mut self, p: &str, rows: L) {
        self.items = items_of(rows);
        self.page_to(p, 0);
    }
    pub fn show_bindings(&mut self) {
        let mut v: Items = CONTROLS.iter().map(|c| (format!("bind_{}", c.id), c.label.to_string())).collect();
        v.extend(items_of(&[("slot", "Profile"), ("save", "Save these bindings to the profile"), ("load", "Load the profile's bindings"),
            ("defaults", "Back to the standard pad's bindings"), ("back", "Back")]));
        self.items = v;
        self.page_to("bindings", 0);
    }
    pub fn show_folder(&mut self, dir: &str, at: usize) {
        self.folder = dir.to_string();
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .map(|r| r.filter_map(|e| e.ok()).filter(|e| e.path().is_dir()).filter_map(|e| e.file_name().into_string().ok()).filter(|n| !n.starts_with('.')).collect())
            .unwrap_or_default();
        names.sort_by_key(|n| n.to_lowercase());
        let mut v: Items = vec![("folder_use".into(), format!("Use this folder: {}", short_dir(dir)))];
        if std::path::Path::new(dir).parent().is_some() {
            v.push(("folder_up".into(), ".. (up one folder)".into()));
        }
        v.extend(names.into_iter().map(|n| (format!("folder_in:{n}"), format!("{n}/"))));
        v.push(("folder_cancel".into(), "Cancel".into()));
        self.items = v;
        self.page_to("folder", at);
        self.note = "Where to save your games: pick a folder, then Use this folder".into();
    }
    pub fn show_save_prompt(&mut self, folder: &str) {
        self.items = vec![("save_here".into(), format!("Save games in {folder}")), ("save_choose".into(), "Choose another folder...".into()),
            ("save_off".into(), "Don't save games".into())];
        self.page_to("save_prompt", 0);
        self.note = "Each game you play can be saved: a replay to watch again and a text summary of its stats".into();
    }
    fn mv(&mut self, step: i64) {
        let n = self.items.len() as i64;
        if n > 0 {
            self.selected = (self.selected as i64 + step).rem_euclid(n) as usize;
        }
    }
    pub fn chosen(&self) -> String {
        self.items.get(self.selected).map(|i| i.0.clone()).unwrap_or_default()
    }
}

pub fn index_of(l: L, id: &str) -> usize {
    l.iter().position(|(a, _)| *a == id).unwrap_or(0)
}

fn strs(a: &vu_sim::var::Arr) -> Vec<String> {
    a.0.borrow().iter().map(|v| match v {
        vu_sim::var::Var::Str(s) => s.to_string(),
        _ => String::new(),
    }).collect()
}

pub fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
        None => String::new(),
    }
}

pub fn open(ui: &mut Ui, c: &mut Ctx) {
    let m = &mut c.sim.m;
    ui.menu.session = m.session_name();
    ui.menu.records.clear();
    for (k, v) in m.session_rec.items() {
        if let (vu_sim::var::Key::S(k), vu_sim::var::Var::Dict(d)) = (k, v) {
            ui.menu.records.insert(k.to_string(), (d.get("points", 0i64).i(), d.get("time", 0i64).i()));
        }
    }
    ui.menu.report = session_report(ui, c);
    ui.menu.scores = book_lines(c);
    ui.save_scores(c);
    ui.menu.note = pads_note(c);
    let on = ui.net.is_some();
    if ui.menu.net_on != on {
        ui.menu.net_on = on;
        if ui.menu.page == "main" && !ui.menu.guest {
            ui.menu.show_main();
        }
    }
    labels(ui, c);
}

fn session_report(ui: &Ui, c: &mut Ctx) -> Vec<String> {
    let mut lines = strs(&c.sim.m.practice_report());
    lines.extend(ui.session_games.clone());
    if lines.is_empty() {
        lines.push("Nothing scored yet this session".into());
    }
    lines
}

fn book_lines(c: &mut Ctx) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for (k, v) in c.sim.m.score_book.items() {
        if let (vu_sim::var::Key::S(k), vu_sim::var::Var::Dict(d)) = (k, v) {
            let t = c.sim.m.session_title_(&k);
            out.insert(t, format!("best {} · last {}", d.get("best", 0i64).i(), d.get("last", 0i64).i()));
        }
    }
    out
}

fn scores_page(ui: &Ui, c: &mut Ctx) -> Vec<String> {
    let _ = ui;
    let mut lines: Vec<String> = Vec::new();
    let rp = strs(&c.sim.m.practice_report());
    if !rp.is_empty() {
        lines.push("THIS PRACTICE".into());
        lines.extend(rp);
    }
    if !c.sim.m.score_book.is_empty() {
        lines.push("EACH SESSION: BEST · LAST · PLAYS".into());
        for (name, lvl) in SESSIONS.iter() {
            let key = if *name == "throw" { format!("throw {lvl}") } else { name.to_string() };
            let e = c.sim.m.score_book.get(key.as_str(), vu_sim::var::Var::Nil);
            if let vu_sim::var::Var::Dict(d) = e {
                let t = c.sim.m.session_title_(&key);
                lines.push(format!("{t}: {} · {} · {}", d.get("best", 0i64).i(), d.get("last", 0i64).i(), d.get("plays", 0i64).i()));
            }
        }
    }
    let games: Vec<String> = ui.game_log.iter().rev().take(5).rev().map(|g| {
        format!("{} {} ({} {}): {} of 100", g["when"].as_str().unwrap_or("").split(' ').next().unwrap_or(""), g["mode"].as_str().unwrap_or(""),
            g["team"].as_str().unwrap_or(""), g["result"].as_str().unwrap_or(""), g["score"].as_i64().unwrap_or(0))
    }).collect();
    if !games.is_empty() {
        lines.push("LAST GAMES".into());
        lines.extend(games);
    }
    let runs: Vec<String> = ui.run_log.iter().rev().take(3).rev().flat_map(|r| {
        let when = r["when"].as_str().unwrap_or("").split(' ').next().unwrap_or("").to_string();
        r["lines"].as_array().cloned().unwrap_or_default().into_iter().filter_map(move |l| {
            let l = l.as_str().unwrap_or("").to_string();
            l.starts_with("TOTAL").then(|| format!("{when}: {l}"))
        })
    }).collect();
    if !runs.is_empty() {
        lines.push("LAST PRACTICE RUNS".into());
        lines.extend(runs);
    }
    if lines.is_empty() {
        lines.push("Nothing scored yet: play a practice, pickup or a match".into());
    }
    lines
}

pub fn controls_label(c: &Ctx) -> String {
    let n = c.h.controls_options().len();
    if n <= 1 {
        return format!("{}  (no gamepad found: plug one in and it is listed here)", c.h.controls_name());
    }
    format!("{}   ({} choices: A, or left / right)", c.h.controls_name(), n)
}

pub fn guest_may(what: &str) -> bool {
    !(SHARED.contains(&what) || what.starts_with("p_") || what.starts_with("p2_") || what.starts_with("level_") || what.starts_with("watch:"))
}

pub fn choice_words(menu: &GameMenu) -> String {
    let label = menu.items.get(menu.selected).map(|i| i.1.clone()).unwrap_or_default();
    match menu.page.as_str() {
        "" | "main" => label,
        p => format!("{}: {}", capitalize(p), label),
    }
}

pub fn host_setting_lines(m: &Match) -> Vec<String> {
    vec![
        format!("speed={}%", (m.game_speed * 100.0).round() as i64),
        format!("speed_d={}%", (m.game_speed_d * 100.0).round() as i64),
        if m.wind_still && m.practice.is_empty() && !m.pickup {
            format!("wind=steady, {:.1} mph", m.wind_base.length() / 0.44704)
        } else {
            format!("wind={}", m.wind_mode)
        },
        format!("wind_max={} m/s ({} km/h)", m.wind_max as i64, (m.wind_max * 3.6).round() as i64),
        format!("wind_dir={}", wind_dir_label(m)),
        format!("no_hammers=in a match {}, in pickup {}", if m.no_hammers[0] { "ON" } else { "OFF" }, if m.no_hammers[1] { "ON" } else { "OFF" }),
        format!("realism={}", realism_label(m.realism)),
        format!("own_slot={}", if m.own_slot == 3 { "a cutter, the team's puller" } else { "a handler" }),
        format!("own_line={}", match m.own_line.as_str() { "o" => "O line", "d" => "D line", _ => "both" }),
        format!("cs_time={:.0} s", m.cs_time),
        format!("thrower_ctrl={}", if m.thrower_ctrl { "ON" } else { "OFF" }),
        format!("pull_self={}", if m.pull_self { "ON" } else { "OFF" }),
        format!("udbh={}", if vu_sim::throw_bundle::udbh_on() { "ON" } else { "OFF" }),
    ]
}

fn variety_two(c: &Ctx) -> bool {
    c.h.s.two_pads || c.sim.m.two_players()
}

fn variety_label(c: &Ctx) -> String {
    let (a, b) = (c.h.pad.variety.on, c.h.pad2.variety.on);
    let what = "a throw already made is refused till 20 different ones are made";
    if !variety_two(c) {
        return if a { format!("ON  ({what})") } else { "OFF".into() };
    }
    match (a, b) {
        (false, false) => "OFF".into(),
        (true, false) => format!("ON: player 1  ({what})"),
        (false, true) => format!("ON: player 2  ({what})"),
        _ => format!("ON: both players  ({what})"),
    }
}

pub fn wind_dir_label(m: &Match) -> String {
    use vu_sim::field::{compass_short, compass_words};
    match m.wind_dir {
        None => "any (drawn each game)".into(),
        Some(d) if d % 45.0 == 0.0 => format!("from the {} ({}), the fields run north-south", compass_words(d), compass_short(d)),
        Some(d) => format!("from {d:.0}° ({}), the fields run north-south", compass_short(d)),
    }
}

pub fn host_setting_name(id: &str) -> &'static str {
    match id {
        "speed" => "Speed on offence",
        "speed_d" => "Speed on defence",
        "wind" => "Wind",
        "wind_max" => "Max wind",
        "wind_dir" => "Wind from",
        "no_hammers" => "No hammers",
        "realism" => "Realism",
        "own_slot" => "Your player in a match",
        "own_line" => "Your line in a match",
        "cs_time" => "You cut: time to get open",
        "thrower_ctrl" => "Always control the thrower",
        "pull_self" => "Pull: aim it yourself",
        "udbh" => "The upside-down backhand",
        _ => "",
    }
}

pub fn host_value(ui: &Ui, id: &str) -> Option<String> {
    let n = ui.net.as_ref()?;
    if n.role != Some(crate::netplay::NetRole::Join) || !n.host_started {
        return None;
    }
    n.host_settings.iter().find_map(|l| l.split_once('=').filter(|(k, _)| *k == id).map(|(_, v)| v.to_string()))
}

pub fn pads_note(c: &Ctx) -> String {
    if let Some(n) = crate::padlayer::plan_seats_note(crate::padlayer::local_plan()) {
        return n;
    }
    let dev = c.h.pad_device();
    if dev < 0 {
        return "no gamepad: keyboard and mouse".into();
    }
    if c.h.keyboard {
        return "controls: keyboard and mouse".into();
    }
    let d2 = c.h.pad2_device();
    if d2 >= 0 { "gamepad 1    gamepad 2".into() } else { "gamepad 1".into() }
}

fn realism_label(r: f64) -> String {
    if r <= 0.0 {
        "0%  (the settings as they are)".into()
    } else if r >= 1.0 {
        "100%  (full speed, wind, the player's own view)".into()
    } else {
        format!("{}%  (no slower than that, wind)", (r * 100.0).round() as i64)
    }
}

fn short_dir(d: &str) -> String {
    match std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")) {
        Ok(h) if !h.is_empty() && d.starts_with(&h) => format!("~{}", &d[h.len()..]),
        _ => d.to_string(),
    }
}

pub fn default_name() -> String {
    std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_default()
}

pub fn save_dir(c: &Ctx) -> String {
    if !c.h.s.save_dir.is_empty() {
        return c.h.s.save_dir.clone();
    }
    default_save_dir()
}

fn home_dir() -> String {
    std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_else(|_| ".".into())
}

pub fn default_save_dir() -> String {
    format!("{}/sgw/Ultimate", home_dir())
}

pub fn old_save_dir() -> String {
    format!("{}/Documents/Vancouver Ultimate games", home_dir())
}

pub fn watch_list(dir: &str, chosen: bool) -> Vec<(String, String)> {
    watch_list_with(dir, chosen, &old_save_dir())
}

fn watch_list_with(dir: &str, chosen: bool, old: &str) -> Vec<(String, String)> {
    let mut games = record::list(std::path::Path::new(dir));
    if !chosen && old != dir {
        games.extend(record::list(std::path::Path::new(old)));
        let name = |p: &str| std::path::Path::new(p).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        games.sort_by(|a, b| name(&b.0).cmp(&name(&a.0)));
    }
    games
}

pub fn labels(ui: &mut Ui, c: &mut Ctx) {
    let kind = c.h.hint_kind();
    let m = &c.sim.m;
    let s = &c.h.s;
    let b = &c.h.bind1;
    let onoff = |v: bool| if v { "ON".to_string() } else { "OFF".to_string() };
    let face = |x: &str, y: &str| {
        if b.swapped(x, y) { "traded" } else if b.standard(x, y) { "as the pad sends them" } else { "bound by hand" }.to_string()
    };
    let mut l: HashMap<String, String> = HashMap::new();
    let mut put = |k: &str, v: String| {
        l.insert(k.to_string(), v);
    };
    put("path", if c.h.pad.show_path { "ON  (while you aim: where the throw goes, a blue ribbon)".into() } else { "OFF".into() });
    put("numbers", onoff(s.numbers));
    put("speed", format!("{}%", (m.game_speed * 100.0).round() as i64));
    put("speed_d", format!("{}%", (m.game_speed_d * 100.0).round() as i64));
    put("wind", if m.wind_mode == "none" { "none  (a match: a light steady wind, usually 3 mph or less)".into() } else { m.wind_mode.clone() });
    put("wind_max", format!("{} m/s ({} km/h)", m.wind_max as i64, (m.wind_max * 3.6).round() as i64));
    put("wind_dir", wind_dir_label(m));
    put("no_hammers_game", if m.no_hammers[0] { "ON: the computer throws no hammer; yours is likely batted away".into() } else { "OFF".into() });
    put("no_hammers_pickup", if m.no_hammers[1] { "ON: the computer throws no hammer; yours is likely batted away".into() } else { "OFF".into() });
    put("realism", realism_label(m.realism));
    put("two_pads", if s.two_pads { "ON: a match, pickup and practice for two pads".into() } else { "OFF".into() });
    put("two_view", if s.two_view == "each" { "one monitor each (its own player)".into() } else { "shared, zoomed out to the play".into() });
    let allowed = (crate::canvas::text_scale_allowed(ui.size) * 100.0).round() as i64;
    let asked = (s.text_scale * 100.0).round() as i64;
    let ctrl_size = hints::pick(kind, "   Ctrl + / Ctrl −", "");
    put("text_size", if allowed < asked { format!("{asked}%  (this window shows {allowed}%){ctrl_size}") } else { format!("{asked}%{ctrl_size}") });
    put("monitors", crate::second_view::monitors_label(s.monitors, crate::second_view::SCREENS.load(std::sync::atomic::Ordering::Relaxed)));
    put("save_games", onoff(s.save_games));
    put("save_dir", short_dir(&save_dir(c)));
    put("face_xy", face("x", "y"));
    put("face_ab", face("a", "b"));
    put("controls", if c.h.pad.scheme == "simple" { "SIMPLE".into() } else { "FULL".into() });
    put("device", controls_label(c));
    put("keyboard", if s.keyboard { "ON  (in place of pad 1)".into() } else if c.h.keyboard { "ON  (no gamepad plugged in)".into() } else { "OFF".into() });
    put("throw_press", if c.h.throw_on_press { format!("YES  (one press of {} throws at once)", hints::pick(kind, "an arrow key", "a D-pad direction")) } else { "NO  (hold a throw: its path, the target drawn in to its reach; let go to throw)".into() });
    put("pause_throw", if c.h.pause_throw { format!("ON  ({})", if c.h.keyboard { "an arrow held" } else { "a throw's button held" }) } else { "OFF".into() });
    put("variety", variety_label(c));
    put("intro_start", onoff(s.intro_at_start));
    put("own_slot", if m.own_slot == 3 { "a cutter, the team's puller".into() } else { "a handler".into() });
    put("own_line", match m.own_line.as_str() { "o" => "O line (the points you receive)", "d" => "D line (the points you pull)", _ => "both (every point)" }.into());
    put("cs_time", format!("{:.0} s with no throw: a miss", m.cs_time));
    put("goal_chalk", if s.goal_chalk { "ON (pickup: while you defend)".into() } else { "OFF".into() });
    put("auto_replays", if s.auto_replays { "ON".into() } else { format!("OFF  ({} for one when you want it)", hints::pick(kind, "R", "R3")) });
    put("thrower_ctrl", if m.thrower_ctrl { "ON: you play whoever has your team's disc".into() } else { "OFF: you play your own player".into() });
    put("pull_self", if m.pull_self { hints::pick(kind, "ON: aim it yourself (the power grip's pull)", "ON: aim it, left stick (the power grip's pull)").into() } else { "OFF: distance or rolling, aimed for you".into() });
    let ad = |on: bool| auto_def_words(on, kind);
    let second_here = ui.menu.guest && crate::netplay::not_joiner();
    put("auto_def", ad(if second_here { s.auto_def2 } else { s.auto_def }));
    put("auto_def2", ad(s.auto_def2));
    put("udbh", if vu_sim::throw_bundle::udbh_on() { hints::pick(kind, "ON: key 9", "ON: Y + D-pad up").into() } else { "OFF (a freestyle curiosity)".into() });
    put("key_chart", if s.key_chart { "ON (in keyboard mode)".into() } else { "OFF".into() });
    put("local_groups", local_groups_label(s.local_groups).into());
    put("fkeys", if s.fkeys { "FUNCTION KEYS (F1-F9 = 1-9, F10 = 0, F11 = point, F12 = Enter, Shift+F1-F4 = / * - +)".into() } else { "NUMBER PAD".into() });
    put("cam_fixed", if s.cam_fixed { "ON (easier)".into() } else { format!("OFF: your head ({})", hints::pick(kind, "the mouse", "left stick")) });
    put("head_tracker", crate::tracker::status_text(s.head_tracker, ui.tracker_busy, crate::tracker::TRACK_PORT));
    let view_key = hints::hint(&VIEW, kind);
    put("headset", if s.headset { format!("ON: through your player's eyes, no markings on the field ({view_key}: the next view)") } else { format!("OFF ({view_key}: the views, the last your own eyes)") });
    put("headset_look", crate::headset::look_text(&s.headset_look, crate::headset::tracker_found()));
    put("head_gain", crate::headset::gain_text(s.head_gain));
    put("headset_fov", crate::pano::fov_text(&s.headset_fov, crate::pano::screens(), crate::pano::second_busy()));
    for (k, v) in super::headpage::labels(c, ui.tracker_busy) {
        put(k, v);
    }
    put(super::headpage::ROW, super::headpage::summary(c));
    put("swap_pads", if c.h.swap_pads { "pad 2 plays White" } else { "pad 1 plays White" }.into());
    let slot_file = Bindings::slot_path(ui.bind_slot, &ui.dir);
    put("slot", format!("{} of {}{}", ui.bind_slot, crate::bindings::SLOTS, if slot_file.exists() { "" } else { "  (empty)" }));
    for ctl in CONTROLS.iter() {
        put(&format!("bind_{}", ctl.id), if b.capturing == ctl.id { "press...".into() } else { b.describe(ctl.id) });
    }
    put("net_join", if s.net_address.is_empty() { "(set the address below first)".into() } else { s.net_address.clone() });
    let type_it = hints::hint(&Ctl::new("Enter", c.h.btn("a")), kind);
    put("net_addr", format!("{}   ({type_it}: type it)", if s.net_address.is_empty() { "none" } else { &s.net_address }));
    put("net_name", format!("{}   ({type_it}: type it)", if s.net_name.is_empty() { default_name() } else { s.net_name.clone() }));
    put("net_host", String::new());
    put("net_game", crate::settings::net_game_words(&s.net_game).to_string());
    put("net_off", String::new());
    put("aids_rule", if crate::aids::host_rule() { format!("OFF for everyone in my network game ({type_it}: allow them)") } else { format!("allowed: who used which is in the report after the game ({type_it}: turn them off)") });
    if crate::aids::ruled_off() {
        for id in ["cam_fixed", "pause_throw"] {
            put(id, "OFF  (the host has turned aids off)".into());
        }
    }
    for id in ["speed", "speed_d", "wind", "wind_max", "wind_dir", "realism"] {
        if let Some(v) = host_value(ui, id) {
            put(id, format!("{v}  (the host's setting)"));
        }
    }
    ui.menu.labels = l;
    if ui.menu.page == "bindings" {
        let slot_file = Bindings::slot_path(ui.bind_slot, &ui.dir);
        ui.menu.prompt = if !b.capturing.is_empty() {
            b.capture_note.clone()
        } else if !ui.bind_msg.is_empty() {
            ui.bind_msg.clone()
        } else {
            "A on a control, then press its new button (Esc or wait: cancel)".into()
        };
        ui.menu.note = format!("profile file: {}", slot_file.display());
    } else if !ui.menu.note.starts_with("Type") && ui.text_box.is_none() {
        ui.menu.note = pads_note(c);
    }
}

fn local_groups_label(i: i64) -> &'static str {
    ["one person, any controller", "two groups of players", "three groups", "four groups", "every pad its own group"][(i.clamp(0, 4)) as usize]
}

pub fn input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    if matches!(ev, MenuEv::Hover { .. } | MenuEv::Click { .. } | MenuEv::Wheel { .. }) {
        if c.h.bind1.capturing.is_empty() {
            super::mouse::handle(ui, c, ev);
        }
        return;
    }
    if !c.h.bind1.capturing.is_empty() {
        match ev {
            MenuEv::Raw(pe) => {
                if c.h.bind1.capture(pe) {
                    ui.bind_left = 6.0;
                    if c.h.bind1.capturing.is_empty() {
                        ui.save_settings(c);
                    }
                }
            }
            MenuEv::Key { code, .. } if code == KEY_ESCAPE => c.h.bind1.cancel_capture(),
            _ => {}
        }
        labels(ui, c);
        return;
    }
    if let MenuEv::Key { code, ctrl, alt, .. } = ev {
        if let Some(l) = crate::padlayer::letter_of(code) {
            if alt {
                if !ctrl && crate::padlayer::alt_letter_in_menu(ui, c, l) {
                    return;
                }
            } else if !ctrl && crate::padlayer::run_letter(ui, c, l) {
                return;
            }
        }
    }
    let (button, key) = match ev {
        MenuEv::Btn { index, .. } => (index, -1),
        MenuEv::Key { code, .. } => (-1, code),
        _ => return,
    };
    let page = ui.menu.page.clone();
    let text_row = ui.menu.chosen() == "text_size" && (page == "settings" || ui.menu.guest || !crate::netplay::not_joiner());
    if [KEY_EQUAL, KEY_PLUS, KEY_KP_ADD].contains(&key) || (text_row && (button == jb::DPAD_RIGHT || key == KEY_RIGHT || button == jb::A || key == KEY_ENTER)) {
        c.h.text_step += 1;
        return;
    }
    if [KEY_MINUS, KEY_KP_SUBTRACT].contains(&key) || (text_row && (button == jb::DPAD_LEFT || key == KEY_LEFT)) {
        c.h.text_step -= 1;
        return;
    }
    if button == jb::DPAD_UP || key == KEY_UP {
        ui.menu.mv(-1);
    } else if button == jb::DPAD_DOWN || key == KEY_DOWN {
        ui.menu.mv(1);
    } else if button == jb::A || key == KEY_ENTER || key == KEY_KP_ENTER || key == KEY_SPACE {
        let w = ui.menu.chosen();
        choose_then_labels(ui, c, &w);
    } else if (page == "settings" || page == super::headpage::PAGE)
        && (button == jb::DPAD_LEFT || button == jb::DPAD_RIGHT || key == KEY_LEFT || key == KEY_RIGHT)
        && !["save_dir", "calibrate", "bindings", "scores", "back", super::headpage::ROW, "hd_status"].contains(&ui.menu.chosen().as_str())
        && !super::headpage::NO_STEP.contains(&ui.menu.chosen().as_str())
    {
        let w = ui.menu.chosen();
        choose_then_labels(ui, c, &w);
    } else if button == jb::LEFT_SHOULDER || button == jb::RIGHT_SHOULDER || key == KEY_BRACKETLEFT || key == KEY_BRACKETRIGHT {
        let step = if button == jb::RIGHT_SHOULDER || key == KEY_BRACKETRIGHT { 1 } else { -1 };
        if c.sim.m.step_session(step) {
            set_cam(c, "above");
            ui.menu.session = c.sim.m.session_name();
        }
    } else if button == jb::B || button == jb::START || key == KEY_ESCAPE {
        back(ui, c);
        labels(ui, c);
    }
}

pub fn choose_then_labels(ui: &mut Ui, c: &mut Ctx, w: &str) {
    if ui.menu.page == "main" && !ui.menu.guest && crate::settings::START_MODES.contains(&w) && c.h.s.start_mode != w {
        c.h.s.start_mode = w.to_string();
        ui.save_settings(c);
    }
    let before = ui.menu.note.clone();
    choose(ui, c, w);
    let said = ui.menu.note.clone();
    labels(ui, c);
    if vu_sim::fixes::menu_note_kept() && said != before && ui.menu.visible {
        ui.menu.note = said;
    }
}

pub fn back(ui: &mut Ui, c: &mut Ctx) {
    match ui.menu.page.as_str() {
        "folder" => leave_folder(ui, c, false),
        "bindings" => ui.menu.show_settings_at("bindings"),
        super::headpage::PAGE => ui.menu.show_settings_at(super::headpage::ROW),
        "scores" => ui.menu.show_settings(index_of(SETTINGS, "scores")),
        "log" => ui.menu.show_help_page(),
        "advanced" => ui.menu.show_levels(),
        "main" => ui.close_menu(c),
        _ => ui.menu.show_main(),
    }
}

pub fn set_cam(c: &mut Ctx, name: &str) {
    if let Some(i) = CAMERAS.iter().position(|x| *x == name) {
        c.cam.mode = i;
    }
}

pub fn set_first_person(ui: &mut Ui, c: &mut Ctx, on: bool) {
    c.h.s.headset = on;
    if crate::netplay::not_joiner() {
        c.sim.m.one_player = crate::headset::wanted(&c.h.s);
        if c.sim.m.practice.is_empty() && !c.sim.m.multi() {
            c.sim.m.switch_human();
        }
    }
    ui.save_settings(c);
}

fn default_cam(c: &mut Ctx) {
    c.cam.mode = c.cam.default_mode(c.sim.m.realism);
}

fn set_players(c: &mut Ctx, n: i64) {
    if n == 2 {
        c.h.set_players(&mut c.sim.m, 2);
    } else {
        c.sim.m.human_team2 = -1;
        c.sim.m.switch_human();
    }
}

fn pad2_missing(c: &Ctx) -> bool {
    c.h.pad2_device() < 0
}

fn cycle<T: PartialEq + Copy>(list: &[T], cur: T) -> T {
    let i = list.iter().position(|x| *x == cur).map_or(-1, |p| p as i64);
    list[((i + 1).rem_euclid(list.len() as i64)) as usize]
}

pub fn leave_network(ui: &mut Ui, week: bool) {
    ui.net_asks.push(NetAsk::Leave);
    if week {
        ui.quit = true;
    }
    ui.menu.note = "Leaving this game".into();
}

pub fn choose(ui: &mut Ui, c: &mut Ctx, what: &str) {
    let mut what = what.to_string();
    if (ui.menu.guest || !crate::netplay::not_joiner()) && !guest_may(&what) {
        ui.menu.note = "The host runs this game: only the host changes it (your own controls and view: Your settings)".into();
        return;
    }
    if ui.attract.is_some() && super::attract::ends_on(&what) {
        super::attract::end(ui, c);
    }
    if what == "my_settings" {
        ui.menu.show_settings(0);
        return;
    }
    if super::headpage::choose(ui, c, &what) {
        return;
    }
    if crate::aids::is_aid_row(&what) && crate::aids::ruled_off() {
        ui.menu.note = format!("{}: {} stays off", crate::aids::RULE_NOTE, if what == "cam_fixed" { "the camera up and down the field" } else { "Pause while throwing" });
        return;
    }
    if what == "aids_rule" {
        crate::aids::set_host_rule(!crate::aids::host_rule());
        ui.menu.note = if crate::aids::host_rule() { "Aids are off for everyone in your network game".into() } else { "Aids are allowed again in your network game".into() };
        labels(ui, c);
        return;
    }
    let hosting = ui.net.as_ref().is_some_and(|n| n.role == Some(crate::netplay::NetRole::Host) && n.host_started);
    if hosting && !ui.lobby.done && crate::settings::NET_GAMES.iter().any(|g| g.0 == what) {
        c.h.s.net_game = what.clone();
        ui.save_settings(c);
        ui.net_back_to_room = true;
        ui.close_menu(c);
        lobby::open_waiting(ui, c);
        ui.lobby.back_pending = true;
        return;
    }
    if ["speed", "speed_d", "wind", "wind_max", "wind_dir", "realism"].contains(&what.as_str()) && host_value(ui, &what).is_some() {
        ui.menu.note = format!("{}: the host's setting rules while you are in its game; yours comes back when you leave", host_setting_name(&what));
        return;
    }
    if what == "match" || what == "pickup" || what == "practice_go" || what == "ttb" || what == "ttb_adv" || what.starts_with("level_") || what.starts_with("p2_") || (what.starts_with("p_") && what != "p_game4_menu") {
        if lobby::wanted(ui, c) && !ui.lobby.done {
            lobby::open(ui, c, &what);
            return;
        }
    }
    if c.h.s.two_pads && ["match", "pickup", "practice"].contains(&what.as_str()) && !ui.lobby.done && !ui.lobby.signed_in {
        if vu_sim::fixes::two_pads_one_pad() && pad2_missing(c) {
            ui.menu.note = "Two game pads is on, but only one pad is plugged in: one player (Settings: Two game pads)".into();
        } else {
            what.push('2');
        }
    }
    if (["match2", "pickup2", "practice2"].contains(&what.as_str()) || what.starts_with("p2_")) && pad2_missing(c) {
        ui.menu.note = "Two players: plug in a second gamepad".into();
        return;
    }
    if ui.parked.is_some() && ["match", "match2", "pickup", "pickup2"].contains(&what.as_str()) {
        ui.parked = None;
        ui.menu.extra_main.clear();
    }
    let w = what.as_str();
    let starts = ["match", "match2", "pickup", "pickup2", "p_offence", "p_defence", "p_defence_drill", "p_mark_drill", "ttb", "ttb_adv", "p2_throw"].contains(&w)
        || w.starts_with("level_") || w.starts_with("p2_") || w.starts_with("watch:");
    if (starts || w.starts_with("p_")) && !w.starts_with("watch:") && (c.h.pick.wanted() || ui.net.as_ref().is_some_and(|n| n.role == Some(crate::netplay::NetRole::Host))) {
        c.h.pick.pending = true;
    }
    if (starts || w.starts_with("p_") || w == "resume") && !w.starts_with("watch:") && ui.net.as_ref().is_some_and(|n| n.role == Some(crate::netplay::NetRole::Host)) {
        let one = w.strip_prefix("p_").is_some_and(|k| crate::turns::ONE_PLAYER_PRACTICES.contains(&k));
        let solo = one || w.starts_with("level_") || w == "ttb" || w == "ttb_adv";
        ui.net_start = Some(solo);
    }
    if starts {
        ui.rec_end(c, false);
        if ui.watch.is_some() {
            ui.stop_watch(c);
        }
    }
    if let Some(path) = w.strip_prefix("watch:") {
        let path = path.to_string();
        ui.start_watch(c, &path);
        return;
    }
    if ["match", "match2", "pickup", "pickup2", "ttb", "ttb_adv"].contains(&w) || w.starts_with("p_") || w.starts_with("level_") || w.starts_with("p2_") {
        c.sim.m.practice_two = w.starts_with("p2_");
    }
    if ["match", "match2", "ttb", "ttb_adv"].contains(&w) || w.starts_with("p_") || w.starts_with("level_") || w.starts_with("p2_") {
        leave_pickup(ui, c);
    }
    if w == "p2_throw" {
        start_throw_practice(c, 1);
        ui.menu.show_main();
        ui.close_menu(c);
        return;
    }
    if w == "p_game4" || w == "p2_game4" {
        c.sim.m.start_practice("game4", 1);
        ui.want_scene = Some(true);
        set_players(c, if w == "p2_game4" { 2 } else { 1 });
        ui.rec_begin(c, "pickup");
        default_cam(c);
        ui.menu.show_main();
        ui.close_menu(c);
        return;
    }
    if let Some(k) = w.strip_prefix("p2_") {
        c.sim.m.start_practice(k, 1);
        set_cam(c, "above");
        ui.menu.show_main();
        ui.close_menu(c);
        return;
    }
    if let Some(a) = w.strip_prefix("lan:") {
        c.h.s.net_address = a.to_string();
        ui.save_settings(c);
        lobby::open_net(ui, c, "join", a);
        return;
    }
    match w {
        "multiplayer" | "players" => {
            ui.menu.visible = false;
            ui.lobby.signed_in = false;
            lobby::open(ui, c, "");
        }
        "last_game" => {
            ui.menu.visible = false;
            ui.last_game_open = true;
        }
        "analysis" => {
            if screens::open_analysis(ui, c) {
                ui.menu.show_main();
                ui.menu.visible = false;
            }
        }
        "replay_now" => {
            ui.close_menu(c);
            c.h.out.replay += 1;
        }
        "defender_view" => {
            ui.close_menu(c);
            c.h.out.defender_view = c.h.out.defender_view.wrapping_add(1);
        }
        "practice2" => ui.menu.show_two(),
        "resume" => ui.close_menu(c),
        "leave_seat" => {
            c.h.leave_second_seat(&mut c.sim.m);
            ui.close_menu(c);
            ui.say("You left this game: your side is the computer's again");
        }
        "leave_net" => leave_network(ui, crate::netplay::from_week_menu()),
        "swap_pads" => {
            c.h.swap_pads = !c.h.swap_pads;
            ui.menu.note = if c.h.swap_pads { "Pad 2 now plays White (the first seat), pad 1 the other team" } else { "Pad 1 plays White (the first seat) again" }.into();
        }
        "pickup" | "pickup2" => {
            ui.archive_run(c);
            c.sim.m.start_pickup(false);
            if c.sim.m.human_team >= 0 {
                c.sim.m.apply_wind_setting();
            }
            ui.want_scene = Some(true);
            set_players(c, if w == "pickup2" { 2 } else { 1 });
            ui.rec_begin(c, "pickup");
            default_cam(c);
            ui.close_menu(c);
        }
        "settings" => ui.menu.show_settings(0),
        "net_join" => {
            if c.h.s.net_address.is_empty() {
                ui.menu.note = "Type the host's address first (Address to join)".into();
            } else {
                let a = c.h.s.net_address.clone();
                lobby::open_net(ui, c, "join", &a);
            }
        }
        "net_game" => {
            c.h.s.net_game = crate::settings::net_game_next(&c.h.s.net_game);
            ui.save_settings(c);
            ui.menu.note = format!("A network game you host starts with {}", crate::settings::net_game_words(&c.h.s.net_game));
        }
        "net_host" => {
            lobby::open_net(ui, c, "host", "");
        }
        "net_off" => {
            ui.menu.note = if ui.net.is_some() { "The network game is closed: this computer plays on its own" } else { "No network game: this computer plays on its own" }.into();
            ui.net_asks.push(NetAsk::Single);
            ui.menu.net_on = false;
            ui.menu.show_main();
        }
        "net_addr" => {
            ui.menu.note = "The host's address (their private network address, e.g. 100.x.y.z):   (Enter: keep it, Esc: leave it)".into();
            ui.text_box = Some(TextBox { what: "net_addr".into(), text: c.h.s.net_address.clone() });
        }
        "net_name" => {
            ui.menu.note = "Your name (shown to the others):   (Enter: keep it, Esc: leave it)".into();
            let t = if c.h.s.net_name.is_empty() { default_name() } else { c.h.s.net_name.clone() };
            ui.text_box = Some(TextBox { what: "net_name".into(), text: t });
        }
        "save_here" => {
            c.h.s.save_games = true;
            c.h.s.save_asked = true;
            let _ = std::fs::create_dir_all(save_dir(c));
            ui.save_settings(c);
            ui.menu.show_main();
        }
        "save_choose" | "save_dir" => {
            let d = save_dir(c);
            let _ = std::fs::create_dir_all(&d);
            ui.menu.folder_from = ui.menu.page.clone();
            ui.menu.show_folder(&d, 0);
        }
        "folder_use" => {
            c.h.s.save_dir = ui.menu.folder.clone();
            c.h.s.save_games = true;
            c.h.s.save_asked = true;
            let _ = std::fs::create_dir_all(save_dir(c));
            ui.save_settings(c);
            leave_folder(ui, c, true);
        }
        "folder_cancel" => leave_folder(ui, c, false),
        "folder_up" => {
            let up = std::path::Path::new(&ui.menu.folder).parent().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
            if !up.is_empty() {
                ui.menu.show_folder(&up, 0);
            }
        }
        w if w.starts_with("folder_in:") => {
            let d = std::path::Path::new(&ui.menu.folder).join(&w["folder_in:".len()..]);
            ui.menu.show_folder(&d.to_string_lossy(), 0);
        }
        "save_off" => {
            c.h.s.save_games = false;
            c.h.s.save_asked = true;
            ui.save_settings(c);
            ui.menu.show_main();
        }
        "face_xy" | "face_ab" => {
            let (x, y) = if w == "face_xy" { ("x", "y") } else { ("a", "b") };
            if c.h.bind1.swapped(x, y) || c.h.bind1.standard(x, y) {
                c.h.bind1.swap(x, y);
            } else {
                let std = Bindings::new();
                for k in [x, y] {
                    let id = crate::bindings::control(k).unwrap().id;
                    if let Some(v) = std.map.get(id) {
                        c.h.bind1.map.insert(id, *v);
                    }
                }
            }
            ui.save_settings(c);
        }
        "save_games" => {
            c.h.s.save_games = !c.h.s.save_games;
            c.h.s.save_asked = true;
            ui.save_settings(c);
        }
        "watch" => {
            let dir = save_dir(c);
            let games = watch_list(&dir, !c.h.s.save_dir.is_empty());
            if games.is_empty() {
                ui.menu.note = format!("No saved games in {}", short_dir(&dir));
            } else {
                ui.menu.show_watch(games);
            }
        }
        "path" => {
            c.h.pad.show_path = !c.h.pad.show_path;
            c.h.pad.path_throw.clear();
            c.h.pad2.show_path = c.h.pad.show_path;
            c.h.pad2.path_throw.clear();
            c.sim.m.clear_preview();
            ui.save_settings(c);
        }
        "numbers" => {
            c.h.s.numbers = !c.h.s.numbers;
            ui.save_settings(c);
        }
        "device" => {
            c.h.cycle_controls();
            ui.menu.note = format!("Controls: {}", c.h.controls_name());
            ui.save_settings(c);
        }
        "keyboard" => {
            c.h.s.keyboard = !c.h.s.keyboard;
            c.h.keyboard = c.h.s.keyboard || crate::args::config().args.keyboard;
            c.h.pad.clear_held();
            c.h.follow_devices();
            ui.save_settings(c);
        }
        "throw_press" => {
            c.h.throw_on_press = !c.h.throw_on_press;
            c.h.s.throw_on_press = c.h.throw_on_press;
            for g in 0..2 {
                c.h.gp_mut(g).clear_throw(&mut c.sim.m);
            }
            ui.save_settings(c);
        }
        "pause_throw" => {
            c.h.pause_throw = !c.h.pause_throw;
            c.h.s.pause_throw = c.h.pause_throw;
            ui.save_settings(c);
        }
        "variety" => {
            let (a, b) = (c.h.pad.variety.on, c.h.pad2.variety.on);
            let (a, b) = if !variety_two(c) {
                (!a, false)
            } else {
                match (a, b) {
                    (false, false) => (true, false),
                    (true, false) => (false, true),
                    (false, true) => (true, true),
                    _ => (false, false),
                }
            };
            c.h.pad.variety.on = a;
            c.h.pad2.variety.on = b;
            c.h.s.throw_variety = a;
            c.h.s.throw_variety2 = b;
            ui.save_settings(c);
        }
        "intro_start" => {
            c.h.s.intro_at_start = !c.h.s.intro_at_start;
            ui.save_settings(c);
        }
        "own_slot" => {
            c.sim.m.own_slot = if c.sim.m.own_slot == 3 { 0 } else { 3 };
            ui.save_settings(c);
        }
        "own_line" => {
            c.sim.m.own_line = match c.sim.m.own_line.as_str() { "both" => "o", "o" => "d", _ => "both" }.to_string();
            ui.save_settings(c);
        }
        "cs_time" => {
            c.sim.m.cs_time = if c.sim.m.cs_time < 15.0 { 15.0 } else { 10.0 };
            ui.save_settings(c);
        }
        "auto_def" | "auto_def2" => {
            let second = what == "auto_def2" || (ui.menu.guest && crate::netplay::not_joiner());
            let v = if second { &mut c.h.s.auto_def2 } else { &mut c.h.s.auto_def };
            *v = !*v;
            ui.save_settings(c);
        }
        "goal_chalk" => {
            c.h.s.goal_chalk = !c.h.s.goal_chalk;
            ui.save_settings(c);
        }
        "auto_replays" => {
            c.h.s.auto_replays = !c.h.s.auto_replays;
            ui.save_settings(c);
        }
        "thrower_ctrl" => {
            c.sim.m.thrower_ctrl = !c.sim.m.thrower_ctrl;
            ui.save_settings(c);
        }
        "pull_self" => {
            c.sim.m.pull_self = !c.sim.m.pull_self;
            ui.save_settings(c);
        }
        "calibrate" => {
            if c.h.pad_device() < 0 {
                ui.menu.note = "Calibration: no gamepad connected".into();
            } else {
                ui.close_menu(c);
                calib::start(ui, c, true);
            }
        }
        "udbh" => {
            vu_sim::throw_bundle::set_udbh_on(!vu_sim::throw_bundle::udbh_on());
            ui.save_settings(c);
        }
        "key_chart" => {
            c.h.s.key_chart = !c.h.s.key_chart;
            ui.save_settings(c);
        }
        "fkeys" => {
            c.h.s.fkeys = !c.h.s.fkeys;
            c.h.fkeys = c.h.s.fkeys;
            ui.save_settings(c);
        }
        "local_groups" => {
            c.h.s.local_groups = (c.h.s.local_groups + 1) % 5;
            ui.save_settings(c);
        }
        "cam_fixed" => {
            c.h.s.cam_fixed = !c.h.s.cam_fixed;
            c.cam.cam_fixed = c.h.s.cam_fixed;
            default_cam(c);
            ui.save_settings(c);
        }
        "head_tracker" => {
            c.h.s.head_tracker = !c.h.s.head_tracker;
            ui.save_settings(c);
        }
        "headset" => {
            let on = !c.h.s.headset;
            set_first_person(ui, c, on);
        }
        "headset_look" => {
            c.h.s.headset_look = if c.h.s.headset_look == "tracker" { "stick".into() } else { "tracker".into() };
            ui.save_settings(c);
        }
        "head_gain" => {
            c.h.s.head_gain = crate::headset::next_gain(c.h.s.head_gain);
            ui.save_settings(c);
        }
        "headset_fov" => {
            c.h.s.headset_fov = crate::pano::Fov::from_key(&c.h.s.headset_fov).next().key().into();
            ui.save_settings(c);
        }
        "intro" => screens::start_intro(ui, c),
        "speed" => {
            c.sim.m.cycle_speed_of("offence");
            ui.save_settings(c);
        }
        "speed_d" => {
            c.sim.m.cycle_speed_of("defence");
            ui.save_settings(c);
        }
        "wind" => {
            let cur = c.sim.m.wind_mode.clone();
            let i = WIND_MODES.iter().position(|x| *x == cur).unwrap_or(0);
            c.sim.m.wind_mode = WIND_MODES[(i + 1) % WIND_MODES.len()].to_string();
            c.sim.m.apply_wind_setting();
            ui.save_settings(c);
        }
        "wind_max" => {
            c.sim.m.wind_max = cycle(&WIND_MAXES, c.sim.m.wind_max);
            c.sim.m.apply_wind_setting();
            ui.save_settings(c);
        }
        "wind_dir" => {
            c.sim.m.wind_dir = match c.sim.m.wind_dir {
                None => Some(0.0),
                Some(d) if d >= 315.0 => None,
                Some(d) => Some(((d / 45.0).floor() + 1.0) * 45.0),
            };
            c.sim.m.apply_wind_setting();
            ui.save_settings(c);
        }
        "no_hammers_game" => {
            c.sim.m.no_hammers[0] = !c.sim.m.no_hammers[0];
            ui.save_settings(c);
        }
        "no_hammers_pickup" => {
            c.sim.m.no_hammers[1] = !c.sim.m.no_hammers[1];
            ui.save_settings(c);
        }
        "realism" => {
            c.sim.m.cycle_realism();
            c.sim.m.apply_wind_setting();
            if c.sim.m.practice.is_empty() && ["thrower", "head"].contains(&c.cam.mode_name()) {
                default_cam(c);
            }
            ui.save_settings(c);
        }
        "two_pads" => {
            c.h.s.two_pads = !c.h.s.two_pads;
            c.h.two_pads = c.h.s.two_pads;
            ui.save_settings(c);
        }
        "monitors" => {
            c.h.s.monitors = if c.h.s.monitors == 2 { 1 } else { 2 };
            ui.save_settings(c);
        }
        "two_view" => {
            c.h.s.two_view = if c.h.s.two_view == "each" { "shared".into() } else { "each".into() };
            if c.sim.m.practice.is_empty() && ["thrower", "player"].contains(&c.cam.mode_name()) {
                default_cam(c);
            }
            ui.save_settings(c);
        }
        "bindings" => ui.menu.show_bindings(),
        "slot" => ui.bind_slot = ui.bind_slot % crate::bindings::SLOTS + 1,
        "save" => {
            ui.bind_msg = if c.h.bind1.save_slot(ui.bind_slot, &ui.dir) { format!("saved to profile {}", ui.bind_slot) } else { "could not save".into() };
        }
        "load" => {
            if c.h.bind1.load_slot(ui.bind_slot, &ui.dir) {
                ui.bind_msg = format!("profile {} loaded", ui.bind_slot);
                ui.save_settings(c);
            } else {
                ui.bind_msg = format!("profile {} is empty", ui.bind_slot);
            }
        }
        "defaults" => {
            c.h.bind1.defaults();
            ui.bind_msg = "the standard pad's bindings".into();
            ui.save_settings(c);
        }
        "resume" => ui.close_menu(c),
        "match" | "match2" => {
            ui.archive_run(c);
            c.sim.m.start_practice("", 1);
            set_players(c, if w == "match2" { 2 } else { 1 });
            c.sim.m.score = vec![0, 0];
            c.sim.m.start_point(1);
            c.sim.m.apply_wind_setting();
            default_cam(c);
            ui.rec_begin(c, "match");
            ui.close_menu(c);
        }
        "p_walk_def" => {
            c.sim.m.start_practice("walk_def", 1);
            set_cam(c, "turn");
            ui.menu.show_main();
            ui.close_menu(c);
        }
        "p_offence" | "p_defence" | "p_defence_drill" | "p_mark_drill" | "p_breakaway" | "p_leg_cut" => {
            c.sim.m.start_practice(&w[2..], 1);
            set_cam(c, "above");
            ui.menu.show_main();
            ui.close_menu(c);
        }
        "practice" => ui.menu.show_levels(),
        "practice_adv" => ui.menu.show_advanced(),
        "scores" => {
            let l = scores_page(ui, c);
            ui.menu.show_lines("scores", l);
        }
        "noop" => {}
        "ttb" | "ttb_adv" => {
            c.sim.m.start_ttb(w == "ttb_adv");
            set_cam(c, "above");
            ui.menu.show_main();
            ui.close_menu(c);
        }
        "back" => back_item(ui),
        "quit" => ui.quit = true,
        "controls" => {
            c.h.pad.scheme = if c.h.pad.scheme == "simple" { "full".into() } else { "simple".into() };
            c.h.pad2.scheme = c.h.pad.scheme.clone();
            ui.save_settings(c);
        }
        "help" => ui.menu.show_help_page(),
        "help_sheet" => {
            ui.close_menu(c);
            ui.help_open = true;
            c.h.pad.paused = true;
        }
        "log" => {
            let mut ev: Vec<String> = Vec::new();
            let evs = c.sim.m.events.clone();
            for i in (0..evs.len() as i64).rev() {
                if let vu_sim::var::Var::Dict(d) = evs.at(i) {
                    let t = d.get("t", 0.0f64).f() as i64;
                    ev.push(format!("{}:{:02}  {}", t / 60, t % 60, d.get("text", "").s()));
                }
            }
            if ev.is_empty() {
                ev.push("Nothing in the log yet".into());
            }
            ui.menu.show_lines("log", ev);
        }
        "demo" => screens::start_demo(ui, c),
        "pad_test" => {
            ui.close_menu(c);
            ui.pad_test = Some(padtest::PadTest::default());
            c.h.pad.paused = true;
        }
        "resume_match" => screens::resume_parked(ui, c),
        _ => {
            if let Some(id) = w.strip_prefix("bind_") {
                ui.bind_msg.clear();
                let dev = c.h.pad_device();
                let raw = c.h.devices.iter().find(|d| d.id == dev).map(|d| d.raw.clone());
                c.h.bind1.begin_capture(id, raw.as_ref());
                ui.bind_left = 6.0;
            }
            if let Some(l) = w.strip_prefix("level_") {
                start_throw_practice(c, l.parse().unwrap_or(1));
                ui.menu.show_main();
                ui.close_menu(c);
            }
            if w.starts_with("p_") {
                c.sim.m.start_practice(&w[2..], 1);
                set_cam(c, "above");
                ui.menu.show_main();
                ui.close_menu(c);
            }
        }
    }
}

fn leave_folder(ui: &mut Ui, c: &Ctx, chosen: bool) {
    let from = std::mem::take(&mut ui.menu.folder_from);
    if from == "save_prompt" {
        if chosen {
            ui.menu.show_main();
        } else {
            ui.menu.show_save_prompt(&short_dir(&save_dir(c)));
        }
    } else {
        ui.menu.show_settings(index_of(SETTINGS, "save_dir"));
    }
}

fn back_item(ui: &mut Ui) {
    match ui.menu.page.as_str() {
        "bindings" => ui.menu.show_settings_at("bindings"),
        super::headpage::PAGE => ui.menu.show_settings_at(super::headpage::ROW),
        "scores" => ui.menu.show_settings(index_of(SETTINGS, "scores")),
        "log" => ui.menu.show_help_page(),
        "advanced" => ui.menu.show_levels(),
        _ => ui.menu.show_main(),
    }
}

fn start_throw_practice(c: &mut Ctx, level: i64) {
    c.sim.m.start_practice("throw", level);
    set_cam(c, "above");
}

fn leave_pickup(ui: &mut Ui, c: &mut Ctx) {
    if c.sim.m.pickup {
        c.sim.m.end_pickup();
        ui.want_scene = Some(false);
    }
}

pub fn text_input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    let Some(tb) = ui.text_box.as_mut() else { return };
    match ev {
        MenuEv::Text(t) => tb.text.push_str(&t.chars().filter(|ch| !ch.is_control()).collect::<String>()),
        MenuEv::Key { code, .. } if code == KEY_BACKSPACE => {
            tb.text.pop();
        }
        MenuEv::Key { code, .. } if code == KEY_ESCAPE => {
            ui.text_box = None;
            ui.menu.note.clear();
        }
        MenuEv::Key { code, .. } if code == KEY_ENTER || code == KEY_KP_ENTER => {
            let tb = ui.text_box.take().unwrap();
            let t = tb.text.trim().to_string();
            if tb.what == "net_addr" {
                c.h.s.net_address = t;
            } else {
                c.h.s.net_name = t;
            }
            ui.menu.note.clear();
            ui.save_settings(c);
            labels(ui, c);
        }
        _ => {}
    }
}

pub fn draw_text_box(ui: &Ui, cv: &mut Canvas) {
    let Some(tb) = &ui.text_box else { return };
    let (cx, cy) = (cv.size.x * 0.5, cv.size.y * 0.5);
    cv.rect(cx - 300.0, cy + 120.0, 600.0, 44.0, Color::srgb(0.1, 0.1, 0.12));
    cv.frame(cx - 300.0, cy + 120.0, 600.0, 44.0, Color::srgb(0.4, 1.0, 0.5), 2.0);
    cv.text(cx - 290.0, cy + 152.0, 580.0, &format!("{}_", tb.text), 22.0, Color::WHITE, Align::Left);
}

pub struct Geo {
    pub o: (f32, f32),
    pub h: f32,
    pub row: f32,
    pub shown: usize,
}

pub fn geo(items: usize, size: bevy::prelude::Vec2) -> Geo {
    let shown = items.min(ROWS);
    let row = if shown <= 8 { 48.0 } else { 38.0 };
    let h = 226.0 + shown as f32 * row;
    Geo { o: ((size.x - W) * 0.5, (size.y - h) * 0.5), h, row, shown }
}

pub fn scrolled(top: usize, selected: usize, shown: usize) -> usize {
    if selected < top {
        selected
    } else if selected >= top + shown {
        selected + 1 - shown
    } else {
        top
    }
}

pub fn short_value(v: &str) -> String {
    for sep in [" (", ": ", "  ", ", "] {
        if let Some(i) = v.find(sep) {
            let head = v[..i].trim_end();
            if !head.is_empty() {
                if sep == "  " && v[i..].trim_start().starts_with(['■', '□']) {
                    continue;
                }
                return head.to_string();
            }
        }
    }
    v.to_string()
}

pub fn wrap_words(s: &str, width: f32, size: f32, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    let mut cur = String::new();
    for w in s.split_whitespace() {
        let t = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
        if measure(&t, size) > width && !cur.is_empty() && lines.len() + 1 < max {
            lines.push(std::mem::take(&mut cur));
            cur = w.to_string();
        } else {
            cur = t;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

pub fn draw(ui: &mut Ui, c: &mut Ctx, cv: &mut Canvas) {
    let _ = c;
    if ui.menu.page == super::headpage::PAGE {
        if let Some((_, v)) = super::headpage::labels(c, ui.tracker_busy).into_iter().find(|(k, _)| *k == "hd_status") {
            ui.menu.labels.insert("hd_status".into(), v);
        }
    }
    let size = cv.size;
    cv.rect(0.0, 0.0, size.x, size.y, Color::srgba(0.0, 0.0, 0.0, 0.45));
    let g = geo(ui.menu.items.len(), size);
    let (shown, row, h, o) = (g.shown, g.row, g.h, g.o);
    ui.menu.top = scrolled(ui.menu.top, ui.menu.selected, shown);
    crate::padlayer::draw_bar(ui, cv, o);
    let marks = crate::padlayer::row_parts(&ui.menu.items);
    let host_panel = ui.net.as_ref().is_some_and(|n| n.role == Some(crate::netplay::NetRole::Host) && n.players.len() > 1);
    let m = &mut ui.menu;
    cv.rect(o.0, o.1, W, h, Color::srgba(0.05, 0.12, 0.08, 0.92));
    cv.frame(o.0, o.1, W, h, Color::srgba(0.4, 1.0, 0.5, 0.8), 2.0);
    let title = match m.page.as_str() {
        "levels" => "PRACTICE", "advanced" => "PRACTICE: ADVANCED", "two" => "TWO PLAYERS: PRACTICE", "settings" => "SETTINGS", super::headpage::PAGE => "FIRST-PERSON VIEW: HEAD TRACKING AND TWO MONITORS",
        "bindings" => "GAMEPAD BINDINGS", "save_prompt" => "SAVING YOUR GAMES", "folder" => "WHERE TO SAVE YOUR GAMES", "watch" => "REPLAY A SAVED GAME", "scores" => "YOUR SCORES",
        "help" => "HELP", "log" => "THE LOG (NEWEST FIRST)", _ => "ULTIMATE",
    };
    cv.fit(o.0, o.1 + 46.0, title, Align::Center, W, 34.0, Color::WHITE);
    let desc = if m.page == "levels" || m.page == "advanced" { m.items.get(m.selected).and_then(|it| crate::practice_card::card_for(&it.0)) } else { None };
    if let Some(pc) = desc {
        let lines = crate::practice_card::wrap_with(pc.blurb, W - 80.0, 14.0, &mut |s, f| measure(s, f));
        let y0 = if lines.len() > 1 { 72.0 } else { 80.0 };
        for (n, l) in lines.iter().take(2).enumerate() {
            cv.fit(o.0 + 40.0, o.1 + y0 + n as f32 * 18.0, l, Align::Center, W - 80.0, 14.0, Color::srgb(0.9, 0.95, 0.7));
        }
    } else {
        cv.fit(o.0, o.1 + 76.0, &m.note, Align::Center, W, 15.0, Color::srgb(0.8, 0.9, 0.8));
    }
    let mut detail: Option<String> = None;
    for k in 0..shown {
        let i = m.top + k;
        let y = o.1 + 110.0 + k as f32 * row;
        let sel = i == m.selected;
        if sel {
            cv.rect(o.0 + 30.0, y - 4.0, W - 60.0, row - 8.0, Color::srgba(0.3, 0.9, 0.4, 0.35));
        }
        let ink = if sel { Color::WHITE } else { Color::srgb(0.85, 0.85, 0.85) };
        let id = &m.items[i].0;
        let label = &item_words(&m.items[i].1, c.h.hint_kind());
        let rec = m.records.get(label).copied();
        let sc_name = label.split(':').next().unwrap_or("").to_string();
        let base = y + row * 0.5;
        if m.levels && m.scores.contains_key(&sc_name) {
            crate::padlayer::fit_mn(cv, o.0 + 40.0, base, label, Align::Left, W - 220.0, 18.0, ink, marks[i].as_ref());
            cv.fit(o.0 + W - 210.0, base, &m.scores[&sc_name], Align::Right, 170.0, 15.0, Color::srgb(0.9, 0.95, 0.6));
        } else if (m.page == "scores" || m.page == "log") && id == "noop" {
            let head = label.to_uppercase() == *label;
            cv.fit(o.0 + 40.0, base, label, Align::Left, W - 80.0, if head { 17.0 } else { 16.0 }, if head { Color::srgb(0.6, 1.0, 0.6) } else { ink });
        } else if m.levels && rec.is_some() {
            let (pts, t) = rec.unwrap();
            crate::padlayer::fit_mn(cv, o.0 + 40.0, base, label, Align::Left, W - 200.0, 18.0, ink, marks[i].as_ref());
            cv.fit(o.0 + W - 190.0, base, &format!("{} scored · {}:{:02}", pts, t / 60, t % 60), Align::Right, 150.0, 15.0, Color::srgb(0.9, 0.95, 0.6));
        } else if let Some(full) = m.labels.get(id.as_str()) {
            let half = (W - 88.0) * 0.5;
            let too_wide = measure(full, 19.0) > half || measure(label, 19.0) + measure(full, 19.0) + 24.0 > W - 88.0;
            let shown_val = if too_wide { short_value(full) } else { full.clone() };
            if sel && shown_val != *full {
                detail = Some(full.clone());
            }
            let val = &shown_val;
            let vw = measure(val, 19.0).min(half);
            crate::padlayer::fit_mn(cv, o.0 + 44.0, base, label, Align::Left, W - 88.0 - vw - 16.0, 19.0, ink, marks[i].as_ref());
            cv.fit(o.0 + W - 44.0 - vw, base, val, Align::Right, vw, 19.0, if sel { Color::srgb(0.9, 0.95, 0.6) } else { Color::srgb(0.8, 0.9, 0.6) });
        } else {
            crate::padlayer::fit_mn(cv, o.0, base, label, Align::Center, W, if row > 40.0 { 22.0 } else { 20.0 }, ink, marks[i].as_ref());
        }
    }
    if detail.is_none() && m.page == "main" && !m.guest {
        detail = m.items.get(m.selected).and_then(|it| mode_line(&it.0)).map(str::to_string);
    }
    if let Some(d) = detail {
        let lines = wrap_words(&d, W - 110.0, 14.0, 2);
        for (n, l) in lines.iter().enumerate() {
            cv.fit(o.0 + 30.0, o.1 + h - 88.0 + n as f32 * 18.0, l, Align::Left, W - 60.0, 14.0, Color::srgb(0.9, 0.95, 0.75));
        }
    }
    if m.items.len() > shown {
        let dim = Color::srgb(0.7, 0.9, 0.7);
        cv.text(o.0 + W - 60.0, o.1 + 100.0, 30.0, if m.top > 0 { "▲" } else { "" }, 14.0, dim, Align::Left);
        cv.text(o.0 + W - 60.0, o.1 + 110.0 + shown as f32 * row, 30.0, if m.top + shown < m.items.len() { "▼" } else { "" }, 14.0, dim, Align::Left);
    }
    if !m.report.is_empty() && m.page == "main" && !host_panel {
        let side = 560f32.min(size.x - (o.0 + W) - 40.0);
        let rh = 54.0 + m.report.len() as f32 * 24.0;
        let (rw, rx, ry) = if side >= 300.0 {
            (side, o.0 + W + 20.0, o.1)
        } else if o.1 + h + 12.0 + rh <= size.y {
            (W, o.0, o.1 + h + 12.0)
        } else {
            (side, o.0 + W + 20.0, o.1)
        };
        if rw >= 180.0 {
        cv.rect(rx, ry, rw, rh, Color::srgba(0.05, 0.12, 0.08, 0.92));
        cv.frame(rx, ry, rw, rh, Color::srgba(1.0, 0.85, 0.4, 0.8), 2.0);
        cv.fit(rx + 12.0, ry + 32.0, "YOUR SCORES THIS SESSION", Align::Center, rw - 24.0, 22.0, Color::srgb(1.0, 0.9, 0.5));
        for (n, l) in m.report.iter().enumerate() {
            let col = if l.starts_with("Work on") {
                Color::srgb(1.0, 0.75, 0.5)
            } else if l.starts_with("TOTAL") || l.starts_with("Strongest") {
                Color::srgb(0.6, 1.0, 0.6)
            } else {
                Color::WHITE
            };
            cv.fit(rx + 16.0, ry + 60.0 + n as f32 * 24.0, l, Align::Left, rw - 32.0, 16.0, col);
        }
        }
    }
    if !m.prompt.is_empty() {
        cv.fit(o.0, o.1 + h - 56.0, &m.prompt, Align::Center, W, 17.0, Color::srgb(1.0, 0.85, 0.4));
    }
    let now = if m.session.is_empty() { "Not in practice".to_string() } else { format!("Now: {}", m.session) };
    let kind = c.h.hint_kind();
    cv.fit(o.0, o.1 + h - 32.0, &format!("{now}   {}: previous / next session", hints::hint(&SESSION, kind)), Align::Center, W, 13.0, Color::srgb(0.9, 0.95, 0.6));
    let foot = menu_foot(kind, &m.page, c.h.btn("a"), c.h.btn("b"));
    cv.fit(o.0, o.1 + h - 12.0, &foot, Align::Center, W, 13.0, Color::srgb(0.75, 0.8, 0.75));
}

pub fn auto_def_words(on: bool, kind: InputKind) -> String {
    if on {
        format!("ON: on defence the computer runs your player; {} takes over", hints::pick(kind, "a move key", "the stick"))
    } else {
        format!("OFF: on defence your player moves only when you move it ({})", hints::pick(kind, "arrows, WASD", "the left stick"))
    }
}

pub fn item_words(label: &str, kind: InputKind) -> String {
    if !kind.is_pad() {
        return label.to_string();
    }
    label.replace("Instant replay (R)", "Instant replay (R3)").replace(" (F4)", "")
}

pub const SESSION: Ctl = Ctl::new("[ / ]", "LB / RB");
pub const VIEW: Ctl = Ctl::new("C", "Back");

pub fn menu_foot(kind: InputKind, page: &str, a: &'static str, b: &'static str) -> String {
    let rows: Vec<(Ctl, &str)> = if page == "settings" || page == super::headpage::PAGE {
        vec![
            (Ctl::new("▲ ▼", "▲ ▼"), "move"),
            (Ctl::new("◀ ▶ or Enter", if a == "A" { "◀ ▶ or A" } else { "◀ ▶ or the use button" }), "change it"),
            (Ctl::new("Esc", if b == "B" { "B / Start" } else { "Start" }), "back"),
            (Ctl::pad("R3"), "point at anything"),
        ]
    } else {
        vec![
            (Ctl::new("arrows", "D-pad"), "move"),
            (Ctl::new("Enter", a), "choose"),
            (Ctl::new("Esc", if b == "B" { "B / Start" } else { "Start" }), if page == "main" { "close" } else { "back" }),
            (Ctl::pad("R3"), "point at anything"),
        ]
    };
    hints::legend_sep(kind, &rows, ": ", "   ")
}

#[allow(dead_code)]
fn _unused(_: &Match, _: Phase, _: &[&str; 4]) {
    let _ = PR_WINDS;
}

#[cfg(test)]
mod save_dir_tests {
    use super::*;
    #[test]
    fn long_values_get_a_short_form_and_wrap_in_two_lines() {
        assert_eq!(short_value("ON: through your player's eyes, the same player all game"), "ON");
        assert_eq!(short_value("head tracker: none found (the right stick turns your head)"), "head tracker: none found");
        assert_eq!(short_value(&crate::headset::gain_text(2.5)), "2.5x  ■■■■□□□");
        assert_eq!(short_value("NUMBER PAD"), "NUMBER PAD");
        let long = crate::headset::gain_text(2.5);
        let l = wrap_words(&long, W - 110.0, 14.0, 2);
        assert!(l.len() <= 2);
        assert_eq!(l.join(" "), long.split_whitespace().collect::<Vec<_>>().join(" "));
        assert!(measure(&l[0], 14.0) <= W - 110.0);
    }
    #[test]
    fn menu_panel_is_inside_every_window_size_we_check() {
        for (w, h) in [(1280.0, 720.0), (1600.0, 900.0), (1920.0, 1080.0), (3840.0, 2160.0)] {
            let g = geo(ROWS, bevy::prelude::Vec2::new(w, h));
            assert!(g.o.0 >= 0.0 && g.o.0 + W <= w);
        }
    }

    #[test]
    fn new_games_go_to_the_new_folder_and_old_ones_still_list() {
        let root = std::env::temp_dir().join(format!("vu_save_dir_test_{}", std::process::id()));
        let (new, old) = (root.join("sgw/Ultimate"), root.join("Documents/Vancouver Ultimate games"));
        std::fs::create_dir_all(&new).unwrap();
        std::fs::create_dir_all(&old).unwrap();
        let ext = record::EXT;
        std::fs::write(new.join(format!("20261202_0900_a_b_final.{ext}")), b"x").unwrap();
        std::fs::write(old.join(format!("20261130_2000_c_d_final.{ext}")), b"x").unwrap();
        std::fs::write(old.join(format!("20261203_1000_e_f_final.{ext}")), b"x").unwrap();
        let (n, o) = (new.to_string_lossy().into_owned(), old.to_string_lossy().into_owned());
        let names = |g: Vec<(String, String)>| g.into_iter().map(|(p, _)| std::path::Path::new(&p).file_name().unwrap().to_string_lossy().into_owned()).collect::<Vec<_>>();
        assert_eq!(names(watch_list_with(&n, false, &o)), vec![format!("20261203_1000_e_f_final.{ext}"), format!("20261202_0900_a_b_final.{ext}"), format!("20261130_2000_c_d_final.{ext}")]);
        assert_eq!(names(watch_list_with(&n, true, &o)).len(), 1);
        assert_eq!(std::fs::read_dir(&old).unwrap().count(), 2);
        assert!(default_save_dir().ends_with("/sgw/Ultimate") && old_save_dir().ends_with("/Documents/Vancouver Ultimate games"));
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod controls_row_tests {
    use crate::input::{Dev, Human};

    fn pads(h: &mut Human, names: &[&str]) {
        h.devices.clear();
        for (i, n) in names.iter().enumerate() {
            h.devices.push(Dev { id: i as i64, name: n.to_string(), raw: Default::default(), entity: None });
        }
    }

    #[test]
    fn controls_row_lists_keyboard_and_each_pad_and_takes_effect_at_once() {
        let mut h = Human::new(crate::args::init(true));
        h.s.device.clear();
        h.s.keyboard = false;
        h.keyboard = false;
        pads(&mut h, &["Pad Alpha", "Pad Beta", "Pad Beta", "Flight Stick Throttle"]);
        let o: Vec<String> = h.controls_options().into_iter().map(|(_, w)| w).collect();
        assert_eq!(o, ["Keyboard and mouse", "Pad Alpha", "Pad Beta", "Pad Beta #2"], "a stick is no pad; twins are told apart");
        assert_eq!(h.controls_name(), "Pad Alpha", "no choice: the first pad");
        assert_eq!(h.cycle_controls(), "Pad Beta");
        assert_eq!(h.pad_device(), 1, "the choice is the device at once");
        assert_eq!(h.cycle_controls(), "Pad Beta #2");
        assert_eq!(h.pad_device(), 2);
        assert_eq!(h.cycle_controls(), "keys");
        assert!(h.keyboard, "keyboard and mouse: keyboard mode");
        assert_eq!(h.controls_name(), "Keyboard and mouse");
        assert_eq!(h.cycle_controls(), "Pad Alpha");
        assert!(!h.keyboard);
        assert_eq!(h.pad_device(), 0);
        assert!(h.set_controls("Pad Beta"));
        pads(&mut h, &["Pad Alpha"]);
        assert_eq!(h.s.device, "Pad Beta");
        assert_eq!(h.pad_device(), 0);
        assert!(!h.set_controls("Pad Beta"), "not plugged in");
    }

    #[test]
    fn the_controls_choice_is_saved_with_the_settings() {
        let mut h = Human::new(crate::args::init(true));
        pads(&mut h, &["Pad Alpha", "Pad Beta"]);
        h.set_controls("Pad Beta");
        let back = crate::settings::Settings::from_config(&h.s.to_config(), true);
        assert_eq!(back.device, "Pad Beta");
        assert!(!back.keyboard);
        h.set_controls("keys");
        let back = crate::settings::Settings::from_config(&h.s.to_config(), true);
        assert!(back.keyboard);
    }
}

#[cfg(test)]
mod host_settings_tests {
    use super::*;
    use crate::netplay::{NetPhase, NetRole, NetStatus};

    #[test]
    fn a_guest_sees_the_hosts_settings_rule_and_its_own_come_back_on_leaving() {
        let cfg = crate::args::init(true);
        let dir = std::env::temp_dir().join(format!("vu_hostset_{}_{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = Ui::new(dir);
        let mut h = crate::input::Human::new(cfg);
        let mut sim = crate::sim::build_sim(1);
        let mut cam = crate::camera::CameraRig::default();
        h.s.speed = 0.5;
        h.s.speed_d = 0.5;
        sim.m.game_speed = 0.5;
        sim.m.game_speed_d = 0.5;
        let mut host_m = vu_sim::match_::Match::new(3, 0);
        host_m.game_speed = 1.0;
        host_m.game_speed_d = 1.0;
        let lines = host_setting_lines(&host_m);
        assert!(lines.contains(&"speed=100%".to_string()), "{lines:?}");
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        labels(&mut ui, &mut c);
        assert_eq!(ui.menu.labels["speed"], "50%", "not in a host's game: its own");
        ui.net = Some(NetStatus { role: Some(NetRole::Join), phase: NetPhase::Playing, host_started: true, host_settings: lines, ..Default::default() });
        labels(&mut ui, &mut c);
        assert_eq!(ui.menu.labels["speed"], "100%  (the host's setting)");
        assert_eq!(ui.menu.labels["speed_d"], "100%  (the host's setting)");
        let lines = super::super::join_step::settings_lines(ui.net.as_ref().unwrap());
        assert!(lines.contains(&"Speed on offence 100%: the host's setting".to_string()), "{lines:?}");
        choose(&mut ui, &mut c, "speed");
        assert!(ui.menu.note.contains("the host's setting rules"), "{}", ui.menu.note);
        assert_eq!(c.sim.m.game_speed, 0.5);
        c.sim.m.game_speed = 1.0;
        c.sim.m.game_speed_d = 1.0;
        crate::input::restore_own_settings(&mut c.sim.m, &c.h.s);
        ui.net = None;
        labels(&mut ui, &mut c);
        assert_eq!(ui.menu.labels["speed"], "50%");
        assert_eq!(ui.menu.labels["speed_d"], "50%");
    }

    #[test]
    fn a_guest_changes_its_own_settings_only() {
        let cfg = crate::args::init(true);
        let dir = std::env::temp_dir().join(format!("vu_guestset_{}_{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = Ui::new(dir);
        let mut h = crate::input::Human::new(cfg);
        h.persist = false;
        let mut sim = crate::sim::build_sim(1);
        let mut cam = crate::camera::CameraRig::default();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.menu.guest = true;
        ui.menu.show_main();
        let ids: Vec<&str> = ui.menu.items.iter().map(|i| i.0.as_str()).collect();
        assert!(ids.iter().all(|id| guest_may(id)), "a guest's menu offers nothing of the host's: {ids:?}");
        for id in ["speed", "wind", "realism", "own_slot", "thrower_ctrl", "pause_throw", "match", "pickup", "p_breakaway", "level_1", "ttb", "quit"] {
            assert!(!guest_may(id), "{id} is the host's");
        }
        let (speed, wind, thrower) = (c.sim.m.game_speed, c.sim.m.wind_mode.clone(), c.sim.m.thrower_ctrl);
        for id in ["speed", "wind", "thrower_ctrl", "match"] {
            ui.menu.note.clear();
            choose(&mut ui, &mut c, id);
            assert!(ui.menu.note.starts_with("The host runs this game"), "{id}: {}", ui.menu.note);
        }
        assert_eq!((c.sim.m.game_speed, c.sim.m.wind_mode.clone(), c.sim.m.thrower_ctrl), (speed, wind, thrower), "nothing of the game changed");
        assert!(!ui.quit);
        choose(&mut ui, &mut c, "quit");
        assert!(!ui.quit, "a guest does not quit the host's game");
        ui.menu.show_settings(0);
        let ids: Vec<String> = ui.menu.items.iter().map(|i| i.0.clone()).collect();
        assert!(ids.contains(&"throw_press".to_string()) && ids.iter().all(|id| guest_may(id)), "{ids:?}");
        let was = c.h.throw_on_press;
        choose(&mut ui, &mut c, "throw_press");
        assert_eq!(c.h.throw_on_press, !was, "the guest's own Throw on press changed");
        labels(&mut ui, &mut c);
        assert!(ui.menu.labels["throw_press"].starts_with(if was { "NO" } else { "YES" }), "{}", ui.menu.labels["throw_press"]);
    }
}
