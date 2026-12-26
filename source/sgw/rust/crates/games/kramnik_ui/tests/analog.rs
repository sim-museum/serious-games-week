// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
#[path = "common/analog_board.rs"]
mod board;

use board::*;
use iq_ui::analog_ui::Page;
use iq_vision::camera::{Camera, CameraError, CameraInfo, Control, ControlError, Frame, PixelFormat};
use iq_vision::Rgb;
use kramnik::analog::{infer, start_markers, Seen, Verdict};
use kramnik::{Color, Game, Mode};
use kramnik_ui::analog::{read_board, Phase, Session};
use kramnik_ui::analog_live::{self, AnalogChess, LiveDeps, NO_CAMERA, SHEET_FILE};
use kramnik_ui::App;
use slint::ComponentHandle;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn home() -> PathBuf {
    static ONCE: std::sync::Once = std::sync::Once::new();
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("analog_chess_home");
    ONCE.call_once(|| unsafe {
        let _ = std::fs::remove_dir_all(&root);
        iq_common::test_support::isolate_home(&root);
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("KRAMNIK_POSTGAME", "0");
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

#[derive(Clone)]
struct FakeCam {
    pic: Arc<Mutex<Rgb>>,
    seq: u64,
}

impl FakeCam {
    fn new(pic: Rgb) -> FakeCam {
        FakeCam { pic: Arc::new(Mutex::new(pic)), seq: 0 }
    }
    fn show(&self, real: &Real, rot: u8, sp: &Spoil) {
        *self.pic.lock().unwrap() = render(&real.ids, rot, sp);
    }
}

impl Camera for FakeCam {
    fn info(&self) -> CameraInfo {
        let p = self.pic.lock().unwrap();
        CameraInfo { source: "fake".into(), width: p.width, height: p.height, format: PixelFormat::Rgb }
    }
    fn grab(&mut self) -> Result<Frame, CameraError> {
        let p = self.pic.lock().unwrap().clone();
        self.seq += 1;
        Ok(Frame { width: p.width, height: p.height, format: PixelFormat::Rgb, data: p.data, sequence: self.seq })
    }
    fn set_control(&mut self, control: Control, _value: i32) -> Result<(), ControlError> {
        if control == Control::AutoFocus {
            return Err(ControlError::NotOffered);
        }
        Ok(())
    }
}

fn scratch(tag: &str) -> PathBuf {
    let d = home().join("cases").join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn deps(dir: &Path, cam: FakeCam) -> LiveDeps {
    let proc_root = dir.join("proc");
    std::fs::create_dir_all(&proc_root).unwrap();
    LiveDeps {
        devices: vec![dir.join("video0")],
        proc_root,
        tracker_home: Some(dir.join("tracker")),
        calibration_path: Some(dir.join("config/sgw/analog_table.toml")),
        pictures_path: Some(dir.join("config/sgw/pictures.toml")),
        game_folder: Some(dir.join("Kramnik Chess")),
        open: Box::new(move |_p: &Path| Ok(Box::new(cam.clone()) as Box<dyn Camera>)),
        board_mm: 8.0 * SQ,
        camera_height_mm: CAM_H,
        steady_frames: 2,
        read_every: Duration::ZERO,
    }
}

fn open_and_accept(dir: &Path, cam: &FakeCam) -> (App, AnalogChess) {
    backend();
    let mut a = App::new();
    a.set_data_dir(dir);
    a.open_analog_with(deps(dir, cam.clone()));
    let t = a.analog.clone().expect("the analog board opens");
    t.table().win.window().set_size(slint::LogicalSize::new(1500.0, 900.0));
    t.table().press("to-calibrate");
    for c in corners_px() {
        t.table().mark(c.x / PX as f64, c.y / PX as f64);
    }
    t.table().press("accept");
    assert!(t.calibrated(), "{:?}", t.table().calib_result());
    t.table().press("start");
    assert_eq!(t.table().page(), Page::Game);
    (a, t)
}

fn labels(t: &AnalogChess) -> Vec<String> {
    iq_ui::pointscan::scan(&t.table().win, None).into_iter().map(|p| p.label).collect()
}

fn reach_all(t: &AnalogChess, page: Page, seen: &mut Vec<String>) {
    t.table().show_page(page);
    let bs = t.table().page_buttons();
    let letters: Vec<char> = bs.iter().filter_map(|b| b.letter()).collect();
    let mut u = letters.clone();
    u.sort();
    u.dedup();
    assert_eq!(u.len(), letters.len(), "{page:?}: Alt letters clash: {letters:?}");
    let shown = labels(t);
    for b in bs.iter().filter(|b| b.id.starts_with("game:")) {
        assert!(shown.contains(&b.label()), "{page:?}: {} is not a pad point in {shown:?}", b.label());
        assert!(b.letter().is_some(), "{page:?}: {} has no Alt letter", b.label());
        seen.push(b.id.clone());
    }
    let text = bs.iter().map(|b| b.label()).collect::<Vec<_>>().join(" ") + &t.game_page().1;
    assert!(!text.contains("LAN"), "plain words: {text}");
    t.table().show_page(Page::Game);
}

fn click(t: &AnalogChess, label: &str) {
    let p = iq_ui::pointscan::scan(&t.table().win, None).into_iter().find(|p| p.label == label).unwrap_or_else(|| panic!("no pad point {label}"));
    assert!(iq_ui::pointscan::click_id(t.table().win.window(), &p.id));
}

fn pump_until(a: &mut App, what: &str, mut done: impl FnMut(&App) -> bool) {
    let end = Instant::now() + Duration::from_secs(240);
    while !done(a) {
        let page = a.analog.as_ref().map(|t| t.game_page().1).unwrap_or_default();
        assert!(Instant::now() < end, "timed out waiting for {what}; the page says: {page}");
        a.pump();
        std::thread::sleep(Duration::from_millis(4));
    }
}

fn sans(a: &App) -> Vec<String> {
    a.game.history.iter().map(|h| h.san.clone()).collect()
}

fn play(a: &mut App, cam: &FakeCam, real: &mut Real, rot: u8, san: &str) {
    let m = a.game.move_from_san(san).unwrap_or_else(|| panic!("{san} is not legal here"));
    real.play(&m, false);
    cam.show(real, rot, &Spoil::default());
    let n = a.game.history.len();
    pump_until(a, san, |a| a.game.history.len() > n);
    assert_eq!(a.game.history[n].san.trim_end_matches(['+', '#']), san, "the move read");
}

#[test]
fn markers_and_squares_are_read_on_synthetic_pictures() {
    home();
    let cal = calibration();
    let mut g = Game::new(Mode::Human, Color::W);
    let mut mid = Real::new();
    for san in ["e4", "a6", "Nf3", "a5", "Bc4", "a4", "e5", "d5", "exd6", "a3", "dxc7", "axb2"] {
        let m = g.move_from_san(san).unwrap();
        mid.play(&m, false);
        g.do_move(m);
    }
    let cases: [(&str, Spoil); 4] = [
        ("clean", Spoil::default()),
        ("grain and blur", Spoil { noise: 7.0, ..Default::default() }),
        ("dim, sloping light", Spoil { light: 0.72, ..Default::default() }),
        ("a hand over the board", Spoil { hand: Some((sq("d4"), 340.0)), ..Default::default() }),
    ];
    let mut report = Vec::new();
    for (name, sp) in cases {
        let (mut pieces, mut pieces_ok, mut empty, mut empty_ok, mut wrong, mut unread) = (0, 0, 0, 0, 0, 0);
        for rot in [0u8, 2] {
            let start_sp = Spoil { hand: None, hide: vec![], ..sp.clone() };
            let start = read_board(&render(&Real::new().ids, rot, &start_sp), &cal, &Default::default());
            let mut s = Session::new(2);
            s.start(&start).unwrap_or_else(|e| panic!("{name}: the start position: {e}"));
            assert_eq!(s.rot, rot, "{name}: the board's turn");
            for (pos, board) in [(&Real::new(), kramnik::init_board()), (&mid, g.board)] {
                let r = read_board(&render(&pos.ids, rot, &sp), &cal, &s.refs);
                let seen = r.chess(rot);
                for i in 0..64 {
                    match (pos.ids[i], seen[i]) {
                        (Some(id), Seen::Marker(x)) if x == id => pieces_ok += 1,
                        (None, Seen::Empty) => empty_ok += 1,
                        (_, Seen::Unknown) => unread += 1,
                        _ => wrong += 1,
                    }
                    if pos.ids[i].is_some() {
                        pieces += 1;
                    } else {
                        empty += 1;
                    }
                }
                let turn = if board == g.board { g.turn } else { Color::W };
                let v = infer(&board, turn, if board == g.board { g.ep } else { None }, &seen);
                if sp.hand.is_some() {
                    assert!(matches!(v, Verdict::Occluded { .. } | Verdict::Same), "{name}: a hand is never a move: {v:?}");
                } else {
                    assert_eq!(v, Verdict::Same, "{name}: the board as it is");
                }
            }
        }
        let line = format!(
            "{name}: pieces {pieces_ok}/{pieces} read ({:.1} %), empty squares {empty_ok}/{empty} ({:.1} %), {unread} not readable, {wrong} wrong",
            100.0 * pieces_ok as f64 / pieces as f64,
            100.0 * empty_ok as f64 / empty as f64
        );
        eprintln!("{line}");
        report.push((name, pieces_ok as f64 / pieces as f64, empty_ok as f64 / empty as f64, wrong, unread));
    }
    for (name, p, e, wrong, unread) in report {
        assert_eq!(wrong, 0, "{name}: a square was read as something that is not there");
        match name {
            "a hand over the board" => assert!(unread > 2 * 4, "{name}: the hand's squares are not readable ({unread})"),
            "clean" => assert!(p >= 0.99 && e >= 0.99, "{name}: {p} {e}"),
            _ => assert!(p >= 0.9 && e >= 0.9, "{name}: {p} {e}"),
        }
    }
}

#[test]
fn a_game_on_the_real_board_is_followed_move_by_move() {
    let dir = scratch("game");
    let rot = 1u8;
    let mut real = Real::new();
    let cam = FakeCam::new(render(&real.ids, rot, &Spoil::default()));
    let (mut a, t) = open_and_accept(&dir, &cam);
    let settings = dir.join("config").join("sgw").join("kramnik.toml");
    a.use_settings_file(settings.clone(), &dir.join("no-such.conf"));
    a.aids.on = [true; 8];
    a.aids.coach = true;
    a.aids.pawn_hints = true;
    a.show_targets = true;
    a.mode_sel = 0;
    a.preset = 3;
    a.save_settings();
    let before = std::fs::read(&settings).unwrap();
    let mut seen = Vec::new();
    reach_all(&t, Page::Game, &mut seen);
    reach_all(&t, Page::StickerSheet, &mut seen);

    assert!(t.key("g", false, true));
    pump_until(&mut a, "the game to start", |a| a.analog.as_ref().is_some_and(|t| t.playing()) && a.game.history.is_empty() && a.two_players);
    assert_eq!(t.board_turns(), rot);
    assert_eq!(a.game.mode, Mode::Human);
    assert_eq!(a.my_aid_names(), vec!["opening book".to_string()], "the multiplayer rules: only the opening book");
    assert!(a.clock.running().is_some(), "the clock runs");
    reach_all(&t, Page::Game, &mut seen);

    play(&mut a, &cam, &mut real, rot, "e4");
    play(&mut a, &cam, &mut real, rot, "a6");

    let n = a.game.history.len();
    real.ids[sq("g1")] = None;
    cam.show(&real, rot, &Spoil { hand: Some((sq("f3"), 420.0)), ..Default::default() });
    pump_until(&mut a, "the hand to be seen", |a| a.analog.as_ref().unwrap().session_note().contains("Something is over the board"));
    for _ in 0..40 {
        a.pump();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(a.game.history.len(), n, "nothing was played while the hand was over the board");
    real.ids[sq("g1")] = Some(start_markers()[sq("g1")].unwrap());
    play(&mut a, &cam, &mut real, rot, "Nf3");

    let m = a.game.move_from_san("a5").unwrap();
    real.play(&m, false);
    cam.show(&real, rot, &Spoil { hide: vec![sq("a5")], ..Default::default() });
    pump_until(&mut a, "Confirm move", |a| matches!(a.analog.as_ref().unwrap().phase(), Phase::Confirm { .. }));
    assert!(t.game_page().1.contains("Not sure about the move a5: the camera could not read a5"), "{}", t.game_page().1);
    assert_eq!(a.game.history.len(), n + 1, "not played before it is confirmed");
    reach_all(&t, Page::Game, &mut seen);
    assert!(t.key("c", false, true));
    pump_until(&mut a, "a5 confirmed", |a| a.game.history.len() == n + 2);
    assert_eq!(sans(&a).last().unwrap(), "a5");

    play(&mut a, &cam, &mut real, rot, "Bc4");
    play(&mut a, &cam, &mut real, rot, "a4");

    let keep = real.clone();
    real.carry(sq("e1"), sq("g1"));
    real.carry(sq("h1"), sq("f1"));
    cam.show(&real, rot, &Spoil::default());
    pump_until(&mut a, "Fix the board", |a| matches!(a.analog.as_ref().unwrap().phase(), Phase::Fix { .. }));
    let text = t.game_page().1;
    assert!(text.contains("Castling is not part of Kramnik Chess"), "{text}");
    assert!(text.contains("e1: the game has a white king, the camera sees nothing"), "{text}");
    reach_all(&t, Page::Game, &mut seen);
    real = keep;
    cam.show(&real, rot, &Spoil::default());
    pump_until(&mut a, "the board put back", |a| a.analog.as_ref().unwrap().phase() == Phase::Watching);

    for san in ["e5", "d5", "exd6", "a3", "dxc7", "axb2"] {
        play(&mut a, &cam, &mut real, rot, san);
    }
    let m = a.game.move_from_san("cxb8=Q").unwrap();
    real.play(&m, true);
    cam.show(&real, rot, &Spoil::default());
    pump_until(&mut a, "the promotion question", |a| matches!(a.analog.as_ref().unwrap().phase(), Phase::Promote(_)));
    reach_all(&t, Page::Game, &mut seen);
    click(&t, "Queen");
    let n = a.game.history.len();
    pump_until(&mut a, "the promotion", |a| a.game.history.len() > n);
    assert_eq!(sans(&a).last().unwrap(), "cxb8=Q");
    play(&mut a, &cam, &mut real, rot, "Rxb8");
    play(&mut a, &cam, &mut real, rot, "Qxd2");
    assert_eq!(sans(&a), ["e4", "a6", "Nf3", "a5", "Bc4", "a4", "e5", "d5", "exd6", "a3", "dxc7", "axb2", "cxb8=Q", "Rxb8", "Qxd2"]);
    common::assert_history_legal(&a);
    assert!(a.save_pgn_text().contains("cxb8=Q"), "the record is kept");

    a.resign();
    pump_until(&mut a, "the end", |a| a.analog.as_ref().unwrap().phase() == Phase::Over);
    reach_all(&t, Page::Game, &mut seen);
    assert!(t.key("a", false, true));
    pump_until(&mut a, "the analysis", |a| a.dlg.post.is_some() || a.note.contains("after-game analysis"));

    for id in ["game:start", "game:sheet", "game:fix", "game:confirm", "game:takeback", "game:again", "game:promote:q", "game:analyse"] {
        assert!(seen.iter().any(|s| s == id), "{id} was reached: {seen:?}");
    }
    a.save_settings();
    assert_eq!(std::fs::read(&settings).unwrap(), before, "kramnik.toml after the analog game");
    t.close();
    a.pump();
    assert!(a.analog.is_none());
    a.save_settings();
    assert_eq!(std::fs::read(&settings).unwrap(), before, "kramnik.toml after closing the analog board");
}

#[test]
fn a_board_that_differs_is_shown_and_put_right() {
    let dir = scratch("mismatch");
    let rot = 0u8;
    let mut real = Real::new();
    let cam = FakeCam::new(render(&real.ids, rot, &Spoil::default()));
    let (mut a, t) = open_and_accept(&dir, &cam);
    real.carry(sq("g1"), sq("f3"));
    cam.show(&real, rot, &Spoil::default());
    t.press("start");
    pump_until(&mut a, "the start refused", |a| a.analog.as_ref().unwrap().message().contains("not in the start position"));
    assert!(t.message().contains("g1: the game has a white knight, the camera sees nothing"), "{}", t.message());
    assert!(!t.playing());
    real.carry(sq("f3"), sq("g1"));
    cam.show(&real, rot, &Spoil::default());
    t.press("start");
    pump_until(&mut a, "the game to start", |a| a.analog.as_ref().unwrap().playing() && a.two_players);
    play(&mut a, &cam, &mut real, rot, "e4");
    t.press("fix");
    assert!(t.session_note().contains("matches the game") || t.session_note().contains("no steady picture"), "{}", t.session_note());

    let m = a.game.move_from_san("e5").unwrap();
    a.play(m);
    pump_until(&mut a, "Fix the board", |a| matches!(a.analog.as_ref().unwrap().phase(), Phase::Fix { .. }));
    assert!(t.game_page().1.contains("e5: the game has a black pawn, the camera sees nothing"), "{}", t.game_page().1);
    click(&t, "Take back the last move");
    pump_until(&mut a, "the take-back", |a| a.game.history.len() == 1 && a.analog.as_ref().unwrap().phase() == Phase::Watching);

    real.ids[sq("h7")] = None;
    cam.show(&real, rot, &Spoil::default());
    pump_until(&mut a, "Fix the board", |a| matches!(a.analog.as_ref().unwrap().phase(), Phase::Fix { .. }));
    assert!(t.game_page().1.contains("h7: the game has a black pawn, the camera sees nothing"), "{}", t.game_page().1);
    real.ids[sq("h7")] = start_markers()[sq("h7")];
    cam.show(&real, rot, &Spoil::default());
    pump_until(&mut a, "the board put right", |a| a.analog.as_ref().unwrap().phase() == Phase::Watching);
    play(&mut a, &cam, &mut real, rot, "e5");
    assert_eq!(sans(&a), ["e4", "e5"]);
    t.close();
}

#[test]
fn no_camera_gives_a_plain_message_and_nothing_stays_open() {
    backend();
    let env = |v: &'static str| move |k: &str| (k == analog_live::DEVICES_ENV).then(|| v.to_string());
    assert!(analog_live::devices_with(&env("")).is_empty());
    assert_eq!(analog_live::devices_with(&env("/dev/video4:/dev/video6")), vec![PathBuf::from("/dev/video4"), PathBuf::from("/dev/video6")]);
    let mut a = App::new();
    a.open_analog();
    assert_eq!(a.note, NO_CAMERA);
    assert!(a.analog.is_none());
    assert!(!NO_CAMERA.contains("LAN"));
    let players = a.menu_of_letter("p").expect("the Players menu");
    assert_eq!(a.menu_item_of_letter(players, "a"), Some(105));
    let cmds = iq_common::palette::menu_commands(&a.menu_bar());
    assert!(cmds.iter().any(|c| c.name.contains("Real board with the table camera") && c.enabled), "the pad's menu lists it");
}

#[test]
fn the_sticker_sheet_is_written_only_when_asked() {
    let dir = scratch("sheet");
    let cam = FakeCam::new(render(&Real::new().ids, 0, &Spoil::default()));
    backend();
    let mut a = App::new();
    a.open_analog_with(deps(&dir, cam.clone()));
    let t = a.analog.clone().expect("opens");
    t.table().win.window().set_size(slint::LogicalSize::new(1500.0, 900.0));
    let folder = dir.join("Kramnik Chess");
    assert!(!folder.exists(), "nothing is written by opening");
    t.table().show_page(Page::Game);
    let mut seen = Vec::new();
    reach_all(&t, Page::Game, &mut seen);
    assert!(!folder.exists());
    assert!(t.key("s", false, true));
    let pdf = folder.join(SHEET_FILE);
    let bytes = std::fs::read(&pdf).expect("the sheet is written");
    assert!(bytes.starts_with(b"%PDF"));
    assert_eq!(t.sheet_written(), Some(pdf.clone()));
    assert!(t.message().contains("Print it at 100 percent"), "{}", t.message());
    std::fs::remove_file(&pdf).unwrap();
    reach_all(&t, Page::StickerSheet, &mut seen);
    t.table().show_page(Page::StickerSheet);
    click(&t, "Print the sticker sheet");
    assert!(pdf.exists());
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "only the PDF");
    t.close();
}

#[test]
fn against_the_computer_its_moves_are_made_on_the_real_board_by_the_player() {
    let dir = scratch("computer");
    let rot = 0u8;
    let mut real = Real::new();
    let cam = FakeCam::new(render(&real.ids, rot, &Spoil::default()));
    let (mut a, t) = open_and_accept(&dir, &cam);
    assert!(t.game_page().1.contains("Two players at this board."), "{}", t.game_page().1);
    t.press("opponent");
    assert!(t.game_page().1.contains("You play white against the computer"), "{}", t.game_page().1);
    let mut seen = Vec::new();
    reach_all(&t, Page::Game, &mut seen);
    assert!(seen.contains(&"game:opponent".to_string()), "{seen:?}");

    assert!(t.key("g", false, true));
    pump_until(&mut a, "the game to start", |a| a.analog.as_ref().is_some_and(|t| t.playing()) && a.game.history.is_empty());
    assert_eq!(a.game.mode, Mode::Ai, "a game against the computer");
    play(&mut a, &cam, &mut real, rot, "e4");
    let end = Instant::now() + Duration::from_secs(5);
    while a.game.history.len() < 2 && Instant::now() < end {
        a.pump();
        std::thread::sleep(Duration::from_millis(5));
    }
    if a.game.history.len() < 2 {
        let m = a.game.move_from_san("e5").unwrap();
        a.play(m);
    }
    let h = a.game.history[1].clone();
    pump_until(&mut a, "the prompt to make the computer's move", |a| a.analog.as_ref().unwrap().game_page().1.contains("The computer plays"));
    let text = t.game_page().1;
    assert!(text.contains(&format!("The computer plays {}: move the black ", h.san)), "{text}");
    for _ in 0..40 {
        a.pump();
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(a.game.history.len(), 2, "nothing is played while the real board waits for the computer's move");
    assert!(!matches!(t.phase(), Phase::Fix { .. }), "no Fix the board for the computer's move");
    real.play(&h.m, false);
    cam.show(&real, rot, &Spoil::default());
    pump_until(&mut a, "the computer's move made", |a| !a.analog.as_ref().unwrap().game_page().1.contains("The computer plays"));
    assert_eq!(a.game.history.len(), 2);
    play(&mut a, &cam, &mut real, rot, "d4");
    assert_eq!(a.game.history.len(), 3);
    t.close();
}
