// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use poker_ui::keys::{self, KeyRow, RaiseKey};
use poker_ui::{App, MainWindow, RaiseState};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model, SharedString};

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
}

impl Rig {
    fn new() -> Rig {
        static HOME: std::sync::Once = std::sync::Once::new();
        HOME.call_once(|| unsafe {
            iq_common::test_support::scratch_home("poker_ui_keys_all");
        });
        i_slint_backend_testing::init_no_event_loop();
        let (win, st) = poker_ui::build_seeded(20260130);
        win.window().set_size(LogicalSize::new(1800.0, 1000.0));
        win.show().unwrap();
        Rig { win, st }
    }
    fn key(&self, text: &str) {
        let t: SharedString = text.into();
        self.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        self.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    }
    fn named(&self, k: Key) {
        self.key(&String::from(char::from(k)));
    }
    fn tick(&self) {
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(100));
        slint::platform::update_timers_and_animations();
    }
    fn to_hero(&self) {
        self.key("n");
        for _ in 0..400 {
            if self.st.borrow().hero_turn() {
                return;
            }
            self.tick();
        }
        panic!("the hero never got a turn");
    }
    fn raise(&self) -> Option<(i64, i64, i64, i64, String)> {
        self.st.borrow().raise.as_ref().map(|r| (r.value, r.min, r.max, r.bb, r.typed.clone()))
    }
}

fn boxed(min: i64, max: i64, pot: i64, bb: i64) -> RaiseState {
    RaiseState { to_call: 10, min, max, pot, bb, prev: 0, value: min, typed: String::new() }
}

#[test]
fn the_raise_box_keys_step_preset_and_type_the_amount() {
    let k = |key: Key| String::from(char::from(key));
    let mut r = boxed(20, 1000, 200, 20);
    assert_eq!(keys::raise_key(&mut r, &k(Key::UpArrow)), RaiseKey::Changed);
    assert_eq!(r.value, 40);
    keys::raise_key(&mut r, &k(Key::RightArrow));
    assert_eq!(r.value, 60);
    keys::raise_key(&mut r, &k(Key::DownArrow));
    keys::raise_key(&mut r, &k(Key::LeftArrow));
    assert_eq!(r.value, 20);
    keys::raise_key(&mut r, &k(Key::PageUp));
    assert_eq!(r.value, 120, "five big blinds");
    keys::raise_key(&mut r, &k(Key::PageDown));
    assert_eq!(r.value, 20);
    keys::raise_key(&mut r, &k(Key::End));
    assert_eq!(r.value, 1000);
    keys::raise_key(&mut r, &k(Key::Home));
    assert_eq!(r.value, 20);
    for (key, want) in [("h", 100), ("P", 200), ("q", 50), ("t", 66), ("w", 134), ("e", 150), ("a", 1000), ("m", 20)] {
        assert_eq!(keys::raise_key(&mut r, key), RaiseKey::Changed, "{key}");
        assert_eq!(r.value, want, "{key}");
    }
    for (key, want) in [(Key::F2, 40), (Key::F3, 60), (Key::F4, 80), (Key::F5, 100), (Key::F10, 200)] {
        keys::raise_key(&mut r, &k(key));
        assert_eq!(r.value, want, "{key:?}");
    }
    for d in ["3", "5", "0"] {
        keys::raise_key(&mut r, d);
    }
    assert_eq!((r.typed.as_str(), r.value), ("350", 350));
    keys::raise_key(&mut r, &k(Key::Backspace));
    assert_eq!((r.typed.as_str(), r.value), ("35", 35));
    assert_eq!(keys::typed_line(&r), "Typed $35");
    keys::raise_key(&mut r, &k(Key::UpArrow));
    assert_eq!((r.typed.as_str(), r.value), ("", 55));
    keys::raise_key(&mut r, "5");
    assert_eq!(r.value, 20, "below the least raise the box shows the least");
    assert!(keys::typed_line(&r).contains("less than the least raise"), "{}", keys::typed_line(&r));
    assert_eq!(keys::raise_key(&mut r, "\n"), RaiseKey::Ok);
    assert_eq!(keys::raise_key(&mut r, "\u{1b}"), RaiseKey::Cancel);
    assert_eq!(keys::raise_key(&mut r, "z"), RaiseKey::Ignored);
}

