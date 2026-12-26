// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "support/analog_board.rs"]
mod board;

use board::*;
use go::analog::{infer, position, Seen, Verdict};
use go::game::Game;
use go::sgf::Colour::{self, B, W};
use go_ui::analog::{Phase, Reader};
use go_ui::analog_live::{self, AnalogGo, LiveDeps, NO_CAMERA};
use go_ui::App;
use iq_ui::analog_ui::Page;
use iq_vision::camera::{Camera, CameraError, CameraInfo, Control, ControlError, Frame, PixelFormat};
use iq_vision::Rgb;
use slint::ComponentHandle;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

static SERIAL: Mutex<()> = Mutex::new(());

fn home() -> PathBuf {
    static ONCE: std::sync::Once = std::sync::Once::new();
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("analog_go_home");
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

#[derive(Clone)]
struct FakeCam {
    pic: Arc<Mutex<Rgb>>,
    seq: u64,
}

impl FakeCam {
    fn new(pic: Rgb) -> FakeCam {
        FakeCam { pic: Arc::new(Mutex::new(pic)), seq: 0 }
    }
    fn show(&self, real: &Real, sp: &Spoil) {
        *self.pic.lock().unwrap() = real.render(sp);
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
        open: Box::new(move |_p: &Path| Ok(Box::new(cam.clone()) as Box<dyn Camera>)),
        camera_height_mm: CAM_H,
        steady_frames: 2,
        read_every: Duration::ZERO,
    }
}

fn open_and_accept(dir: &Path, cam: &FakeCam) -> (App, AnalogGo, PathBuf, Vec<u8>) {
    backend();
    let mut a = App::new();
    a.engine_allowed = false;
    let settings = dir.join("config").join("sgw").join("go.toml");
    a.cfg = go_ui::settings::Config::load(&settings);
    a.cfg.set("game/size", serde_json::json!("9"));
    a.cfg.set("game/komi", serde_json::json!(5.5));
    a.cfg.set("game/handicap", serde_json::json!(0));
    a.aids.top = true;
    a.cfg.save().unwrap();
    let before = std::fs::read(&settings).unwrap();
    a.open_analog_with(deps(dir, cam.clone()));
    let t = a.analog.clone().unwrap_or_else(|| panic!("the analog board opens: {}", a.status));
    t.table().win.window().set_size(slint::LogicalSize::new(1500.0, 900.0));
    t.table().press("to-calibrate");
    for c in corners_px(9) {
        t.table().mark(c.x / px(9) as f64, c.y / px(9) as f64);
    }
    t.table().press("accept");
    assert!(t.calibrated(), "{:?}", t.table().calib_result());
    t.table().press("start");
    assert_eq!(t.table().page(), Page::Game);
    (a, t, settings, before)
}

fn labels(t: &AnalogGo) -> Vec<String> {
    iq_ui::pointscan::scan(&t.table().win, None).into_iter().map(|p| p.label).collect()
}

fn reach_all(t: &AnalogGo, seen: &mut Vec<String>) {
    t.table().show_page(Page::Game);
    let bs = t.table().page_buttons();
    let letters: Vec<char> = bs.iter().filter_map(|b| b.letter()).collect();
    let mut u = letters.clone();
    u.sort();
    u.dedup();
    assert_eq!(u.len(), letters.len(), "Alt letters clash: {letters:?}");
    let shown = labels(t);
    for b in bs.iter().filter(|b| b.id.starts_with("game:")) {
        assert!(shown.contains(&b.label()), "{} is not a pad point in {shown:?}", b.label());
        assert!(b.letter().is_some(), "{} has no Alt letter", b.label());
        seen.push(b.id.clone());
    }
    let text = bs.iter().map(|b| b.label()).collect::<Vec<_>>().join(" ") + &t.game_page().1;
    assert!(!text.contains("LAN"), "plain words: {text}");
}

fn click(t: &AnalogGo, label: &str) {
    let p = iq_ui::pointscan::scan(&t.table().win, None).into_iter().find(|p| p.label == label).unwrap_or_else(|| panic!("no pad point {label}"));
    assert!(iq_ui::pointscan::click_id(t.table().win.window(), &p.id));
}

fn pump_until(a: &mut App, what: &str, mut done: impl FnMut(&App) -> bool) {
    let end = Instant::now() + Duration::from_secs(240);
    while !done(a) {
        let page = a.analog.as_ref().map(|t| t.game_page().1).unwrap_or_default();
        assert!(Instant::now() < end, "timed out waiting for {what}; the page says: {page}");
        a.step();
        std::thread::sleep(Duration::from_millis(3));
    }
}

fn pump_for(a: &mut App, n: usize) {
    for _ in 0..n {
        a.step();
        std::thread::sleep(Duration::from_millis(4));
    }
}

fn moves(a: &App) -> Vec<String> {
    let t = &a.game.tree;
    t.nodes_from_root(a.game.current).into_iter().filter_map(|n| t.single_move(n).ok().flatten()).map(|m| format!("{}{}", m.player.map_or("?", |c| c.str()), m.gtp())).collect()
}

fn depth(a: &App) -> usize {
    a.game.tree.depth(a.game.current).unwrap_or(0) as usize
}

fn put(a: &mut App, cam: &FakeCam, real: &mut Real, s: &str, c: Colour) {
    real.put(s, c);
    cam.show(real, &Spoil::default());
    let n = depth(a);
    pump_until(a, s, |a| depth(a) > n);
    assert_eq!(moves(a).last().unwrap(), &format!("{}{s}", c.str()), "the move read");
}

#[test]
fn stones_are_read_on_synthetic_pictures() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    home();
    let mut report = Vec::new();
    let mut bad_verdicts = 0;
    for n in [19usize, 13, 9] {
        let cal = calibration(n);
        let empty = Real::new(n);
        let start = Game::new_game(&[("SZ", &n.to_string())], 0).unwrap();
        let reader = Reader::learn(&empty.render(&Spoil::default()), &cal, &position(&start)).unwrap_or_else(|e| panic!("{n}: {e}"));
        let mut pos = Real::new(n);
        let mut r = iq_vision::image::Lcg(n as u64 * 77);
        let want = n * n / 3;
        while pos.stones.len() < want {
            let p = ((r.next_u32() as usize % n) as i32, (r.next_u32() as usize % n) as i32);
            let c = if r.unit() < 0.5 { B } else { W };
            pos.stones.entry(p).or_insert(c);
        }
        let mid = n as i32 / 2;
        let cases: [(&str, Spoil); 4] = [
            ("clean", Spoil::default()),
            ("grain and blur", Spoil { noise: 7.0, ..Default::default() }),
            ("dim, sloping light", Spoil { light: 0.7, ..Default::default() }),
            ("a hand over the board", Spoil { hand: Some(((mid, mid), px(n) as f64 * 0.32)), ..Default::default() }),
        ];
        for (name, sp) in cases {
            let (mut stones, mut stones_ok, mut empties, mut empty_ok, mut unread, mut wrong, mut faint) = (0, 0, 0, 0, 0, 0, 0);
            for real in [&empty, &pos] {
                let rd = reader.read(&real.render(&sp), &cal);
                for y in 0..n as i32 {
                    for x in 0..n as i32 {
                        let truth = real.stones.get(&(x, y)).copied();
                        let cell = rd.cells[y as usize * n + x as usize];
                        if !cell.sure && cell.seen != Seen::Unknown {
                            faint += 1;
                        }
                        match (truth, cell.seen) {
                            (t, Seen::Unknown) => {
                                unread += 1;
                                if sp.hand.is_none() && unread <= 4 {
                                    eprintln!("  {n}x{n} {name}: ({x},{y}) is {t:?}, not readable ({:?})", rd.looks[go_ui::analog::table_index(n, (x, y))]);
                                }
                            }
                            (t, s) if Seen::of(t) == s && cell.sure => {
                                if t.is_some() {
                                    stones_ok += 1
                                } else {
                                    empty_ok += 1
                                }
                            }
                            (t, s) if Seen::of(t) == s => {}
                            (t, s) => {
                                wrong += 1;
                                eprintln!("  {n}x{n} {name}: ({x},{y}) is {t:?}, read {s:?} ({:?})", rd.looks[go_ui::analog::table_index(n, (x, y))]);
                            }
                        }
                        if truth.is_some() {
                            stones += 1;
                        } else {
                            empties += 1;
                        }
                    }
                }
                let mut g = Game::new_game(&[("SZ", &n.to_string())], 0).unwrap();
                let pts: Vec<String> = real.stones.iter().filter(|(_, c)| **c == B).map(|(p, _)| go::sgf::Move::new(Some(*p), B).sgf((n as i32, n as i32))).collect();
                let wpts: Vec<String> = real.stones.iter().filter(|(_, c)| **c == W).map(|(p, _)| go::sgf::Move::new(Some(*p), W).sgf((n as i32, n as i32))).collect();
                if !pts.is_empty() {
                    g.add_setup_node("AB", pts).unwrap();
                }
                if !wpts.is_empty() {
                    g.add_setup_node("AW", wpts).unwrap();
                }
                let v = infer(&g, &rd.cells, &[]);
                if sp.hand.is_some() {
                    assert!(matches!(v, Verdict::Occluded { .. } | Verdict::Same { .. }), "{n} {name}: a hand is never a move: {v:?}");
                } else {
                    if !matches!(v, Verdict::Same { .. }) {
                        eprintln!("  {n} {name}: the board as it is: {v:?}");
                        bad_verdicts += 1;
                    }
                }
            }
            let line = format!(
                "{n}x{n} {name}: stones {stones_ok}/{stones} read ({:.1} %), empty points {empty_ok}/{empties} ({:.1} %), {unread} not readable, {faint} faint, {wrong} wrong",
                100.0 * stones_ok as f64 / stones as f64,
                100.0 * empty_ok as f64 / empties as f64
            );
            eprintln!("{line}");
            report.push((n, name, stones_ok as f64 / stones as f64, empty_ok as f64 / empties as f64, wrong, unread));
        }
    }
    assert_eq!(bad_verdicts, 0, "a reading of a board as it is gave another verdict");
    for (n, name, s, e, wrong, unread) in report {
        assert_eq!(wrong, 0, "{n} {name}: a point was read as something that is not there");
        match name {
            "a hand over the board" => assert!(unread > 2 * go::analog::MAX_UNKNOWN, "{n} {name}: the hand's points are not readable ({unread})"),
            "clean" => assert!(s >= 0.995 && e >= 0.995, "{n} {name}: {s} {e}"),
            _ => assert!(s >= 0.97 && e >= 0.97, "{n} {name}: {s} {e}"),
        }
    }
}

