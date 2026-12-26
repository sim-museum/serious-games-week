// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;

use iq_llm::Config;
use poker_ui::session::HERO;
use poker_ui::{App, MainWindow};
use serde_json::{json, Value};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn home() {
    let dir = std::path::PathBuf::from("/home/user/sgw/out").join(format!("pui_analysis_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("POKERIQ_SEED", "5");
    }
}

fn answer_for(body: &Value) -> Value {
    let ids = body["response_format"]["json_schema"]["schema"]["required"].as_array().cloned().unwrap_or_default();
    let mut o = serde_json::Map::new();
    for id in ids {
        let id = id.as_str().unwrap().to_string();
        let v = if id.starts_with('d') {
            json!({"best_action": "call", "rating": "good", "reason": "equity beats the pot odds"})
        } else if id == "biggest_mistake" {
            json!({"event": 0, "what": "none"})
        } else {
            json!("Count the pot odds first.")
        };
        o.insert(id, v);
    }
    Value::Object(o)
}

fn server() -> Fake {
    serve(|p, body, _| {
        if p.ends_with("/models") {
            return (200, models(&["m"]));
        }
        sleep_ms(150);
        (200, reply(&answer_for(body).to_string()))
    })
}

fn cfg(url: &str) -> Config {
    Config { base_url: url.into(), timeout_secs: 5, ..Config::default() }
}

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
}

