// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use iq_sgwplay::pads::SharedPads;
use kramnik::Color;
use kramnik_ui::play::Confirm;
use kramnik_ui::{App, MainWindow, refresh};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn window(pads: &SharedPads) -> (MainWindow, Rc<RefCell<App>>) {
    let h = std::env::temp_dir().join(format!("kramnik_ui_padnav_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    let _ = std::fs::remove_file(h.join(".config/sgw/lobby_kramnikchess.json"));
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        let d = std::env::temp_dir().join(format!("kramnik_ui_padnav_data_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        a.set_data_dir(&d);
        a.configure_engines(kramnik::uci_engine::EngineEnv::new(kramnik_ui::play::find_root()));
        a.pad_source = Box::new(pads.clone());
        a.pump_pads(Instant::now());
    }
    refresh(&win, &st);
    (win, st)
}

fn press(pads: &SharedPads, win: &MainWindow, st: &Rc<RefCell<App>>, name: &str) {
    pads.press("p1", name);
    st.borrow_mut().pump_pads(Instant::now());
    kramnik_ui::padnav::run(win, st);
    refresh(win, st);
}

fn pad() -> SharedPads {
    let pads = SharedPads::new();
    pads.plug("p1", "Pad one");
    pads
}

fn key(win: &MainWindow, k: Key) {
    let t: slint::SharedString = String::from(char::from(k)).into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

#[test]
fn start_opens_the_game_menu_and_the_pad_walks_it() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    assert!(!win.get_palette_open());
    press(&pads, &win, &st, "start");
    assert!(win.get_palette_open(), "Start opens the game menu");
    let first = win.get_palette_selected();
    press(&pads, &win, &st, "down");
    press(&pads, &win, &st, "down");
    assert_eq!(win.get_palette_selected(), first + 2, "the D-pad walks the entries");
    press(&pads, &win, &st, "up");
    assert_eq!(win.get_palette_selected(), first + 1);
    press(&pads, &win, &st, "b");
    assert!(!win.get_palette_open(), "B closes it");
    press(&pads, &win, &st, "start");
    press(&pads, &win, &st, "a");
    assert!(!win.get_palette_open(), "A used the entry and the menu closed");
}

#[test]
fn the_opponent_chooser_by_pad() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    win.invoke_choose_opponent();
    assert_eq!(st.borrow().dialog, 3);
    let first = st.borrow().chooser.sel;
    press(&pads, &win, &st, "down");
    press(&pads, &win, &st, "down");
    let (rows, sel) = {
        let a = st.borrow();
        (a.chooser.rows.clone(), a.chooser.sel)
    };
    let pos = |s: Option<usize>| rows.iter().position(|&r| Some(r) == s);
    assert_eq!(pos(sel), pos(first).map(|p| (p + 2).min(rows.len() - 1)), "two rows down");
    press(&pads, &win, &st, "b");
    assert_eq!(st.borrow().dialog, 0, "B closes the box without choosing");
    win.invoke_choose_opponent();
    press(&pads, &win, &st, "down");
    let want = st.borrow().chooser.sel.unwrap();
    press(&pads, &win, &st, "a");
    assert_eq!(st.borrow().dialog, 0);
    assert_eq!(st.borrow().opp, want, "A chose the highlighted opponent");
}

#[test]
fn a_question_is_answered_with_the_pad() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    {
        let mut a = st.borrow_mut();
        a.confirm = Some(Confirm::Resign);
        a.dialog = 4;
    }
    refresh(&win, &st);
    press(&pads, &win, &st, "right");
    assert_eq!(win.get_confirm_focus(), 1, "the frame moved to the second button");
    press(&pads, &win, &st, "left");
    assert_eq!(win.get_confirm_focus(), 0);
    press(&pads, &win, &st, "b");
    assert_eq!(st.borrow().dialog, 0);
    assert!(st.borrow().confirm.is_none());
    assert!(st.borrow().game.over.is_none(), "No: the game goes on");
    {
        let mut a = st.borrow_mut();
        a.confirm = Some(Confirm::Resign);
        a.dialog = 4;
    }
    press(&pads, &win, &st, "a");
    assert!(st.borrow().game.over.is_some(), "Yes: resigned");
}

#[test]
fn the_academy_and_rating_windows_by_pad() {
    use kramnik_ui::dialogs::{self, Top};
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    st.borrow_mut().open_academy();
    refresh(&win, &st);
    assert_eq!(dialogs::top_window(), Some(Top::Academy(dialogs::ACADEMY)));
    let lesson = |st: &Rc<RefCell<App>>| st.borrow().dlg.academy.as_ref().and_then(|a| a.lesson);
    press(&pads, &win, &st, "a");
    let l1 = lesson(&st);
    assert!(l1.is_some(), "A opened the first lesson");
    press(&pads, &win, &st, "down");
    press(&pads, &win, &st, "a");
    let l2 = lesson(&st);
    assert!(l2 > l1, "the D-pad walks the lesson list: {l1:?} then {l2:?}");
    press(&pads, &win, &st, "up");
    press(&pads, &win, &st, "a");
    assert_eq!(lesson(&st), l1);
    press(&pads, &win, &st, "b");
    assert_eq!(dialogs::top_window(), None, "B closes the Academy window");
    {
        let mut a = st.borrow_mut();
        let mut pr = kramnik::rating::Profile::new("Player", 1500, Some(std::env::temp_dir().join(format!("kramnik_ui_padnav_profile_{}.json", std::process::id()))));
        pr.record_at("Daniel Park", 1500, 1.0, "w", 40, "", 1_700_000_000);
        a.profile = Some(pr);
        a.open_rating();
    }
    refresh(&win, &st);
    assert_eq!(dialogs::top_window(), Some(Top::Rating));
    press(&pads, &win, &st, "b");
    assert_eq!(dialogs::top_window(), None);
}

#[test]
fn common_keys_f1_esc_and_who_is_playing() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    key(&win, Key::F1);
    assert!(win.get_card_open());
    let card = win.get_card_text().to_string();
    for needle in ["F1", "Tab (hold)", "Esc", "Enter", "Ctrl+K", "Numpad 1-9", "Ctrl+L", "F4"] {
        assert!(card.contains(needle), "{needle} on the card: {card}");
    }
    iq_pad::hints::terms::assert_for(iq_pad::InputKind::KeyboardMouse, "the keys' card", &card);
    key(&win, Key::F1);
    assert!(!win.get_card_open());
    press(&pads, &win, &st, "back");
    std::thread::sleep(iq_pad::buttons::CHORD_WINDOW + std::time::Duration::from_millis(30));
    kramnik_ui::padnav::run(&win, &st);
    refresh(&win, &st);
    assert!(win.get_card_open());
    let card = win.get_card_text().to_string();
    for needle in ["Start", "Back", "LB + RB", "D-pad"] {
        assert!(card.contains(needle), "{needle} on the pad's card: {card}");
    }
    assert!(!card.contains("Ctrl+K") && !card.contains("F1"), "{card}");
    press(&pads, &win, &st, "b");
    assert!(!win.get_card_open());
    key(&win, Key::Escape);
    assert!(win.get_palette_open(), "Esc opens the game menu");
    press(&pads, &win, &st, "b");
    press(&pads, &win, &st, "lb");
    press(&pads, &win, &st, "rb");
    assert!(win.get_who_open());
    assert!(win.get_who_text().contains("Who is playing"), "{}", win.get_who_text());
    st.borrow_mut().who_until = Some(Instant::now() - std::time::Duration::from_secs(1));
    kramnik_ui::padnav::run(&win, &st);
    refresh(&win, &st);
    assert!(!win.get_who_open(), "it goes away by itself");
}

