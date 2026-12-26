// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use iq_sgwplay::pads::SharedPads;
use kramnik::{Color, Mode};
use kramnik_ui::clock::{Control, HANDICAP, PRESETS};
use kramnik_ui::settings::Settings;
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
    let h = std::env::temp_dir().join(format!("kramnik_ui_time_handicap_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe { iq_common::test_support::isolate_home(&h) };
    let _ = std::fs::remove_file(h.join(".config/sgw/lobby_kramnikchess.json"));
}

fn side(pads: &SharedPads, preset: usize, hc: [u32; 4]) -> Side {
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
        a.set_data_dir(&common::temp_dir("hc"));
        a.pad_source = Box::new(pads.clone());
        a.preset = preset;
        a.handicap = hc;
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

const TEN_THREE_V_THREE: [Control; 2] = [Control::Fischer(10, 3), Control::Fischer(3, 0)];

#[test]
fn the_handicap_is_saved_and_read_back() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    own_home();
    let mut a = App::new();
    let mut s = Settings::new();
    s.set_int("timecontrol", HANDICAP as i64);
    s.set_str("time_handicap", "10,3,3,0");
    a.apply_settings(&s);
    assert_eq!(a.preset, HANDICAP);
    assert_eq!(a.table_sides(), TEN_THREE_V_THREE);
    let back = a.collect_settings();
    assert_eq!(back.int("timecontrol"), Some(HANDICAP as i64));
    assert_eq!(back.str("time_handicap"), Some("10,3,3,0"));
    let mut b = App::new();
    let mut old = Settings::new();
    old.set_int("timecontrol", 2);
    b.apply_settings(&old);
    assert_eq!(b.table_sides(), [PRESETS[2].1; 2]);
    assert_eq!(b.handicap, [10, 3, 5, 3], "the default handicap");
    let mut c = App::new();
    let mut bad = Settings::new();
    bad.set_str("time_handicap", "0,99,500,1");
    bad.set_int("timecontrol", HANDICAP as i64 + 1);
    c.apply_settings(&bad);
    assert_eq!(c.handicap, [1, 60, 180, 1]);
    assert_ne!(c.preset, HANDICAP + 1, "an unknown Time box entry is not taken");
    let mut d = App::new();
    let mut short = Settings::new();
    short.set_str("time_handicap", "7,2");
    d.apply_settings(&short);
    assert_eq!(d.handicap, [10, 3, 5, 3], "a broken value keeps the default");
}

#[test]
fn the_dialog_sets_the_handicap_and_the_game_runs_on_it() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    let s = side(&pads, 1, [10, 3, 5, 3]);
    refresh(&s.win, &s.st);
    let presets = s.win.get_presets();
    assert_eq!(presets.row_count(), PRESETS.len() + 1);
    assert_eq!(presets.row_data(HANDICAP).unwrap().as_str(), "Time handicap: White 10 min + 3 s, Black 5 min + 3 s");
    s.win.invoke_preset_picked(HANDICAP as i32);
    assert_eq!(s.st.borrow().dialog, 9, "the time handicap dialog");
    s.win.invoke_dialog_cancel();
    assert_eq!((s.st.borrow().dialog, s.st.borrow().preset), (0, 1));
    s.win.invoke_preset_picked(HANDICAP as i32);
    assert_eq!((s.win.get_hc_w_min(), s.win.get_hc_w_inc(), s.win.get_hc_b_min(), s.win.get_hc_b_inc()), (10, 3, 5, 3));
    s.win.set_hc_b_min(3);
    s.win.set_hc_b_inc(0);
    s.win.invoke_dialog_ok();
    pump_ui(&s.win, &s.st);
    assert_eq!(s.st.borrow().preset, HANDICAP);
    assert_eq!(s.st.borrow().handicap, [10, 3, 3, 0]);
    assert_eq!(s.win.get_preset(), HANDICAP as i32);
    assert_eq!(s.win.get_presets().row_data(HANDICAP).unwrap().as_str(), "Time handicap: White 10 min + 3 s, Black 3 min + 0 s");
    s.win.invoke_handicap_edit();
    assert_eq!((s.st.borrow().dialog, s.win.get_hc_b_min()), (9, 3));
    s.win.invoke_dialog_cancel();
    assert_eq!(s.st.borrow().preset, HANDICAP);
    {
        let mut a = s.st.borrow_mut();
        a.mode_sel = 1;
        a.new_game();
    }
    refresh(&s.win, &s.st);
    {
        let a = s.st.borrow();
        assert_eq!(a.clock.sides, TEN_THREE_V_THREE);
        let now = a.now_ms();
        assert!((a.clock.remaining(1, now).unwrap() - 180_000.0).abs() < 1.0, "Black starts on 3 minutes");
        assert!(a.clock.remaining(0, now).unwrap() > 595_000.0, "White on 10 minutes");
    }
    assert!(s.win.get_clock_hc());
    assert_eq!(s.win.get_clock_note_w().as_str(), "White: 10 min + 3 s");
    assert_eq!(s.win.get_clock_note_b().as_str(), "Black: 3 min + 0 s");
    assert!(s.st.borrow_mut().play_token("e2e4"));
    assert!(s.st.borrow_mut().play_token("e7e5"));
    {
        let a = s.st.borrow();
        let now = a.now_ms();
        assert!(a.clock.remaining(0, now).unwrap() > 600_000.0, "White got its 3 seconds");
        assert!(a.clock.remaining(1, now).unwrap() <= 180_000.0, "Black gets nothing a move");
    }
    let pgn = s.st.borrow().save_pgn_text();
    assert!(pgn.contains("[WhiteTimeControl \"600+3\"]") && pgn.contains("[BlackTimeControl \"180+0\"]"), "{pgn}");
    assert!(pgn.contains("Time handicap: White 10 minutes + 3 seconds a move, Black 3 minutes + 0 seconds a move."), "{pgn}");
    let (g, err) = kramnik::load_pgn(&pgn, None);
    assert!(err.is_none() && g.history.len() == 2, "the saved game loads: {err:?}");
    let back = s.st.borrow().collect_settings();
    assert_eq!((back.int("timecontrol"), back.str("time_handicap")), (Some(HANDICAP as i64), Some("10,3,3,0")));
    {
        let mut a = s.st.borrow_mut();
        a.preset = 1;
        a.new_game();
    }
    refresh(&s.win, &s.st);
    assert!(!s.win.get_clock_hc() && s.win.get_clock_note_w().is_empty());
    assert!(!s.st.borrow().save_pgn_text().contains("TimeControl"), "no handicap tags without a handicap");
    s.st.borrow_mut().close_down();
}

