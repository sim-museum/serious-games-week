// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::sgf::Colour;
use go_ui::{App, MainWindow};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

thread_local! {
    static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn home() -> PathBuf {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), Into::into);
    base.join(format!("go_player_left_{}", std::process::id()))
}

fn init() -> std::sync::MutexGuard<'static, ()> {
    let g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    if !INIT.get() {
        let home = home();
        let _ = std::fs::remove_dir_all(&home);
        unsafe {
            iq_common::test_support::isolate_home(&home);
            std::env::set_var("XDG_CONFIG_HOME", home.join("config"));
            std::env::set_var("XDG_DATA_HOME", home.join("data"));
            std::env::set_var("SGW_PLAYER_DIR", home.join("player"));
            std::env::set_var("SGW_OFF", "1");
            std::env::set_var("SGW_RECONNECT_MS", "2500");
            for k in ["GO_SGF_DIR", "GO_ANNOTATED_IDEAS"] {
                std::env::remove_var(k);
            }
        }
        i_slint_backend_testing::init_no_event_loop();
        INIT.set(true);
    }
    g
}

struct Side {
    win: MainWindow,
    st: Rc<RefCell<App>>,
}

fn side() -> Side {
    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
    }
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    Side { win, st }
}

fn step(s: &Side) {
    go_ui::tick(&s.win, &s.st);
    go_ui::refresh(&s.win, &s.st);
}

