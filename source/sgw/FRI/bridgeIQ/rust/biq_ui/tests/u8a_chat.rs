// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_net::client::{Guest, GuestConfig, GuestEvent};
use biq_net::protocol::{make_chat_message, MessageType};
use biq_net::server::{Server, ServerConfig, ServerEvent};
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn wait_until(limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(20), move || {
        if done() {
            ok2.set(true);
            let _ = slint::quit_event_loop();
        } else if t0.elapsed() > limit {
            let _ = slint::quit_event_loop();
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    ok.get()
}

fn free_port() -> u16 {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    l.local_addr().unwrap().port()
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let real_home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/u8a_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let scratch = std::env::temp_dir().join(format!("biq_u8a_chat_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let home = scratch.join("home");
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("XDG_DATA_HOME", home.join(".local/share"));
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("BIQ_LOG_DIR", home.join("biq_log"));
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
        for v in ["SGW_HOME", "SGW_PLAYER_DIR", "SGW_PLAN"] {
            std::env::remove_var(v);
        }
    }
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 1);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };

    let port = free_port();
    ctl.net_host("Hal", SOUTH, port, "", vec![]);
    check(ctl.net_port() == Some(port), "the window hosts on the chosen port", &mut fails);
    let (guest, rx) = Guest::start(GuestConfig::new("127.0.0.1", port, "Gus", Some(NORTH)));
    let events: Rc<RefCell<Vec<GuestEvent>>> = Rc::new(RefCell::new(vec![]));
    let rx: Rc<Receiver<GuestEvent>> = Rc::new(rx);
    let (ev2, rx2) = (events.clone(), rx.clone());
    let poll = move || {
        while let Ok(e) = rx2.try_recv() {
            ev2.borrow_mut().push(e);
        }
    };
    let (p1, e1) = (poll.clone(), events.clone());
    check(wait_until(Duration::from_secs(20), move || {
        p1();
        e1.borrow().iter().any(|e| matches!(e, GuestEvent::Connected { .. }))
    }), "(1) the raw guest sat at North", &mut fails);
    check(ctl.shared.lock().unwrap().net.is_some(), "(1) the window has a table", &mut fails);
    guest.send(&make_chat_message("Gus", "hello from Gus"));
    let c2 = ctl.clone();
    check(wait_until(Duration::from_secs(20), move || c2.shared.lock().unwrap().cx.chat.lines().any(|l| l == "Gus: hello from Gus")), "(1) the guest's line reached the host window's chat", &mut fails);
    ctl.show();
    check(win.get_chat_room() && win.get_chat_lines().contains("Gus: hello from Gus"), "(1) the chat shows it", &mut fails);
    check(!win.get_room_open() || win.get_room_chat_side() || win.get_room_chat_under() > 0.0, "(1) the waiting room has its chat", &mut fails);
    shot(if win.get_room_open() { "rust_chat_waiting_room.png" } else { "rust_chat_table.png" });
    ctl.chat_send("welcome, Gus");
    check(win.get_chat_lines().contains("Hal: welcome, Gus"), "(1) my own line shows at once", &mut fails);
    let (p3, e3) = (poll.clone(), events.clone());
    check(wait_until(Duration::from_secs(20), move || {
        p3();
        e3.borrow().iter().any(|e| matches!(e, GuestEvent::Message(m) if m.ty == MessageType::ChatMessage && m.str_of("sender") == "Hal"))
    }), "(1) the host's typed line reached the guest", &mut fails);
    check(events.borrow().iter().any(|e| matches!(e, GuestEvent::Message(m) if m.ty == MessageType::ChatMessage && m.str_of("sender") == "Table" && m.str_of("message").contains("joined"))), "(1) the guest heard the table's 'joined' line", &mut fails);
    check(win.get_chat_lines().contains("joined (North)"), "(1) the host's chat has the 'joined' line", &mut fails);
    let got = events.borrow().iter().find_map(|e| match e {
        GuestEvent::Message(m) if m.ty == MessageType::ChatMessage && m.str_of("sender") == "Hal" => Some(m.clone()),
        _ => None,
    });
    let m = got.unwrap();
    check(m.str_of("sender") == "Hal" && m.str_of("message") == "welcome, Gus" && m.payload.as_object().map(|o| o.len()) == Some(2), "(1) with the protocol's own payload {sender, message}", &mut fails);
    println!("   wire form: {}", m.to_line().trim_end());
    shot("rust_chat_host.png");
    ctl.net_leave();
    drop(guest);

    let port2 = free_port();
    let (server, srx) = Server::start({
        let mut c = ServerConfig::new("Srv", SOUTH);
        c.port = port2;
        c
    })
    .expect("server");
    let srx = Rc::new(srx);
    let sev: Rc<RefCell<Vec<ServerEvent>>> = Rc::new(RefCell::new(vec![]));
    let (sr2, se2) = (srx.clone(), sev.clone());
    let spoll = move || {
        while let Ok(e) = sr2.try_recv() {
            se2.borrow_mut().push(e);
        }
    };
    ctl.net_join_seat("Bob", "127.0.0.1", port2, "", Some(NORTH));
    let (s1, v1) = (spoll.clone(), sev.clone());
    check(wait_until(Duration::from_secs(20), move || {
        s1();
        v1.borrow().iter().any(|e| matches!(e, ServerEvent::Seated { .. }))
    }), "(2) the window sat at North of the raw server", &mut fails);
    server.broadcast(&make_chat_message("Srv", "welcome, Bob"), None);
    let c3 = ctl.clone();
    check(wait_until(Duration::from_secs(20), move || c3.shared.lock().unwrap().cx.chat.lines().any(|l| l == "Srv: welcome, Bob")), "(2) the server's line shows in the guest window", &mut fails);
    check(win.get_chat_open() && win.get_chat_lines().contains("Srv: welcome, Bob"), "(2) in its chat box", &mut fails);
    ctl.chat_send("thanks");
    let (s2, v2) = (spoll.clone(), sev.clone());
    check(wait_until(Duration::from_secs(20), move || {
        s2();
        v2.borrow().iter().any(|e| matches!(e, ServerEvent::Message { msg, .. } if msg.ty == MessageType::ChatMessage && msg.str_of("sender") == "Bob" && msg.str_of("message") == "thanks"))
    }), "(2) the guest's line reached the server as Bob: thanks", &mut fails);
    shot("rust_chat_guest.png");
    check(win.get_chat_open(), "the chat is on show at a network table", &mut fails);
    win.invoke_key("t".into(), true, false, false, false, false, false);
    check(win.get_chat_open() && win.get_chat_typing(), "Ctrl+T puts the keys in the chat", &mut fails);
    win.invoke_key("t".into(), true, false, false, false, false, false);
    check(!win.get_chat_open(), "Ctrl+T while typing in it hides the chat box", &mut fails);
    win.invoke_key("t".into(), true, false, false, false, false, false);
    check(win.get_chat_open(), "Ctrl+T shows it", &mut fails);
    if let Some(n) = ctl.shared.lock().unwrap().net.as_mut() {
        n.room = false;
    }
    ctl.show();
    check(!win.get_room_open() && win.get_chat_open(), "at the table the chat is on show", &mut fails);
    shot("rust_chat_table.png");
    ctl.net_leave();
    server.stop();
    ctl.shutdown();
    println!("{} failure(s)", fails.len());
    for f in &fails {
        println!("FAIL: {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
