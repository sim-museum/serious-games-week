// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use slint::ComponentHandle;
use slint::platform::Key;

use crate::dialogs::{self, ACADEMY, Top};
use crate::play::Confirm;
use crate::{App, MainWindow, dialog_ok, open_palette};

pub const CARD_KEYS: &str = "Your controls\n\
\n\
Keyboard and mouse:  click or drag a piece to move it\n\
Ctrl+L  who is playing at this computer      F4  analysis on / off";

pub const CARD_PAD: &str = "Pad:  D-pad / stick  frame a square, then on past the board's edge to the buttons (your ring)      A  pick up / put down, or use the button\n\
B  let go of the piece      R3  pick with the pad: any square or button\n\
Buttons:  Resign, Offer draw, Accept / Decline a draw, Undo, Flip; the host also New game, Save, Load and the analysis pane\n\
Start:  the game menu; a guest's Start is the your-seat menu: controls card, text size, resign, draw, take-back, leave this game\n\
Promotion box:  A  queen      B  cancel";

impl App {
    pub fn pad_nav_open(&self) -> bool {
        self.palette.is_some() || self.dialog > 0 || self.card_open || self.about_open || dialogs::top_window().is_some() || self.left_prompt_up()
    }

    pub fn pad_lbrb_pair(&mut self, e: &iq_sgwplay::pads::PadEvent) -> bool {
        let now = Instant::now();
        if iq_ui::padnav::lbrb_pair(&mut self.lbrb, &e.name, e.repeat, now) {
            self.who_until = Some(now + iq_ui::padnav::WHO_FOR);
            return true;
        }
        false
    }

    pub fn card_text(&self) -> String {
        iq_ui::padnav::card_for(CARD_KEYS, CARD_PAD, self.pad_prompts())
    }

    pub fn pad_prompts(&self) -> bool {
        match self.controls {
            iq_sgwplay::controls::Controls::Auto => !self.pad_list.is_empty() && (self.follow.kind().is_pad() || self.keys_off),
            c => c.pad_prompts(!self.pad_list.is_empty()),
        }
    }

    pub fn choose_controls(&mut self, c: iq_sgwplay::controls::Controls) {
        use iq_sgwplay::controls::Controls;
        self.controls = c;
        self.controls_strict = false;
        self.controls_saved = c;
        if !c.takes_pads() {
            self.drop_pad_marks();
        }
        self.note = match c {
            Controls::Keyboard => "You play with the keyboard and mouse (the Players menu changes it).",
            Controls::Pad => "You play with a gamepad: its buttons are on the controls card (Back) and the hint bar.",
            Controls::Auto => "Automatic: the hints follow what you last touched.",
        }
        .into();
    }

    pub fn drop_pad_marks(&mut self) {
        self.pads.clear();
        self.pad_queue.clear();
        self.pad_key_shown = false;
        self.pad_grid_hint.clear();
        self.pad_key_last.clear();
    }

    pub fn who_text(&self) -> String {
        use kramnik::Mode;
        let g = &self.game;
        let name = |c: kramnik::Color| if c == kramnik::Color::W { "White" } else { "Black" };
        let pads = if self.pad_list.is_empty() { "no pads".to_string() } else { format!("{} pad{}", self.pad_list.len(), if self.pad_list.len() == 1 { "" } else { "s" }) };
        let here = if self.together.drivers.is_empty() { "keyboard and mouse" } else { "pad" };
        let (white, black, link) = match g.mode {
            Mode::Net => {
                let me = self.net.as_ref().map_or_else(|| "you".to_string(), |n| n.my_name.clone());
                let them = self.peer_name();
                let mine = format!("{me} (you, at this computer)");
                let theirs = format!("{them} (over the network)");
                let link = match &self.net {
                    Some(n) if n.connected => format!("connected to {them}"),
                    Some(_) => "waiting for the other player".to_string(),
                    None => "not connected".to_string(),
                };
                if g.human == kramnik::Color::W { (mine, theirs, link) } else { (theirs, mine, link) }
            }
            Mode::Ai => {
                let mine = format!("you ({here})");
                let theirs = format!("{} (computer)", self.opp_name());
                if g.human == kramnik::Color::W { (mine, theirs, "no network game".into()) } else { (theirs, mine, "no network game".into()) }
            }
            Mode::SelfPlay => ("computer".into(), "computer".into(), "no network game".into()),
            _ => (format!("at this computer ({here})"), format!("at this computer ({here})"), "no network game".into()),
        };
        format!("Who is playing\n{}: {white}\n{}: {black}\nConnection: {link}\nThis computer: {pads}", name(kramnik::Color::W), name(kramnik::Color::B))
    }
}

