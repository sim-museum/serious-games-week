// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
#[path = "common/analog_synth.rs"]
mod synth;

use common::*;
use iq_llm::Config;
use iq_ui::analog_ui::Page;
use iq_vision::camera::{Camera, CameraError, CameraInfo, Control, ControlError, Frame, PixelFormat};
use iq_vision::Rgb;
use poker::cards::Card;
use poker_ui::analog::{self, Showdown, Slot, Spot};
use poker_ui::analog_live::{self, AnalogPoker, LiveDeps};
use serde_json::{json, Value};
use slint::ComponentHandle;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use synth::*;

fn home() -> PathBuf {
    static ONCE: std::sync::Once = std::sync::Once::new();
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("analog_poker_home");
    ONCE.call_once(|| unsafe {
        iq_common::test_support::isolate_home(&root);
        std::env::set_var("SGW_OFF", "1");
        std::env::remove_var("ANTHROPIC_API_KEY");
    });
    root
}

thread_local!(static INIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

fn backend() {
    if !INIT.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
}

#[derive(Clone)]
struct FakeCam {
    pic: Arc<Mutex<Rgb>>,
    set: Arc<Mutex<Vec<(Control, i32)>>>,
    seq: u64,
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
    fn set_control(&mut self, control: Control, value: i32) -> Result<(), ControlError> {
        if control == Control::AutoFocus {
            return Err(ControlError::NotOffered);
        }
        self.set.lock().unwrap().push((control, value));
        Ok(())
    }
}

fn scratch(tag: &str) -> PathBuf {
    let d = home().join("cases").join(tag);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn deps(dir: &Path, cam: FakeCam, llm: Option<Config>) -> LiveDeps {
    let proc_root = dir.join("proc");
    std::fs::create_dir_all(&proc_root).unwrap();
    LiveDeps {
        devices: vec![dir.join("video0")],
        proc_root,
        tracker_home: Some(dir.join("tracker")),
        calibration_path: Some(dir.join("config/sgw/analog_table.toml")),
        pictures_path: Some(dir.join("config/sgw/pictures.toml")),
        deck_dir: Some(dir.join("config/sgw/card_deck")),
        game_folder: Some(dir.join("Poker")),
        open: Box::new(move |_p: &Path| Ok(Box::new(cam.clone()) as Box<dyn Camera>)),
        llm,
        steady_frames: 2,
        seed: 11,
    }
}

fn open_and_accept(dir: &Path, cam: &FakeCam, llm: Option<Config>) -> AnalogPoker {
    backend();
    let t = AnalogPoker::open(deps(dir, cam.clone(), llm)).expect("opens");
    t.table().win.window().set_size(slint::LogicalSize::new(1500.0, 900.0));
    t.table().press("to-calibrate");
    for c in &view().corners_px {
        t.table().mark(c.x / PX as f64, c.y / PX as f64);
    }
    t.table().press("accept");
    t
}

fn labels(t: &AnalogPoker) -> Vec<String> {
    iq_ui::pointscan::scan(&t.table().win, None).into_iter().map(|p| p.label).collect()
}

fn reach_all(t: &AnalogPoker, page: Page, seen: &mut Vec<String>) {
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
        assert!(b.letter().is_some() || b.id.starts_with("game:card:"), "{page:?}: {} has no Alt letter", b.label());
        seen.push(b.id.clone());
    }
    let text: String = bs.iter().map(|b| b.label()).collect::<Vec<_>>().join(" ") + &t.game_page().1;
    assert!(!text.contains("LAN"), "plain words: {text}");
}

fn click(t: &AnalogPoker, label: &str) {
    let p = iq_ui::pointscan::scan(&t.table().win, None).into_iter().find(|p| p.label == label).unwrap_or_else(|| panic!("no pad point {label}"));
    assert!(iq_ui::pointscan::click_id(t.table().win.window(), &p.id));
}

fn set_raise(t: &AnalogPoker, to: i64) {
    for _ in 0..60 {
        let now: i64 = t.game_page().2.iter().find(|b| b.id == "raise").and_then(|b| b.label().rsplit(' ').next()?.parse().ok()).expect("a raise button");
        if now == to {
            return;
        }
        t.press(if now < to { "up" } else { "down" });
    }
    panic!("the raise never reached {to}");
}

fn poll_until(t: &AnalogPoker, what: &str, mut done: impl FnMut(&AnalogPoker) -> bool) {
    for _ in 0..400 {
        t.poll();
        if done(t) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    panic!("timed out waiting for {what}: {}", t.game_page().1);
}

fn answer_for(body: &Value) -> Value {
    let ids = body["response_format"]["json_schema"]["schema"]["required"].as_array().cloned().unwrap_or_default();
    let mut o = serde_json::Map::new();
    for id in ids {
        let id = id.as_str().unwrap().to_string();
        let v = if id.starts_with('d') {
            json!({"best_action": "call", "rating": "good", "reason": "equity beats the pot odds"})
        } else if id == "biggest_mistake" {
            json!({"event": 0, "what": "none"})
        } else {
            json!("Count the pot odds first.")
        };
        o.insert(id, v);
    }
    Value::Object(o)
}

fn no_analysis_yet(t: &AnalogPoker, when: &str) {
    let (title, text, buttons) = t.game_page();
    assert!(buttons.iter().all(|b| b.id != "analyse"), "{when}: an Analyse button before the hand is over");
    assert!(t.result().is_none() && !t.analysing(), "{when}: a result or an analysis before the hand is over");
    let shown = format!("{title} {text} {}", buttons.iter().map(|b| b.label()).collect::<Vec<_>>().join(" ")).to_lowercase();
    for w in ["equity", "odds", "hint", "advice", "should ", "analysis of", "ev ", "win chance"] {
        assert!(!shown.contains(w), "{when}: \"{w}\" shown before the hand is over: {shown}");
    }
}

#[test]
fn a_showdown_read_corrected_bet_recorded_and_analysed() {
    let dir = scratch("flow");
    learn_rows().save(&dir.join("config/sgw/card_deck")).unwrap();
    let fake = serve(|p, body, _| {
        if p.ends_with("/models") {
            return (200, models(&["m"]));
        }
        (200, reply(&answer_for(body).to_string()))
    });
    let llm = Config { base_url: fake.base_url.clone(), timeout_secs: 10, ..Config::default() };
    let cam = FakeCam { pic: Arc::new(Mutex::new(render(&[], 1))), set: Arc::default(), seq: 0 };
    let t = open_and_accept(&dir, &cam, Some(llm));
    let mut seen: Vec<String> = vec![];

    let lock = t.lock_report().expect("Accept ran the game's lock");
    assert_eq!(lock.locked.len(), 2, "{lock:?}");
    assert_eq!(lock.not_offered.len(), 1);
    assert!(cam.set.lock().unwrap().iter().all(|(_, v)| *v == 0));
    assert_eq!(t.table().page(), Page::Corrections);
    assert_eq!(t.deck_len(), 52, "the saved deck is loaded");
    reach_all(&t, Page::Corrections, &mut seen);

    t.press("fewer");
    t.press("fewer");
    assert_eq!(t.seats(), 4);
    reach_all(&t, Page::Game, &mut seen);
    assert!(t.game_page().1.contains("4 seats, the button at Seat 1"), "{}", t.game_page().1);
    for s in 1..=4 {
        let ask = format!("Player at seat {s}: please lay your two cards face up in your zone.");
        assert!(t.game_page().1.contains(&ask), "{}", t.game_page().1);
    }
    no_analysis_yet(&t, "ready");

    *cam.pic.lock().unwrap() = showdown_picture(&[Spot::Seat(1, 1), Spot::Board(3)]);
    assert!(t.key("r", false, true));
    poll_until(&t, "the read", |t| t.showdown().is_some());
    let sd = t.showdown().unwrap();
    let fix = sd.to_fix();
    assert_eq!(fix, vec![Spot::Board(3), Spot::Seat(1, 1)], "{}", sd.summary());
    for (s, truth) in truth_spots() {
        if !fix.contains(&s) {
            assert_eq!(sd.slot(s).and_then(Slot::card), Some(truth), "{:?} read wrong: {}", s, sd.summary());
        }
    }
    assert_eq!(t.asking(), Some(Spot::Board(3)));
    no_analysis_yet(&t, "the showdown read");
    reach_all(&t, Page::Game, &mut seen);
    let turn = BOARD[3];
    let dup = BOARD[0];
    t.press(&format!("suit:{}", dup.suit()));
    reach_all(&t, Page::Game, &mut seen);
    t.press(&format!("card:{}", dup.0));
    assert!(t.message().contains("already"), "{}", t.message());
    assert_eq!(t.asking(), Some(Spot::Board(3)));
    click(&t, "Other suit");
    click(&t, SUITS[turn.suit() as usize]);
    click(&t, &rank_label(turn));
    assert_eq!(t.asking(), Some(Spot::Seat(1, 1)));
    reach_all(&t, Page::Game, &mut seen);
    assert!(t.game_page().1.contains("Seat 2, second card: which card is it?"), "{}", t.game_page().1);
    let c = HOLES[1][1];
    assert!(t.key(&SUITS[c.suit() as usize][..1].to_lowercase(), false, true));
    assert!(t.key(&rank_letter(c), false, true));
    assert_eq!(t.asking(), None);
    let sd = t.showdown().unwrap();
    let known = sd.check().expect("the rule checks pass");
    assert_eq!(known.board, BOARD.to_vec());
    for s in 0..4 {
        assert_eq!(known.holes[s], Some(HOLES[s]));
    }
    reach_all(&t, Page::Game, &mut seen);
    reach_all(&t, Page::Corrections, &mut seen);
    click(&t, "Change: Board, fourth card (the turn)");
    assert_eq!(t.asking(), Some(Spot::Board(3)));
    t.press(&format!("card:{}", turn.0));
    assert_eq!(t.asking(), None);

    assert!(t.key("d", false, true));
    reach_all(&t, Page::Game, &mut seen);
    let script: &[(usize, &str, Option<i64>)] = &[
        (3, "call", None),
        (0, "raise", Some(8)),
        (1, "fold", None),
        (2, "call", None),
        (3, "call", None),
        (2, "call", None),
        (3, "raise", Some(10)),
        (0, "call", None),
        (2, "fold", None),
        (3, "call", None),
        (0, "call", None),
        (3, "raise", Some(20)),
        (0, "call", None),
    ];
    for (k, &(seat, id, to)) in script.iter().enumerate() {
        let (to_act, street, _) = t.betting().expect("betting");
        assert_eq!(to_act, Some(seat), "step {k} on the {street}: {}", t.game_page().1);
        if let Some(to) = to {
            set_raise(&t, to);
        }
        if k == 1 {
            reach_all(&t, Page::Game, &mut seen);
            t.press(id);
            t.press("undo");
            assert_eq!(t.betting().unwrap().0, Some(0));
            set_raise(&t, to.unwrap());
        }
        t.press(id);
        assert!(t.message().is_empty(), "step {k}: {}", t.message());
        no_analysis_yet(&t, &format!("betting step {k}"));
    }
    assert_eq!(t.betting().unwrap().0, None);
    reach_all(&t, Page::Game, &mut seen);
    t.press("finish");

    let (record, story, analysis, saved) = t.result().expect("the hand is recorded");
    assert!(record.contains("Hole Cards Dealt:") && record.contains("Board (River):") && record.contains("WINNER"), "{record}");
    for (s, h) in HOLES.iter().enumerate() {
        assert!(record.contains(&format!("Seat {}: {} {}", s + 1, h[0], h[1])), "{record}");
    }
    assert!(!story.is_empty());
    let invested: i64 = t.with_result_table(|w| w.g.players.iter().map(|p| p.total_invested).sum()).unwrap();
    assert_eq!(invested, 1 + 8 * 3 + 2 * 10 + 2 * 20, "the chips entered");
    assert!(analysis.is_empty() && saved.is_none(), "nothing asked, nothing stored yet");
    assert!(t.game_page().2.iter().any(|b| b.id == "analyse" && b.enabled), "Analyse the hand is offered once the hand is over");
    reach_all(&t, Page::Game, &mut seen);
    assert!(t.key("a", false, true));
    poll_until(&t, "the analysis", |t| !t.analysing());
    let (_, _, analysis, _) = t.result().unwrap();
    assert!(analysis.contains("Analysis of hand 1 for Seat 1") && analysis.contains("written by"), "{analysis}");
    assert!(analysis.contains("Analysis of hand 1 for Seat 4"), "{analysis}");
    assert!(fake.log.lock().unwrap().iter().any(|(p, _)| p.ends_with("chat/completions")), "the stub model was asked");
    t.press("save");
    let (_, _, _, saved) = t.result().unwrap();
    let path = saved.expect("saved");
    assert!(path.starts_with(dir.join("Poker")), "{path:?}");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(v["pokerIQ_save_version"].is_number());
    let block = &v["hands"][0];
    assert_eq!(block["hand"], json!(1));
    assert!(block["log"].as_str().unwrap().contains("WINNER"));
    assert!(block["analysis"].as_str().unwrap().contains("Analysis of hand 1"));
    assert_eq!(v["board"], json!(BOARD.iter().map(|c| c.to_string()).collect::<Vec<_>>()));

    for id in ["learn", "read", "fewer", "more", "button", "close", "suit:0", "suits", "muck", "again", "done", "edit", "quit", "fold", "call", "raise", "up", "down", "allin", "undo", "finish", "analyse", "save", "next"] {
        assert!(seen.contains(&format!("game:{id}")), "{id} never reachable: {seen:?}");
    }
    assert!(t.key("h", false, true));
    assert_eq!(t.button_seat(), 1);
    assert!(t.game_page().0.contains("hand 2"));
    t.press("close");
    assert!(t.closed());
}

#[test]
fn learn_this_deck_one_card_at_a_time() {
    let dir = scratch("learn");
    let cam = FakeCam { pic: Arc::new(Mutex::new(render(&[], 1))), set: Arc::default(), seq: 0 };
    let t = open_and_accept(&dir, &cam, None);
    assert_eq!(t.deck_len(), 0);
    assert!(t.game_page().1.contains("learn this deck") || t.game_page().1.contains("Learn this deck"));
    t.press("learn");
    let (n, prompt) = t.learning().unwrap();
    assert_eq!(n, 0);
    assert!(prompt.contains("ace of spades"), "{prompt}");
    let mut seen = vec![];
    reach_all(&t, Page::Game, &mut seen);
    for (k, c) in [analog::learn_order(0), analog::learn_order(1)].into_iter().enumerate() {
        *cam.pic.lock().unwrap() = render(&[item(c, iq_vision::Pt::new(T / 2.0, T / 2.0), 0.2)], 3 + k as u64);
        for _ in 0..4 {
            t.poll();
        }
        assert_eq!(t.learning().unwrap().0, k + 1, "{}", t.game_page().1);
        *cam.pic.lock().unwrap() = render(&[], 9);
        for _ in 0..4 {
            t.poll();
        }
    }
    assert!(t.learning().unwrap().1.contains("queen of spades"));
    t.press("back");
    assert_eq!(t.learning().unwrap().0, 1);
    assert!(t.key("s", false, true), "Stop learning by its letter");
    assert!(t.learning().is_none());
    assert!(t.message().contains("deck kept"));
    t.close();
}

#[test]
fn no_camera_gives_a_plain_message_and_nothing_stays_open() {
    home();
    backend();
    assert!(analog_live::devices_with(&|k| (k == analog_live::DEVICES_ENV).then(String::new)).is_empty(), "empty means none");
    let two = analog_live::devices_with(&|k| (k == analog_live::DEVICES_ENV).then(|| "/dev/video4:/dev/video6".to_string()));
    assert_eq!(two, vec![PathBuf::from("/dev/video4"), PathBuf::from("/dev/video6")]);
    unsafe { std::env::set_var(analog_live::DEVICES_ENV, "") };
    let (win, st) = poker_ui::build_seeded(3);
    win.window().set_size(slint::LogicalSize::new(1800.0, 1000.0));
    assert_eq!(st.borrow().menu_item_of_letter(0, "a"), Some(104));
    win.invoke_key("k".into(), true, false, false, false, false, false);
    let rows = win.get_palette_rows();
    use slint::Model;
    let all: Vec<String> = (0..rows.row_count()).map(|i| rows.row_data(i).unwrap().label.to_string()).collect();
    assert!(all.iter().any(|l| l.starts_with("Real cards with the table camera")), "in the palette: {all:?}");
    win.invoke_menu_activated(104);
    assert_eq!(st.borrow().message, analog_live::NO_CAMERA);
    assert!(st.borrow().analog.is_none(), "nothing stays open");
    assert!(!st.borrow().message.contains("LAN"));
    let dir = scratch("nocam");
    let mut dd = deps(&dir, FakeCam { pic: Arc::new(Mutex::new(render(&[], 1))), set: Arc::default(), seq: 0 }, None);
    dd.open = Box::new(|p: &Path| Err(CameraError::NotFound(p.display().to_string())));
    st.borrow_mut().open_analog_with(dd);
    assert!(st.borrow().analog.is_none());
    assert!(st.borrow().message.contains("Check that the camera is connected"), "{}", st.borrow().message);
}

#[test]
fn the_rule_checks_refuse_duplicates_and_bad_counts() {
    let c = |s: &str| Card::parse(s).unwrap();
    let mut sd = Showdown::new(3);
    sd.board = ["As", "Kd", "7c"].iter().map(|s| Slot::Read { card: c(s), confidence: 0.9 }).collect();
    sd.seats[0] = vec![Slot::Read { card: c("Qh"), confidence: 0.9 }, Slot::Unknown { likely: vec![c("As"), c("Jh")] }];
    sd.seats[1] = vec![Slot::Read { card: c("2c"), confidence: 0.9 }, Slot::Read { card: c("3c"), confidence: 0.9 }];
    let e = sd.fill(Spot::Seat(0, 1), c("As")).unwrap_err();
    assert!(e.contains("already") && e.contains("Board"), "{e}");
    assert!(sd.check().unwrap_err().contains("not known yet"));
    sd.fill(Spot::Seat(0, 1), c("Jh")).unwrap();
    let k = sd.check().unwrap();
    assert_eq!(k.holes[2], None, "no cards: folded");
    sd.seats[1][1] = Slot::Read { card: c("Qh"), confidence: 0.9 };
    assert!(sd.check().unwrap_err().contains("lies twice"));
    sd.seats[1][1] = Slot::Read { card: c("3c"), confidence: 0.9 };
    sd.board.pop();
    assert!(sd.check().unwrap_err().contains("board shows 2 cards"));
    sd.board.push(Slot::Read { card: c("7c"), confidence: 0.9 });
    sd.seats[2] = vec![Slot::Filled { card: c("9s") }];
    assert!(sd.check().unwrap_err().contains("Seat 3 shows 1 card"));
    sd.muck(2);
    assert!(sd.check().is_ok(), "a mucked seat is left out");
    let mut bet = analog::Betting::new(analog::HandSetup { known: sd.check().unwrap(), button: 0, hand_number: 1, seed: 5 }).unwrap();
    while bet.to_act().is_some() {
        bet.act(analog::Act::Fold).unwrap();
    }
    assert!(bet.finish_check().unwrap_err().contains("ended before the flop"), "{:?}", bet.finish_check());
}

