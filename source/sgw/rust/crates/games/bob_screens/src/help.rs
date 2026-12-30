// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_help::{Binding, Book, Device};

use crate::model::State;
use crate::proto::ScreenData;

pub const BOOK: &str = include_str!("../help/bob.md");

pub const LAUNCHER_CARD: &str = "Combat Flight Sim 1940 launcher\n\
Up / Down  choose a row (below the last: the button)    Left / Right  change the value      Enter or Space  use the row (start, open, change)\n\
Alt + a screen's underlined letter  show that screen      an underlined letter  use that row\n\
Esc  back (from the first screen: leave)      Tab / Shift+Tab  next / previous control      Ctrl + / - / 0  text size\n\
Pilot name: type, Enter finishes\n\
\n\
Pad: D-pad  choose / change      A  use      B  back      Y  next screen      Start  menu";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyAct {
    Press(&'static str),
    Letter(char),
    Zoom(i32),
    Card,
    Ignore,
}

pub fn translate(text: &str, ctrl: bool, alt: bool) -> KeyAct {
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
        return text.chars().next().filter(|c| c.is_alphanumeric()).map_or(KeyAct::Ignore, KeyAct::Letter);
    }
    if is(Key::UpArrow) { KeyAct::Press("up") }
    else if is(Key::DownArrow) { KeyAct::Press("down") }
    else if is(Key::LeftArrow) { KeyAct::Press("left") }
    else if is(Key::RightArrow) { KeyAct::Press("right") }
    else if is(Key::PageUp) { KeyAct::Press("lt") }
    else if is(Key::PageDown) { KeyAct::Press("rt") }
    else if is(Key::Return) || text == "\r" || text == " " { KeyAct::Press("a") }
    else if is(Key::Escape) { KeyAct::Press("b") }
    else if is(Key::Tab) { KeyAct::Press("rb") }
    else if is(Key::Backtab) { KeyAct::Press("lb") }
    else { text.chars().next().filter(|c| c.is_alphanumeric() && text.chars().count() == 1).map_or(KeyAct::Ignore, KeyAct::Letter) }
}

use KeyAct::{Card, Press, Zoom};

pub const KEYS: &[(&[&str], KeyAct)] = &[
    (&["Up"], Press("up")),
    (&["Down"], Press("down")),
    (&["Left"], Press("left")),
    (&["Right"], Press("right")),
    (&["PageUp"], Press("lt")),
    (&["PageDown"], Press("rt")),
    (&["Enter", "Space"], Press("a")),
    (&["Esc"], Press("b")),
    (&["Tab"], Press("rb")),
    (&["Shift+Tab"], Press("lb")),
    (&["F1", "Alt+F1"], Card),
    (&["Ctrl+="], Zoom(1)),
    (&["Ctrl+-"], Zoom(-1)),
    (&["Ctrl+0"], Zoom(0)),
];

pub fn lookup(chord: &str) -> Option<KeyAct> {
    let (mods, key) = split(chord);
    if let Some(e) = KEYS.iter().find(|(ks, _)| ks.iter().any(|k| split(k) == (mods.clone(), key.clone()))) {
        return Some(e.1);
    }
    let alnum = key.chars().count() == 1 && key.chars().all(|c| c.is_ascii_alphanumeric());
    match mods.as_slice() {
        [] if alnum => Some(KeyAct::Letter(key.to_ascii_lowercase().chars().next().unwrap())),
        [m] if m == "Alt" && alnum => Some(KeyAct::Letter(key.to_ascii_lowercase().chars().next().unwrap())),
        [m] if m == "Shift" && alnum && key.chars().all(|c| c.is_ascii_alphabetic()) => Some(KeyAct::Letter(key.to_ascii_lowercase().chars().next().unwrap())),
        [m] if m == "Shift" => KEYS.iter().find(|(ks, _)| ks.iter().any(|k| split(k) == (vec![], key.clone()))).map(|e| e.1),
        _ => None,
    }
}

pub fn split(chord: &str) -> (Vec<String>, String) {
    let mut p: Vec<String> = iq_help::bind::split_chord(chord).iter().map(|x| iq_help::bind::canonical(Device::Keyboard, x).unwrap_or_else(|| x.clone())).collect();
    let key = p.pop().unwrap_or_default();
    (p, key)
}

