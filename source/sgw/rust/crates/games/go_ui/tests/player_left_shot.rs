// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go_ui::App;
use slint::ComponentHandle;

fn wait(win: &go_ui::MainWindow, st: &Rc<RefCell<App>>, others: &[&Rc<RefCell<App>>], secs: u64, what: &str, cond: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !cond() {
        assert!(Instant::now() < end, "timed out waiting for {what}");
        go_ui::tick(win, st);
        for a in others {
            a.borrow_mut().step();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn depth(a: &App) -> usize {
    a.game.tree.nodes_from_root(a.game.current).len() - 1
}

fn table(win: &go_ui::MainWindow, st: &Rc<RefCell<App>>) -> Rc<RefCell<App>> {
    let port = st.borrow_mut().net_host("Ann", 0, "B", "", "127.0.0.1").unwrap();
    let guest = Rc::new(RefCell::new(App::new()));
    guest.borrow_mut().engine_allowed = false;
    guest.borrow_mut().net_join("Bo", "127.0.0.1", port, "").unwrap();
    wait(win, st, &[&guest], 10, "the game", || st.borrow().net_in_game() && guest.borrow().net_in_game());
    for (i, (x, y)) in [(1, 1), (3, 3), (5, 5)].into_iter().enumerate() {
        let who = if i % 2 == 0 { st } else { &guest };
        assert!(who.borrow_mut().play_at(x, y));
        wait(win, st, &[&guest], 5, "the move", || depth(&st.borrow()) == i + 1 && depth(&guest.borrow()) == i + 1);
    }
    guest
}

#[test]
fn pictures_of_the_offer_after_a_player_left() {
    unsafe {
        iq_common::test_support::scratch_home(module_path!());
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("SGW_RECONNECT_MS", "1500");
    }
    let (w, hh) = (1280u32, 800u32);
    let sw = go_ui::shot::install(w, hh);
    let (win, st) = go_ui::build();
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
        a.controls = iq_sgwplay::controls::Controls::Keyboard;
    }
    let dir = std::env::var("GO_LEFT_SHOT_DIR").map(std::path::PathBuf::from).unwrap_or_else(|_| std::env::temp_dir());
    std::fs::create_dir_all(&dir).unwrap();
    let shot = |name: &str| {
        let p = dir.join(name);
        go_ui::shot::render_png(&sw, w, hh, &p.to_string_lossy()).unwrap();
        assert!(std::fs::metadata(&p).unwrap().len() > 10_000);
    };

    let guest = table(&win, &st);
    guest.borrow_mut().net_leave();
    wait(&win, &st, &[], 5, "the host's offer", || st.borrow().left_prompt_up());
    go_ui::refresh(&win, &st);
    assert!(win.get_lp_open() && !win.get_lp_keys().contains("Pad"));
    shot("go_host_guest_left_keyboard.png");
    st.borrow_mut().controls = iq_sgwplay::controls::Controls::Pad;
    st.borrow_mut().left_pad("right");
    go_ui::refresh(&win, &st);
    assert!(win.get_lp_keys().contains("D-pad") && !win.get_lp_keys().contains("Enter") && win.get_lp_sel() == 1, "{}", win.get_lp_keys());
    shot("go_host_guest_left_pad_quit_framed.png");
    st.borrow_mut().controls = iq_sgwplay::controls::Controls::Keyboard;
    st.borrow_mut().left_key("c");
    go_ui::refresh(&win, &st);
    assert!(!win.get_lp_open());
    shot("go_host_continues_against_the_computer.png");

    let guest = table(&win, &st);
    st.borrow().net.as_ref().unwrap().link.cut();
    let dead = st.borrow_mut().net.take();
    drop(dead);
    wait(&win, &st, &[&guest], 8, "the guest's offer", || guest.borrow().left_prompt_up());
    go_ui::refresh(&win, &guest);
    assert!(win.get_lp_open() && win.get_lp_title() == "Ann lost the connection");
    shot("go_guest_host_lost.png");
}
