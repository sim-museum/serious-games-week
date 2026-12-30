// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use iq_ui::padnav::{FbPad, fb_pad, step_of};
use iq_sgwplay::lobby::Outcome;
use iq_sgwplay::pads::PadEvent;
use iq_common::files::Event;
use slint::ComponentHandle;

use crate::{App, MainWindow, open_palette};

impl App {
    pub fn pump_pads(&mut self, now: Instant) -> bool {
        let mut changed = false;
        let infos = self.pad_source.pads();
        if infos != self.pad_list {
            self.pad_list = infos.clone();
            self.pad_owners.pads_changed();
            if let Some(l) = self.lobby.as_mut() {
                l.set_pads(infos);
            }
            changed = true;
        }
        for e in self.pad_source.poll(now) {
            let lobby = self.lobby.is_some();
            if !self.pad_owners.admits(&e, &mut *self.pad_source, lobby) {
                continue;
            }
            changed |= self.pad_event(e);
        }
        changed
    }

    pub fn keys_elsewhere(&self) -> bool {
        self.pad_owners.keys_elsewhere()
    }

    pub fn pad_event(&mut self, e: PadEvent) -> bool {
        if e.pad.starts_with("evdev:") {
            if let Some(d) = self.pad.as_mut() {
                d.joystick = true;
            }
        }
        if self.help.open {
            self.pad_queue.push((e.name, e.repeat));
            return true;
        }
        if self.lobby.is_some() && e.name == "back" {
            if !e.repeat {
                self.card_open = !self.card_open;
            }
            return true;
        }
        let grid = self.pad.as_ref().is_some_and(|d| d.grid_open());
        if self.lobby.is_some() && (grid || e.name == "rs" || e.stick().is_some()) {
            self.pad_queue.push((e.name, e.repeat));
            return true;
        }
        if self.lobby.is_some() {
            let outcome = self.lobby.as_mut().map_or(Outcome::None, |l| l.pad_pressed(&e.pad, &e.name, e.repeat));
            match outcome {
                Outcome::Accept => self.lobby_finish(),
                Outcome::Cancel => self.close_lobby(),
                Outcome::None => {}
            }
            return true;
        }
        if !self.pad_gate(&e) {
            return true;
        }
        let now = Instant::now();
        if iq_ui::padnav::lbrb_pair(&mut self.lbrb, &e.name, e.repeat, now) {
            self.who_until = Some(now + iq_ui::padnav::WHO_FOR);
            return true;
        }
        self.pad_queue.push((e.name, e.repeat));
        true
    }
}