#[test]
fn tab_held_shows_who_and_enter_goes_to_the_chat_in_a_network_game() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    win.window().dispatch_event(WindowEvent::KeyPressed { text: "\t".into() });
    assert!(win.get_who_open(), "Tab shows who is playing in every game");
    assert!(win.get_who_text().contains("no network game"), "{}", win.get_who_text());
    win.window().dispatch_event(WindowEvent::KeyReleased { text: "\t".into() });
    assert!(!win.get_who_open());
    assert!(st.borrow_mut().start_hosting("Ann", 0, Color::W, "", None), "host on a free port");
    refresh(&win, &st);
    assert!(win.get_chat_open());
    win.window().dispatch_event(WindowEvent::KeyPressed { text: "\t".into() });
    assert!(win.get_who_open(), "Tab held shows who is playing");
    assert!(win.get_who_text().contains("Ann"), "{}", win.get_who_text());
    win.window().dispatch_event(WindowEvent::KeyReleased { text: "\t".into() });
    assert!(!win.get_who_open(), "letting go hides it");
    let before = win.get_chat_focus_req();
    assert!(win.get_room_open());
    key(&win, Key::Return);
    assert_eq!(win.get_chat_focus_req(), before, "Enter in the waiting room is Start, not the chat");
    assert!(st.borrow().net.as_ref().is_some_and(|n| n.room.as_ref().is_some_and(|r| r.me_ready())));
    st.borrow_mut().net.as_mut().unwrap().room = None;
    key(&win, Key::Return);
    assert_eq!(win.get_chat_focus_req(), before + 1, "Enter asks for the chat line");
    st.borrow_mut().leave_quietly();
}

