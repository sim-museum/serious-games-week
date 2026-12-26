// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use kramnik::{Color, Mode, Over};
use kramnik_ui::clock::Control;
use kramnik_ui::{App, MainWindow, pump_ui, refresh};
use slint::{ComponentHandle, LogicalSize, Model};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

thread_local! {
    static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

struct Side {
    win: MainWindow,
    st: Rc<RefCell<App>>,
}

fn own_home() {
    let h = std::env::temp_dir().join(format!("kramnik_ui_multiplayer_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    let _ = std::fs::remove_file(h.join(".config/sgw/lobby_kramnikchess.json"));
}

fn side(pads: &SharedPads, preset: usize) -> Side {
    own_home();
    if !INIT.get() {
        i_slint_backend_testing::init_no_event_loop();
        INIT.set(true);
    }
    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("mp"));
        a.pad_source = Box::new(pads.clone());
        a.preset = preset;
        a.aids.on = [false; 8];
        a.aids.coach = false;
        a.aids.overlay.clear();
        a.aids.cues.clear();
        a.aids.pawn_hints = false;
        a.aids.mentor_board = false;
    }
    Side { win, st }
}

fn pump_until(sides: &[&Side], secs: u64, what: &str, mut cond: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !cond() {
        assert!(Instant::now() < end, "timed out waiting for {what}");
        for s in sides {
            pump_ui(&s.win, &s.st);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn connected(s: &Side) -> bool {
    let a = s.st.borrow();
    a.game.mode == Mode::Net && a.net.as_ref().is_some_and(|n| n.connected && n.room.is_none())
}

fn both_ready(host: &Side, guest: &Side) {
    pump_until(&[host, guest], 10, "the guest in the host's waiting room", || guest.st.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_some()));
    host.st.borrow_mut().room_ready();
    guest.st.borrow_mut().room_ready();
}

fn table(host_preset: usize, guest_preset: usize) -> (Side, Side) {
    let pads = SharedPads::new();
    let (host, guest) = (side(&pads, host_preset), side(&pads, guest_preset));
    assert!(host.st.borrow_mut().start_hosting("Ann", 0, Color::W, "", Some("127.0.0.1")));
    let port = host.st.borrow().net_port();
    guest.st.borrow_mut().start_joining("Bo", "127.0.0.1", port, "");
    both_ready(&host, &guest);
    pump_until(&[&host, &guest], 10, "the game to start on both boards", || connected(&host) && connected(&guest));
    (host, guest)
}

fn mv(s: &Side, a: &str, b: &str) {
    assert!(s.st.borrow_mut().play_token(&format!("{a}{b}")), "{a}{b} is legal");
}

fn left(s: &Side, c: usize) -> f64 {
    let a = s.st.borrow();
    a.clock.remaining(c, a.now_ms()).unwrap()
}

#[test]
fn the_network_clock_starts_runs_for_the_mover_and_both_agree() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (host, guest) = table(2, 0);
    for s in [&host, &guest] {
        let a = s.st.borrow();
        assert_eq!(a.clock.control, Control::Fischer(5, 3), "both clocks have the host's control");
        assert_eq!(a.clock.running(), Some(0), "White's time runs from the start, as in single play");
    }
    assert!(host.win.get_timed() && guest.win.get_timed(), "both windows show the clock");
    std::thread::sleep(Duration::from_millis(300));
    mv(&host, "e2", "e4");
    pump_until(&[&host, &guest], 5, "e4 at the guest", || guest.st.borrow().game.history.len() == 1);
    for s in [&host, &guest] {
        assert_eq!(s.st.borrow().clock.running(), Some(1), "Black's time runs on both boards");
    }
    let (hw, gw) = (left(&host, 0), left(&guest, 0));
    assert!((hw - gw).abs() < 50.0, "White's time agrees: host {hw}, guest {gw}");
    assert!(hw < 300_000.0 + 3000.0 - 250.0 && hw > 300_000.0, "White used about 0.3 s and got 3 s: {hw}");
    std::thread::sleep(Duration::from_millis(200));
    mv(&guest, "e7", "e5");
    pump_until(&[&host, &guest], 5, "e5 at the host", || host.st.borrow().game.history.len() == 2);
    let (hb, gb) = (left(&host, 1), left(&guest, 1));
    assert!((hb - gb).abs() < 50.0, "Black's time agrees: host {hb}, guest {gb}");
    assert_eq!(host.st.borrow().clock.running(), Some(0));
    assert!(guest.st.borrow().net.as_ref().unwrap().link.sent().iter().any(|l| l.contains("\"t\": \"move\"") && l.contains("\"clock\": ")), "the move carries the mover's clock");
    assert!(host.st.borrow().net.as_ref().unwrap().link.sent().iter().any(|l| l.contains("\"t\": \"start\"") && l.contains("\"clock\": [\"fischer\", 5, 3]")), "the start message carries the control");
    host.st.borrow_mut().leave_network();
    guest.st.borrow_mut().leave_network();
}

#[test]
fn a_timeout_is_decided_by_the_window_that_ran_out_and_told_to_the_other() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (host, guest) = table(4, 0);
    mv(&host, "e2", "e4");
    pump_until(&[&host, &guest], 5, "e4 at the guest", || guest.st.borrow().game.history.len() == 1);
    {
        let mut a = host.st.borrow_mut();
        let now = a.now_ms();
        a.clock.set_left(1, 5.0, now);
    }
    std::thread::sleep(Duration::from_millis(30));
    host.st.borrow_mut().tick();
    assert!(host.st.borrow().game.over.is_none(), "the host's copy of Black's clock does not end the game");
    {
        let mut a = guest.st.borrow_mut();
        let now = a.now_ms();
        a.clock.set_left(1, 5.0, now);
    }
    std::thread::sleep(Duration::from_millis(30));
    guest.st.borrow_mut().tick();
    assert_eq!(guest.st.borrow().game.over, Some(Over::Time { winner: Color::W }));
    pump_until(&[&host, &guest], 5, "the timeout at the host", || host.st.borrow().game.over.is_some());
    assert_eq!(host.st.borrow().game.over, Some(Over::Time { winner: Color::W }), "both boards: Black lost on time");
    assert_eq!(host.st.borrow().clock.running(), None);
    assert!(host.win.get_status_head().contains("Black ran out of time"), "{}", host.win.get_status_head());
    host.st.borrow_mut().leave_network();
    guest.st.borrow_mut().leave_network();
}

fn peer_ids(s: &Side) -> std::collections::BTreeSet<String> {
    s.st.borrow().net.as_ref().and_then(|n| n.peer_aids.clone()).unwrap_or_default().into_iter().collect()
}

fn ids(v: &[&str]) -> std::collections::BTreeSet<String> {
    v.iter().map(|s| s.to_string()).collect()
}

const OWN_BOOK: &str = "Your aids (only you see them): opening book";

#[test]
fn each_player_has_own_aids_and_nobody_sees_the_others() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (host, guest) = table(0, 0);
    pump_until(&[&host, &guest], 5, "the own lists", || guest.win.get_aids_line().as_str() == OWN_BOOK && host.win.get_aids_line().as_str() == OWN_BOOK);
    host.st.borrow_mut().set_aid("eval", true);
    host.st.borrow_mut().set_aid("moves", true);
    refresh(&host.win, &host.st);
    {
        let a = host.st.borrow();
        assert!(a.aids.allowed && a.aid("eval"), "the aid works at a network table");
        assert!(a.coach_on(), "the coach's aids are allowed too");
    }
    pump_until(&[&host, &guest], 5, "White's aids told to the guest", || peer_ids(&guest) == ids(&["moves", "book", "eval"]));
    refresh(&guest.win, &guest.st);
    assert_eq!(guest.win.get_aids_line().as_str(), OWN_BOOK, "the guest's line says nothing of White's");
    assert_eq!(host.win.get_aids_line().as_str(), "Your aids (only you see them): suggested moves, opening book, evaluation");
    assert!(!guest.st.borrow().aid("eval") && !guest.st.borrow().aid("moves"), "the guest's own aids are untouched");
    guest.st.borrow_mut().aids.cues = vec!["capture".into()];
    guest.st.borrow_mut().set_coach(true);
    pump_until(&[&host, &guest], 5, "Black's aids told to the host", || peer_ids(&host) == ids(&["book", "coach", "cues"]));
    assert_eq!(host.win.get_aids_line().as_str(), "Your aids (only you see them): suggested moves, opening book, evaluation");
    host.st.borrow_mut().set_aid("eval", false);
    host.st.borrow_mut().set_aid("moves", false);
    pump_until(&[&host, &guest], 5, "White's aids off told to the guest", || peer_ids(&guest) == ids(&["book"]));
    assert_eq!(guest.win.get_aids_line().as_str(), "Your aids (only you see them): opening book, coach, move hints");
    guest.st.borrow_mut().aids.visible = false;
    guest.win.invoke_aids_line_clicked();
    assert!(guest.st.borrow().aids.visible);
    assert!(guest.st.borrow().note.contains("show on your screen only"), "{}", guest.st.borrow().note);
    host.st.borrow_mut().leave_network();
    guest.st.borrow_mut().leave_network();
}

