// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_help::{Binding, Book, Device};

#[allow(unused_imports)]
use crate::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardAct {
    Nav(i32),
    Cmd(usize),
    Ponder,
}

pub fn board_key_raw(text: &str, ctrl: bool, shift: bool) -> Option<BoardAct> {
    let text = text.to_string();
    let t = text.to_lowercase();
    use slint::platform::Key;
    let is = |k: Key| text.as_str() == String::from(char::from(k));
    let sh = shift || (text.chars().count() == 1 && text.chars().all(char::is_uppercase));
    let mut cmd: Option<usize> = None;
    let mut nav: Option<i32> = None;
    if ctrl {
        if is(Key::LeftArrow) || is(Key::Home) {
            nav = Some(-2);
        } else if is(Key::RightArrow) || is(Key::End) {
            nav = Some(2);
        } else if is(Key::Delete) {
            cmd = Some(C_DELNODE);
        } else if t == "h" || t == "\u{8}" {
            cmd = Some(C_RESET);
        } else if t == "c" || t == "\u{3}" {
            cmd = Some(C_COPY);
        } else if t == "v" || t == "\u{16}" {
            cmd = Some(C_PASTE);
        }
    } else if is(Key::LeftArrow) || t == "z" {
        nav = Some(if sh { -10 } else { -1 });
    } else if is(Key::RightArrow) || t == "x" {
        nav = Some(if sh { 10 } else { 1 });
    } else if is(Key::Home) {
        nav = Some(-2);
    } else if is(Key::End) {
        nav = Some(2);
    } else if is(Key::UpArrow) {
        cmd = Some(C_BRANCHUP);
    } else if is(Key::DownArrow) {
        cmd = Some(C_BRANCHDOWN);
    } else if t == "b" {
        cmd = Some(if sh { C_MAINBACK } else { C_BRANCHBACK });
    } else if t == "n" {
        cmd = Some(if sh { C_PREVMISTAKE } else { C_NEXTMISTAKE });
    } else if t == "j" {
        cmd = Some(if sh { C_REVIEW_PREV } else { C_REVIEW_NEXT });
    } else if t == "v" && !sh {
        cmd = Some(C_REVIEW_VAR);
    } else if text.as_str() == "\n" || text.as_str() == "\r" {
        cmd = Some(C_AIMOVE);
    } else if t == "p" {
        cmd = Some(C_PASS);
    } else if is(Key::PageUp) {
        cmd = Some(C_MAKEMAIN);
    } else if t == "c" {
        cmd = Some(C_COLLAPSE);
    } else if is(Key::Pause) {
        cmd = Some(C_PAUSE);
    } else if text.as_str() == "`" || text.as_str() == "~" || is(Key::F12) {
        cmd = Some(C_ZEN);
    } else if is(Key::F2) {
        cmd = Some(C_REANALYZE);
    } else if is(Key::F3) {
        cmd = Some(C_REPORT);
    } else if is(Key::F10) {
        cmd = Some(C_TSUMEGO);
    } else if text.as_str() == " " && shift {
        cmd = Some(C_QUIET);
    } else if !shift || t == text.as_str() {
        cmd = match t.as_str() {
            "q" => Some(A_NEXT),
            "w" => Some(A_DOTS),
            "e" => Some(A_TOP),
            "r" => Some(A_POLICY),
            "t" => Some(A_OWN),
            "m" => Some(A_NUMS),
            "k" => Some(C_COORDS),
            _ => None,
        };
    }
    if let Some(d) = nav {
        return Some(BoardAct::Nav(d));
    }
    cmd.map(BoardAct::Cmd)
}

pub fn file_key_raw(text: &str, ctrl: bool, shift: bool) -> Option<BoardAct> {
    let text = text.to_string();
    let t = text.to_lowercase();
    let mut cmd = None;
    if ctrl && (t == "n" || t == "\u{e}") {
        cmd = Some(C_NEW);
    } else if ctrl && (t == "l" || t == "\u{c}") {
        cmd = Some(C_LOAD);
    } else if ctrl && (t == "s" || t == "\u{13}") {
        cmd = Some(C_SAVE);
    } else if ctrl && (t == "d" || t == "\u{4}") {
        cmd = Some(C_SAVEAS);
    } else if ctrl && (t == "z" || t == "\u{1a}") {
        cmd = Some(C_UNDO);
    } else if ctrl && (t == "e" || t == "\u{5}") {
        cmd = Some(C_ANNOTATED);
    } else if ctrl && (t == "o" || t == "\u{f}") {
        cmd = Some(C_REPLAY);
    } else if !ctrl && text.as_str() == String::from(char::from(slint::platform::Key::LeftArrow)) {
        cmd = Some(C_PREV);
    } else if !ctrl && text.as_str() == String::from(char::from(slint::platform::Key::RightArrow)) {
        cmd = Some(C_NEXT);
    }
    if cmd.is_none() && !ctrl && !shift {
        cmd = match text.as_str() {
            "a" => Some(C_EXTRA),
            "s" => Some(C_EQUALIZE),
            "d" => Some(C_SWEEP),
            "f" => Some(C_ALTERNATIVE),
            "g" => Some(C_SELBOX),
            "i" => Some(C_INSERT),
            "l" => Some(C_PLAYTOEND),
            _ => None,
        };
    }
    if cmd.is_none() && !ctrl && text.as_str() == " " {
        return Some(BoardAct::Ponder);
    }
    cmd.map(BoardAct::Cmd)
}