pub fn run(win: &MainWindow, st: &Rc<RefCell<App>>) -> bool {
    let want = st.borrow_mut().fullscreen_wanted.take();
    if let Some(screen) = want {
        st.borrow_mut().win_mode.lobby(screen, win.window());
    }
    let (queue, expired) = {
        let mut a = st.borrow_mut();
        let expired = a.who_until.is_some_and(|t| t <= Instant::now());
        if expired {
            a.who_until = None;
        }
        (std::mem::take(&mut a.pad_queue), expired)
    };
    let (help_open, card) = { let a = st.borrow(); (a.help.open, a.card_open) };
    if help_open || card {
        for (name, repeat) in &queue {
            if help_open && (!repeat || matches!(name.as_str(), "up" | "down" | "left" | "right")) {
                st.borrow_mut().help_pad(name);
            }
        }
        let changed = expired || !queue.is_empty() || help_open != card;
        if changed {
            crate::sync(win, st);
        }
        return changed;
    }
    if st.borrow().analog.as_ref().is_some_and(|t| t.closed()) {
        st.borrow_mut().analog = None;
    }
    let analog = st.borrow().analog.clone();
    if let Some(t) = analog {
        for (name, repeat) in queue {
            t.pad(&iq_pad::dev::PadEvent { pad: "pad".into(), name, repeat });
        }
        return true;
    }
    let mut changed = expired;
    changed |= crate::padlayer::run(win, st, queue);
    if changed {
        crate::sync(win, st);
    }
    changed
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Top {
    Card,
    Palette,
    Raise,
    Confirm,
    Over,
    Lobby,
    FileBrowser,
    Hub,
    Prefs,
    Summary,
    History,
    Room,
    Spectating,
    Table,
}

pub fn top_of(win: &MainWindow, st: &Rc<RefCell<App>>) -> Top {
    let a = st.borrow();
    if a.card_open {
        Top::Card
    } else if a.palette.is_some() {
        Top::Palette
    } else if a.raise.is_some() {
        Top::Raise
    } else if a.confirm.is_some() {
        Top::Confirm
    } else if a.game_over.is_some() {
        Top::Over
    } else if a.lobby.is_some() {
        Top::Lobby
    } else if a.fb.is_some() {
        Top::FileBrowser
    } else if a.hub.is_some() {
        Top::Hub
    } else if a.prefs_open {
        Top::Prefs
    } else if a.summary_open {
        Top::Summary
    } else if a.history_seat.is_some() {
        Top::History
    } else if a.in_room() {
        Top::Room
    } else if a.spectating() && !win.get_zoomed() {
        Top::Spectating
    } else {
        Top::Table
    }
}

pub fn press(win: &MainWindow, st: &Rc<RefCell<App>>, name: &str) {
    if name == "back" {
        let mut a = st.borrow_mut();
        a.card_open = !a.card_open;
        return;
    }
    match top_of(win, st) {
        Top::Card => {
            if matches!(name, "a" | "b" | "start") {
                st.borrow_mut().card_open = false;
            }
        }
        Top::Palette => match name {
            "up" | "left" | "lb" => win.invoke_palette_navigate(-1),
            "down" | "right" | "rb" => win.invoke_palette_navigate(1),
            "lt" => win.invoke_palette_navigate(-8),
            "rt" => win.invoke_palette_navigate(8),
            "a" => win.invoke_palette_activate(-1),
            "b" | "start" => win.invoke_palette_close(),
            _ => {}
        },
        Top::Raise => raise_press(win, st, name),
        Top::Confirm => match name {
            "a" | "start" => win.invoke_confirm_ok(),
            "b" => win.invoke_confirm_cancel(),
            _ => {}
        },
        Top::Over => match name {
            "a" | "start" => win.invoke_over_new_game(),
            "b" => win.invoke_over_close(),
            _ => {}
        },
        Top::Lobby => {
            if name == "b" {
                win.invoke_lobby_cancel();
            }
        }
        Top::FileBrowser => {
            let act = st.borrow().fb.as_ref().and_then(|b| fb_pad(b, name));
            match act {
                Some(FbPad::Event(Event::Navigate(n))) => win.invoke_fb_navigate(n),
                Some(FbPad::Event(Event::Up)) => win.invoke_fb_up(),
                Some(FbPad::Event(Event::Activate)) => win.invoke_fb_activate(),
                Some(FbPad::Event(Event::Accept)) => win.invoke_fb_choose(),
                Some(FbPad::Event(Event::ConfirmYes)) => win.invoke_fb_confirm_yes(),
                Some(FbPad::Event(Event::ConfirmNo)) => win.invoke_fb_confirm_no(),
                Some(FbPad::Cancel) => win.invoke_fb_cancel(),
                _ => {}
            }
        }
        Top::Hub => hub_press(win, st, name),
        Top::Prefs => prefs_press(win, st, name),
        Top::Summary => match name {
            "b" if win.get_summary_stats() => {
                win.set_summary_stats(false);
                win.set_summary_scroll(0.0);
            }
            "a" | "b" | "start" => win.invoke_close_summary(),
            "x" if win.get_summary_stats() => win.invoke_analyze_hand(),
            _ => {}
        },
        Top::History => {
            if matches!(name, "a" | "b" | "start") {
                win.invoke_close_history();
            }
        }
        Top::Room => match name {
            "a" => st.borrow_mut().room_start(),
            "b" => st.borrow_mut().room_leave(),
            "start" => open_palette(win, &mut st.borrow_mut()),
            _ => {}
        },
        Top::Spectating => match name {
            "left" => win.invoke_spec_prev(),
            "right" => win.invoke_spec_next(),
            "b" => win.invoke_close_view(),
            "rb" => st.borrow_mut().new_hand(),
            "start" => open_palette(win, &mut st.borrow_mut()),
            _ => {}
        },
        Top::Table => match name {
            "start" => open_palette(win, &mut st.borrow_mut()),
            "a" => st.borrow_mut().primary(),
            "x" => st.borrow_mut().raise_open(),
            "y" => st.borrow_mut().fold(),
            "rb" => st.borrow_mut().new_hand(),
            _ => {}
        },
    }
}

fn raise_press(win: &MainWindow, st: &Rc<RefCell<App>>, name: &str) {
    let Some((value, min, max, bb)) = st.borrow().raise.as_ref().map(|r| (r.value, r.min, r.max, r.bb.max(1))) else { return };
    let to = |v: i64| win.invoke_raise_changed(v.clamp(min, max) as i32);
    match name {
        "up" | "down" => st.borrow_mut().raise_ring = true,
        "left" | "lb" => to(value - bb),
        "right" | "rb" => to(value + bb),
        "lt" => to(value - 5 * bb),
        "rt" => to(value + 5 * bb),
        "x" => to(min),
        "y" => to(max),
        "a" | "start" => win.invoke_raise_ok(),
        "b" => win.invoke_raise_cancel(),
        _ => {}
    }
}

fn prefs_press(win: &MainWindow, st: &Rc<RefCell<App>>, name: &str) {
    let (n_rows, sel, opts) = {
        let a = st.borrow();
        let seats = a.prefs_seats();
        (5 + seats.len(), a.prefs_sel, a.bot_options().len())
    };
    let cur = sel.min(n_rows - 1);
    match name {
        "up" | "lb" | "down" | "rb" | "lt" | "rt" => {
            let step = if matches!(name, "up" | "lb") { -1 } else if matches!(name, "down" | "rb") { 1 } else { step_of(name).unwrap_or(0) };
            st.borrow_mut().prefs_sel = (cur as i64 + step).clamp(0, n_rows as i64 - 1) as usize;
        }
        "left" | "right" | "a" => {
            let d: i64 = if name == "left" { -1 } else { 1 };
            match cur {
                0 => win.set_prefs_visible(!win.get_prefs_visible()),
                1 => win.set_prefs_legacy(!win.get_prefs_legacy()),
                2 => win.set_prefs_random(!win.get_prefs_random()),
                k if k == n_rows - 1 => {
                    if win.get_prefs_table_on() {
                        win.set_prefs_table((win.get_prefs_table() + d as i32).clamp(2, 6));
                    }
                }
                k if k == n_rows - 2 => win.set_prefs_auto_pdf(!win.get_prefs_auto_pdf()),
                k => {
                    let row = k - 3;
                    let index = st.borrow().prefs_seats().get(row).map_or(0, |s| s.1);
                    if opts > 0 {
                        let idx = (index as i64 + d).rem_euclid(opts as i64) as usize;
                        win.invoke_prefs_bot_picked(row as i32, idx as i32);
                    }
                }
            }
        }
        "start" => win.invoke_prefs_save(),
        "b" => win.invoke_prefs_cancel(),
        _ => {}
    }
}

fn hub_press(win: &MainWindow, st: &Rc<RefCell<App>>, name: &str) {
    let Some(v) = st.borrow().hub_view() else { return };
    let n = v.btns.len();
    let sel = st.borrow().hub_sel.min(n.saturating_sub(1));
    let main = |win: &MainWindow| {
        if v.spin.is_some() {
            win.invoke_hub_spin_pressed();
        } else if n > 0 && v.btns.get(sel).is_some_and(|b| b.1) {
            win.invoke_hub_btn(sel as i32);
        } else {
            win.invoke_hub_close();
        }
    };
    match name {
        "left" | "lb" => st.borrow_mut().hub_sel = sel.saturating_sub(1),
        "right" | "rb" => st.borrow_mut().hub_sel = (sel + 1).min(n.saturating_sub(1)),
        "up" | "down" => {
            let d: i64 = if name == "up" { 1 } else { -1 };
            if let Some((_, val, min, max, _)) = v.sliders.first() {
                let step = ((max - min) / 20).max(1);
                win.invoke_hub_slider(0, (val + d * step).clamp(*min, *max) as i32);
            } else if let Some((_, val, min, max, _)) = &v.spin {
                let v2 = (val + d).clamp(*min, *max);
                win.invoke_hub_spin_changed(v2 as i32);
            }
        }
        "a" => {
            if v.about {
                win.invoke_hub_close();
            } else if n > 0 && v.btns.get(sel).is_some_and(|b| b.1) {
                win.invoke_hub_btn(sel as i32);
            } else if v.spin.is_some() {
                win.invoke_hub_spin_pressed();
            } else {
                win.invoke_hub_close();
            }
        }
        "start" => {
            if v.about {
                win.invoke_hub_close();
            } else {
                main(win);
            }
        }
        "b" => win.invoke_hub_close(),
        _ => {}
    }
}