#[test]
fn the_about_box_is_closed_by_the_pad() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    for button in ["a", "b", "start"] {
        win.invoke_menu_activated(170);
        refresh(&win, &st);
        assert!(win.get_about_open());
        press(&pads, &win, &st, button);
        assert!(!win.get_about_open(), "{button} closes About");
        assert!(!win.get_palette_open(), "and opens nothing");
    }
    win.invoke_menu_activated(170);
    press(&pads, &win, &st, "start");
    assert!(!win.get_palette_open(), "Start closes About instead of opening the menu");
}

#[test]
fn esc_closes_the_lobby_before_it_opens_the_menu() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    st.borrow_mut().open_lobby(Some("local"));
    refresh(&win, &st);
    assert!(win.get_lobby_open());
    key(&win, Key::Escape);
    assert!(!win.get_lobby_open(), "Esc closed the lobby");
    assert!(!win.get_palette_open(), "and did not open the menu");
    key(&win, Key::Escape);
    assert!(win.get_palette_open(), "with nothing open Esc opens the game menu");
}

#[test]
fn the_file_browser_picks_a_file_by_pad() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")), std::path::PathBuf::from);
    let dir = base.join(format!("kramnik_padnav_pgn_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("game1.pgn"), "[Event \"Test\"]\n[White \"Ann\"]\n[Black \"Bob\"]\n\n1. e4 e5 2. Nf3 Nc6 *\n").unwrap();
    unsafe { std::env::set_var("KRAMNIK_PGN_DIR", &dir) };
    let (win, st) = window(&pads);
    win.invoke_load_pgn();
    refresh(&win, &st);
    assert!(win.get_fb_open());
    press(&pads, &win, &st, "down");
    press(&pads, &win, &st, "a");
    assert!(!win.get_fb_open(), "A chose the file");
    assert_eq!(st.borrow().game.history.len(), 4, "the game was loaded");
    win.invoke_load_pgn();
    refresh(&win, &st);
    assert!(win.get_fb_open());
    press(&pads, &win, &st, "b");
    assert!(!win.get_fb_open(), "B closes the browser");
    key(&win, Key::Escape);
    assert!(win.get_palette_open(), "the keys reach the board after the browser");
    let _ = std::fs::remove_dir_all(&dir);
}

fn sq(name: &str) -> usize {
    let b = name.as_bytes();
    (7 - (b[1] - b'1') as usize) * 8 + (b[0] - b'a') as usize
}

fn rings(win: &MainWindow) -> Vec<(i32, f32, f32)> {
    use slint::Model;
    let m = win.get_pad_rings();
    (0..m.row_count()).map(|i| { let r = m.row_data(i).unwrap(); (r.kind, r.x, r.y) }).collect()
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

fn focus_id(st: &Rc<RefCell<App>>) -> Option<String> {
    st.borrow().pads.iter().find(|(p, _)| p == "p1").and_then(|(_, d)| d.focus.id.clone())
}

#[test]
fn the_d_pad_frames_a_square_and_a_moves_the_piece() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    press(&pads, &win, &st, "up");
    assert_eq!(focus_id(&st), Some(format!("sq{}", sq("e2"))), "the d-pad moved the frame from the king");
    let on_show = rings(&win);
    assert_eq!(on_show.len(), 1, "the seat's ring is on show");
    assert_eq!(on_show[0].0, 0, "a focus ring");
    press(&pads, &win, &st, "a");
    assert_eq!(st.borrow().selected, Some(sq("e2")), "A picked the piece up");
    press(&pads, &win, &st, "up");
    press(&pads, &win, &st, "up");
    press(&pads, &win, &st, "a");
    assert_eq!(st.borrow().game.history[0].san, "e4", "A put it down: the move was played");
    st.borrow_mut().selected = Some(sq("d2"));
    press(&pads, &win, &st, "b");
    assert_eq!(st.borrow().selected, None, "B let go");
}

#[test]
fn a_dialog_stays_modal_and_start_is_its_ok() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    press(&pads, &win, &st, "right");
    let framed = focus_id(&st);
    win.invoke_choose_opponent();
    assert_eq!(st.borrow().dialog, 3);
    press(&pads, &win, &st, "left");
    press(&pads, &win, &st, "up");
    assert_eq!(focus_id(&st), framed, "the d-pad drove the dialog, not the board");
    assert!(st.borrow().selected.is_none(), "nothing was played on the board");
    press(&pads, &win, &st, "start");
    assert_eq!(st.borrow().dialog, 0, "Start is the dialog's OK");
}

