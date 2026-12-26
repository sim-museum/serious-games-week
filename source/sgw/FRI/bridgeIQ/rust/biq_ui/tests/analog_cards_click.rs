// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_core::models::*;
use biq_ui::analog::{self, BoardSetup, TrackerConfig};
use biq_ui::analog_live::{self, AnalogLive, LiveDeps, Stage};
use biq_ui::{headless, paths, Ctl, MainWindow};
use iq_vision::calib;
use iq_vision::camera::{Camera, CameraError, CameraInfo, Control, ControlError, Frame, PixelFormat};
use iq_vision::image::Rgb;
use iq_vision::synth::{effects, Item, Scene, View};
use iq_vision::Pt;
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model, Timer, TimerMode};
use std::collections::{BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const TABLE: f64 = 700.0;
const OFF: f64 = 100.0;
const AREA: f64 = 500.0;
const PX: usize = 900;
const PPM: f64 = 2.5;
const LIVE_SIZE: (u32, u32) = (1120, 780);

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {what}", if ok { "ok  " } else { "FAIL" });
    if !ok {
        fails.push(what.to_string());
    }
}

fn wait_until(limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(50), move || {
        if done() {
            ok2.set(true);
            let _ = slint::quit_event_loop();
        } else if t0.elapsed() > limit {
            let _ = slint::quit_event_loop();
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    ok.get()
}

struct FakeCam {
    queue: Arc<Mutex<VecDeque<Rgb>>>,
    idle: Arc<Mutex<Vec<Rgb>>>,
    seq: u64,
}

impl Camera for FakeCam {
    fn info(&self) -> CameraInfo {
        CameraInfo { source: "fake0".into(), width: PX, height: PX, format: PixelFormat::Rgb }
    }
    fn grab(&mut self) -> Result<Frame, CameraError> {
        self.seq += 1;
        let img = match self.queue.lock().unwrap().pop_front() {
            Some(i) => i,
            None => {
                let idle = self.idle.lock().unwrap();
                if idle.is_empty() {
                    return Err(CameraError::Timeout);
                }
                idle[self.seq as usize % idle.len()].clone()
            }
        };
        Ok(Frame { width: img.width, height: img.height, format: PixelFormat::Rgb, data: img.data, sequence: self.seq })
    }
    fn set_control(&mut self, _control: Control, _value: i32) -> Result<(), ControlError> {
        Err(ControlError::NotOffered)
    }
}

fn view() -> View {
    View::tilted(PX, PX, 30.0, 0.06)
}

fn beside() -> Vec<Item> {
    vec![
        Item::CardBack { centre: Pt::new(48.0, 350.0), angle: 0.0 },
        Item::CardBack { centre: Pt::new(50.0, 352.0), angle: 0.03 },
        Item::Card { card: analog::to_card_id(Card::new(HEARTS, 5)), centre: Pt::new(650.0, 160.0), angle: 0.2 },
    ]
}

fn render(cards: &[(Card, Pt, f64)], seed: u64) -> Rgb {
    let mut s = Scene::new(TABLE, TABLE);
    s.items = beside();
    for &(c, p, a) in cards {
        s.items.push(Item::Card { card: analog::to_card_id(c), centre: Pt::new(p.x + OFF, p.y + OFF), angle: a });
    }
    let mut img = s.render(&view(), PPM);
    effects::noise(&mut img, 3.0, seed);
    img
}

fn area_corners() -> [Pt; 4] {
    let h = view().homography(&Scene::new(TABLE, TABLE));
    [Pt::new(OFF, OFF), Pt::new(OFF + AREA, OFF), Pt::new(OFF + AREA, OFF + AREA), Pt::new(OFF, OFF + AREA)].map(|p| {
        let q = h.apply(p);
        Pt::new(q.x / PX as f64, q.y / PX as f64)
    })
}

fn spot(seat: Seat) -> (Pt, f64) {
    let c = AREA / 2.0;
    match seat {
        NORTH => (Pt::new(c + 6.0, c - 125.0), std::f64::consts::PI + 0.05),
        EAST => (Pt::new(c + 125.0, c - 4.0), std::f64::consts::FRAC_PI_2 - 0.04),
        SOUTH => (Pt::new(c - 5.0, c + 125.0), 0.06),
        _ => (Pt::new(c - 125.0, c + 3.0), -std::f64::consts::FRAC_PI_2 + 0.03),
    }
}

fn drain(live: &AnalogLive, q: &Arc<Mutex<VecDeque<Rgb>>>) {
    let t0 = Instant::now();
    while !q.lock().unwrap().is_empty() && t0.elapsed() < Duration::from_secs(600) {
        live.poll();
    }
    for _ in 0..3 {
        live.poll();
    }
}

fn on_show(live: &AnalogLive) -> Vec<(String, String, bool)> {
    let w = live.win();
    let mut v: Vec<(String, String, bool)> = w.get_buttons().iter().map(|b| (b.id.to_string(), b.label.to_string(), b.enabled)).collect();
    v.extend(w.get_choices().iter().map(|c| (c.b.id.to_string(), c.b.label.to_string(), c.b.enabled)));
    v
}

fn kind_of(id: &str) -> String {
    for p in ["call:", "card:", "claim:"] {
        if id.starts_with(p) {
            return p.to_string();
        }
    }
    id.to_string()
}

struct Clicker {
    live: AnalogLive,
    seen: BTreeSet<String>,
    clicked: BTreeSet<String>,
}

impl Clicker {
    fn note_show(&mut self) {
        self.live.refresh();
        for (id, _, en) in on_show(&self.live) {
            if en {
                self.seen.insert(kind_of(&id));
            }
        }
    }

    fn click(&mut self, label: &str, fails: &mut Vec<String>) -> bool {
        self.note_show();
        let Some((id, _, _)) = on_show(&self.live).into_iter().find(|b| b.1 == label) else {
            check(false, &format!("{label} is on show (on show: {:?})", on_show(&self.live).iter().map(|b| b.1.clone()).collect::<Vec<_>>()), fails);
            return false;
        };
        let pts = iq_ui::pointscan::scan(self.live.win(), None);
        let Some(p) = pts.iter().find(|p| p.label == label) else {
            check(false, &format!("{label}: a point of the window ({} points)", pts.len()), fails);
            return false;
        };
        let (x, y) = iq_ui::pointscan::centre_of(&p.id).unwrap();
        let before = self.live.clicks().len();
        let w = self.live.win().window();
        let position = LogicalPosition::new(x, y);
        w.dispatch_event(WindowEvent::PointerMoved { position });
        w.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
        for _ in 0..3 {
            self.live.poll();
        }
        w.dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
        w.dispatch_event(WindowEvent::PointerExited);
        let clicks = self.live.clicks();
        let ok = clicks.len() > before && clicks.last() == Some(&id);
        check(ok, &format!("a slow mouse click on \"{label}\" reaches the window ({id})"), fails);
        if ok {
            self.clicked.insert(kind_of(&id));
        }
        self.live.refresh();
        ok
    }
}

fn no_computer_board(win: &MainWindow, ctl: &Ctl, when: &str, fails: &mut Vec<String>) {
    ctl.show();
    let ok = |win: &MainWindow, ctl: &Ctl| {
        let s = ctl.shared.lock().unwrap();
        s.game.is_none()
            && !s.rooms.running
            && win.get_phase() == "real"
            && !win.get_real_text().is_empty()
            && [win.get_north(), win.get_east(), win.get_south(), win.get_west()].iter().all(|m| m.row_count() == 0)
            && win.get_auction().row_count() == 0
            && !win.get_bidding()
            && !win.get_next_deal_enabled()
            && !win.get_autoplay_enabled()
    };
    check(ok(win, ctl), &format!("{when}: the main window shows the plain line, no cards, no auction, no bidding box; Next deal and Autoplay are off"), fails);
    println!("     main window: {}", win.get_real_text().replace('\n', " / "));
    win.invoke_new_deal();
    let a = ok(win, ctl);
    win.invoke_key("\u{e}".into(), true, false, false, false, false, false);
    let b = ok(win, ctl);
    ctl.run_command(1);
    let c = ok(win, ctl);
    ctl.new_deal();
    let d = ok(win, ctl);
    check(a && b && c && d, &format!("{when}: Next deal (button and pad, Ctrl+N, the command) deals nothing"), fails);
    println!("     status: {}", win.get_status_text());
}

fn main() {
    biq_ui::testenv::isolate();
    let dir = std::env::temp_dir().join(format!("biq_analog_click_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let player = dir.join("player");
    std::fs::create_dir_all(&player).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", dir.join("log"));
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("BIQ_LAN", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_PLAYER_DIR", &player);
        std::env::set_var("BIQ_ANALOG_DEVICES", "");
    }
    let only_clicks = std::env::var("CLICKS_ONLY").is_ok();
    let mut fails: Vec<String> = vec![];
    let _adapter = headless::install(1400, 900);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.start();
    check(ctl.shared.lock().unwrap().game.as_ref().is_some_and(|g| g.phase == Phase::Bidding), "before: the computer has dealt a board on the main window", &mut fails);
    let first_deal = ctl.shared.lock().unwrap().game.as_ref().map(|g| g.original.clone());

    let queue: Arc<Mutex<VecDeque<Rgb>>> = Arc::new(Mutex::new(VecDeque::new()));
    let idle: Arc<Mutex<Vec<Rgb>>> = Arc::new(Mutex::new((0..4).map(|k| render(&[], 100 + k)).collect()));
    let empty = render(&[], 7);
    let env = |k: &str| std::env::var(k).ok();
    std::fs::create_dir_all(dir.join("proc")).unwrap();
    let (q2, i2) = (queue.clone(), idle.clone());
    let bridge = player.join("Bridge");
    let deck_dir = dir.join("card_deck");
    let deps = LiveDeps {
        devices: vec![dir.join("video0")],
        proc_root: dir.join("proc"),
        tracker_home: Some(dir.join("tracker")),
        calibration_path: calib::path_with(&env),
        pictures_path: None,
        deck_dir: Some(deck_dir.clone()),
        game_folder: Some(bridge.clone()),
        open: Box::new(move |_p: &Path| Ok(Box::new(FakeCam { queue: q2.clone(), idle: i2.clone(), seq: 0 }) as Box<dyn Camera>)),
        cfg: TrackerConfig { steady_frames: 3, ..Default::default() },
    };
    headless::separate_next();
    ctl.analog_cards_open(deps);
    let Some(live) = analog_live::current() else {
        check(false, "the fake camera opens the screens", &mut fails);
        biq_core::game::exit_clean(1);
    };
    if let Some(w) = headless::extra_window(headless::extra_windows().saturating_sub(1)) {
        w.set_size(slint::PhysicalSize::new(LIVE_SIZE.0, LIVE_SIZE.1));
    }
    wait_until(Duration::from_millis(1500), || false);
    no_computer_board(&win, &ctl, "the mode just opened", &mut fails);

    let table = live.table().expect("the set-up screens");
    table.win.invoke_key("n".into(), false, true);
    for p in area_corners() {
        table.mark(p.x, p.y);
    }
    check(table.calib_result().1 == 1, &format!("the play area calibrates: {}", table.calib_result().0), &mut fails);
    table.win.invoke_key("a".into(), false, true);
    table.win.invoke_key("s".into(), false, true);
    check(live.table().is_none(), "Start with the camera: the Bridge camera window", &mut fails);
    drop(table);
    for _ in 0..4 {
        live.poll();
    }

    let mut k = Clicker { live: live.clone(), seen: BTreeSet::new(), clicked: BTreeSet::new() };
    if k.click("Learn this deck", &mut fails) {
        check(live.learning().is_some(), "Learn this deck: learning starts", &mut fails);
    }
    push(&queue, &render(&[(Card::new(SPADES, 12), Pt::new(250.0, 250.0), 0.3)], 1), 6);
    drain(&live, &queue);
    check(live.learning().is_some_and(|l| l.0 == 1), "learning: the first card is learned", &mut fails);
    k.click("Back one card", &mut fails);
    check(live.learning().is_some_and(|l| l.0 == 0), "Back one card: none learned", &mut fails);
    k.click("Stop learning", &mut fails);
    check(live.learning().is_none() && live.deck_len() == 0, "Stop learning: ready again, no deck kept", &mut fails);
    k.click("Start board 1", &mut fails);
    check(matches!(live.cards_stage(), Some(Stage::Auction(_))), "Start board 1: the auction", &mut fails);
    no_computer_board(&win, &ctl, "after Start board 1", &mut fails);
    k.click("1NT", &mut fails);
    k.click("Undo call", &mut fails);
    check(matches!(live.cards_stage(), Some(Stage::Auction(a)) if a.calls().is_empty()), "Undo call takes the call back", &mut fails);
    k.click("Stop the board", &mut fails);
    check(live.cards_stage().is_none(), "Stop the board: ready", &mut fails);
    k.click("Start board 1", &mut fails);
    k.click("1NT", &mut fails);
    live.typed("P P P");
    push(&queue, &empty, 6);
    drain(&live, &queue);
    check(live.cards_stage() == Some(Stage::Play), "1NT by North: the play", &mut fails);
    k.click("Look again", &mut fails);
    k.click("Save diagnostic frames", &mut fails);
    for (seat, letter) in ["North", "East", "South", "West"].iter().enumerate() {
        k.click("Fix this trick", &mut fails);
        check(live.cards_stage() == Some(Stage::FixSeat), "Fix this trick: whose card", &mut fails);
        k.click(letter, &mut fails);
        check(live.cards_stage() == Some(Stage::FixCard(seat as Seat)), &format!("{letter}: choose the card"), &mut fails);
        match seat {
            0 => {
                k.click("Back", &mut fails);
            }
            1 => {
                k.click("Clear this card", &mut fails);
            }
            _ => {
                k.click("Back", &mut fails);
            }
        }
        check(live.cards_stage() == Some(Stage::Play), "back to the play", &mut fails);
    }
    k.click("Fix this trick", &mut fails);
    k.click("East", &mut fails);
    let east_card = live.win().get_choices().iter().next().map(|c| c.b.label.to_string()).unwrap_or_default();
    k.click(&east_card, &mut fails);
    check(live.cards_reader().is_some_and(|r| r.current_cards()[EAST as usize].is_some()), &format!("East's {east_card} set by hand"), &mut fails);
    k.click("Board ended early", &mut fails);
    check(live.cards_stage() == Some(Stage::ClaimTotal), "Board ended early: the total", &mut fails);
    k.click("Back", &mut fails);
    k.click("Board ended early", &mut fails);
    k.click("7", &mut fails);
    check(matches!(live.cards_stage(), Some(Stage::Rest(_))), "7 tricks: the hands given by hand", &mut fails);
    let first = live.win().get_choices().iter().next().map(|c| c.b.label.to_string()).unwrap_or_default();
    k.click(&first, &mut fails);
    k.click("Undo card", &mut fails);
    k.click("Back", &mut fails);
    check(live.cards_stage() == Some(Stage::Play), "Back: the play again", &mut fails);
    k.click("Stop the board", &mut fails);
    k.click("Start board 1", &mut fails);
    live.typed("P P P P");
    check(live.cards_stage() == Some(Stage::PassedOut), "passed out", &mut fails);
    k.click("Stop", &mut fails);
    k.click("Start board 1", &mut fails);
    live.typed("P P P P");
    k.click("Next board", &mut fails);
    check(live.cards_stage().is_none() && live.board_number() == 2, "Next board: board 2", &mut fails);
    no_computer_board(&win, &ctl, "on Next board", &mut fails);
    {
        let mut rd = biq_ui::camtricks::TrickReader::new(BoardSetup::for_number(2), ["1S", "P", "P", "P"].iter().map(|c| biq_core::sgw::parse_call(c).unwrap()).collect()).unwrap();
        rd.wait_for_clear();
        std::fs::create_dir_all(&bridge).unwrap();
        std::fs::write(analog_live::progress_path(&bridge), rd.to_text()).unwrap();
    }
    k.click("Continue board 2 from trick 1", &mut fails);
    check(live.cards_stage() == Some(Stage::Play), "Continue: the kept board", &mut fails);
    k.click("Stop the board", &mut fails);
    let _ = std::fs::remove_file(analog_live::progress_path(&bridge));
    k.note_show();
    let missed: Vec<&String> = k.seen.difference(&k.clicked).filter(|id| id.as_str() != "close").collect();
    check(missed.is_empty(), &format!("every button and kind of choice that was on show took a slow click (not clicked: {missed:?})"), &mut fails);
    if only_clicks {
        k.click("Close (X)", &mut fails);
        println!("{}", if fails.is_empty() { "analog_cards_click: all ok".to_string() } else { format!("analog_cards_click: {} FAIL", fails.len()) });
        biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
    }

    let spots: Vec<Pt> = [55.0, 160.0, 250.0, 340.0, 445.0].iter().flat_map(|&y| [55.0, 160.0, 250.0, 340.0, 445.0].map(move |x| Pt::new(x, y))).collect();
    k.click("Learn this deck", &mut fails);
    let t0 = Instant::now();
    let mut learned_ok = true;
    for i in 0..52 {
        let want = analog_live::learn_order(i);
        let at = spots[(i * 7) % spots.len()];
        let angle = (i as f64 * 0.83).sin() * 1.6;
        push(&queue, &render(&[(want, at, angle)], 200 + i as u64), 6);
        drain(&live, &queue);
        let n = live.learning().map(|l| l.0).unwrap_or(if live.deck_len() == 52 { 52 } else { 0 });
        if n != i + 1 {
            check(false, &format!("card {} ({}) at {:.0},{:.0} mm turned {angle:.2}: learned (have {n}; {})", i + 1, want.to_str(), at.x, at.y, live.message()), &mut fails);
            learned_ok = false;
            break;
        }
        push(&queue, &empty, 6);
        drain(&live, &queue);
    }
    println!("     52 cards in {:.0} s", t0.elapsed().as_secs_f64());
    check(learned_ok && live.learning().is_none() && live.deck_len() == 52, &format!("the deck is learned, 52 cards, each found where it lay in the play area: {}", live.message()), &mut fails);
    check(std::fs::read_dir(&deck_dir).map(|d| d.count()).unwrap_or(0) >= 52, &format!("the learned faces are kept in {}", deck_dir.display()), &mut fails);
    k.click("Start board 2", &mut fails);
    live.typed("P P P 1S P P P");
    push(&queue, &empty, 6);
    drain(&live, &queue);
    let trick = [(EAST, Card::new(HEARTS, 10)), (SOUTH, Card::new(HEARTS, 4)), (WEST, Card::new(HEARTS, 12)), (NORTH, Card::new(HEARTS, 1))];
    let mut on: Vec<(Card, Pt, f64)> = vec![];
    for (j, &(seat, c)) in trick.iter().enumerate() {
        let (p, a) = spot(seat);
        on.push((c, p, a));
        push(&queue, &render(&on, 400 + j as u64), 7);
        drain(&live, &queue);
        for _ in 0..3 {
            match live.cards_reader().and_then(|r| r.question()) {
                Some(biq_ui::camtricks::Question::NotSure { card, .. }) if card == c => {
                    live.press("confirm");
                }
                Some(q) => {
                    println!("     question: {}", q.words());
                    break;
                }
                None => break,
            }
        }
    }
    let got = live.cards_reader().and_then(|r| r.tricks.first().cloned());
    check(got.as_ref().is_some_and(|t| t.cards == trick.map(|x| x.1).to_vec()), &format!("a trick read with the learned deck: {got:?}"), &mut fails);

    k.click("Stop the board", &mut fails);
    k.click("Start board 2", &mut fails);
    no_computer_board(&win, &ctl, "between boards (board 2 started again)", &mut fails);
    live.typed("P P 1S P P P");
    let deal: [Vec<Card>; 4] = {
        let mut d: Vec<Card> = (0..52u8).map(Card::from_code52).collect();
        let mut r = iq_vision::image::Lcg(9);
        for i in (1..52).rev() {
            d.swap(i, r.next_u32() as usize % (i + 1));
        }
        [0, 1, 2, 3].map(|s| d[s * 13..s * 13 + 13].to_vec())
    };
    live.press("early");
    live.press("claim:9");
    let words = |h: &[Card]| h.iter().map(|c| c.to_str()).collect::<Vec<_>>().join(" ");
    live.typed(&words(&deal[0]));
    live.typed(&words(&deal[1]));
    live.typed(&words(&deal[2]));
    check(live.cards_stage().is_none() && live.board_number() == 3, "board 2 ends at the table (claimed, the hands given)", &mut fails);
    let c2 = ctl.clone();
    let ok = wait_until(Duration::from_secs(600), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().is_some_and(|g| g.board.board_number == 2 && g.phase == Phase::Done) && s.after.dd.is_some()
    });
    check(ok && win.get_phase() == "done", "the finished real board is on the main window as any finished board (score, double dummy)", &mut fails);
    win.invoke_new_deal();
    ctl.run_command(1);
    let still = ctl.shared.lock().unwrap().game.as_ref().is_some_and(|g| g.board.board_number == 2 && g.phase == Phase::Done);
    check(still && !win.get_next_deal_enabled(), "between boards: Next deal deals nothing; the real board stays", &mut fails);
    k.click("Start board 3", &mut fails);
    no_computer_board(&win, &ctl, "after Start board 3", &mut fails);

    k.click("Stop the board", &mut fails);
    k.click("Close (X)", &mut fails);
    check(analog_live::current().is_none(), "Close: the mode is closed", &mut fails);
    ctl.show();
    let normal = {
        let s = ctl.shared.lock().unwrap();
        s.real.is_none() && s.game.as_ref().is_some_and(|g| g.phase == Phase::Bidding && Some(g.original.clone()) != first_deal)
    };
    check(normal && win.get_phase() == "bidding" && win.get_next_deal_enabled(), "closed without a finished board: the normal table, the computer deals again", &mut fails);
    println!("{}", if fails.is_empty() { "analog_cards_click: all ok".to_string() } else { format!("analog_cards_click: {} FAIL", fails.len()) });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}

fn push(q: &Arc<Mutex<VecDeque<Rgb>>>, img: &Rgb, n: usize) {
    let mut g = q.lock().unwrap();
    for _ in 0..n {
        g.push_back(img.clone());
    }
}