pub fn cancel_dialog(a: &mut App) {
    if a.dialog == 4 {
        let n = buttons_of(a);
        a.answer(n.saturating_sub(1));
        a.confirm_btn = 0;
        return;
    }
    a.dialog = 0;
    a.dialog_error.clear();
    a.fb_close();
}

fn buttons_of(a: &App) -> usize {
    match &a.confirm {
        Some(Confirm::RatedUnfinished) => 3,
        Some(_) => 2,
        None => 0,
    }
}

fn key(win: &MainWindow, k: Key, shift: bool) {
    iq_ui::padnav::send_key(win.window(), k, shift);
}

fn tab(win: &MainWindow, back: bool) {
    iq_ui::padnav::send_tab(win.window(), back);
}

pub fn run(win: &MainWindow, st: &Rc<RefCell<App>>) -> bool {
    let want = st.borrow_mut().screen_wanted.take();
    if let Some(screen) = want {
        st.borrow_mut().win_mode.lobby(screen, win.window());
    }
    let (queue, expired) = {
        let mut a = st.borrow_mut();
        a.about_open = win.get_about_open() || win.get_aids_used_open();
        let expired = a.who_until.is_some_and(|t| t <= Instant::now());
        if expired {
            a.who_until = None;
        }
        (std::mem::take(&mut a.pad_queue), expired)
    };
    let analog = st.borrow().analog.clone().filter(|t| !t.closed());
    if analog.is_some() && st.borrow().help.open {
        for (_, name, repeat) in queue {
            if !repeat || matches!(name.as_str(), "up" | "down" | "left" | "right") {
                st.borrow_mut().help_pad(&name);
            }
        }
        return true;
    }
    if let Some(t) = analog {
        for (pad, name, repeat) in queue {
            t.pad(&iq_pad::dev::PadEvent { pad, name, repeat });
        }
        return true;
    }
    let mut changed = expired;
    changed |= crate::padlayer::run(win, st, queue);
    changed
}

