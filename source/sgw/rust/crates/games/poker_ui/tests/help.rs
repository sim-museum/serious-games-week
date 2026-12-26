// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use iq_help::Device;
use iq_sgwplay::pads::SharedPads;
use poker_ui::help::{self, CONTEXTS, TABLE_KEYS};
use poker_ui::keys::{self, RaiseKey};
use poker_ui::{App, HelpData, MainWindow, RaiseState};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, SharedString};

fn event_of(chord: &str) -> (String, bool, bool) {
    let mut rest = chord;
    let (mut ctrl, mut shift) = (false, false);
    loop {
        if let Some(k) = rest.strip_prefix("Ctrl+") {
            ctrl = true;
            rest = k;
        } else if let Some(k) = rest.strip_prefix("Shift+") {
            shift = true;
            rest = k;
        } else {
            break;
        }
    }
    let special = |k: Key| String::from(char::from(k));
    let text = match rest {
        "Left" => special(Key::LeftArrow),
        "Right" => special(Key::RightArrow),
        "Up" => special(Key::UpArrow),
        "Down" => special(Key::DownArrow),
        "Home" => special(Key::Home),
        "End" => special(Key::End),
        "PageUp" | "Page Up" => special(Key::PageUp),
        "PageDown" | "Page Down" => special(Key::PageDown),
        "Delete" => special(Key::Delete),
        "Insert" => special(Key::Insert),
        "Backspace" => special(Key::Backspace),
        "Esc" => special(Key::Escape),
        "Enter" => "\n".into(),
        "Space" => " ".into(),
        "/" if shift => "?".into(),
        f if f.starts_with('F') && f.len() > 1 => {
            let n: usize = f[1..].parse().unwrap();
            special([Key::F1, Key::F2, Key::F3, Key::F4, Key::F5, Key::F6, Key::F7, Key::F8, Key::F9, Key::F10, Key::F11, Key::F12][n - 1])
        }
        l if l.len() == 1 && shift => l.to_uppercase(),
        l => l.to_lowercase(),
    };
    (text, ctrl, shift)
}

fn universe() -> Vec<String> {
    let mut keys: Vec<String> = ('A'..='Z').map(|c| c.to_string()).collect();
    keys.extend(('0'..='9').map(|c| c.to_string()));
    keys.extend(["/", "`", "Left", "Right", "Up", "Down", "Home", "End", "PageUp", "PageDown", "Delete", "Insert", "Space", "Backspace"].map(String::from));
    keys.extend((2..=12).filter(|n| *n != 11).map(|n| format!("F{n}")));
    let mut out = Vec::new();
    for k in keys {
        for m in ["", "Shift+", "Ctrl+"] {
            if m == "Shift+" && k.len() == 1 && k.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            out.push(format!("{m}{k}"));
        }
    }
    out
}

#[test]
fn the_table_keys_are_what_the_key_handler_does() {
    let mut checked = 0;
    for chord in universe() {
        let (text, ctrl, shift) = event_of(&chord);
        let raw = help::table_key_raw(&text, ctrl, shift);
        assert_eq!(raw, help::lookup(TABLE_KEYS, &chord), "table key {chord}: the handler and the help's table differ");
        checked += 1;
    }
    assert!(checked > 150, "{checked}");
    for (ks, act, what) in TABLE_KEYS {
        for k in ks.iter() {
            let (t, c, s) = event_of(k);
            assert_eq!(help::table_key_raw(&t, c, s), Some(*act), "{k} ({what})");
        }
    }
}

fn boxed() -> RaiseState {
    RaiseState { to_call: 10, min: 20, max: 1000, pot: 200, bb: 20, prev: 0, value: 40, typed: "12".into() }
}

#[test]
fn the_raise_box_rows_of_the_key_table_are_what_raise_key_does() {
    let rows = keys::key_table(&[]);
    let raise: Vec<_> = rows.iter().filter(|r| r.place == "Raise box").collect();
    assert!(raise.len() > 10);
    let mut listed: Vec<String> = Vec::new();
    for r in &raise {
        for k in help::row_binding(r).keys {
            listed.push(iq_help::bind::canonical(Device::Keyboard, &k).unwrap_or(k));
        }
    }
    let mut uni = universe().into_iter().filter(|c| !c.starts_with("Ctrl+")).collect::<Vec<_>>();
    uni.extend(["Enter", "Esc"].map(String::from));
    for chord in uni {
        let (text, _, _) = event_of(&chord);
        let got = keys::raise_key(&mut boxed(), &text);
        let base = chord.strip_prefix("Shift+").unwrap_or(&chord);
        let id = iq_help::bind::canonical(Device::Keyboard, base).unwrap();
        let in_rows = listed.contains(&id);
        assert_eq!(got != RaiseKey::Ignored, in_rows, "raise box {chord}: the handler gives {got:?}, the key table {}", if in_rows { "lists it" } else { "does not" });
    }
    assert_eq!(keys::raise_key(&mut boxed(), "\n"), RaiseKey::Ok);
    assert_eq!(keys::raise_key(&mut boxed(), &String::from(char::from(Key::Escape))), RaiseKey::Cancel);
}

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
    pads: SharedPads,
}