fn keys_of(act: KeyAct) -> Vec<&'static str> {
    KEYS.iter().filter(|(_, a)| *a == act).flat_map(|(ks, _)| ks.iter().copied().filter(|k| !k.starts_with("Alt+"))).collect()
}

fn key(act: KeyAct, what: &str, group: &str) -> Binding {
    let ks = keys_of(act);
    Binding::keys(&ks, what).group(group)
}

pub const FLIGHT_KEYS: &[(&str, &[&str], &str)] = &[
    ("fire", &["Space"], "fire the guns"),
    ("bombs", &["B"], "drop bombs"),
    ("view_cockpit", &["F7"], "view: cockpit"),
    ("view_outside", &["F6"], "view: outside"),
    ("view_chase", &["F9"], "view: chase"),
    ("padlock", &["Enter"], "padlock: the view locks on the nearest enemy"),
    ("padlock_grid", &["S"], "quick padlock: the nearest enemy in the centre square of the screen (S again: off)"),
    ("padlock_view", &["Ctrl+F6"], "bogie view: the padlocked aircraft from outside, looking back at you (Ctrl+F6 again: back; also in a replay)"),
    ("turn_left", &["Num4"], "turn the view left"),
    ("turn_right", &["Num6"], "turn the view right"),
    ("turn_up", &["Num8"], "turn the view up"),
    ("turn_down", &["Num2"], "turn the view down"),
    ("look_back", &["Ctrl+2"], "look back"),
    ("look_left", &["Ctrl+4"], "look left"),
    ("look_right", &["Ctrl+6"], "look right"),
    ("look_up", &["Ctrl+5"], "look up"),
    ("look_forward", &["Ctrl+8"], "look forward"),
    ("gear", &["G"], "undercarriage up / down"),
    ("flaps_up", &["F"], "flaps up"),
    ("flaps_down", &["V"], "flaps down"),
    ("brakes", &[",", "."], "wheel brakes (held; a controller holds both)"),
    ("start_engine", &["Ctrl+S"], "start the engine"),
    ("engine_mgmt", &["Alt+M"], "engine management: simple / complex"),
    ("help", &["Ctrl+H"], "the game's start help"),
    ("radio", &["R"], "radio messages"),
    ("map", &["M"], "map"),
    ("pause", &["P"], "pause"),
];

pub const FLIGHT_PAD: &[(&str, &str, &str)] = &[
    ("roll", "LS", "left / right: roll"),
    ("pitch", "LS", "forward / back: pitch"),
    ("rudder", "RS", "left / right: rudder"),
    ("throttle", "RS", "push: throttle open"),
    ("fire", "A", "fire the guns"),
    ("padlock", "X", "padlock on the nearest enemy"),
    ("bombs", "Start", "drop bombs"),
    ("start_engine", "Y", "start the engine"),
    ("help", "Back", "the game's start help"),
    ("turn_left", "DpadLeft", "turn the view left"),
    ("turn_right", "DpadRight", "turn the view right"),
    ("turn_up", "DpadUp", "turn the view up"),
    ("turn_down", "DpadDown", "turn the view down"),
];

pub const FLIGHT_STICK: &[(&str, &str, &str)] = &[
    ("roll", "StickX", "roll"),
    ("pitch", "StickY", "pitch"),
    ("rudder", "Rudder", "rudder (the stick's twist, or pedals)"),
    ("throttle", "ThrottleLever", "throttle (forward: open)"),
    ("fire", "Trigger", "fire the guns"),
    ("padlock", "Button3", "padlock on the nearest enemy"),
    ("turn_left", "Hat", "turn the view (left, right, up, down)"),
    ("turn_right", "Hat", "turn the view (left, right, up, down)"),
    ("turn_up", "Hat", "turn the view (left, right, up, down)"),
    ("turn_down", "Hat", "turn the view (left, right, up, down)"),
];

