// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go_ui::together_ui::StartAction;
use go_ui::{Aids, App, MainWindow};
use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::Plan;
use slint::{ComponentHandle, LogicalSize};

type Side = (MainWindow, Rc<RefCell<App>>);

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn home() -> PathBuf {
    static HOME: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    HOME.get_or_init(|| unsafe {
        let h = iq_common::test_support::scratch_home(module_path!());
        std::env::set_var("SGW_SCREENS", "1");
        h
    })
    .clone()
}

thread_local! {
    static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn side(pads: &SharedPads) -> Side {
    home();
    if !INIT.get() {
        i_slint_backend_testing::init_no_event_loop();
        INIT.set(true);
    }
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.pad_source = Box::new(pads.clone());
    }
    (win, st)
}

fn pump(sides: &[&Side], secs: f64, until: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        for s in sides {
            go_ui::tick(&s.0, &s.1);
        }
        if until() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    until()
}

fn own_aids(a: &mut App, tag: &str) -> (PathBuf, Vec<u8>, Aids) {
    let path = home().join(format!("{tag}.toml"));
    let _ = std::fs::remove_file(&path);
    a.cfg = go_ui::settings::Config::load(&path);
    a.cfg.set("ui_state/play", serde_json::json!({"analysis_controls": {"show_children": false, "eval": true, "hints": true, "policy": true, "ownership": true}}));
    a.cfg.save().unwrap();
    a.load_mode_aids();
    a.aids.nums = true;
    a.aids.coords = false;
    let own = a.aids;
    assert_eq!(own, Aids { next: false, dots: true, top: true, policy: true, own: true, nums: true, coords: false });
    (path.clone(), std::fs::read(&path).unwrap(), own)
}

fn board_aids_off(a: &App, coords: bool) {
    assert_eq!(a.aids, Aids { next: false, dots: false, top: false, policy: false, own: false, nums: false, coords }, "every board aid is off");
    assert!(a.aid_names().is_empty(), "no aid to name: {:?}", a.aid_names());
    assert!(!a.aids.wants_engine());
}

fn saved_play_aids(path: &PathBuf) -> serde_json::Value {
    go_ui::settings::Config::load(path).get("ui_state/play").and_then(|v| v.get("analysis_controls")).cloned().unwrap_or_default()
}

fn own_saved() -> serde_json::Value {
    serde_json::json!({"show_children": false, "eval": true, "hints": true, "policy": true, "ownership": true})
}

fn plan(json: &str) -> StartAction {
    StartAction::ApplyPlan(Plan::from_json(json).unwrap())
}

const TWO_AT_ONE_BOARD: &str = r#"{"game":"go","mode":"local","seats":[{"index":0,"kind":"here","device":"padA","screen":0,"name":""},{"index":1,"kind":"here","device":"keyboard","screen":0,"name":""}],"address":"","port":47830,"password":"","name":"","extra":[]}"#;
const VS_COMPUTER: &str = r#"{"game":"go","mode":"local","seats":[{"index":0,"kind":"ai","device":"","screen":0,"name":""},{"index":1,"kind":"here","device":"keyboard","screen":0,"name":""}],"address":"","port":47830,"password":"","name":"","extra":[]}"#;