fn point_ids(win: &MainWindow, st: &Rc<RefCell<App>>, guest: bool) -> Vec<String> {
    let a = st.borrow();
    let mut v: Vec<String> = kramnik_ui::padlayer::square_points(win, &a).into_iter().map(|p| p.id).collect();
    v.extend(kramnik_ui::padlayer::command_points(win, guest).into_iter().map(|p| p.id));
    v
}

fn palette_labels(win: &MainWindow) -> Vec<String> {
    use slint::Model;
    let m = win.get_palette_rows();
    (0..m.row_count()).map(|i| m.row_data(i).unwrap().label.to_string()).collect()
}

fn until_framed(pads: &SharedPads, win: &MainWindow, st: &Rc<RefCell<App>>, name: &str, want: &str, max: usize) -> bool {
    for _ in 0..max {
        if focus_id(st).as_deref() == Some(want) {
            return true;
        }
        press(pads, win, st, name);
    }
    focus_id(st).as_deref() == Some(want)
}

#[test]
fn a_guests_start_opens_the_seat_menu_with_no_host_command() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    st.borrow_mut().child = true;
    press(&pads, &win, &st, "start");
    assert!(win.get_palette_open(), "Start opens a menu");
    let labels = palette_labels(&win);
    assert!(labels.iter().any(|l| l == "Resign") && labels.iter().any(|l| l == "Leave this game") && labels.iter().any(|l| l == "Help (F1)"), "{labels:?}");
    for bad in ["New game", "Load", "Save", "Quit", "Reset", "opponent", "Host", "Join", "Coach", "Analysis", "Tournament", "Who is playing", "Settings"] {
        assert!(!labels.iter().any(|l| l.contains(bad)), "the seat menu holds {bad}: {labels:?}");
    }
    let before = st.borrow().game.history.len();
    kramnik_ui::padnav::press(&win, &st, "b");
    assert!(!win.get_palette_open());
    assert_eq!(st.borrow().game.history.len(), before);
}

#[test]
fn a_guests_d_pad_reaches_resign_and_a_does_what_the_button_does() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    st.borrow_mut().child = true;
    let ids = point_ids(&win, &st, true);
    assert!(ids.iter().any(|i| i == "resign") && ids.iter().any(|i| i == "draw") && ids.iter().any(|i| i == "flip"), "{ids:?}");
    for host_only in ["new", "save", "load"] {
        assert!(!ids.iter().any(|i| i == host_only), "{host_only} is a point for a guest");
    }
    assert!(!ids.iter().any(|i| i.starts_with("tick") || i.starts_with("book")), "analysis rows are the host's");
    assert!(until_framed(&pads, &win, &st, "right", "resign", 60), "the d-pad reached Resign: at {:?}", focus_id(&st));
    press(&pads, &win, &st, "a");
    assert_eq!(st.borrow().dialog, 4, "A on Resign opened the question the button opens");
    assert!(matches!(st.borrow().confirm, Some(Confirm::Resign)));
}