#[test]
fn the_raise_box_on_the_window_by_keyboard_alone() {
    let r = Rig::new();
    r.to_hero();
    assert!(r.st.borrow().can_raise());
    r.key("r");
    assert!(r.win.get_raise_open(), "R opens the raise box");
    let keys_shown: Vec<String> = r.win.get_bb_presets().iter().chain(r.win.get_pot_presets().iter()).map(|p| p.key.to_string()).collect();
    assert_eq!(keys_shown, ["F2", "F3", "F4", "F5", "F10", "Q", "T", "H", "W", "E", "P", "A"]);
    let (v0, min, max, bb, _) = r.raise().unwrap();
    assert_eq!(v0, min);
    r.named(Key::UpArrow);
    assert_eq!(r.raise().unwrap().0, (min + bb).min(max));
    assert_eq!(r.win.get_raise_value() as i64, (min + bb).min(max), "the slider and the spin box follow");
    r.named(Key::End);
    assert_eq!(r.raise().unwrap().0, max);
    r.named(Key::Escape);
    assert!(!r.win.get_raise_open() && r.st.borrow().raise.is_none(), "Esc cancels");
    r.key("r");
    let want = (min + 3 * bb).min(max);
    for c in want.to_string().chars() {
        r.key(&c.to_string());
    }
    assert_eq!(r.raise().unwrap().4, want.to_string());
    assert_eq!(r.win.get_raise_typed().to_string(), format!("Typed ${want}"));
    let hand_log = r.st.borrow().snap.log.len();
    r.named(Key::Return);
    assert!(!r.win.get_raise_open(), "Enter takes the amount");
    let a = r.st.borrow();
    let confirm = a.confirm.is_some();
    let logged = a.snap.log.len() > hand_log;
    assert!(confirm || logged, "the raise was made (or awaits the big-bet confirmation)");
}

fn by_mode(rows: &[KeyRow]) -> HashMap<&'static str, HashMap<String, Vec<String>>> {
    let mut m: HashMap<&'static str, HashMap<String, Vec<String>>> = HashMap::new();
    for r in rows {
        let mode = match r.place {
            "Anywhere" | "Table" | "Top bar" | "Menus" => "Table",
            p => p,
        };
        for k in keys::split_keys(r) {
            let e = m.entry(mode).or_default().entry(k).or_default();
            if !e.contains(&r.command) {
                e.push(r.command.clone());
            }
        }
    }
    m
}

#[test]
fn every_command_has_a_key_and_no_key_does_two_things() {
    let r = Rig::new();
    let a = r.st.borrow();
    let table = a.key_table();
    let mode = by_mode(&table);
    let clashes: Vec<String> = mode.iter().flat_map(|(m, ks)| ks.iter().filter(|(_, c)| c.len() > 1).map(move |(k, c)| format!("{m}: {k} -> {c:?}"))).collect();
    assert!(clashes.is_empty(), "keys doing two things: {clashes:#?}");
    let all_keys: Vec<String> = table.iter().flat_map(keys::split_keys).collect();
    let entries = a.palette_entries();
    assert!(entries.len() > 40, "{}", entries.len());
    for c in &entries {
        assert!(!c.key.is_empty(), "no key for {} ({})", c.name, c.where_);
        for k in c.key.split(" or ") {
            assert!(all_keys.contains(&k.to_string()), "{} ({k}) is not in the key table", c.name);
        }
    }
    for t in poker_ui::TOP_ALT {
        let l = poker_ui::mnemonic_parts(t).1.to_uppercase();
        assert!(all_keys.contains(&format!("Alt+{l}")), "{t}");
    }
    for (_, k) in poker_ui::ACT_ALT {
        assert!(all_keys.contains(&k.to_string()), "{k}");
    }
    for (_, _, k) in keys::POT_PRESETS {
        assert!(table.iter().any(|r| r.place == "Raise box" && r.keys == k), "{k}");
    }
}

