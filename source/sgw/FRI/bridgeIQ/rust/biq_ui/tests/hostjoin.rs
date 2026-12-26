// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use biq_core::models::*;
use biq_net::client::{Guest, GuestConfig};
use biq_ui::together::Role;
use biq_ui::{headless, pad, paths, Ctl, MainWindow};
use iq_sgwplay::pads::SharedPads;
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::rc::Rc;
use std::time::{Duration, Instant};

const W: u32 = 1280;
const H: u32 = 800;
const ADD: &str = "Add another player on this PC";

fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}

fn put(dir: &Path, name: &str, text: &str) {
    let _ = std::fs::create_dir_all(dir);
    let tmp = dir.join(format!("{name}.tmp"));
    let _ = std::fs::write(&tmp, text);
    let _ = std::fs::rename(&tmp, dir.join(name));
}

fn room_text(win: &MainWindow) -> String {
    let mut s = format!(
        "open={} host={} pick={}\ntitle={}\nhead={}\naddresses={}\nstatus={}\nerror={}\nadd_text={}\nadd_open={}\nadd_device={}\nadd_screen={}\nadd_note={}\n",
        win.get_room_open(),
        win.get_room_host(),
        win.get_room_pick(),
        win.get_room_title(),
        win.get_room_head(),
        win.get_room_addresses(),
        win.get_room_status(),
        win.get_room_error(),
        win.get_room_add_text(),
        win.get_room_add_open(),
        win.get_room_add_device(),
        win.get_room_add_screen(),
        win.get_room_add_note()
    );
    for r in win.get_room_seats().iter() {
        s += &format!("seat {} | {} | {}\n", r.seat, r.who, r.state);
    }
    s
}

fn shot(ad: &MinimalSoftwareWindow, dir: &Path, name: &str, text: &str, fails: &mut Vec<String>) {
    std::fs::write(dir.join(format!("{name}.txt")), text).unwrap();
    match headless::render_png(ad, W, H, &dir.join(format!("{name}.png"))) {
        Ok(()) => println!("ok   picture {name}.png"),
        Err(e) => fails.push(format!("render {name}: {e}")),
    }
}

fn guest_state(c: &Ctl) -> (Option<Seat>, Option<usize>, bool) {
    let s = c.shared.lock().unwrap();
    match s.net.as_ref().map(|n| &n.role) {
        Some(Role::Guest(g)) => (g.seat, g.people.iter().find(|(_, n)| n.is_none()).and_then(|(c, _)| "NESW".find(*c)), g.connected),
        _ => (None, None, false),
    }
}

fn new_window(pads: &[&str], attach: Option<&str>, salt: i64) -> (Rc<MinimalSoftwareWindow>, MainWindow, Ctl) {
    let adapter = headless::install(W, H);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), salt);
    win.window().dispatch_event(slint::platform::WindowEvent::WindowActiveChanged(true));
    let sp = SharedPads::new();
    for p in pads {
        sp.plug(p, &format!("Test pad {p}"));
    }
    pad::set_source(Box::new(sp));
    if let Some(a) = attach {
        ctl.pad_attach(a);
    }
    (adapter, win, ctl)
}

