// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::together::Role;
use crate::{Ctl, MainWindow, PadKey, State, YaRow};
use biq_core::models::*;
use slint::{Color, ComponentHandle, ModelRc, VecModel};
use std::time::{Duration, Instant};

pub const COLOURS: [u32; 8] = [0x2f6fd6, 0xd23c3c, 0x2e9d48, 0xc98a00, 0x8e44ad, 0x16a3a3, 0xd35400, 0x5d6d7e];
pub const SEAT_NAMES: [&str; 4] = ["North", "East", "South", "West"];
pub const CARD_SECONDS: u64 = 8;
const BANNER_SECONDS: u64 = 6;
const PAD_VIEW_SECONDS: u64 = 5;

pub const KEYBOARD_CONTROLS: [(&str, &str); 5] = [
    ("Click", "a bid in the bidding box, or a card"),
    ("Ctrl+N", "next board (dealt when everyone is ready)"),
    ("Ctrl+K", "every command"),
    ("Numpad 1-9", "zoom a panel (or F1-F9); 0 or F10: back"),
    ("Tab", "hold: who is playing"),
];
pub const PAD_CONTROLS: [(&str, &str); 8] = [
    ("D-pad", "choose a bid or a card (your colour rings it)"),
    ("A", "bid / play the one chosen"),
    ("X", "Pass"),
    ("Y, LB / RB", "the analysis and the other screens (in the auction Y doubles)"),
    ("Back", "next board (dealt when everyone is ready)"),
    ("Start", "every command"),
    ("R3", "pick with the pad: a 3x3 grid on your screen; D-pad a square, A its points, D-pad a point, A clicks; L3 a finer grid; B back one level"),
    ("LB + RB", "hold: who is playing"),
];

#[derive(Default)]
pub struct Ya {
    net_id: u64,
    card_until: Option<Instant>,
    pub tab: bool,
    players_until: Option<Instant>,
    banner: Option<(String, Instant)>,
    who: Option<[String; 4]>,
}

fn seat_rows(s: &State) -> Vec<(Seat, Option<String>)> {
    let Some(n) = s.net.as_ref() else { return vec![] };
    let mut rows: Vec<(char, Option<String>)> = match &n.role {
        Role::Host(h) => h.table.server.seat_map(),
        Role::Guest(g) => g.people.clone(),
    };
    if let Role::Host(h) = &n.role {
        if let Some(l) = h.table.local {
            let c = seat_to_char(l);
            match rows.iter_mut().find(|(k, _)| *k == c) {
                Some(r) => r.1 = Some(n.name.clone()),
                None => rows.push((c, Some(n.name.clone()))),
            }
        }
    }
    let mut out: Vec<(Seat, Option<String>)> = rows.into_iter().filter_map(|(c, name)| seat_from_char(c).map(|st| (st, name))).collect();
    out.sort_by_key(|(st, _)| *st as usize);
    out
}

pub fn top_label(name: &str, seat: &str) -> String {
    if name.trim().is_empty() { String::new() } else { iq_sgwplay::seats::window_label(name, seat) }
}

pub fn window_title(name: &str, seat: &str) -> String {
    if name.trim().is_empty() { "Bridge".to_string() } else { format!("{} - Bridge", iq_sgwplay::seats::window_label(name, seat)) }
}

pub fn player_colour(key: &str) -> Option<Color> {
    iq_sgwplay::seats::colour_rgb(key).map(|(r, g, b)| Color::from_rgb_u8(r, g, b))
}

fn seat_colour_keys(s: &State) -> Vec<(char, String)> {
    let Some(n) = s.net.as_ref() else { return vec![] };
    match &n.role {
        Role::Host(h) => h.table.server.seat_colours(),
        Role::Guest(g) => g.colours.clone(),
    }
}

