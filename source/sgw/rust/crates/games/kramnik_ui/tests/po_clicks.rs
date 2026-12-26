// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, Model};

fn click(win: &kramnik_ui::MainWindow, p: LogicalPosition) {
    let w = win.window();
    w.dispatch_event(WindowEvent::PointerMoved { position: p });
    w.dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Left });
}

fn square(win: &kramnik_ui::MainWindow, sq: &str) -> LogicalPosition {
    let b = sq.as_bytes();
    let (col, row) = ((b[0] - b'a') as f32, 8.0 - (b[1] - b'0') as f32);
    let s = win.get_sq();
    LogicalPosition::new(win.get_board_ox() + (col + 0.5) * s, win.get_board_oy() + (row + 0.5) * s)
}

fn rig(tag: &str) -> (kramnik_ui::MainWindow, std::rc::Rc<std::cell::RefCell<kramnik_ui::App>>) {
    rig_sized(tag, 1600.0, 960.0)
}

fn rig_sized(tag: &str, w: f32, hgt: f32) -> (kramnik_ui::MainWindow, std::rc::Rc<std::cell::RefCell<kramnik_ui::App>>) {
    let h = std::path::PathBuf::from(std::env::var("TEST_SCRATCH").unwrap_or_else(|_| std::env::temp_dir().display().to_string()))
        .join(format!("kramnik_po_{tag}_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    i_slint_backend_testing::init_no_event_loop();
    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(w, hgt));
    win.show().unwrap();
    st.borrow_mut().set_data_dir(&h.join("data"));
    kramnik_ui::refresh(&win, &st);
    (win, st)
}

#[test]
fn k1_clicking_a_move_in_the_list_shows_that_position() {
    hermetic_home();
    let (win, st) = rig("k1");
    for (a, b) in [("e2", "e4"), ("e7", "e5"), ("g1", "f3")] {
        click(&win, square(&win, a));
        click(&win, square(&win, b));
        kramnik_ui::refresh(&win, &st);
    }
    let n = st.borrow().game.history.len();
    assert!(n >= 3, "three moves by clicks, got {n}");
    let flow: Vec<_> = (0..win.get_flow().row_count()).map(|i| win.get_flow().row_data(i).unwrap()).collect();
    let first = flow.iter().find(|f| !f.num && f.ply == 1).unwrap_or_else(|| panic!("ply 1 in the move list: {flow:?}"));
    let p = LogicalPosition::new(win.get_sw_x() + 1.0 + first.x + first.w / 2.0, win.get_menu_height() + win.get_moves_y() + 1.0 + first.y + 12.0);
    eprintln!("click {first:?} at {p:?}");
    click(&win, p);
    kramnik_ui::refresh(&win, &st);
    assert_eq!(st.borrow().review, Some(1), "the board shows the position after 1.e4");
}

#[test]
fn k2_view_2d_board_after_3d() {
    hermetic_home();
    let (win, st) = rig("k2");
    win.invoke_menu_activated(163);
    kramnik_ui::refresh(&win, &st);
    assert!(win.get_three_d(), "3D board on");
    let menus: Vec<_> = (0..win.get_menus().row_count()).map(|i| win.get_menus().row_data(i).unwrap()).collect();
    let vi = menus.iter().position(|m| m.title.replace('&', "") == "View").expect("View menu");
    let mut x = 0.0;
    for m in &menus[..vi] { x += 10.0 + 8.0 * m.title.replace('&', "").len() as f32 + 10.0; }
    eprintln!("menus {:?}", menus.iter().map(|m| m.title.to_string()).collect::<Vec<_>>());
    let _ = x;
    let view = &menus[vi];
    let it = (0..view.items.row_count()).map(|i| view.items.row_data(i).unwrap()).find(|e| e.text.replace('&', "") == "2D board").expect("2D board item");
    eprintln!("2D item y {} h {} id {}", it.y, it.h, it.id);
    win.invoke_menu_activated(it.id);
    kramnik_ui::refresh(&win, &st);
    assert!(!win.get_three_d(), "View > 2D board turns the 3D board off");
}

#[test]
fn k1_k2_render_time_of_the_3d_board_at_the_pos_size() {
    hermetic_home();
    let mut sc = kramnik_ui::board3d::Scene::new();
    sc.on = true;
    let (pw, ph) = sc.draw_size(1054.0, 999.0);
    for ss in [2u32, 1] {
        let t = std::time::Instant::now();
        let n = 3;
        for _ in 0..n { let _ = sc.render(pw, ph, ss); }
        eprintln!("3D render {pw}x{ph} ss {ss}: {:.0} ms each", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
    }
}

#[test]
fn k1_k2_with_the_pos_settings() {
    hermetic_home();
    let Ok(toml) = std::env::var("PO_TOML") else { eprintln!("PO_TOML not set: skipped"); return };
    let (win, st) = rig_sized("posettings", 1920.0, 1045.0);
    let dir = std::path::PathBuf::from(&toml).parent().unwrap().join(format!("run_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("kramnik.toml");
    std::fs::copy(&toml, &p).unwrap();
    st.borrow_mut().use_settings_file(p, &dir.join("no_qsettings.conf"));
    st.borrow_mut().game.mode = kramnik::Mode::Human;
    kramnik_ui::refresh(&win, &st);
    eprintln!("three_d {} timed {} ana {}", win.get_three_d(), win.get_timed(), win.get_ana_visible());
    assert!(win.get_three_d(), "the PO's board_style 3d");
    for (a, b) in [("e2", "e4"), ("e7", "e5"), ("g1", "f3")] {
        for sq in [a, b] {
            let i = { let x = sq.as_bytes(); ((x[1] - b'1') as usize) * 8 + (x[0] - b'a') as usize };
            st.borrow_mut().click_square(i);
        }
        kramnik_ui::refresh(&win, &st);
    }
    let t = std::time::Instant::now();
    for k in 0..20 {
        let p = LogicalPosition::new(win.get_board_ox() + 100.0 + k as f32 * 20.0, win.get_board_oy() + 300.0);
        win.window().dispatch_event(WindowEvent::PointerMoved { position: p });
    }
    let moves = t.elapsed().as_secs_f64() * 1000.0 / 20.0;
    let t = std::time::Instant::now();
    kramnik_ui::render3d(&win, &st, None);
    eprintln!("per pointer move: {moves:.1} ms; a still 3D redraw: {:.0} ms; dirty after moves {}", t.elapsed().as_secs_f64() * 1000.0, st.borrow().scene.dirty);
    kramnik_ui::render3d(&win, &st, Some(1));
    let before = st.borrow().scene.render(200, 200, 1);
    let flow: Vec<_> = (0..win.get_flow().row_count()).map(|i| win.get_flow().row_data(i).unwrap()).collect();
    let first = flow.iter().find(|f| !f.num && f.ply == 1).expect("ply 1");
    let p = LogicalPosition::new(win.get_sw_x() + 1.0 + first.x + first.w / 2.0, win.get_menu_height() + win.get_moves_y() + 1.0 + first.y + 12.0);
    click(&win, p);
    kramnik_ui::refresh(&win, &st);
    let after = st.borrow().scene.render(200, 200, 1);
    eprintln!("history {} review {:?} 3D picture changed {}", st.borrow().game.history.len(), st.borrow().review, before != after);
    assert_eq!(st.borrow().review, Some(1));
    assert_ne!(before, after, "the 3D board shows the position after 1.e4");
    win.invoke_menu_activated(162);
    kramnik_ui::refresh(&win, &st);
    assert!(!win.get_three_d(), "View > 2D board");
}

#[test]
fn k1_k2_the_3d_board_redraws_only_on_a_change() {
    hermetic_home();
    let (win, st) = rig_sized("redraw", 1920.0, 1045.0);
    for (a, b) in [("e2", "e4"), ("e7", "e5"), ("g1", "f3")] {
        click(&win, square(&win, a));
        click(&win, square(&win, b));
        kramnik_ui::refresh(&win, &st);
    }
    win.invoke_menu_activated(163);
    kramnik_ui::refresh(&win, &st);
    assert!(win.get_three_d());
    kramnik_ui::render3d(&win, &st, Some(1));
    assert!(!st.borrow().scene.dirty);
    for _ in 0..5 {
        kramnik_ui::refresh(&win, &st);
    }
    for k in 0..10 {
        let p = LogicalPosition::new(win.get_board_ox() + 100.0 + k as f32 * 20.0, win.get_board_oy() + 300.0);
        win.window().dispatch_event(WindowEvent::PointerMoved { position: p });
    }
    assert!(!st.borrow().scene.dirty, "syncs and pointer moves with nothing changed: no redraw");
    let flow: Vec<_> = (0..win.get_flow().row_count()).map(|i| win.get_flow().row_data(i).unwrap()).collect();
    let first = flow.iter().find(|f| !f.num && f.ply == 1).expect("ply 1");
    click(&win, LogicalPosition::new(win.get_sw_x() + 1.0 + first.x + first.w / 2.0, win.get_menu_height() + win.get_moves_y() + 1.0 + first.y + 12.0));
    kramnik_ui::refresh(&win, &st);
    assert_eq!(st.borrow().review, Some(1));
    assert!(st.borrow().scene.dirty, "the move list click redraws the 3D board");
    kramnik_ui::render3d(&win, &st, Some(1));
    win.invoke_menu_activated(162);
    kramnik_ui::refresh(&win, &st);
    assert!(!win.get_three_d(), "View > 2D board");
}

#[test]
fn k4_refresh_keeps_the_menu_model_and_its_open_dropdown() {
    hermetic_home();
    let (win, st) = rig("k4");
    let m1 = win.get_menus();
    for _ in 0..5 {
        kramnik_ui::refresh(&win, &st);
    }
    assert!(m1 == win.get_menus(), "a refresh with nothing new rebuilt the menu bar");
    let before = win.get_menus();
    let ticked = |m: &slint::ModelRc<kramnik_ui::MenuDef>| -> Vec<bool> { m.iter().flat_map(|d| d.items.iter().map(|i| i.checked).collect::<Vec<_>>()).collect() };
    let flip = !st.borrow().show_targets;
    st.borrow_mut().show_targets = flip;
    kramnik_ui::refresh(&win, &st);
    assert!(before != win.get_menus(), "a changed tick did not reach the menu bar");
    assert_ne!(ticked(&before), ticked(&win.get_menus()));
}

#[test]
fn k5_alt_mnemonics_for_every_menu_and_item() {
    hermetic_home();
    let (win, st) = rig("k5");
    let menus = win.get_menus();
    let mut heads: Vec<String> = vec![];
    for d in menus.iter() {
        assert!(!d.mn.is_empty(), "heading {} has no letter", d.title);
        assert_eq!(format!("{}{}{}", d.pre, d.mn, d.post), d.title.to_string());
        heads.push(d.mn.to_lowercase());
        let mut own: Vec<String> = vec![];
        for it in d.items.iter().filter(|it| !it.separator) {
            assert!(!it.mn.is_empty(), "{} > {} has no letter", d.title, it.text);
            assert_eq!(format!("{}{}{}", it.pre, it.mn, it.post), it.text.to_string());
            own.push(it.mn.to_lowercase());
        }
        let n = own.len();
        own.sort();
        own.dedup();
        assert_eq!(own.len(), n, "{}: two items share a letter", d.title);
    }
    let n = heads.len();
    heads.sort();
    heads.dedup();
    assert_eq!(heads.len(), n, "two headings share a letter");
    let view = menus.iter().position(|d| d.title == "View").expect("a View menu") as i32;
    let seq = win.get_menu_open_seq();
    assert!(win.invoke_key("v".into(), false, true, false, false, false, false));
    assert_eq!((win.get_menu_open_which(), win.get_menu_open_seq()), (view, seq + 1), "Alt+V did not open View");
    st.borrow_mut().scene.on = true;
    assert!(win.invoke_menu_letter(view, "2".into()), "2 in the View menu");
    assert!(!st.borrow().scene.on, "View > 2D board did not run");
    assert!(!win.invoke_menu_letter(view, "#".into()));
}

#[test]
fn k7_book_rows_survive_refreshes_and_a_click_plays_the_move() {
    hermetic_home();
    let (win, st) = rig("k7");
    {
        let mut a = st.borrow_mut();
        a.aids.visible = true;
        a.set_aid("book", true);
    }
    kramnik_ui::refresh(&win, &st);
    let rows = win.get_ana().book_rows;
    assert!(slint::Model::row_count(&rows) > 0, "no book rows at the start");
    win.invoke_ana_book_hover(0);
    for _ in 0..3 {
        kramnik_ui::refresh(&win, &st);
    }
    assert!(rows == win.get_ana().book_rows, "a refresh rebuilt the book rows");
    win.invoke_ana_book_play(0);
    assert_eq!(st.borrow().game.history.len(), 1, "the book move was not played");
}

#[test]
fn k9_text_lines_name_the_position_after_their_move() {
    hermetic_home();
    use kramnik_ui::dialogs::{move_ref, text_rows};
    assert_eq!(move_ref("1. e4"), Some(1));
    assert_eq!(move_ref("12. Nf3?!   (+0.30 to -0.20)"), Some(23));
    assert_eq!(move_ref("12... Qxd5?? lost the queen"), Some(24));
    assert_eq!(move_ref("On move 12 you could have played 12...Bxf2+ instead."), Some(24));
    assert_eq!(move_ref("You were 1.5 pawns up after 20 moves."), None);
    let rows = text_rows("Opening\n3. Bc4 Nf6\n      Inaccuracy: it lost 0.40 pawns.\n\nA plan without a move.");
    let plies: Vec<i32> = rows.iter().map(|r| r.ply).collect();
    assert_eq!(plies, vec![-1, 5, 5, -1, -1]);
}

#[test]
fn a1_text_size_steps_within_the_window_and_is_kept() {
    hermetic_home();
    let (win, st) = rig_sized("a1", 1600.0, 960.0);
    let cfg = std::env::temp_dir().join(format!("kramnik_a1_cfg_{}", std::process::id()));
    unsafe { std::env::set_var("XDG_CONFIG_HOME", &cfg) };
    st.borrow_mut().text_zoom = iq_ui::textzoom::TextZoom::load("kramnik", (960.0, 640.0));
    let base = win.window().scale_factor();
    let ctrl = |t: &str| win.invoke_key(t.into(), true, false, false, false, false, false);
    assert!(ctrl("+"));
    assert!((win.window().scale_factor() - base * 1.1).abs() < 1e-3, "Ctrl+plus: {}", win.window().scale_factor());
    assert!(ctrl("="));
    assert!((win.window().scale_factor() - base * 1.25).abs() < 1e-3);
    let lw = win.window().size().to_logical(win.window().scale_factor()).width;
    assert!((lw - 1600.0 / 1.25).abs() < 2.0, "logical width {lw}");
    assert!(ctrl("+"));
    assert!((st.borrow().text_zoom.zoom - 1.4).abs() < 1e-3);
    assert!(ctrl("+"));
    assert!((st.borrow().text_zoom.zoom - 1.4).abs() < 1e-3, "a step past the window's size");
    assert!(st.borrow().note.contains("Make the window bigger"), "{}", st.borrow().note);
    kramnik_ui::refresh(&win, &st);
    assert!(win.get_col_content_h() > win.get_col_h(), "content {} window {}", win.get_col_content_h(), win.get_col_h());
    assert!(win.get_moves_h() >= 150.0, "move list {}", win.get_moves_h());
    let saved = std::fs::read_to_string(cfg.join("sgw/text_size_kramnik")).unwrap();
    assert_eq!(saved.trim(), "1.4");
    assert!((iq_ui::textzoom::TextZoom::load("kramnik", (960.0, 640.0)).zoom - 1.4).abs() < 1e-3);
    assert!(ctrl("-"));
    assert!((st.borrow().text_zoom.zoom - 1.25).abs() < 1e-3);
    assert!(ctrl("0"));
    assert!((win.window().scale_factor() - base).abs() < 1e-3);
    use slint::Model;
    let view = win.get_menus().iter().find(|d| d.title == "View").unwrap();
    let texts: Vec<String> = view.items.iter().map(|i| i.text.to_string()).collect();
    for t in ["Larger text", "Smaller text", "Normal text size (now 100%)"] {
        assert!(texts.iter().any(|x| x == t), "{t} missing from View: {texts:?}");
    }

    st.borrow_mut().profile = Some(kramnik::rating::Profile::new("Player", 1500, None));
    st.borrow_mut().open_rating();
    kramnik_ui::refresh(&win, &st);
    let rw = kramnik_ui::dialogs::with_rating_window(|w| w.as_weak()).expect("the rating window");
    let rw = rw.upgrade().unwrap();
    let before = rw.window().size();
    let key = |w: &slint::Window, t: &str, ctrl: bool| {
        use slint::platform::{Key, WindowEvent};
        let c: slint::SharedString = char::from(Key::Control).to_string().into();
        if ctrl {
            w.dispatch_event(WindowEvent::KeyPressed { text: c.clone() });
        }
        w.dispatch_event(WindowEvent::KeyPressed { text: t.into() });
        w.dispatch_event(WindowEvent::KeyReleased { text: t.into() });
        if ctrl {
            w.dispatch_event(WindowEvent::KeyReleased { text: c });
        }
    };
    key(rw.window(), "=", true);
    assert!((st.borrow().text_zoom.zoom - 1.1).abs() < 1e-3, "Ctrl+= in the rating window: {}", st.borrow().text_zoom.zoom);
    assert!((rw.window().scale_factor() - base * 1.1).abs() < 1e-3, "the rating window follows");
    assert!((win.window().scale_factor() - base * 1.1).abs() < 1e-3, "the main window too");
    let grown = rw.window().size();
    assert!(grown.width > before.width && grown.height > before.height, "the window grows: {before:?} -> {grown:?}");
    key(rw.window(), "0", true);
    assert!((rw.window().scale_factor() - base).abs() < 1e-3);
    let f11 = iq_ui::winmode::f11();
    key(rw.window(), &f11, false);
    assert!(rw.window().is_fullscreen(), "F11 in the rating window");
    key(rw.window(), &f11, false);
    assert!(!rw.window().is_fullscreen());

    st.borrow_mut().win_mode = iq_ui::winmode::WinMode::load("kramnik");
    assert!(win.invoke_key(f11.as_str().into(), false, false, false, false, false, false));
    assert!(win.window().is_fullscreen() && iq_ui::winmode::WinMode::load("kramnik").full);
    kramnik_ui::refresh(&win, &st);
    let view = win.get_menus().iter().find(|d| d.title == "View").unwrap();
    assert!(view.items.iter().any(|i| i.text == "Full screen" && i.checked && i.key == "F11"));
    assert!(win.invoke_key(f11.as_str().into(), false, false, false, false, false, false));
    assert!(!win.window().is_fullscreen() && !iq_ui::winmode::WinMode::load("kramnik").full);
    let vi = win.get_menus().iter().position(|d| d.title == "View").unwrap() as i32;
    assert!(win.invoke_menu_letter(vi, "w".into()), "W in the View menu");
    assert_eq!(win.window().size(), slint::PhysicalSize::new(1280, 720));
    assert_eq!(iq_ui::winmode::WinMode::load("kramnik").size, Some((1280, 720)));
    let saved = std::fs::read_to_string(cfg.join("sgw/window_kramnik")).unwrap();
    st.borrow_mut().screen_wanted = Some(1);
    kramnik_ui::padnav::run(&win, &st);
    assert_eq!(st.borrow().win_mode.seat, Some(1));
    assert!(win.invoke_key(f11.as_str().into(), false, false, false, false, false, false));
    assert!(win.invoke_menu_letter(vi, "w".into()));
    assert_eq!(std::fs::read_to_string(cfg.join("sgw/window_kramnik")).unwrap(), saved, "nothing saved from a seat's window");
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