use BoardAct::{Cmd, Nav};

pub type KeyTable = &'static [(&'static [&'static str], BoardAct, &'static str)];

pub const BOARD_KEYS: KeyTable = &[
    (&["Left", "Z"], Nav(-1), "one move back"),
    (&["Right", "X"], Nav(1), "one move on"),
    (&["Shift+Left", "Shift+Z"], Nav(-10), "ten moves back"),
    (&["Shift+Right", "Shift+X"], Nav(10), "ten moves on"),
    (&["Home", "Ctrl+Left", "Ctrl+Home"], Nav(-2), "to the first move"),
    (&["End", "Ctrl+Right", "Ctrl+End"], Nav(2), "to the last move"),
    (&["Up"], Cmd(C_BRANCHUP), "the branch above"),
    (&["Down"], Cmd(C_BRANCHDOWN), "the branch below"),
    (&["B"], Cmd(C_BRANCHBACK), "back to the branch point"),
    (&["Shift+B"], Cmd(C_MAINBACK), "back to the main branch"),
    (&["N"], Cmd(C_NEXTMISTAKE), "next mistake"),
    (&["Shift+N"], Cmd(C_PREVMISTAKE), "previous mistake"),
    (&["PageUp"], Cmd(C_MAKEMAIN), "make this the main branch"),
    (&["C", "Shift+C"], Cmd(C_COLLAPSE), "collapse the branch"),
    (&["Ctrl+Delete"], Cmd(C_DELNODE), "delete this move and what follows"),
    (&["Enter"], Cmd(C_AIMOVE), "the computer plays a move"),
    (&["P", "Shift+P"], Cmd(C_PASS), "pass"),
    (&["Pause"], Cmd(C_PAUSE), "stop or start the clock"),
    (&["J"], Cmd(C_REVIEW_NEXT), "review: next key moment"),
    (&["Shift+J"], Cmd(C_REVIEW_PREV), "review: previous key moment"),
    (&["V"], Cmd(C_REVIEW_VAR), "review: the engine's line, and back"),
    (&["Q"], Cmd(A_NEXT), "show the next moves"),
    (&["W"], Cmd(A_DOTS), "evaluation dots"),
    (&["E"], Cmd(A_TOP), "hints: the top moves"),
    (&["R"], Cmd(A_POLICY), "policy (where the engine looks)"),
    (&["T"], Cmd(A_OWN), "ownership (whose area)"),
    (&["M"], Cmd(A_NUMS), "move numbers"),
    (&["K"], Cmd(C_COORDS), "coordinates"),
    (&["Shift+Space"], Cmd(C_QUIET), "continuous analysis, quietly"),
    (&["F2"], Cmd(C_REANALYZE), "analyse the game again"),
    (&["F3"], Cmd(C_REPORT), "the game report"),
    (&["F10"], Cmd(C_TSUMEGO), "tsumego frame"),
    (&["`", "Shift+`", "F12"], Cmd(C_ZEN), "zen mode (three states)"),
    (&["Ctrl+H"], Cmd(C_RESET), "reset the analysis"),
    (&["Ctrl+C"], Cmd(C_COPY), "copy the game (SGF)"),
    (&["Ctrl+V"], Cmd(C_PASTE), "load a game (SGF) from the clipboard"),
];