pub fn flight_bindings() -> Vec<Binding> {
    let mut v: Vec<Binding> = FLIGHT_KEYS
        .iter()
        .map(|(_, ks, what)| {
            let b = Binding::keys(ks, what).group("Flying");
            if ks.len() == 2 { b.shown(", and . (together)") } else { b }
        })
        .collect();
    let mut add = |dev: Device, ctl: &str, what: &str| {
        if let Some(b) = v.iter_mut().find(|b| b.device == dev && b.keys == [ctl.to_string()]) {
            if !b.action.split("; ").any(|a| a == what) {
                b.action = format!("{}; {what}", b.action);
            }
        } else {
            v.push(Binding::new(dev, &[ctl], what));
        }
    };
    for (_, c, w) in FLIGHT_PAD {
        add(Device::Pad, c, w);
    }
    for (_, c, w) in FLIGHT_STICK {
        add(Device::Stick, c, w);
    }
    v
}

pub const CONTEXTS: &[&str] = &[
    "enddayreview", "orders", "debrief", "rafdirectives", "lwdirectives", "intercept", "planresults", "briefing", "campdebrief", "squadlist",
    "geschwaderlist", "squadrondetails", "bases", "weather", "logbook", "targetlist", "missionfolder", "hostiles", "acalloc", "review",
    "mapfilter", "loadsave", "strip", "zoomlevel", "dossier", "route", "takeover", "timecontrol", "message", "msgbox", "diary", "tote",
    "task", "taskunits", "textentry", "flight", "seats", "waypoint", "unitpick", "targetpick", "thumbnail", "pageform", "detail", "typing",
];

pub fn context_of(st: &State) -> String {
    if st.text_editing() {
        return "typing".into();
    }
    if matches!(st.data, ScreenData::Table(_)) && st.view.dossier {
        return "detail".into();
    }
    st.data.name().to_string()
}