#[test]
fn a_game_on_the_real_board_is_followed_stone_by_stone() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = scratch("game");
    let mut real = Real::new(9);
    let cam = FakeCam::new(real.render(&Spoil::default()));
    let (mut a, t, settings, before) = open_and_accept(&dir, &cam);
    let mut seen = Vec::new();
    reach_all(&t, &mut seen);

    assert!(t.key("s", false, true));
    pump_until(&mut a, "the game to start", |a| a.analog.as_ref().is_some_and(|t| t.playing()) && depth(a) == 0 && !a.timer.paused);
    assert!(!a.players[0].ai && !a.players[1].ai, "two players at one board");
    assert_eq!(a.game.board.len(), 9);
    assert!(t.game_page().1.contains("Aids on this screen (both players see them): none."), "{}", t.game_page().1);
    assert!(!a.aids.top && !a.aids.next && a.aids_kept.is_some_and(|k| k.top), "{:?} / {:?}", a.aids, a.aids_kept);
    reach_all(&t, &mut seen);

    for (s, c) in [("D5", B), ("E5", W), ("C4", B), ("F4", W), ("D3", B), ("E3", W)] {
        put(&mut a, &cam, &mut real, s, c);
    }

    let n = depth(&a);
    cam.show(&real, &Spoil { hand: Some((gp("G7"), 200.0)), ..Default::default() });
    pump_until(&mut a, "the hand to be seen", |a| a.analog.as_ref().unwrap().session_note().contains("Something is over the board"));
    pump_for(&mut a, 30);
    assert_eq!(depth(&a), n, "nothing was played while the hand was over the board");
    put(&mut a, &cam, &mut real, "G7", B);

    put(&mut a, &cam, &mut real, "D4", W);
    put(&mut a, &cam, &mut real, "E4", B);
    assert_eq!(a.game.prisoner_count(), (0, 1), "the capture is in the record before the stone is lifted");
    assert_eq!(t.to_lift(), vec![gp("D4")]);
    pump_until(&mut a, "the reminder", |a| a.analog.as_ref().unwrap().session_note().contains("Take the captured stones off the board: D4"));
    real.lift("D4");
    cam.show(&real, &Spoil::default());
    pump_until(&mut a, "the stone lifted", |a| a.analog.as_ref().unwrap().to_lift().is_empty() && a.analog.as_ref().unwrap().session_note().is_empty());

    let n = depth(&a);
    real.put("D4", W);
    real.lift("E4");
    cam.show(&real, &Spoil::default());
    pump_until(&mut a, "the ko refused", |a| a.analog.as_ref().unwrap().session_note().contains("not legal here (ko"));
    assert_eq!(depth(&a), n, "the ko retake is not recorded");
    real.lift("D4");
    real.put("E4", B);
    cam.show(&real, &Spoil::default());
    pump_until(&mut a, "the board put back", |a| a.analog.as_ref().unwrap().session_note().is_empty());

    put(&mut a, &cam, &mut real, "G3", W);
    let n = depth(&a);
    real.put("C7", B);
    cam.show(&real, &Spoil { glare: vec![(gp("C7"), 85.0)], ..Default::default() });
    pump_until(&mut a, "Confirm move", |a| matches!(a.analog.as_ref().unwrap().phase(), Phase::Confirm { pass: false, .. }));
    assert!(t.game_page().1.contains("Not sure about the move Black C7"), "{}", t.game_page().1);
    assert_eq!(depth(&a), n, "not played before it is confirmed");
    let page = t.game_page().1;
    let saved = page.lines().find_map(|l| l.strip_prefix("Saved what the camera saw for this unsure move in ")).unwrap_or_else(|| panic!("{page}"));
    let saved = PathBuf::from(saved.trim());
    assert!(saved.file_name().unwrap().to_string_lossy().ends_with("_notsure"), "{}", saved.display());
    assert_eq!(saved.parent(), Some(iq_common::files::player_dir("Go").as_path()));
    let end = Instant::now() + Duration::from_secs(60);
    while !saved.join("measurements.txt").exists() {
        assert!(Instant::now() < end, "the diagnostics are written");
        std::thread::sleep(Duration::from_millis(20));
    }
    let decisions = std::fs::read_to_string(saved.join("decisions.txt")).unwrap();
    assert!(decisions.contains("its stone faint on C7") && decisions.contains("C7 black (faint)"), "{decisions}");
    assert!(std::fs::read_dir(&saved).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().starts_with("frame_")).count() >= 2);
    let events = iq_common::files::player_dir("Go").join("events.txt");
    let end = Instant::now() + Duration::from_secs(10);
    while !std::fs::read_to_string(&events).is_ok_and(|e| e.contains("Confirm move asked")) {
        assert!(Instant::now() < end, "events.txt");
        std::thread::sleep(Duration::from_millis(20));
    }
    let e = std::fs::read_to_string(&events).unwrap();
    assert!(e.lines().any(|l| l.contains("faint C7 black (faint)") && l.contains("rel ") && l.contains("dim ") && l.contains("the stone of the move")), "{e}");
    reach_all(&t, &mut seen);
    assert!(t.key("c", false, true));
    pump_until(&mut a, "C7 confirmed", |a| depth(a) == n + 1);
    cam.show(&real, &Spoil::default());

    reach_all(&t, &mut seen);
    click(&t, "Pass");
    pump_until(&mut a, "White's pass", |a| moves(a).last().map(String::as_str) == Some("Wpass"));
    put(&mut a, &cam, &mut real, "H8", B);

    let n = depth(&a);
    real.put("B2", B);
    cam.show(&real, &Spoil::default());
    pump_until(&mut a, "the pass question", |a| matches!(a.analog.as_ref().unwrap().phase(), Phase::Confirm { pass: true, .. }));
    assert!(t.game_page().1.contains("It looks as if Black played twice. Did White pass?"), "{}", t.game_page().1);
    click(&t, "Confirm move");
    pump_until(&mut a, "the pass and the move", |a| depth(a) == n + 2);
    assert_eq!(moves(&a)[moves(&a).len() - 2..], ["Wpass".to_string(), "BB2".to_string()]);

    let sgf = a.save_sgf_text().unwrap();
    for (p, c) in [("D5", B), ("E5", W), ("E4", B), ("B2", B)] {
        let m = format!("{}[{}]", c.str(), go::sgf::Move::from_gtp(p, c).unwrap().sgf((9, 9)));
        assert!(sgf.contains(&m), "{m} in {sgf}");
    }
    assert!(sgf.contains("W[]") && sgf.contains("SZ[9]"), "{sgf}");
    assert!(t.game_page().1.contains("Clock: Black"), "{}", t.game_page().1);

    reach_all(&t, &mut seen);
    assert!(t.key("r", false, true));
    pump_until(&mut a, "the end", |a| a.analog.as_ref().unwrap().phase() == Phase::Over);
    assert!(a.save_sgf_text().unwrap().contains("RE[B+R]"));
    reach_all(&t, &mut seen);
    assert!(t.key("a", false, true));
    pump_until(&mut a, "the report", |a| a.form.as_ref().is_some_and(|f| f.id == go_ui::forms::FormId::Report));

    for id in ["game:start", "game:pass", "game:resign", "game:fix", "game:confirm", "game:analyse"] {
        assert!(seen.iter().any(|s| s == id), "{id} was reached: {seen:?}");
    }
    assert_eq!(std::fs::read(&settings).unwrap(), before, "go.toml after the analog game");
    t.close();
    a.step();
    assert!(a.analog.is_none());
    assert_eq!(std::fs::read(&settings).unwrap(), before, "go.toml after closing the analog board");
}

