// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::config::{Config, HUMAN_WEAKEST_KYU};
use go::sgf::Colour;
use go_ui::together_ui::StartAction;
use go_ui::{App, MainWindow};
use iq_sgwplay::seats::Plan;
use slint::{ComponentHandle, LogicalSize, Model};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Mutex;
use std::time::{Duration, Instant};

static SERIAL: Mutex<()> = Mutex::new(());

fn home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home("go_ui_single_default");
    });
}

fn setup() -> (MainWindow, Rc<RefCell<App>>) {
    home();
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    (win, st)
}

fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("go_ui_single_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn row(win: &MainWindow, label: &str) -> i32 {
    let rows = win.get_form_rows();
    (0..rows.row_count()).find(|&i| rows.row_data(i).unwrap().label.as_str().starts_with(label)).unwrap_or_else(|| panic!("form row {label}")) as i32
}

fn text(win: &MainWindow, label: &str) -> String {
    win.get_form_rows().row_data(row(win, label) as usize).unwrap().text.to_string()
}

fn kyu(c: &Config) -> f64 {
    c.ai("ai:human").get("human_kyu_rank").and_then(|v| v.as_f64()).unwrap()
}

const AGAINST_THE_COMPUTER: &str = r#"{"game":"go","mode":"local","seats":[{"index":0,"kind":"ai","device":"","screen":0,"name":""},{"index":1,"kind":"here","device":"keyboard","screen":0,"name":""}],"address":"","port":47830,"password":"","name":"","extra":[]}"#;
const TWO_AT_ONE_BOARD: &str = r#"{"game":"go","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":""},{"index":1,"kind":"here","device":"padA","screen":0,"name":""}],"address":"","port":47830,"password":"","name":"","extra":[]}"#;

#[test]
fn the_settings_default_to_a_gentle_seven_by_seven() {
    let c = Config::defaults();
    assert_eq!(c.s("single/size", ""), "7");
    assert_eq!(c.f("single/komi", 0.0), 7.5);
    assert_eq!(c.f("single/handicap", -1.0), 0.0);
    assert!(c.b("single/teaching", false));
    assert_eq!(c.s("single/ai", ""), "ai:human");
    assert_eq!(kyu(&c), HUMAN_WEAKEST_KYU as f64);
    assert_eq!(go::ai::ai_rank_estimation("ai:human", &c.ai("ai:human")).unwrap(), -19.0, "20k");
    assert_eq!((c.s("game/size", ""), c.f("game/komi", 0.0)), ("19".to_string(), 6.5));
}