#[test]
fn each_player_sees_their_own_colour_at_the_bottom_and_flip_still_works() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (host, guest) = table(0, 0);
    assert_eq!(host.st.borrow().orient, Color::W);
    assert_eq!(guest.st.borrow().orient, Color::B);
    assert_eq!(guest.win.get_ranks().iter().next().map(|s| s.to_string()).as_deref(), Some("1"), "Black's board has rank 1 at the top");
    guest.win.invoke_flip();
    refresh(&guest.win, &guest.st);
    assert_eq!(guest.st.borrow().orient, Color::W, "Flip still turns the board");
    host.st.borrow_mut().new_game();
    pump_until(&[&host, &guest], 5, "the next game at the guest", || guest.st.borrow().game.human == Color::W);
    assert_eq!(host.st.borrow().orient, Color::B);
    assert_eq!(guest.st.borrow().orient, Color::W);
    host.st.borrow_mut().leave_network();
    guest.st.borrow_mut().leave_network();
}

fn couch_plan() -> Plan {
    let json = r#"{"game":"kramnikchess","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann"},{"index":1,"kind":"here","device":"gilrs:1","screen":1,"name":"Bo"}],"address":"","port":47810,"password":"","name":"","extra":[]}"#;
    Plan::from_json(json).unwrap()
}