pub fn bindings(st: &State) -> Vec<Binding> {
    let ctx = context_of(st);
    let g = "On this screen";
    let mut v = vec![];
    let table = match &st.data {
        ScreenData::Table(t) => Some(t),
        _ => None,
    };
    match ctx.as_str() {
        "typing" => {
            let letters: Vec<String> = ('A'..='Z').chain('0'..='9').map(|c| c.to_string()).chain(["Space".to_string()]).collect();
            let l: Vec<&str> = letters.iter().map(|s| s.as_str()).collect();
            v.push(Binding::keys(&l, "type at the caret").shown("A-Z, 0-9, Space").group("Typing"));
            v.push(Binding::key("Backspace", "delete before the caret").group("Typing"));
            v.push(Binding::key("Delete", "delete after the caret").group("Typing"));
            v.push(Binding::keys(&["Left", "Right"], "move the caret").group("Typing"));
            v.push(Binding::keys(&["Up", "Down"], "change the letter before the caret").group("Typing"));
            v.push(Binding::key("Enter", "done").group("Typing"));
            v.push(Binding::key("Esc", "put the old text back").group("Typing"));
            v.push(Binding::pad("Dpad", "up / down: the letter; left / right: the caret"));
            v.push(Binding::pad("A", "done"));
            v.push(Binding::pad("B", "put the old text back"));
        }
        "detail" => {
            v.push(Binding::keys(&["Up", "Down"], "page the text").group(g));
            v.push(key(Press("lt"), "page the text up", g));
            v.push(key(Press("rt"), "page the text down", g));
            v.push(key(Press("b"), "back to the list", g));
            v.push(Binding::pad("Dpad", "page the text"));
            v.push(Binding::pad("B", "back to the list"));
            v.push(Binding::new(Device::Pad, &["LT", "RT"], "page the text"));
        }
        _ if table.is_some() => {
            let t = table.unwrap();
            let seats = t.name == "seats" && t.buttons.iter().any(|b| b == "leavegame");
            v.push(Binding::keys(&["Up", "Down"], "move: the filters, the column titles, the rows").group(g));
            v.push(Binding::keys(&["Left", "Right"], if seats { "Seats, Players or Chat" } else if t.tabs.len() > 1 { "the page, or a filter's value" } else { "a filter's value, or a column" }).group(g));
            v.push(key(Press("a"), if t.open { "sort by the column, change the filter, or open the row" } else { "sort by the column, or change the filter" }, g));
            v.push(Binding::new(Device::Keyboard, &["Tab", "Shift+Tab"], "next / previous control (on a filter: its next / previous value)").group(g));
            if !seats {
                v.push(key(Press("b"), "close", g));
            }
            v.push(Binding::pad("Dpad", "move, as the arrows"));
            v.push(Binding::pad("A", "use: sort, change, open"));
            if !seats {
                v.push(Binding::pad("B", "close"));
            }
            v.push(Binding::new(Device::Pad, &["LB", "RB"], "previous / next control (on a filter: its value)"));
            for c in &t.commands {
                let name = t.tabs.iter().flat_map(|x| x.rows.iter()).find(|r| r.id == c.row).and_then(|r| r.cells.first().cloned()).unwrap_or_else(|| c.key.clone());
                let m = c.mn.to_ascii_uppercase();
                v.push(Binding::keys(&[format!("Alt+{m}").as_str(), m.to_string().as_str()], &name).group("Commands"));
            }
        }
        _ => {
            match &st.data {
                ScreenData::EndDay(_) => {
                    v.push(Binding::keys(&["Up", "Down"], "choose a message").group(g));
                    v.push(key(Press("lt"), "page the text up", g));
                    v.push(key(Press("rt"), "page the text down", g));
                    v.push(key(Press("a"), "use the button in focus (OK)", g));
                }
                ScreenData::Briefing(_) => {
                    v.push(Binding::keys(&["Up", "Down"], "choose the unit").group(g));
                    v.push(Binding::keys(&["Left", "Right"], "choose your seat").group(g));
                    v.push(key(Press("a"), "use: select, or the button in focus", g));
                }
                ScreenData::PlanResults(_) => {
                    v.push(Binding::keys(&["Up", "Down"], "scroll the list").group(g));
                    v.push(Binding::keys(&["Left", "Right"], "choose a button").group(g));
                    v.push(key(Press("a"), "use the button in focus", g));
                }
                ScreenData::Thumbnail(_) => {
                    v.push(Binding::keys(&["Up", "Down", "Left", "Right"], "move the map (the red box) an eighth of the picture").group(g));
                    v.push(key(Press("a"), "centre the map on the red box", g));
                    v.push(key(Press("b"), "close", g));
                }
                ScreenData::Directives(d) if d.name == "msgbox" => {
                    v.push(Binding::keys(&["Left", "Right"], "choose a button").group(g));
                    v.push(key(Press("a"), "use the button in focus", g));
                    v.push(key(Press("b"), "answer as the game's Esc does", g));
                }
                _ if st.is_editable_form() => {
                    v.push(Binding::keys(&["Up", "Down"], "choose a row").group(g));
                    v.push(Binding::keys(&["Left", "Right"], "change the value (on the buttons: choose one)").group(g));
                    v.push(key(Press("a"), "the next value (a tick flips), or the button in focus", g));
                    if matches!(&st.data, ScreenData::Directives(d) if d.live) {
                        v.push(key(Press("b"), "close", g));
                    }
                }
                _ if st.has_form() => {
                    v.push(Binding::keys(&["Up", "Down"], "scroll").group(g));
                    v.push(key(Press("a"), "use the button in focus (OK)", g));
                }
                _ => {
                    v.push(key(Press("a"), "use the button in focus (OK)", g));
                }
            }
            v.push(Binding::pad("Dpad", "move, as the arrows"));
            v.push(Binding::pad("A", "use"));
            if st.body().is_some() || st.has_list() {
                v.push(Binding::new(Device::Pad, &["LT", "RT"], "page the text"));
            }
        }
    }
    if ctx != "typing" {
        let mut seen: Vec<String> = vec![];
        for b in st.buttons() {
            let m = b.mn.to_ascii_uppercase();
            if m.is_empty() || seen.contains(&m) {
                continue;
            }
            seen.push(m.clone());
            v.push(Binding::keys(&[format!("Alt+{m}").as_str(), m.as_str()], &b.label()).group("Buttons"));
        }
    }
    let w = "The window";
    v.push(key(Card, "help (this page)", w));
    v.push(Binding::keys(&["Ctrl+=", "Ctrl+-", "Ctrl+0"], "text larger / smaller / normal").shown("Ctrl + / - / 0").group(w));
    v.push(Binding::key("F11", "full screen and back").group(w));
    v.push(Binding::mouse("Left", "use a row, a button, a page, a filter or a column title"));
    v.push(Binding::mouse("Wheel", "scroll the list or the text"));
    let b = iq_pad::buttons::DEFAULT;
    v.push(Binding::pad(iq_ui::help::pad_id(b.card), "help (this page)"));
    v.push(Binding::pad(iq_ui::help::pad_id(b.open), "pick mode: a 3x3 grid on your screen (D-pad: square, A: its points, A: press it, B: back)"));
    v.push(Binding::pad(iq_ui::help::pad_id(b.sub), "while picking: a finer grid inside the square"));
    v
}