#[test]
fn a_board_that_differs_is_shown_and_put_right() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = scratch("mismatch");
    let mut real = Real::new(9);
    real.put("E5", W);
    let cam = FakeCam::new(real.render(&Spoil::default()));
    let (mut a, t, _, _) = open_and_accept(&dir, &cam);
    t.press("start");
    pump_until(&mut a, "the start refused", |a| a.analog.as_ref().unwrap().message().contains("not as the game starts"));
    assert!(t.message().contains("there is something on E5"), "{}", t.message());
    assert!(!t.playing());
    real.lift("E5");
    cam.show(&real, &Spoil::default());
    t.press("start");
    pump_until(&mut a, "the game to start", |a| a.analog.as_ref().unwrap().playing());
    put(&mut a, &cam, &mut real, "C3", B);
    t.press("fix");
    a.step();
    assert!(t.session_note().contains("matches the game") || t.session_note().contains("no steady picture"), "{}", t.session_note());

    assert!(a.play_at(6, 6));
    pump_until(&mut a, "Fix the board", |a| matches!(a.analog.as_ref().unwrap().phase(), Phase::Fix { .. }));
    assert!(t.game_page().1.contains("G7: the game has a white stone, the camera sees nothing"), "{}", t.game_page().1);
    let mut seen = Vec::new();
    reach_all(&t, &mut seen);
    click(&t, "Take back the last move");
    pump_until(&mut a, "the take-back", |a| depth(a) == 1 && a.analog.as_ref().unwrap().phase() == Phase::Watching);

    real.lift("C3");
    cam.show(&real, &Spoil::default());
    pump_until(&mut a, "Fix the board", |a| matches!(a.analog.as_ref().unwrap().phase(), Phase::Fix { .. }));
    let text = t.game_page().1;
    assert!(text.contains("C3: the game has a black stone, the camera sees nothing"), "{text}");
    assert!(text.contains("Stones are missing from the board"), "{text}");
    real.put("C3", B);
    cam.show(&real, &Spoil::default());
    pump_until(&mut a, "the board put right", |a| a.analog.as_ref().unwrap().phase() == Phase::Watching);

    real.put("C3", W);
    cam.show(&real, &Spoil::default());
    pump_until(&mut a, "Fix the board", |a| matches!(a.analog.as_ref().unwrap().phase(), Phase::Fix { .. }));
    assert!(t.game_page().1.contains("C3: the game has a black stone, the camera sees a white stone"), "{}", t.game_page().1);
    reach_all(&t, &mut seen);
    real.put("C3", B);
    cam.show(&real, &Spoil::default());
    assert!(t.key("a", false, true));
    pump_until(&mut a, "looked again", |a| a.analog.as_ref().unwrap().phase() == Phase::Watching);
    put(&mut a, &cam, &mut real, "G7", W);
    assert_eq!(moves(&a), ["BC3", "WG7"]);
    for id in ["game:takeback", "game:again"] {
        assert!(seen.iter().any(|s| s == id), "{id} was reached: {seen:?}");
    }
    t.close();
}