#[test]
fn couch_windows_share_the_clock_and_list_each_others_aids() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("gilrs:1", "Pad two");
    let (host, copy) = (side(&pads, 1), side(&pads, 0));
    host.st.borrow_mut().apply_plan(&couch_plan());
    let (seat, h, port, token) = host.st.borrow().started_players[0].clone();
    let env = iq_sgwplay::local::copy_env(&seat, &h, port, &token);
    let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
    let role = iq_sgwplay::local::child_role_with(&get, 47810).unwrap();
    assert!(copy.st.borrow_mut().start_child_role(Some(role)));
    pump_until(&[&host, &copy], 10, "both couch windows in the game", || connected(&host) && connected(&copy));
    for (s, colour) in [(&host, Color::W), (&copy, Color::B)] {
        let a = s.st.borrow();
        assert_eq!(a.orient, colour, "each window shows its own colour at the bottom");
        assert_eq!(a.clock.control, Control::Fischer(10, 3), "the host window's Time box");
        assert_eq!(a.clock.running(), Some(0));
    }
    copy.st.borrow_mut().set_aid("threat", true);
    pump_until(&[&host, &copy], 5, "Black's aid told to White's window", || peer_ids(&host).contains("threat"));
    refresh(&host.win, &host.st);
    assert_eq!(host.win.get_aids_line().as_str(), OWN_BOOK, "PO 12-17: White's window says nothing of Black's aids");
    assert!(!host.st.borrow().aid("threat"), "White's window keeps its own aids");
    host.st.borrow_mut().leave_network();
    copy.st.borrow_mut().leave_network();
}

