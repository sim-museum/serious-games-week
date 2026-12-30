// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_help::{Binding, Book, Device};

#[allow(unused_imports)]
use crate::*;
use crate::keys::KeyRow;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableAct {
    Fold,
    Check,
    Call,
    Raise,
    Primary,
    NewHand,
    God,
    Tells,
    Tom,
    Summary,
    Help,
    History,
    Prev,
    Next,
    Palette,
    Save,
    Load,
    Screen(u8),
    Quit,
    MatchPdf,
    Log(LogKey),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogKey {
    PageUp,
    PageDown,
    Top,
    End,
}

impl LogKey {
    pub fn cmd(self) -> iq_ui::scroll::Cmd {
        use iq_ui::scroll::Cmd;
        match self {
            LogKey::PageUp => Cmd::Page(-1.0),
            LogKey::PageDown => Cmd::Page(1.0),
            LogKey::Top => Cmd::Top,
            LogKey::End => Cmd::Bottom,
        }
    }
}

pub fn table_key_raw(text: &str, ctrl: bool, shift: bool) -> Option<TableAct> {
    use TableAct::*;
    let t = text.to_lowercase();
    if ctrl {
        return match t.as_str() {
            "k" | "\u{b}" => Some(Palette),
            "p" | "\u{10}" if shift => Some(Palette),
            "n" | "\u{e}" => Some(NewHand),
            "s" | "\u{13}" => Some(Save),
            "o" | "\u{f}" => Some(Load),
            "1" => Some(Screen(0)),
            "2" => Some(Screen(1)),
            "3" => Some(Screen(2)),
            "q" | "\u{11}" => Some(Quit),
            "e" | "\u{5}" => Some(MatchPdf),
            _ => None,
        };
    }
    match t.as_str() {
        "t" => Some(Tom),
        "f" => Some(Fold),
        "c" => Some(Call),
        "k" => Some(Check),
        "r" | "b" => Some(Raise),
        " " => Some(Primary),
        "n" => Some(NewHand),
        "g" => Some(God),
        "s" => Some(Tells),
        "h" => Some(Summary),
        "?" => Some(Help),
        "y" => Some(History),
        "\u{f702}" => Some(Prev),
        "\u{f703}" => Some(Next),
        "\u{f72c}" => Some(Log(LogKey::PageUp)),
        "\u{f72d}" => Some(Log(LogKey::PageDown)),
        "\u{f729}" => Some(Log(LogKey::Top)),
        "\u{f72b}" => Some(Log(LogKey::End)),
        _ => None,
    }
}

pub type KeyTable = &'static [(&'static [&'static str], TableAct, &'static str)];

pub const TABLE_KEYS: KeyTable = &[
    (&["F"], TableAct::Fold, "fold"),
    (&["K"], TableAct::Check, "check"),
    (&["C"], TableAct::Call, "call"),
    (&["R", "B"], TableAct::Raise, "raise or bet (the raise box)"),
    (&["Space"], TableAct::Primary, "check when free, else call"),
    (&["N", "Ctrl+N"], TableAct::NewHand, "new hand"),
    (&["G"], TableAct::God, "God Mode on / off"),
    (&["S"], TableAct::Tells, "Show Tells on / off"),
    (&["T"], TableAct::Tom, "Theory of Mind view and back"),
    (&["H"], TableAct::Summary, "Hand Summary"),
    (&["Shift+/"], TableAct::Help, "help (this page)"),
    (&["Y"], TableAct::History, "betting history of the magnified opponent"),
    (&["Left"], TableAct::Prev, "watching: the previous street"),
    (&["Right"], TableAct::Next, "watching: the next street"),
    (&["PageUp"], TableAct::Log(LogKey::PageUp), "the hand's log: a page back"),
    (&["PageDown"], TableAct::Log(LogKey::PageDown), "the hand's log: a page on"),
    (&["Home"], TableAct::Log(LogKey::Top), "the hand's log: its first entry"),
    (&["End"], TableAct::Log(LogKey::End), "the hand's log: the newest entry (it follows again)"),
    (&["Ctrl+K", "Ctrl+Shift+P"], TableAct::Palette, "the game menu: search every command"),
    (&["Ctrl+S"], TableAct::Save, "save the game"),
    (&["Ctrl+O"], TableAct::Load, "load a game"),
    (&["Ctrl+1"], TableAct::Screen(0), "the table"),
    (&["Ctrl+2"], TableAct::Screen(1), "Theory of Mind: pickboard 1"),
    (&["Ctrl+3"], TableAct::Screen(2), "Theory of Mind: pickboard 2"),
    (&["Ctrl+Q"], TableAct::Quit, "quit"),
    (&["Ctrl+E"], TableAct::MatchPdf, "save the match PDF"),
];

