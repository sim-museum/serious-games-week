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

#[test]
fn pictures_of_watching() {
    let h = common::temp_dir("watch_shot_home");
    unsafe { iq_common::test_support::isolate_home(&h) };
    let (w, hh) = (1280u32, 720u32);
    let sw = kramnik_ui::shot::install(w, hh);
    let (win, st) = kramnik_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.set_data_dir(&common::temp_dir("watchshot"));
        a.preset = 1;
        a.seat_colour = "red".into();
        assert!(a.start_hosting("Ann", 0, Color::W, "", Some("127.0.0.1")));
    }
    let port = st.borrow().net_port();
    let mk = |name: &str, colour: &str, watch: bool| {
        let g = Rc::new(RefCell::new(App::new()));
        {
            let mut a = g.borrow_mut();
            a.set_data_dir(&common::temp_dir("watchshot_g"));
            a.seat_colour = colour.into();
            if watch { a.start_watching(name, "127.0.0.1", port, "") } else { a.start_joining(name, "127.0.0.1", port, "") }
        }
        g
    };
    let others: Vec<Rc<RefCell<App>>> = vec![mk("Bo", "sky", false)];
    let mut others = others;
    let step = |others: &[Rc<RefCell<App>>], until: &dyn Fn() -> bool| {
        let end = Instant::now() + Duration::from_secs(10);
        while !until() {
            assert!(Instant::now() < end, "timed out");
            kramnik_ui::pump_ui(&win, &st);
            for o in others {
                o.borrow_mut().pump();
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let rows = |a: &Rc<RefCell<App>>| a.borrow().room_view().map_or(0, |v| v.rows.len());
    step(&others, &|| rows(&st) == 2 && st.borrow().net.as_ref().is_some_and(|n| n.connected));
    others.push(mk("Cy", "green", true));
    step(&others, &|| rows(&st) == 3);
    others.push(mk("Dee", "", false));
    step(&others, &|| rows(&st) == 4 && rows(&others[1]) == 4 && others[2].borrow().watching());
    others[0].borrow_mut().room_ready();
    step(&others, &|| st.borrow().net.as_ref().is_some_and(|n| n.room.as_ref().is_some_and(|r| r.who[1].as_ref().is_some_and(|m| m.ready))));
    let dir = std::env::var("WATCH_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        let p = dir.join(name);
        kramnik_ui::shot::render_png(&sw, w, hh, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000, "{name}");
    };
    kramnik_ui::refresh(&win, &st);
    assert!(win.get_room_status().ends_with("2 watching."), "{}", win.get_room_status());
    shot("chess_watch_room_host.png");
    kramnik_ui::refresh(&win, &others[1]);
    assert_eq!(win.get_room_title().as_str(), "Kramnik Chess: watching Ann's table");
    shot("chess_watch_room_watcher.png");
    st.borrow_mut().room_ready();
    step(&others, &|| others[1].borrow().net.as_ref().is_some_and(|n| n.room.is_none()) && others[1].borrow().game.mode == kramnik::Mode::Net);
    for (i, san) in ["e4", "c5", "Nf3", "d6", "d4"].iter().enumerate() {
        let mover = if i % 2 == 0 { st.clone() } else { others[0].clone() };
        let m = mover.borrow().game.move_from_san(san).unwrap();
        mover.borrow_mut().play(m);
        step(&others, &|| others.iter().all(|o| o.borrow().game.history.len() == i + 1));
    }
    others[1].borrow_mut().click_square(12);
    kramnik_ui::refresh(&win, &others[1]);
    shot("chess_watch_board.png");
    kramnik_ui::refresh(&win, &st);
    shot("chess_watch_board_host.png");
    st.borrow_mut().leave_quietly();
    for o in &others {
        o.borrow_mut().leave_quietly();
    }
}