pub fn press(win: &MainWindow, st: &Rc<RefCell<App>>, name: &str) {
    if st.borrow().help.open {
        st.borrow_mut().help_pad(name);
        return;
    }
    if name == "back" {
        let mut a = st.borrow_mut();
        let at = a.pad_help_at();
        a.toggle_help(at);
        return;
    }
    if st.borrow().left_prompt_up() {
        st.borrow_mut().left_pad(name);
        return;
    }
    let (palette, dialog, top) = {
        let a = st.borrow();
        (a.palette.is_some(), a.dialog, dialogs::top_window())
    };
    if win.get_about_open() {
        if matches!(name, "a" | "b" | "start") {
            win.set_about_open(false);
            st.borrow_mut().about_open = false;
            win.invoke_focus_host();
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
    if dialog > 0 {
        dialog_press(win, st, dialog, name);
        return;
    }
    if let Some(t) = top {
        window_press(st, t, name);
        return;
    }
    if name == "start" {
        open_palette(win, &mut st.borrow_mut());
    }
}

fn dialog_press(win: &MainWindow, st: &Rc<RefCell<App>>, dialog: u8, name: &str) {
    match dialog {
        3 => match name {
            "up" | "down" | "lt" | "rt" => {
                let step: i64 = match name {
                    "up" => -1,
                    "down" => 1,
                    "lt" => -8,
                    _ => 8,
                };
                let row = {
                    let mut a = st.borrow_mut();
                    let rows = a.chooser.rows.clone();
                    if rows.is_empty() {
                        return;
                    }
                    let cur = a.chooser.sel.and_then(|s| rows.iter().position(|&r| r == s));
                    let new = match cur {
                        Some(p) => (p as i64 + step).clamp(0, rows.len() as i64 - 1) as usize,
                        None => 0,
                    };
                    a.chooser.sel = Some(rows[new]);
                    new
                };
                win.invoke_scroll_chooser(row as i32);
            }
            "left" | "lb" => tab(win, true),
            "right" | "rb" => tab(win, false),
            "a" | "start" => dialog_ok(win, &mut st.borrow_mut()),
            "b" => cancel_dialog(&mut st.borrow_mut()),
            _ => {}
        },
        4 => {
            let mut a = st.borrow_mut();
            let n = buttons_of(&a);
            match name {
                "up" | "down" => {
                    if let Some(Confirm::Experience(i)) = a.confirm {
                        let last = kramnik::rating::LEVELS.len() - 1;
                        a.confirm = Some(Confirm::Experience(if name == "up" { i.saturating_sub(1) } else { (i + 1).min(last) }));
                    }
                }
                "left" | "lb" => a.confirm_btn = a.confirm_btn.saturating_sub(1),
                "right" | "rb" => a.confirm_btn = (a.confirm_btn + 1).min(n.saturating_sub(1)),
                "a" | "start" => {
                    let choice = a.confirm_btn.min(n.saturating_sub(1));
                    a.answer(choice);
                    a.confirm_btn = 0;
                }
                "b" => cancel_dialog(&mut a),
                _ => {}
            }
        }
        1 | 2 => {
            let act = st.borrow().fb.as_ref().and_then(|b| iq_ui::padnav::fb_pad(b, name));
            match act {
                Some(iq_ui::padnav::FbPad::Event(e)) => st.borrow_mut().fb_event(e),
                Some(iq_ui::padnav::FbPad::Cancel) => cancel_dialog(&mut st.borrow_mut()),
                None => {}
            }
        }
        8 => match name {
            "a" | "start" => dialog_ok(win, &mut st.borrow_mut()),
            "b" => cancel_dialog(&mut st.borrow_mut()),
            _ => {}
        },
        _ => match name {
            "up" | "lb" => tab(win, true),
            "down" | "rb" => tab(win, false),
            "left" => key(win, Key::LeftArrow, false),
            "right" => key(win, Key::RightArrow, false),
            "a" => key(win, Key::Return, false),
            "start" => dialog_ok(win, &mut st.borrow_mut()),
            "b" => cancel_dialog(&mut st.borrow_mut()),
            _ => {}
        },
    }
}

fn window_press(st: &Rc<RefCell<App>>, top: Top, name: &str) {
    let mut a = st.borrow_mut();
    match top {
        Top::Viewer if a.viewer_cursor_on() => match name {
            "left" => a.viewer_cursor_step(-1, 0),
            "right" => a.viewer_cursor_step(1, 0),
            "up" => a.viewer_cursor_step(0, -1),
            "down" => a.viewer_cursor_step(0, 1),
            "a" => a.viewer_cursor_pick(),
            "b" | "x" => a.viewer_cursor_toggle(),
            "lb" => a.viewer_back(),
            "rb" => a.viewer_next(),
            "y" => a.viewer_leave(),
            _ => {}
        },
        Top::Viewer => match name {
            "left" => a.viewer_back(),
            "right" | "a" => a.viewer_next(),
            "lb" => a.viewer_prev_marked(),
            "rb" => a.viewer_next_marked(),
            "down" => a.viewer_enter(),
            "up" => a.viewer_leave(),
            "lt" => a.viewer_first(),
            "rt" => a.viewer_last(),
            "x" => a.viewer_cursor_toggle(),
            "y" => a.viewer_engine_move(),
            "ls" => a.viewer_auto_toggle(),
            "b" if a.viewer_auto_on() => a.viewer_auto_toggle(),
            "b" | "start" => a.close_viewer(),
            _ => {}
        },
        Top::Post => {
            let (n, sel) = a.dlg.post.as_ref().map_or((0, None), |p| (p.rows.len(), p.sel));
            match name {
                "up" | "down" | "lt" | "rt" if n > 0 => {
                    let step: i64 = match name {
                        "up" => -1,
                        "down" => 1,
                        "lt" => -8,
                        _ => 8,
                    };
                    let row = match sel {
                        Some(s) => (s as i64 + step).clamp(0, n as i64 - 1) as usize,
                        None => 0,
                    };
                    a.post_moment(row);
                }
                "a" => a.post_practise(),
                "x" => a.post_suggest(),
                "b" | "start" => a.close_post(),
                _ => {}
            }
        }
        Top::Rating => {
            if matches!(name, "a" | "b" | "start") {
                dialogs::hide_rating();
            }
        }
        Top::Academy(kind) => match name {
            "up" | "down" if kind == ACADEMY => {
                let n = a.dlg.academy.as_ref().map_or(0, |x| x.lessons().len());
                let cur = a.dlg.academy.as_ref().and_then(|x| x.lesson).unwrap_or(0) as i64;
                if n > 0 {
                    a.dlg_list((cur + if name == "up" { -1 } else { 1 }).clamp(0, n as i64 - 1) as usize);
                }
            }
            "left" | "lb" => a.dlg_prev(kind),
            "right" | "rb" | "a" => a.dlg_next(kind),
            "x" => a.dlg_play(kind),
            "y" => a.dlg_show(kind),
            "b" | "start" => {
                if kind == dialogs::TOUR {
                    a.dlg_later();
                } else {
                    dialogs::hide_academy(kind);
                }
            }
            _ => {}
        },
    }
}
