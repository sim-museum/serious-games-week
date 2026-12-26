// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Settings;
use biq_core::models::{EAST, NORTH, SOUTH, WEST};
use biq_net::client::{Guest, GuestConfig};
use biq_net::host::HostTable;
use biq_net::server::{Server, ServerConfig};
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

struct St {
    stage: usize,
    t0: Instant,
    since: Instant,
    guest: Option<Guest>,
    other: Option<(HostTable, std::sync::mpsc::Receiver<biq_net::server::ServerEvent>)>,
    fails: Vec<String>,
    shots: usize,
}

fn dump(win: &MainWindow) -> String {
    let seats = win.get_room_seats();
    let mut s = format!(
        "open={} host={} pick={} can_start={}\ntitle={}\nhead={}\naddresses={}\nstatus={}\nerror={}\n",
        win.get_room_open(),
        win.get_room_host(),
        win.get_room_pick(),
        win.get_room_can_start(),
        win.get_room_title(),
        win.get_room_head(),
        win.get_room_addresses(),
        win.get_room_status(),
        win.get_room_error()
    );
    for r in seats.iter() {
        s += &format!("seat {} | {} | {}\n", r.seat, r.who, r.state);
    }
    s
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1280u32, 720u32);
    let dir = std::env::var("BIQ_ROOM_SHOTS").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir().join(format!("biq_room_shot_{}", std::process::id())));
    std::fs::create_dir_all(&dir).unwrap();
    let home = std::env::temp_dir().join(format!("biq_room_shot_home_{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("BIQ_LOG_DIR", home.join("log"));
        std::env::set_var("BIQ_LAN", "0");
        std::env::set_var("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("SGW_CHILD", "1");
        std::env::remove_var("SGW_PLAN");
        std::env::remove_var("SGW_LOBBY");
    }
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    win.window().dispatch_event(slint::platform::WindowEvent::WindowActiveChanged(true));
    ctl.start();

    let st = Rc::new(RefCell::new(St { stage: 0, t0: Instant::now(), since: Instant::now(), guest: None, other: None, fails: vec![], shots: 0 }));
    let timer = Timer::default();
    let (w, c, s2, ad, dir2) = (win.as_weak(), ctl.clone(), st.clone(), adapter.clone(), dir.clone());
    timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(win) = w.upgrade() else { return };
        let mut st = s2.borrow_mut();
        if st.t0.elapsed() > Duration::from_secs(60) {
            let s = format!("timed out in stage {}", st.stage);
            st.fails.push(s);
            let _ = slint::quit_event_loop();
            return;
        }
        if let Some((t, rx)) = st.other.as_mut() {
            while let Ok(ev) = rx.try_recv() {
                t.on_event(&ev);
            }
        }
        let mut shot = |st: &mut St, name: &str, win: &MainWindow| {
            std::fs::write(dir2.join(format!("room_{name}.txt")), dump(win)).unwrap();
            if let Err(e) = headless::render_png(&ad, size.0, size.1, &dir2.join(format!("room_{name}.png"))) {
                st.fails.push(format!("render {name}: {e}"));
            }
            st.shots += 1;
            println!("ok   picture room_{name}");
        };
        match st.stage {
            0 => {
                c.net_host_with("Dana", SOUTH, 47931, "", vec![EAST], false);
                st.stage = 1;
                st.since = Instant::now();
            }
            1 if st.since.elapsed() > Duration::from_millis(300) => {
                let cfg = GuestConfig::new("127.0.0.1", 47931, "Gus", Some(NORTH));
                let (g, _rx) = Guest::start(cfg);
                st.guest = Some(g);
                st.stage = 2;
            }
            2 if win.get_room_open() && win.get_room_seats().row_data(0).is_some_and(|r| r.who.contains("Gus")) => {
                st.since = Instant::now();
                st.stage = 3;
            }
            3 if st.since.elapsed() > Duration::from_millis(200) => {
                shot(&mut st, "host", &win);
                if let Some(g) = st.guest.take() {
                    g.leave();
                }
                c.net_leave_quiet();
                let mut cfg = ServerConfig::new("Ann", WEST);
                cfg.port = 47932;
                cfg.closed = vec![EAST];
                let (server, rx) = Server::start(cfg).expect("the second table");
                let table = HostTable::new(Arc::new(server), paths::find_env().expect("env"), Settings::default(), Some(WEST));
                st.other = Some((table, rx));
                c.net_join("Gus", "127.0.0.1", 47932, "");
                st.stage = 4;
            }
            4 if win.get_room_open() && win.get_room_pick() && win.get_room_status().contains("Click an empty seat") => {
                st.since = Instant::now();
                st.stage = 5;
            }
            5 if st.since.elapsed() > Duration::from_millis(200) => {
                shot(&mut st, "guest_pick", &win);
                c.room_seat(SOUTH as usize);
                st.stage = 6;
            }
            6 if win.get_room_status().starts_with("Seated at") => {
                st.since = Instant::now();
                st.stage = 7;
            }
            7 if st.since.elapsed() > Duration::from_millis(200) => {
                shot(&mut st, "guest_seated", &win);
                c.net_leave_quiet();
                let mut cfg = ServerConfig::new("Ann", WEST);
                cfg.port = 47933;
                cfg.password = "fish".into();
                let (server, rx) = Server::start(cfg).expect("the third table");
                let table = HostTable::new(Arc::new(server), paths::find_env().expect("env"), Settings::default(), Some(WEST));
                st.other = Some((table, rx));
                c.net_join("Gus", "127.0.0.1", 47933, "");
                st.stage = 8;
            }
            8 if win.get_room_ask_password() => {
                if win.get_room_password_why().as_str() != iq_sgwplay::joinauth::NEEDS || !win.get_room_error().is_empty() {
                    st.fails.push(format!("the room asks with the reason: {:?} / {:?}", win.get_room_password_why(), win.get_room_error()));
                }
                st.since = Instant::now();
                st.stage = 9;
            }
            9 if st.since.elapsed() > Duration::from_millis(200) => {
                shot(&mut st, "guest_password", &win);
                c.room_password_retry("fish");
                st.stage = 10;
            }
            10 if !win.get_room_ask_password() && win.get_room_pick() && win.get_room_status().contains("Click an empty seat") => {
                println!("ok   the right password: the seat board");
                c.net_leave_quiet();
                let _ = slint::quit_event_loop();
            }
            _ => {}
        }
    });
    slint::run_event_loop().unwrap();
    drop(timer);
    let st = st.borrow();
    for f in &st.fails {
        println!("FAIL {f}");
    }
    println!("room_shot: {} pictures in {}", st.shots, dir.display());
    biq_core::game::exit_clean(if st.fails.is_empty() && st.shots == 4 { 0 } else { 1 });
}
