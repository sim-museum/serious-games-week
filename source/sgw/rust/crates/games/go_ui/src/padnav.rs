// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use slint::Model;

use crate::{App, MainWindow};
use iq_common::files::Event;
use iq_ui::padnav::{FbPad, fb_pad};

impl App {
    pub fn pad_nav_open(&self) -> bool {
        self.palette.is_some() || self.menu_open || self.dialog > 0 || self.form.is_some() || self.fb.is_some() || self.card_open || self.left_prompt_up()
    }

    pub fn pad_lbrb_pair(&mut self, e: &iq_sgwplay::pads::PadEvent) -> bool {
        let now = Instant::now();
        if iq_ui::padnav::lbrb_pair(&mut self.lbrb, &e.name, e.repeat, now) {
            self.who_until = Some(now + iq_ui::padnav::WHO_FOR);
            return true;
        }
        false
    }

    fn form_stops(&self) -> Vec<usize> {
        self.form.as_ref().map_or_else(Vec::new, |f| f.rows.iter().enumerate().filter(|(_, r)| matches!(r.kind, 3 | 4 | 8 | 9)).map(|(i, _)| i).collect())
    }

    fn form_start_button(&self) -> usize {
        let Some(f) = self.form.as_ref() else { return 0 };
        let n = f.buttons.len();
        if n >= 2 && f.buttons.last().is_some_and(|b| b == "Cancel") { 0 } else { n.saturating_sub(1) }
    }
}

pub fn run(win: &MainWindow, st: &Rc<RefCell<App>>) -> bool {
    let want = st.borrow_mut().screen_wanted.take();
    if let Some(screen) = want {
        st.borrow_mut().win_mode.lobby_window(screen, slint::ComponentHandle::window(win));
    }
    let (queue, expired) = {
        let mut a = st.borrow_mut();
        a.menu_open = win.get_menu_open();
        let expired = a.who_until.is_some_and(|t| t <= Instant::now());
        if expired {
            a.who_until = None;
        }
        (std::mem::take(&mut a.pad_queue), expired)
    };
    let mut changed = expired;
    changed |= crate::padlayer::run(win, st, queue);
    changed
}

pub fn menu_first_stop(win: &MainWindow) -> usize {
    menu_stops(win).first().copied().unwrap_or(0)
}

fn menu_stops(win: &MainWindow) -> Vec<usize> {
    let m = win.get_menu();
    (0..m.row_count()).filter(|&i| m.row_data(i).is_some_and(|e| !e.separator && e.enabled)).collect()
}

pub fn press(win: &MainWindow, st: &Rc<RefCell<App>>, name: &str) {
    if st.borrow().left_prompt_up() {
        st.borrow_mut().left_pad(name);
        return;
    }
    let (card, palette, menu, dialog, form, fb) = {
        let a = st.borrow();
        (a.card_open, a.palette.is_some(), win.get_menu_open(), a.dialog, a.form.is_some(), a.fb.is_some())
    };
    if name == "back" {
        st.borrow_mut().toggle_card();
        return;
    }
    if card {
        if matches!(name, "a" | "b" | "start") {
            let mut a = st.borrow_mut();
            a.card_open = false;
            a.card_until = None;
        }
        return;
    }
    if palette {
        match name {
            "up" | "left" | "lb" => win.invoke_palette_navigate(-1),
            "down" | "right" | "rb" => win.invoke_palette_navigate(1),
            "lt" => win.invoke_palette_navigate(-8),
            "rt" => win.invoke_palette_navigate(8),
            "a" => win.invoke_palette_activate(-1),
            "b" | "start" => win.invoke_palette_close(),
            _ => {}
        }
        return;
    }
    if menu {
        menu_press(win, st, name);
        return;
    }
    if fb {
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
        return;
    }
    if form {
        form_press(win, st, name);
        return;
    }
    match dialog {
        4 | 5 => {
            if matches!(name, "a" | "b" | "start") {
                win.invoke_dialog_cancel();
            }
        }
        3 => match name {
            "a" | "start" => win.invoke_dialog_ok(),
            "b" => win.invoke_dialog_cancel(),
            _ => {}
        },
        _ => {
            if name == "start" {
                win.set_menu_open(true);
                let first = menu_stops(win).first().copied().unwrap_or(0);
                st.borrow_mut().menu_sel = first;
                st.borrow_mut().menu_open = true;
                win.set_menu_sel(first as i32);
            }
        }
    }
}