fn norm(c: &str) -> Vec<String> {
    iq_help::bind::split_chord(c).iter().map(|p| iq_help::bind::canonical(Device::Keyboard, p).unwrap_or_default()).collect()
}

pub fn lookup(table: KeyTable, chord: &str) -> Option<TableAct> {
    let want = norm(chord);
    if let Some(e) = table.iter().find(|(ks, _, _)| ks.iter().any(|k| norm(k) == want)) {
        return Some(e.1);
    }
    if want.len() == 2 && want[0] == "Shift" {
        let base = vec![want[1].clone()];
        return table.iter().find(|(ks, _, _)| ks.iter().any(|k| norm(k) == base)).map(|e| e.1);
    }
    None
}

fn table_bindings(acts: &[TableAct], group: &str) -> Vec<Binding> {
    TABLE_KEYS
        .iter()
        .filter(|(_, a, _)| acts.contains(a))
        .filter_map(|(ks, a, what)| {
            let keys: Vec<&str> = ks.iter().copied().filter(|k| !(*a == TableAct::Palette && *k == "Ctrl+K")).collect();
            if keys.is_empty() {
                return None;
            }
            let b = Binding::keys(&keys, what).group(group);
            Some(if keys == ["Shift+/"] { b.shown("?") } else { b })
        })
        .collect()
}

pub fn row_binding(r: &KeyRow) -> Binding {
    let mut keys: Vec<String> = Vec::new();
    for k in crate::keys::split_keys(r) {
        let k = k.trim_end_matches(" in the box").to_string();
        match k.as_str() {
            "0-9" => keys.extend((0..=9).map(|d| d.to_string())),
            "1-9" => keys.extend((1..=9).map(|d| d.to_string())),
            _ => {
                for p in k.split(", ") {
                    keys.push(p.trim().to_string());
                }
            }
        }
    }
    let refs: Vec<&str> = keys.iter().map(|s| s.as_str()).collect();
    Binding::keys(&refs, &r.command).shown(&r.keys).group(r.place)
}

fn rows_of<'a>(rows: &'a [KeyRow], place: &str) -> impl Iterator<Item = &'a KeyRow> + 'a {
    let place = place.to_string();
    rows.iter().filter(move |r| r.place == place)
}

fn place_bindings(rows: &[KeyRow], place: &str, skip: &[&str]) -> Vec<Binding> {
    rows_of(rows, place).filter(|r| !skip.contains(&r.command.as_str())).map(row_binding).collect()
}

pub const CONTEXTS: &[&str] = &[
    "start", "table.turn", "table.wait", "table.between", "watch", "tom", "zoom", "raise", "confirm", "over", "summary",
    "summary.stats", "history", "prefs", "menu", "files", "file", "buy", "chat", "about", "helpbox", "train.akq",
    "train.jam", "train.indiff", "train.mtt", "review.variance", "review.handclass", "review.mindset", "review.calibration",
    "review.range", "review.tilt", "lobby", "room", "net", "left", "pass", "analog",
];

fn f1() -> Binding {
    Binding::key("F1", "help (this page)")
}

