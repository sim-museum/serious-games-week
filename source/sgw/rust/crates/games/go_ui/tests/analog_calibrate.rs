// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "support/analog_board.rs"]
mod board;
#[path = "support/analog_cam.rs"]
mod cam;

use board::*;
use cam::*;
use go_ui::analog_live::{self, AnalogGo};
use iq_ui::analog_ui::Page;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

static SERIAL: Mutex<()> = Mutex::new(());

fn home() -> PathBuf {
    static ONCE: std::sync::Once = std::sync::Once::new();
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("analog_calibrate_home");
    ONCE.call_once(|| unsafe {
        let _ = std::fs::remove_dir_all(&root);
        iq_common::test_support::isolate_home(&root);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_SCREENS", "1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var(analog_live::DEVICES_ENV, "");
        std::env::remove_var("ANTHROPIC_API_KEY");
    });
    root
}

thread_local!(static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

fn backend() {
    home();
    if !INIT.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
}

fn centre(t: &AnalogGo, label: &str) -> (f32, f32) {
    let p = iq_ui::pointscan::scan(&t.table().win, None).into_iter().find(|p| p.label == label).unwrap_or_else(|| panic!("no {label}"));
    iq_ui::pointscan::centre_of(&p.id).unwrap()
}

fn slow_click(t: &AnalogGo, x: f32, y: f32, between: usize) {
    let w = t.table().win.window();
    let position = LogicalPosition::new(x, y);
    w.dispatch_event(WindowEvent::PointerMoved { position });
    w.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    for _ in 0..between {
        t.table().tick();
        t.refresh();
    }
    w.dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
}

fn enabled(t: &AnalogGo, id: &str) -> bool {
    t.table().page_buttons().iter().find(|b| b.id == id).unwrap_or_else(|| panic!("no button {id}")).enabled
}

#[test]
fn calibrate_tab_and_next_button_switch_the_page_while_the_picture_is_live() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    for feed in [Feed::Moving, Feed::Steady, Feed::Noisy, Feed::Dark, Feed::Nothing] {
        for label in ["Calibrate", "Next: calibrate"] {
            let (t, _cam) = open("switch", feed);
            assert_eq!(t.table().page(), Page::Camera);
            let (x, y) = centre(&t, label);
            slow_click(&t, x, y, 2);
            assert_eq!(t.table().page(), Page::Calibrate, "{label} clicked, {feed:?} picture");
            let w = t.table().calib_warning();
            let want = match feed {
                Feed::Moving => "The picture is moving",
                Feed::Dark => "too dark",
                Feed::Nothing => "No picture from the camera yet",
                Feed::Steady | Feed::Noisy => "",
            };
            if want.is_empty() {
                assert_eq!(w, "", "{feed:?}: a still picture has no warning");
            } else {
                assert!(w.contains(want), "{feed:?}: {w}");
            }
            assert_eq!(t.table().win.get_calib_warning().as_str(), w, "the window shows it");
            assert!(t.table().win.get_instruction().contains("Click the four corners of the outer lines of the board: far left, far right, near right, near left"));
            assert!(t.table().win.get_instruction().contains("The camera then counts the board's lines (the game is set to 9 x 9)."));
            t.close();
        }
    }
    let (t, _cam) = open("keys", Feed::Moving);
    use slint::platform::Key;
    let w = t.table().win.window();
    let alt: slint::SharedString = String::from(char::from(Key::Alt)).into();
    w.dispatch_event(WindowEvent::KeyPressed { text: alt.clone() });
    w.dispatch_event(WindowEvent::KeyPressed { text: "l".into() });
    w.dispatch_event(WindowEvent::KeyReleased { text: "l".into() });
    w.dispatch_event(WindowEvent::KeyReleased { text: alt });
    assert_eq!(t.table().page(), Page::Calibrate, "Alt+L");
    t.close();
}