fn scratch(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("poker_help_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

impl Rig {
    fn new(tag: &str) -> Rig {
        let home = scratch(tag);
        unsafe {
            iq_common::test_support::isolate_home(&home);
            std::env::set_var("XDG_CONFIG_HOME", &home);
            std::env::set_var("SGW_OFF", "1");
            std::env::set_var("SGW_SCREENS", "1");
            std::env::set_var("SGW_LLM", "none");
            std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        }
        i_slint_backend_testing::init_no_event_loop();
        let (win, st) = poker_ui::build_seeded(20261216);
        win.window().set_size(LogicalSize::new(1600.0, 960.0));
        win.show().unwrap();
        let pads = SharedPads::new();
        pads.plug("p1", "Pad one");
        {
            let mut a = st.borrow_mut();
            a.pad_source = Box::new(pads.clone());
            a.files_dir = Some(home);
        }
        st.borrow_mut().pump_pads(Instant::now());
        poker_ui::sync(&win, &st);
        Rig { win, st, pads }
    }
    fn pad(&self, name: &str) {
        self.pads.press("p1", name);
        self.st.borrow_mut().pump_pads(Instant::now());
        poker_ui::padnav::run(&self.win, &self.st);
    }
    fn text(&self, t: &str) {
        let t: SharedString = t.into();
        self.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        self.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    }
    fn key(&self, k: Key) {
        self.text(&String::from(char::from(k)));
    }
    fn tick(&self) {
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(100));
        slint::platform::update_timers_and_animations();
    }
    fn to_hero(&self) {
        self.text("n");
        for _ in 0..400 {
            if self.st.borrow().hero_turn() {
                return;
            }
            self.tick();
        }
        panic!("the hero never got a turn");
    }
    fn sync(&self) {
        poker_ui::sync(&self.win, &self.st);
    }
    fn help(&self) -> HelpData<'_> {
        self.win.global::<HelpData>()
    }
    fn ctx(&self) -> String {
        self.st.borrow().help_context(&self.win)
    }
    fn f1_ctx(&self) -> String {
        self.key(Key::F1);
        assert!(self.win.get_card_open(), "F1 opens the help over {}", self.ctx());
        let c = self.st.borrow().help.context_id().to_string();
        self.key(Key::Escape);
        assert!(!self.win.get_card_open() && !self.st.borrow().help.open, "Esc closes the help over {c}");
        c
    }
}

#[test]
fn every_context_has_a_topic_and_every_command_is_on_the_map() {
    let r = Rig::new("audit");
    let rows = r.st.borrow().key_table();
    let book = help::book("the card", &rows);
    let ctx: Vec<(&str, Vec<iq_help::Binding>)> = CONTEXTS.iter().map(|c| (*c, help::bindings(c, &rows))).collect();
    assert_eq!(iq_help::audit(&book, &ctx), Vec::<String>::new());
    assert_eq!(book.topics[book.find("commands.card").unwrap()].body, "the card");
    let guide = &book.topics[book.find("howto.guide").unwrap()].body;
    for line in poker::helptext::help_plain().lines().map(str::trim).filter(|l| l.len() > 3 && l.is_ascii()) {
        assert!(guide.contains(line), "the guide lost: {line}");
    }
    let table = &book.topics[book.find("commands.table").unwrap()].body;
    for row in &rows {
        assert!(table.contains(&format!("{}: {}", row.keys, row.command)), "the key table lost: {row:?}");
    }
    let akq = &book.topics[book.find("howto.train.akq").unwrap()].body;
    assert!(akq.contains(poker_ui::hub::AKQ_INTRO));
    for id in [101, 102, 103, 130, 131, 140, 141, 142, 143, 150, 151, 152, 153, 154, 155] {
        r.st.borrow_mut().fb = None;
        r.st.borrow_mut().open_hub(id);
        r.sync();
        let c = r.ctx();
        assert!(CONTEXTS.contains(&c.as_str()), "box {id}: {c}");
        let want = match id {
            101 | 102 => "files",
            103 => "buy",
            130 => "helpbox",
            131 => "about",
            140 => "train.akq",
            141 => "train.jam",
            142 => "train.indiff",
            143 => "train.mtt",
            150 => "review.variance",
            151 => "review.handclass",
            152 => "review.mindset",
            153 => "review.calibration",
            154 => "review.range",
            _ => "review.tilt",
        };
        assert_eq!(c, want, "box {id}");
        r.st.borrow_mut().hub = None;
        r.st.borrow_mut().fb = None;
    }
    r.st.borrow_mut().open_chat();
    r.sync();
    if r.st.borrow().hub.is_some() {
        assert_eq!(r.ctx(), "chat");
        r.st.borrow_mut().hub = None;
    }
}

