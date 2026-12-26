// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go::sgf::Colour;
use go_ui::together_ui::StartAction;
use go_ui::{App, ClockFace, MainWindow};
use iq_sgwplay::seats::Plan;
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Key, Platform, PointerEventButton, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model, PhysicalSize, PlatformError};

const W: u32 = 1600;
const H: u32 = 960;

thread_local! {
    static MADE: RefCell<VecDeque<Rc<MinimalSoftwareWindow>>> = const { RefCell::new(VecDeque::new()) };
}

struct Windows;

impl Platform for Windows {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        let w = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        w.set_size(PhysicalSize::new(W, H));
        MADE.with(|m| m.borrow_mut().push_back(w.clone()));
        Ok(w)
    }
}

struct Side {
    win: MainWindow,
    st: Rc<RefCell<App>>,
    sw: Rc<MinimalSoftwareWindow>,
}

fn side() -> Side {
    let (win, st) = go_ui::build();
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
    }
    let sw = MADE.with(|m| m.borrow_mut().pop_front()).expect("the window's software window");
    win.window().set_size(PhysicalSize::new(W, H));
    win.show().unwrap();
    draw(&sw);
    Side { win, st, sw }
}

fn draw(sw: &MinimalSoftwareWindow) {
    let mut buf = vec![slint::platform::software_renderer::Rgb565Pixel::default(); (W * H) as usize];
    slint::platform::update_timers_and_animations();
    sw.draw_if_needed(|r| {
        r.render(&mut buf, W as usize);
    });
}

fn step(sides: &[&Side]) {
    for s in sides {
        go_ui::tick(&s.win, &s.st);
        draw(&s.sw);
    }
}

fn pump(sides: &[&Side], secs: f64, until: impl Fn() -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed().as_secs_f64() < secs {
        step(sides);
        if until() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    until()
}

fn faces(win: &MainWindow) -> Vec<ClockFace> {
    let m = win.get_clocks();
    (0..m.row_count()).map(|i| m.row_data(i).unwrap()).collect()
}

fn think(sides: &[&Side], secs: f64) -> Vec<Vec<Vec<ClockFace>>> {
    let end = Instant::now() + Duration::from_secs_f64(secs);
    let mut out = vec![vec![]; sides.len()];
    while Instant::now() < end || out[0].len() < 8 {
        std::thread::sleep(Duration::from_millis(100));
        step(sides);
        for (i, s) in sides.iter().enumerate() {
            out[i].push(faces(&s.win));
        }
    }
    out
}

fn counted(steps: &[Vec<ClockFace>], c: usize, what: &str) {
    let fr: Vec<f32> = steps.iter().map(|f| f[c].frac).collect();
    let shrank = fr.windows(2).filter(|p| p[1] < p[0]).count();
    assert!(shrank + 2 >= fr.len().saturating_sub(1) && fr.len() >= 5, "{what}: the bar drains at every step: {fr:?}");
    let digits: Vec<&str> = steps.iter().map(|f| f[c].big.as_str()).collect();
    let changes = digits.windows(2).filter(|p| p[0] != p[1]).count();
    let need = (steps.len() / 10).saturating_sub(1).max(1);
    assert!(changes >= need, "{what}: the digits move once a second: {digits:?}");
    assert!(steps.iter().all(|f| f[c].active && !f[c].paused), "{what}: framed as the side to move, not paused");
    let o = 1 - c;
    assert!(steps.iter().all(|f| (f[o].big.as_str(), f[o].frac) == (steps[0][o].big.as_str(), steps[0][o].frac)), "{what}: the other side's clock stands");
}

fn key(win: &MainWindow, k: impl Into<slint::SharedString>) {
    let t: slint::SharedString = k.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn ctrl(win: &MainWindow, c: &str) {
    let ctl: slint::SharedString = Key::Control.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: ctl.clone() });
    key(win, c);
    win.window().dispatch_event(WindowEvent::KeyReleased { text: ctl });
}

fn click(win: &MainWindow, label: &str) {
    click_nth(win, label, usize::MAX);
}

fn click_nth(win: &MainWindow, label: &str, n: usize) {
    let all: Vec<_> = i_slint_backend_testing::ElementHandle::find_by_accessible_label(win, label)
        .filter(|e| e.size().width > 0.0 && e.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::Button))
        .collect();
    let e = if n == usize::MAX { all.last() } else { all.get(n) }.unwrap_or_else(|| panic!("no element {label:?} #{n}"));
    let (p, s) = (e.absolute_position(), e.size());
    let position = LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    let w = win.window();
    w.dispatch_event(WindowEvent::PointerMoved { position });
    w.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
}