fn colour(i: usize) -> Color {
    let c = COLOURS[i % COLOURS.len()];
    Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn controls(pad: bool) -> Vec<PadKey> {
    let rows: &[(&str, &str)] = if pad { &PAD_CONTROLS } else { &KEYBOARD_CONTROLS };
    rows.iter().map(|(k, t)| PadKey { key: (*k).into(), text: (*t).into(), lit: false }).collect()
}

pub(crate) fn left_status(banner: &str, status: &str) -> String {
    if status.trim().is_empty() || status.contains(banner) { banner.to_string() } else { format!("{banner}. {status}") }
}

impl Ctl {
    pub(crate) fn youare_show(&self, w: &MainWindow) {
        let now = Instant::now();
        let mut waits: Vec<Duration> = vec![];
        {
            let mut guard = self.shared.lock().unwrap();
            let s = &mut *guard;
            let in_table = s.net.as_ref().is_some_and(|n| !n.room) && s.game.is_some();
            let seat_name = SEAT_NAMES[(s.human as usize).min(3)];
            let label = top_label(&s.me_name, seat_name);
            w.set_win_title(window_title(&s.me_name, seat_name).into());
            let pcol = player_colour(&s.me_colour);
            if !in_table {
                s.ya = Ya::default();
                w.set_ya_label(label.into());
                if let Some(c) = pcol {
                    w.set_ya_colour(c);
                }
                w.set_ya_card_open(false);
                w.set_ya_players_open(false);
                w.set_ya_banner("".into());
                return;
            }
            let rows = seat_rows(s);
            let seat_colours = seat_colour_keys(s);
            let who: [String; 4] = {
                let mut out: [String; 4] = Default::default();
                for (st, name) in &rows {
                    if let Some(n) = name.as_ref().filter(|n| *n != "(computer)") {
                        out[*st as usize] = n.clone();
                    }
                }
                out
            };
            let (net_id, my_name) = s.net.as_ref().map(|n| (n.id, n.name.clone())).unwrap();
            if s.ya.net_id != net_id {
                s.ya = Ya { net_id, card_until: Some(now + Duration::from_secs(CARD_SECONDS)), ..Default::default() };
                waits.push(Duration::from_secs(CARD_SECONDS));
            }
            if let Some(before) = s.ya.who.clone() {
                let mut texts = vec![];
                for (i, name) in before.iter().enumerate() {
                    if !name.is_empty() && !who.contains(name) {
                        let by = if who[i].is_empty() { "the computer".to_string() } else { who[i].clone() };
                        texts.push(format!("{name} left; {by} plays {}", SEAT_NAMES[i]));
                    }
                }
                if !texts.is_empty() {
                    let text = texts.join(". ");
                    s.ya.banner = Some((text, now + Duration::from_secs(BANNER_SECONDS)));
                    waits.push(Duration::from_secs(BANNER_SECONDS));
                }
            }
            s.ya.who = Some(who);
            let me = s.human as usize;
            let pad = !s.pad.drivers.is_empty() && !s.pad.keys_last;
            w.set_ya_label(top_label(&my_name, SEAT_NAMES[me]).into());
            w.set_ya_colour(pcol.unwrap_or_else(|| colour(me)));
            w.set_ya_seat(SEAT_NAMES[me].into());
            w.set_ya_name(my_name.into());
            w.set_ya_controls(ModelRc::new(VecModel::from(controls(pad))));
            let table_rows: Vec<YaRow> = rows
                .iter()
                .map(|(st, name)| {
                    let place: slint::SharedString = SEAT_NAMES[*st as usize].into();
                    let none = Color::from_argb_u8(0, 0, 0, 0);
                    let pc = if *st as usize == me { pcol } else { seat_colours.iter().find(|(c, _)| seat_from_char(*c) == Some(*st)).and_then(|(_, k)| player_colour(k)) }.unwrap_or(none);
                    match name.as_deref() {
                        Some("(computer)") => YaRow { place, name: "".into(), how: "the computer".into(), pcolour: none },
                        Some(n) => YaRow { place, name: n.into(), how: "playing".into(), pcolour: pc },
                        None => YaRow { place, name: "".into(), how: "open".into(), pcolour: none },
                    }
                })
                .collect();
            w.set_ya_players(ModelRc::new(VecModel::from(table_rows)));
            let live = |t: Option<Instant>| t.is_some_and(|t| t > now);
            w.set_ya_card_open(live(s.ya.card_until));
            w.set_ya_players_open(s.ya.tab || live(s.ya.players_until));
            match &s.ya.banner {
                Some((text, until)) if *until > now => {
                    w.set_ya_banner(text.clone().into());
                    w.set_status_text(left_status(text, &s.note.status).into());
                }
                _ => w.set_ya_banner("".into()),
            }
        }
        for d in waits {
            let me = self.clone();
            slint::Timer::single_shot(d + Duration::from_millis(60), move || me.show());
        }
    }

    pub(crate) fn youare_tab(&self, down: bool, repeat: bool) -> bool {
        let used = {
            let mut s = self.shared.lock().unwrap();
            let in_table = s.net.as_ref().is_some_and(|n| !n.room) && s.game.is_some();
            if in_table && !repeat {
                s.ya.tab = down;
            }
            in_table
        };
        if used && !repeat {
            self.show();
        }
        used
    }

    pub(crate) fn key_released(&self, text: &str) {
        if text == "\t" {
            self.youare_tab(false, false);
        }
    }

    pub(crate) fn youare_pad_view(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            if !s.net.as_ref().is_some_and(|n| !n.room) {
                return;
            }
            s.ya.players_until = Some(Instant::now() + Duration::from_secs(PAD_VIEW_SECONDS));
        }
        self.show();
        let me = self.clone();
        slint::Timer::single_shot(Duration::from_secs(PAD_VIEW_SECONDS) + Duration::from_millis(60), move || me.show());
    }

    pub(crate) fn youare_pad_view_end(&self) {
        let mut s = self.shared.lock().unwrap();
        s.ya.players_until = None;
    }
}

#[cfg(test)]
mod label_tests {
    use super::*;

    #[test]
    fn the_top_label_and_title_carry_the_players_name() {
        assert_eq!(top_label("Ann", "South"), "Ann: South");
        assert_eq!(window_title("Ann", "South"), "Ann: South - Bridge");
        assert_eq!(top_label("", "South"), "");
        assert_eq!(window_title("  ", "South"), "Bridge");
        assert!(player_colour(iq_sgwplay::seats::PLAYER_COLOURS[0].0).is_some());
        assert!(player_colour("").is_none());
    }
}
