// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use biq_core::models::*;
use biq_ui::together::Role;
use biq_ui::{headless, local, pad, paths, Ctl, MainWindow};
use iq_sgwplay::pads::SharedPads;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}

fn put(dir: &Path, name: &str, text: &str) {
    let _ = std::fs::create_dir_all(dir);
    let tmp = dir.join(format!("{name}.tmp"));
    let _ = std::fs::write(&tmp, text);
    let _ = std::fs::rename(&tmp, dir.join(name));
}

fn window(role: &str, copy: bool) {
    let dir = PathBuf::from(env("BIQ_JP_DIR"));
    let adapter = headless::install(1200, 800);
    let _ = adapter;
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 11);
    let pads = SharedPads::new();
    let mine = if copy { env("SGW_PAD") } else { "padj".to_string() };
    pads.plug(&mine, "Test pad");
    pad::set_source(Box::new(pads.clone()));
    if copy {
        assert!(ctl.start_child(iq_sgwplay::local::child_role(7777)));
    } else {
        let plan = format!(
            r#"{{"game":"bridgeiq","mode":"join","address":"127.0.0.1:{}","name":"Joe","seats":[{{"index":0,"kind":"ai"}},{{"index":1,"kind":"ai"}},{{"index":2,"kind":"ai"}},{{"index":3,"kind":"ai"}}],"extra":[{{"index":0,"kind":"here","device":"pad7","screen":1,"name":"Pat"}}]}}"#,
            env("BIQ_JP_PORT")
        );
        let plan = iq_sgwplay::seats::plan_from_text(&plan).expect("a plan");
        ctl.apply_plan(&plan);
        ctl.pad_attach("padj");
    }
    let (c, p, w, role) = (ctl.clone(), pads.clone(), win.as_weak(), role.to_string());
    let t0 = Instant::now();
    let mut pressed = false;
    let mut wrote = false;
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(win) = w.upgrade() else { return };
        if dir.join("stop").exists() || t0.elapsed() > Duration::from_secs(60) {
            let _ = slint::quit_event_loop();
            return;
        }
        if t0.elapsed().as_millis() % 1000 < 40 {
            let s = c.shared.lock().unwrap();
            let st = s.net.as_ref().map(|n| format!("room={} status={} error={}", n.room, n.room_status, n.room_error)).unwrap_or_else(|| format!("no net; note={}", s.note.status));
            put(&dir, &format!("status_{role}.txt"), &format!("{st}\nlobby={} room_open={} pick={}\n", win.get_lobby_open(), win.get_room_open(), win.get_room_pick()));
        }
        if !copy && !pressed && win.get_room_open() && win.get_room_pick() {
            let seats = win.get_room_seats();
            if (0..seats.row_count()).any(|i| seats.row_data(i).is_some_and(|r| r.state == 0)) {
                pressed = true;
                p.press("padj", "a");
                c.pad_tick(Instant::now());
            }
        }
        let seat = {
            let s = c.shared.lock().unwrap();
            match s.net.as_ref().map(|n| &n.role) {
                Some(Role::Guest(g)) => g.seat,
                _ => None,
            }
        };
        if let (Some(seat), false) = (seat, wrote) {
            wrote = true;
            let text = format!("seat={}\nargs=SGW_SEAT:{} SGW_JOIN:{} SGW_PAD:{} SGW_NAME:{} SGW_CHILD:{}\nis_copy={}\n", seat_to_char(seat), env("SGW_SEAT"), env("SGW_JOIN"), env("SGW_PAD"), env("SGW_NAME"), env("SGW_CHILD"), copy);
            put(&dir, &format!("{role}.txt"), &text);
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    ctl.shutdown();
    biq_core::game::exit_clean(0);
}

