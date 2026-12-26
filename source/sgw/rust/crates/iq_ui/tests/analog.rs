// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_llm::PictureReading;
use iq_ui::analog::*;
use iq_ui::analog_ui::{AnalogTable, AnalogTableOptions, Page};
use iq_vision::calib::Surface;
use iq_vision::cards::CardId;
use iq_vision::ownership::HEAD_TRACKER_MESSAGE;
use iq_vision::synth::{Item, Scene, View};
use iq_vision::camera::PictureCamera;
use iq_vision::{Camera, Pt, Rgb};
use slint::Model;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("analog").join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join("analog_home");
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
    }
    d
}

fn view() -> View {
    View::tilted(640, 480, 40.0, 0.12)
}

fn table_picture() -> Rgb {
    let mut s = Scene::new(480.0, 480.0);
    for (k, c) in CardId::all().step_by(13).take(3).enumerate() {
        s.items.push(Item::Card { card: c, centre: Pt::new(150.0 + 90.0 * k as f64, 240.0), angle: 0.1 * k as f64 });
    }
    dim(s.render(&view(), 1.0))
}

fn dim(mut r: Rgb) -> Rgb {
    r.data.iter_mut().for_each(|v| *v = (*v as u16 * 9 / 10) as u8);
    r
}

fn opts(dir: &Path) -> AnalogTableOptions {
    let proc_root = dir.join("proc");
    std::fs::create_dir_all(&proc_root).unwrap();
    AnalogTableOptions {
        game_folder: Some(dir.join("game")),
        home: Some(dir.join("home")),
        surface: Surface::CardTable { north: 0 },
        width_mm: 480.0,
        height_mm: 480.0,
        camera_height_mm: 700.0,
        devices: vec![dir.join("video0"), dir.join("video1")],
        proc_root,
        tracker_home: Some(dir.join("tracker")),
        calibration_path: Some(dir.join("config/sgw/analog_table.toml")),
        pictures_path: Some(dir.join("config/sgw/pictures.toml")),
        pages: Page::ALL.to_vec(),
    }
}

fn opener() -> Opener {
    Box::new(|p: &Path| Ok(Box::new(PictureCamera::new(&p.display().to_string(), vec![table_picture()], true)) as Box<dyn Camera>))
}