#[test]
fn no_camera_gives_a_plain_message_and_the_menu_entry_is_reached_by_pad_and_alt() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    backend();
    let env = |v: &'static str| move |k: &str| (k == analog_live::DEVICES_ENV).then(|| v.to_string());
    assert!(analog_live::devices_with(&env("")).is_empty());
    assert_eq!(analog_live::devices_with(&env("/dev/video4:/dev/video6")), vec![PathBuf::from("/dev/video4"), PathBuf::from("/dev/video6")]);
    assert!(!NO_CAMERA.contains("LAN"));

    let (win, st) = go_ui::build();
    win.window().set_size(slint::LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    win.invoke_focus_host();
    let pads = iq_sgwplay::pads::SharedPads::new();
    pads.plug("p1", "Pad one");
    {
        let mut a = st.borrow_mut();
        a.engine_allowed = false;
        a.cfg.path = None;
        a.pad_source = Box::new(pads.clone());
    }
    let pad = |name: &str| {
        pads.press("p1", name);
        st.borrow_mut().pump_pads(Instant::now());
        go_ui::padnav::run(&win, &st);
        go_ui::refresh(&win, &st);
    };
    pad("start");
    assert!(win.get_menu_open());
    let mut found = false;
    for _ in 0..90 {
        let sel = win.get_menu_sel();
        use slint::Model;
        if sel >= 0 && win.get_menu().row_data(sel as usize).is_some_and(|e| e.id as usize == go_ui::C_ANALOG) {
            let e = win.get_menu().row_data(sel as usize).unwrap();
            assert_eq!(e.text.as_str(), "Real board with the table camera...");
            assert_eq!(e.key.as_str(), "Alt+A");
            found = true;
            break;
        }
        pad("down");
    }
    assert!(found, "the pad reaches the menu entry");
    pad("a");
    assert_eq!(st.borrow().status, NO_CAMERA);
    assert!(st.borrow().analog.is_none(), "nothing stays open");

    st.borrow_mut().status.clear();
    use slint::platform::{Key, WindowEvent};
    let alt: slint::SharedString = String::from(char::from(Key::Alt)).into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: alt.clone() });
    win.window().dispatch_event(WindowEvent::KeyPressed { text: "a".into() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: "a".into() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: alt });
    assert_eq!(st.borrow().status, NO_CAMERA, "Alt+A opens it");
    assert!(st.borrow().analog.is_none());
}

