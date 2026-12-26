// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_ui::textzoom::TextZoom;
use iq_ui::winmode::{self, WinMode};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, PhysicalSize, SharedString};

fn press(w: &slint::Window, text: &str) {
    let t: SharedString = text.into();
    w.dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    w.dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn ctrl(w: &slint::Window, text: &str) {
    let c: SharedString = char::from(Key::Control).to_string().into();
    w.dispatch_event(WindowEvent::KeyPressed { text: c.clone() });
    press(w, text);
    w.dispatch_event(WindowEvent::KeyReleased { text: c });
}

#[test]
fn window_setting_f11_seats_and_secondary_window_text_size() {
    let dir = std::env::temp_dir().join(format!("iq_ui_winmode_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe { std::env::set_var("XDG_CONFIG_HOME", &dir) };
    i_slint_backend_testing::init_no_event_loop();

    let m = WinMode::load("t");
    assert!(!m.full && m.size.is_none() && m.last.is_none());

    let main = iq_ui::ZoomDemo::new().unwrap();
    main.show().unwrap();
    let w = main.window();
    let mut m = WinMode::load("t");
    m.start(w);
    m.step_size(1, w);
    assert_eq!(m.size_text(), "1280 x 720");
    assert_eq!(w.size(), PhysicalSize::new(1280, 720));
    assert_eq!(WinMode::load("t").size, Some((1280, 720)), "kept");

    assert!(m.key(&winmode::f11(), false, false, w));
    assert!(m.is_full && w.is_fullscreen());
    assert!(WinMode::load("t").full, "full screen kept for the next start");
    assert!(!m.key(&winmode::f11(), true, false, w), "Ctrl+F11 is not the key");
    assert!(m.key(&winmode::f11(), false, false, w));
    assert!(!m.is_full && !w.is_fullscreen());
    assert!(!WinMode::load("t").full);

    m.step_size(-1, w);
    assert_eq!(m.size, None);
    w.set_size(PhysicalSize::new(1500, 820));
    m.remember(w);
    let mut again = WinMode::load("t");
    assert_eq!(again.window_size(), Some((1500, 820)));
    w.set_size(PhysicalSize::new(900, 600));
    again.start(w);
    assert_eq!(w.size(), PhysicalSize::new(1500, 820));

    m.toggle(w);
    let mut fs = WinMode::load("t");
    w.set_fullscreen(false);
    fs.start(w);
    assert!(fs.is_full && w.is_fullscreen(), "full screen at the start");
    w.set_fullscreen(false);

    let before = std::fs::read_to_string(dir.join("sgw/window_t")).unwrap();
    assert!(before.contains("full=1"), "the single player's saved choice is full screen: {before}");
    let mut seat = WinMode::load("t");
    seat.set_seat(1);
    w.set_size(PhysicalSize::new(1000, 700));
    seat.start(w);
    assert!(!seat.is_full && !w.is_fullscreen() && w.size() == PhysicalSize::new(1000, 700), "start leaves a seat's window to the lobby");
    assert!(seat.toggle(w) && w.is_fullscreen());
    assert!(!seat.toggle(w) && !w.is_fullscreen());
    seat.step_size(1, w);
    assert!(!seat.is_full);
    assert_eq!(w.size(), PhysicalSize::new(1000, 700), "a seat's window size is not the single player's");
    assert_eq!(std::fs::read_to_string(dir.join("sgw/window_t")).unwrap(), before, "nothing saved from a seat");

    use iq_sgwplay::windows_here::{self as wh, Tile};
    let places = wh::tiles_for(0, &[(1, 0)]);
    assert!(WinMode::load("t").full, "full screen saved");
    for (who, tile) in &places {
        let mut placed = WinMode::load("t");
        placed.tile = Some(*tile);
        placed.start(w);
        assert!(!w.is_fullscreen() && !placed.is_full, "{who:?}: no full screen from the saved choice");
        w.set_fullscreen(true);
        placed.lobby_on(0, Some((0, 0, 1920, 1080)), w);
        assert!(!w.is_fullscreen() && !placed.is_full && placed.seat == Some(0), "{who:?}: a window, not full screen");
        assert_eq!(w.size(), PhysicalSize::new(1056, 864), "{who:?}: 55% x 80% of the monitor");
        assert_eq!(wh::start(placed.tile), wh::Start::Window(*tile));
        placed.remember(w);
        assert!(placed.toggle(w) && w.is_fullscreen(), "F11 in a placed window");
        assert!(!placed.toggle(w) && !w.is_fullscreen());
        assert_eq!(std::fs::read_to_string(dir.join("sgw/window_t")).unwrap(), before, "nothing saved from a placed window");
    }
    let mut placed = WinMode::load("t");
    w.set_fullscreen(true);
    placed.lobby_window(1, w);
    assert!(!w.is_fullscreen() && !placed.is_full && placed.seat == Some(1), "no monitor known: still a window");
    placed.lobby(-1, w);
    assert!(placed.seat.is_none() && placed.is_full && w.is_fullscreen(), "the saved choice is back");
    w.set_fullscreen(false);
    assert_eq!(wh::start(wh::main_tile(&wh::tiles_for(0, &[]))), wh::Start::GameDefault);
    let _ = Tile::pair(0);

    let mut zoom = TextZoom::load("t", (400.0, 300.0));
    w.set_size(LogicalSize::new(1000.0, 700.0));
    let sec = iq_ui::WindowKeysDemo::new().unwrap();
    sec.window().set_size(LogicalSize::new(400.0, 300.0));
    sec.show().unwrap();
    let (mw, sw) = (main.as_weak(), sec.as_weak());
    let z = std::rc::Rc::new(std::cell::RefCell::new(zoom.clone()));
    let z2 = z.clone();
    sec.on_size_key(move |t, c, a| {
        let (m, s) = (mw.upgrade().unwrap(), sw.upgrade().unwrap());
        winmode::secondary_key(&mut z2.borrow_mut(), m.window(), s.window(), t.as_str(), c, a)
    });
    ctrl(sec.window(), "=");
    assert!((z.borrow().zoom - 1.1).abs() < 1e-3, "Ctrl+= in the secondary window: {}", z.borrow().zoom);
    assert!((sec.window().scale_factor() - 1.1).abs() < 1e-3);
    assert_eq!(sec.window().size(), PhysicalSize::new(440, 330), "the window grows, its layout keeps 400 x 300");
    ctrl(sec.window(), "0");
    assert!((sec.window().scale_factor() - 1.0).abs() < 1e-3);
    assert_eq!(sec.window().size(), PhysicalSize::new(400, 300));
    press(sec.window(), &winmode::f11());
    assert!(sec.window().is_fullscreen(), "F11 in a secondary window");
    press(sec.window(), &winmode::f11());
    assert!(!sec.window().is_fullscreen());
    zoom.zoom = 1.6;
    zoom.follow(sec.window());
    assert_eq!(sec.window().size(), PhysicalSize::new(640, 480));
    zoom.follow(sec.window());
    assert_eq!(sec.window().size(), PhysicalSize::new(640, 480), "a second follow changes nothing");
    let _ = std::fs::remove_dir_all(&dir);
}