#[test]
fn share_one_screen_says_both_players_see_an_aid() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("padA", "Pad one");
    let s = side(&pads, 0);
    let json = r#"{"game":"kramnikchess","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":""},{"index":1,"kind":"here","device":"padA","screen":0,"name":""}],"address":"","port":47810,"password":"","name":"","extra":[]}"#;
    s.st.borrow_mut().apply_plan(&Plan::from_json(json).unwrap());
    refresh(&s.win, &s.st);
    assert_eq!(s.win.get_aids_line().as_str(), "Aids on, seen by both players (one screen): opening book");
    s.st.borrow_mut().set_aid("eval", true);
    refresh(&s.win, &s.st);
    let note = s.st.borrow().note.clone();
    assert!(note.starts_with("You share one screen: both players see the evaluation."), "{note}");
    assert_eq!(s.win.get_aids_line().as_str(), "Aids on, seen by both players (one screen): opening book, evaluation");
}

const AID_KEYS: [&str; 9] = ["aids", "coach", "overlay", "cues", "pawn_hints", "mentor_board", "mentor_comment", "cue_other", "blunder_alert"];

fn aid_lines(text: &str) -> Vec<String> {
    text.lines().filter(|l| AID_KEYS.iter().any(|k| l.starts_with(&format!("{k} = ")))).map(String::from).collect()
}

fn mentor_book(s: &Side) {
    let mut map = std::collections::HashMap::new();
    map.insert("e4".to_string(), kramnik::cmbook::Comment { eco: "B00".into(), name: "King's Pawn".into(), text: "Takes the centre.".into(), squares: vec![36, 27], arrows: vec![(36, 27)] });
    s.st.borrow_mut().mentor.set(map);
}

fn saved_aids(s: &Side, tag: &str, mentor_comment: bool) -> (std::path::PathBuf, Vec<u8>) {
    let dir = common::temp_dir(tag);
    let path = dir.join("sgw").join("kramnik.toml");
    let mut a = s.st.borrow_mut();
    a.use_settings_file(path.clone(), &dir.join("no-such.conf"));
    a.aids.on = [true; 8];
    a.aids.coach = true;
    a.aids.overlay = "coverage".into();
    a.aids.cues = vec!["capture".into(), "pin".into()];
    a.aids.pawn_hints = true;
    a.aids.mentor_board = true;
    a.aids.mentor_comment = mentor_comment;
    a.aids.cue_other = true;
    a.show_targets = true;
    a.aids.blunder_alert = true;
    a.save_settings();
    let bytes = std::fs::read(&path).unwrap();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let want = if mentor_comment { AID_KEYS.len() - 1 } else { AID_KEYS.len() };
    assert_eq!(aid_lines(&text).len(), want, "every aid key is in the file (the Mentor's comment only when off): {text}");
    assert_eq!(text.contains("mentor_comment = false\n"), !mentor_comment);
    assert!(text.contains("coach = true\n"));
    (path, bytes)
}

fn book_only(s: &Side) {
    nothing_on_the_board(s, false);
    let a = s.st.borrow();
    assert_eq!(a.my_aid_names(), vec!["opening book".to_string()], "only the opening book is on");
    let c = a.aids.choices();
    assert_eq!(c, kramnik_ui::aids::AidChoices::multiplayer(), "every aid off but the book, the hidden ones too (cue for the other side, blunder alert)");
    assert!(a.aid("book") && !a.aid("bookboard"), "Opening book on, Book on board off");
    assert!(!a.aids.mentor_comment, "the Mentor's opening comment is off");
}