pub const FILE_KEYS: KeyTable = &[
    (&["Ctrl+N"], Cmd(C_NEW), "new game"),
    (&["Ctrl+L"], Cmd(C_LOAD), "open a game file"),
    (&["Ctrl+S"], Cmd(C_SAVE), "save the game"),
    (&["Ctrl+D"], Cmd(C_SAVEAS), "save the game as"),
    (&["Ctrl+Z"], Cmd(C_UNDO), "undo"),
    (&["Ctrl+E"], Cmd(C_ANNOTATED), "save the game with all variations and notes (SGF + PDF)"),
    (&["Ctrl+O"], Cmd(C_REPLAY), "open a saved game"),
    (&["Left"], Cmd(C_PREV), "one move back"),
    (&["Right"], Cmd(C_NEXT), "one move on"),
    (&["A"], Cmd(C_EXTRA), "extra analysis"),
    (&["S"], Cmd(C_EQUALIZE), "equalize the analysis"),
    (&["D"], Cmd(C_SWEEP), "sweep the board"),
    (&["F"], Cmd(C_ALTERNATIVE), "alternatives to this move"),
    (&["G"], Cmd(C_SELBOX), "analyse a region"),
    (&["I"], Cmd(C_INSERT), "insert moves"),
    (&["L"], Cmd(C_PLAYTOEND), "play to the end"),
    (&["Space"], BoardAct::Ponder, "continuous analysis on or off"),
];

pub fn lookup(table: KeyTable, chord: &str) -> Option<BoardAct> {
    let norm = |c: &str| iq_help::bind::split_chord(c).iter().map(|p| iq_help::bind::canonical(Device::Keyboard, p).unwrap_or_default()).collect::<Vec<_>>();
    let want = norm(chord);
    if let Some(e) = table.iter().find(|(ks, _, _)| ks.iter().any(|k| norm(k) == want)) {
        return Some(e.1);
    }
    let last = want.last().cloned().unwrap_or_default();
    let letter = last.len() == 1 && last.chars().all(|c| c.is_ascii_alphabetic());
    if want.first().is_some_and(|m| m == "Shift") && want.len() == 2 && !letter {
        let base = vec![last];
        return table.iter().find(|(ks, _, _)| ks.iter().any(|k| norm(k) == base)).map(|e| e.1);
    }
    None
}

fn table_bindings(table: KeyTable, group: &str, skip: &[Vec<String>]) -> Vec<Binding> {
    let norm = |c: &str| iq_help::bind::split_chord(c).iter().map(|p| iq_help::bind::canonical(Device::Keyboard, p).unwrap_or_default()).collect::<Vec<_>>();
    table
        .iter()
        .filter_map(|(ks, _, what)| {
            let keys: Vec<&str> = ks.iter().copied().filter(|k| !skip.contains(&norm(k))).collect();
            (!keys.is_empty()).then(|| Binding::keys(&keys, what).group(group))
        })
        .collect()
}

pub const CONTEXTS: &[&str] = &[
    "play", "analyze", "review", "lesson", "problem", "net", "room", "lobby", "menu", "palette", "analog", "left", "dialog.files",
    "dialog.about", "form.players", "form.ai", "form.clock", "form.teacher", "form.settings", "form.network", "form.learn",
    "form.report", "form.treemenu", "form.newgame", "form.saveas", "form.reanalyze", "form.tsumego", "form.recovery",
];

pub fn form_context(id: crate::forms::FormId) -> String {
    format!("form.{}", format!("{id:?}").to_lowercase())
}