fn pump(sides: &[&Side], secs: f64, what: &str, until: impl Fn() -> bool) {
    let t0 = Instant::now();
    while !until() {
        assert!(t0.elapsed().as_secs_f64() < secs, "timed out waiting for {what}");
        for s in sides {
            step(s);
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    for s in sides {
        step(s);
    }
}

fn depth(a: &App) -> usize {
    a.game.tree.nodes_from_root(a.game.current).len() - 1
}

fn play(sides: [&Side; 2], x: i32, y: i32) {
    let h = sides[0].st.borrow().net.as_ref().and_then(|n| n.colour) == Some(sides[0].st.borrow().next_player());
    let (mover, other) = if h { (sides[0], sides[1]) } else { (sides[1], sides[0]) };
    let before = depth(&other.st.borrow());
    assert!(mover.st.borrow_mut().play_at(x, y), "({x}, {y}) is played");
    pump(&sides, 5.0, "the move on the other board", || depth(&other.st.borrow()) == before + 1);
}

fn table() -> (Side, Side, u16) {
    let (host, guest) = (side(), side());
    let port = host.st.borrow_mut().net_host("Ann", 0, "B", "", "127.0.0.1").unwrap();
    guest.st.borrow_mut().net_join("Bo", "127.0.0.1", port, "").unwrap();
    pump(&[&host, &guest], 10.0, "the game on both", || host.st.borrow().net_in_game() && guest.st.borrow().net_in_game());
    assert_eq!(host.st.borrow().game.board_size().unwrap(), (7, 7));
    for (x, y) in [(1, 1), (3, 3), (5, 5)] {
        play([&host, &guest], x, y);
    }
    (host, guest, port)
}

fn key(s: &Side, text: &str) {
    let t: slint::SharedString = text.into();
    s.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    s.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    step(s);
}

fn click(s: &Side, label: &str) {
    let e = i_slint_backend_testing::ElementHandle::find_by_accessible_label(&s.win, label)
        .filter(|e| e.size().width > 0.0)
        .last()
        .unwrap_or_else(|| panic!("no button {label:?}"));
    let (p, z) = (e.absolute_position(), e.size());
    let position = LogicalPosition::new(p.x + z.width / 2.0, p.y + z.height / 2.0);
    let w = s.win.window();
    w.dispatch_event(WindowEvent::PointerMoved { position });
    w.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
    step(s);
}

fn listing(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

#[test]
fn a_guest_who_leaves_is_named_at_once_and_the_host_continues_against_the_computer() {
    let _g = init();
    let (host, guest, _) = table();
    guest.st.borrow_mut().net_leave();
    pump(&[&host], 5.0, "the offer on the host", || host.win.get_lp_open());
    let (title, text, keys) = (host.win.get_lp_title().to_string(), host.win.get_lp_text().to_string(), host.win.get_lp_keys().to_string());
    assert_eq!(title, "Bo has left the game");
    assert!(text.starts_with("Bo (White) left at ") && text.contains(", at move 4."), "who, when, at which move: {text}");
    assert!(text.contains("plays White from this position, move 4, on the same 7 x 7 board, komi 7.5, Japanese rules."), "{text}");
    assert!(text.contains("your usual computer opponent"), "the player's own computer opponent: {text}");
    assert!(text.contains("The clocks stopped when Bo left") && text.contains("not rated"), "{text}");
    assert!(text.contains("saved as it stands"), "{text}");
    assert_eq!(keys.contains("Pad"), host.st.borrow().pad_prompts(), "pad words only for a pad player: {keys}");
    assert!(host.st.borrow().timer.paused, "the clocks stand");
    assert!(!host.st.borrow_mut().play_at(2, 2), "no move on the network board meanwhile");
    key(&host, "\u{1b}");
    assert!(host.win.get_lp_open() && host.st.borrow().net.is_some(), "Escape does nothing");
    key(&host, "c");
    assert!(!host.win.get_lp_open(), "Continue closes the offer");
    {
        let a = host.st.borrow();
        assert!(a.net.is_none(), "off the table: the host's own game");
        assert!(a.players[1].ai && !a.players[0].ai, "the computer plays White, the host Black");
        assert!(!a.timer.paused, "the clocks go on");
        assert_eq!(depth(&a), 3, "the same position");
        assert_eq!(a.next_player(), Colour::W);
        let note = &a.game.tree.node(a.game.current).note;
        assert!(note.contains("Bo left at move 4; computer opponent continued"), "the move's note: {note}");
        let t = a.table_line();
        assert!(t.contains("Network game:") && t.contains("Bo (White) left at") && t.contains("Then the computer"), "{t}");
    }
    host.st.borrow_mut().save_annotated(false);
    let go_dir = home().join("player").join("Go");
    let files = listing(&go_dir);
    let sgf = files.iter().find(|f| f.ends_with(".sgf")).unwrap_or_else(|| panic!("an SGF: {files:?}"));
    let pdf = files.iter().find(|f| f.ends_with(".pdf")).unwrap_or_else(|| panic!("a PDF: {files:?}"));
    let sgf_text = std::fs::read_to_string(go_dir.join(sgf)).unwrap();
    assert!(sgf_text.contains("Bo left at move 4; computer opponent continued"), "{sgf_text}");
    let p = std::fs::read(go_dir.join(pdf)).unwrap();
    let s = iq_report::check::check(&p).expect("a valid PDF");
    let pdf_text: String = (0..s.pages).map(|i| s.page_text(i)).collect::<Vec<_>>().join(" ");
    let flat = pdf_text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("computer opponent continued"), "{flat}");
    assert!(guest.st.borrow().net.is_none());
}

#[test]
fn a_dropped_connection_waits_and_a_rejoin_within_the_allowance_resumes() {
    let _g = init();
    let (host, guest, port) = table();
    guest.st.borrow().net.as_ref().unwrap().link.cut();
    pump(&[&host, &guest], 5.0, "both to notice", || host.st.borrow().left.is_some() && guest.st.borrow().left.is_some());
    for (s, who) in [(&host, "Bo"), (&guest, "Ann")] {
        let a = s.st.borrow();
        assert!(a.status.starts_with(&format!("{who} lost the connection at")) && a.status.contains("the clocks stand"), "{}", a.status);
        assert!(a.timer.paused, "the clocks stand");
        assert!(!s.win.get_lp_open(), "no offer during the allowance");
    }
    pump(&[&host, &guest], 5.0, "the game resumes", || host.st.borrow().left.is_none() && guest.st.borrow().left.is_none());
    assert!(host.st.borrow().status.contains("Bo is back"), "{}", host.st.borrow().status);
    assert!(!host.st.borrow().timer.paused && !guest.st.borrow().timer.paused, "the clocks run again");
    play([&host, &guest], 2, 4);
    play([&host, &guest], 4, 2);

    guest.st.borrow().net.as_ref().unwrap().link.cut();
    drop(guest);
    pump(&[&host], 5.0, "the host to wait", || host.st.borrow().left.as_ref().is_some_and(|l| l.waiting()));
    let again = side();
    again.st.borrow_mut().net_join("Bo", "127.0.0.1", port, "").unwrap();
    pump(&[&host, &again], 5.0, "the new window resumes the game", || host.st.borrow().left.is_none() && again.st.borrow().net.as_ref().is_some_and(|n| n.ply == 5));
    {
        let a = again.st.borrow();
        assert_eq!(a.net.as_ref().unwrap().colour, Some(Colour::W));
        assert_eq!(a.game.board_size().unwrap(), (7, 7));
        assert_eq!(depth(&a), 5);
    }
    play([&host, &again], 6, 6);
    host.st.borrow_mut().net_leave();
    again.st.borrow_mut().net_leave();
}

#[test]
fn the_host_gone_the_guest_continues_alone_by_pad_or_quits_with_the_mouse() {
    let _g = init();
    let (host, guest, _) = table();
    host.st.borrow().net.as_ref().unwrap().link.cut();
    let dead = host.st.borrow_mut().net.take();
    if let Some(n) = dead {
        n.link.cut();
        drop(n);
    }
    pump(&[&guest], 5.0, "the guest to wait", || guest.st.borrow().left.as_ref().is_some_and(|l| l.waiting()));
    pump(&[&guest], 10.0, "the offer after the allowance", || guest.win.get_lp_open());
    let text = guest.win.get_lp_text().to_string();
    assert_eq!(guest.win.get_lp_title(), "Ann lost the connection");
    assert!(text.contains("Ann (Black), who was hosting this game, lost the connection at") && text.contains("did not come back within 2.5 seconds"), "{text}");
    assert!(text.contains("without the host") && text.contains("plays Black from this position, move 4"), "{text}");
    go_ui::padnav::press(&guest.win, &guest.st, "b");
    step(&guest);
    assert!(guest.win.get_lp_open(), "B does not quit");
    go_ui::padnav::press(&guest.win, &guest.st, "right");
    step(&guest);
    assert_eq!(guest.win.get_lp_sel(), 1);
    go_ui::padnav::press(&guest.win, &guest.st, "left");
    go_ui::padnav::press(&guest.win, &guest.st, "a");
    step(&guest);
    {
        let a = guest.st.borrow();
        assert!(!guest.win.get_lp_open() && a.net.is_none(), "a host-less game of the guest's own");
        assert!(a.players[0].ai && !a.players[1].ai, "the computer plays Black, the guest White");
        let note = &a.game.tree.node(a.game.current).note;
        assert!(note.contains("Ann lost the connection at move 4; computer opponent continued"), "{note}");
    }
    assert!(guest.st.borrow_mut().play_at(2, 2), "the guest's own move");

    let (host, guest, _) = table();
    guest.st.borrow_mut().net_leave();
    pump(&[&host], 5.0, "the offer", || host.win.get_lp_open());
    click(&host, "Quit to the menu (Q)");
    let a = host.st.borrow();
    assert!(!host.win.get_lp_open() && a.net.is_none(), "off the table");
    assert!(a.lobby.is_some(), "the lobby opens");
    assert!(!a.players.iter().any(|p| p.ai), "nothing continued");
}