fn cell_marks(c: &kramnik_ui::Cell, moved: bool) -> Vec<&'static str> {
    let mut v = vec![];
    for (on, what) in [
        (c.heat != 0.0, "control map"),
        (c.zone != 0, "zone"),
        (c.book != 0, "book ring"),
        (c.bookto != 0, "book target"),
        (c.cand != 0, "suggested move"),
        (c.faded, "faint pawn"),
        (c.kind != 0, "piece target"),
        (c.sel, "selection"),
        (c.last && !moved, "last move"),
    ] {
        if on {
            v.push(what);
        }
    }
    v
}

fn nothing_on_the_board(s: &Side, moved: bool) {
    refresh(&s.win, &s.st);
    let cells = s.win.get_cells();
    let marked: Vec<(usize, Vec<&str>)> = (0..cells.row_count()).map(|i| (i, cell_marks(&cells.row_data(i).unwrap(), moved))).filter(|(_, m)| !m.is_empty()).collect();
    assert!(marked.is_empty(), "nothing marked on the board: {marked:?}");
    assert_eq!(s.win.get_arrows().row_count(), 0, "no arrow on the board");
    assert!(!s.st.borrow().show_targets, "\"Show where a piece can go\" is off");
    let d = s.st.borrow().decor();
    assert!(d.heat.is_empty() && d.zones.is_empty() && d.cands.is_empty() && d.book.is_empty() && d.book_to.is_empty() && d.faded.is_empty() && d.arrows.is_empty(), "no board marks at all");
}

fn own_aids_draw(s: &Side) {
    refresh(&s.win, &s.st);
    let cells = s.win.get_cells();
    assert!((0..cells.row_count()).any(|i| cells.row_data(i).unwrap().zone != 0), "the coverage zones show in a game of one player");
}

fn file_unchanged(s: &Side, path: &std::path::Path, before: &[u8], strict: bool) {
    s.st.borrow_mut().save_settings();
    let now_b = std::fs::read(path).unwrap();
    let (now, before_t) = (String::from_utf8_lossy(&now_b).into_owned(), String::from_utf8_lossy(before).into_owned());
    assert_eq!(aid_lines(&now).join("\n").as_bytes(), aid_lines(&before_t).join("\n").as_bytes(), "the aid and coach values");
    if strict {
        assert_eq!(now_b, before, "the settings file, byte for byte");
    }
    let rest = |t: &str| t.lines().filter(|l| !l.starts_with("mode = ") && !l.starts_with("side = ")).map(String::from).collect::<Vec<_>>();
    assert_eq!(rest(&now), rest(&before_t), "the rest of the settings file");
}

