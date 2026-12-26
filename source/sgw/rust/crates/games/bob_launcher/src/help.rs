// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_help::{Binding, Book, Device};

use crate::app::App;
use crate::model::{KeyAct, Screen, State};

use KeyAct::{Backspace, Card, Press, Zoom};

pub const KEYS: &[(&[&str], KeyAct)] = &[
    (&["Up"], Press("up")),
    (&["Down"], Press("down")),
    (&["Left"], Press("left")),
    (&["Right"], Press("right")),
    (&["PageUp"], Press("lt")),
    (&["PageDown"], Press("rt")),
    (&["Enter", "Space"], Press("a")),
    (&["Esc"], Press("b")),
    (&["Backspace", "Delete"], Backspace),
    (&["Tab"], Press("rb")),
    (&["Shift+Tab"], Press("lb")),
    (&["F1", "Alt+F1"], Card),
    (&["Ctrl+="], Zoom(1)),
    (&["Ctrl+-"], Zoom(-1)),
    (&["Ctrl+0"], Zoom(0)),
];

pub fn lookup(chord: &str) -> Option<KeyAct> {
    use bob_screens::help::split;
    let (mods, key) = split(chord);
    let find = |m: &Vec<String>| KEYS.iter().find(|(ks, _)| ks.iter().any(|k| split(k) == (m.clone(), key.clone()))).map(|e| e.1);
    if let Some(a) = find(&mods) {
        return Some(a);
    }
    let alnum = key.chars().count() == 1 && key.chars().all(|c| c.is_ascii_alphanumeric());
    let low = key.to_ascii_lowercase().chars().next().unwrap_or(' ');
    match mods.as_slice() {
        [] if alnum => Some(KeyAct::Letter(low)),
        [m] if m == "Alt" && alnum => Some(KeyAct::Alt(low)),
        [m] if m == "Shift" && alnum && key.chars().all(|c| c.is_ascii_alphabetic()) => Some(KeyAct::Letter(low)),
        [m] if m == "Shift" => find(&vec![]),
        _ => None,
    }
}

fn keys_of(act: KeyAct) -> Vec<&'static str> {
    KEYS.iter().filter(|(_, a)| *a == act).flat_map(|(ks, _)| ks.iter().copied().filter(|k| !k.starts_with("Alt+"))).collect()
}

fn key(act: KeyAct, what: &str, group: &str) -> Binding {
    Binding::keys(&keys_of(act), what).group(group)
}

pub const CONTEXTS: &[&str] = &["quick", "campaign", "campaign.period", "load", "replay", "settings", "menu", "seat", "running", "controls", "room", "flying"];

pub fn screen_context(st: &State) -> &'static str {
    match st.screen {
        Screen::Quick => "quick",
        Screen::Campaign if st.camp_step == 1 => "campaign.period",
        Screen::Campaign => "campaign",
        Screen::Load => "load",
        Screen::Replay => "replay",
        Screen::Settings => "settings",
        Screen::Menu => "menu",
        Screen::Seat => "seat",
        Screen::Running => "running",
        Screen::Controls => "controls",
    }
}

pub fn screen_of(ctx: &str) -> Option<(Screen, u8)> {
    Some(match ctx {
        "quick" => (Screen::Quick, 0),
        "campaign" => (Screen::Campaign, 0),
        "campaign.period" => (Screen::Campaign, 1),
        "load" => (Screen::Load, 0),
        "replay" => (Screen::Replay, 0),
        "settings" => (Screen::Settings, 0),
        "menu" => (Screen::Menu, 0),
        "seat" => (Screen::Seat, 0),
        "running" => (Screen::Running, 0),
        "controls" => (Screen::Controls, 0),
        _ => return None,
    })
}