#[test]
fn the_hosts_start_still_opens_the_full_menu() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    press(&pads, &win, &st, "start");
    let labels = palette_labels(&win);
    assert!(labels.iter().any(|l| l == "New game") && labels.iter().any(|l| l == "Save PGN"), "{labels:?}");
    assert!(labels.len() > 20, "the full menu: {} entries", labels.len());
    press(&pads, &win, &st, "b");
    let ids = point_ids(&win, &st, false);
    assert!(ids.iter().any(|i| i == "new") && ids.iter().any(|i| i == "save"), "the host has the host's buttons");
}

#[test]
fn a_joined_players_seat_menu_leaves_the_table() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    st.borrow_mut().start_joining("Guest", "127.0.0.1", 9, "");
    assert!(st.borrow().pad_is_guest("p1"));
    press(&pads, &win, &st, "start");
    let labels = palette_labels(&win);
    let at = labels.iter().position(|l| l == "Leave this game").expect("Leave this game");
    while (win.get_palette_selected() as usize) < at { press(&pads, &win, &st, "down"); }
    press(&pads, &win, &st, "a");
    assert!(st.borrow().net.is_none(), "this guest's connection ended");
    assert!(!st.borrow().pad_is_guest("p1"), "and the window is its own again");
}

#[test]
fn the_mentors_opening_comment_has_a_switch_reached_by_alt_letter_and_pad() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = pad();
    let (win, st) = window(&pads);
    {
        let mut a = st.borrow_mut();
        let mut map = std::collections::HashMap::new();
        map.insert("e4".to_string(), kramnik::cmbook::Comment { eco: "B00".into(), name: "King's Pawn".into(), text: "Takes the centre.".into(), squares: vec![], arrows: vec![] });
        a.mentor.set(map);
        a.mode_sel = 1;
        a.start_fresh();
        a.two_players = false;
        a.multiplayer_aids_back();
        assert!(a.aids.mentor_comment, "on in a game of one player, as before");
        assert!(a.play_token("e2e4"));
    }
    refresh(&win, &st);
    assert!(win.get_mentor_on(), "the comment shows");
    assert!(st.borrow().mentor_html(1).contains("Takes the centre."));
    let coach = st.borrow().menu_of_letter("c").expect("the Coach menu has Alt+C");
    let alt = String::from(char::from(Key::Alt));
    win.window().dispatch_event(WindowEvent::KeyPressed { text: alt.as_str().into() });
    win.window().dispatch_event(WindowEvent::KeyPressed { text: "c".into() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: "c".into() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: alt.as_str().into() });
    assert_eq!(win.get_menu_open_which(), coach as i32, "Alt+C opened the Coach menu");
    let bar = st.borrow().menu_bar();
    let items = bar.iter().filter(|t| t.submenu.is_some()).nth(coach).unwrap().submenu.clone().unwrap();
    let pos = items.iter().position(|n| n.text == "The Mentor's opening comm&ent").expect("the switch is in the Coach menu");
    assert_eq!(items[pos - 1].text, "The &Mentor's squares and arrows on the board", "next to the Mentor's other switch");
    assert_eq!(items[pos].checked, Some(true), "a ticked entry while on");
    let letters: Vec<String> = items.iter().filter(|n| !n.separator).map(|n| iq_common::palette::mnemonic_parts(&n.text).1.to_lowercase()).collect();
    assert_eq!(letters.iter().filter(|l| *l == "e").count(), 1, "E is the only E in the Coach menu: {letters:?}");
    assert!(win.invoke_menu_letter(coach as i32, "e".into()), "the letter runs the entry");
    refresh(&win, &st);
    assert!(!st.borrow().aids.mentor_comment && !win.get_mentor_on(), "switched off, the comment is hidden");
    assert!(st.borrow().mentor_html(1).is_empty());
    press(&pads, &win, &st, "start");
    assert!(win.get_palette_open());
    let labels = palette_labels(&win);
    let want = labels.iter().position(|l| l.contains("Mentor's opening comment")).unwrap_or_else(|| panic!("the switch is in the game menu: {labels:?}"));
    let mut n = 0;
    while win.get_palette_selected() != want as i32 {
        press(&pads, &win, &st, if win.get_palette_selected() < want as i32 { "down" } else { "up" });
        n += 1;
        assert!(n < 400, "the D-pad reaches the switch");
    }
    press(&pads, &win, &st, "a");
    assert!(!win.get_palette_open());
    assert!(st.borrow().aids.mentor_comment && win.get_mentor_on(), "switched on by the pad, the comment shows again");
}