#[test]
fn a_fresh_install_and_an_older_file() {
    let d = scratch("files");
    let p = d.join("fresh/go.toml");
    let c = Config::first_run(&p, None);
    assert!(p.is_file());
    assert_eq!((c.s("single/size", ""), kyu(&c)), ("7".to_string(), 20.0));
    let again = Config::load(&p);
    assert_eq!((again.s("single/size", ""), again.s("game/size", ""), kyu(&again)), ("7".to_string(), "19".to_string(), 20.0));
    let old = d.join("old.toml");
    std::fs::write(&old, "[game]\nsize = \"13\"\nkomi = 5.5\n\n[ai.\"ai:human\"]\nhuman_kyu_rank = 8\nmodern_style = false\n").unwrap();
    let c = Config::load(&old);
    assert_eq!((kyu(&c), c.s("game/size", ""), c.s("single/size", "")), (20.0, "13".to_string(), "7".to_string()));
    std::fs::write(&old, "[ai.\"ai:human\"]\nhuman_kyu_rank = 12\n").unwrap();
    assert_eq!(kyu(&Config::load(&old)), 12.0);
    std::fs::write(&old, "[single]\nsize = \"9\"\n\n[ai.\"ai:human\"]\nhuman_kyu_rank = 8\n").unwrap();
    let c = Config::load(&old);
    assert_eq!((kyu(&c), c.s("single/size", ""), c.b("single/teaching", false)), (8.0, "9".to_string(), true));
    let kt = d.join("config.json");
    std::fs::write(&kt, r#"{"ai": {"ai:human": {"human_kyu_rank": 8, "modern_style": false}}}"#).unwrap();
    assert_eq!(kyu(&Config::first_run(&d.join("imported/go.toml"), Some(&kt))), 20.0);
}

#[test]
fn a_start_with_no_plan_is_a_teaching_game_against_the_human_like_opponent() {
    let _s = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (win, st) = setup();
    st.borrow_mut().run_start_action(StartAction::Nothing);
    go_ui::refresh(&win, &st);
    let a = st.borrow();
    assert_eq!(a.game.board_size().unwrap(), (7, 7));
    assert_eq!((win.get_bx(), win.get_by()), (7, 7));
    assert_eq!(a.game.komi(), 7.5);
    assert_eq!(a.game.tree.handicap(), 0);
    let (b, w) = (a.player(Colour::B), a.player(Colour::W));
    assert!(!b.ai && b.teaching, "the player is Black, taught");
    assert!(w.ai && w.strategy == "ai:human", "the human-like opponent plays White: {w:?}");
    assert_eq!(go_ui::play::rank_label(a.ai_rank(Colour::W)), "20k");
    assert_eq!(a.cfg.s("game/size", ""), "19", "the board of two people is untouched");
}

#[test]
fn the_lobby_plan_against_the_computer_and_two_people() {
    let _s = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (_win, st) = setup();
    st.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(AGAINST_THE_COMPUTER).unwrap()));
    {
        let a = st.borrow();
        assert_eq!(a.game.board_size().unwrap(), (7, 7));
        assert!(a.player(Colour::B).ai && a.player(Colour::B).strategy == "ai:human");
        assert!(!a.player(Colour::W).ai && a.player(Colour::W).teaching, "the person here plays White, taught");
    }
    st.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(TWO_AT_ONE_BOARD).unwrap()));
    let a = st.borrow();
    assert_eq!(a.game.board_size().unwrap(), (19, 19));
    assert_eq!(a.game.komi(), 6.5);
    assert!(a.players.iter().all(|p| !p.ai && !p.teaching));
}

#[test]
fn new_game_shows_and_remembers_the_players_own_choice() {
    let _s = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (win, st) = setup();
    st.borrow_mut().run_start_action(StartAction::Nothing);
    win.invoke_menu_activated(go_ui::C_NEW as i32);
    assert_eq!(win.get_dialog(), 6);
    assert_eq!((text(&win, "Board size"), text(&win, "Komi"), text(&win, "Handicap")), ("7".to_string(), "7.5".to_string(), "0".to_string()));
    let sq = row(&win, "Board size") + 1;
    win.invoke_form_action(sq * 8 + 1);
    assert_eq!((text(&win, "Board size"), text(&win, "Komi")), ("9".to_string(), "6.5".to_string()));
    win.invoke_form_action(sq * 8);
    assert_eq!((text(&win, "Board size"), text(&win, "Komi")), ("7".to_string(), "7.5".to_string()));
    win.invoke_form_action(sq * 8 + 1);
    win.invoke_form_choice(row(&win, "Player type") + 1, 1);
    win.invoke_form_button(0);
    assert_eq!(win.get_dialog(), 0, "error: {}", win.get_dialog_error());
    {
        let a = st.borrow();
        assert_eq!(a.game.board_size().unwrap(), (9, 9));
        assert_eq!((a.cfg.s("single/size", ""), a.cfg.f("single/komi", 0.0), a.cfg.b("single/teaching", true)), ("9".to_string(), 6.5, false));
        assert_eq!(a.cfg.s("game/size", ""), "19", "the board of two people is untouched");
    }
    st.borrow_mut().run_start_action(StartAction::Nothing);
    {
        let a = st.borrow();
        assert_eq!(a.game.board_size().unwrap(), (9, 9));
        assert!(!a.player(Colour::B).teaching && a.player(Colour::W).ai);
    }
    win.invoke_menu_activated(go_ui::C_NEW as i32);
    win.invoke_form_choice(row(&win, "Player type") + 3, 1);
    assert_eq!((text(&win, "Board size"), text(&win, "Komi")), ("19".to_string(), "6.5".to_string()));
    win.invoke_form_choice(row(&win, "Player type") + 3, 1);
    assert_eq!(text(&win, "Board size"), "9");
    win.invoke_form_button(1);
    win.invoke_player_clicked(0);
    win.invoke_form_choice(row(&win, "Game type"), 1);
    assert!(st.borrow().cfg.b("single/teaching", false));
    let _ = win;
}

