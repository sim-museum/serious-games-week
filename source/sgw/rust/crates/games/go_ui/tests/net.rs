// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::sgf::Colour;
use go_ui::{App, MainWindow};
use slint::{ComponentHandle, LogicalSize};
use std::cell::RefCell;
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::time::{Duration, Instant};

type Side = (MainWindow, Rc<RefCell<App>>);

thread_local! {
    static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn side() -> Side {
    if !INIT.get() {
        i_slint_backend_testing::init_no_event_loop();
        INIT.set(true);
    }
    let (win, st) = go_ui::build();
    st.borrow_mut().engine_allowed = false;
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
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

fn moves_of(a: &App) -> Vec<String> {
    let t = &a.game.tree;
    t.nodes_from_root(a.game.current).iter().skip(1).filter_map(|&n| t.single_move(n).ok().flatten()).map(|m| format!("{}{}", m.player.map_or("?", |p| p.str()), m.gtp())).collect()
}

#[test]
fn rust_host_and_rust_guest_play_eight_moves() {
    hermetic_home();
    let host = side();
    let guest = side();
    host.1.borrow_mut().cfg.set("net/size", serde_json::json!("19"));
    let port = host.1.borrow_mut().net_host("Alice", 0, "B", "", "127.0.0.1").unwrap();
    assert_ne!(port, go_ui::net::DEFAULT_PORT);
    guest.1.borrow_mut().net_join("Bob", "127.0.0.1", port, "").unwrap();
    assert!(pump(&[&host, &guest], 10.0, || host.1.borrow().net_in_game() && guest.1.borrow().net_in_game()), "both sides are in the game");
    assert_eq!(host.1.borrow().net.as_ref().unwrap().colour, Some(Colour::B));
    assert_eq!(guest.1.borrow().net.as_ref().unwrap().colour, Some(Colour::W));

    let n0 = guest.1.borrow().game.tree.nodes.len();
    guest.0.invoke_board_clicked(3, 3);
    assert_eq!(guest.1.borrow().game.tree.nodes.len(), n0, "not the guest's turn");

    let pts = [(15, 15), (3, 3), (15, 3), (3, 15), (9, 9), (9, 3), (3, 9), (15, 9)];
    for (i, (x, y)) in pts.iter().enumerate() {
        let (me, other) = if i % 2 == 0 { (&host, &guest) } else { (&guest, &host) };
        me.0.invoke_board_clicked(*x, *y);
        assert!(pump(&[&host, &guest], 10.0, || other.1.borrow().game.tree.nodes.len() == i + 2), "move {i} reached the other side");
    }
    let (a, b) = (host.1.borrow(), guest.1.borrow());
    assert_eq!(moves_of(&a).len(), 8);
    assert_eq!(moves_of(&a), moves_of(&b), "both boards hold the same game");
    assert_eq!(a.game.canon_state(), b.game.canon_state());
    drop((a, b));
    guest.1.borrow_mut().resign_now();
    assert!(pump(&[&host, &guest], 10.0, || host.1.borrow().end_result().is_some()), "the resignation arrived");
    assert_eq!(host.1.borrow().end_result().as_deref(), Some("B+R"));
    host.1.borrow_mut().shutdown();
    guest.1.borrow_mut().shutdown();
}

#[test]
fn the_network_window_chat_sends_with_enter_and_the_send_button() {
    hermetic_home();
    let host = side();
    let guest = side();
    let port = host.1.borrow_mut().net_host("Alice", 0, "B", "", "127.0.0.1").unwrap();
    guest.1.borrow_mut().net_join("Bob", "127.0.0.1", port, "").unwrap();
    assert!(pump(&[&host, &guest], 10.0, || host.1.borrow().net_in_game() && guest.1.borrow().net_in_game()));
    let set_chat = |t: &str| {
        let mut a = host.1.borrow_mut();
        a.open_form(go_ui::forms::FormId::Network);
        let f = a.form.as_mut().unwrap();
        f.rows.iter_mut().find(|r| r.key == "chat").unwrap().text = t.into();
    };
    let row = |key: &str| host.1.borrow().form.as_ref().unwrap().rows.iter().position(|r| r.key == key).unwrap();
    set_chat("hello Bob");
    let r = row("chat");
    host.1.borrow_mut().form_accepted(r);
    assert!(pump(&[&host, &guest], 5.0, || guest.1.borrow().net_log.iter().any(|l| l == "Alice: hello Bob")), "Enter sends");
    set_chat("second line");
    let r = row("chatsend");
    assert_eq!(host.1.borrow().form.as_ref().unwrap().rows[r].label, "Send (Enter)");
    host.1.borrow_mut().form_action(r * 8);
    assert!(pump(&[&host, &guest], 5.0, || guest.1.borrow().net_log.iter().any(|l| l == "Alice: second line")), "the button sends");
    assert!(host.1.borrow().form.as_ref().unwrap().text("chat").is_empty(), "the field empties");
    host.1.borrow_mut().shutdown();
    guest.1.borrow_mut().shutdown();
}

#[test]
fn wrong_password_is_refused() {
    hermetic_home();
    let host = side();
    let guest = side();
    let port = host.1.borrow_mut().net_host("Alice", 0, "B", "sesame", "127.0.0.1").unwrap();
    guest.1.borrow_mut().net_join("Bob", "127.0.0.1", port, "nope").unwrap();
    assert!(pump(&[&host, &guest], 10.0, || guest.1.borrow().net.is_none()), "the guest was dropped");
    assert!(guest.1.borrow().status.contains("Wrong password"), "guest status: {}", guest.1.borrow().status);
    assert!(pump(&[&host, &guest], 5.0, || host.1.borrow().net_log.iter().any(|l| l.contains("Refused"))), "host log: {:?}", host.1.borrow().net_log);
    assert!(!host.1.borrow().net_in_game());
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let guest2 = side();
    guest2.1.borrow_mut().net_join("Carol", "127.0.0.1", port, "sesame").unwrap();
    assert!(pump(&[&host, &guest2], 10.0, || host.1.borrow().net_in_game() && guest2.1.borrow().net_in_game()));
    host.1.borrow_mut().shutdown();
    guest2.1.borrow_mut().shutdown();
    guest.1.borrow_mut().shutdown();
}

#[test]
fn rust_window_hosts_a_python_peer_for_four_moves() {
    hermetic_home();
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/go_ui/net_peer4.py");
    let netplay = "/home/user/sgw/THU/katrain-fork/katrain/core/netplay.py";
    if !std::path::Path::new(netplay).is_file() || Command::new("python3").arg("--version").output().is_err() {
        eprintln!("SKIP rust_window_hosts_a_python_peer_for_four_moves: no fork / python3");
        return;
    }
    let host = side();
    host.1.borrow_mut().cfg.set("net/size", serde_json::json!("19"));
    let port = host.1.borrow_mut().net_host("RustHost", 0, "W", "", "127.0.0.1").unwrap();
    let mut child = Command::new("python3")
        .args(["-I", script, &port.to_string()])
        .env("SGW_OFF", "1")
        .env("HOME", std::env::temp_dir())
        .stdout(Stdio::piped())
        .spawn()
        .expect("python3");
    assert!(pump(&[&host], 15.0, || host.1.borrow().net_in_game()), "the Python guest joined");
    assert_eq!(host.1.borrow().net.as_ref().unwrap().colour, Some(Colour::W));
    assert!(pump(&[&host], 15.0, || host.1.borrow().game.tree.nodes.len() == 2), "Python's first move arrived");
    host.0.invoke_board_clicked(3, 3);
    assert!(pump(&[&host], 15.0, || host.1.borrow().game.tree.nodes.len() == 4), "Python's second move arrived");
    host.0.invoke_board_clicked(15, 3);
    assert!(pump(&[&host], 15.0, || host.1.borrow().end_result().is_some()), "Python resigned");
    assert_eq!(moves_of(&host.1.borrow()), vec!["BQ16", "WD4", "BD16", "WQ4"]);
    assert_eq!(host.1.borrow().end_result().as_deref(), Some("W+R"));
    let mut out = String::new();
    for line in BufReader::new(child.stdout.take().unwrap()).lines().map_while(Result::ok) {
        if let Some(r) = line.strip_prefix("RESULT ") {
            out = r.to_string();
        }
    }
    let _ = child.wait();
    let v: serde_json::Value = serde_json::from_str(&out).expect("the peer's RESULT line");
    let events = v["events"].as_array().unwrap();
    let got: Vec<String> = events.iter().filter(|e| e["t"] == "move").map(|e| format!("{}", e["gtp"])).collect();
    assert_eq!(got, vec!["\"D4\"", "\"Q4\""], "the peer received the window's moves: {out}");
    assert_eq!(v["peer"], "RustHost");
    host.1.borrow_mut().shutdown();
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