#[test]
fn the_help_box_lists_every_command_and_its_keys() {
    let r = Rig::new();
    r.st.borrow_mut().open_hub(130);
    poker_ui::sync(&r.win, &r.st);
    let blocks = r.win.get_hub_blocks();
    let cells: Vec<Vec<String>> = blocks.iter().map(|b| b.cells.iter().map(|c| c.to_string()).collect()).collect();
    let at = cells.iter().position(|c| c.first().is_some_and(|t| t == "All commands and their keys")).expect("the table's heading");
    let rows = &cells[at..];
    let n = r.st.borrow().key_table().len();
    assert_eq!(rows.iter().filter(|c| c.len() == 2 && !c[1].is_empty()).count(), n, "one row per command");
    for want in [["F2", "2 x big blind"], ["Alt+D", "Fold"]] {
        assert!(rows.iter().any(|c| c[0].contains(want[0]) && c[1] == want[1]), "{want:?}");
    }
    assert!(rows.iter().any(|c| c[0] == "Ctrl+S or Alt+F, S"), "a menu item with its shortcut and its Alt path");
}

#[test]
fn boxes_take_enter_esc_arrows_and_numbers() {
    let r = Rig::new();
    r.st.borrow_mut().prefs_open = true;
    r.named(Key::Escape);
    assert!(!r.st.borrow().prefs_open, "Esc cancels the Preferences");
    r.to_hero();
    r.key("?");
    assert!(r.win.get_card_open());
    r.named(Key::Escape);
    r.st.borrow_mut().open_hub(130);
    poker_ui::sync(&r.win, &r.st);
    assert!(r.st.borrow().hub.is_some());
    let log = r.st.borrow().snap.log.len();
    r.key("f");
    assert_eq!(r.st.borrow().snap.log.len(), log, "F did nothing under the Help box");
    r.named(Key::Return);
    assert!(r.st.borrow().hub.is_none(), "Enter closes the Help box (no buttons)");
}

const SIZES: [(f32, f32); 6] = [(1100.0, 600.0), (1280.0, 720.0), (1366.0, 768.0), (1536.0, 864.0), (1910.0, 1041.0), (1920.0, 1080.0)];
const HINT: &str = "Press R3 to pick with the pad";
const HINT_H: f32 = 28.0;