#[test]
fn two_players_at_one_board_start_with_the_board_aids_off_and_a_game_against_the_computer_has_the_own_ones() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    pads.plug("padA", "Pad one");
    let s = side(&pads);
    let (path, bytes, own) = own_aids(&mut s.1.borrow_mut(), "together");
    s.1.borrow_mut().pump_pads(Instant::now());
    s.1.borrow_mut().run_start_action(plan(TWO_AT_ONE_BOARD));
    go_ui::refresh(&s.0, &s.1);
    {
        let a = s.1.borrow();
        assert!(!a.player(go::sgf::Colour::B).ai && !a.player(go::sgf::Colour::W).ai, "two people at one board");
        board_aids_off(&a, false);
        assert_eq!(a.aids_kept, Some(own), "the player's own choices are kept aside");
        assert_eq!(a.kept_aids(), own);
    }
    assert!(!s.0.get_aid_top() && !s.0.get_aid_dots() && !s.0.get_aid_own() && !s.0.get_aid_policy() && !s.0.get_aid_next() && !s.0.get_show_nums(), "the window draws none");
    assert_eq!(std::fs::read(&path).unwrap(), bytes, "the settings file did not change");
    s.1.borrow_mut().aids.top = true;
    s.1.borrow_mut().set_play_mode(1);
    board_aids_off(&s.1.borrow(), false);
    s.1.borrow_mut().set_play_mode(0);
    board_aids_off(&s.1.borrow(), false);
    assert_eq!(saved_play_aids(&path), own_saved(), "the file still holds the player's own choices");
    s.1.borrow_mut().run_start_action(plan(VS_COMPUTER));
    go_ui::refresh(&s.0, &s.1);
    {
        let a = s.1.borrow();
        assert!(a.player(go::sgf::Colour::B).ai && !a.player(go::sgf::Colour::W).ai);
        assert_eq!(a.aids, own, "a game against the computer has the player's own aids");
        assert_eq!(a.aids_kept, None);
    }
    assert!(s.0.get_aid_top() && s.0.get_show_nums());
    assert_eq!(saved_play_aids(&path), own_saved());
}

#[test]
fn a_network_game_starts_with_the_board_aids_off_for_host_and_guest() {
    let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let pads = SharedPads::new();
    let host = side(&pads);
    let guest = side(&pads);
    let (hp, hbytes, hown) = own_aids(&mut host.1.borrow_mut(), "host");
    let (gp, gbytes, gown) = own_aids(&mut guest.1.borrow_mut(), "guest");
    guest.1.borrow_mut().aids.coords = true;
    let gown = Aids { coords: true, ..gown };
    let port = host.1.borrow_mut().net_host("Ann", 0, "B", "", "127.0.0.1").unwrap();
    guest.1.borrow_mut().net_join("Bo", "127.0.0.1", port, "").unwrap();
    assert!(pump(&[&host, &guest], 10.0, || host.1.borrow().net_in_game() && guest.1.borrow().net_in_game()), "both sides are in the game");
    board_aids_off(&host.1.borrow(), false);
    board_aids_off(&guest.1.borrow(), true);
    assert_eq!(host.1.borrow().aids_kept, Some(hown));
    assert_eq!(guest.1.borrow().aids_kept, Some(gown));
    assert_eq!(std::fs::read(&hp).unwrap(), hbytes, "the host's settings file did not change");
    assert_eq!(std::fs::read(&gp).unwrap(), gbytes, "the guest's settings file did not change");
    host.1.borrow_mut().aids.own = true;
    host.1.borrow_mut().net_start(go::sgf::Colour::W);
    assert!(pump(&[&host, &guest], 5.0, || guest.1.borrow().net.as_ref().is_some_and(|n| n.colour == Some(go::sgf::Colour::B))), "the next game at the guest");
    board_aids_off(&host.1.borrow(), false);
    board_aids_off(&guest.1.borrow(), true);
    assert_eq!(saved_play_aids(&hp), own_saved());
    host.1.borrow_mut().net_leave();
    assert_eq!(host.1.borrow().aids, hown, "the host's own aids are back");
    guest.1.borrow_mut().net_leave();
    guest.1.borrow_mut().new_game(9, "6.5", 0, "japanese").unwrap();
    assert_eq!(guest.1.borrow().aids, gown, "the guest's own aids are back");
    assert_eq!(std::fs::read(&hp).unwrap(), hbytes, "the host's settings file never changed");
    assert_eq!(saved_play_aids(&gp), own_saved(), "the guest's settings file holds the guest's own choices");
}
