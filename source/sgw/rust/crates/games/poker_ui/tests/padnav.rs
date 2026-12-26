// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Instant;

use iq_sgwplay::pads::SharedPads;
use poker_ui::{App, MainWindow};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, Model, SharedString};

fn scratch(tag: &str) -> PathBuf {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    let d = base.join(format!("poker_padnav_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
    pads: SharedPads,
}

impl Rig {
    fn new(tag: &str) -> Rig {
        let home = scratch(tag);
        unsafe {
            iq_common::test_support::isolate_home(&home);
            std::env::set_var("XDG_CONFIG_HOME", &home);
            std::env::set_var("SGW_OFF", "1");
            std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        }
        i_slint_backend_testing::init_no_event_loop();
        let (win, st) = poker_ui::build_seeded(20261201);
        win.window().set_size(LogicalSize::new(1800.0, 1000.0));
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
    fn key(&self, text: &str) {
        let t: SharedString = text.into();
        self.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        self.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    }
    fn special(&self, k: Key) {
        self.key(&char::from(k).to_string());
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
}

#[test]
fn start_opens_the_game_menu_and_the_pad_walks_it() {
    let r = Rig::new("menu");
    assert!(!r.win.get_palette_open());
    r.pad("start");
    assert!(r.win.get_palette_open(), "Start opens the game menu");
    let first = r.win.get_palette_selected();
    r.pad("down");
    assert_eq!(r.win.get_palette_selected(), first + 1, "D-pad down moves the row");
    r.pad("up");
    assert_eq!(r.win.get_palette_selected(), first);
    r.pad("b");
    assert!(!r.win.get_palette_open(), "B closes the menu");
    r.pad("start");
    r.pad("a");
    assert!(!r.win.get_palette_open(), "A used the entry");
}

#[test]
fn the_pad_plays_the_table() {
    let r = Rig::new("table");
    r.to_hero();
    r.pad("right");
    assert_eq!(r.st.borrow().pad.as_ref().and_then(|d| d.focus.id.clone()).as_deref(), Some("fold"));
    assert!(r.win.get_pad_rings().row_count() > 0, "the framed button has the seat's ring");
    r.pad("a");
    assert!(!r.st.borrow().hero_turn(), "A on Fold folded");
    for _ in 0..4000 {
        if !r.st.borrow().in_hand {
            break;
        }
        r.tick();
    }
    r.pad("rb");
    for _ in 0..400 {
        if r.st.borrow().hero_turn() {
            break;
        }
        r.tick();
    }
    assert!(r.st.borrow().hero_turn(), "RB dealt a new hand");
    r.pad("a");
    assert!(!r.st.borrow().hero_turn(), "A checked or called");
}

#[test]
fn the_raise_box_by_pad() {
    let r = Rig::new("raise");
    r.to_hero();
    r.pad("x");
    assert!(r.win.get_raise_open(), "X opens the raise box");
    let (min, max, bb) = {
        let a = r.st.borrow();
        let s = a.raise.as_ref().unwrap();
        (s.min, s.max, s.bb)
    };
    assert_eq!(r.win.get_raise_value() as i64, min);
    r.pad("right");
    assert_eq!(r.win.get_raise_value() as i64, (min + bb).min(max), "right adds a big blind");
    r.pad("y");
    assert_eq!(r.win.get_raise_value() as i64, max, "Y all in");
    r.pad("x");
    assert_eq!(r.win.get_raise_value() as i64, min, "X the least");
    r.pad("b");
    assert!(!r.win.get_raise_open(), "B cancels");
    assert!(r.st.borrow().hero_turn());
    r.pad("x");
    r.pad("a");
    assert!(!r.win.get_raise_open(), "A confirms the raise");
    assert!(!r.st.borrow().hero_turn() || r.win.get_confirm_open(), "the raise was made (or asked about)");
}

#[test]
fn about_and_the_learning_windows_by_pad() {
    let r = Rig::new("hub");
    r.st.borrow_mut().open_hub(131);
    poker_ui::sync(&r.win, &r.st);
    assert!(r.win.get_hub_open() && r.win.get_hub_about());
    r.pad("a");
    assert!(!r.win.get_hub_open(), "A closes About");
    r.st.borrow_mut().open_hub(141);
    poker_ui::sync(&r.win, &r.st);
    assert!(r.win.get_hub_open());
    assert_eq!(r.win.get_hub_sel(), 0, "the pad points at the first button");
    r.pad("right");
    assert_eq!(r.win.get_hub_sel(), 1);
    r.pad("left");
    assert_eq!(r.win.get_hub_sel(), 0);
    r.pad("a");
    assert!(r.win.get_hub_open(), "A pressed the button; the window stays for the next scenario");
    r.pad("b");
    assert!(!r.win.get_hub_open(), "B closes it");
    r.st.borrow_mut().open_hub(103);
    poker_ui::sync(&r.win, &r.st);
    let v = r.win.get_hub_spin_value();
    r.pad("up");
    assert_eq!(r.win.get_hub_spin_value(), v + 1, "up adds one");
    r.pad("b");
    assert!(!r.win.get_hub_open());
}

#[test]
fn preferences_by_pad() {
    let r = Rig::new("prefs");
    r.st.borrow_mut().open_prefs();
    poker_ui::sync(&r.win, &r.st);
    assert!(r.win.get_prefs_open());
    assert_eq!(r.win.get_prefs_sel(), 0);
    let legacy = r.win.get_prefs_legacy();
    r.pad("down");
    assert_eq!(r.win.get_prefs_sel(), 1);
    r.pad("a");
    assert_eq!(r.win.get_prefs_legacy(), !legacy, "A ticks the box");
    r.pad("b");
    assert!(!r.win.get_prefs_open(), "B cancels");
    r.st.borrow_mut().open_prefs();
    poker_ui::sync(&r.win, &r.st);
    r.pad("start");
    assert!(!r.win.get_prefs_open(), "Start saves and closes");
}

#[test]
fn the_file_browser_picks_a_file_by_pad() {
    let r = Rig::new("fb");
    let dir = r.st.borrow().files_dir.clone().unwrap();
    let saves = dir.join("saves");
    std::fs::create_dir_all(&saves).unwrap();
    std::fs::write(saves.join("pick.json"), "{}").unwrap();
    r.st.borrow_mut().files_dir = Some(saves);
    r.win.invoke_key("o".into(), true, false, false, false, false, false);
    assert!(r.win.get_fb_open(), "Ctrl+O opens the browser");
    r.pad("down");
    r.pad("a");
    assert!(!r.win.get_fb_open(), "A chose the file");
    let v = r.st.borrow().hub_view().expect("the Load dialog reports");
    assert!(v.result.contains("pick.json") || v.path.unwrap_or_default().contains("pick.json") || v.body.contains("Load"), "the file went to the dialog");
    r.pad("b");
    r.st.borrow_mut().hub = None;
    r.win.invoke_key("o".into(), true, false, false, false, false, false);
    assert!(r.win.get_fb_open());
    r.pad("b");
    assert!(!r.win.get_fb_open(), "B closes the browser");
    r.special(Key::Escape);
    assert!(r.win.get_palette_open(), "the keys reach the table after the browser");
}

#[test]
fn the_lobby_takes_the_pad() {
    let r = Rig::new("lobby");
    r.st.borrow_mut().open_lobby(Some("local"));
    r.st.borrow_mut().lobby.as_mut().unwrap().without_setup();
    r.st.borrow_mut().pump_pads(Instant::now());
    poker_ui::sync(&r.win, &r.st);
    assert!(r.win.get_lobby_open());
    r.pad("a");
    poker_ui::sync(&r.win, &r.st);
    let d = r.win.get_lobby();
    assert!((0..d.rows.row_count()).any(|i| d.rows.row_data(i).unwrap().pad), "A took a place for the pad");
    r.special(Key::Escape);
    assert!(!r.win.get_lobby_open(), "Esc closed the lobby");
    assert!(!r.win.get_palette_open(), "and did not open the menu");
}

#[test]
fn esc_closes_the_top_dialog_before_it_opens_the_menu() {
    let r = Rig::new("esc");
    r.st.borrow_mut().open_prefs();
    poker_ui::sync(&r.win, &r.st);
    r.special(Key::Escape);
    assert!(!r.win.get_prefs_open() && !r.win.get_palette_open(), "Esc closed Preferences only");
    r.st.borrow_mut().game_over = Some("You are out of chips.".into());
    poker_ui::sync(&r.win, &r.st);
    assert!(r.win.get_over_open());
    r.special(Key::Escape);
    assert!(!r.win.get_over_open() && !r.win.get_palette_open(), "Esc closed the game-over box only");
    r.st.borrow_mut().open_hub(141);
    poker_ui::sync(&r.win, &r.st);
    r.special(Key::F1);
    assert!(r.win.get_card_open());
    r.special(Key::Escape);
    assert!(!r.win.get_card_open() && r.win.get_hub_open(), "the card closed first");
    r.special(Key::Escape);
    assert!(!r.win.get_hub_open() && !r.win.get_palette_open(), "then the window");
    r.to_hero();
    r.pad("x");
    assert!(r.win.get_raise_open());
    r.special(Key::Escape);
    assert!(!r.win.get_raise_open() && !r.win.get_palette_open(), "Esc cancelled the raise box only");
    r.special(Key::Escape);
    assert!(r.win.get_palette_open(), "with nothing open Esc opens the game menu");
}

#[test]
fn the_card_who_is_playing_and_chat() {
    let r = Rig::new("common");
    r.special(Key::F1);
    assert!(r.win.get_card_open());
    let card = r.win.get_card_text().to_string();
    for needle in ["F1", "Tab (hold)", "Esc", "Enter", "Ctrl+K", "Numpad 1-9"] {
        assert!(card.contains(needle), "{needle} on the card: {card}");
    }
    for pad_word in ["Pad:", "LB + RB", "D-pad", "R3"] {
        assert!(!card.contains(pad_word), "{pad_word} on a keyboard player's card: {card}");
    }
    r.special(Key::F1);
    assert!(!r.win.get_card_open());
    r.pad("back");
    std::thread::sleep(iq_pad::buttons::CHORD_WINDOW + std::time::Duration::from_millis(30));
    poker_ui::padnav::run(&r.win, &r.st);
    assert!(r.win.get_card_open());
    let card = r.win.get_card_text().to_string();
    for needle in ["Start", "Back", "LB + RB", "RB  new hand", "D-pad  frame Fold", "X  raise", "Y  the Theory of Mind board", "R3"] {
        assert!(card.contains(needle), "{needle} on the pad player's card: {card}");
    }
    r.pad("b");
    assert!(!r.win.get_card_open());
    r.win.window().dispatch_event(WindowEvent::KeyPressed { text: "\t".into() });
    assert!(r.win.get_who_open());
    assert!(r.win.get_who_text().contains("Seat 1"));
    r.win.window().dispatch_event(WindowEvent::KeyReleased { text: "\t".into() });
    assert!(!r.win.get_who_open());
    r.pads.press("p1", "lb");
    r.pads.press("p1", "rb");
    r.st.borrow_mut().pump_pads(Instant::now());
    poker_ui::sync(&r.win, &r.st);
    assert!(r.win.get_who_open(), "LB + RB shows who is playing");
    assert!(r.win.get_who_text().contains("1 pad"));
    r.st.borrow_mut().who_until = Some(Instant::now() - std::time::Duration::from_secs(1));
    poker_ui::padnav::run(&r.win, &r.st);
    assert!(!r.win.get_who_open(), "and it goes away");
    r.special(Key::Return);
    assert!(!r.win.get_hub_open(), "no chat without a network game");
    let mut guest = iq_sgwplay::seats::Seat::with(1, "here", "gilrs:9", 1);
    guest.name = "Ann".into();
    let couch = iq_sgwplay::seats::Plan::new("pokeriq", "local", vec![iq_sgwplay::seats::Seat::with(0, "here", iq_sgwplay::seats::KEYBOARD, 0), guest, iq_sgwplay::seats::Seat::with(2, "ai", "", 0)]);
    r.st.borrow_mut().apply_plan(&couch);
    assert!(r.st.borrow().sess_server_running(), "a couch table is a network game");
    poker_ui::sync(&r.win, &r.st);
    r.special(Key::Return);
    assert!(r.win.get_hub_open() && r.win.get_hub_title().contains("chat"), "Enter opens the chat: {}", r.win.get_hub_title());
    r.st.borrow_mut().leave_network();
}

fn ring_kinds(r: &Rig) -> Vec<i32> {
    let m = r.win.get_pad_rings();
    (0..m.row_count()).map(|i| m.row_data(i).unwrap().kind).collect()
}

fn walk(from: u8, to: u8) -> Vec<&'static str> {
    let (fc, fr) = iq_common::zoom::cell_of_digit(from).unwrap();
    let (tc, tr) = iq_common::zoom::cell_of_digit(to).unwrap();
    let mut v = vec![];
    for _ in fc..tc { v.push("right"); }
    for _ in tc..fc { v.push("left"); }
    for _ in fr..tr { v.push("down"); }
    for _ in tr..fr { v.push("up"); }
    v
}

#[test]
fn y_shows_the_theory_of_mind_board_and_the_pad_magnifies_a_pane() {
    let r = Rig::new("tomboard");
    r.to_hero();
    assert!(r.st.borrow().tom_enabled());
    r.pad("y");
    assert!(r.st.borrow().tom_on() && r.win.get_tom_view(), "Y opened the Theory of Mind board");
    assert!(ring_kinds(&r).contains(&1), "the frame is on a pane");
    r.pad("up");
    r.pad("a");
    assert!(r.win.get_zoomed(), "A magnified the framed pane");
    r.pad("a");
    assert!(!r.win.get_zoomed(), "A again: back to the nine");
    r.pad("b");
    assert!(!r.st.borrow().tom_on(), "B on the nine: back to the table");
    r.pad("y");
    r.pad("y");
    assert!(!r.st.borrow().tom_on(), "Y steps table, board, table");
}

fn ring_on_box(r: &Rig, c: &str) -> (i32, i32, i32, i32) {
    poker_ui::padnav::run(&r.win, &r.st);
    let m = r.win.get_pad_rings();
    assert_eq!(m.row_count(), 1, "one ring, on the box ({c}); none on the table behind");
    let ring = m.row_data(0).unwrap();
    let area = iq_ui::dialogpad::area_of(&r.win, c).unwrap_or_else(|| panic!("{c} is not on show"));
    let (x, y, w, h) = (ring.x as i32, ring.y as i32, ring.w as i32, ring.h as i32);
    assert!(x >= area.x - 1 && y >= area.y - 1 && x + w <= area.x + area.w + 1 && y + h <= area.y + area.h + 1, "the ring lies inside {c}");
    (x, y, w, h)
}

fn press_labelled(r: &Rig, c: &str, label: &str) {
    for _ in 0..12 {
        poker_ui::padnav::run(&r.win, &r.st);
        let m = r.win.get_pad_rings();
        let ring = m.row_data(0).expect("a ring");
        let d = iq_ui::dialogpad::dialog_under(&r.win, "x", c).unwrap();
        let on = d.points.iter().find(|p| p.label == label).unwrap_or_else(|| panic!("no {label} in {c}"));
        if (on.rect.x, on.rect.y) == (ring.x as i32, ring.y as i32) {
            r.pad("a");
            return;
        }
        r.pad("rb");
    }
    panic!("the ring never reached {label}");
}

fn nth(r: &Rig, n: usize) {
    for _ in 0..n {
        r.pad("rb");
    }
    r.pad("a");
}

#[test]
fn confirm_box_by_pad() {
    let r = Rig::new("confirm");
    r.to_hero();
    let open = |r: &Rig| {
        r.st.borrow_mut().confirm = Some(('c', 0, "This call commits a lot. Are you sure?".into()));
        poker_ui::sync(&r.win, &r.st);
        assert!(r.win.get_confirm_open());
    };
    open(&r);
    let first = ring_on_box(&r, "MainWindow::confirm-box");
    r.pad("rb");
    assert_ne!(ring_on_box(&r, "MainWindow::confirm-box"), first, "RB moves the ring to Cancel");
    r.pad("start");
    assert!(r.win.get_confirm_open(), "Start does nothing in a box");
    r.pad("b");
    assert!(!r.win.get_confirm_open(), "B cancels");
    assert!(r.st.borrow().hero_turn(), "the call was not made");
    open(&r);
    nth(&r, 1);
    assert!(!r.win.get_confirm_open() && r.st.borrow().hero_turn(), "the second button, Cancel");
    open(&r);
    nth(&r, 0);
    assert!(!r.win.get_confirm_open(), "the first button, OK, commits");
    assert!(!r.st.borrow().hero_turn(), "the call was made");
}

#[test]
fn game_over_box_by_pad() {
    let r = Rig::new("over");
    let open = |r: &Rig| {
        r.st.borrow_mut().game_over = Some("You are out of chips. Would you like to play another game?".into());
        poker_ui::sync(&r.win, &r.st);
        assert!(r.win.get_over_open());
    };
    open(&r);
    ring_on_box(&r, "MainWindow::over-box");
    nth(&r, 1);
    assert!(!r.win.get_over_open() && r.st.borrow().game_over.is_none(), "the second button, Close");
    open(&r);
    r.pad("b");
    assert!(!r.win.get_over_open(), "B closes");
    open(&r);
    nth(&r, 0);
    assert!(!r.win.get_over_open() && r.st.borrow().game_over.is_none(), "the first button, New game");
}

#[test]
fn history_box_by_pad() {
    let r = Rig::new("boxes");
    r.st.borrow_mut().history_seat = Some(1);
    poker_ui::sync(&r.win, &r.st);
    assert!(r.win.get_history_open());
    ring_on_box(&r, "MainWindow::history-box");
    nth(&r, 0);
    assert!(r.st.borrow().history_seat.is_none(), "A on its Close button closes it");
    r.st.borrow_mut().history_seat = Some(1);
    poker_ui::sync(&r.win, &r.st);
    r.pad("b");
    assert!(r.st.borrow().history_seat.is_none(), "B closes it");
}

#[test]
fn hub_about_box_by_pad() {
    let r = Rig::new("about");
    r.st.borrow_mut().open_hub(131);
    poker_ui::sync(&r.win, &r.st);
    assert!(r.win.get_hub_open() && r.win.get_hub_about());
    ring_on_box(&r, "AboutDialog");
    r.pad("b");
    assert!(!r.win.get_hub_open(), "B closes About");
    r.st.borrow_mut().open_hub(131);
    poker_ui::sync(&r.win, &r.st);
    r.pad("a");
    assert!(!r.win.get_hub_open(), "A on its button closes About");
}

#[test]
fn hand_summary_box_by_pad() {
    let r = Rig::new("summary");
    r.to_hero();
    for _ in 0..300 {
        if r.st.borrow().summary_available() {
            break;
        }
        if r.st.borrow().hero_turn() {
            r.pad("a");
        } else {
            r.tick();
        }
    }
    assert!(r.st.borrow().summary_available(), "a hand to summarise");
    r.st.borrow_mut().summary_open = true;
    poker_ui::sync(&r.win, &r.st);
    assert!(r.win.get_summary_open());
    ring_on_box(&r, "SummaryBox");
    let d = iq_ui::dialogpad::dialog_under(&r.win, "x", "SummaryBox").unwrap();
    let labels: Vec<_> = d.points.iter().map(|p| p.label.clone()).collect();
    assert!(labels.contains(&"Stats".to_string()) && labels.contains(&"Close".to_string()), "buttons: {labels:?}");
    press_labelled(&r, "SummaryBox", "Stats");
    let d = iq_ui::dialogpad::dialog_under(&r.win, "x", "SummaryBox").unwrap();
    let labels: Vec<_> = d.points.iter().map(|p| p.label.clone()).collect();
    assert!(!labels.contains(&"Stats".to_string()) && labels.contains(&"Back".to_string()), "the stats display: {labels:?}");
    ring_on_box(&r, "SummaryBox");
    r.pad("b");
    assert!(r.st.borrow().summary_open, "B pressed Back of the stats display: back to the text");
    let d = iq_ui::dialogpad::dialog_under(&r.win, "x", "SummaryBox").unwrap();
    assert!(d.points.iter().any(|p| p.label == "Stats"));
    r.pad("b");
    assert!(!r.st.borrow().summary_open, "B closes the summary");
}

#[test]
fn the_raise_box_buttons_by_pad() {
    let r = Rig::new("raise_ring");
    r.to_hero();
    r.pad("x");
    assert!(r.win.get_raise_open());
    poker_ui::padnav::run(&r.win, &r.st);
    assert_eq!(r.win.get_pad_rings().row_count(), 0);
    r.pad("down");
    ring_on_box(&r, "MainWindow::raise-box");
    let d = iq_ui::dialogpad::dialog_under(&r.win, "x", "MainWindow::raise-box").unwrap();
    let labels: Vec<_> = d.points.iter().map(|p| p.label.clone()).collect();
    for want in ["OK", "Cancel"] {
        assert!(labels.contains(&want.to_string()), "{want} is reachable: {labels:?}");
    }
    let (min, max) = { let a = r.st.borrow(); let s = a.raise.as_ref().unwrap(); (s.min, s.max) };
    let (ok, cancel) = (labels.iter().position(|l| l == "OK").unwrap(), labels.iter().position(|l| l == "Cancel").unwrap());
    let want = r.win.get_bb_presets().row_data(0).unwrap().value as i64;
    nth(&r, 2);
    assert!(r.win.get_raise_open());
    assert_eq!(r.win.get_raise_value() as i64, want.clamp(min, max), "a preset button by A");
    for _ in 2..cancel {
        r.pad("rb");
    }
    r.pad("a");
    assert!(!r.win.get_raise_open() && r.st.borrow().hero_turn(), "Cancel by the ring");
    r.pad("x");
    r.pad("down");
    nth(&r, ok);
    assert!(!r.win.get_raise_open(), "OK by the ring");
    assert!(!r.st.borrow().hero_turn() || r.win.get_confirm_open(), "the raise was made (or asked about)");
}

#[test]
fn a_on_the_amount_gives_the_raise_box_back_to_stepping() {
    let r = Rig::new("raise_ring2");
    r.to_hero();
    r.pad("x");
    r.pad("down");
    r.pad("a");
    poker_ui::padnav::run(&r.win, &r.st);
    assert_eq!(r.win.get_pad_rings().row_count(), 0, "the ring is gone: the d-pad steps the amount again");
    let v = r.win.get_raise_value();
    r.pad("right");
    assert!(r.win.get_raise_value() > v);
    r.pad("down");
    r.pad("b");
    assert!(!r.win.get_raise_open(), "B cancels from the ring");
}

#[test]
fn the_waiting_room_takes_a_and_b() {
    use iq_sgwplay::seats::{Plan, Seat, KEYBOARD};
    let r = Rig::new("waiting_room");
    r.st.borrow_mut().lan_beacon = false;
    let host = |r: &Rig| {
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let mut me = Seat::with(0, "here", KEYBOARD, 0);
        me.name = "Ann".into();
        let mut seats = vec![me, Seat::with(1, "net", "", 0)];
        seats.extend((2..6).map(|i| Seat::with(i, "ai", "", 0)));
        let mut hp = Plan::new("pokeriq", "host", seats);
        hp.port = port as i64;
        r.st.borrow_mut().apply_plan(&hp);
        poker_ui::sync(&r.win, &r.st);
        assert!(r.win.get_room_open(), "{}", r.st.borrow().message);
    };
    host(&r);
    assert_eq!(poker_ui::padnav::top_of(&r.win, &r.st), poker_ui::padnav::Top::Room);
    r.pad("b");
    poker_ui::sync(&r.win, &r.st);
    assert!(!r.win.get_room_open() && !r.st.borrow().sess_server_running(), "B: Cancel closes the table");
    host(&r);
    r.pad("a");
    poker_ui::sync(&r.win, &r.st);
    assert!(!r.win.get_room_open() && r.st.borrow().snap.hand_number == 1, "A: Start Game deals the first hand");
}
