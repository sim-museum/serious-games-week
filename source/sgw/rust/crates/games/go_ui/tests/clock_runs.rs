// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use go::sgf::{Colour, Move};
use go_ui::analog_live::StartSpec;
use go_ui::{App, ClockFace, MainWindow};
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model};

const W: u32 = 1600;
const H: u32 = 960;

fn window(sw: &Rc<MinimalSoftwareWindow>) -> (MainWindow, Rc<RefCell<App>>) {
    let (win, st) = go_ui::build();
    st.borrow_mut().engine_allowed = false;
    st.borrow_mut().cfg.path = None;
    win.window().set_size(slint::PhysicalSize::new(W, H));
    win.show().unwrap();
    draw(sw);
    (win, st)
}

fn draw(sw: &MinimalSoftwareWindow) {
    let mut buf = vec![slint::platform::software_renderer::Rgb565Pixel::default(); (W * H) as usize];
    slint::platform::update_timers_and_animations();
    sw.draw_if_needed(|r| {
        r.render(&mut buf, W as usize);
    });
}

fn faces(win: &MainWindow) -> Vec<ClockFace> {
    let m = win.get_clocks();
    (0..m.row_count()).map(|i| m.row_data(i).unwrap()).collect()
}

fn think(win: &MainWindow, st: &Rc<RefCell<App>>, sw: &MinimalSoftwareWindow, secs: f64) -> Vec<Vec<ClockFace>> {
    let end = Instant::now() + Duration::from_secs_f64(secs);
    let mut out = vec![];
    while Instant::now() < end {
        std::thread::sleep(Duration::from_millis(100));
        go_ui::tick(win, st);
        draw(sw);
        out.push(faces(win));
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
}

fn stood(steps: &[Vec<ClockFace>], before: &[ClockFace], what: &str) {
    for f in steps {
        for c in 0..2 {
            assert_eq!((f[c].big.as_str(), f[c].frac), (before[c].big.as_str(), before[c].frac), "{what}: the clock stands");
        }
    }
}

fn key(win: &MainWindow, k: Key) {
    let t: slint::SharedString = k.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn click(win: &MainWindow, label: &str) {
    let e = i_slint_backend_testing::ElementHandle::find_by_accessible_label(win, label).next().unwrap_or_else(|| panic!("no element {label:?}"));
    let (p, s) = (e.absolute_position(), e.size());
    let position = LogicalPosition::new(p.x + s.width / 2.0, p.y + s.height / 2.0);
    let w = win.window();
    w.dispatch_event(WindowEvent::PointerMoved { position });
    w.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
}

fn shot(sw: &MinimalSoftwareWindow, name: &str) {
    if let Ok(dir) = std::env::var("GO_CLOCK_SHOTS") {
        std::fs::create_dir_all(&dir).unwrap();
        let path = format!("{dir}/{name}");
        sw.request_redraw();
        go_ui::shot::render_png(sw, W, H, &path).unwrap();
        println!("wrote {path}");
    }
}

fn ai_plays(win: &MainWindow, st: &Rc<RefCell<App>>, x: i32, y: i32) {
    {
        let mut a = st.borrow_mut();
        let c = a.next_player();
        assert!(a.player(c).ai, "the computer's turn");
        a.game.play(Move::new(Some((x, y)), c), false).unwrap();
    }
    go_ui::tick(win, st);
}

#[test]
fn the_side_to_move_counts_down_without_a_press_in_every_kind_of_game() {
    unsafe {
        iq_common::test_support::scratch_home("go_ui_clock_runs");
    }
    let sw = go_ui::shot::install(W, H);

    {
        let (win, st) = window(&sw);
        st.borrow_mut().run_start_action(go_ui::together_ui::StartAction::Nothing);
        go_ui::refresh(&win, &st);
        {
            let a = st.borrow();
            assert_eq!(a.game.board_size().unwrap(), (7, 7));
            assert!(!a.player(Colour::B).ai && a.player(Colour::B).teaching && a.player(Colour::W).ai);
            assert!(!a.timer.paused && !win.get_timer_paused(), "the clock is not paused at the start");
        }
        let f0 = faces(&win);
        assert_eq!((f0[0].big.as_str(), f0[0].caption.as_str()), ("1:00", "Byo-yomi: 10 periods left"));
        win.invoke_board_clicked(2, 2);
        assert_eq!(st.borrow().game.current, 1, "Black's move");
        let s = think(&win, &st, &sw, 1.2);
        counted(&s, 1, "the computer's clock");
        ai_plays(&win, &st, 4, 4);
        assert_eq!(st.borrow().next_player(), Colour::B);
        let first = think(&win, &st, &sw, 0.3);
        assert!(first.last().unwrap()[1].big == "1:00" && first.last().unwrap()[1].frac == 1.0, "White's next period is full");
        shot(&sw, "1-teaching-black-thinks-0.3s.png");
        let s = think(&win, &st, &sw, 3.0);
        counted(&s, 0, "the teaching game, Black thinking");
        let last = &s.last().unwrap()[0];
        assert!(last.big.as_str() <= "0:57" && last.frac < 0.95, "{last:?}");
        shot(&sw, "2-teaching-black-thinks-3.3s.png");

        key(&win, Key::Pause);
        assert!(st.borrow().timer.paused && win.get_timer_paused(), "Pause pauses");
        let before = faces(&win);
        assert!(before.iter().all(|f| f.paused), "both faces say paused");
        let s = think(&win, &st, &sw, 1.2);
        stood(&s, &before, "paused");
        shot(&sw, "3-teaching-paused.png");
        click(&win, "Resume the clock");
        assert!(!st.borrow().timer.paused && !win.get_timer_paused(), "the play button resumes");
        let s = think(&win, &st, &sw, 1.2);
        counted(&s, 0, "resumed");
        click(&win, "Pause the clock");
        assert!(st.borrow().timer.paused);
        click(&win, "Resume the clock");
        assert!(!st.borrow().timer.paused);

        st.borrow_mut().set_play_mode(1);
        go_ui::tick(&win, &st);
        let before = faces(&win);
        let s = think(&win, &st, &sw, 1.2);
        stood(&s, &before, "Analysis mode");
        assert!(!win.get_timer_paused() && before.iter().all(|f| !f.paused));
        st.borrow_mut().set_play_mode(0);
        let s = think(&win, &st, &sw, 1.0);
        counted(&s, 0, "back in Play mode");
        st.borrow_mut().shutdown();
    }

    {
        let (win, st) = window(&sw);
        st.borrow_mut().cfg.set("single/teaching", serde_json::json!(false));
        st.borrow_mut().run_start_action(go_ui::together_ui::StartAction::Nothing);
        win.invoke_menu_activated(go_ui::C_NEW as i32);
        win.invoke_form_button(0);
        assert!(!st.borrow().player(Colour::B).teaching && st.borrow().player(Colour::W).ai);
        let s = think(&win, &st, &sw, 1.5);
        counted(&s, 0, "against the computer");
        st.borrow_mut().shutdown();
    }

    {
        let (win, st) = window(&sw);
        {
            let mut a = st.borrow_mut();
            a.set_player(Colour::B, false, false, None);
            a.set_player(Colour::W, false, false, None);
        }
        win.invoke_menu_activated(go_ui::C_NEW as i32);
        win.invoke_form_button(0);
        let s = think(&win, &st, &sw, 1.5);
        counted(&s, 0, "shared screen, Black");
        win.invoke_board_clicked(3, 3);
        let s = think(&win, &st, &sw, 1.5);
        counted(&s, 1, "shared screen, White");
        win.invoke_pass();
        win.invoke_pass();
        assert!(st.borrow().end_result().is_some());
        go_ui::tick(&win, &st);
        let before = faces(&win);
        let s = think(&win, &st, &sw, 1.0);
        stood(&s, &before, "after the end");
        assert!(!win.get_timer_paused());
        st.borrow_mut().shutdown();
    }

    {
        let (win, st) = window(&sw);
        let spec = StartSpec { size: 9, komi: "6.5".into(), handicap: 0, rules: "japanese".into(), computer: None };
        st.borrow_mut().start_analog_game(&spec).unwrap();
        go_ui::refresh(&win, &st);
        let s = think(&win, &st, &sw, 1.5);
        counted(&s, 0, "the camera table");
        st.borrow_mut().shutdown();
    }
}