thread_local!(static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

fn table(o: AnalogTableOptions) -> AnalogTable {
    if !INIT.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
    let t = AnalogTable::new(o, opener()).unwrap();
    t.win.show().unwrap();
    t.win.window().set_size(slint::LogicalSize::new(960.0, 680.0));
    t
}

fn labels(t: &AnalogTable) -> Vec<String> {
    iq_ui::pointscan::scan(&t.win, None).into_iter().map(|p| p.label).collect()
}

#[test]
fn alt_letters_are_unique_on_every_page_and_every_control_is_a_pad_point() {
    let d = scratch("letters");
    let t = table(opts(&d));
    t.pick(0).unwrap();
    t.set_corrections("Trick 1", vec![CorrectionRow::new("North", "queen of hearts", true)]);
    for p in Page::ALL {
        t.show_page(p);
        let bs = t.page_buttons();
        let letters: Vec<char> = bs.iter().filter_map(|b| b.letter()).collect();
        let mut u = letters.clone();
        u.sort();
        u.dedup();
        assert_eq!(u.len(), letters.len(), "{p:?}: {letters:?}");
        let shown = labels(&t);
        for b in bs.iter().filter(|b| !b.id.starts_with("choose:")) {
            assert!(shown.contains(&b.label()), "{p:?}: {} is not a pad point in {shown:?}", b.label());
        }
        let text: String = bs.iter().map(|b| b.label()).collect::<Vec<_>>().join(" ");
        for bad in ["Inc", "Ltd", "GmbH"] {
            assert!(!text.contains(bad));
        }
    }
    t.show_page(Page::PictureReading);
    let shown = labels(&t);
    for (_, text, _) in reading_choices() {
        let l = ButtonSpec::new("x", text).label();
        assert!(shown.contains(&l), "{l} not reachable");
    }
    t.show_page(Page::Corrections);
    assert!(labels(&t).contains(&"Change: North".to_string()));
}

#[test]
fn the_head_trackers_camera_is_refused_in_plain_words() {
    let d = scratch("tracker");
    let o = opts(&d);
    std::fs::create_dir_all(o.proc_root.join("4242")).unwrap();
    std::fs::create_dir_all(d.join("tracker")).unwrap();
    std::fs::write(d.join("tracker/kind"), "webcam\n").unwrap();
    std::fs::write(d.join("tracker/pids"), "tracker 4242\n").unwrap();
    let t = table(o);
    assert_eq!(t.pick(0), Err(HEAD_TRACKER_MESSAGE.to_string()));
    assert_eq!(t.status_line(), HEAD_TRACKER_MESSAGE);
    assert_eq!(t.setup_message(), HEAD_TRACKER_MESSAGE);
    assert!(t.win.get_setup_message().contains("head tracker"));
    assert!(t.win.get_cameras().iter().all(|c| c.note == "In use by the head tracker"));
    assert!(t.take_camera().is_none());
}

#[test]
fn a_free_camera_gives_a_live_picture_and_the_plain_status() {
    let d = scratch("live");
    let t = table(opts(&d));
    assert_eq!(t.status_line(), "No table camera found");
    t.pick(1).unwrap();
    assert!(t.win.get_has_preview());
    assert_eq!((t.win.get_pic_w(), t.win.get_pic_h()), (640, 480));
    assert_eq!(t.status_line(), "The camera is on: calibrate the table first");
    assert!(t.win.get_light_line().starts_with("Light: good"), "{}", t.win.get_light_line());
    assert!(t.win.get_light_line().contains("leave zoom and focus alone"), "{}", t.win.get_light_line());
    for _ in 0..8 {
        assert!(t.tick());
    }
    assert!(t.win.get_light_line().contains("picture is steady"), "{}", t.win.get_light_line());
    t.show_page(Page::Camera);
    let p = iq_ui::pointscan::scan(&t.win, None).into_iter().find(|p| p.label == "Camera 1 (video0)").unwrap();
    assert!(iq_ui::pointscan::click_id(t.win.window(), &p.id));
    assert!(t.win.get_cameras().row_data(0).unwrap().chosen);
    assert!(t.key("n", false, true));
    assert_eq!(t.page(), Page::Calibrate);
}

#[test]
fn four_corners_calibrate_save_and_load() {
    let d = scratch("calib");
    let o = opts(&d);
    let cal_path = o.calibration_path.clone().unwrap();
    let t = table(o);
    t.pick(0).unwrap();
    t.press("to-calibrate");
    assert!(t.win.get_instruction().contains("corner 1 of 4"));
    let v = view();
    for c in &v.corners_px {
        t.mark(c.x / 640.0, c.y / 480.0);
    }
    let (line, kind) = t.calib_result();
    assert_eq!(kind, 1, "{line}");
    assert!(line.starts_with("Calibrated"));
    let before = t.corners()[3];
    assert!(t.key(&char::from(slint::platform::Key::RightArrow).to_string(), false, false));
    assert!((t.corners()[3].x - before.x - 3.2).abs() < 1e-6);
    assert!(t.key("a", false, true), "Alt+A accepts");
    assert!(cal_path.exists());
    let cal = t.calibration().unwrap();
    let mid = cal.table_point(Pt::new(320.0, 260.0));
    assert!(mid.x > 150.0 && mid.x < 330.0, "{mid:?}");
    let t2 = table(opts(&d));
    assert_eq!(t2.corners().len(), 0, "the saved corners are not used unasked");
    t2.press("load");
    assert_eq!(t2.corners().len(), 4);
    assert_eq!(t2.corners()[3].x, before.x + 3.2);
}

#[test]
fn bad_corners_give_the_plain_calibration_error() {
    let d = scratch("calib_bad");
    let t = table(opts(&d));
    t.pick(0).unwrap();
    t.press("to-calibrate");
    for (x, y) in [(0.1, 0.1), (0.9, 0.9), (0.9, 0.1), (0.1, 0.9)] {
        t.mark(x, y);
    }
    let (line, kind) = t.calib_result();
    assert_eq!((line.as_str(), kind), ("The four corners do not make a proper shape: pick them in order round the table", 2));
    assert!(!t.page_buttons().iter().find(|b| b.id == "accept").unwrap().enabled);
    t.press("clear");
    for (x, y) in [(0.45, 0.45), (0.55, 0.45), (0.55, 0.55), (0.45, 0.55)] {
        t.mark(x, y);
    }
    assert!(t.calib_result().0.starts_with("The table fills only 1 percent"), "{}", t.calib_result().0);
    t.press("load");
    assert_eq!(t.calib_result(), ("Not found: there is no saved calibration yet".to_string(), 2));
    t.press("clear");
    let spots: Vec<_> = iq_ui::pointscan::scan(&t.win, None).into_iter().filter(|p| p.label.is_empty()).collect();
    assert!(spots.len() >= 40, "the picture's spots are pad points: {}", spots.len());
    assert!(iq_ui::pointscan::click_id(t.win.window(), &spots[0].id));
    assert_eq!(t.corners().len(), 1);
}

#[test]
fn picture_reading_is_online_by_default_and_saved_separately() {
    let d = scratch("reading");
    let o = opts(&d);
    let path = o.pictures_path.clone().unwrap();
    assert!(!path.exists());
    let t = table(o);
    assert_eq!(t.reading(), PictureReading::Online);
    t.show_page(Page::PictureReading);
    let ex = t.win.get_explanation().to_string();
    assert!(ex.starts_with("Picture reading is on by default."), "{ex}");
    assert!(ex.contains("Now and then the camera is unsure"), "{ex}");
    assert!(ex.contains("a picture of the table goes to the online model"), "{ex}");
    assert!(ex.contains("To send no pictures, choose Off here."), "{ex}");
    for bad in ["unless you turn it on", "service", "LAN"] {
        assert!(!ex.contains(bad), "{bad}: {ex}");
    }
    assert_eq!(t.win.get_reading_note(), "Nothing is stored unless you ask for it.");
    assert!(t.win.get_choices().row_data(2).unwrap().chosen, "Online is the chosen row");
    assert!(!t.win.get_choices().row_data(0).unwrap().chosen);
    assert!(!path.exists(), "showing the default writes nothing");
    assert!(t.key("f", false, true), "Alt+F: off");
    assert_eq!(t.reading(), PictureReading::Off);
    assert_eq!(iq_llm::PictureSetting::read(&path).reading, PictureReading::Off);
    assert!(t.win.get_choices().row_data(0).unwrap().chosen);
    assert!(t.key("n", false, true), "Alt+N: online");
    assert_eq!(t.reading(), PictureReading::Online);
    assert!(std::fs::read_to_string(&path).unwrap().contains("reading = \"online\""));
    t.choose(1);
    assert_eq!(iq_llm::PictureSetting::read(&path).reading, PictureReading::Local);
    let p = iq_ui::pointscan::scan(&t.win, None).into_iter().find(|p| p.label == "Off").unwrap();
    assert!(iq_ui::pointscan::click_id(t.win.window(), &p.id));
    assert_eq!(t.reading(), PictureReading::Off);
    let again = table(opts(&d));
    assert_eq!(again.reading(), PictureReading::Off);
}

#[test]
fn a_change_button_asks_the_game_and_the_row_is_replaced() {
    let d = scratch("corr");
    let t = table(opts(&d));
    t.set_corrections(
        "Trick 4",
        vec![CorrectionRow::new("First card", "seven of spades", false), CorrectionRow::new("Second card", "king of spades", true)],
    );
    let asked = Rc::new(RefCell::new(Vec::new()));
    let a = asked.clone();
    t.on_change(move |i| a.borrow_mut().push(i));
    t.show_page(Page::Corrections);
    assert_eq!(t.win.get_corr_title(), "Trick 4");
    let p = iq_ui::pointscan::scan(&t.win, None).into_iter().find(|p| p.label == "Change: Second card").unwrap();
    assert!(iq_ui::pointscan::click_id(t.win.window(), &p.id));
    assert_eq!(*asked.borrow(), vec![1]);
    t.set_row(1, CorrectionRow::new("Second card", "king of clubs", false));
    assert_eq!(t.rows()[1].read, "king of clubs");
    assert!(!t.page_buttons().iter().find(|b| b.id == "start").unwrap().enabled, "start needs an accepted calibration");
}

#[test]
fn the_sticker_sheet_is_written_where_the_player_says() {
    let d = scratch("sheet");
    let o = opts(&d);
    let game = o.game_folder.clone().unwrap();
    std::fs::create_dir_all(&game).unwrap();
    assert_eq!(sheet_start_folder(Some(&game), Some(&d)), game);
    assert_eq!(sheet_start_folder(None, Some(&d)), d);
    let t = table(o);
    t.show_page(Page::StickerSheet);
    assert!(t.key("w", false, true), "Alt+W opens the browser");
    assert!(t.browser_open());
    t.browser("name", 0, "markers");
    t.browser("choose", 0, "");
    assert!(!t.browser_open());
    let (msg, bad) = t.sheet_message();
    assert!(!bad && msg.starts_with("Sticker sheet written"), "{msg}");
    let pdf = std::fs::read(game.join("markers.pdf")).unwrap();
    let png = std::fs::read(game.join("markers.png")).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    assert!(png.starts_with(b"\x89PNG"));
    t.press("sheet");
    t.browser("cancel", 0, "");
    assert!(!t.browser_open());
}

#[test]
fn close_and_esc_reach_the_game() {
    let d = scratch("close");
    let t = table(opts(&d));
    let n = Rc::new(RefCell::new(0));
    let m = n.clone();
    t.on_close(move || *m.borrow_mut() += 1);
    assert!(t.key("x", false, true));
    assert!(t.key(&char::from(slint::platform::Key::Escape).to_string(), false, false));
    assert_eq!(*n.borrow(), 2);
}

#[test]
fn accept_calls_the_game_by_every_route() {
    let d = scratch("on_accept");
    let t = table(opts(&d));
    t.pick(0).unwrap();
    t.press("to-calibrate");
    for c in &view().corners_px {
        t.mark(c.x / 640.0, c.y / 480.0);
    }
    let got: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(vec![]));
    let g = got.clone();
    t.on_accept(move |cal| g.borrow_mut().push(cal.corners_px.len()));
    t.press("accept");
    assert!(t.key("a", false, true));
    let p = iq_ui::pointscan::scan(&t.win, None).into_iter().find(|p| p.label == "Accept").unwrap();
    assert!(iq_ui::pointscan::click_id(t.win.window(), &p.id));
    assert_eq!(*got.borrow(), vec![4, 4, 4]);
    t.press("clear");
    t.press("accept");
    assert_eq!(got.borrow().len(), 3);
}