#[test]
fn every_screen_opens_the_help_on_its_own_context() {
    let r = Rig::new("screens");
    let mut seen: Vec<String> = Vec::new();
    fn at_(seen: &mut Vec<String>, c: String, want: &str) {
        assert_eq!(c, want);
        seen.push(c);
    }
    macro_rules! at {
        ($c:expr, $w:expr) => {
            at_(&mut seen, $c, $w)
        };
    }
    at!(r.f1_ctx(), "start");
    r.to_hero();
    at!(r.f1_ctx(), "table.turn");
    r.text("r");
    assert!(r.win.get_raise_open());
    at!(r.f1_ctx(), "raise");
    assert!(r.win.get_raise_open(), "Esc closed the help, not the raise box");
    r.key(Key::Escape);
    r.key(Key::Escape);
    assert!(r.win.get_palette_open());
    at!(r.f1_ctx(), "menu");
    assert!(r.win.get_palette_open(), "Esc closed the help, not the game menu");
    r.win.invoke_palette_close();
    r.sync();
    r.st.borrow_mut().confirm = Some(('r', 100, "Sure?".into()));
    r.sync();
    at!(r.f1_ctx(), "confirm");
    r.st.borrow_mut().confirm = None;
    r.st.borrow_mut().game_over = Some("You are out of chips.".into());
    r.sync();
    at!(r.f1_ctx(), "over");
    r.st.borrow_mut().game_over = None;
    r.st.borrow_mut().open_prefs();
    r.sync();
    at!(r.f1_ctx(), "prefs");
    assert!(r.win.get_prefs_open(), "Esc closed the help, not Preferences");
    r.key(Key::Escape);
    r.st.borrow_mut().history_seat = Some(1);
    r.sync();
    at!(r.f1_ctx(), "history");
    r.st.borrow_mut().history_seat = None;
    r.st.borrow_mut().open_hub(102);
    r.sync();
    at!(r.f1_ctx(), "files");
    r.st.borrow_mut().fb_cancel();
    r.st.borrow_mut().open_hub(131);
    r.sync();
    at!(r.f1_ctx(), "about");
    r.win.invoke_hub_close();
    r.st.borrow_mut().open_hub(141);
    r.sync();
    at!(r.f1_ctx(), "train.jam");
    assert!(r.win.get_hub_open(), "Esc closed the help, not the trainer");
    r.key(Key::Escape);
    r.text("t");
    at!(r.f1_ctx(), "tom");
    r.text("t");
    r.st.borrow_mut().open_lobby(Some("host"));
    r.sync();
    at!(r.f1_ctx(), "lobby");
    r.st.borrow_mut().close_lobby();
    r.st.borrow_mut().message = "Seat 3 left the table. The computer plays Seat 3 again.".into();
    r.sync();
    if r.ctx() == "left" {
        at!(r.f1_ctx(), "left");
    }
    r.st.borrow_mut().message.clear();
    for _ in 0..2000 {
        if r.st.borrow().summary_available() && !r.st.borrow().in_hand {
            break;
        }
        if r.st.borrow().hero_turn() {
            r.text("f");
        }
        r.tick();
    }
    let c = r.ctx();
    assert!(c == "table.between" || c == "watch", "{c}");
    at!(r.f1_ctx(), &c);
    r.text("h");
    assert!(r.win.get_summary_open());
    at!(r.f1_ctx(), "summary");
    r.text("s");
    assert!(r.win.get_summary_stats());
    at!(r.f1_ctx(), "summary.stats");
    eprintln!("contexts reached on the window: {seen:?}");
    for c in &seen {
        assert!(CONTEXTS.contains(&c.as_str()), "{c}");
    }
}