impl Rig {
    fn new() -> Rig {
        home();
        i_slint_backend_testing::init_no_event_loop();
        let (win, st) = poker_ui::build_seeded(20260130);
        win.window().set_size(LogicalSize::new(1800.0, 1000.0));
        win.show().unwrap();
        Rig { win, st }
    }
    fn click(&self, x: f32, y: f32) {
        let p = LogicalPosition::new(x, y);
        let w = self.win.window();
        w.dispatch_event(WindowEvent::PointerMoved { position: p });
        w.dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Left });
        w.dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Left });
    }
    fn tick(&self) {
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(100));
        slint::platform::update_timers_and_animations();
    }
    fn play_one_hand(&self) {
        let w = &self.win;
        self.click(w.get_new_hand_x(), w.get_new_hand_y());
        for _ in 0..3000 {
            if self.st.borrow().new_hand_enabled() {
                return;
            }
            if self.st.borrow().hero_turn() {
                let y = w.get_btn_y();
                let to_call = self.st.borrow().snap.to_call(HERO);
                if to_call > 0 {
                    self.click(w.get_call_x(), y);
                } else {
                    self.click(w.get_check_x(), y);
                }
            } else {
                self.tick();
            }
        }
        panic!("hand did not finish");
    }
    fn open_summary(&self) {
        self.click(self.win.get_summary_btn_x(), self.win.get_menu_height() + 30.0);
        assert!(self.win.get_summary_open());
        self.click(900.0 + 80.0 + 60.0, 1000.0 - 52.0 + 20.0);
    }
    fn analyse_click(&self) {
        self.click(900.0 - 260.0 + 95.0, 1000.0 - 52.0 + 20.0);
    }
    fn wait_for(&self, f: impl Fn(&str) -> bool) -> String {
        self.wait_secs(30, f)
    }

    fn wait_secs(&self, secs: u64, f: impl Fn(&str) -> bool) -> String {
        let t0 = Instant::now();
        loop {
            self.tick();
            let t = self.win.get_analysis_text().to_string();
            if f(&t) {
                return t;
            }
            assert!(t0.elapsed() < Duration::from_secs(secs), "no such text; now {t:?}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

#[test]
fn analyse_button_shows_waiting_then_the_analysis_and_stores_it() {
    let f = server();
    let r = Rig::new();
    r.st.borrow_mut().llm.config = Some(cfg(&f.base_url));
    r.play_one_hand();
    r.open_summary();
    assert!(r.win.get_analysis_text().starts_with("Built-in review of hand 1"), "{}", r.win.get_analysis_text());
    assert!(r.win.get_analysis_text().contains("Practice point: "), "{}", r.win.get_analysis_text());
    assert!(r.win.get_analysis_en());
    r.analyse_click();
    assert!(r.win.get_analysis_text().starts_with("Asking the local language model"), "{}", r.win.get_analysis_text());
    assert!(!r.win.get_analysis_en(), "no second request while one runs");
    let t = r.wait_for(|t| t.starts_with("Analysis of hand 1"));
    assert!(t.contains("Practice point: Count the pot odds first."), "{t}");
    assert!(r.win.get_analysis_en());
    r.click(900.0, 1000.0 - 52.0 + 20.0);
    assert!(r.win.get_summary_open());
    r.click(900.0, 1000.0 - 52.0 + 20.0);
    assert!(!r.win.get_summary_open());
    let w = &r.win;
    r.click(w.get_new_hand_x(), w.get_new_hand_y());
    let st = r.st.borrow();
    let blocks = st.saved_hand_blocks();
    assert_eq!(blocks.len(), 1);
    assert_eq!(blocks[0]["hand"], 1);
    assert!(blocks[0]["analysis"].as_str().unwrap().starts_with("Analysis of hand 1"));
    assert!(blocks[0]["log"].as_str().unwrap().contains("HAND #1"));
}

#[test]
fn no_server_gives_the_clear_message() {
    let r = Rig::new();
    r.st.borrow_mut().llm.config = Some(cfg("http://127.0.0.1:1/v1"));
    r.play_one_hand();
    r.open_summary();
    r.analyse_click();
    let t = r.wait_for(|t| t.starts_with("No local language model"));
    assert!(t.starts_with("No local language model is running (http://127.0.0.1:1/v1).\nBuilt-in review of hand 1 for "), "{t}");
    assert!(r.win.get_analysis_en(), "a failed run can be tried again");
}

fn app(seed: u128) -> App {
    let mut a = App::new(seed);
    a.think_ms = 0;
    a.lan_beacon = false;
    a
}

fn act(a: &mut App) -> bool {
    if !a.hero_turn() {
        return false;
    }
    if a.snap.to_call(HERO) > 20 {
        a.fold();
    } else {
        a.primary();
    }
    true
}

#[test]
fn the_host_sends_hand_analysis_to_a_guest() {
    home();
    let f = server();
    let mut host = app(31);
    let mut guest = app(32);
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    host.open_lobby(Some("host"));
    host.lobby.as_mut().unwrap().without_setup();
    {
        let l = host.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "Ann");
        l.set_colour(0, 0);
        let net = l.choices("host").iter().position(|c| c.kind == "net").expect("a network choice");
        l.set_who(1, net);
    }
    host.lobby_finish();
    assert!(host.sess_server_running(), "{}", host.message);
    let port = host.sess_server_port();
    guest.open_lobby(Some("join"));
    guest.lobby.as_mut().unwrap().without_setup();
    {
        let l = guest.lobby.as_mut().unwrap();
        l.set_address(&format!("127.0.0.1:{port}"));
        l.set_join_name("Gus");
        l.set_join_colour(1);
    }
    guest.lobby_finish();
    let t0 = Instant::now();
    while !guest.is_guest() {
        host.pump_net();
        guest.pump_net();
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated: {}", guest.message);
        std::thread::sleep(Duration::from_millis(3));
    }
    for _ in 0..20 {
        host.pump_net();
        guest.pump_net();
        std::thread::sleep(Duration::from_millis(3));
    }
    host.llm.config = Some(cfg(&f.base_url));
    let mut dealt = false;
    loop {
        assert!(t0.elapsed() < Duration::from_secs(90), "stuck: host {:?} guest {:?}", host.message, guest.message);
        host.pump_net();
        guest.pump_net();
        act(&mut guest);
        if !act(&mut host) && host.bot_turn() {
            host.bot_go();
        }
        if !host.in_hand && !guest.in_hand {
            if dealt && host.snap.hand_number == guest.snap.hand_number && host.snap.hand_number >= 1 {
                break;
            }
            if guest.new_hand_enabled() {
                guest.new_hand();
            }
            if host.new_hand_enabled() {
                host.new_hand();
                dealt = true;
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(host.analysis_enabled());
    host.start_analysis();
    while host.analysis_text().is_empty() || host.analysis_text().starts_with("Asking") || host.analysis_text().starts_with("Waiting") {
        host.pump_analysis();
        host.pump_net();
        guest.pump_net();
        assert!(t0.elapsed() < Duration::from_secs(90), "no analysis: {}", host.analysis_text());
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(host.analysis_text().starts_with("Analysis of hand 1"), "{}", host.analysis_text());
    let t1 = Instant::now();
    while guest.analysis_text().is_empty() {
        host.pump_net();
        guest.pump_net();
        assert!(t1.elapsed() < Duration::from_secs(20), "guest got nothing");
        std::thread::sleep(Duration::from_millis(5));
    }
    let g = guest.analysis_text();
    assert!(g.starts_with("Local language model - ") && g.contains("(host):\nAnalysis of hand 1"), "{g}");
    assert!(guest.summary_available());
    assert!(g.matches("(host):").count() >= 1, "{g}");
}

#[test]
fn the_hand_summary_shows_the_hand_interpretation() {
    let r = Rig::new();
    assert_eq!(r.win.get_interpretation_text(), "");
    r.play_one_hand();
    r.open_summary();
    let t = r.win.get_interpretation_text().to_string();
    assert!(t.starts_with("Hand #1 Analysis\n"), "{t}");
    assert!(t.lines().count() >= 2, "{t}");
    assert!(t.contains("\n\nBuilt-in review of hand 1 for "), "{t}");
    assert!(t.contains("Preflop - decision 1: ") && t.contains(", by the numbers: ") && t.contains("Practice point: "), "{t}");
    assert!(!t.contains("  Next time: ") && !t.contains("  The spot: "), "{t}");
}

fn peak_rss_kb() -> u64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines().find(|l| l.starts_with("VmHWM:")).and_then(|l| l.split_whitespace().nth(1)).and_then(|v| v.parse().ok()).unwrap_or(0)
}

#[test]
#[ignore]
fn an_unanswering_address_fails_fast() {
    let r = Rig::new();
    let mut c = cfg("http://192.0.2.1:9/v1");
    c.timeout_secs = 300;
    r.st.borrow_mut().llm.config = Some(c);
    r.play_one_hand();
    r.open_summary();
    let t0 = Instant::now();
    r.analyse_click();
    let t = r.wait_secs(60, |t| t.starts_with("No local language model"));
    eprintln!("unanswering address: {:.1} s: {t}", t0.elapsed().as_secs_f64());
    assert!(t0.elapsed() < Duration::from_secs(20));
}

#[test]
#[ignore]
fn live_model_peak_rss() {
    let r = Rig::new();
    r.st.borrow_mut().llm.config = Some(Config::load().with_backend(iq_llm::Backend::Local));
    r.play_one_hand();
    r.open_summary();
    let before = peak_rss_kb();
    let t0 = Instant::now();
    r.analyse_click();
    let t = r.wait_secs(600, |t| t.starts_with("Analysis of hand") || t.starts_with("No local") || t.starts_with("The local"));
    eprintln!("live model: {:.1} s, peak RSS before {} MB, after {} MB", t0.elapsed().as_secs_f64(), before / 1024, peak_rss_kb() / 1024);
    eprintln!("{}", t.chars().take(400).collect::<String>());
    assert!(t.starts_with("Analysis of hand"), "{t}");
}

#[test]
fn a_guest_asks_its_own_model_about_its_own_part_of_the_hand() {
    home();
    let f = server();
    let mut host = app(41);
    let mut guest = app(42);
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    host.open_lobby(Some("host"));
    host.lobby.as_mut().unwrap().without_setup();
    {
        let l = host.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "Ann");
        l.set_colour(0, 0);
        let net = l.choices("host").iter().position(|c| c.kind == "net").expect("a network choice");
        l.set_who(1, net);
    }
    host.lobby_finish();
    assert!(host.sess_server_running(), "{}", host.message);
    let port = host.sess_server_port();
    guest.open_lobby(Some("join"));
    guest.lobby.as_mut().unwrap().without_setup();
    {
        let l = guest.lobby.as_mut().unwrap();
        l.set_address(&format!("127.0.0.1:{port}"));
        l.set_join_name("Gus");
        l.set_join_colour(1);
    }
    guest.lobby_finish();
    let t0 = Instant::now();
    while !guest.is_guest() {
        host.pump_net();
        guest.pump_net();
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated: {}", guest.message);
        std::thread::sleep(Duration::from_millis(3));
    }
    host.llm.config = Some(cfg("http://127.0.0.1:1/v1"));
    guest.llm.config = Some(cfg(&f.base_url));
    let mut tried = 0;
    loop {
        tried += 1;
        assert!(tried <= 12, "in 12 hands the guest never had a decision with the host's cards hidden");
        let mut dealt = false;
        let mut host_hand: Vec<String> = vec![];
        let mut guest_hand: Vec<String> = vec![];
        let start = host.snap.hand_number;
        loop {
            assert!(t0.elapsed() < Duration::from_secs(240), "stuck: host {:?} guest {:?}", host.message, guest.message);
            host.pump_net();
            guest.pump_net();
            if host.in_hand && host_hand.is_empty() {
                host_hand = host.window().g.players[0].hand.iter().map(|c| c.to_string()).collect();
            }
            if guest.in_hand && guest_hand.is_empty() {
                guest_hand = guest.snap.players[0].hand.iter().map(|c| c.to_string()).collect();
            }
            act(&mut guest);
            if !act(&mut host) && host.bot_turn() {
                host.bot_go();
            }
            if !host.in_hand && !guest.in_hand {
                if dealt && host.snap.hand_number > start && host.snap.hand_number == guest.snap.hand_number {
                    break;
                }
                if guest.new_hand_enabled() {
                    guest.new_hand();
                }
                if host.new_hand_enabled() {
                    host.new_hand();
                    dealt = true;
                }
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        for _ in 0..40 {
            host.pump_net();
            guest.pump_net();
            std::thread::sleep(Duration::from_millis(2));
        }
        let hand = guest.current_hand();
        let shown = guest.guest.as_ref().unwrap().t.view.seats[0].hand.len() >= 2;
        let basis = guest.guest.as_ref().unwrap().t.view.analysis_basis.is_some();
        eprintln!("hand {hand}: guest {guest_hand:?}, host {host_hand:?} shown {shown}, basis {basis}");
        assert_eq!(guest.analysis_enabled(), basis, "the button follows the basis the host sent");
        if !basis || shown {
            continue;
        }
        let before = f.log.lock().unwrap().len();
        guest.start_analysis();
        assert!(!guest.analysis_enabled(), "enabled while running");
        while guest.analysis_text().is_empty() || guest.analysis_text().starts_with("Asking") || guest.analysis_text().starts_with("Waiting") {
            guest.pump_analysis();
            host.pump_net();
            guest.pump_net();
            assert!(t0.elapsed() < Duration::from_secs(240), "no analysis: {}", guest.analysis_text());
            std::thread::sleep(Duration::from_millis(5));
        }
        let text = guest.analysis_text();
        assert!(text.starts_with(&format!("Analysis of hand {hand}")), "{text}");
        assert!(!text.contains("(host)"), "{text}");
        assert!(guest.review_text().starts_with(&format!("Analysis of hand {hand}")), "{}", guest.review_text());
        let log = f.log.lock().unwrap();
        let asked: Vec<String> = log[before..].iter().filter(|(p, _)| p.ends_with("chat/completions")).map(|(_, b)| b["messages"].to_string()).collect();
        assert_eq!(asked.len(), 1, "one request: the guest's own part");
        let board: Vec<String> = guest.snap.board.iter().map(|c| c.to_string()).collect();
        assert!(guest_hand.iter().all(|c| asked[0].contains(c.as_str())), "the prompt lacks the guest's own cards {guest_hand:?}");
        let seat = guest.guest.as_ref().unwrap().my_seat().unwrap();
        let hw = host.window();
        let showdown = hw.g.players.iter().filter(|p| p.active).count() > 1;
        let mut hidden: Vec<String> = vec![];
        for (s, p) in hw.g.players.iter().enumerate() {
            if s != seat && !(showdown && p.active) {
                hidden.extend(p.hand.iter().map(|c| c.to_string()));
            }
        }
        let players = asked[0].split("PLAYERS:").nth(1).and_then(|t| t.split("Hand number").next()).unwrap_or("").replace("\\n", "\n");
        eprintln!("the guest's prompt, players:{players}hidden: {hidden:?}");
        let mut checked = 0;
        for c in hidden.iter().filter(|c| !board.contains(c) && !guest_hand.contains(c)) {
            checked += 1;
            let named = asked[0].match_indices(c.as_str()).any(|(i, _)| {
                let b = asked[0].as_bytes();
                let before = i == 0 || !b[i - 1].is_ascii_alphanumeric();
                let j = i + c.len();
                let after = j >= b.len() || !b[j].is_ascii_alphanumeric();
                before && after
            });
            assert!(!named, "the guest's prompt names the hidden card {c}");
        }
        assert!(checked >= 4, "only {checked} hidden cards checked");
        assert!(asked[0].contains("Gus"), "the prompt is not about the guest");
        eprintln!("guest analysis of hand {hand}: {} chars", text.len());
        break;
    }
    host.leave_network();
    guest.leave_network();
}