fn shot(s: &Side, name: &str) {
    if let Ok(dir) = std::env::var("GO_NETCLOCK_SHOTS") {
        std::fs::create_dir_all(&dir).unwrap();
        let path = format!("{dir}/{name}");
        s.sw.request_redraw();
        go_ui::shot::render_png(&s.sw, W, H, &path).unwrap();
        println!("wrote {path}");
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

fn depth(a: &App) -> usize {
    a.game.tree.nodes_from_root(a.game.current).len() - 1
}

fn mover(a: &App) -> usize {
    usize::from(a.next_player() == Colour::W)
}

fn play(sides: &[&Side; 2], who: usize, x: i32, y: i32) {
    let other = 1 - who;
    let before = depth(&sides[other].st.borrow());
    assert!(sides[who].st.borrow_mut().play_at(x, y), "the move ({x}, {y}) is played");
    assert!(pump(sides, 10.0, || depth(&sides[other].st.borrow()) == before + 1), "the move reached the other window");
}

fn to_move(sides: &[&Side; 2]) -> usize {
    let a = sides[0].st.borrow();
    usize::from(a.net.as_ref().unwrap().colour != Some(a.next_player()))
}

fn both_count(sides: &[&Side; 2], secs: f64, what: &str) -> Vec<Vec<Vec<ClockFace>>> {
    let c = mover(&sides[0].st.borrow());
    assert_eq!(c, mover(&sides[1].st.borrow()), "{what}: both boards have the same side to move");
    for s in sides {
        let a = s.st.borrow();
        assert!(!a.timer.paused && !s.win.get_timer_paused(), "{what}: not paused");
    }
    let steps = think(sides, secs);
    counted(&steps[0], c, &format!("{what} (host window)"));
    counted(&steps[1], c, &format!("{what} (guest window)"));
    steps
}

fn host_new_game(sides: &[&Side; 2], size: &str, handicap: &str) {
    let h = sides[0];
    ctrl(&h.win, "n");
    step(sides);
    assert_eq!(h.win.get_dialog(), 6, "Ctrl+N opens the New Game dialog");
    click_nth(&h.win, size, 0);
    click(&h.win, handicap);
    let komi = if handicap != "0" { 0.5 } else if size == "7" { 7.5 } else { 6.5 };
    let f = h.st.borrow().form.clone().expect("the form");
    assert_eq!((f.text("size"), f.text("ha"), f.text("komi").parse::<f64>().ok()), (size.to_string(), handicap.to_string(), Some(komi)), "the dialog's board");
    step(sides);
    click(&h.win, &go::i18n::tr("newgame"));
    step(sides);
    assert_eq!(h.win.get_dialog(), 0, "New Game closes the dialog: {}", h.win.get_dialog_error());
}

fn size_of(a: &App) -> (i32, i32) {
    a.game.board_size().unwrap()
}

#[test]
fn the_clocks_run_on_both_windows_after_the_hosts_new_game() {
    unsafe {
        iq_common::test_support::scratch_home("go_ui_net_new_game_clock");
        std::env::set_var("SGW_SCREENS", "1");
    }
    slint::platform::set_platform(Box::new(Windows)).expect("platform");
    let host = side();
    let guest = side();
    let sides = [&host, &guest];
    let port = free_port();
    assert_eq!(go_ui::net::TableSettings::from_cfg(&host.st.borrow().cfg).size, "7", "the network default board");
    host.st.borrow_mut().cfg.set("net/size", serde_json::json!("19"));
    host.st.borrow_mut().cfg.set("net/komi", serde_json::json!(6.5));

    let hplan = format!(
        r#"{{"game":"go","mode":"host","seats":[{{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"Ann","colour":"sky"}},{{"index":1,"kind":"net","device":"","screen":0,"name":""}}],"address":"","port":{port},"password":"","name":"","extra":[]}}"#
    );
    host.st.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(&hplan).unwrap()));
    go_ui::refresh(&host.win, &host.st);
    let gplan = format!(r#"{{"game":"go","mode":"join","seats":[],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bo","colour":"orange","extra":[]}}"#);
    guest.st.borrow_mut().run_start_action(StartAction::ApplyPlan(Plan::from_json(&gplan).unwrap()));
    go_ui::refresh(&guest.win, &guest.st);
    assert!(pump(&sides, 10.0, || guest.win.get_room_open() && host.st.borrow().room_view().is_some_and(|r| r.rows.iter().any(|x| x.who == "Bo"))), "the guest is in the host's room");
    host.win.invoke_room_start();
    guest.win.invoke_room_start();
    assert!(pump(&sides, 10.0, || host.st.borrow().net_in_game() && guest.st.borrow().net_in_game()), "the game starts");
    assert_eq!(size_of(&host.st.borrow()), (19, 19), "the host's saved board wins");
    assert_eq!(size_of(&guest.st.borrow()), (19, 19));

    both_count(&sides, 1.5, "the first game");
    let w = to_move(&sides);
    play(&sides, w, 1, 1);
    both_count(&sides, 1.2, "the first game, second move");

    host_new_game(&sides, "7", "0");
    assert!(pump(&sides, 10.0, || size_of(&guest.st.borrow()) == (7, 7) && depth(&guest.st.borrow()) == 0), "the guest follows the host's new 7 x 7 game");
    assert_eq!(size_of(&host.st.borrow()), (7, 7));
    assert_eq!((host.st.borrow().game.komi(), guest.st.borrow().game.komi()), (7.5, 7.5), "7 x 7's komi on both");
    shot(&host, "1-host-new-7x7.png");
    shot(&guest, "1-guest-new-7x7.png");
    both_count(&sides, 2.0, "the new 7 x 7 game");
    play(&sides, to_move(&sides), 3, 3);
    both_count(&sides, 1.5, "the 7 x 7 game, White to move");
    play(&sides, to_move(&sides), 2, 4);
    play(&sides, to_move(&sides), 4, 2);
    play(&sides, to_move(&sides), 4, 4);
    let steps = both_count(&sides, 2.5, "the 7 x 7 game, move 4");
    shot(&host, "2-host-7x7-move4.png");
    shot(&guest, "2-guest-7x7-move4.png");
    let _ = steps;

    click(&guest.win, "Pause the clock");
    assert!(pump(&sides, 5.0, || host.st.borrow().timer.paused && guest.st.borrow().timer.paused), "a pause pauses both");
    step(&sides);
    let before: Vec<Vec<ClockFace>> = sides.iter().map(|s| faces(&s.win)).collect();
    for s in &sides {
        assert!(s.win.get_timer_paused() && faces(&s.win).iter().all(|f| f.paused), "the pause looks paused on both");
    }
    let steps = think(&sides, 1.0);
    for (i, st) in steps.iter().enumerate() {
        for f in st {
            for c in 0..2 {
                assert_eq!((f[c].big.as_str(), f[c].frac), (before[i][c].big.as_str(), before[i][c].frac), "paused: the clock stands");
            }
        }
    }
    shot(&host, "3-host-paused.png");
    shot(&guest, "3-guest-paused.png");
    click(&host.win, "Resume the clock");
    assert!(pump(&sides, 5.0, || !host.st.borrow().timer.paused && !guest.st.borrow().timer.paused), "the play button resumes both");
    both_count(&sides, 1.2, "resumed");

    let r = to_move(&sides);
    sides[r].st.borrow_mut().resign_now();
    assert!(pump(&sides, 10.0, || host.st.borrow().net_game_over() && guest.st.borrow().net_game_over()), "the resignation ends the game on both");
    host_new_game(&sides, "9", "2");
    assert!(pump(&sides, 10.0, || size_of(&guest.st.borrow()) == (9, 9) && guest.st.borrow().end_result().is_none()), "the guest follows to 9 x 9: host {:?} {:?}, guest {:?} {:?}; {}", size_of(&host.st.borrow()), host.st.borrow().end_result(), size_of(&guest.st.borrow()), guest.st.borrow().end_result(), host.st.borrow().status);
    assert_eq!(guest.st.borrow().next_player(), Colour::W, "a handicap game: White first");
    both_count(&sides, 1.5, "9 x 9, handicap 2");

    for _ in 0..2 {
        let w = to_move(&sides);
        let other = 1 - w;
        let before = depth(&sides[other].st.borrow());
        assert!(sides[w].st.borrow_mut().pass());
        assert!(pump(&sides, 10.0, || depth(&sides[other].st.borrow()) == before + 1));
    }
    assert!(pump(&sides, 5.0, || host.st.borrow().net_game_over() && guest.st.borrow().net_game_over()), "two passes end the game");
    host_new_game(&sides, "19", "0");
    assert!(pump(&sides, 10.0, || size_of(&guest.st.borrow()) == (19, 19) && guest.st.borrow().end_result().is_none()));
    both_count(&sides, 1.5, "19 x 19 after two passes");

    host.st.borrow_mut().net_leave();
    guest.st.borrow_mut().net_leave();
    host.st.borrow_mut().shutdown();
    guest.st.borrow_mut().shutdown();
}