#[test]
fn seven_by_seven_against_the_human_like_opponent_on_the_cpu_engine() {
    let _s = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    home();
    unsafe {
        std::env::set_var("GO_KATAGO_BUILD", "cpu");
        std::env::set_var("GO_DATA_DIR", scratch("engine"));
    }
    match go_ui::engine::discover(false) {
        Err(e) => {
            eprintln!("SKIP: {e}");
            return;
        }
        Ok(p) if p.human_model.is_none() => {
            eprintln!("SKIP: no human model");
            return;
        }
        Ok(_) => {}
    }
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.cfg.path = None;
        a.use_py_config = false;
        a.visits = 16;
        a.start_single(Colour::B).unwrap();
        assert!(a.analyzer.is_some(), "the computer's side starts the engine");
        assert_eq!(a.player(Colour::W).strategy, "ai:human", "the human model is there: no stand-in");
    }
    let wait_ai = |limit: Duration| {
        let t0 = Instant::now();
        while t0.elapsed() < limit {
            go_ui::tick(&win, &st);
            let a = st.borrow();
            if !a.ai_thinking() && a.next_player() == Colour::B {
                return true;
            }
            drop(a);
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    };
    let order: Vec<(i32, i32)> = {
        let mut v: Vec<(i32, i32)> = (0..7).flat_map(|x| (0..7).map(move |y| (x, y))).collect();
        v.sort_by_key(|&(x, y)| ((x - 3).abs() + (y - 3).abs(), x, y));
        v
    };
    let mut human_moves = 0;
    let mut ai_moves = vec![];
    let mut i = 0;
    while human_moves < 8 && i < order.len() {
        assert!(wait_ai(Duration::from_secs(60)), "the human-like opponent answered within a minute");
        let (x, y) = order[i];
        i += 1;
        let before = st.borrow().game.tree.depth(st.borrow().game.current).unwrap();
        if !st.borrow_mut().play_at(x, y) {
            continue;
        }
        human_moves += 1;
        assert!(wait_ai(Duration::from_secs(60)), "an answer to move {human_moves}");
        let a = st.borrow();
        let depth = a.game.tree.depth(a.game.current).unwrap();
        if depth == before + 2 {
            let m = a.game.tree.single_move(a.game.current).unwrap().unwrap();
            assert_eq!(m.player, Some(Colour::W));
            ai_moves.push(m.gtp());
        }
    }
    eprintln!("the human-like opponent's moves on 7 x 7: {ai_moves:?}");
    assert!(ai_moves.len() >= 4, "the opponent played: {ai_moves:?}");
    let mut result = None;
    for _ in 0..12 {
        assert!(wait_ai(Duration::from_secs(60)));
        if let Some(r) = st.borrow().end_result() {
            result = Some(r);
            break;
        }
        let _ = st.borrow_mut().pass();
        assert!(wait_ai(Duration::from_secs(60)));
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(20) {
            go_ui::tick(&win, &st);
            if st.borrow().end_result().is_some_and(|r| r != "game\nend") {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        if let Some(r) = st.borrow().end_result() {
            result = Some(r);
            break;
        }
    }
    let r = result.expect("the game ended");
    eprintln!("7 x 7 result: {r:?}");
    assert!(r.starts_with("B+") || r.starts_with("W+"), "a scored result: {r:?}");
    st.borrow_mut().shutdown();
}