#[test]
fn a_network_game_starts_with_only_the_opening_book_for_host_and_guest_and_the_saved_choices_stay() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    let (host, guest) = (side(&pads, 0), side(&pads, 0));
    for s in [&host, &guest] {
        s.st.borrow_mut().mode_sel = 0;
    }
    let (hp, hbytes) = saved_aids(&host, "mp_host", true);
    let (gp, gbytes) = saved_aids(&guest, "mp_guest", false);
    let (hown, gown) = (host.st.borrow().aids.choices(), guest.st.borrow().aids.choices());
    assert!(hown.mentor_comment && !gown.mentor_comment);
    assert!(!host.st.borrow().my_aid_names().is_empty());
    assert!(host.st.borrow_mut().start_hosting("Ann", 0, Color::W, "", Some("127.0.0.1")));
    let port = host.st.borrow().net_port();
    guest.st.borrow_mut().start_joining("Bo", "127.0.0.1", port, "");
    both_ready(&host, &guest);
    pump_until(&[&host, &guest], 10, "the game to start on both boards", || connected(&host) && connected(&guest));
    for s in [&host, &guest] {
        book_only(s);
    }
    pump_until(&[&host, &guest], 5, "both lists say the book", || host.win.get_aids_line().as_str() == OWN_BOOK && guest.win.get_aids_line().as_str() == OWN_BOOK);
    file_unchanged(&host, &hp, &hbytes, true);
    file_unchanged(&guest, &gp, &gbytes, true);
    host.st.borrow_mut().set_aid("eval", true);
    host.st.borrow_mut().set_coach(true);
    host.st.borrow_mut().aids.mentor_comment = true;
    pump_until(&[&host, &guest], 5, "White's aids told to the guest", || peer_ids(&guest) == ids(&["book", "eval", "coach"]));
    file_unchanged(&host, &hp, &hbytes, true);
    host.st.borrow_mut().new_game();
    pump_until(&[&host, &guest], 5, "the next game at the guest", || guest.st.borrow().game.human == Color::W);
    book_only(&host);
    book_only(&guest);
    pump_until(&[&host, &guest], 5, "both lists say the book again", || guest.win.get_aids_line().as_str() == OWN_BOOK && host.win.get_aids_line().as_str() == OWN_BOOK && peer_ids(&guest) == ids(&["book"]));
    file_unchanged(&host, &hp, &hbytes, true);
    file_unchanged(&guest, &gp, &gbytes, true);
    host.st.borrow_mut().leave_network();
    guest.st.borrow_mut().leave_network();
    assert_eq!(host.st.borrow().aids.choices(), hown, "the host's own aids are back");
    assert_eq!(guest.st.borrow().aids.choices(), gown, "the guest's own aids are back");
    file_unchanged(&host, &hp, &hbytes, true);
    file_unchanged(&guest, &gp, &gbytes, true);
}

#[test]
fn two_players_from_the_mode_box_start_with_only_the_opening_book_and_a_single_player_game_has_the_saved_ones() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    let s = side(&pads, 0);
    mentor_book(&s);
    s.st.borrow_mut().mode_sel = 1;
    let (path, bytes) = saved_aids(&s, "mp_two", true);
    let own = s.st.borrow().aids.choices();
    assert!(own.mentor_comment);
    s.st.borrow_mut().start_fresh();
    refresh(&s.win, &s.st);
    assert_eq!(s.st.borrow().game.mode, Mode::Human);
    book_only(&s);
    assert_eq!(s.win.get_aids_line().as_str(), "Aids on, seen by both players (one screen): opening book");
    assert!(s.st.borrow_mut().play_token("e2e4"));
    refresh(&s.win, &s.st);
    assert!(s.st.borrow().mentor_html(1).is_empty() && !s.win.get_mentor_on(), "no Mentor's comment at the start of a two-player game");
    nothing_on_the_board(&s, true);
    file_unchanged(&s, &path, &bytes, true);
    s.st.borrow_mut().set_aid("eval", true);
    s.st.borrow_mut().aids.mentor_comment = true;
    refresh(&s.win, &s.st);
    assert!(s.win.get_mentor_on(), "switched on, the comment shows");
    file_unchanged(&s, &path, &bytes, true);
    s.st.borrow_mut().new_game();
    book_only(&s);
    file_unchanged(&s, &path, &bytes, true);
    s.st.borrow_mut().mode_sel = 0;
    s.st.borrow_mut().new_game();
    assert_eq!(s.st.borrow().aids.choices(), own, "the saved aids are back");
    assert!(s.st.borrow().show_targets && s.st.borrow().targets_kept.is_none(), "the player's own \"Show where a piece can go\" is back");
    assert!(s.st.borrow().aids_kept.is_none() && !s.st.borrow().two_players);
    own_aids_draw(&s);
    assert_eq!(s.win.get_aids_line().as_str(), "", "no aids line in a game of one player");
    file_unchanged(&s, &path, &bytes, false);
    s.st.borrow_mut().mode_sel = 1;
    s.st.borrow_mut().new_game();
    book_only(&s);
    assert!(s.st.borrow_mut().load_pgn_text("1. e4 e5 *").is_none());
    assert_eq!(s.st.borrow().aids.choices(), own, "a loaded game has the saved aids");
    file_unchanged(&s, &path, &bytes, true);
}

