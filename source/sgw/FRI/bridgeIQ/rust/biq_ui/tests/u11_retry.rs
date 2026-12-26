// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_net::server::{Server, ServerConfig};
use biq_ui::together::Role;
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Timer, TimerMode};
use std::rc::Rc;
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
    let l = std::net::TcpListener::bind("127.0.0.1:0").expect("a free port");
    l.local_addr().unwrap().port()
}

fn host(port: u16) -> Server {
    let mut cfg = ServerConfig::new("Dan", NORTH);
    cfg.port = port;
    Server::start(cfg).expect("the host starts").0
}

fn main() {
    biq_ui::testenv::isolate();
    unsafe {
        std::env::set_var("BIQ_RETRY_SECONDS", "3");
        std::env::set_var("BIQ_RETRY_MS", "250");
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let _adapter = headless::install(1400, 900);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    ctl.start();

    let port = free_port();
    let server = host(port);
    ctl.net_join_seat("Ann", "127.0.0.1", port, "", Some(SOUTH));
    let c = ctl.clone();
    let seated = wait_until(Duration::from_secs(10), move || {
        let s = c.shared.lock().unwrap();
        matches!(s.net.as_ref().map(|n| &n.role), Some(Role::Guest(g)) if g.connected && g.seat == Some(SOUTH))
    });
    check(seated, "the guest is seated at South of the host's table", &mut fails);

    server.vanish();
    drop(server);
    let c = ctl.clone();
    let trying = wait_until(Duration::from_secs(5), move || c.shared.lock().unwrap().net.as_ref().map(|n| n.retry.is_some()).unwrap_or(false));
    check(trying, "the host's going is noticed: the guest starts to try again", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        check(s.note.status == "Lost Dan's game. Trying again..." && s.note.hint == s.note.status, &format!("status line: {}", s.note.status), &mut fails);
        check(s.net.is_some() && !win.get_overlay_open(), "the table is kept, no 'Connection lost' yet", &mut fails);
    }
    std::thread::sleep(Duration::from_millis(300));
    let server = host(port);
    let c = ctl.clone();
    let back = wait_until(Duration::from_secs(5), move || {
        let s = c.shared.lock().unwrap();
        s.net.as_ref().map(|n| n.retry.is_none() && matches!(&n.role, Role::Guest(g) if g.connected && g.seat == Some(SOUTH))).unwrap_or(false)
    });
    check(back, "the guest is seated again at South when the host answers", &mut fails);
    let status = ctl.shared.lock().unwrap().note.hint.clone();
    check(status == "Back in Dan's game.", &format!("status line: {status}"), &mut fails);
    let lost_empty = ctl.shared.lock().unwrap().lost_text.is_empty();
    check(lost_empty && !win.get_overlay_open(), "no closed-table message", &mut fails);

    server.vanish();
    drop(server);
    let c = ctl.clone();
    let closed = wait_until(Duration::from_secs(12), move || c.shared.lock().unwrap().net.is_none());
    check(closed, "no host within the window: the table is closed", &mut fails);
    check(win.get_overlay_open() && win.get_overlay_title().as_str() == "Connection lost" && win.get_overlay_text().as_str().contains("The host (Dan) has left"), "with the 'Connection lost' message naming the host", &mut fails);
    let frozen = ctl.shared.lock().unwrap().frozen;
    check(frozen, "and the board is left as it was (as before the retry)", &mut fails);

    ctl.shutdown();
    println!("{} failures", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