#[test]
fn the_camera_counts_13_lines_while_the_settings_say_9_and_the_game_is_13x13() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    backend();
    let dir = scratch("count13");
    let mut real = Real::new(13);
    let cam = FakeCam::new(real.render(&Spoil { noise: 3.0, ..Default::default() }));
    let mut a = App::new();
    a.engine_allowed = false;
    let settings = dir.join("config").join("sgw").join("go.toml");
    a.cfg = go_ui::settings::Config::load(&settings);
    a.cfg.set("game/size", serde_json::json!("9"));
    a.cfg.set("game/komi", serde_json::json!(5.5));
    a.cfg.set("game/handicap", serde_json::json!(0));
    a.cfg.save().unwrap();
    let before = std::fs::read(&settings).unwrap();
    a.open_analog_with(deps(&dir, cam.clone()));
    let t = a.analog.clone().unwrap_or_else(|| panic!("the analog board opens: {}", a.status));
    t.table().win.window().set_size(slint::LogicalSize::new(1500.0, 900.0));
    t.table().press("to-calibrate");
    assert!(t.table().win.get_instruction().contains("The camera then counts the board's lines (the game is set to 9 x 9)"), "{}", t.table().win.get_instruction());
    let side = px(13) as f64;
    for c in corners_px(13) {
        t.table().mark(c.x / side, c.y / side);
    }
    let words = t.table().win.get_instruction().to_string();
    assert_eq!(t.table().lines(), Some(13), "{words}");
    assert!(words.contains("The camera counts 13 lines each way: a 13 x 13 board."), "{words}");
    assert!(words.contains("The board has 13 lines; the game is set to 13 x 13 (the New Game settings stay 9 x 9)."), "{words}");
    assert_eq!(t.table().win.get_grid().matches('M').count(), 26, "13 x 13 blue lines");
    let count = t.table().line_count().unwrap();
    assert!(count.confidence >= iq_vision::gridcount::SURE, "{count:?}");

    t.press("othersize");
    let ids: Vec<String> = t.table().page_buttons().into_iter().map(|b| b.id).collect();
    for want in ["lines:9", "lines:13", "lines:19", "lines:fewer", "lines:more", "lines:count"] {
        assert!(ids.iter().any(|i| i.ends_with(want)), "{want} in {ids:?}");
    }
    let letters: Vec<char> = t.table().page_buttons().iter().filter_map(|b| b.letter()).collect();
    let mut u = letters.clone();
    u.sort();
    u.dedup();
    assert_eq!(u.len(), letters.len(), "Alt letters clash: {letters:?}");
    t.press("lines:9");
    assert_eq!(t.table().lines(), Some(9));
    assert_eq!(t.table().win.get_grid().matches('M').count(), 18);
    assert!(t.table().count_line().starts_with("You chose a 9 x 9 board (9 lines each way). The camera counts 13 lines."), "{}", t.table().count_line());
    t.press("othersize");
    t.press("lines:more");
    assert_eq!(t.table().lines(), Some(11), "two lines more");
    t.press("lines:count");
    assert_eq!(t.table().lines(), Some(13), "back to the camera's count");
    assert!(t.table().page_buttons().iter().any(|b| b.id.ends_with("othersize")), "the one button again");

    t.table().press("accept");
    assert!(t.calibrated(), "{:?}", t.table().calib_result());
    let cal = t.table().calibration().unwrap();
    assert_eq!(cal.surface, iq_vision::calib::Surface::GoBoard { lines: 13 });
    let saved = iq_vision::calib::load(&dir.join("config/sgw/analog_table.toml")).unwrap();
    assert_eq!(saved.surface, iq_vision::calib::Surface::GoBoard { lines: 13 }, "lines = 13 in analog_table.toml");
    assert_eq!(t.spec().size, 13);
    let (title, text, _) = t.game_page();
    assert_eq!(title, "Go on the real board (13 x 13)");
    assert!(text.contains("The board has 13 lines; the game is set to 13 x 13 (the New Game settings stay 9 x 9)."), "{text}");
    t.table().press("start");

    cam.show(&real, &Spoil::default());
    t.press("start");
    pump_until(&mut a, "the game to start", |a| a.analog.as_ref().is_some_and(|t| t.playing()) && depth(a) == 0);
    assert_eq!(a.game.board.len(), 13, "a 13 x 13 game");
    assert_eq!(t.table().win.get_game_grid().matches('M').count(), 26, "the Go page's lines are 13 x 13");
    for (s, c) in [("M12", B), ("B2", W), ("G7", B)] {
        put(&mut a, &cam, &mut real, s, c);
    }
    assert_eq!(moves(&a), ["BM12", "WB2", "BG7"]);

    assert_eq!(std::fs::read(&settings).unwrap(), before, "the settings file is untouched");
    assert_eq!(a.cfg.s("game/size", ""), "9");
    t.close();
}

