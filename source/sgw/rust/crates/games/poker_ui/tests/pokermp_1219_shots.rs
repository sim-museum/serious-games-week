// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::App;
use slint::{ComponentHandle, Model};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn home() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_pokermp_shots_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
        std::env::set_var("XDG_DATA_HOME", dir.join(".local/share"));
        std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("POKER_NO_OPEN", "1");
        std::env::set_var("POKERIQ_SEED", "7");
    }
    dir
}

fn join(a: &mut App, port: u16, name: &str, colour: usize) {
    a.think_ms = 0;
    a.lan_beacon = false;
    a.open_lobby(Some("join"));
    a.lobby.as_mut().unwrap().without_setup();
    let l = a.lobby.as_mut().unwrap();
    l.set_address(&format!("127.0.0.1:{port}"));
    l.set_join_name(name);
    l.set_join_colour(colour);
    a.lobby_finish();
}

#[test]
fn four_people_stats_screens() {
    let dir = home();
    let out = std::env::var_os("POKERMP_SHOTS").map(PathBuf::from).unwrap_or_else(|| dir.join("shots"));
    std::fs::create_dir_all(&out).unwrap();
    let tag = std::env::var("POKERMP_TAG").unwrap_or_else(|_| "now".into());
    let (w, h) = (1920u32, 1080u32);
    let sw = poker_ui::shot::install(w, h);
    let host = Rc::new(RefCell::new(App::new(41)));
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    {
        let mut a = host.borrow_mut();
        a.think_ms = 0;
        a.lan_beacon = false;
        a.open_lobby(Some("host"));
        a.lobby.as_mut().unwrap().without_setup();
        let l = a.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "host");
        l.set_colour(0, 0);
        l.set_others(3);
        l.set_computers(0);
        a.lobby_finish();
        assert!(a.sess_server_running(), "{}", a.message);
    }
    let port = host.borrow().sess_server_port();
    let (win, g2) = poker_ui::build_seeded(42);
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().unwrap();
    let g3 = Rc::new(RefCell::new(App::new(43)));
    let g4 = Rc::new(RefCell::new(App::new(44)));
    let apps = [("host", host.clone()), ("guest2", g2.clone()), ("guest3", g3.clone()), ("guest4", g4.clone())];
    let pump = |n: usize| {
        for _ in 0..n {
            for (_, a) in &apps {
                a.borrow_mut().pump_net();
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    let t0 = Instant::now();
    for (k, (name, a)) in apps.iter().enumerate().skip(1) {
        join(&mut a.borrow_mut(), port, name, k);
        while !a.borrow().is_guest() {
            pump(1);
            assert!(t0.elapsed() < Duration::from_secs(40), "{name} never seated: {}", a.borrow().message);
        }
        pump(10);
    }
    pump(30);
    let t = Instant::now();
    loop {
        pump(1);
        for (_, a) in &apps {
            if a.borrow().new_hand_enabled() {
                a.borrow_mut().new_hand();
            }
        }
        if apps.iter().all(|(_, a)| a.borrow().in_hand) {
            break;
        }
        assert!(t.elapsed() < Duration::from_secs(30), "no hand dealt: {}", host.borrow().message);
    }
    pump(20);
    let mut raised = [false; 4];
    let t = Instant::now();
    while host.borrow().in_hand {
        assert!(t.elapsed() < Duration::from_secs(120), "the hand never ended: {}", host.borrow().message);
        pump(1);
        for (name, a) in &apps {
            let mut x = a.borrow_mut();
            if !x.hero_turn() {
                continue;
            }
            let street = match x.snap.board.len() {
                0 => 0,
                3 => 1,
                4 => 2,
                _ => 3,
            };
            let owes = x.snap.to_call(poker_ui::session::HERO) > 0;
            match (*name, street) {
                ("host", 0 | 1) if !raised[street] => {
                    raised[street] = true;
                    x.raise_open();
                    x.raise_ok();
                    x.confirm_ok();
                }
                ("guest2", 0) if owes => x.fold(),
                ("guest3", 1) if owes => x.fold(),
                _ => x.primary(),
            }
            x.confirm_ok();
        }
    }
    pump(80);
    for (name, a) in &apps {
        a.borrow_mut().summary_open = true;
        win.set_summary_stats(true);
        poker_ui::sync(&win, a);
        let mut text = String::new();
        for s in win.get_summary().iter() {
            text.push_str(&format!("== {} | {} | {}\n", s.title, s.board, s.pot));
            for r in s.rows.iter() {
                text.push_str(&format!("  row {} shown={} hand='{}' eq='{}' result='{}' lean='{}'\n", r.name, r.shown, r.hand, r.eq, r.result, r.lean_text));
            }
            text.push_str(&format!("  out: {}\n  actions: {}\n", s.out, s.actions.replace('\n', " / ")));
        }
        text.push_str(&format!("aids: {}\n", a.borrow().assists_banner().replace('\n', " / ")));
        let base = out.join(format!("{tag}_{name}_stats"));
        std::fs::write(base.with_extension("txt"), &text).unwrap();
        poker_ui::shot::render_png(&sw, w, h, base.with_extension("png").to_str().unwrap()).unwrap();
        eprintln!("---- {name}\n{text}");
        a.borrow_mut().summary_open = false;
    }
    for (_, a) in &apps {
        a.borrow_mut().leave_network();
    }
}
