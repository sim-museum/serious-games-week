// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_help::{Binding, Book, Device, Help};

use crate::week::Menu;

pub type Keys = &'static [(&'static [&'static str], &'static str)];

pub const CALENDAR_KEYS: Keys = &[
    (&["Left", "Right"], "choose the previous / next day"),
    (&["Up", "Down"], "choose a day (when none is chosen)"),
    (&["Enter", "Space"], "open the chosen day"),
];

pub const CHOICE_KEYS: Keys = &[
    (&["Left", "Up"], "point at Single player"),
    (&["Right", "Down"], "point at Multiplayer"),
    (&["Tab", "Shift+Tab"], "the other button"),
    (&["Enter", "Space"], "choose it"),
    (&["S"], "Single player"),
    (&["M"], "Multiplayer"),
    (&["Esc"], "back to the calendar"),
];

pub const FLIGHT_KEYS: Keys = &[
    (&["Up", "Down"], "choose a flight sim"),
    (&["Enter", "Space"], "start it"),
    (&["Esc"], "back to the calendar"),
];

pub const WINDOW_KEYS: Keys = &[
    (&["F1"], "help (this page)"),
    (&["F11"], "full screen and back"),
    (&["Ctrl+=", "Ctrl+-", "Ctrl+0"], "text larger / smaller / normal"),
];

pub const CONTEXTS: &[&str] = &["calendar", "choice", "flight", "setup", "lobby", "about", "settings.ai", "settings.headtracking", "filebrowser"];

fn of(keys: Keys, group: &str) -> Vec<Binding> {
    keys.iter().map(|(k, what)| Binding::keys(k, what).group(group)).collect()
}

pub fn bindings(ctx: &str) -> Vec<Binding> {
    let b = iq_pad::buttons::DEFAULT;
    let pad = |use_: &str, back: &str| {
        vec![
            Binding::pad("Dpad", "move to the next tile or button"),
            Binding::pad(iq_ui::help::pad_id(b.use_), use_),
            Binding::pad(iq_ui::help::pad_id(b.back), back),
            Binding::pad(iq_ui::help::pad_id(b.card), "help (this page)"),
            Binding::pad(iq_ui::help::pad_id(b.open), "pick with the pad (the point grid)"),
        ]
    };
    let mut v = match ctx {
        "calendar" => {
            let mut v = of(CALENDAR_KEYS, "The calendar");
            v.push(Binding::mouse("Left", "open a day; the About and Global settings buttons"));
            v.extend(pad("open the day or use the button", "nothing to go back to"));
            v.retain(|x| x.action != "nothing to go back to");
            v
        }
        "choice" => {
            let mut v = of(CHOICE_KEYS, "Single player or Multiplayer");
            v.push(Binding::mouse("Left", "choose a button"));
            v.extend(pad("choose it", "back to the calendar"));
            v
        }
        "flight" => {
            let mut v = of(FLIGHT_KEYS, "Choosing a flight sim");
            v.push(Binding::mouse("Left", "start a flight sim"));
            v.extend(pad("start it", "back to the calendar"));
            v
        }
        _ => {
            let mut v = iq_ui::help::dialog_bindings(&b);
            v.retain(|x| x.keys != ["F1"] && x.keys != [iq_ui::help::pad_id(b.card)]);
            v.push(Binding::pad(iq_ui::help::pad_id(b.card), "help (this page)"));
            v
        }
    };
    v.extend(of(WINDOW_KEYS, "In the week window"));
    v
}

pub fn book() -> Book {
    let mut b = Book::parse(include_str!("../help/week.md")).expect("help/week.md");
    let ctx: Vec<(&str, Vec<Binding>)> = CONTEXTS.iter().map(|c| (*c, bindings(c))).collect();
    iq_help::add_command_topics(&mut b, &ctx);
    b
}

pub fn context(m: &Menu) -> &'static str {
    if m.get_lobby_open() {
        if m.get_lobby_setup().on { "setup" } else { "lobby" }
    } else if m.get_fb_open() {
        "filebrowser"
    } else if m.get_gs_open() {
        if m.get_gs_tab() == crate::ht_box::HT_TAB { "settings.headtracking" } else { "settings.ai" }
    } else if m.get_about_open() {
        "about"
    } else if m.get_choice_open() {
        "choice"
    } else if m.get_flight_open() {
        "flight"
    } else {
        "calendar"
    }
}

pub fn toggle(help: &mut Help, m: &Menu, pad: bool) {
    if help.open {
        help.close();
    } else {
        let ctx = context(m);
        let devices = if pad { [Device::Pad, Device::Keyboard, Device::Mouse] } else { [Device::Keyboard, Device::Mouse, Device::Pad] };
        help.open_at(ctx, bindings(ctx), &devices, pad);
    }
    show(help, m);
}

pub fn show(help: &Help, m: &Menu) {
    if help.open {
        help_push(m, &help.view());
    }
    if m.get_help_open() != help.open {
        m.set_help_open(help.open);
        if !help.open {
            m.invoke_help_closed();
        }
    }
}

pub fn key(help: &mut Help, m: &Menu, text: &str, shift: bool, ctrl: bool) -> bool {
    if !help.open || !iq_ui::help::help_takes(text, ctrl) {
        return false;
    }
    if let Some(k) = iq_ui::help::key_of(text, shift) {
        if help.key(k) == iq_help::Outcome::Close {
            help.close();
        }
    }
    show(help, m);
    true
}

pub fn pad(help: &mut Help, m: &Menu, name: &str) -> bool {
    if !help.open {
        return false;
    }
    if let Some(k) = iq_help::pad_key(name) {
        if help.key(k) == iq_help::Outcome::Close {
            help.close();
        }
    }
    show(help, m);
    true
}

use crate::week::{HelpCallout, HelpData, HelpLegendRow, HelpPart, HelpTreeRow};
iq_ui::help_bridge!(Menu);
