// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use i_slint_backend_testing::ElementHandle;
use poker_ui::{App, MainWindow};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, LogicalSize, SharedString};

const SIZES: [(f32, f32); 6] = [(1100.0, 600.0), (1200.0, 700.0), (1280.0, 720.0), (1400.0, 720.0), (1536.0, 864.0), (1920.0, 1080.0)];
const HINT: &str = "Press R3 to pick with the pad";

fn home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| {
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_zoomlayout_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        unsafe {
            iq_common::test_support::isolate_home(&dir);
            std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
            std::env::set_var("XDG_DATA_HOME", dir.join(".local/share"));
            std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
            std::env::set_var("SGW_OFF", "1");
            std::env::set_var("SGW_LLM", "none");
            std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        }
    });
}

fn key(win: &MainWindow, text: &str) {
    let t: SharedString = text.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn special(win: &MainWindow, k: slint::platform::Key) {
    key(win, &char::from(k).to_string());
}

fn tick() {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(100));
    slint::platform::update_timers_and_animations();
}

#[derive(Debug, Clone, Copy)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl R {
    fn of(e: &ElementHandle) -> R {
        let (p, s) = (e.absolute_position(), e.size());
        R { x: p.x, y: p.y, w: s.width, h: s.height }
    }
    fn meets(&self, o: &R) -> bool {
        self.x < o.x + o.w - 0.5 && o.x < self.x + self.w - 0.5 && self.y < o.y + o.h - 0.5 && o.y < self.y + self.h - 0.5
    }
}

fn shown(win: &MainWindow) -> R {
    R { x: win.get_zoom_shown_x(), y: win.get_zoom_shown_y(), w: win.get_zoom_shown_w(), h: win.get_zoom_shown_h() }
}

fn bands(win: &MainWindow) -> Vec<(String, R)> {
    let mut v: Vec<(String, R)> = ElementHandle::find_by_element_type_name(win, "Btn").map(|e| (format!("button {:?}", e.accessible_label().unwrap_or_default()), R::of(&e))).collect();
    for id in ["Bands::handlog", "Bands::blinds"] {
        let found: Vec<ElementHandle> = ElementHandle::find_by_element_id(win, id).collect();
        assert_eq!(found.len(), 1, "{id}: one on show");
        v.push((id.to_string(), R::of(&found[0])));
    }
    v.extend(ElementHandle::find_by_element_type_name(win, "StatsPanel").map(|e| ("stats panel".to_string(), R::of(&e))));
    v
}

fn check_clear(win: &MainWindow, what: &str) {
    let s = shown(win);
    let (w, h) = (win.window().size().width as f32, win.window().size().height as f32);
    assert!(s.w > 50.0 && s.h > 50.0, "{what}: a picture is shown {s:?}");
    assert!(s.x >= -0.5 && s.x + s.w <= w + 0.5 && s.y + s.h <= h + 0.5, "{what}: inside the window {s:?}");
    assert!(win.get_zoom_caption_bottom() <= s.y + 0.5, "{what}: the caption bar (to {}) covers the top of {s:?}", win.get_zoom_caption_bottom());
    assert!(s.y + s.h <= h - 28.0 + 0.5, "{what}: the hint line covers the foot of {s:?}");
    let b = bands(win);
    assert!(b.iter().filter(|(n, _)| n.starts_with("button")).count() >= 4, "{what}: the four action buttons stay on show: {b:?}");
    for (n, r) in &b {
        assert!(!s.meets(r), "{what}: {n} {r:?} overlaps the magnified picture {s:?}");
        assert!(r.y + 0.5 >= s.y + s.h, "{what}: {n} {r:?} is not below the picture {s:?}");
    }
}

fn check_every_cube(win: &MainWindow, st: &Rc<RefCell<App>>, who: &str) {
    let mut scrolled = 0;
    for (w, h) in SIZES {
        win.window().set_size(LogicalSize::new(w, h));
        for board2 in [false, true] {
            st.borrow_mut().board2 = board2;
            poker_ui::sync(win, st);
            win.set_pad_hint(HINT.into());
            win.invoke_focus_host();
            for d in 1..=9 {
                let ds = d.to_string();
                key(win, &ds);
                tick();
                win.set_pad_hint(HINT.into());
                let what = format!("{who} {w}x{h} pickboard {} cube {d}", if board2 { 2 } else { 1 });
                assert!(win.get_zoomed() && win.get_tom_zoomed(), "{what}: magnified");
                assert_eq!(win.get_tom_zoom_pane(), d, "{what}");
                for larger in [0, 2] {
                    for _ in 0..larger {
                        key(win, "+");
                    }
                    let what = format!("{what} +{larger}");
                    special(win, slint::platform::Key::Home);
                    win.set_pad_hint(HINT.into());
                    assert_eq!(win.get_zoom_pan_y(), 0.0, "{what}: Home reaches the first line");
                    check_clear(win, &format!("{what} top"));
                    special(win, slint::platform::Key::End);
                    win.set_pad_hint(HINT.into());
                    let (pan, view, full) = (win.get_zoom_pan_y(), win.get_zoom_view_h(), win.get_zoom_full_h());
                    assert_eq!(pan, win.get_zoom_max_pan_y(), "{what}: End");
                    assert!((pan + view - full).abs() < 0.5 || (pan == 0.0 && view >= full - 0.5), "{what}: End shows the last line: pan {pan} view {view} full {full}");
                    assert!((view * win.get_zoom_scale() - win.get_zoom_shown_h()).abs() < 1.0, "{what}: view {view} x {} != shown {}", win.get_zoom_scale(), win.get_zoom_shown_h());
                    check_clear(win, &format!("{what} end"));
                    if pan > 0.0 {
                        scrolled += 1;
                    }
                }
                key(win, &ds);
                tick();
                assert!(!win.get_zoomed(), "{what}: the same key returns");
            }
        }
    }
    assert!(scrolled > 50, "{who}: the cubes were taller than the zoom often enough to test scrolling ({scrolled})");
}