fn menu_press(win: &MainWindow, st: &Rc<RefCell<App>>, name: &str) {
    let stops = menu_stops(win);
    let cur = st.borrow().menu_sel;
    let pos = stops.iter().position(|&i| i == cur);
    let mut go = |p: Option<usize>| {
        if let Some(i) = p.and_then(|p| stops.get(p).copied()) {
            st.borrow_mut().menu_sel = i;
            win.set_menu_sel(i as i32);
        }
    };
    match name {
        "up" | "left" | "lb" | "down" | "right" | "rb" | "lt" | "rt" => {
            let step = match name {
                "up" | "left" | "lb" => -1,
                "down" | "right" | "rb" => 1,
                "lt" => -8,
                _ => 8,
            };
            let n = stops.len() as i64;
            if n > 0 {
                go(Some((pos.map_or(0, |p| p as i64 + step)).clamp(0, n - 1) as usize));
            }
        }
        "a" => {
            if let Some(e) = win.get_menu().row_data(cur).filter(|e| !e.separator && e.enabled) {
                win.set_menu_open(false);
                win.set_menu_sel(-1);
                st.borrow_mut().menu_open = false;
                win.invoke_menu_activated(e.id);
            }
        }
        "b" | "start" => {
            win.set_menu_open(false);
            win.set_menu_sel(-1);
            st.borrow_mut().menu_open = false;
        }
        _ => {}
    }
}

fn form_press(win: &MainWindow, st: &Rc<RefCell<App>>, name: &str) {
    let (stops, sel, kind, nsub) = {
        let a = st.borrow();
        let stops = a.form_stops();
        let sel = if stops.contains(&a.form_sel) { a.form_sel } else { stops.first().copied().unwrap_or(0) };
        let r = a.form.as_ref().and_then(|f| f.rows.get(sel));
        (stops, sel, r.map_or(0, |r| r.kind), r.map_or(0, |r| r.opts.len()))
    };
    let pos = stops.iter().position(|&i| i == sel);
    let mut a = st.borrow_mut();
    if a.form_sel != sel {
        a.form_sel = sel;
    }
    match name {
        "up" | "lb" | "down" | "rb" | "lt" | "rt" => {
            let step: i64 = match name {
                "up" | "lb" => -1,
                "down" | "rb" => 1,
                "lt" => -8,
                _ => 8,
            };
            if !stops.is_empty() {
                let p = (pos.map_or(0, |p| p as i64 + step)).clamp(0, stops.len() as i64 - 1) as usize;
                a.form_sel = stops[p];
                a.form_sub = 0;
            }
        }
        "left" | "right" => {
            let d = if name == "left" { -1 } else { 1 };
            match kind {
                3 => a.form_choice(sel, d),
                9 if nsub > 0 => a.form_sub = (a.form_sub as i64 + d as i64).clamp(0, nsub as i64 - 1) as usize,
                _ => {}
            }
        }
        "a" => match kind {
            3 => a.form_choice(sel, 1),
            4 => a.form_toggle(sel),
            8 => a.form_action(sel * 8),
            9 => {
                let sub = a.form_sub.min(nsub.saturating_sub(1));
                a.form_action(sel * 8 + sub)
            }
            _ => {}
        },
        "start" => {
            let b = a.form_start_button();
            a.form_button(b);
            a.maybe_start_ai();
        }
        "b" => {
            drop(a);
            win.invoke_dialog_cancel();
            return;
        }
        _ => {}
    }
}