#[test]
fn two_players_at_one_board_start_with_only_the_opening_book_and_a_single_player_game_has_the_saved_ones() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("padA", "Pad one");
    let s = side(&pads, 0);
    let (path, bytes) = saved_aids(&s, "mp_shared", false);
    let own = s.st.borrow().aids.choices();
    s.st.borrow_mut().mode_sel = 0;
    s.st.borrow_mut().start_fresh();
    assert_eq!(s.st.borrow().aids.choices(), own, "the saved aids");
    assert!(s.st.borrow().aids_kept.is_none());
    let json = r#"{"game":"kramnikchess","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":""},{"index":1,"kind":"here","device":"padA","screen":0,"name":""}],"address":"","port":47810,"password":"","name":"","extra":[]}"#;
    s.st.borrow_mut().apply_plan(&Plan::from_json(json).unwrap());
    refresh(&s.win, &s.st);
    assert_eq!(s.st.borrow().game.mode, Mode::Human);
    book_only(&s);
    assert_eq!(s.win.get_aids_line().as_str(), "Aids on, seen by both players (one screen): opening book");
    file_unchanged(&s, &path, &bytes, false);
    s.st.borrow_mut().set_aid("eval", true);
    refresh(&s.win, &s.st);
    assert_eq!(s.win.get_aids_line().as_str(), "Aids on, seen by both players (one screen): opening book, evaluation");
    file_unchanged(&s, &path, &bytes, false);
    s.st.borrow_mut().new_game();
    book_only(&s);
    s.st.borrow_mut().mode_sel = 0;
    s.st.borrow_mut().new_game();
    assert_eq!(s.st.borrow().aids.choices(), own, "the saved aids are back");
    assert!(s.st.borrow().show_targets && s.st.borrow().targets_kept.is_none(), "the player's own \"Show where a piece can go\" is back");
    assert!(s.st.borrow().aids_kept.is_none());
    file_unchanged(&s, &path, &bytes, false);
}

#[test]
fn a_settings_file_without_the_mentor_comment_key_reads_as_on() {
    let dir = common::temp_dir("mp_mentor_key");
    let path = dir.join("kramnik.toml");
    std::fs::write(&path, "coach = false\nmentor_board = true\n").unwrap();
    let mut a = App::new();
    a.use_settings_file(path.clone(), &dir.join("no-such.conf"));
    assert!(a.aids.mentor_comment, "no key: on");
    assert!(!a.aids.coach, "the coach value as the file has it");
    std::fs::write(&path, "mentor_comment = false\n").unwrap();
    let mut b = App::new();
    b.use_settings_file(path, &dir.join("no-such.conf"));
    assert!(!b.aids.mentor_comment, "the player's own choice: off");
}

#[test]
fn the_guests_boxes_show_the_hosts_time_and_colours_locked() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (host, guest) = table(2, 0);
    guest.st.borrow_mut().side_sel = 0;
    for s in [&host, &guest] { pump_ui(&s.win, &s.st); }
    assert_eq!(guest.win.get_preset(), 2, "the guest's Time box shows the host's time");
    assert!(guest.win.get_time_locked() && !host.win.get_time_locked(), "only the guest's Time box is locked");
    assert!(guest.win.get_setup_locked());
    assert_eq!(guest.win.get_side_index(), 1, "the guest plays Black (the host chose White)");
    assert_eq!(host.win.get_side_index(), 0);
    assert!(guest.win.get_status_note().contains("set by the host"), "{}", guest.win.get_status_note());
    host.st.borrow_mut().leave_network();
    guest.st.borrow_mut().leave_network();
}