fn pad_help(v: &mut Vec<Binding>) {
    v.push(Binding::pad(iq_ui::help::pad_id(iq_pad::buttons::DEFAULT.card), "help (this page)"));
}

fn box_bindings(rows: &[KeyRow], v: &mut Vec<Binding>) {
    v.push(f1().group("Boxes"));
    v.extend(place_bindings(rows, "Boxes", &[]));
    v.push(Binding::mouse("Left", "the box's buttons, sliders and fields"));
    v.push(Binding::mouse("Wheel", "scroll the text"));
    v.push(Binding::new(Device::Pad, &["DpadLeft", "DpadRight", "LB", "RB"], "the previous / next button").shown("D-pad left / right, LB / RB"));
    v.push(Binding::new(Device::Pad, &["DpadUp", "DpadDown"], "change the slider or the number").shown("D-pad up / down"));
    v.push(Binding::pad("A", "use the button"));
    v.push(Binding::pad("Start", "the box's main button"));
    v.push(Binding::pad("B", "close"));
    pad_help(v);
}

pub fn bindings(ctx: &str, rows: &[KeyRow]) -> Vec<Binding> {
    use TableAct::*;
    let b = iq_pad::buttons::DEFAULT;
    let mut v = Vec::new();
    let table_ctx = matches!(ctx, "start" | "table.turn" | "table.wait" | "table.between" | "watch" | "net" | "left" | "tom");
    if table_ctx {
        let own_esc = matches!(ctx, "tom" | "watch");
        v.extend(iq_ui::help::suite_keys(ctx == "net").into_iter().filter(|x| !(own_esc && x.keys[0] == "Esc")));
        let acts = matches!(ctx, "table.turn" | "net" | "tom");
        let between = matches!(ctx, "start" | "table.between" | "left" | "net" | "watch");
        let mut list: Vec<TableAct> = vec![God, Tells, Tom, Summary, Help, History, Palette, Save, Load, Screen(0), Screen(1), Screen(2), Quit, MatchPdf];
        if acts {
            list.extend([Fold, Check, Call, Raise, Primary]);
        }
        if between {
            list.push(NewHand);
        }
        if ctx == "watch" {
            list.extend([Prev, Next]);
        }
        if ctx == "tom" {
            list.retain(|a| *a != Tom);
        }
        v.extend(table_bindings(&list, "At the table"));
        if ctx == "watch" {
            v.extend(place_bindings(rows, "Watching", &["Previous street", "Next street"]));
        }
        if ctx == "tom" {
            v.extend(place_bindings(rows, "Theory of Mind view", &[]));
        }
        let g = "With Alt";
        if acts {
            let names = ["fold", "check", "call", "raise or bet"];
            for (k, (_, chord)) in crate::ACT_ALT.iter().enumerate() {
                v.push(Binding::key(chord, names[k]).group(g));
            }
        }
        let top = ["God Mode", "Show Tells", "Theory of Mind", "help (this page)", "About", "Preferences", "Hand Summary", "New Hand"];
        for (k, t) in crate::TOP_ALT.iter().enumerate() {
            if k == 7 && !between {
                continue;
            }
            let l = crate::mnemonic_parts(t).1.to_uppercase();
            v.push(Binding::key(&format!("Alt+{l}"), top[k]).group(g));
        }
        let heads: Vec<&KeyRow> = rows_of(rows, "Menus").filter(|r| r.command.ends_with(" menu")).collect();
        if !heads.is_empty() {
            let keys: Vec<&str> = heads.iter().map(|r| r.keys.as_str()).collect();
            let names: Vec<String> = heads.iter().map(|r| r.command.trim_end_matches(" menu").to_string()).collect();
            v.push(Binding::keys(&keys, &format!("open a menu: {}", names.join(", "))).shown("Alt + the menu's letter").group(g));
        }
        v.push(Binding::mouse("Left", "the action buttons, the tick boxes, the top bar and the menus"));
        v.push(Binding::mouse("Wheel", "scroll a magnified pane or a long text"));
        if ctx == "tom" {
            v.push(Binding::pad("Dpad", "frame a pane"));
            v.push(Binding::pad("A", "magnify the framed pane"));
            v.push(Binding::pad("B", "back to the table"));
        } else if ctx == "watch" {
            v.push(Binding::new(Device::Pad, &["DpadLeft", "DpadRight"], "the previous / next street").shown("D-pad left / right"));
            v.push(Binding::pad("B", "close the view"));
            v.push(Binding::pad("RB", "new hand"));
        } else {
            v.push(Binding::pad("Dpad", "frame Fold, Check, Call, Raise or a top-bar button"));
            v.push(Binding::pad("A", if acts { "press the framed button (nothing framed: check or call)" } else { "press the framed button" }));
            if acts {
                v.push(Binding::pad("X", "raise (the raise box)"));
                v.push(Binding::pad("LT", "fold"));
                v.push(Binding::pad("RT", "check or call"));
            }
            if between {
                v.push(Binding::pad("RB", "new hand"));
            }
        }
        v.extend(iq_ui::help::suite_pad(&b, true).into_iter().map(|x| if x.keys[0] == "Y" { Binding::pad("Y", "the Theory of Mind board and back") } else { x }));
        return v;
    }
    match ctx {
        "zoom" => {
            let g = "Magnified";
            v.push(f1().group(g));
            v.push(Binding::keys(&["Num1", "Num2", "Num3", "Num4", "Num5", "Num6", "Num7", "Num8", "Num9"], "the same key: back; another: that part").shown("Numpad 1-9").group(g));
            v.push(Binding::keys(&["Esc", "NumEnter"], "back to the whole window").group(g));
            v.push(Binding::keys(&["Up", "Down", "Left", "Right"], "scroll").group(g));
            v.push(Binding::keys(&["PageUp", "PageDown"], "scroll a page").group(g));
            v.push(Binding::mouse("Wheel", "scroll"));
            v.push(Binding::mouse("Drag", "move the picture"));
            v.push(Binding::pad("Dpad", "scroll"));
            v.push(Binding::new(Device::Pad, &["LT", "RT"], "text smaller / larger"));
            v.push(Binding::new(Device::Pad, &["A", "B"], "back to the whole window"));
            pad_help(&mut v);
        }
        "raise" => {
            v.push(f1().group("Raise box"));
            v.extend(place_bindings(rows, "Raise box", &[]));
            v.push(Binding::mouse("Left", "a preset, the slider, OK or Cancel"));
            v.push(Binding::mouse("Drag", "the slider: the amount"));
            v.push(Binding::new(Device::Pad, &["DpadLeft", "DpadRight", "LB", "RB"], "one big blind less / more").shown("D-pad left / right, LB / RB"));
            v.push(Binding::new(Device::Pad, &["LT", "RT"], "five big blinds less / more"));
            v.push(Binding::new(Device::Pad, &["DpadUp", "DpadDown"], "frame a preset, OK or Cancel").shown("D-pad up / down"));
            v.push(Binding::pad("X", "the least raise"));
            v.push(Binding::pad("Y", "all in"));
            v.push(Binding::new(Device::Pad, &["A", "Start"], "OK"));
            v.push(Binding::pad("B", "cancel"));
            pad_help(&mut v);
        }
        "confirm" | "over" => {
            let g = if ctx == "confirm" { "Confirm" } else { "Game over" };
            let (ok, no) = if ctx == "confirm" { ("yes, go ahead", "no, choose again") } else { ("a new game", "close the box") };
            v.push(f1().group(g));
            v.push(Binding::key("Enter", ok).group(g));
            v.push(Binding::key("Esc", no).group(g));
            v.push(Binding::mouse("Left", "the box's buttons"));
            v.push(Binding::new(Device::Pad, &["A", "Start"], ok));
            v.push(Binding::pad("B", no));
            pad_help(&mut v);
        }
        "summary" | "summary.stats" => {
            v.push(f1().group("Hand Summary"));
            let skip: &[&str] = if ctx == "summary" { &["Analyse hand (Stats view)"] } else { &["Stats view", "Save match PDF", "Open the folder of the saved match PDF", "Close"] };
            v.extend(place_bindings(rows, "Hand Summary", skip));
            v.push(Binding::key("N", "new hand").group("Hand Summary"));
            v.push(Binding::mouse("Left", "the summary's buttons"));
            v.push(Binding::mouse("Wheel", "scroll"));
            if ctx == "summary" {
                v.push(Binding::new(Device::Pad, &["A", "B", "Start"], "close"));
            } else {
                v.push(Binding::pad("B", "back to the Hand Summary"));
                v.push(Binding::new(Device::Pad, &["A", "Start"], "close"));
                v.push(Binding::pad("X", "analyse the hand"));
            }
            pad_help(&mut v);
        }
        "history" => {
            v.push(f1().group("Betting history"));
            v.extend(place_bindings(rows, "Betting history", &[]));
            v.push(Binding::mouse("Left", "Close"));
            v.push(Binding::new(Device::Pad, &["A", "B", "Start"], "close"));
            pad_help(&mut v);
        }
        "prefs" => {
            v.push(f1().group("Preferences"));
            v.extend(place_bindings(rows, "Preferences", &[]));
            v.push(Binding::mouse("Left", "a tick box, a seat's player, Save or Cancel"));
            v.push(Binding::new(Device::Pad, &["DpadUp", "DpadDown", "LB", "RB"], "choose a row").shown("D-pad up / down, LB / RB"));
            v.push(Binding::new(Device::Pad, &["DpadLeft", "DpadRight"], "change it").shown("D-pad left / right"));
            v.push(Binding::pad("A", "tick the row or change it"));
            v.push(Binding::pad("Start", "save"));
            v.push(Binding::pad("B", "cancel"));
            pad_help(&mut v);
        }
        "menu" => {
            let g = "Game menu";
            v.push(f1().group(g));
            v.push(Binding::keys(&["Up", "Down"], "choose a command").group(g));
            v.push(Binding::keys(&["PageUp", "PageDown"], "eight up / down").group(g));
            v.push(Binding::key("Enter", "run it").group(g));
            v.push(Binding::key("Esc", "close the menu").group(g));
            v.push(Binding::mouse("Left", "run a command; outside the list: close"));
            v.push(Binding::mouse("Wheel", "scroll the list"));
            v.push(Binding::new(Device::Pad, &["DpadUp", "DpadDown", "LB", "RB"], "choose a command").shown("D-pad, LB / RB"));
            v.push(Binding::new(Device::Pad, &["LT", "RT"], "eight up / down"));
            v.push(Binding::pad("A", "run it"));
            v.push(Binding::new(Device::Pad, &["B", "Start"], "close the menu"));
            pad_help(&mut v);
        }
        "files" => {
            let g = "File box";
            v.push(f1().group(g));
            v.extend(place_bindings(rows, "File box", &[]));
            v.extend(place_bindings(rows, "File box: the question whether to replace a file", &[]));
            v.push(Binding::keys(&["Up", "Down"], "choose a file or folder").group(g));
            v.push(Binding::key("Backspace", "up a folder").group(g));
            v.push(Binding::mouse("Left", "a file, a folder, a place, Open / Save or Cancel"));
            v.push(Binding::mouse("Wheel", "scroll the list"));
            v.push(Binding::new(Device::Pad, &["DpadUp", "DpadDown"], "choose a file or folder").shown("D-pad up / down"));
            v.push(Binding::new(Device::Pad, &["LT", "RT"], "eight up / down"));
            v.push(Binding::new(Device::Pad, &["DpadLeft", "LB"], "up a folder").shown("D-pad left, LB"));
            v.push(Binding::pad("A", "open the folder or take the file (the question: yes)"));
            v.push(Binding::pad("Start", "Open / Save"));
            v.push(Binding::pad("B", "cancel (the question: no)"));
            pad_help(&mut v);
        }
        "lobby" => {
            v.push(f1().group("Lobby"));
            v.extend(place_bindings(rows, "Lobby", &[]));
            v.push(Binding::mouse("Left", "a mode, a field, a colour, Start or Cancel"));
            v.push(Binding::pad("Dpad", "choose a row and change it"));
            v.push(Binding::pad("A", "use it (a pad with no seat: take one)"));
            v.push(Binding::pad("X", "your player's next free colour"));
            v.push(Binding::pad("Y", "type your player's name on the letter board"));
            v.push(Binding::pad("B", "cancel"));
            pad_help(&mut v);
        }
        "room" => {
            v.push(f1().group("Waiting room"));
            v.extend(place_bindings(rows, "Waiting room", &[]));
            v.push(Binding::mouse("Left", "the room's buttons"));
            v.push(Binding::pad("A", "Start Game (the host)"));
            v.push(Binding::pad("B", "cancel the table (the host) / leave it"));
            v.push(Binding::pad("Start", "game menu"));
            pad_help(&mut v);
        }
        "pass" => {
            v.push(f1().group("Pass the screen"));
            v.push(Binding::key("Enter", "show your cards").group("Pass the screen"));
            v.push(Binding::mouse("Left", "show your cards"));
            v.push(Binding::pad("A", "show your cards"));
            pad_help(&mut v);
        }
        "analog" => {
            v.push(f1());
            v.push(Binding::key("Esc", "game menu"));
            v.push(Binding::mouse("Left", "the table camera's window: its buttons"));
            v.push(Binding::pad("Dpad", "the table camera's window: choose"));
            v.push(Binding::pad("A", "the table camera's window: press"));
        }
        _ => {
            box_bindings(rows, &mut v);
        }
    }
    v
}