#[test]
fn against_the_computer_its_stones_are_put_on_the_real_board_by_the_player() {
    let _g = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let dir = scratch("computer");
    let mut real = Real::new(9);
    let cam = FakeCam::new(real.render(&Spoil::default()));
    let (mut a, t, _settings, _before) = open_and_accept(&dir, &cam);
    assert!(t.game_page().1.contains("Two players at this board."), "{}", t.game_page().1);
    t.press("opponent");
    assert!(t.game_page().1.contains("You play black against the computer"), "{}", t.game_page().1);
    let mut seen = Vec::new();
    reach_all(&t, &mut seen);
    assert!(seen.contains(&"game:opponent".to_string()), "{seen:?}");

    assert!(t.key("s", false, true));
    pump_until(&mut a, "the game to start", |a| a.analog.as_ref().is_some_and(|t| t.playing()) && depth(a) == 0);
    assert!(!a.players[0].ai && a.players[1].ai, "the computer plays White");
    assert!(t.game_page().1.contains("Aids on this screen: "), "the player's own aids, no 'both players': {}", t.game_page().1);

    put(&mut a, &cam, &mut real, "D5", B);
    pump_until(&mut a, "the computer's turn shown", |a| a.analog.as_ref().unwrap().game_page().1.contains("The computer (white) is thinking"));
    computer_plays(&mut a, "E5");
    pump_until(&mut a, "the prompt to put the computer's stone", |a| {
        a.analog.as_ref().unwrap().game_page().1.contains("The computer played White E5: put a white stone on E5 on the real board.")
    });
    let n = depth(&a);
    real.put("E5", W);
    cam.show(&real, &Spoil::default());
    pump_until(&mut a, "the computer's stone seen", |a| !a.analog.as_ref().unwrap().game_page().1.contains("put a white stone"));
    pump_for(&mut a, 20);
    assert_eq!(depth(&a), n, "the computer's stone is not a move of its own");
    assert!(!matches!(t.phase(), Phase::Fix { .. }), "no Fix the board for the computer's stone");

    put(&mut a, &cam, &mut real, "C4", B);
    computer_plays(&mut a, "F4");
    put(&mut a, &cam, &mut real, "D3", B);
    assert!(t.game_page().1.contains("put a white stone on F4"), "{}", t.game_page().1);
    real.put("F4", W);
    cam.show(&real, &Spoil::default());
    pump_until(&mut a, "F4 seen", |a| !a.analog.as_ref().unwrap().game_page().1.contains("put a white stone"));
    assert_eq!(moves(&a), ["BD5", "WE5", "BC4", "WF4", "BD3"]);
}

fn computer_plays(a: &mut App, s: &str) {
    let (x, y) = gp(s);
    a.players[1].ai = false;
    assert!(a.play_at(x, y), "{}", a.status);
    a.players[1].ai = true;
}
