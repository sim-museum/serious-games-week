// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Game, Settings};
use biq_core::models::*;
use biq_net::host::HostTable;
use biq_net::server::{Server, ServerConfig};
use biq_ui::together::Role;
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Timer, TimerMode};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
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

fn inhibitor_pid(dir: &Path) -> Option<u32> {
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(5) {
        if let Some(p) = std::fs::read_to_string(dir.join("pid")).ok().and_then(|t| t.trim().parse().ok()) {
            return Some(p);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

fn running(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| !s.rsplit(')').next().unwrap_or("").trim_start().starts_with('Z'))
}

fn keep_awake_on_a_desktop(ctl: &Ctl) -> bool {
    unsafe { std::env::set_var("DISPLAY", ":99") };
    let on = ctl.keep_awake();
    unsafe { std::env::remove_var("DISPLAY") };
    on
}

fn main() {
    biq_ui::testenv::isolate();
    let fake: PathBuf = std::env::temp_dir().join(format!("biq_awake_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&fake);
    std::fs::create_dir_all(&fake).unwrap();
    let script = fake.join("gnome-session-inhibit");
    std::fs::write(&script, format!("#!/bin/sh\necho $$ > '{}/pid.tmp' && mv '{}/pid.tmp' '{}/pid'\nexec sleep 600\n", fake.display(), fake.display(), fake.display())).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    unsafe {
        std::env::set_var("BIQ_LAN", "0");
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
        std::env::remove_var("SGW_KEEP_AWAKE");
        std::env::remove_var("DISPLAY");
        std::env::remove_var("WAYLAND_DISPLAY");
        std::env::set_var("PATH", format!("{}:{}", fake.display(), std::env::var("PATH").unwrap_or_default()));
    }
    let mut fails: Vec<String> = vec![];
    let _adapter = headless::install(1400, 900);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let env = paths::find_env().expect("the game data");
    let ctl = Ctl::new(&win, Ok(env.clone()), 5);
    ctl.start();
    check(!ctl.keep_awake() && ctl.awake_state() == (false, false), "(control) a board against the computer keeps nothing awake", &mut fails);

    ctl.net_host("Dan", NORTH, free_port(), "", vec![]);
    check(ctl.net_active() && !ctl.net_game_on(), "(1) the host's waiting room keeps nothing awake", &mut fails);
    ctl.room_start();
    check(ctl.net_game_on(), "(1) from the host's Start, a network game is being played", &mut fails);
    check(ctl.keep_awake() && ctl.awake_state() == (true, false), "(4) headless: wanted, but nothing is held (no display)", &mut fails);
    ctl.net_leave_quiet();
    ctl.keep_awake();
    check(!keep_awake_on_a_desktop(&ctl),"(1) (control) no table: not wanted on a desktop either", &mut fails);
    ctl.net_host("Dan", NORTH, free_port(), "", vec![]);
    ctl.room_start();
    let _ = std::fs::remove_file(fake.join("pid"));
    check(keep_awake_on_a_desktop(&ctl) && ctl.awake_state() == (true, true), "(1) on a desktop the hold starts", &mut fails);
    let pid = inhibitor_pid(&fake);
    check(pid.is_some_and(running), &format!("(1) the desktop's inhibitor runs ({pid:?})"), &mut fails);
    ctl.keep_awake();
    check(inhibitor_pid(&fake) == pid && pid.is_some_and(running), "(1) the next tick keeps the same hold (no second inhibitor)", &mut fails);
    ctl.net_leave_quiet();
    ctl.keep_awake();
    check(ctl.awake_state() == (false, false), "(1) leaving the table releases the hold", &mut fails);
    check(pid.is_some_and(|p| !running(p)), "(1) ... and the inhibitor has ended", &mut fails);

    ctl.net_host_with("Dan", NORTH, 0, "", vec![], true);
    let local = matches!(ctl.shared.lock().unwrap().net.as_ref().map(|n| (&n.role, n.room)), Some((Role::Host(h), false)) if h.local);
    check(local, "(2) (control) a table of everyone here: no waiting room, marked local", &mut fails);
    check(!keep_awake_on_a_desktop(&ctl) && ctl.awake_state() == (false, false), "(2) a table of everyone on this computer holds nothing", &mut fails);
    ctl.net_leave_quiet();

    let port = free_port();
    let mut cfg = ServerConfig::new("Dan", NORTH);
    cfg.port = port;
    let server = Arc::new(Server::start(cfg).expect("the host starts").0);
    let mut host = HostTable::new(server.clone(), env.clone(), Settings::default(), Some(NORTH));
    ctl.net_join_seat("Ann", "127.0.0.1", port, "", Some(SOUTH));
    let c = ctl.clone();
    let seated = wait_until(Duration::from_secs(10), move || {
        let s = c.shared.lock().unwrap();
        matches!(s.net.as_ref().map(|n| &n.role), Some(Role::Guest(g)) if g.connected && g.seat == Some(SOUTH))
    });
    check(seated, "(3) the guest is seated at South of the host's table", &mut fails);
    check(!keep_awake_on_a_desktop(&ctl), "(3) seated in the waiting room: nothing held yet", &mut fails);
    host.start_game();
    host.deal(Game::new_board(&env, 7).expect("board 7"));
    let c = ctl.clone();
    let dealt = wait_until(Duration::from_secs(10), move || c.shared.lock().unwrap().game.as_ref().is_some_and(|g| g.board.board_number == 7));
    check(dealt, "(3) the guest has the host's board 7", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        check(!biq_ui::awake::wanted(s.net.as_ref(), true), "(3) another player's copy at this table holds nothing (its main window does)", &mut fails);
    }
    let _ = std::fs::remove_file(fake.join("pid"));
    check(keep_awake_on_a_desktop(&ctl) && ctl.awake_state() == (true, true), "(3) the guest's game holds the screen awake", &mut fails);
    let pid = inhibitor_pid(&fake);
    check(pid.is_some_and(running), &format!("(3) the inhibitor runs ({pid:?})"), &mut fails);
    ctl.shutdown();
    check(ctl.awake_state() == (false, false), "(3) the program's end releases the hold", &mut fails);
    check(pid.is_some_and(|p| !running(p)), "(3) ... and the inhibitor has ended", &mut fails);

    server.stop();
    let _ = std::fs::remove_dir_all(&fake);
    println!("{} failures", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