#[test]
fn four_corner_clicks_through_the_letterboxed_picture_calibrate_the_9x9_board() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (t, _cam) = open("corners", Feed::Noisy);
    let (x, y) = centre(&t, "Next: calibrate");
    slow_click(&t, x, y, 1);
    assert_eq!(t.table().page(), Page::Calibrate);
    let pic = i_slint_backend_testing::ElementQuery::from_root(&t.table().win)
        .match_accessible_label("Camera picture: click the corners here")
        .find_first()
        .expect("the picture");
    let (p, sz) = (pic.absolute_position(), pic.size());
    let (pw, ph) = (px(9) * 16 / 9, px(9));
    assert!((sz.width / sz.height - pw as f32 / ph as f32).abs() < 0.01, "the picture keeps its shape: {sz:?}");
    let to_window = |c: iq_vision::Pt| (p.x + c.x as f32 * sz.width / pw as f32, p.y + c.y as f32 * sz.height / ph as f32);
    slow_click(&t, p.x + sz.width / 2.0, p.y - 4.0, 0);
    assert!(t.table().corners().is_empty(), "a click outside the picture");
    assert!(!enabled(&t, "accept") && !enabled(&t, "undo") && !enabled(&t, "clear"));
    let want = wide_corners();
    for (k, c) in want.iter().enumerate() {
        let (x, y) = to_window(*c);
        slow_click(&t, x, y, 1);
        assert_eq!(t.table().corners().len(), k + 1, "corner {} registered", k + 1);
        assert_eq!(t.table().win.get_corners().iter().last().unwrap().label.as_str(), format!("{}", k + 1), "numbered marker");
        assert_eq!(enabled(&t, "accept"), k == 3, "Accept only after four corners");
    }
    let tol = pw as f64 / sz.width as f64 + 0.5;
    for (got, want) in t.table().corners().iter().zip(want) {
        assert!(got.dist(want) <= tol * 1.5, "corner {got:?} for {want:?} (one window pixel = {tol:.2} picture pixels)");
    }
    slow_click(&t, centre(&t, "Undo last corner").0, centre(&t, "Undo last corner").1, 1);
    assert_eq!(t.table().corners().len(), 3);
    assert!(!enabled(&t, "accept"));
    let (x, y) = to_window(want[3]);
    slow_click(&t, x, y, 1);
    assert!(enabled(&t, "accept"));
    let (x, y) = centre(&t, "Reset");
    slow_click(&t, x, y, 1);
    assert!(t.table().corners().is_empty());
    for c in want {
        let (x, y) = to_window(c);
        slow_click(&t, x, y, 1);
    }
    let grid = t.table().win.get_grid().to_string();
    assert_eq!(grid.matches('M').count(), 18, "{grid}");
    let words = t.table().win.get_instruction().to_string();
    assert!(words.contains("The camera counts 9 lines each way: a 9 x 9 board."), "{words}");
    assert!(!words.contains("New Game settings"), "the board is the game's size: {words}");
    let (x, y) = centre(&t, "Other board size");
    slow_click(&t, x, y, 1);
    let (x, y) = centre(&t, "13 x 13");
    slow_click(&t, x, y, 1);
    assert_eq!(t.table().win.get_grid().matches('M').count(), 26, "13 x 13 lines by hand");
    let (x, y) = centre(&t, "Other board size");
    slow_click(&t, x, y, 1);
    let (x, y) = centre(&t, "Count again");
    slow_click(&t, x, y, 1);
    assert_eq!(t.table().win.get_grid().matches('M').count(), 18, "the camera's 9 x 9 again");
    assert_eq!(t.table().corners().len(), 4);
    let (x, y) = centre(&t, "Accept");
    slow_click(&t, x, y, 1);
    assert!(t.calibrated(), "{:?}", t.table().calib_result());
    let cal = t.table().calibration().unwrap();
    assert_eq!(cal.surface, iq_vision::calib::Surface::GoBoard { lines: 9 }, "the game's 9 x 9 board");
    t.table().show_page(Page::Game);
    assert!(t.table().win.get_game_picture());
    assert_eq!(t.table().win.get_game_grid().matches('M').count(), 18);
    t.close();
}

#[test]
fn a_noisy_still_empty_board_is_learned() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (t, _cam) = calibrated("learn", Feed::Noisy);
    assert!(t.game_page().1.contains("Looking at the empty board"), "{}", t.game_page().1);
    assert!(poll_until(&t, Duration::from_secs(60), |t| t.playing()), "learned: {}", t.game_page().1);
    assert!(t.game_page().1.contains("The empty board is learned: place the first stone"), "{}", t.game_page().1);
    assert!(t.table().win.get_game_picture() && t.table().win.get_game_grid().matches('M').count() == 18, "the picture with the lines");
    t.close();
}