#[derive(Debug, Clone)]
struct Ctl {
    label: String,
    key: String,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

fn controls(win: &MainWindow, container: &str) -> Vec<Ctl> {
    use i_slint_backend_testing::{AccessibleRole, ElementQuery};
    let c = container.to_string();
    let boxed = ElementQuery::from_root(win)
        .match_predicate(move |e| e.type_name().is_some_and(|t| t.as_str() == c) || e.id().is_some_and(|i| i.as_str() == c))
        .find_first()
        .unwrap_or_else(|| panic!("{container} is not there"));
    let mut v: Vec<Ctl> = vec![];
    for e in boxed.query_descendants().match_predicate(|e| matches!(e.accessible_role(), Some(AccessibleRole::Button | AccessibleRole::Checkbox | AccessibleRole::Tab))).find_all() {
        let (p, s) = (e.absolute_position(), e.size());
        if e.computed_opacity() <= 0.01 || s.width < 2.0 || s.height < 2.0 {
            continue;
        }
        let c = Ctl {
            label: e.accessible_label().map(|l| l.to_string()).unwrap_or_default(),
            key: e.accessible_description().map(|l| l.to_string()).unwrap_or_default(),
            x: p.x,
            y: p.y,
            w: s.width,
            h: s.height,
        };
        if !v.iter().any(|o| o.label == c.label && (o.x - c.x).abs() < 0.5 && (o.y - c.y).abs() < 0.5) {
            v.push(c);
        }
    }
    v
}

fn check_screen(r: &Rig, screen: &str, container: &str, want: &[&str], bad: &mut Vec<String>) {
    for (w, h) in SIZES {
        r.win.window().set_size(LogicalSize::new(w, h));
        r.win.set_pad_hint(HINT.into());
        let cs = controls(&r.win, container);
        for l in want {
            if !cs.iter().any(|c| c.label == *l) {
                bad.push(format!("{screen} {w}x{h}: no control \"{l}\" (have {:?})", cs.iter().map(|c| c.label.as_str()).collect::<Vec<_>>()));
            }
        }
        for c in &cs {
            if c.key.trim().is_empty() {
                bad.push(format!("{screen} {w}x{h}: \"{}\" shows no key", c.label));
            }
            if c.x < -0.5 || c.y < -0.5 || c.x + c.w > w + 0.5 || c.y + c.h > h - HINT_H + 0.5 {
                bad.push(format!("{screen} {w}x{h}: \"{}\" at ({:.0},{:.0}) {:.0}x{:.0} is not whole above the hint line", c.label, c.x, c.y, c.w, c.h));
            }
        }
    }
    r.win.window().set_size(LogicalSize::new(1800.0, 1000.0));
}

impl Rig {
    fn to_summary(&self) {
        self.to_hero();
        for _ in 0..600 {
            if self.st.borrow().summary_available() {
                return;
            }
            if self.st.borrow().hero_turn() {
                self.key(" ");
            } else {
                self.tick();
            }
        }
        panic!("no hand to summarise");
    }
    fn sync(&self) {
        poker_ui::sync(&self.win, &self.st);
    }
}

#[test]
fn the_hand_summary_buttons_show_their_keys_work_and_stay_above_the_hint_line() {
    let r = Rig::new();
    r.to_summary();
    r.key("h");
    assert!(r.win.get_summary_open() && !r.win.get_summary_stats(), "H opens the Hand Summary on its text");
    let mut bad = vec![];
    check_screen(&r, "Hand Summary", "SummaryBox", &["Close", "Stats"], &mut bad);
    let cs = controls(&r.win, "SummaryBox");
    let key_of = |l: &str| cs.iter().find(|c| c.label == l).map(|c| c.key.clone()).unwrap_or_default();
    assert_eq!((key_of("Close"), key_of("Stats")), ("Esc".to_string(), "S".to_string()));
    r.win.window().set_size(LogicalSize::new(1100.0, 600.0));
    r.win.set_pad_hint(HINT.into());
    if r.win.get_summary_max_scroll() > 0.0 {
        r.named(Key::PageDown);
        assert!(r.win.get_summary_scroll() > 0.0, "Page Down scrolls the text");
        r.named(Key::Home);
        assert_eq!(r.win.get_summary_scroll(), 0.0, "Home goes back to the top");
    }
    r.key("s");
    assert!(r.win.get_summary_stats(), "S opens the Stats view");
    assert!(!r.st.borrow().tells_on(), "S under the box did not reach the table (Show Tells)");
    check_screen(&r, "Stats", "SummaryBox", &["Analyse hand", "Back"], &mut bad);
    let cs = controls(&r.win, "SummaryBox");
    let key_of = |l: &str| cs.iter().find(|c| c.label == l).map(|c| c.key.clone()).unwrap_or_default();
    assert_eq!((key_of("Analyse hand"), key_of("Back")), ("X".to_string(), "Esc".to_string()));
    r.named(Key::Escape);
    assert!(r.win.get_summary_open() && !r.win.get_summary_stats(), "Esc in the Stats view goes back to the text");
    r.key("s");
    r.named(Key::Return);
    assert!(!r.win.get_summary_open(), "Enter closes the Hand Summary");
    r.key("h");
    assert!(r.win.get_summary_open() && !r.win.get_summary_stats(), "it opens on its text again");
    r.named(Key::Escape);
    assert!(!r.win.get_summary_open(), "Esc closes the Hand Summary");
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn every_screen_shows_its_keys_and_keeps_above_the_hint_line() {
    let r = Rig::new();
    let mut bad = vec![];
    r.to_hero();
    r.sync();
    check_screen(&r, "Table", "ZoomHost", &["God Mode", "Show Tells", "Theory of Mind", "Prefs", "Hand Summary", "New Hand"], &mut bad);
    r.key("t");
    assert!(r.st.borrow().tom_on());
    check_screen(&r, "Theory of Mind", "ZoomHost", &["Pickboard 1 · Table: ranges, cards, odds", "Pickboard 2 · Reads: why, patterns, advice"], &mut bad);
    r.key("t");
    r.key("r");
    check_screen(&r, "Raise box", "MainWindow::raise-box", &["OK", "Cancel", "1/4", "2x"], &mut bad);
    r.named(Key::Escape);
    r.st.borrow_mut().confirm = Some(('r', 100, "Raise to $100?".into()));
    r.sync();
    check_screen(&r, "Confirm box", "MainWindow::confirm-box", &["OK", "Cancel"], &mut bad);
    r.st.borrow_mut().confirm = None;
    r.st.borrow_mut().game_over = Some("You won the game.".into());
    r.sync();
    check_screen(&r, "End of game", "MainWindow::over-box", &["New game", "Close"], &mut bad);
    r.st.borrow_mut().game_over = None;
    r.st.borrow_mut().open_prefs();
    r.sync();
    check_screen(&r, "Preferences", "MainWindow::prefs-box", &["Save", "Cancel"], &mut bad);
    r.named(Key::Escape);
    r.st.borrow_mut().history_seat = Some(1);
    r.sync();
    check_screen(&r, "Betting history", "HistoryBox", &["Close"], &mut bad);
    r.named(Key::Escape);
    assert!(r.st.borrow().history_seat.is_none(), "Esc closes the betting history");
    for (id, name, want) in [
        (130, "Help", vec!["Close"]),
        (140, "AKQ Game", vec!["Close"]),
        (141, "Push-or-Fold", vec!["Close"]),
        (142, "Bluff-catcher", vec!["Close"]),
        (143, "Bubble", vec!["CALL", "FOLD", "Close"]),
        (150, "Statistics & Bankroll", vec!["Save", "Close"]),
        (151, "bb/100 by hand", vec!["Close"]),
        (152, "The Seven Attitudes", vec!["Log now", "Save entry", "Close"]),
        (153, "Calibration", vec!["Close"]),
        (154, "Range Narrowing", vec!["Close"]),
        (155, "Tilt Anatomy", vec!["Close"]),
        (103, "Buy More Chips", vec!["Close"]),
    ] {
        r.st.borrow_mut().open_hub(id);
        r.sync();
        if r.st.borrow().hub.is_none() {
            bad.push(format!("{name}: the box did not open"));
            continue;
        }
        check_screen(&r, name, "HubDialog", &want, &mut bad);
        r.named(Key::Escape);
        assert!(r.st.borrow().hub.is_none(), "Esc closes {name}");
    }
    r.st.borrow_mut().open_hub(131);
    r.sync();
    check_screen(&r, "About", "AboutDialog", &["Close"], &mut bad);
    r.named(Key::Escape);
    r.st.borrow_mut().hub = Some(poker_ui::hub::Hub::chat());
    r.sync();
    check_screen(&r, "Chat", "HubDialog", &["Send", "Close"], &mut bad);
    r.named(Key::Escape);
    for mode in ["host", "join"] {
        r.st.borrow_mut().open_lobby(Some(mode));
        r.st.borrow_mut().lobby.as_mut().unwrap().without_setup();
        r.sync();
        check_screen(&r, &format!("Lobby ({mode})"), "LobbyPanel", &["Cancel"], &mut bad);
        r.named(Key::Escape);
        assert!(r.st.borrow().lobby.is_none(), "Esc closes the lobby");
    }
    let files = std::env::temp_dir().join(format!("poker_keys_all_files_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&files);
    r.st.borrow_mut().files_dir = Some(files);
    for id in [101, 102] {
        r.st.borrow_mut().open_hub(id);
        r.sync();
        check_screen(&r, if id == 101 { "Save game" } else { "Load game" }, "FileBrowser", &["Cancel"], &mut bad);
        r.named(Key::Escape);
        r.sync();
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_lobby_by_keyboard_alone() {
    let r = Rig::new();
    r.st.borrow_mut().open_lobby(Some("host"));
    r.st.borrow_mut().lobby.as_mut().unwrap().without_setup();
    r.sync();
    let before = r.win.get_lobby();
    r.named(Key::DownArrow);
    r.sync();
    let after = r.win.get_lobby();
    eprintln!("lobby focus before {:?} after {:?}", (before.mode_focus, before.buttons_focus, before.ok_focus), (after.mode_focus, after.buttons_focus, after.ok_focus));
    assert!(before.mode_focus && !after.mode_focus, "Down moves the lobby's frame off the ways to play");
    r.named(Key::UpArrow);
    r.sync();
    assert!(r.win.get_lobby().mode_focus, "Up moves it back");
    r.named(Key::Escape);
    assert!(r.st.borrow().lobby.is_none());
}

#[test]
fn the_waiting_room_shows_its_keys_and_enter_starts_esc_cancels() {
    use iq_sgwplay::seats::{Plan, Seat, KEYBOARD};
    let r = Rig::new();
    r.st.borrow_mut().lan_beacon = false;
    let host = |r: &Rig| {
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let mut me = Seat::with(0, "here", KEYBOARD, 0);
        me.name = "Ann".into();
        me.colour = "sky".into();
        let mut seats = vec![me, Seat::with(1, "net", "", 0)];
        seats.extend((2..6).map(|i| Seat::with(i, "ai", "", 0)));
        let mut hp = Plan::new("pokeriq", "host", seats);
        hp.port = port as i64;
        r.st.borrow_mut().apply_plan(&hp);
        r.sync();
        assert!(r.win.get_room_open(), "Host opens the waiting room: {}", r.st.borrow().message);
    };
    host(&r);
    let mut bad = vec![];
    for (w, h) in SIZES {
        r.win.window().set_size(LogicalSize::new(w, h));
        r.win.set_pad_hint(HINT.into());
        use i_slint_backend_testing::{AccessibleRole, ElementQuery};
        let dialog = ElementQuery::from_root(&r.win).match_predicate(|e| e.type_name().is_some_and(|t| t.as_str() == "RoomDialog")).find_first().expect("the RoomDialog");
        let buttons: Vec<_> = dialog.query_descendants().match_predicate(|e| e.accessible_role() == Some(AccessibleRole::Button)).find_all();
        let labels: Vec<String> = buttons.iter().filter_map(|b| b.accessible_label().map(|l| l.to_string())).collect();
        for want in ["Start Game (Enter)", "Cancel (Esc)"] {
            if !labels.iter().any(|l| l == want) {
                bad.push(format!("{w}x{h}: no \"{want}\" (have {labels:?})"));
            }
        }
        for b in &buttons {
            let (p, s) = (b.absolute_position(), b.size());
            if p.x < -0.5 || p.y < -0.5 || p.x + s.width > w + 0.5 || p.y + s.height > h - HINT_H + 0.5 {
                bad.push(format!("{w}x{h}: {:?} at ({:.0},{:.0}) {:.0}x{:.0} is not whole above the hint line", b.accessible_label(), p.x, p.y, s.width, s.height));
            }
        }
    }
    r.win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    assert!(bad.is_empty(), "{bad:#?}");
    let table = r.st.borrow().key_table();
    assert!(table.iter().any(|k| k.place == "Waiting room" && k.keys == "Enter") && table.iter().any(|k| k.place == "Waiting room" && k.keys == "Esc"));
    r.named(Key::Escape);
    r.sync();
    assert!(!r.win.get_room_open() && !r.st.borrow().sess_server_running(), "Esc closed the table");
    host(&r);
    r.named(Key::Return);
    r.sync();
    assert!(!r.win.get_room_open() && r.st.borrow().snap.hand_number == 1, "Enter dealt the first hand");
}