fn check_plain_panes(win: &MainWindow, st: &Rc<RefCell<App>>) {
    for (w, h) in SIZES {
        win.window().set_size(LogicalSize::new(w, h));
        poker_ui::sync(win, st);
        win.set_pad_hint(HINT.into());
        win.invoke_focus_host();
        for d in 1..=9 {
            let ds = d.to_string();
            key(win, &ds);
            tick();
            win.set_pad_hint(HINT.into());
            if !win.get_zoomed() {
                continue;
            }
            assert!(!win.get_tom_zoomed());
            let s = shown(win);
            let what = format!("table {w}x{h} pane {d}");
            assert!(win.get_zoom_caption_bottom() <= s.y + 0.5, "{what}: caption over {s:?}");
            assert!(s.y + s.h <= h - 28.0 + 0.5, "{what}: the hint line covers the foot of {s:?}");
            key(win, "\u{1b}");
            tick();
        }
    }
}

fn until_hero(st: &Rc<RefCell<App>>) {
    for _ in 0..40 {
        if st.borrow().hero_turn() {
            break;
        }
        let bot = st.borrow().bot_turn();
        if bot {
            st.borrow_mut().bot_go();
        }
    }
    assert!(st.borrow().hero_turn(), "the person is on the spot");
}

#[test]
fn a_magnified_cube_keeps_clear_of_the_buttons_log_caption_and_hint_at_a_host() {
    home();
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = poker_ui::build_seeded(20261211);
    win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.think_ms = 0;
        a.new_hand();
    }
    until_hero(&st);
    poker_ui::sync(&win, &st);
    check_plain_panes(&win, &st);
    st.borrow_mut().toggle_tom();
    poker_ui::sync(&win, &st);
    check_every_cube(&win, &st, "host");
    st.borrow_mut().toggle_tells();
    poker_ui::sync(&win, &st);
    if win.get_stats_on() {
        check_every_cube(&win, &st, "host+stats");
    }
}

#[test]
fn a_magnified_cube_keeps_clear_of_the_buttons_log_caption_and_hint_at_a_guest() {
    home();
    i_slint_backend_testing::init_no_event_loop();
    let mut host = App::new(31);
    host.think_ms = 0;
    host.lan_beacon = false;
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    host.open_lobby(Some("host"));
    host.lobby.as_mut().unwrap().without_setup();
    {
        let l = host.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "Ann");
        l.set_colour(0, 0);
        let net = l.choices("host").iter().position(|c| c.kind == "net").expect("a network choice");
        l.set_who(1, net);
    }
    host.lobby_finish();
    assert!(host.sess_server_running(), "{}", host.message);
    let port = host.sess_server_port();
    let (win, st) = poker_ui::build_seeded(32);
    win.window().set_size(LogicalSize::new(1800.0, 1000.0));
    win.show().unwrap();
    {
        let mut g = st.borrow_mut();
        g.think_ms = 0;
        g.lan_beacon = false;
        g.open_lobby(Some("join"));
        g.lobby.as_mut().unwrap().without_setup();
        let l = g.lobby.as_mut().unwrap();
        l.set_address(&format!("127.0.0.1:{port}"));
        l.set_join_name("Gus");
        l.set_join_colour(1);
    }
    st.borrow_mut().lobby_finish();
    let t0 = Instant::now();
    let pump = |host: &mut App, n: usize| {
        for _ in 0..n {
            host.pump_net();
            st.borrow_mut().pump_net();
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    while !st.borrow().is_guest() {
        pump(&mut host, 1);
        assert!(t0.elapsed() < Duration::from_secs(20), "never seated: {}", st.borrow().message);
    }
    while !st.borrow().hero_turn() {
        assert!(t0.elapsed() < Duration::from_secs(60), "the guest never came to act: {}", st.borrow().message);
        pump(&mut host, 1);
        if host.hero_turn() {
            host.primary();
        } else if host.bot_turn() {
            host.bot_go();
        }
        if st.borrow().new_hand_enabled() {
            st.borrow_mut().new_hand();
        }
        if host.new_hand_enabled() {
            host.new_hand();
        }
    }
    st.borrow_mut().toggle_tom();
    assert!(st.borrow().tom_on());
    poker_ui::sync(&win, &st);
    check_every_cube(&win, &st, "guest");
}