#[test]
fn a_picture_that_never_stops_moving_times_out_with_look_again_and_back_to_calibrate() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (t, cam) = calibrated("timeout", Feed::Moving);
    t.set_learn_timeout(Duration::from_millis(1500));
    assert!(poll_until(&t, Duration::from_secs(1), |t| t.progress().contains("The picture is moving: keep hands and shadows off the board")), "{}", t.progress());
    assert!(t.game_page().1.contains("The picture is moving"), "on the page: {}", t.game_page().1);
    assert!(poll_until(&t, Duration::from_secs(30), |t| t.timed_out()), "{}", t.game_page().1);
    let (_, text, buttons) = t.game_page();
    assert!(text.contains("The empty board could not be learned in 1 seconds") || text.contains("could not be learned"), "{text}");
    assert!(text.contains("The picture is moving"), "the reason: {text}");
    let ids: Vec<&str> = buttons.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["relook", "recalibrate", "diag"]);
    cam.set(Feed::Steady);
    t.table().show_page(Page::Game);
    let (x, y) = centre(&t, "Look again");
    slow_click(&t, x, y, 1);
    assert!(t.starting());
    assert!(poll_until(&t, Duration::from_secs(60), |t| t.playing()), "{}", t.game_page().1);
    t.close();
    let (t, _cam) = calibrated("timeout2", Feed::Moving);
    t.set_learn_timeout(Duration::from_millis(300));
    assert!(poll_until(&t, Duration::from_secs(30), |t| t.timed_out()));
    t.table().show_page(Page::Game);
    let (x, y) = centre(&t, "Back to calibrate");
    slow_click(&t, x, y, 1);
    assert_eq!(t.table().page(), Page::Calibrate);
    assert!(!t.starting() && !t.timed_out());
    t.close();
}

#[test]
fn a_hand_over_the_board_is_named_as_the_reason() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let (t, cam) = calibrated("hand", Feed::Steady);
    cam.show(wide(&Spoil { hand: Some((gp("E5"), 70.0)), ..Default::default() }));
    assert!(poll_until(&t, Duration::from_secs(60), |t| t.message().contains("there is something on")), "{}", t.game_page().1);
    assert!(t.starting(), "it looks again");
    assert!(t.game_page().1.contains("something on"), "{}", t.game_page().1);
    cam.show(wide(&Spoil::default()));
    assert!(poll_until(&t, Duration::from_secs(60), |t| t.playing()), "{}", t.game_page().1);
    t.close();
}

#[test]
fn a_refused_empty_board_can_be_learned_anyway_and_leaves_diagnostics() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let dump = scratch("dump");
    let _ = std::fs::remove_dir_all(&dump);
    unsafe { std::env::set_var(analog_live::DUMP_ENV, &dump) };
    let (t, cam) = calibrated("anyway", Feed::Steady);
    cam.show(wide(&Spoil { hand: Some((gp("E5"), 70.0)), ..Default::default() }));
    assert!(poll_until(&t, Duration::from_secs(60), |t| t.message().contains("there is something on")), "{}", t.game_page().1);
    let (_, text, buttons) = t.game_page();
    assert!(text.contains("points differ from the plain board") && text.contains("Learn anyway"), "{text}");
    let ids: Vec<&str> = buttons.iter().map(|b| b.id.as_str()).collect();
    assert_eq!(ids, ["anyway", "recalibrate", "diag"]);
    let found = |root: &std::path::Path| -> Option<PathBuf> {
        std::fs::read_dir(root).ok()?.flatten().map(|e| e.path()).find(|p| p.join("measurements.txt").exists() && p.join("frame_00.png").exists())
    };
    let t0 = std::time::Instant::now();
    while found(&dump).is_none() && t0.elapsed() < Duration::from_secs(30) {
        std::thread::sleep(Duration::from_millis(50));
    }
    let d = found(&dump).expect("GO_ANALOG_DUMP has the frames and the measurements");
    let m = std::fs::read_to_string(d.join("measurements.txt")).unwrap();
    assert!(m.contains("there is something on") && m.contains("E5") && m.contains("points measured"), "{m}");
    assert!(d.join("board_top_down.png").exists() && m.contains("grid: the lines were found"), "{m}");
    unsafe { std::env::remove_var(analog_live::DUMP_ENV) };
    t.press("anyway");
    assert!(t.playing(), "{}", t.game_page().1);
    assert!(t.message().contains("The board is learned as it is"), "{}", t.message());
    let go = iq_common::files::player_dir("Go");
    let before: Vec<_> = std::fs::read_dir(&go).map(|r| r.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    t.press("diag");
    assert!(t.message().contains("Saving 10 camera frames and the measurements in"), "{}", t.message());
    let t0 = std::time::Instant::now();
    let mut new = None;
    while new.is_none() && t0.elapsed() < Duration::from_secs(30) {
        new = std::fs::read_dir(&go)
            .ok()
            .and_then(|r| r.flatten().map(|e| e.path()).find(|p| !before.contains(p) && p.join("measurements.txt").exists() && p.join("frame_09.png").exists()));
        std::thread::sleep(Duration::from_millis(50));
    }
    let d = new.expect("the diagnostics folder in the player's Go folder");
    assert!(d.file_name().unwrap().to_string_lossy().starts_with("analog_diagnostics_"));
    assert!(t.message().contains(&d.display().to_string()), "{}", t.message());
    t.close();
}
