// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::RaiseState;

pub const POT_PRESETS: [(&str, f64, &str); 6] = [("1/4", 0.25, "Q"), ("1/3", 0.333, "T"), ("1/2", 0.5, "H"), ("2/3", 0.67, "W"), ("3/4", 0.75, "E"), ("Pot", 1.0, "P")];
pub const ALL_IN: (&str, &str) = ("All-In", "A");
pub const BB_PRESETS: [(i64, &str); 5] = [(2, "F2"), (3, "F3"), (4, "F4"), (5, "F5"), (10, "F10")];
pub const RAISE_KEYS_LINE: &str = "Type an amount · Up / Down one big blind · Page Up / Page Down five · Home or M the least · End or A all in · Enter OK · Esc cancel";

pub fn named(t: &str) -> Option<&'static str> {
    use slint::platform::Key;
    let k = |key: Key| String::from(char::from(key));
    let table: [(Key, &'static str); 16] = [
        (Key::UpArrow, "Up"), (Key::DownArrow, "Down"), (Key::LeftArrow, "Left"), (Key::RightArrow, "Right"),
        (Key::PageUp, "PageUp"), (Key::PageDown, "PageDown"), (Key::Home, "Home"), (Key::End, "End"),
        (Key::Backspace, "Backspace"), (Key::Return, "Enter"), (Key::Escape, "Esc"),
        (Key::F2, "F2"), (Key::F3, "F3"), (Key::F4, "F4"), (Key::F5, "F5"), (Key::F10, "F10"),
    ];
    if t == "\n" {
        return Some("Enter");
    }
    table.into_iter().find(|(key, _)| k(*key) == t).map(|(_, n)| n)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaiseKey {
    Changed,
    Ok,
    Cancel,
    Ignored,
}

pub fn preset_value(r: &RaiseState, key: &str) -> Option<i64> {
    let near = |v: i64| v.clamp(r.min, r.max);
    if key.eq_ignore_ascii_case(ALL_IN.1) {
        return Some(r.max);
    }
    if let Some((_, f, _)) = POT_PRESETS.iter().find(|(_, _, k)| k.eq_ignore_ascii_case(key)) {
        return Some(near((r.pot as f64 * f) as i64));
    }
    BB_PRESETS.iter().find(|(_, k)| *k == key).map(|(m, _)| near(r.bb * m))
}

pub fn raise_key(r: &mut RaiseState, text: &str) -> RaiseKey {
    let bb = r.bb.max(1);
    let step = |r: &mut RaiseState, d: i64| {
        r.typed.clear();
        let v = r.value + d;
        r.set(v);
    };
    if let Some(n) = named(text) {
        match n {
            "Enter" => return RaiseKey::Ok,
            "Esc" => return RaiseKey::Cancel,
            "Up" | "Right" => step(r, bb),
            "Down" | "Left" => step(r, -bb),
            "PageUp" => step(r, 5 * bb),
            "PageDown" => step(r, -5 * bb),
            "Home" => { r.typed.clear(); r.set(r.min) }
            "End" => { r.typed.clear(); r.set(r.max) }
            "Backspace" => {
                if r.typed.pop().is_none() {
                    return RaiseKey::Ignored;
                }
                if let Ok(v) = r.typed.parse::<i64>() {
                    r.set(v);
                }
            }
            k => match preset_value(r, k) {
                Some(v) => { r.typed.clear(); r.set(v) }
                None => return RaiseKey::Ignored,
            },
        }
        return RaiseKey::Changed;
    }
    let mut cs = text.chars();
    let (Some(c), None) = (cs.next(), cs.next()) else { return RaiseKey::Ignored };
    if c.is_ascii_digit() {
        if r.typed.len() < 9 {
            r.typed.push(c);
        }
        let v = r.typed.parse::<i64>().unwrap_or(0);
        r.set(v);
        return RaiseKey::Changed;
    }
    let l = c.to_ascii_uppercase().to_string();
    if l == "M" {
        r.typed.clear();
        r.set(r.min);
        return RaiseKey::Changed;
    }
    match preset_value(r, &l) {
        Some(v) => {
            r.typed.clear();
            r.set(v);
            RaiseKey::Changed
        }
        None => RaiseKey::Ignored,
    }
}

pub fn typed_line(r: &RaiseState) -> String {
    if r.typed.is_empty() {
        return String::new();
    }
    let t: i64 = r.typed.parse().unwrap_or(0);
    if t < r.min {
        format!("Typed ${t}: less than the least raise, Enter raises ${}", r.min)
    } else if t > r.max {
        format!("Typed ${t}: more than you have, Enter goes all in (${})", r.max)
    } else {
        format!("Typed ${t}")
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyRow {
    pub place: &'static str,
    pub command: String,
    pub keys: String,
}

fn row(place: &'static str, command: &str, keys: &str) -> KeyRow {
    KeyRow { place, command: command.into(), keys: keys.into() }
}

pub fn menu_path(head: &str, item: &str) -> String {
    let h = crate::mnemonic_parts(head).1.to_uppercase();
    let i = crate::mnemonic_parts(item).1.to_uppercase();
    if i.is_empty() { format!("Alt+{h}") } else { format!("Alt+{h}, {i}") }
}

pub fn key_table(bar: &[iq_common::palette::MenuNode]) -> Vec<KeyRow> {
    let mut v = vec![
        row("Anywhere", "Help: this screen, its commands, all help", "F1"),
        row("Anywhere", "Who is playing (hold)", "Tab"),
        row("Anywhere", "Command list", "Ctrl+K or Ctrl+Shift+P"),
        row("Anywhere", "Close the top box, else the game menu", "Esc"),
        row("Anywhere", "Chat (network game)", "Enter"),
        row("Anywhere", "New hand", "Ctrl+N"),
        row("Anywhere", "Table view", "Ctrl+1"),
        row("Anywhere", "Theory of Mind: pickboard 1", "Ctrl+2"),
        row("Anywhere", "Theory of Mind: pickboard 2", "Ctrl+3"),
        row("Table", "Fold", "F or Alt+D"),
        row("Table", "Check", "K or Alt+K"),
        row("Table", "Call", "C or Alt+C"),
        row("Table", "Raise or bet (opens the raise box)", "R or B or Alt+I"),
        row("Table", "Check or call", "Space"),
        row("Table", "New hand", "N or Alt+E"),
        row("Table", "God Mode (tick box)", "G or Alt+G"),
        row("Table", "Show Tells (tick box)", "S or Alt+S"),
        row("Table", "Theory of Mind (tick box)", "T or Alt+T"),
        row("Table", "Hand Summary", "H or Alt+U"),
        row("Top bar", "Help", "Alt+L"),
        row("Table", "Betting history of the magnified opponent", "Y"),
        row("Table", "Scroll the hand's log (End: back to the newest)", "Page Up / Page Down, Home / End"),
        row("Top bar", "About", "Alt+O"),
        row("Top bar", "Preferences", "Alt+P"),
        row("Watching", "Previous street", "Left"),
        row("Watching", "Next street", "Right"),
        row("Watching", "Close View", "Esc"),
        row("Theory of Mind view", "Pickboard 1 / 2", "Alt+1 / Alt+2 or Left / Right or 0"),
        row("Theory of Mind view", "Range estimate", "O"),
        row("Theory of Mind view", "Back to the table", "T or Esc"),
        row("Raise box", "Type the amount", "0-9, Backspace"),
        row("Raise box", "One big blind more / less", "Up or Right / Down or Left"),
        row("Raise box", "Five big blinds more / less", "Page Up / Page Down"),
        row("Raise box", "The least raise", "Home or M"),
        row("Raise box", "All in", "End or A"),
    ];
    for (l, _, k) in POT_PRESETS {
        v.push(row("Raise box", &format!("{l} of the pot"), k));
    }
    for (m, k) in BB_PRESETS {
        v.push(row("Raise box", &format!("{m} x big blind"), k));
    }
    v.extend([
        row("Raise box", "OK", "Enter"),
        row("Raise box", "Cancel", "Esc"),
        row("Boxes", "OK / Save / New game / Log now (the box's first button; About: Close)", "Enter"),
        row("Boxes", "Cancel / Close", "Esc"),
        row("Boxes", "A numbered button of a lesson or review box", "1-9"),
        row("Boxes", "Move between buttons / change the slider", "Left / Right, Up / Down"),
        row("Boxes", "Scroll the text", "Page Up / Page Down, Home / End"),
        row("Boxes", "Send / Save the line typed (chat, journal entry, file name)", "Enter in the box"),
        row("Hand Summary", "Close (the Stats view: back to the Hand Summary)", "Esc"),
        row("Hand Summary", "Close", "Enter"),
        row("Hand Summary", "Stats view", "S"),
        row("Hand Summary", "Save match PDF", "P"),
        row("Hand Summary", "Open the folder of the saved match PDF", "O"),
        row("Hand Summary", "Analyse hand (Stats view)", "X"),
        row("Hand Summary", "Scroll", "Up / Down, Page Up / Page Down, Home / End"),
        row("Hand Summary", "Text size", "+ / -"),
        row("Betting history", "Close", "Esc or Enter"),
        row("Preferences", "Save", "Enter"),
        row("Preferences", "Cancel", "Esc"),
        row("Preferences", "Tick the chosen row", "Space"),
        row("Preferences", "Choose a row / change a seat's bot", "Up / Down, Left / Right"),
        row("Waiting room", "Start Game (the host)", "Enter"),
        row("Waiting room", "Cancel (the host) / Leave Table", "Esc"),
        row("Lobby", "Start (Host / Join / Play)", "Enter"),
        row("Lobby", "Cancel", "Esc"),
        row("Lobby", "Choose a row / change it", "Up / Down, Left / Right"),
        row("File box", "Open / Save", "Enter"),
        row("File box", "Cancel", "Esc"),
        row("File box: the question whether to replace a file", "Replace it / keep it", "Enter or Y / Esc or N"),
    ]);
    for top in bar.iter().filter(|t| t.submenu.is_some()) {
        v.push(row("Menus", &format!("{} menu", iq_common::palette::clean(&top.text)), &menu_path(&top.text, "")));
        for it in top.submenu.as_ref().unwrap().iter().filter(|n| !n.separator && !n.text.is_empty()) {
            let path = menu_path(&top.text, &it.text);
            let keys = if it.key.is_empty() { path } else { format!("{} or {path}", it.key) };
            v.push(row("Menus", &format!("{} › {}", iq_common::palette::clean(&top.text), iq_common::palette::clean(&it.text)), &keys));
        }
    }
    v
}

pub fn split_keys(row: &KeyRow) -> Vec<String> {
    let parts: Vec<&str> = row.keys.split(" or ").collect();
    let parts: Vec<&str> = if row.place == "Menus" { parts } else { parts.iter().flat_map(|k| k.split(" / ")).flat_map(|k| k.split(", ")).collect() };
    parts.into_iter().map(|k| k.trim().to_string()).filter(|k| !k.is_empty()).collect()
}
