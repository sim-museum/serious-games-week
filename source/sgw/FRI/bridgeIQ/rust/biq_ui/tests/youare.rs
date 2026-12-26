// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_net::client::{Guest, GuestConfig};
use biq_ui::youare::COLOURS;
use biq_ui::{headless, pad, paths, Ctl, MainWindow};
use iq_sgwplay::pads::SharedPads;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

struct St {
    stage: usize,
    t0: Instant,
    since: Instant,
    guest: Option<Guest>,
    card_at: Option<Instant>,
    fails: Vec<String>,
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 860u32);
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let home = std::env::temp_dir().join(format!("biq_youare_{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", home.join("log"));
        std::env::set_var("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("SGW_CHILD", "1");
        std::env::remove_var("SGW_PLAN");
        std::env::remove_var("SGW_LOBBY");
    }
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let pads = SharedPads::new();
    pads.plug("p1", "Pad one");
    pad::set_source(Box::new(pads.clone()));
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    use slint::platform::WindowEvent;
    win.window().dispatch_event(WindowEvent::WindowActiveChanged(true));
    let mut fails: Vec<String> = vec![];

    ctl.start();
    check(win.get_ya_label().is_empty() && !win.get_ya_card_open() && !win.get_ya_players_open(), "playing alone: no label, no card, no players view", &mut fails);
    let used = win.invoke_key("\t".into(), false, false, false, false, false, false);
    check(!used && !win.get_ya_players_open(), "playing alone: Tab is not taken", &mut fails);

    let port = free_port();
    let plan = format!(
        r#"{{"game":"bridgeiq","mode":"host","port":{port},"name":"Dana","seats":[{{"index":0,"kind":"net"}},{{"index":1,"kind":"ai"}},{{"index":2,"kind":"here","device":"keyboard","screen":0}},{{"index":3,"kind":"ai"}}]}}"#
    );
    let plan = iq_sgwplay::seats::plan_from_text(&plan).expect("a plan");
    ctl.apply_plan(&plan);

    let st = Rc::new(RefCell::new(St { stage: 0, t0: Instant::now(), since: Instant::now(), guest: None, card_at: None, fails: vec![] }));
    let timer = Timer::default();
    let (w, c, p, s2, ad, sh) = (win.as_weak(), ctl.clone(), pads.clone(), st.clone(), adapter.clone(), shots.clone());
    timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(win) = w.upgrade() else { return };
        let mut st = s2.borrow_mut();
        let shot = |name: &str| {
            if let Some(d) = &sh {
                let _ = headless::render_png(&ad, size.0, size.1, &d.join(format!("u7d_youare_{name}.png")));
            }
        };
        if st.t0.elapsed() > Duration::from_secs(120) {
            let s = format!("timed out in stage {}", st.stage);
            st.fails.push(s);
            let _ = slint::quit_event_loop();
            return;
        }
        let mut f = std::mem::take(&mut st.fails);
        let key = |t: &str| win.invoke_key(t.into(), false, false, false, false, false, false);
        match st.stage {
            0 if st.t0.elapsed() > Duration::from_millis(800) => {
                let mut cfg = GuestConfig::new("127.0.0.1", port, "Gus", Some(biq_core::models::NORTH));
                cfg.password = String::new();
                let (g, _rx) = Guest::start(cfg);
                st.guest = Some(g);
                st.stage = 1;
            }
            1 if win.get_room_open() => {
                let seats = win.get_room_seats();
                let north = seats.row_data(0).map(|r| r.who.to_string()).unwrap_or_default();
                if north.contains("Gus") {
                    check(win.get_ya_label() == "Dana: South" && win.get_win_title().contains("Dana: South") && !win.get_ya_card_open(), "in the waiting room the top label and the window title already show the name (PO 12-11), no card yet", &mut f);
                    win.invoke_room_start();
                    st.stage = 2;
                    st.since = Instant::now();
                }
            }
            2 if c.info().0.is_some() && !win.get_room_open() => {
                st.card_at = Some(Instant::now());
                check(win.get_ya_label() == "Dana: South", &format!("the label: Dana: South ({})", win.get_ya_label()), &mut f);
                let want = COLOURS[2];
                let got = win.get_ya_colour();
                check(((want >> 16) as u8, (want >> 8) as u8, want as u8) == (got.red(), got.green(), got.blue()), "the label is in South's colour", &mut f);
                check(win.get_ya_card_open() && win.get_ya_seat() == "South" && win.get_ya_name() == "Dana", "the card is up at the start: You are South (Dana)", &mut f);
                check(win.get_ya_controls().row_count() == 5, "the card lists the keyboard's controls", &mut f);
                shot("card");
                st.stage = 3;
            }
            3 => {
                check(key("\t"), "Tab at a table is taken", &mut f);
                check(win.get_ya_players_open(), "Tab held: the players view", &mut f);
                let rows: Vec<(String, String, String)> = win.get_ya_players().iter().map(|r| (r.place.to_string(), r.name.to_string(), r.how.to_string())).collect();
                check(rows.len() == 4 && rows[0] == ("North".into(), "Gus".into(), "playing".into()) && rows[2] == ("South".into(), "Dana".into(), "playing".into()) && rows[1].2 == "the computer", &format!("the view lists the four seats and who is at them ({rows:?})"), &mut f);
                shot("players");
                win.invoke_key_released("\t".into());
                check(!win.get_ya_players_open(), "Tab let go: the view goes", &mut f);
                st.stage = 4;
                st.since = Instant::now();
            }
            4 if st.card_at.is_some_and(|t| t.elapsed() > Duration::from_millis(8300)) => {
                check(!win.get_ya_card_open(), "the card goes after 8 seconds", &mut f);
                check(!win.get_ya_label().is_empty(), "the label stays", &mut f);
                c.pad_attach("p1");
                p.press("p1", "lb");
                c.pad_tick(Instant::now());
                p.press("p1", "rb");
                c.pad_tick(Instant::now());
                check(win.get_ya_players_open(), "LB + RB: the players view", &mut f);
                check(win.get_ya_controls().row_count() == 8, "with the pad's controls under it", &mut f);
                p.press("p1", "up");
                c.pad_tick(Instant::now());
                check(!win.get_ya_players_open(), "the next press of a button puts it away", &mut f);
                if let Some(g) = st.guest.take() {
                    g.leave();
                }
                st.stage = 5;
                st.since = Instant::now();
            }
            5 if win.get_ya_banner().contains("left") => {
                let b = win.get_ya_banner().to_string();
                check(b == "Gus left; the computer plays North", &format!("the banner: {b}"), &mut f);
                check(win.get_status_text().contains("Gus left"), &format!("and the status line says it too ({})", win.get_status_text()), &mut f);
                shot("banner");
                st.stage = 6;
                st.since = Instant::now();
            }
            6 if st.since.elapsed() > Duration::from_millis(1500) => {
                check(win.get_status_text().contains("Gus left"), &format!("1.5 s later the status line still says who left ({})", win.get_status_text()), &mut f);
                st.stage = 7;
            }
            7 if st.since.elapsed() > Duration::from_millis(6800) => {
                check(win.get_ya_banner().is_empty() && !win.get_status_text().contains("Gus left"), &format!("the banner gone, the status line is the table's own again ({})", win.get_status_text()), &mut f);
                let _ = slint::quit_event_loop();
                st.stage = 8;
            }
            5 if st.since.elapsed() > Duration::from_secs(20) => {
                f.push("no banner after the guest left".into());
                let _ = slint::quit_event_loop();
            }
            _ => {}
        }
        st.fails = f;
    });
    slint::run_event_loop().unwrap();
    let fails_all: Vec<String> = fails.into_iter().chain(st.borrow().fails.clone()).collect();
    let _ = std::fs::remove_dir_all(&home);
    println!("{}", if fails_all.is_empty() { "YOU ARE TEST PASSED" } else { "YOU ARE TEST FAILED" });
    biq_core::game::exit_clean(if fails_all.is_empty() { 0 } else { 1 });
}