fn main() {
    biq_ui::testenv::isolate();
    if let Some(role) = iq_sgwplay::local::child_role(7777) {
        local::isolate_child(&role);
        window("copy", true);
        return;
    }
    if env("BIQ_JP_ROLE") == "joiner" {
        window("joiner", false);
        return;
    }
    let mut fails = vec![];
    let home_real = biq_ui::testenv::real_home();
    let base = home_real.join("sgw/out").join(format!("u6c_jp_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let scratch_home = base.join("home");
    std::fs::create_dir_all(&scratch_home).unwrap();
    let mut host = common::start_host(SOUTH, vec![WEST], "");
    let envr = paths::find_env().expect("the data folder");
    let mut cmd = Command::new(std::env::current_exe().unwrap());
    cmd.env("BIQ_JP_ROLE", "joiner")
        .env("BIQ_JP_DIR", &base)
        .env("BIQ_JP_PORT", host.port.to_string())
        .env("HOME", &scratch_home)
        .env("XDG_CONFIG_HOME", scratch_home.join(".config"))
        .env("BIQ_DATA_DIR", &envr.data_dir)
        .env("BIQ_LOG_DIR", base.join("log_joiner"))
        .env("BIQ_CHILD_EXE", std::env::current_exe().unwrap())
        .env("BIQ_LAN", "0")
        .env("SGW_SCREENS", "2")
        .env("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1")
        .env("IQ_LLM_KEEP_WARM", "0")
        .env_remove("SGW_CHILD")
        .env_remove("SGW_PLAN")
        .env_remove("SGW_LOBBY");
    if let Some(l) = paths::dev_learned_dir() {
        cmd.env("BIQ_LEARNED_INFER_DIR", l);
    }
    let mut joiner = cmd.spawn().expect("the person's window");
    let seated = host.wait_seated(2, Duration::from_secs(60));
    common::check(seated, "two guests sat down: the person's window and its pad player's copy", &mut fails);
    let t0 = Instant::now();
    while t0.elapsed() < Duration::from_secs(20) && !(base.join("joiner.txt").exists() && base.join("copy.txt").exists()) {
        host.pump(Duration::from_millis(50));
    }
    let map = host.table.server.seat_map();
    let name_at = |c: char| map.iter().find(|(x, _)| *x == c).and_then(|(_, n)| n.clone()).unwrap_or_default();
    println!("(seats: N {:?} E {:?} S {:?} W {:?})", name_at('N'), name_at('E'), name_at('S'), name_at('W'));
    common::check(name_at('N') == "Joe", "the person's window took the first free seat, North, with the pad's A", &mut fails);
    common::check(name_at('E') == "Pat", "the pad player's copy took the next free seat, East", &mut fails);
    let copy = std::fs::read_to_string(base.join("copy.txt")).unwrap_or_default();
    common::check(copy.contains("seat=E") && copy.contains("SGW_SEAT:-1") && copy.contains(&format!("SGW_JOIN:127.0.0.1:{}", host.port)) && copy.contains("SGW_PAD:pad7") && copy.contains("SGW_NAME:Pat") && copy.contains("SGW_CHILD:1"), &format!("the copy was started for the join plan's extra pad (any free seat, the host's address, pad7, Pat): {}", copy.replace('\n', " ")), &mut fails);
    put(&base, "stop", "");
    let code = loop {
        if let Ok(Some(st)) = joiner.try_wait() {
            break st.code();
        }
        if t0.elapsed() > Duration::from_secs(90) {
            let _ = joiner.kill();
            let _ = joiner.wait();
            break None;
        }
        host.pump(Duration::from_millis(50));
    };
    common::check(code == Some(0), &format!("the person's window ended cleanly ({code:?})"), &mut fails);
    common::check(!scratch_home.join("sgw/Bridge").exists(), "nothing in ~/sgw/Bridge (scratch HOME)", &mut fails);
    if fails.is_empty() {
        let _ = std::fs::remove_dir_all(&base);
    }
    println!("{}", if fails.is_empty() { "JOIN PADS TEST PASSED" } else { "JOIN PADS TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