fn copy_main(dir: PathBuf) {
    let mine = env("SGW_PAD");
    let (_ad, win, ctl) = new_window(&[mine.as_str()], None, 23);
    let name = env("SGW_NAME");
    if !ctl.start_child(iq_sgwplay::local::child_role(7777)) {
        put(&dir, &format!("copy_{name}.txt"), "not a copy\n");
        biq_core::game::exit_clean(1)
    }
    let (c, w) = (ctl.clone(), win.as_weak());
    let t0 = Instant::now();
    let mut asked = Instant::now() - Duration::from_secs(5);
    let mut wrote = false;
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(40), move || {
        let Some(win) = w.upgrade() else { return };
        if dir.join("stop").exists() || t0.elapsed() > Duration::from_secs(150) {
            let _ = slint::quit_event_loop();
            return;
        }
        let (seat, free, connected) = guest_state(&c);
        if connected && seat.is_none() && asked.elapsed() > Duration::from_millis(800) {
            if let Some(f) = free {
                asked = Instant::now();
                c.room_seat(f);
            }
        }
        if let (Some(seat), false) = (seat, wrote) {
            wrote = true;
            let (is_copy, added) = {
                let s = c.shared.lock().unwrap();
                (s.child.is_some(), s.added_here)
            };
            let text = format!("seat={}\nas_copy={is_copy}\nadded_here={added}\nSGW_ROOM={}\nSGW_PAD={}\nSGW_JOIN={}\n{}", seat_to_char(seat), env("SGW_ROOM"), env("SGW_PAD"), env("SGW_JOIN"), room_text(&win));
            put(&dir, &format!("copy_{name}.txt"), &text);
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    biq_core::game::exit_clean(0);
}

fn guest_main(dir: PathBuf) {
    let (ad, win, ctl) = new_window(&["padg", "pad3"], Some("padg"), 29);
    ctl.start();
    let port: u16 = env("BIQ_HJ_PORT").parse().expect("port");
    let (c, w) = (ctl.clone(), win.as_weak());
    let t0 = Instant::now();
    let mut stage = 0;
    let mut since = Instant::now();
    let mut asked = Instant::now() - Duration::from_secs(5);
    let fails = Rc::new(RefCell::new(Vec::<String>::new()));
    let f2 = fails.clone();
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(40), move || {
        let Some(win) = w.upgrade() else { return };
        if dir.join("stop").exists() || t0.elapsed() > Duration::from_secs(150) {
            if stage < 6 {
                f2.borrow_mut().push(format!("the guest stopped in stage {stage} ({:?})\n{}", guest_state(&c), room_text(&win)));
            }
            let _ = slint::quit_event_loop();
            return;
        }
        let mut fails = f2.borrow_mut();
        match stage {
            0 => {
                c.open_lobby(Some("join"));
                c.lobby_without_setup();
                let addr = format!("127.0.0.1:{port}");
                if let Some(l) = c.shared.lock().unwrap().lobby.as_mut() {
                    l.set_address(&addr);
                    l.set_join_name("Gus");
                    l.set_join_password("wrong");
                    l.set_join_colour(2);
                }
                win.set_lobby_address(addr.as_str().into());
                win.set_lobby_join_name("Gus".into());
                win.set_lobby_join_password("wrong".into());
                c.show();
                since = Instant::now();
                stage = 1;
            }
            1 if since.elapsed() > Duration::from_millis(300) => {
                let v = c.shared.lock().unwrap().lobby.as_ref().map(|l| l.view()).unwrap();
                shot(&ad, &dir, "join_typed", &format!("{v:#?}"), &mut fails);
                common::check(!format!("{v:?}").contains(ADD), "the Join page (a typed address) has no 'Add another player'", &mut fails);
                c.lobby_finish();
                c.pad_attach("padg");
                stage = 2;
            }
            2 if win.get_room_open() && win.get_room_ask_password() => {
                since = Instant::now();
                stage = 3;
            }
            3 if since.elapsed() > Duration::from_millis(1300) => {
                shot(&ad, &dir, "guest_password_again", &room_text(&win), &mut fails);
                common::check(win.get_room_add_text().is_empty(), "no 'Add another' while the room asks for the password", &mut fails);
                c.room_password_retry("secret");
                stage = 4;
            }
            4 => {
                let (seat, free, connected) = guest_state(&c);
                if connected && seat.is_none() && asked.elapsed() > Duration::from_millis(800) {
                    if let Some(f) = free {
                        asked = Instant::now();
                        c.room_seat(f);
                    }
                }
                if seat.is_some() {
                    let saved = iq_sgwplay::hosts::load();
                    put(&dir, "guest_seated.txt", &format!("saved={saved:?}\n{}", room_text(&win)));
                    stage = 5;
                }
            }
            5 if dir.join("add_go").exists() && !win.get_room_add_text().is_empty() => {
                since = Instant::now();
                shot(&ad, &dir, "guest_room_link", &room_text(&win), &mut fails);
                c.room_add_toggle();
                c.room_add_name("Gia");
                let opened = room_text(&win);
                c.room_add_confirm();
                let envs = c.shared.lock().unwrap().added_envs.clone();
                put(&dir, "guest_added.txt", &format!("{opened}\nenvs={envs:?}\nafter={}\n", room_text(&win)));
                stage = 6;
            }
            _ => {}
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    let fails = fails.borrow().clone();
    put(&dir_of(), "guest_fails.txt", &fails.join("\n"));
    ctl.shutdown();
    biq_core::game::exit_clean(i32::from(!fails.is_empty()));
}

fn dir_of() -> PathBuf {
    PathBuf::from(env("BIQ_HJ_DIR"))
}

struct St {
    stage: usize,
    since: Instant,
    t0: Instant,
    port: u16,
    lin: Option<(Guest, std::sync::mpsc::Receiver<biq_net::client::GuestEvent>)>,
    guest: Option<Child>,
    fails: Vec<String>,
}

fn names(c: &Ctl) -> Vec<String> {
    let s = c.shared.lock().unwrap();
    match s.net.as_ref().map(|n| &n.role) {
        Some(Role::Host(h)) => {
            let mut v: Vec<String> = h.table.server.seat_map().into_iter().filter_map(|(_, n)| n).collect();
            v.sort();
            v
        }
        _ => vec![],
    }
}

fn main() {
    biq_ui::testenv::isolate();
    if let Some(role) = iq_sgwplay::local::child_role(7777) {
        biq_ui::local::isolate_child(&role);
        copy_main(dir_of());
        return;
    }
    if env("BIQ_HJ_ROLE") == "guest" {
        guest_main(dir_of());
        return;
    }
    let out = std::env::var("BIQ_HJ_SHOTS").map(PathBuf::from).unwrap_or_else(|_| biq_ui::testenv::real_home().join("sgw/out/hostjoin-1216/bridge"));
    std::fs::create_dir_all(&out).unwrap();
    let work = std::env::temp_dir().join(format!("biq_hostjoin_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let ts = work.join("tailscale.json");
    std::fs::write(&ts, r#"{"Self": {"HostName": "my-desk", "DNSName": "my-desk.example-tailnet.ts.net.", "TailscaleIPs": ["100.101.102.103"], "Online": true}, "Peer": {}}"#).unwrap();
    unsafe {
        std::env::set_var("BIQ_LAN", "0");
        std::env::set_var("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("SGW_SCREENS", "2");
        std::env::set_var("SGW_TAILSCALE_STATUS", &ts);
        std::env::set_var("BIQ_CHILD_EXE", std::env::current_exe().unwrap());
        std::env::set_var("BIQ_HJ_DIR", &out);
    }
    for f in ["stop", "add_go", "guest_seated.txt", "guest_added.txt", "guest_fails.txt", "copy_Ada.txt", "copy_Gia.txt"] {
        let _ = std::fs::remove_file(out.join(f));
    }
    iq_sgwplay::hosts::remember("my-desk");
    let (ad, win, ctl) = new_window(&["padh", "pad2"], Some("padh"), 31);
    ctl.start();
    let st = Rc::new(RefCell::new(St { stage: 0, since: Instant::now(), t0: Instant::now(), port: 0, lin: None, guest: None, fails: vec![] }));
    let timer = Timer::default();
    let (w, c, s2, out2) = (win.as_weak(), ctl.clone(), st.clone(), out.clone());
    timer.start(TimerMode::Repeated, Duration::from_millis(40), move || {
        let Some(win) = w.upgrade() else { return };
        let mut st = s2.borrow_mut();
        if st.t0.elapsed() > Duration::from_secs(150) {
            let s = format!("timed out in stage {} (host's list {:?})", st.stage, names(&c));
            st.fails.push(s);
            let _ = slint::quit_event_loop();
            return;
        }
        let St { stage, since, port, lin, guest, fails, .. } = &mut *st;
        match *stage {
            0 => {
                c.net_join("Hana", "127.0.0.1", 1, "");
                *stage = 1;
            }
            1 if !win.get_room_error().is_empty() => {
                let e = win.get_room_error().to_string();
                common::check(e.starts_with("Could not reach 127.0.0.1:1 on this computer: is the host game open and waiting?"), &format!("an address that does not answer, in the suite's words: {e:?}"), fails);
                shot(&ad, &out2, "join_unreachable", &room_text(&win), fails);
                c.net_leave_quiet();
                c.open_lobby(Some("host"));
                c.lobby_without_setup();
                *since = Instant::now();
                *stage = 2;
            }
            2 if since.elapsed() > Duration::from_millis(300) => {
                let v = c.shared.lock().unwrap().lobby.as_ref().map(|l| l.view()).unwrap();
                common::check(v.modes.len() == 2, &format!("two ways in: {:?}", v.modes), fails);
                common::check(!format!("{v:?}").contains(ADD) && !win.get_room_open(), "the Host page has no 'Add another player'", fails);
                common::check(win.get_lobby_mode_words().as_str() == v.mode_words && win.get_lobby_tell().as_str() == v.tell, "the page's words and what the host is told reach the panel", fails);
                shot(&ad, &out2, "host_setup", &format!("{v:#?}"), fails);
                c.close_lobby();
                c.open_lobby(Some("join"));
                c.lobby_without_setup();
                if let Some(l) = c.shared.lock().unwrap().lobby.as_mut() {
                    l.set_found(vec![iq_sgwplay::browser::FoundGame {
                        address: "192.168.1.20".into(),
                        port: 7777,
                        game: "bridgeiq".into(),
                        name: "Lin".into(),
                        title: "Bridge".into(),
                        joined: Some(1),
                        free: Some(2),
                        seen: Instant::now(),
                        colours: vec![],
                        release: None,
                        locked: true,
                    }]);
                }
                c.show();
                *since = Instant::now();
                *stage = 3;
            }
            3 if since.elapsed() > Duration::from_millis(300) => {
                let v = c.shared.lock().unwrap().lobby.as_ref().map(|l| l.view()).unwrap();
                common::check(v.found.len() >= 2 && v.found.iter().any(|f| f.contains("my-desk")), &format!("the Join list: the game heard and the address typed before: {:?}", v.found), fails);
                common::check(!format!("{v:?}").contains(ADD), "the Join page has no 'Add another player'", fails);
                common::check(win.get_lobby().extras.row_count() == 0, "the Join page has no 'More player' rows (players here are added in the room)", fails);
                shot(&ad, &out2, "join_list", &format!("{v:#?}"), fails);
                c.close_lobby();
                c.net_host_with("Hana", SOUTH, 0, "secret", vec![], false);
                *port = c.net_port().unwrap_or(0);
                *since = Instant::now();
                *stage = 4;
            }
            4 if win.get_room_open() && since.elapsed() > Duration::from_millis(300) => {
                let t = room_text(&win);
                common::check(win.get_room_add_text().as_str().contains(ADD) && !win.get_room_add_open(), &format!("the host's room has the quiet link, collapsed: {:?}", win.get_room_add_text()), fails);
                common::check(win.get_room_addresses().contains("my-desk"), &format!("the room reads out the Tailscale name: {:?}", win.get_room_addresses()), fails);
                shot(&ad, &out2, "host_room_link", &t, fails);
                c.room_add_toggle();
                *since = Instant::now();
                *stage = 5;
            }
            5 if since.elapsed() > Duration::from_millis(300) => {
                c.room_add_name("Ada");
                win.set_room_add_name("Ada".into());
                let t = room_text(&win);
                common::check(win.get_room_add_open() && win.get_room_add_device().contains("pad2"), &format!("opened: the free pad is offered ({:?})", win.get_room_add_device()), fails);
                shot(&ad, &out2, "host_room_add_open", &t, fails);
                c.room_add_confirm();
                let envs = c.shared.lock().unwrap().added_envs.clone();
                let e = envs.first().cloned().unwrap_or_default();
                let has = |k: &str, v: &str| e.iter().any(|(a, b)| a == k && b == v);
                common::check(
                    has("SGW_ROOM", "1") && has("SGW_JOIN", &format!("127.0.0.1:{port}")) && has("SGW_PASSWORD", "secret") && has("SGW_PAD", "pad2") && has("SGW_NAME", "Ada") && has("SGW_SEAT", "-1"),
                    &format!("Add starts a copy that joins the room as a guest (local::add_env): {e:?}"),
                    fails,
                );
                let mut cfg = GuestConfig::new("127.0.0.1", *port, "Lin", Some(WEST));
                cfg.password = "secret".into();
                *lin = Some(Guest::start(cfg));
                let mut cmd = Command::new(std::env::current_exe().unwrap());
                cmd.env("BIQ_HJ_ROLE", "guest").env("BIQ_HJ_PORT", port.to_string());
                *guest = Some(cmd.spawn().expect("the guest's window"));
                *stage = 6;
            }
            6 if names(&c) == ["Ada", "Gus", "Hana", "Lin"] && out2.join("guest_seated.txt").exists() => {
                *since = Instant::now();
                *stage = 7;
            }
            7 if since.elapsed() > Duration::from_millis(400) => {
                let t = room_text(&win);
                let rows: Vec<String> = win.get_room_seats().iter().map(|r| r.who.to_string()).collect();
                common::check(["Hana", "Ada", "Lin", "Gus"].iter().all(|n| rows.iter().any(|r| r.contains(n))), &format!("the host's room: one list of all four ({rows:?})"), fails);
                common::check(win.get_room_add_text().is_empty(), "no seat free: no link", fails);
                shot(&ad, &out2, "host_room_one_list", &t, fails);
                if let Some((g, _)) = lin.take() {
                    g.leave();
                }
                *stage = 8;
            }
            8 if names(&c) == ["Ada", "Gus", "Hana"] => {
                put(&out2, "add_go", "");
                *stage = 9;
            }
            9 if names(&c) == ["Ada", "Gia", "Gus", "Hana"] => {
                *since = Instant::now();
                *stage = 10;
            }
            10 if since.elapsed() > Duration::from_millis(400) => {
                shot(&ad, &out2, "host_room_guest_added", &room_text(&win), fails);
                println!("ok   the guest's PC added a second player: Hana, Ada, Gus and Gia in one list");
                put(&out2, "stop", "");
                let _ = slint::quit_event_loop();
            }
            _ => {}
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    let mut st = std::mem::replace(&mut *st.borrow_mut(), St { stage: 0, since: Instant::now(), t0: Instant::now(), port: 0, lin: None, guest: None, fails: vec![] });
    put(&out, "stop", "");
    let mut fails = std::mem::take(&mut st.fails);
    if let Some(mut g) = st.guest.take() {
        let t0 = Instant::now();
        let code = loop {
            if let Ok(Some(s)) = g.try_wait() {
                break s.code();
            }
            if t0.elapsed() > Duration::from_secs(30) {
                let _ = g.kill();
                let _ = g.wait();
                break None;
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        common::check(code == Some(0), &format!("the guest's window ended cleanly ({code:?}): {}", std::fs::read_to_string(out.join("guest_fails.txt")).unwrap_or_default().replace('\n', "; ")), &mut fails);
    }
    let read = |f: &str| std::fs::read_to_string(out.join(f)).unwrap_or_default();
    let ada = read("copy_Ada.txt");
    common::check(ada.contains("as_copy=false") && ada.contains("added_here=true") && ada.contains("SGW_ROOM=1") && ada.contains("SGW_PAD=pad2") && ada.contains("open=true"), &format!("Ada's copy is a guest of the room with its own pad: {}", ada.lines().take(6).collect::<Vec<_>>().join(" ")), &mut fails);
    common::check(ada.contains("add_text=\n"), "an added player's window offers no link of its own", &mut fails);
    let gus = read("guest_seated.txt");
    common::check(gus.lines().next().is_some_and(|l| l.contains("127.0.0.1:")), &format!("the typed address is kept for next time: {}", gus.lines().next().unwrap_or("")), &mut fails);
    let added = read("guest_added.txt");
    common::check(added.contains("\"SGW_PAD\", \"pad3\"") && added.contains("\"SGW_PASSWORD\", \"secret\"") && added.contains("(\"SGW_ROOM\", \"1\")"), "the guest's Add: pad3, the password it typed in the room, SGW_ROOM", &mut fails);
    let gia = read("copy_Gia.txt");
    common::check(gia.contains("SGW_PAD=pad3") && gia.contains("added_here=true"), "Gia's copy sat down from the guest's PC", &mut fails);
    ctl.shutdown();
    for f in &fails {
        println!("FAIL {f}");
    }
    println!("hostjoin: pictures and texts in {}", out.display());
    biq_core::game::exit_clean(i32::from(!fails.is_empty()));
}
