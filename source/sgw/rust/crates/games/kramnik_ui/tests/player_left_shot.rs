// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use kramnik::Color;
use kramnik_ui::App;
use slint::ComponentHandle;

fn wait(win: &kramnik_ui::MainWindow, apps: &[&Rc<RefCell<App>>], secs: u64, what: &str, cond: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !cond() {
        assert!(Instant::now() < end, "timed out waiting for {what}");
        kramnik_ui::pump_ui(win, apps[0]);
        for a in &apps[1..] {
            a.borrow_mut().pump();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn play(a: &Rc<RefCell<App>>, san: &str) {
    let mut a = a.borrow_mut();
    let m = a.game.move_from_san(san).unwrap();
    a.play(m);
}

fn table(win: &kramnik_ui::MainWindow, st: &Rc<RefCell<App>>) -> Rc<RefCell<App>> {
    assert!(st.borrow_mut().start_hosting("Ann", 0, Color::W, "", Some("127.0.0.1")));
    let port = st.borrow().net_port();
    let guest = Rc::new(RefCell::new(App::new()));
    {
        let mut g = guest.borrow_mut();
        g.set_data_dir(&common::temp_dir("leftshot_g"));
        g.seat_colour = "sky".into();
        g.start_joining("Bo", "127.0.0.1", port, "");
    }
    wait(win, &[st, &guest], 10, "the room", || guest.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_some()));
    st.borrow_mut().room_ready();
    guest.borrow_mut().room_ready();
    wait(win, &[st, &guest], 10, "the board", || guest.borrow().net.as_ref().is_some_and(|n| n.room.is_none()) && st.borrow().net.as_ref().is_some_and(|n| n.room.is_none()));
    for (i, san) in ["e4", "e5", "Nf3"].iter().enumerate() {
        play(if i % 2 == 0 { st } else { &guest }, san);
        wait(win, &[st, &guest], 5, san, || st.borrow().game.history.len() == i + 1 && guest.borrow().game.history.len() == i + 1);
    }
    guest
}

#[test]
fn pictures_of_the_offer_after_a_player_left() {
    let h = std::env::temp_dir().join(format!("kramnik_ui_left_shot_home_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&h);
        std::env::set_var("SGW_RECONNECT_MS", "1500");
        std::env::set_var("KRAMNIK_POSTGAME", "0");
    }
    let (w, hh) = (1280u32, 800u32);
    let sw = kramnik_ui::shot::install(w, hh);
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("leftshot"));
        a.preset = 2;
        a.seat_colour = "red".into();
        a.choose_controls(iq_sgwplay::controls::Controls::Keyboard);
    }
    let dir = std::env::var("KRAMNIK_LEFT_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        let p = dir.join(name);
        kramnik_ui::shot::render_png(&sw, w, hh, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };

    let guest = table(&win, &st);
    guest.borrow_mut().leave_network();
    wait(&win, &[&st], 5, "the host's offer", || st.borrow().left_prompt_up());
    kramnik_ui::refresh(&win, &st);
    assert!(win.get_lp_open() && !win.get_lp_keys().contains("Pad"));
    shot("chess_host_guest_left_keyboard.png");
    st.borrow_mut().choose_controls(iq_sgwplay::controls::Controls::Pad);
    st.borrow_mut().left_key(&char::from(slint::platform::Key::RightArrow).to_string());
    kramnik_ui::refresh(&win, &st);
    assert!(win.get_lp_keys().contains("D-pad") && !win.get_lp_keys().contains("Enter") && win.get_lp_sel() == 1, "{}", win.get_lp_keys());
    shot("chess_host_guest_left_pad_quit_framed.png");
    st.borrow_mut().choose_controls(iq_sgwplay::controls::Controls::Keyboard);
    st.borrow_mut().left_key("c");
    kramnik_ui::refresh(&win, &st);
    assert!(!win.get_lp_open());

    let guest = table(&win, &st);
    st.borrow().net.as_ref().unwrap().link.cut();
    let dead = st.borrow_mut().net.take();
    drop(dead);
    guest.borrow_mut().pump();
    wait(&win, &[&st, &guest], 8, "the guest's offer", || guest.borrow().left_prompt_up());
    kramnik_ui::refresh(&win, &guest);
    assert!(win.get_lp_open() && win.get_lp_title() == "Ann lost the connection");
    shot("chess_guest_host_lost.png");
    guest.borrow_mut().left_choose(0);
}