pub fn book_with(contexts: &[(&str, Vec<Binding>)]) -> Book {
    let mut b = Book::parse(BOOK).expect("help/bob.md");
    let mut all: Vec<(&str, Vec<Binding>)> = contexts.to_vec();
    if !all.iter().any(|(c, _)| *c == "flying") {
        all.push(("flying", flight_bindings()));
    }
    iq_help::add_command_topics(&mut b, &all);
    b.add(Some("commands"), "commands.card", "All keys in one list: the launcher", LAUNCHER_CARD);
    b.add(Some("commands"), "commands.card_screens", "All keys in one list: the plain screens", crate::app::CARD_LINES);
    b
}

pub fn book() -> Book {
    book_with(&screen_contexts())
}

pub fn screen_contexts() -> Vec<(&'static str, Vec<Binding>)> {
    CONTEXTS.iter().filter_map(|c| sample_state(c).map(|st| (*c, bindings(&st)))).collect()
}

pub fn sample_state(ctx: &str) -> Option<State> {
    let (name, key) = match ctx {
        "detail" => ("bases", "bases"),
        "typing" => ("textentry", "textentry"),
        c => (c, c),
    };
    let d = crate::proto::sample(key)?;
    let mut st = State::new(ScreenData::parse(name, &d).ok()?);
    st.primary_first();
    match ctx {
        "detail" => st.view.dossier = true,
        "typing" => {
            let i = (0..st.count()).find(|i| st.form_row(*i).is_some_and(|r| matches!(r.kind, crate::proto::Kind::Text { .. })))?;
            st.use_point(&format!("row:{i}"));
            if !st.text_editing() {
                return None;
            }
        }
        _ => {}
    }
    Some(st)
}

pub fn devices(pad: bool) -> Vec<Device> {
    if pad { vec![Device::Pad, Device::Keyboard, Device::Mouse] } else { vec![Device::Keyboard, Device::Mouse, Device::Pad] }
}

pub struct ScreensHelp {
    pub help: iq_help::Help,
}

impl Default for ScreensHelp {
    fn default() -> Self {
        ScreensHelp { help: iq_help::Help::new(Book::parse(BOOK).expect("help/bob.md")) }
    }
}

impl ScreensHelp {
    pub fn sync(&mut self, st: Option<&State>, pad: bool) {
        let want = st.is_some_and(|s| s.card_open);
        if want && !self.help.open {
            let st = st.unwrap();
            if self.help.book.find("commands.card").is_none() {
                self.help.book = book();
            }
            let ctx = context_of(st);
            self.help.open_at(&ctx, bindings(st), &devices(pad), pad);
        } else if !want && self.help.open {
            self.help.close();
        }
    }

    pub fn key(&mut self, text: &str, ctrl: bool, shift: bool) -> Option<bool> {
        if !self.help.open || !iq_ui::help::help_takes(text, ctrl) {
            return None;
        }
        let k = iq_ui::help::key_of(text, shift)?;
        Some(self.help.key(k) == iq_help::Outcome::Close)
    }

    pub fn pad(&mut self, name: &str) -> Option<bool> {
        if !self.help.open {
            return None;
        }
        Some(iq_help::pad_key(name).is_some_and(|k| self.help.key(k) == iq_help::Outcome::Close))
    }
}
