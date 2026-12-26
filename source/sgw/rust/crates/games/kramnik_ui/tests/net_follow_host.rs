// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use kramnik::{Color, Mode};
use kramnik_ui::{App, MainWindow, pump_ui};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize};

struct Side {
    win: MainWindow,
    st: Rc<RefCell<App>>,
}

impl Side {
    fn new() -> Side {
        let (win, st) = kramnik_ui::build();
        win.window().set_size(LogicalSize::new(1600.0, 960.0));
        win.show().unwrap();
        st.borrow_mut().set_data_dir(&common::temp_dir("net"));
        Side { win, st }
    }

    fn pump(&self) {
        pump_ui(&self.win, &self.st);
    }

    fn click(&self, sq: &str) {
        let b = sq.as_bytes();
        let (mut col, mut row) = ((b[0] - b'a') as f32, 8.0 - (b[1] - b'0') as f32);
        if self.st.borrow().orient == Color::B {
            col = 7.0 - col;
            row = 7.0 - row;
        }
        let s = self.win.get_sq();
        let p = LogicalPosition::new(self.win.get_board_ox() + (col + 0.5) * s, self.win.get_board_oy() + (row + 0.5) * s);
        let w = self.win.window();
        w.dispatch_event(WindowEvent::PointerMoved { position: p });
        w.dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Left });
        w.dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Left });
    }

    fn mv(&self, a: &str, b: &str) {
        self.click(a);
        self.click(b);
    }

    fn plies(&self) -> usize {
        self.st.borrow().game.history.len()
    }
}

fn pump_until(sides: &[&Side], secs: u64, what: &str, mut cond: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !cond() {
        assert!(Instant::now() < end, "timed out waiting for {what}");
        for s in sides {
            s.pump();
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn guest_follows_the_hosts_look_back_after_the_game() {
    hermetic_home();
    i_slint_backend_testing::init_no_event_loop();
    let (host, guest) = (Side::new(), Side::new());
    assert!(host.st.borrow_mut().start_hosting("Host", 0, Color::W, "", Some("127.0.0.1")));
    let port = host.st.borrow().net_port();
    guest.st.borrow_mut().start_joining("Guest", "127.0.0.1", port, "");
    pump_until(&[&host, &guest], 10, "the guest in the waiting room", || guest.st.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_some()));
    host.st.borrow_mut().room_ready();
    guest.st.borrow_mut().room_ready();
    pump_until(&[&host, &guest], 10, "both boards to start the game", || {
        guest.st.borrow().game.mode == Mode::Net && guest.st.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_none()) && host.st.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_none())
    });
    host.mv("f2", "f3");
    pump_until(&[&host, &guest], 5, "ply 1 at the guest", || guest.plies() == 1);
    guest.mv("e7", "e5");
    pump_until(&[&host, &guest], 5, "ply 2 at the host", || host.plies() == 2);
    host.st.borrow_mut().nav(-2);
    for _ in 0..20 {
        host.pump();
        guest.pump();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(guest.st.borrow().review, None, "the guest's board stays at the latest move during the game");
    host.st.borrow_mut().nav(2);
    host.mv("g2", "g4");
    pump_until(&[&host, &guest], 5, "ply 3", || guest.plies() == 3);
    guest.mv("d8", "h4");
    pump_until(&[&host, &guest], 5, "ply 4", || host.plies() == 4);
    host.st.borrow_mut().resign();
    pump_until(&[&host, &guest], 5, "the game over on both boards", || host.st.borrow().game.over.is_some() && guest.st.borrow().game.over.is_some());
    host.st.borrow_mut().nav(-2);
    pump_until(&[&host, &guest], 5, "the guest at the start", || guest.st.borrow().review == Some(0));
    host.st.borrow_mut().nav(1);
    pump_until(&[&host, &guest], 5, "the guest at ply 1", || guest.st.borrow().review == Some(1));
    host.st.borrow_mut().go_to(3);
    pump_until(&[&host, &guest], 5, "the guest at ply 3", || guest.st.borrow().review == Some(3));
    host.st.borrow_mut().nav(2);
    pump_until(&[&host, &guest], 5, "the guest at the end", || guest.st.borrow().review.is_none());
    for s in [&host, &guest] {
        s.win.invoke_menu_activated(5);
        assert_eq!(s.st.borrow().dialog, 0, "no file browser at a network table");
        assert!(s.st.borrow().note.contains("Leave the network game"), "{}", s.st.borrow().note);
        assert_eq!(s.plies(), 4);
    }
    guest.st.borrow_mut().leave_network();
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
