// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_sgwplay::pads::SharedPads;
use iq_sgwplay::seats::{Plan, Seat, KEYBOARD};
use poker_ui::App;
use slint::{ComponentHandle, LogicalSize};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

const PAD1: &str = "evdev:/dev/input/by-id/usb-Pad_one-event-joystick";
const PAD2: &str = "evdev:/dev/input/by-id/usb-Pad_two-event-joystick";

fn home() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_padroute_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
        std::env::set_var("XDG_DATA_HOME", dir.join(".local/share"));
        std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("SGW_SCREENS", "2");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("POKER_NO_OPEN", "1");
        std::env::set_var("POKERIQ_SEED", "7");
    }
    dir
}

struct Win {
    win: poker_ui::MainWindow,
    st: Rc<RefCell<App>>,
    pads: SharedPads,
    ids: [&'static str; 2],
}

fn window(seed: u128, ids: [&'static str; 2]) -> Win {
    let (win, st) = poker_ui::build_seeded(seed);
    win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    let pads = SharedPads::new();
    for (id, node, name) in [(ids[0], PAD1, "Pad one"), (ids[1], PAD2, "Pad two")] {
        pads.plug(id, name);
        pads.set_node(id, node);
    }
    {
        let mut a = st.borrow_mut();
        a.pad_source = Box::new(pads.clone());
        a.think_ms = 0;
        a.lan_beacon = false;
    }
    st.borrow_mut().pump_pads(Instant::now());
    poker_ui::sync(&win, &st);
    Win { win, st, pads, ids }
}

impl Win {
    fn grid_open(&self) -> bool {
        self.st.borrow().pad.as_ref().is_some_and(|d| d.grid_open())
    }
    fn hint(&self) -> String {
        self.win.get_pad_hint().to_string()
    }
}

struct Pc {
    host: Rc<RefCell<App>>,
    w1: Win,
    w2: Win,
}

impl Pc {
    fn pump(&self, n: usize) {
        for _ in 0..n {
            for a in [&self.host, &self.w1.st, &self.w2.st] {
                a.borrow_mut().pump_net();
            }
            if self.host.borrow().bot_turn() {
                self.host.borrow_mut().bot_go();
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    fn pad(&self, k: usize, name: &str) {
        for w in [&self.w1, &self.w2] {
            w.pads.press(w.ids[k - 1], name);
            w.st.borrow_mut().pump_pads(Instant::now());
            poker_ui::padnav::run(&w.win, &w.st);
        }
    }
    fn until(&self, what: &str, done: &dyn Fn(&Pc) -> bool) {
        let t = Instant::now();
        while !done(self) {
            self.pump(1);
            if self.host.borrow().hero_turn() {
                let mut h = self.host.borrow_mut();
                h.primary();
                h.confirm_ok();
            }
            assert!(t.elapsed() < Duration::from_secs(60), "{what}: never ({} / {} / {})", self.host.borrow().message, self.w1.st.borrow().message, self.w2.st.borrow().message);
        }
    }
    fn grid_click_2(&self, label: &str) -> bool {
        use iq_pad::grid::digit_at;
        use iq_pad::screen::PadScreen;
        let w = &self.w2;
        let pts = {
            let g = poker_ui::padlayer::PokerPad { win: &w.win, st: &w.st };
            g.grid_points()
        };
        let Some(p) = pts.into_iter().find(|p| p.label.starts_with(label)) else { return false };
        let s = w.win.window().size().to_logical(w.win.window().scale_factor());
        let window = iq_pad::Rect::new(0, 0, s.width as i32, s.height as i32);
        let (cx, cy) = p.rect.center();
        let cell = digit_at(window, cx, cy);
        self.pad(2, "rs");
        assert!(w.grid_open() && !self.w1.grid_open(), "R3 of pad 2: the grid on window 2 only");
        for b in iq_pad::grid::dpad_to(cell) {
            self.pad(2, b.name());
        }
        self.pad(2, "a");
        for _ in 0..60 {
            assert!(!self.w1.grid_open(), "never a grid on window 1");
            if w.hint().contains(&format!(": {}", p.label)) {
                self.pad(2, "a");
                return !w.grid_open();
            }
            self.pad(2, "right");
        }
        false
    }
}

#[test]
fn two_players_on_one_pc_each_pad_drives_only_its_own_window() {
    let _dir = home();
    i_slint_backend_testing::init_no_event_loop();
    let host = Rc::new(RefCell::new(App::new(61)));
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
        l.set_others(2);
        l.set_computers(0);
        a.lobby_finish();
        assert!(a.sess_server_running(), "{}", a.message);
    }
    let port = host.borrow().sess_server_port();

    let w1 = window(62, ["gilrs:0", "gilrs:1"]);
    let mut plan = Plan::new("pokeriq", "join", vec![Seat::with(0, "here", KEYBOARD, 0)]);
    plan.address = format!("127.0.0.1:{port}");
    plan.name = "desk1".into();
    let mut d2 = Seat::with(-1, "here", "gilrs:1", 1);
    d2.name = "desk2".into();
    plan.extra = vec![d2];
    w1.st.borrow_mut().apply_plan(&plan);
    let env = w1.st.borrow().added_envs.first().cloned().expect("desk2's window is started with desk1's");
    assert!(env.iter().any(|(k, v)| k == "SGW_PAD" && v == PAD2), "the copy is given pad 2 by its node id: {env:?}");
    let w2 = window(63, ["gilrs:1", "gilrs:0"]);
    {
        let get = |k: &str| env.iter().find(|(a, _)| a == k).map(|(_, v)| v.clone());
        let role = iq_sgwplay::local::child_role_with(&get, 47820).unwrap();
        w2.st.borrow_mut().start_added(role, iq_sgwplay::local::added_in_room_with(&get));
    }
    let pc = Pc { host, w1, w2 };
    pc.until("both seated", &|p| p.w1.st.borrow().is_guest() && p.w2.st.borrow().is_guest());
    pc.pump(30);

    pc.pad(2, "rs");
    assert!(pc.w2.grid_open(), "desk2's R3 opens the grid in desk2's window");
    assert!(!pc.w1.grid_open(), "and not in desk1's window");
    pc.pad(2, "b");
    assert!(!pc.w2.grid_open());
    poker_ui::sync(&pc.w1.win, &pc.w1.st);
    assert!(!pc.w1.st.borrow().pad_last && pc.w1.hint().is_empty(), "pad words in desk1's window: {:?}", pc.w1.hint());
    assert!(pc.w2.st.borrow().pad_last, "desk2's window speaks the pad");
    assert!(pc.w1.st.borrow().pad_queue.is_empty());

    let deal_t = Instant::now();
    while !pc.host.borrow().in_hand {
        pc.pump(1);
        for a in [&pc.host, &pc.w1.st, &pc.w2.st] {
            if a.borrow().new_hand_enabled() {
                a.borrow_mut().new_hand();
            }
        }
        assert!(deal_t.elapsed() < Duration::from_secs(30), "no hand dealt: {}", pc.host.borrow().message);
    }
    pc.pump(20);
    pc.until("desk2 to act", &|p| {
        if p.w1.st.borrow().hero_turn() {
            let mut a = p.w1.st.borrow_mut();
            let to = a.snap.current_bet.max(2) * 3;
            a.human_action('r', to);
            a.confirm_ok();
        }
        p.w2.st.borrow().hero_turn()
    });
    poker_ui::sync(&pc.w2.win, &pc.w2.st);
    assert!(!pc.w2.st.borrow().can_check(), "desk2 has a bet to fold to");
    assert!(pc.grid_click_2("Fold"), "desk2's pad clicks Fold in window 2 with the grid");
    pc.pump(20);
    assert!(!pc.w2.st.borrow().hero_turn(), "desk2 folded");
    pc.until("desk1 to act after desk2 folded", &|p| p.w1.st.borrow().hero_turn());
    poker_ui::sync(&pc.w1.win, &pc.w1.st);

    for b in ["a", "x", "y", "start", "rs", "up", "a"] {
        pc.pad(2, b);
        assert!(!pc.w1.grid_open() && !pc.w1.win.get_palette_open(), "pad 2's {b} reached window 1");
        pc.w2.win.invoke_palette_close();
        if pc.w2.grid_open() {
            pc.pad(2, "b");
        }
    }
    pc.pump(30);
    assert!(pc.w1.st.borrow().hero_turn(), "desk1 is still to act: pad 2 acted for nobody");
    assert!(pc.w1.st.borrow().raise.is_none() && pc.w1.st.borrow().pad_queue.is_empty());
    assert!(!pc.w1.st.borrow().pad_last, "still no pad words for desk1");

    pc.pad(1, "a");
    pc.w1.st.borrow_mut().confirm_ok();
    pc.pump(20);
    assert!(!pc.w1.st.borrow().hero_turn(), "pad 1 acted in window 1");
    assert!(!pc.w2.grid_open() && pc.w2.st.borrow().raise.is_none(), "pad 1 did nothing in window 2");

    for a in [&pc.w2.st, &pc.w1.st, &pc.host] {
        a.borrow_mut().leave_network();
    }
}