pub fn bindings(ctx: &str, guest: bool) -> Vec<Binding> {
    let b = iq_pad::buttons::DEFAULT;
    let board = matches!(ctx, "play" | "analyze" | "review" | "lesson" | "problem" | "net");
    let mut v = Vec::new();
    if board {
        let net = ctx == "net";
        v.extend(iq_ui::help::suite_keys(net));
        if net {
            v.extend(table_bindings(BOARD_KEYS, "On the board", &[vec!["Enter".to_string()]]));
        } else {
            v.extend(table_bindings(BOARD_KEYS, "On the board", &[]));
        }
        let shadowed: Vec<Vec<String>> = vec![vec!["Left".into()], vec!["Right".into()]];
        v.extend(table_bindings(FILE_KEYS, "Files and analysis", &shadowed));
        v.push(Binding::key("Alt+A", "the real board under a camera").group("Files and analysis"));
        v.push(Binding::mouse("Left", "play on an empty point; on the move tree: go to that move"));
        v.push(Binding::mouse("Move", "over a top move: preview its line"));
        v.push(Binding::mouse("Wheel", "step through the moves (over a preview: its line)"));
        v.push(Binding::mouse("Middle", "over a top move: play its line"));
        v.push(Binding::mouse("Right", "on the move tree: its menu"));
        v.push(Binding::pad("Dpad", "frame a point or a button"));
        v.push(Binding::pad(iq_ui::help::pad_id(b.use_), "play there / press the button"));
        v.push(Binding::pad("X", "pass"));
        if ctx == "review" && !guest {
            v.push(Binding::new(Device::Pad, &["LT", "RT"], "previous / next move"));
        }
        if guest {
            v.push(Binding::pad(iq_ui::help::pad_id(b.menu), "your seat's menu: help, pass, undo, resign, text size, leave"));
            v.extend(iq_ui::help::suite_pad(&b, false).into_iter().filter(|x| x.keys[0] != iq_ui::help::pad_id(b.menu)));
        } else {
            v.extend(iq_ui::help::suite_pad(&b, false));
        }
        return v;
    }
    match ctx {
        "menu" => v.extend(iq_ui::help::menu_bindings(&b)),
        "palette" => {
            v.push(Binding::key("Ctrl+K", "open this search").group("Command search"));
            v.push(Binding::keys(&["Up", "Down"], "choose a command").group("Command search"));
            v.push(Binding::key("Enter", "run it").group("Command search"));
            v.push(Binding::key("Esc", "close").group("Command search"));
            v.push(Binding::mouse("Left", "run a command"));
        }
        "room" => {
            v.push(Binding::key("Enter", "Start (again: not ready)").group("Waiting room"));
            v.push(Binding::key("Esc", "leave the room").group("Waiting room"));
            v.push(Binding::key("F1", "help (this page)").group("Waiting room"));
            v.push(Binding::mouse("Left", "the room's buttons"));
            v.extend(iq_ui::help::dialog_bindings(&b).into_iter().filter(|x| x.device == Device::Pad));
        }
        "left" => {
            v.push(Binding::keys(&["Left", "Right"], "choose: wait, go on alone, or quit").group("A player left"));
            v.push(Binding::key("Enter", "use the choice").group("A player left"));
            v.push(Binding::mouse("Left", "the buttons"));
            v.push(Binding::pad("Dpad", "choose"));
            v.push(Binding::pad("A", "use it"));
        }
        _ => {
            v.extend(iq_ui::help::dialog_bindings(&b));
        }
    }
    v
}

pub fn book(card: &str) -> Book {
    let mut b = Book::parse(include_str!("../help/go.md")).expect("help/go.md");
    let ctx: Vec<(&str, Vec<Binding>)> = CONTEXTS.iter().map(|c| (*c, bindings(c, false))).collect();
    iq_help::add_command_topics(&mut b, &ctx);
    b.add(Some("commands"), "commands.card", "All keys in one list", card);
    b
}

pub fn new_help() -> iq_help::Help {
    iq_help::Help::new(book(""))
}

impl App {
    pub fn help_context(&self, win: &MainWindow) -> String {
        if self.left_prompt_up() {
            "left".into()
        } else if win.get_palette_open() {
            "palette".into()
        } else if win.get_lobby_open() {
            "lobby".into()
        } else if let Some(f) = &self.form {
            form_context(f.id)
        } else if self.dialog == 4 {
            "dialog.about".into()
        } else if self.dialog != 0 {
            "dialog.files".into()
        } else if win.get_menu_open() {
            "menu".into()
        } else if self.in_room() {
            "room".into()
        } else if self.analog.is_some() {
            "analog".into()
        } else if self.net.as_ref().is_some_and(|n| n.colour.is_some()) {
            "net".into()
        } else if self.learn.start.is_some() {
            "problem".into()
        } else if self.learn.lesson.is_some() {
            "lesson".into()
        } else if win.get_review_on() || win.get_game_over() {
            "review".into()
        } else if self.play_mode == 1 {
            "analyze".into()
        } else {
            "play".into()
        }
    }

    pub fn help_sync(&mut self, win: &MainWindow) {
        if self.card_open && !self.help.open {
            let card = self.controls_text();
            self.help.book.add(Some("commands"), "commands.card", "All keys in one list", &card);
            let ctx = self.help_context(win);
            let devices = if self.pad_prompts() { vec![Device::Pad, Device::Keyboard, Device::Mouse] } else { vec![Device::Keyboard, Device::Mouse, Device::Pad] };
            self.help.open_at(&ctx, bindings(&ctx, false), &devices, self.pad_prompts());
        } else if !self.card_open && self.help.open {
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
                self.card_open = false;
                self.card_until = None;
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
                self.card_open = false;
                self.card_until = None;
            }
        }
        true
    }

    pub fn help_click(&mut self, c: iq_help::Click) {
        if self.help.click(c) == iq_help::Outcome::Close {
            self.help.close();
            self.card_open = false;
            self.card_until = None;
        }
    }
}

iq_ui::help_bridge!(MainWindow);
