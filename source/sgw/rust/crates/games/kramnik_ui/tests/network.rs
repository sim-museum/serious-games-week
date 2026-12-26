// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::cell::RefCell;
use std::process::{Command, Stdio};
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
fn rust_host_and_rust_guest_play_six_plies_through_the_ui() {
    hermetic_home();
    i_slint_backend_testing::init_no_event_loop();
    let (host, guest) = (Side::new(), Side::new());
    assert!(host.st.borrow_mut().start_hosting("Hanna", 0, Color::W, "swordfish", Some("127.0.0.1")));
    let port = host.st.borrow().net_port();
    assert!(port != 0 && port != kramnik::net::DEFAULT_PORT, "a non-default port: {port}");
    assert!(host.st.borrow().note.starts_with("Hosting on TCP"));
    guest.st.borrow_mut().start_joining("Gustav", "127.0.0.1", port, "swordfish");
    assert!(guest.st.borrow().note.starts_with("Connecting to"));
    pump_until(&[&host, &guest], 10, "the guest in the waiting room", || guest.st.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_some()));
    host.st.borrow_mut().room_ready();
    guest.st.borrow_mut().room_ready();
    pump_until(&[&host, &guest], 10, "both boards to start the game", || {
        guest.st.borrow().game.mode == Mode::Net && guest.st.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_none()) && host.st.borrow().net.as_ref().is_some_and(|n| n.connected && n.room.is_none())
    });
    assert_eq!(guest.st.borrow().game.human, Color::B);
    assert_eq!(guest.st.borrow().orient, Color::B);
    assert!(guest.st.borrow().note.contains("you play Black"), "{}", guest.st.borrow().note);
    assert!(host.st.borrow().note.contains("New game against Gustav"));
    assert!(host.win.get_setup_locked() && host.win.get_chat_open(), "network mode locks the setup boxes and shows the chat");
    assert!(!host.win.get_can_undo(), "no take-backs on the network");
    host.mv("e2", "e4");
    pump_until(&[&host, &guest], 5, "ply 1 at the guest", || guest.plies() == 1);
    guest.mv("e7", "e5");
    pump_until(&[&host, &guest], 5, "ply 2 at the host", || host.plies() == 2);
    host.mv("g1", "f3");
    pump_until(&[&host, &guest], 5, "ply 3", || guest.plies() == 3);
    guest.mv("b8", "c6");
    pump_until(&[&host, &guest], 5, "ply 4", || host.plies() == 4);
    host.mv("f1", "b5");
    pump_until(&[&host, &guest], 5, "ply 5", || guest.plies() == 5);
    guest.mv("a7", "a6");
    pump_until(&[&host, &guest], 5, "ply 6", || host.plies() == 6);
    let sans = |s: &Side| s.st.borrow().game.history.iter().map(|h| h.san.clone()).collect::<Vec<_>>();
    assert_eq!(sans(&host), ["e4", "e5", "Nf3", "Nc6", "Bb5", "a6"]);
    assert_eq!(sans(&host), sans(&guest));
    guest.mv("d2", "d4");
    assert_eq!(guest.plies(), 6);
    host.st.borrow_mut().send_chat("good luck");
    pump_until(&[&host, &guest], 5, "the chat", || guest.st.borrow().chat_text().contains("Hanna: good luck"));
    host.st.borrow_mut().offer_draw();
    pump_until(&[&host, &guest], 5, "the draw offer", || guest.st.borrow().offer.is_some());
    assert_eq!(guest.st.borrow().offer.as_deref(), Some("Hanna offers a draw."));
    guest.st.borrow_mut().accept_draw();
    pump_until(&[&host, &guest], 5, "the draw", || host.st.borrow().game.over.is_some());
    assert_eq!(host.st.borrow().game.over, guest.st.borrow().game.over);
    guest.st.borrow_mut().leave_network();
    assert!(guest.st.borrow().net.is_none());
    pump_until(&[&host, &guest], 5, "the host to notice", || host.st.borrow().note.contains("waiting for another opponent"));
}

#[test]
fn wrong_password_and_full_table_are_refused() {
    hermetic_home();
    let (host, guest) = (App::new(), App::new());
    let (mut host, mut guest) = (host, guest);
    host.set_data_dir(&common::temp_dir("pw1"));
    guest.set_data_dir(&common::temp_dir("pw2"));
    assert!(host.start_hosting("H", 0, Color::W, "right", Some("127.0.0.1")));
    guest.start_joining("G", "127.0.0.1", host.net_port(), "wrong");
    let end = Instant::now() + Duration::from_secs(10);
    while !guest.note.contains("password") {
        assert!(Instant::now() < end, "no refusal: {}", guest.note);
        host.pump();
        guest.pump();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(guest.note, iq_sgwplay::joinauth::WRONG);
    assert!(host.net.as_ref().is_some_and(|n| !n.connected));
}

#[test]
fn rust_host_against_the_python_link_plays_four_plies() {
    hermetic_home();
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tools/kramnik_ui/py_guest.py");
    let root = kramnik_ui::play::find_root();
    if !root.join("kramnikchess").join("net.py").exists() {
        eprintln!("skipped: the Python package is not at {root:?}");
        return;
    }
    let mut host = App::new();
    host.set_data_dir(&common::temp_dir("pyguest"));
    assert!(host.start_hosting("RustHost", 0, Color::W, "", Some("127.0.0.1")));
    let port = host.net_port();
    let mut child = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg(port.to_string())
        .env("KRAMNIK_ROOT", &root)
        .env("SGW_OFF", "1")
        .env("QT_QPA_PLATFORM", "offscreen")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("python3");
    let end = Instant::now() + Duration::from_secs(40);
    let mut step = 0;
    while host.game.history.len() < 4 {
        if Instant::now() > end {
            let _ = child.kill();
            panic!("timed out at {} plies; note: {}", host.game.history.len(), host.note);
        }
        host.pump();
        let n = host.game.history.len();
        if host.net.as_ref().is_some_and(|n| n.connected) && n == 0 && step == 0 && host.game.mode == Mode::Net {
            assert!(host.play_token("e2e4"));
            step = 1;
        } else if n == 2 && step == 1 {
            assert!(host.play_token("g1f3"));
            step = 2;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let sans: Vec<String> = host.game.history.iter().map(|h| h.san.clone()).collect();
    assert_eq!(sans, ["e4", "e5", "Nf3", "Nc6"]);
    let out = child.wait_with_output().expect("python guest");
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(out.status.success(), "python guest failed:\n{text}\n{}", String::from_utf8_lossy(&out.stderr));
    assert!(text.contains("guest done e4 e5 Nf3 Nc6"), "{text}");
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