pub fn room_bindings(host: bool) -> Vec<Binding> {
    let g = "Waiting room";
    let mut v = vec![];
    if host {
        v.push(key(Press("a"), "start the game", g));
    }
    v.push(key(Press("b"), if host { "back to the launcher" } else { "leave the waiting room" }, g));
    v.push(key(Card, "help (this page)", g));
    v.push(Binding::keys(&["Ctrl+=", "Ctrl+-", "Ctrl+0"], "text larger / smaller / normal").shown("Ctrl + / - / 0").group(g));
    v.push(Binding::mouse("Left", "the room's seats, boxes and buttons"));
    if host {
        v.push(Binding::pad("A", "start the game"));
    }
    v.push(Binding::pad("B", if host { "back to the launcher" } else { "leave the waiting room" }));
    v.push(Binding::pad("Back", "help (this page)"));
    v
}

pub fn screen_bindings(st: &State) -> Vec<Binding> {
    let ctx = screen_context(st);
    let g = "On this screen";
    let mut v = vec![];
    let rows = st.rows();
    if !rows.is_empty() {
        v.push(Binding::keys(&["Up", "Down"], if st.bottom().is_some() { "choose a row (below the last: the button)" } else { "choose a row" }).group(g));
    }
    let choice = rows.iter().any(|r| r.kind == crate::model::RowKind::Choice) || ctx == "controls";
    if choice {
        v.push(Binding::keys(&["Left", "Right"], if ctx == "controls" { "choose from the list" } else { "change the value" }).group(g));
    }
    let enter = match ctx {
        "campaign" => "take the side",
        "campaign.period" => "start the campaign",
        "load" => "choose the saved game (the button loads it)",
        "replay" => "open the recording",
        "running" => "stop the game",
        "controls" => "use the row (a capture: move the control)",
        _ => "use the row or the button (start, open, change)",
    };
    v.push(key(Press("a"), enter, g));
    let esc = match ctx {
        _ if st.running.is_some() => "",
        "controls" => "stop a capture, else back to Settings",
        "campaign.period" => "back to the side",
        "menu" => "close the menu",
        "seat" => "leave",
        "quick" => "leave the launcher",
        _ => "back to the first screen",
    };
    if !esc.is_empty() {
        v.push(key(Press("b"), esc, g));
    }
    if rows.len() > 8 {
        v.push(key(Press("lt"), "eight rows up", g));
        v.push(key(Press("rt"), "eight rows down", g));
    }
    if ctx == "controls" {
        v.push(key(Backspace, "clear the row", g));
    }
    v.push(Binding::keys(&["Tab", "Shift+Tab"], "next / previous control").group(g));
    let (tabs, marks) = st.marks();
    for (i, t) in st.tabs().iter().enumerate() {
        if let Some(c) = tabs.get(i).and_then(|p| p.1.chars().next()) {
            let c = c.to_ascii_uppercase();
            v.push(Binding::key(&format!("Alt+{c}"), &format!("show {}", t.title())).group("Screens"));
        }
    }
    let mut seen: Vec<char> = vec![];
    for (i, p) in marks.iter().enumerate() {
        let Some(c) = p.1.chars().next().map(|c| c.to_ascii_uppercase()) else { continue };
        if seen.contains(&c) || !c.is_ascii_alphanumeric() {
            continue;
        }
        seen.push(c);
        let what = match rows.get(i) {
            Some(r) if r.kind == crate::model::RowKind::Choice => format!("{}: next value", r.label),
            Some(r) => r.label.clone(),
            None => st.bottom().map_or(String::new(), |b| b.label.to_string()),
        };
        if !what.is_empty() {
            v.push(Binding::key(&c.to_string(), &what).group("Rows"));
        }
    }
    let w = "The window";
    v.push(key(Card, "help (this page)", w));
    v.push(Binding::keys(&["Ctrl+=", "Ctrl+-", "Ctrl+0"], "text larger / smaller / normal").shown("Ctrl + / - / 0").group(w));
    v.push(Binding::key("F11", "full screen and back").group(w));
    v.push(Binding::mouse("Left", "a screen's tab, a row, a value's < and >, the button"));
    v.push(Binding::mouse("Wheel", "scroll the rows"));
    let b = iq_pad::buttons::DEFAULT;
    v.push(Binding::pad("Dpad", if choice { "choose a row; left / right: change it" } else { "choose a row" }));
    v.push(Binding::pad(iq_ui::help::pad_id(b.use_), enter));
    if !esc.is_empty() {
        v.push(Binding::pad(iq_ui::help::pad_id(b.back), esc));
    }
    if rows.len() > 8 {
        v.push(Binding::new(Device::Pad, &["LT", "RT"], "eight rows up / down"));
    }
    if ctx == "controls" {
        v.push(Binding::pad("X", "clear the row"));
    }
    let screens = st.tabs().len() > 1;
    for x in iq_ui::help::suite_pad(&b, screens) {
        if x.keys[0] == iq_ui::help::pad_id(b.menu) && (st.guest || st.running.is_some()) {
            continue;
        }
        v.push(x);
    }
    v
}