pub fn hub_context(h: &crate::hub::Hub) -> &'static str {
    use crate::hub::Kind;
    match &h.kind {
        Kind::Akq(_) => "train.akq",
        Kind::Jam(_) => "train.jam",
        Kind::Indiff { .. } => "train.indiff",
        Kind::Mtt(_) => "train.mtt",
        Kind::Variance { .. } => "review.variance",
        Kind::Mindset { .. } => "review.mindset",
        Kind::Buy { .. } => "buy",
        Kind::File { .. } => "file",
        Kind::Chat { .. } => "chat",
        Kind::Plain => "about",
        Kind::Doc { .. } => match h.title.as_str() {
            "bb/100 by starting hand" => "review.handclass",
            "Calibration score" => "review.calibration",
            "Range Narrowing" => "review.range",
            "Tilt Anatomy" => "review.tilt",
            _ => "helpbox",
        },
    }
}

fn guide_text() -> String {
    poker::helptext::help_plain()
        .lines()
        .map(|l| l.chars().filter(|c| (*c as u32) < 0x2300 || (*c as u32) > 0x2bff && (*c as u32) < 0x1f000).collect::<String>().trim().to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn book(card: &str, rows: &[KeyRow]) -> Book {
    let mut b = Book::parse(include_str!("../help/poker.md")).expect("help/poker.md");
    let intros = [
        ("howto.train.akq", crate::hub::AKQ_INTRO),
        ("howto.train.jam", crate::hub::JAM_INTRO),
        ("howto.train.indiff", crate::hub::INDIFF_INTRO),
        ("howto.train.mtt", crate::hub::MTT_INTRO),
        ("howto.review", crate::hub::RANGE_INTRO),
    ];
    for (id, intro) in intros {
        if let Some(k) = b.find(id) {
            b.topics[k].body.push_str(&format!("\n\nThe window says: {intro}"));
        }
    }
    b.add(Some("howto"), "howto.guide", "The game's guide (the old Help window)", &guide_text());
    let ctx: Vec<(&str, Vec<Binding>)> = CONTEXTS.iter().map(|c| (*c, bindings(c, rows))).collect();
    iq_help::add_command_topics(&mut b, &ctx);
    b.add(Some("commands"), "commands.card", "All keys in one list", card);
    let mut all = String::new();
    let mut place = "";
    for r in rows {
        if r.place != place {
            place = r.place;
            if !all.is_empty() {
                all.push('\n');
            }
            all.push_str(&format!("{place}:\n"));
        }
        all.push_str(&format!("\u{2022} {}: {}\n", r.keys, r.command));
    }
    b.add(Some("commands"), "commands.table", "Every command and its keys, by place", all.trim_end());
    b
}

pub fn new_help() -> iq_help::Help {
    iq_help::Help::new(book("", &crate::keys::key_table(&[])))
}

impl App {
    pub fn help_context(&self, win: &MainWindow) -> String {
        let left = self.message.contains(" left the table") || self.message.contains("The host left the game");
        let s = if self.palette.is_some() {
            "menu"
        } else if self.raise.is_some() {
            "raise"
        } else if self.confirm.is_some() {
            "confirm"
        } else if self.game_over.is_some() {
            "over"
        } else if self.lobby.is_some() {
            "lobby"
        } else if self.fb.is_some() {
            "files"
        } else if let Some(h) = &self.hub {
            hub_context(h)
        } else if self.prefs_open {
            "prefs"
        } else if self.summary_open {
            if win.get_summary_stats() { "summary.stats" } else { "summary" }
        } else if self.history_seat.is_some() {
            "history"
        } else if self.in_room() {
            "room"
        } else if self.analog.as_ref().is_some_and(|t| !t.closed()) {
            "analog"
        } else if self.pass_name().is_some() {
            "pass"
        } else if win.get_zoomed() {
            "zoom"
        } else if self.tom_on() {
            "tom"
        } else if self.spectating() {
            "watch"
        } else if left {
            "left"
        } else if self.net_note_active() {
            "net"
        } else if !self.in_hand && !self.dealt_any {
            "start"
        } else if !self.in_hand {
            "table.between"
        } else if self.hero_turn() {
            "table.turn"
        } else {
            "table.wait"
        };
        s.into()
    }

    pub fn help_sync(&mut self, win: &MainWindow) {
        if self.card_open && !self.help.open {
            let rows = self.key_table();
            self.help.book = book(&self.controls_text(), &rows);
            let ctx = self.help_context(win);
            let pad = self.pad_last;
            let devices = if pad { vec![Device::Pad, Device::Keyboard, Device::Mouse] } else { vec![Device::Keyboard, Device::Mouse, Device::Pad] };
            self.help.open_at(&ctx, bindings(&ctx, &rows), &devices, pad);
        } else if !self.card_open && self.help.open {
            self.help.close();
        }
    }

    fn help_outcome(&mut self, o: iq_help::Outcome) {
        if o == iq_help::Outcome::Close {
            self.help.close();
            self.card_open = false;
        }
    }

    pub fn help_key(&mut self, text: &str, ctrl: bool, shift: bool) -> bool {
        if !self.help.open || !iq_ui::help::help_takes(text, ctrl) {
            return false;
        }
        if let Some(k) = iq_ui::help::key_of(text, shift) {
            let o = self.help.key(k);
            self.help_outcome(o);
        }
        true
    }

    pub fn help_pad(&mut self, name: &str) -> bool {
        if !self.help.open {
            return false;
        }
        if let Some(k) = iq_help::pad_key(name) {
            let o = self.help.key(k);
            self.help_outcome(o);
        }
        true
    }

    pub fn help_click(&mut self, c: iq_help::Click) {
        let o = self.help.click(c);
        self.help_outcome(o);
    }
}

iq_ui::help_bridge!(MainWindow);
