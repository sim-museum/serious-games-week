// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use iq_help::{Binding, Book, Device};
use slint::platform::Key;
use slint::{ComponentHandle, SharedString};

use crate::dialogs::{self, ACADEMY, PRACTICE, PUZZLES, TOUR, Top};
use crate::play::Confirm;
use crate::{App, HelpCallout, HelpData, HelpLegendRow, HelpPart, HelpTreeRow, MainWindow};

pub const BOOK: &str = include_str!("../help/kramnik.md");

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HelpWin {
    #[default]
    Main,
    Viewer,
    Post,
    Rating,
    Academy(usize),
    Tourney,
}

impl HelpWin {
    pub fn of_top(t: Top) -> HelpWin {
        match t {
            Top::Viewer => HelpWin::Viewer,
            Top::Post => HelpWin::Post,
            Top::Rating => HelpWin::Rating,
            Top::Academy(k) => HelpWin::Academy(k),
        }
    }

    pub fn visible(self) -> bool {
        match self {
            HelpWin::Main => true,
            HelpWin::Viewer => crate::viewer::viewer_visible(),
            HelpWin::Post => dialogs::with_post_window(|w| w.window().is_visible()) == Some(true),
            HelpWin::Rating => dialogs::with_rating_window(|w| w.window().is_visible()) == Some(true),
            HelpWin::Academy(k) => dialogs::with_academy_window(k, |w| w.window().is_visible()) == Some(true),
            HelpWin::Tourney => crate::with_tourney_window(|w| w.window().is_visible()) == Some(true),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainAct {
    Help,
    Search,
    Who,
    Menu,
    Chat,
    Lobby,
    PaneText(i32),
    Analysis,
    Column,
}

pub fn main_key_raw(text: &str, ctrl: bool, alt: bool, shift: bool, net: bool) -> Option<MainAct> {
    let t = text.to_lowercase();
    let named = |k: Key| text == String::from(char::from(k));
    if ctrl && !alt && (t == "k" || t == "\u{b}" || (shift && (t == "p" || t == "\u{10}"))) {
        return Some(MainAct::Search);
    }
    if named(Key::F1) && !ctrl {
        return Some(MainAct::Help);
    }
    if text == "\t" && !ctrl && !alt {
        return Some(MainAct::Who);
    }
    if named(Key::Escape) && !ctrl {
        return Some(MainAct::Menu);
    }
    if (text == "\n" || text == "\r") && !ctrl && net {
        return Some(MainAct::Chat);
    }
    if ctrl && !alt && !shift && (t == "l" || t == "\u{c}") && !net {
        return Some(MainAct::Lobby);
    }
    if !ctrl && !alt && matches!(text, "+" | "=" | "-") {
        return Some(MainAct::PaneText(if text == "-" { -1 } else { 1 }));
    }
    if named(Key::F4) && !ctrl {
        return Some(MainAct::Analysis);
    }
    if !ctrl && !alt && (named(Key::PageUp) || named(Key::PageDown) || named(Key::Home) || named(Key::End)) {
        return Some(MainAct::Column);
    }
    None
}

pub type Entry<A> = (&'static [&'static str], A, &'static str);

use MainAct::*;

pub const MAIN_KEYS: &[Entry<MainAct>] = &[
    (&["F1"], Help, "help (this page)"),
    (&["Ctrl+K", "Ctrl+Shift+P"], Search, "the game menu: search every command"),
    (&["Tab"], Who, "hold: who is playing"),
    (&["Esc"], Menu, "game menu (a box closes first)"),
    (&["+"], PaneText(1), "analysis column and move list: larger text"),
    (&["-"], PaneText(-1), "analysis column and move list: smaller text"),
    (&["F4"], Analysis, "the analysis column on / off"),
    (&["PageUp", "PageDown", "Home", "End"], Column, "the game column: a page up / down, its top / its foot"),
];
pub const SOLO_KEYS: &[Entry<MainAct>] = &[(&["Ctrl+L"], Lobby, "who is playing at this computer (pads, monitors)")];
pub const NET_KEYS: &[Entry<MainAct>] = &[(&["Enter"], Chat, "the chat: type, Enter sends, Esc goes back to the board")];

pub fn main_keys(net: bool) -> Vec<Entry<MainAct>> {
    let mut v = MAIN_KEYS.to_vec();
    v.extend_from_slice(if net { NET_KEYS } else { SOLO_KEYS });
    v
}

pub const MENU_LETTERS: [&str; 7] = ["P", "R", "C", "T", "A", "V", "H"];

pub const VIEWER_KEYS: &[Entry<&str>] = &[
    (&["Left"], "back", "one move back"),
    (&["Right"], "next", "one move on"),
    (&["Home"], "first", "to the start"),
    (&["End"], "last", "to the last move"),
    (&["Down"], "enter", "into the engine's better line"),
    (&["Up"], "leave", "back to the main line"),
    (&["PageUp"], "prev-marked", "the previous marked move"),
    (&["PageDown"], "next-marked", "the next marked move"),
    (&["E"], "engine-move", "the engine plays the next move"),
    (&["A"], "auto-toggle", "auto-play on / off"),
    (&["L"], "explain", "explain the engine's lines"),
    (&["M"], "cursor-toggle", "a square cursor for your own move"),
    (&["Esc"], "close", "close the viewer (while auto-play runs: stop it)"),
];

pub const VIEWER_OWN_KEYS: &[Entry<&str>] = &[
    (&["Left", "Right", "Up", "Down"], "cursor-step", "move the square cursor"),
    (&["Enter", "Space"], "cursor-pick", "pick up / put down the piece"),
    (&["Backspace"], "leave", "back to the main line"),
    (&["M", "Esc"], "cursor-toggle", "take the cursor off"),
];

pub fn lookup<A: Copy>(table: &[Entry<A>], chord: &str) -> Option<A> {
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

pub fn lookup_viewer(table: &[Entry<&'static str>], chord: &str) -> Option<&'static str> {
    lookup(table, chord).or_else(|| {
        let l = chord.strip_prefix("Shift+")?;
        (l.len() == 1 && l.chars().all(|c| c.is_ascii_alphabetic())).then(|| lookup(table, l)).flatten()
    })
}

fn table_bindings<A>(table: &[Entry<A>], group: &str, skip: &[&str]) -> Vec<Binding> {
    table
        .iter()
        .filter_map(|(ks, _, what)| {
            let keys: Vec<&str> = ks.iter().copied().filter(|k| !skip.contains(k)).collect();
            (!keys.is_empty()).then(|| {
                let b = Binding::keys(&keys, what).group(group);
                if keys.contains(&"+") { b.shown(&keys.join(" / ")) } else { b }
            })
        })
        .collect()
}

pub const CONTEXTS: &[&str] = &[
    "play.ai", "play.human", "play.self", "net", "over", "review", "promotion", "menu", "menu.seat", "lobby", "room", "left",
    "analog", "about", "files.save", "files.load", "chooser", "question.adjourn", "question.resume", "question.level",
    "question.resign", "question.blunder", "host", "join", "tournament.new", "threshold", "handicap", "academy", "puzzles",
    "practice", "tour", "post", "rating", "viewer", "viewer.own", "tourney",
];

pub fn question_context(c: Option<&Confirm>) -> &'static str {
    match c {
        Some(Confirm::RatedUnfinished) => "question.adjourn",
        Some(Confirm::Resume(_)) => "question.resume",
        Some(Confirm::Experience(_)) => "question.level",
        Some(Confirm::Blunder(_)) => "question.blunder",
        Some(Confirm::Resign) | None => "question.resign",
    }
}

pub fn dialog_context(dialog: u8, c: Option<&Confirm>) -> Option<&'static str> {
    Some(match dialog {
        1 => "files.save",
        2 => "files.load",
        3 => "chooser",
        4 => question_context(c),
        5 => "host",
        6 => "join",
        7 => "tournament.new",
        8 => "threshold",
        9 => "handicap",
        _ => return None,
    })
}

pub fn window_context(w: HelpWin, own_cursor: bool) -> &'static str {
    match w {
        HelpWin::Academy(ACADEMY) => "academy",
        HelpWin::Academy(PUZZLES) => "puzzles",
        HelpWin::Academy(PRACTICE) => "practice",
        HelpWin::Academy(TOUR) => "tour",
        HelpWin::Academy(_) => "academy",
        HelpWin::Post => "post",
        HelpWin::Rating => "rating",
        HelpWin::Viewer if own_cursor => "viewer.own",
        HelpWin::Viewer => "viewer",
        HelpWin::Tourney => "tourney",
        HelpWin::Main => "play.ai",
    }
}

const G_EVERY: &str = "In every game";
const G_BOARD: &str = "On the board";
const G_BOX: &str = "In this box";
const G_WIN: &str = "In this window";

fn window_keys() -> Vec<Binding> {
    vec![
        Binding::keys(&["Tab", "Shift+Tab"], "next / previous button").group(G_WIN),
        Binding::key("Space", "press the button in focus").group(G_WIN),
        Binding::key("F1", "help (this page)").group(G_WIN),
        Binding::key("F11", "full screen and back").group(G_WIN),
        Binding::keys(&["Ctrl+=", "Ctrl+-", "Ctrl+0"], "text larger / smaller / normal").shown("Ctrl + / - / 0").group(G_WIN),
    ]
}

fn window_pad(b: &iq_pad::buttons::Buttons) -> Vec<Binding> {
    use iq_ui::help::pad_id;
    vec![
        Binding::pad("Dpad", "move the ring to a button, a list or the board"),
        Binding::new(Device::Pad, &[pad_id(b.prev), pad_id(b.next)], "previous / next button"),
        Binding::pad(pad_id(b.use_), "press it"),
        Binding::pad(pad_id(b.back), "back, or close the window"),
        Binding::new(Device::Pad, &["LT", "RT"], "scroll a page up / down"),
        Binding::pad(pad_id(b.open), "pick mode: a 3x3 grid on your screen (D-pad: square, A: its points, A: press it, B: back)"),
        Binding::pad(pad_id(b.sub), "while picking: a finer grid inside the square"),
        Binding::pad(pad_id(b.card), "help (this page)"),
    ]
}

fn box_keys() -> Vec<Binding> {
    vec![
        Binding::keys(&["Tab", "Shift+Tab"], "next / previous field or button").group(G_BOX),
        Binding::keys(&["Up", "Down"], "change a choice or move in a list").group(G_BOX),
        Binding::key("Space", "tick a box or press the button in focus").group(G_BOX),
        Binding::key("Esc", "from a text box: cancel the box").group(G_BOX),
        Binding::key("F1", "help (this page)").group(G_BOX),
    ]
}

pub fn bindings(ctx: &str) -> Vec<Binding> {
    use iq_ui::help::pad_id;
    let b = iq_pad::buttons::DEFAULT;
    let mut v = Vec::new();
    let board = matches!(ctx, "play.ai" | "play.human" | "play.self" | "net" | "over" | "review");
    if board {
        let net = ctx == "net";
        v.extend(iq_ui::help::suite_keys(net));
        v.extend(table_bindings(&main_keys(net), G_BOARD, &["F1", "Esc", "Tab", "Ctrl+K", "Enter"]));
        let alts: Vec<String> = MENU_LETTERS.iter().map(|l| format!("Alt+{l}")).collect();
        let alts: Vec<&str> = alts.iter().map(String::as_str).collect();
        v.push(Binding::keys(&alts, "open a menu of the menu bar (its underlined letter)").shown("Alt+P R C T A V H").group(G_EVERY));
        let pieces = if ctx == "play.self" { "(watching: the computer moves both sides)" } else { "click a piece, then the square it goes to" };
        v.push(Binding::mouse("Left", &format!("{pieces}; the buttons, boxes and menus")));
        if ctx != "play.self" {
            v.push(Binding::mouse("Drag", "drag a piece to its square"));
        }
        v.push(Binding::mouse("Right", "3D board: drag to turn it; double-click: the front view again"));
        v.push(Binding::mouse("Wheel", "3D board: closer or further; the lists scroll"));
        v.push(Binding::pad("Dpad", "frame a square; on past the board's edge to the buttons"));
        v.push(Binding::pad(pad_id(b.use_), "pick up / put down a piece, or press the framed button"));
        v.push(Binding::pad(pad_id(b.back), "let go of the piece"));
        v.push(Binding::new(Device::Pad, &["LT", "RT"], "analysis column and move list: smaller / larger text"));
        v.extend(iq_ui::help::suite_pad(&b, false));
        return v;
    }
    match ctx {
        "promotion" => {
            v.push(Binding::key("F1", "help (this page)").group(G_BOX));
            v.push(Binding::mouse("Left", "choose the new piece"));
            v.push(Binding::pad(pad_id(b.use_), "a queen"));
            v.push(Binding::pad(pad_id(b.back), "cancel the move"));
            v.push(Binding::pad(pad_id(b.card), "help (this page)"));
        }
        "menu" | "menu.seat" => {
            v.extend(iq_ui::help::menu_bindings(&b));
            v.push(Binding::mouse("Wheel", "scroll the list"));
            v.push(Binding::new(Device::Pad, &[pad_id(b.prev), pad_id(b.next)], "previous / next entry"));
            v.push(Binding::new(Device::Pad, &["LT", "RT"], "eight entries up / down"));
            v.push(Binding::pad(pad_id(b.menu), "close the menu"));
        }
        "room" => {
            v.push(Binding::key("Enter", "Start (again: not ready)").group("Waiting room"));
            v.push(Binding::key("Esc", "leave the room").group("Waiting room"));
            v.push(Binding::key("F1", "help (this page)").group("Waiting room"));
            v.push(Binding::mouse("Left", "the room's buttons"));
            v.extend(iq_ui::help::dialog_bindings(&b).into_iter().filter(|x| x.device == Device::Pad));
        }
        "left" => {
            let g = "A player left";
            v.push(Binding::keys(&["Left", "Right", "Tab"], "choose: go on against the computer, or quit").group(g));
            v.push(Binding::keys(&["Enter", "Space"], "use the choice").group(g));
            v.push(Binding::key("C", "go on against the computer").group(g));
            v.push(Binding::key("Q", "quit to the menu").group(g));
            v.push(Binding::key("F1", "help (this page)").group(g));
            v.push(Binding::mouse("Left", "the buttons"));
            v.push(Binding::pad("Dpad", "choose"));
            v.push(Binding::pad(pad_id(b.use_), "use it"));
            v.push(Binding::pad(pad_id(b.card), "help (this page)"));
        }
        "about" => {
            v.push(Binding::keys(&["Enter", "Esc"], "close").group(G_BOX));
            v.push(Binding::key("F1", "help (this page)").group(G_BOX));
            v.push(Binding::mouse("Left", "Close"));
            v.push(Binding::new(Device::Pad, &[pad_id(b.use_), pad_id(b.back), pad_id(b.menu)], "close"));
            v.push(Binding::pad(pad_id(b.card), "help (this page)"));
        }
        "chooser" => {
            v.extend(box_keys());
            v.push(Binding::mouse("Left", "a row: that opponent; the filters and buttons"));
            v.push(Binding::mouse("DoubleClick", "a row: play that opponent (OK)"));
            v.push(Binding::mouse("Wheel", "scroll the list"));
            v.push(Binding::new(Device::Pad, &["DpadUp", "DpadDown"], "the previous / next opponent"));
            v.push(Binding::new(Device::Pad, &["LT", "RT"], "eight opponents up / down"));
            v.push(Binding::new(Device::Pad, &["DpadLeft", "DpadRight", "LB", "RB"], "the previous / next filter or button"));
            v.push(Binding::new(Device::Pad, &[pad_id(b.use_), pad_id(b.menu)], "OK: play this opponent"));
            v.push(Binding::pad(pad_id(b.back), "cancel"));
            v.push(Binding::pad(pad_id(b.card), "help (this page)"));
        }
        c if c.starts_with("question.") => {
            v.extend(box_keys());
            v.push(Binding::mouse("Left", "a button: your answer"));
            if c == "question.level" {
                v.push(Binding::new(Device::Pad, &["DpadUp", "DpadDown"], "how much chess you play: up / down the list"));
            }
            v.push(Binding::new(Device::Pad, &["DpadLeft", "DpadRight", "LB", "RB"], "the previous / next button"));
            v.push(Binding::new(Device::Pad, &[pad_id(b.use_), pad_id(b.menu)], "answer with that button"));
            v.push(Binding::pad(pad_id(b.back), "cancel"));
            v.push(Binding::pad(pad_id(b.card), "help (this page)"));
        }
        "threshold" => {
            v.extend(box_keys());
            v.push(Binding::mouse("Left", "the number box and the buttons"));
            v.push(Binding::new(Device::Pad, &[pad_id(b.use_), pad_id(b.menu)], "OK"));
            v.push(Binding::pad(pad_id(b.back), "cancel"));
            v.push(Binding::pad(pad_id(b.card), "help (this page)"));
        }
        "host" | "join" | "tournament.new" | "handicap" => {
            v.extend(box_keys());
            v.push(Binding::mouse("Left", "a field, a tick box or a button"));
            v.push(Binding::new(Device::Pad, &["DpadUp", "DpadDown", "LB", "RB"], "the previous / next field"));
            v.push(Binding::new(Device::Pad, &["DpadLeft", "DpadRight"], "change a choice"));
            v.push(Binding::pad(pad_id(b.use_), "press the field or button (Enter)"));
            v.push(Binding::pad(pad_id(b.menu), "OK"));
            v.push(Binding::pad(pad_id(b.back), "cancel"));
            v.push(Binding::pad(pad_id(b.card), "help (this page)"));
        }
        "viewer" | "viewer.own" => {
            let table = if ctx == "viewer" { VIEWER_KEYS } else { VIEWER_OWN_KEYS };
            v.extend(table_bindings(table, "In the viewer", &[]));
            v.extend(window_keys().into_iter().filter(|x| !x.keys.iter().any(|k| k == "Space" || k == "Tab")));
            v.push(Binding::mouse("Left", "a move, a comment's line or a point of the graph: go there; the buttons"));
            v.push(Binding::mouse("Drag", "on the board: play your own line"));
            v.push(Binding::mouse("Wheel", "step back / on"));
            v.extend(window_pad(&b));
        }
        "tourney" => {
            v.extend(window_keys());
            v.push(Binding::mouse("Left", "Play my game, Quick results, Next round"));
            v.push(Binding::mouse("Wheel", "scroll the games and the standings"));
        }
        "academy" | "puzzles" | "practice" | "tour" | "post" | "rating" => {
            v.extend(window_keys());
            let left = match ctx {
                "post" => "a moment: show it; the chart; the buttons",
                "rating" => "Close",
                "academy" => "a lesson in the list; on the board: a piece, then its square; the buttons",
                _ => "on the board: a piece, then its square; the buttons",
            };
            v.push(Binding::mouse("Left", left));
            if ctx != "rating" {
                v.push(Binding::mouse("Wheel", "scroll the text or the list"));
            }
            v.extend(window_pad(&b));
        }
        _ => {
            v.extend(iq_ui::help::dialog_bindings(&b));
        }
    }
    v
}

pub fn book(card: &str) -> Book {
    let mut b = Book::parse(BOOK).expect("help/kramnik.md");
    let ctx: Vec<(&str, Vec<Binding>)> = CONTEXTS.iter().map(|c| (*c, bindings(c))).collect();
    iq_help::add_command_topics(&mut b, &ctx);
    b.add(Some("commands"), "commands.card", "All keys in one list", card);
    b
}

pub fn new_help() -> iq_help::Help {
    iq_help::Help::new(book(&iq_ui::padnav::card_grid(&format!("{}\n\n{}", crate::padnav::CARD_KEYS, crate::padnav::CARD_PAD))))
}

impl App {
    pub fn main_context(&self, win: &MainWindow) -> String {
        use kramnik::Mode;
        if self.left_prompt_up() {
            return "left".into();
        }
        if self.palette.is_some() {
            return if self.seat_menu.is_some() { "menu.seat" } else { "menu" }.into();
        }
        if win.get_about_open() || self.about_open {
            return "about".into();
        }
        if self.lobby.is_some() {
            return "lobby".into();
        }
        if let Some(c) = dialog_context(self.dialog, self.confirm.as_ref()) {
            return c.into();
        }
        if self.in_room() {
            return "room".into();
        }
        if self.analog.as_ref().is_some_and(|t| !t.closed()) {
            return "analog".into();
        }
        if !self.pending.is_empty() {
            return "promotion".into();
        }
        if self.game.mode == Mode::Net && self.game.over.is_none() {
            return "net".into();
        }
        if self.game.over.is_some() {
            return "over".into();
        }
        if self.review.is_some() {
            return "review".into();
        }
        match self.game.mode {
            Mode::Human => "play.human",
            Mode::SelfPlay => "play.self",
            _ => "play.ai",
        }
        .into()
    }

    pub fn help_context(&self, win: &MainWindow) -> String {
        match self.help_win {
            HelpWin::Main => self.main_context(win),
            w => window_context(w, self.viewer_cursor_on()).into(),
        }
    }

    pub fn pad_help_at(&self) -> HelpWin {
        if self.palette.is_some() || self.dialog > 0 || self.about_open || self.left_prompt_up() || self.lobby.is_some() {
            return HelpWin::Main;
        }
        dialogs::top_window().map_or(HelpWin::Main, HelpWin::of_top)
    }

    pub fn toggle_help(&mut self, at: HelpWin) {
        if self.card_open {
            self.card_open = false;
        } else {
            self.help_win = at;
            self.card_open = true;
        }
    }

    fn context_extra(&self, ctx: &str) -> String {
        match ctx {
            "academy" => self.dlg.academy.as_ref().and_then(|a| {
                let i = a.lesson?;
                let all = a.lessons();
                let l = all.get(i)?;
                Some(format!("Open now: lesson {} of {}, \"{}\" ({}).", i + 1, all.len(), l.title, l.level.to_lowercase()))
            }),
            "play.ai" | "play.human" | "play.self" | "net" | "review" => {
                let n = self.game.history.len();
                Some(if n == 0 { "No move has been played yet.".to_string() } else { format!("{} moves played; {} to move.", n.div_ceil(2), if self.game.turn == kramnik::Color::W { "White" } else { "Black" }) })
            }
            _ => None,
        }
        .unwrap_or_default()
    }

    pub fn help_sync(&mut self, win: &MainWindow) {
        if self.card_open && !self.help_win.visible() {
            self.card_open = false;
        }
        if self.card_open && !self.help.open {
            let card = self.card_text();
            self.help.book.add(Some("commands"), "commands.card", "All keys in one list", &card);
            let ctx = self.help_context(win);
            let extra = self.context_extra(&ctx);
            if let Some(c) = Book::parse(BOOK).ok().and_then(|b| b.context(&ctx).cloned()) {
                let text = if extra.is_empty() { c.text.clone() } else { format!("{}\n\n{extra}", c.text) };
                self.help.book.add_context(&c.id, &c.title, &c.topic, &text);
            }
            let pad = self.pad_prompts();
            let mut devices = if pad { vec![Device::Pad, Device::Keyboard, Device::Mouse] } else { vec![Device::Keyboard, Device::Mouse, Device::Pad] };
            let binds = bindings(&ctx);
            devices.retain(|d| binds.iter().any(|x| x.device == *d));
            self.help.open_at(&ctx, binds, &devices, pad);
            if self.help_win == HelpWin::Main {
                win.invoke_focus_host();
            }
        } else if !self.card_open && self.help.open {
            self.help.close();
        }
    }

    fn help_closed(&mut self) {
        self.help.close();
        self.card_open = false;
    }

    pub fn help_key(&mut self, text: &str, ctrl: bool, shift: bool) -> bool {
        if !self.help.open || !iq_ui::help::help_takes(text, ctrl) {
            return false;
        }
        if let Some(k) = iq_ui::help::key_of(text, shift) {
            if self.help.key(k) == iq_help::Outcome::Close {
                self.help_closed();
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
                self.help_closed();
            }
        }
        true
    }

    pub fn help_click(&mut self, c: iq_help::Click) {
        if self.help.click(c) == iq_help::Outcome::Close {
            self.help_closed();
        }
    }
}

iq_ui::help_bridge!(MainWindow);

macro_rules! bridge {
    ($m:ident, $w:ident) => {
        pub mod $m {
            #[allow(unused_imports)]
            use crate::{$w, HelpCallout, HelpData, HelpLegendRow, HelpPart, HelpTreeRow};
            iq_ui::help_bridge!($w);
        }
    };
}
bridge!(academy_view, AcademyWindow);
bridge!(post_view, PostGameWindow);
bridge!(rating_view, RatingWindow);
bridge!(viewer_view, GameViewerWindow);
bridge!(tourney_view, TourneyWindow);

pub(crate) fn sync_help(win: &MainWindow, st: &Rc<RefCell<App>>) {
    st.borrow_mut().help_sync(win);
    let a = st.borrow();
    let (open, at) = (a.help.open, a.help_win);
    let view = open.then(|| a.help.view());
    drop(a);
    let on = |w: HelpWin| open && at == w;
    if let Some(v) = view.as_ref().filter(|_| on(HelpWin::Main)) {
        help_push(win, v);
    }
    for k in 0..4 {
        dialogs::with_academy_window(k, |w| {
            if w.get_help_open() != on(HelpWin::Academy(k)) {
                w.set_help_open(on(HelpWin::Academy(k)));
            }
            if let Some(v) = view.as_ref().filter(|_| on(HelpWin::Academy(k))) {
                academy_view::help_push(w, v);
            }
        });
    }
    dialogs::with_post_window(|w| {
        if w.get_help_open() != on(HelpWin::Post) {
            w.set_help_open(on(HelpWin::Post));
        }
        if let Some(v) = view.as_ref().filter(|_| on(HelpWin::Post)) {
            post_view::help_push(w, v);
        }
    });
    dialogs::with_rating_window(|w| {
        if w.get_help_open() != on(HelpWin::Rating) {
            w.set_help_open(on(HelpWin::Rating));
        }
        if let Some(v) = view.as_ref().filter(|_| on(HelpWin::Rating)) {
            rating_view::help_push(w, v);
        }
    });
    crate::viewer::with_viewer_window(|w| {
        if w.get_help_open() != on(HelpWin::Viewer) {
            w.set_help_open(on(HelpWin::Viewer));
        }
        if let Some(v) = view.as_ref().filter(|_| on(HelpWin::Viewer)) {
            viewer_view::help_push(w, v);
        }
    });
    crate::with_tourney_window(|w| {
        if w.get_help_open() != on(HelpWin::Tourney) {
            w.set_help_open(on(HelpWin::Tourney));
        }
        if let Some(v) = view.as_ref().filter(|_| on(HelpWin::Tourney)) {
            tourney_view::help_push(w, v);
        }
    });
}

pub(crate) fn key_cb(main: &MainWindow, st: &Rc<RefCell<App>>) -> impl FnMut(SharedString, bool, bool) -> bool + 'static {
    let (m, s) = (main.as_weak(), st.clone());
    move |t, ctrl, shift| {
        let used = s.borrow_mut().help_key(t.as_str(), ctrl, shift);
        if used {
            if let Some(m) = m.upgrade() {
                crate::post(&m, &s);
            }
        }
        used
    }
}

pub(crate) fn click_cb(main: &MainWindow, st: &Rc<RefCell<App>>) -> impl Fn(iq_help::Click) + 'static {
    let (m, s) = (main.as_weak(), st.clone());
    move |c| {
        s.borrow_mut().help_click(c);
        if let Some(m) = m.upgrade() {
            crate::post(&m, &s);
        }
    }
}

pub(crate) fn window_f1(st: &Rc<RefCell<App>>, at: HelpWin, text: &str) -> bool {
    if text != String::from(char::from(Key::F1)) {
        return false;
    }
    st.borrow_mut().toggle_help(at);
    true
}