#[test]
fn f1_opens_the_help_and_the_keyboard_alone_moves_through_it() {
    let r = Rig::new("keys");
    r.key(Key::F1);
    assert!(r.win.get_card_open(), "F1 opens the help");
    assert_eq!(r.help().get_page(), 0);
    assert_eq!(r.help().get_ctx_title(), "The table before the first hand");
    assert!(r.win.get_card_text().contains("F1"));
    r.text("\t");
    assert_eq!(r.help().get_page(), 1);
    let v = r.st.borrow().help.view();
    assert_eq!(v.map.device, Device::Keyboard);
    assert!(v.map.legend.iter().any(|l| l.keys == "N / Ctrl+N" && l.action == "new hand"), "{:?}", v.map.legend);
    assert!(v.map.legend.iter().any(|l| l.keys == "?" && l.action == "help (this page)"));
    r.key(Key::RightArrow);
    assert_eq!(r.st.borrow().help.view().map.device, Device::Mouse);
    r.text("3");
    assert_eq!(r.help().get_page(), 2);
    assert_eq!(r.help().get_topic_title(), "How to play");
    r.key(Key::RightArrow);
    r.key(Key::DownArrow);
    r.text("\n");
    assert!(r.help().get_reading());
    r.text("\u{8}");
    assert!(!r.help().get_reading());
    r.text("n");
    assert!(!r.st.borrow().in_hand, "N reached the table through the help");
    r.key(Key::Escape);
    assert!(!r.win.get_card_open() && !r.st.borrow().help.open);
    r.key(Key::Escape);
    assert!(r.win.get_palette_open());
    r.win.invoke_palette_close();
    r.sync();
    r.text("?");
    assert!(r.win.get_card_open(), "? opens the help");
    r.key(Key::F1);
    assert!(!r.win.get_card_open(), "F1 again closes it");
    r.win.invoke_menu_activated(130);
    assert!(r.win.get_card_open(), "Help in the menu opens the help");
    r.key(Key::Escape);
    assert!(!r.win.get_card_open());
}

#[test]
fn the_pad_and_the_mouse_move_through_the_help() {
    let r = Rig::new("pad");
    r.pad("back");
    std::thread::sleep(iq_pad::buttons::CHORD_WINDOW + std::time::Duration::from_millis(30));
    poker_ui::padnav::run(&r.win, &r.st);
    assert!(r.win.get_card_open(), "the pad's Back opens the help");
    let v = r.st.borrow().help.view();
    assert_eq!(v.devices[v.device], Device::Pad, "a pad player's map opens on the pad");
    r.pad("rb");
    assert_eq!(r.help().get_page(), 1);
    assert!(r.st.borrow().help.view().map.live().count() >= 6, "the pad's live buttons are lit");
    r.pad("rb");
    assert_eq!(r.help().get_page(), 2);
    r.pad("up");
    r.pad("a");
    r.pad("b");
    assert!(!r.st.borrow().in_hand);
    r.pad("back");
    assert!(!r.win.get_card_open(), "Back closes it");
    r.st.borrow_mut().open_lobby(Some("host"));
    r.sync();
    r.pad("back");
    assert!(r.win.get_card_open(), "Back in the lobby");
    assert_eq!(r.st.borrow().help.context_id(), "lobby");
    r.pad("rb");
    assert_eq!(r.help().get_page(), 1);
    r.pad("start");
    assert!(!r.win.get_card_open(), "Start closes it");
    assert!(r.st.borrow().lobby.is_some(), "the lobby is still open");
    r.st.borrow_mut().close_lobby();
    r.sync();
    r.key(Key::F1);
    assert!(r.win.get_card_open());
    r.help().invoke_clicked("page".into(), 2);
    assert_eq!(r.help().get_page(), 2);
    r.help().invoke_clicked("row".into(), 0);
    assert_eq!(r.help().get_cursor(), 0);
    r.help().invoke_clicked("page".into(), 1);
    assert_eq!(r.st.borrow().help.view().devices, vec![iq_help::Device::Keyboard, iq_help::Device::Mouse]);
    r.help().invoke_clicked("device".into(), 1);
    assert_eq!(r.st.borrow().help.view().device, 1);
    r.help().invoke_clicked("close".into(), 0);
    assert!(!r.win.get_card_open());
}