pub fn bindings(st: &mut State, ctx: &str, host: bool) -> Vec<Binding> {
    match ctx {
        "flying" => bob_screens::help::flight_bindings(),
        "room" => room_bindings(host),
        _ => {
            let Some((s, step)) = screen_of(ctx) else { return vec![] };
            let (s0, k0) = (st.screen, st.camp_step);
            st.screen = s;
            st.camp_step = step;
            let v = screen_bindings(st);
            st.screen = s0;
            st.camp_step = k0;
            v
        }
    }
}

pub fn book(st: &mut State) -> Book {
    let mut ctx: Vec<(&str, Vec<Binding>)> = CONTEXTS.iter().map(|c| (*c, bindings(st, c, true))).collect();
    ctx.extend(bob_screens::help::screen_contexts());
    bob_screens::help::book_with(&ctx)
}

pub fn devices(ctx: &str, pad: bool) -> Vec<Device> {
    let mut v = bob_screens::help::devices(pad);
    if ctx == "flying" {
        v.retain(|d| *d != Device::Mouse);
        v.push(Device::Stick);
    }
    v
}

fn stick_here(st: &State) -> bool {
    !st.store.conf.joystick.is_empty() || std::fs::read_dir("/dev/input").is_ok_and(|d| d.flatten().any(|e| e.file_name().to_string_lossy().starts_with("js")))
}

impl App {
    pub fn help_context(&self) -> String {
        if self.room.is_some() {
            "room".into()
        } else {
            screen_context(&self.st).into()
        }
    }

    pub fn help_open(&mut self, ctx: &str) {
        if self.help.book.find("commands.card").is_none() {
            self.help.book = book(&mut self.st);
        }
        let host = self.room.as_ref().is_none_or(|r| r.is_host);
        let b = bindings(&mut self.st, ctx, host);
        let pad = self.pad_on && self.kind().is_pad();
        let kind = if pad {
            iq_pad::InputKind::Pad
        } else if ctx == "flying" && stick_here(&self.st) {
            iq_pad::InputKind::Joystick
        } else {
            iq_pad::InputKind::KeyboardMouse
        };
        self.help.open_for(ctx, b, &devices(ctx, pad), kind);
        self.st.card_open = true;
    }

    pub fn help_sync(&mut self) {
        if self.st.card_open && !self.help.open {
            let ctx = self.help_context();
            self.help_open(&ctx);
        } else if !self.st.card_open && self.help.open {
            self.help.close();
        }
    }

    pub fn help_key(&mut self, text: &str, ctrl: bool, shift: bool) -> bool {
        if !self.help.open || !iq_ui::help::help_takes(text, ctrl) {
            return false;
        }
        if let Some(k) = iq_ui::help::key_of(text, shift) {
            if self.help.key(k) == iq_help::Outcome::Close {
                self.help.close();
                self.st.card_open = false;
            }
        }
        true
    }

    pub fn help_pad(&mut self, name: &str) -> bool {
        if !self.help.open {
            return false;
        }
        if let Some(k) = iq_help::pad_key(name) {
            if self.help.key(k) == iq_help::Outcome::Close {
                self.help.close();
                self.st.card_open = false;
            }
        }
        true
    }

    pub fn help_click(&mut self, c: iq_help::Click) {
        if self.help.click(c) == iq_help::Outcome::Close {
            self.help.close();
            self.st.card_open = false;
        }
    }
}