#[test]
fn the_guest_plays_on_the_hosts_handicap() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    let (host, guest) = (side(&pads, HANDICAP, [10, 3, 3, 0]), side(&pads, 0, [20, 0, 20, 0]));
    assert!(host.st.borrow_mut().start_hosting("Ann", 0, Color::W, "", Some("127.0.0.1")));
    let port = host.st.borrow().net_port();
    guest.st.borrow_mut().start_joining("Bo", "127.0.0.1", port, "");
    pump_until(&[&host, &guest], 10, "the guest in the host's waiting room", || {
        guest.st.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_some() && n.control_b.is_some())
    });
    let room = guest.st.borrow().room_view().map(|r| r.settings.clone()).unwrap_or_default();
    assert!(room.contains("Time handicap: White 10 minutes + 3 seconds a move, Black 3 minutes + 0 seconds a move"), "{room}");
    host.st.borrow_mut().room_ready();
    guest.st.borrow_mut().room_ready();
    pump_until(&[&host, &guest], 10, "the game to start on both boards", || connected(&host) && connected(&guest));
    for s in [&host, &guest] {
        refresh(&s.win, &s.st);
        assert_eq!(s.st.borrow().clock.sides, TEN_THREE_V_THREE, "both clocks on the host's handicap");
        assert_eq!(s.win.get_clock_note_b().as_str(), "Black: 3 min + 0 s");
    }
    assert_eq!(guest.win.get_preset(), HANDICAP as i32, "the guest's Time box shows the host's handicap");
    assert!(guest.win.get_time_locked());
    assert_eq!(guest.win.get_presets().row_data(HANDICAP).unwrap().as_str(), "Time handicap: White 10 min + 3 s, Black 3 min + 0 s");
    host.st.borrow_mut().preset = 2;
    host.st.borrow_mut().net_new_game();
    pump_until(&[&host, &guest], 10, "the next game on equal time", || {
        guest.st.borrow().clock.sides == [Control::Fischer(5, 3); 2] && guest.st.borrow().game.history.is_empty()
    });
    assert!(guest.st.borrow().net.as_ref().unwrap().control_b.is_none());
    host.st.borrow_mut().leave_network();
    guest.st.borrow_mut().leave_network();
}