#[test]
fn a_games_own_buttons_and_page_get_letters_pad_points_and_its_callback() {
    let d = scratch("game_buttons");
    let t = table(opts(&d));
    t.pick(0).unwrap();
    let pressed: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(vec![]));
    let p2 = pressed.clone();
    t.on_game_button(move |id| p2.borrow_mut().push(id.to_string()));
    let e = t.set_game_buttons(Page::Camera, vec![ButtonSpec::new("learn", "Learn this deck n&ow")]).unwrap_err();
    assert!(e.contains("Alt+O") && e.contains("Go on"), "{e}");
    assert!(t.set_game_buttons(Page::Camera, vec![ButtonSpec::new("x", "Sa&mple")]).is_err(), "Ca&mera's letter");
    assert!(t.set_game_buttons(Page::Camera, vec![ButtonSpec::new("a", "&Deal"), ButtonSpec::new("b", "&Draw")]).is_err(), "clash between the game's own");
    assert!(t.win.get_game_buttons().row_count() == 0);
    t.set_game_buttons(Page::Corrections, vec![ButtonSpec::new("learn", "Learn this &deck"), ButtonSpec::new("claim", "Claim the &rest")]).unwrap();
    t.show_page(Page::Corrections);
    let ids: Vec<String> = t.page_buttons().iter().map(|b| b.id.clone()).collect();
    assert!(ids.contains(&"game:learn".to_string()) && ids.contains(&"start".to_string()), "{ids:?}");
    let shown = labels(&t);
    assert!(shown.contains(&"Learn this deck".to_string()) && shown.contains(&"Claim the rest".to_string()), "{shown:?}");
    assert!(t.key("d", false, true));
    let p = iq_ui::pointscan::scan(&t.win, None).into_iter().find(|p| p.label == "Claim the rest").unwrap();
    assert!(iq_ui::pointscan::click_id(t.win.window(), &p.id));
    assert_eq!(*pressed.borrow(), vec!["learn".to_string(), "claim".to_string()]);
    t.show_page(Page::Camera);
    assert_eq!(t.win.get_game_buttons().row_count(), 0);
    assert!(t.set_game_page("Tab &x", "Board", "", vec![]).is_err(), "Close (&X) is on several pages");
    t.set_game_page("&Game", "Board 1", "Deal and lay the hands face up.", vec![ButtonSpec::new("start", "&Start board 1").primary(true)])
        .unwrap();
    let tabs: Vec<String> = t.page_buttons().iter().filter(|b| b.id.starts_with("tab:")).map(|b| b.label()).collect();
    assert_eq!(tabs.last().map(String::as_str), Some("Game"), "{tabs:?}");
    assert!(t.key("g", false, true));
    assert_eq!(t.page(), Page::Game);
    assert_eq!(t.win.get_game_title(), "Board 1");
    assert!(labels(&t).contains(&"Start board 1".to_string()));
    assert!(t.key("s", false, true));
    assert_eq!(pressed.borrow().last().map(String::as_str), Some("start"));
    for p in Page::ALL.iter().copied().chain([Page::Game]) {
        t.show_page(p);
        let letters: Vec<char> = t.page_buttons().iter().filter_map(|b| b.letter()).collect();
        let mut u = letters.clone();
        u.sort();
        u.dedup();
        assert_eq!(u.len(), letters.len(), "{p:?}: {letters:?}");
    }
}

#[test]
fn go_board_lines_follow_the_cameras_count_unless_chosen() {
    use iq_vision::gridcount::LineCount;
    let count = |n: usize, conf: f64| LineCount { across: n, down: n, confidence: conf, scores: Vec::new() };
    let mut m = iq_ui::analog::CalibModel::new(Surface::GoBoard { lines: 9 }, 176.0, 189.6, 700.0);
    m.picture = (640, 480);
    for (x, y) in [(0.2, 0.1), (0.8, 0.1), (0.8, 0.9), (0.2, 0.9)] {
        m.mark(x, y);
    }
    assert!(m.wants_count());
    m.take_count(count(13, 0.8));
    assert_eq!(m.lines(), Some(13));
    assert!((m.width_mm - 264.0).abs() < 1e-9 && (m.height_mm - 284.4).abs() < 1e-9, "{} x {}", m.width_mm, m.height_mm);
    assert_eq!(m.calibration().unwrap().surface, Surface::GoBoard { lines: 13 });
    assert_eq!(
        m.count_line(),
        "The camera counts 13 lines each way: a 13 x 13 board. The board has 13 lines; the game is set to 13 x 13 (the New Game settings stay 9 x 9)."
    );
    assert!(!m.wants_count(), "counted");
    m.take_count(count(9, 0.1));
    assert_eq!(m.lines(), Some(13));
    m.nudge(1.0, 0.0);
    assert!(m.wants_count());
    m.take_count(count(13, 0.1));
    assert_eq!(m.lines(), Some(9));
    assert!(m.count_line().starts_with("The camera could not count the lines: using the game's size, 9 x 9."), "{}", m.count_line());
    m.choose_lines(19);
    m.take_count(count(13, 0.9));
    assert_eq!(m.lines(), Some(19));
    assert_eq!(
        m.count_line(),
        "You chose a 19 x 19 board (19 lines each way). The camera counts 13 lines. The board has 19 lines; the game is set to 19 x 19 (the New Game settings stay 9 x 9)."
    );
    m.count_again();
    assert_eq!(m.lines(), Some(9));
    assert!(m.wants_count());
    let t = iq_ui::analog::CalibModel::new(Surface::CardTable { north: 0 }, 500.0, 500.0, 700.0);
    assert_eq!(t.lines(), None);
    assert_eq!(t.count_line(), "");
}
