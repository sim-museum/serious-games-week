// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_core::models::*;
use biq_core::sgw::{self, SgwBoard};
use biq_ui::analog::{self, BoardSetup, TrackerConfig};
use biq_ui::analog_live::{self, AnalogLive, LiveDeps, Stage};
use biq_ui::camtricks::Question;
use biq_ui::{commands_extra, headless, mnemonics, paths, Ctl, MainWindow};
use iq_ui::analog_ui::Page;
use iq_vision::calib;
use iq_vision::camera::{Camera, CameraError, CameraInfo, Control, ControlError, Frame, PixelFormat};
use iq_vision::image::Rgb;
use iq_vision::synth::{effects, Item, Scene, View};
use iq_vision::Pt;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const AREA: f64 = 500.0;
const PX: usize = 900;
const PPM: f64 = 3.0;

const NO_ANALYSIS_WORDS: [&str; 8] = ["double", "dummy solver", "par ", "hint", "analys", "best card", "should", "could have"];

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
    last: Option<Rgb>,
    seq: u64,
}

impl Camera for FakeCam {
    fn info(&self) -> CameraInfo {
        CameraInfo { source: "fake0".into(), width: PX, height: PX, format: PixelFormat::Rgb }
    }
    fn grab(&mut self) -> Result<Frame, CameraError> {
        let next = self.queue.lock().unwrap().pop_front();
        let img = match next {
            Some(i) => {
                self.last = Some(i.clone());
                i
            }
            None => self.last.clone().ok_or(CameraError::Timeout)?,
        };
        self.seq += 1;
        Ok(Frame { width: img.width, height: img.height, format: PixelFormat::Rgb, data: img.data, sequence: self.seq })
    }
    fn set_control(&mut self, _control: Control, _value: i32) -> Result<(), ControlError> {
        Err(ControlError::NotOffered)
    }
}

fn view() -> View {
    View::tilted(PX, PX, 40.0, 0.06)
}

fn spot(seat: Seat, k: usize) -> (Pt, f64) {
    let c = AREA / 2.0;
    let j = ((k as f64) * 1.7).sin() * 12.0;
    let tilt = ((k as f64) * 0.9).cos() * 0.08;
    match seat {
        NORTH => (Pt::new(c + j, c - 125.0), std::f64::consts::PI + tilt),
        EAST => (Pt::new(c + 125.0, c + j), std::f64::consts::FRAC_PI_2 + tilt),
        SOUTH => (Pt::new(c - j, c + 125.0), tilt),
        _ => (Pt::new(c - 125.0, c - j), -std::f64::consts::FRAC_PI_2 + tilt),
    }
}

fn render(cards: &[(Seat, Card)], k: usize) -> Rgb {
    let mut s = Scene::new(AREA, AREA);
    s.items = cards
        .iter()
        .map(|&(seat, c)| {
            let (p, a) = spot(seat, k + seat as usize);
            Item::Card { card: analog::to_card_id(c), centre: p, angle: a }
        })
        .collect();
    let mut img = s.render(&view(), PPM);
    effects::noise(&mut img, 3.0, 40 + k as u64);
    img
}

fn place_px(seat: Seat) -> Pt {
    view().homography(&Scene::new(AREA, AREA)).apply(spot(seat, 0).0)
}

fn push(q: &Arc<Mutex<VecDeque<Rgb>>>, img: &Rgb, n: usize) {
    let mut g = q.lock().unwrap();
    for _ in 0..n {
        g.push_back(img.clone());
    }
}

fn drain(live: &AnalogLive, q: &Arc<Mutex<VecDeque<Rgb>>>) {
    let t0 = Instant::now();
    while !q.lock().unwrap().is_empty() && t0.elapsed() < Duration::from_secs(600) {
        live.poll();
    }
    for _ in 0..4 {
        live.poll();
    }
}

fn choice_id(live: &AnalogLive, label: &str) -> Option<String> {
    live.win().get_choices().iter().find(|c| c.b.label == label).map(|c| c.b.id.to_string())
}

fn alt(live: &AnalogLive, letter: &str) -> bool {
    live.win().invoke_key(letter.into(), false, true)
}

fn corpus() -> SgwBoard {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../biq_core/tests/fixtures/sgw/log-064.bdl");
    sgw::parse_bdl(&std::fs::read_to_string(p).unwrap()).unwrap().boards.into_iter().find(|b| b.tricks.len() == 13).unwrap()
}

fn auction_text(b: &SgwBoard) -> Vec<String> {
    let c = b.contract.unwrap();
    let mut v = vec![];
    let mut seat = b.dealer;
    while seat != c.declarer {
        v.push("P".to_string());
        seat = seat_next(seat);
    }
    v.push(sgw::symbols_to_letters(&sgw::call_text(&biq_core::game::level_bid(c.level as i64, c.suit))));
    if c.doubled {
        v.push("X".into());
    }
    v.extend(["P", "P", "P"].map(String::from));
    v
}

struct Shots {
    dir: PathBuf,
    adapter: Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
    live: std::cell::RefCell<Option<Rc<slint::platform::software_renderer::MinimalSoftwareWindow>>>,
}

const LIVE_SIZE: (u32, u32) = (1120, 780);

impl Shots {
    fn main(&self, name: &str, fails: &mut Vec<String>) {
        self.save(&self.adapter, (1400, 900), name, fails);
    }
    fn take(&self, name: &str, fails: &mut Vec<String>) {
        let Some(w) = self.live.borrow().clone() else {
            check(false, &format!("picture {name}: the camera window has no window of its own"), fails);
            return;
        };
        self.save(&w, LIVE_SIZE, name, fails);
    }
    fn save(&self, w: &slint::platform::software_renderer::MinimalSoftwareWindow, size: (u32, u32), name: &str, fails: &mut Vec<String>) {
        let p = self.dir.join(format!("{name}.png"));
        match headless::render_png(w, size.0, size.1, &p) {
            Ok(()) => println!("     picture {}", p.display()),
            Err(e) => check(false, &format!("picture {name}: {e}"), fails),
        }
    }
}

fn main() {
    biq_ui::testenv::isolate();
    let dir = std::env::temp_dir().join(format!("biq_analog_cards_{}", std::process::id()));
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
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(1400, 900);
    let shots = Shots { dir: biq_ui::testenv::real_home().join("sgw/out/analog_cards"), adapter: adapter.clone(), live: Default::default() };
    std::fs::create_dir_all(&shots.dir).unwrap();
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.start();
    {
        let mut s = ctl.shared.lock().unwrap();
        s.annot.sync = true;
        s.annot.opened = Some(None);
        s.annot.copied = Some(None);
    }

    let menus = win.get_menus();
    let fi = menus.iter().position(|d| d.title == "File").expect("File menu");
    let items: Vec<_> = menus.row_data(fi).unwrap().items.iter().collect();
    let item = items.iter().find(|it| it.text.starts_with("Play with real cards and the table camera")).cloned();
    check(item.is_some(), "File has Play with real cards and the table camera", &mut fails);
    let item = item.unwrap();
    println!("     File > {} (letter {})", item.text, item.mn);
    let same = items.iter().filter(|it| !it.separator && it.mn.to_lowercase() == item.mn.to_lowercase()).count();
    check(item.enabled && !item.mn.is_empty() && same == 1, "it is enabled and has its own letter", &mut fails);
    check(mnemonics::item_of_letter(&ctl.menu_bar(), fi, &item.mn) == Some(commands_extra::C_ANALOG_CARDS), "its letter reaches it", &mut fails);
    check(win.invoke_menu_letter(fi as i32, item.mn.clone()), "the letter runs it", &mut fails);
    let text = win.get_overlay_text().to_string();
    check(win.get_overlay_open() && text.contains("No camera was found") && analog_live::current().is_none(), "no camera: the plain message, nothing open", &mut fails);
    win.set_overlay_open(false);

    let queue: Arc<Mutex<VecDeque<Rgb>>> = Arc::new(Mutex::new(VecDeque::new()));
    let empty = render(&[], 0);
    push(&queue, &empty, 3);
    let env = |k: &str| std::env::var(k).ok();
    std::fs::create_dir_all(dir.join("proc")).unwrap();
    let q2 = queue.clone();
    let bridge = player.join("Bridge");
    let deps = LiveDeps {
        devices: vec![dir.join("video0")],
        proc_root: dir.join("proc"),
        tracker_home: Some(dir.join("tracker")),
        calibration_path: calib::path_with(&env),
        pictures_path: None,
        deck_dir: Some(dir.join("no_deck")),
        game_folder: Some(bridge.clone()),
        open: Box::new(move |_p: &Path| Ok(Box::new(FakeCam { queue: q2.clone(), last: None, seq: 0 }) as Box<dyn Camera>)),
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
        *shots.live.borrow_mut() = Some(w);
    }
    check(live.kind() == analog_live::Kind::Cards, "the window reads four cards at a time", &mut fails);
    let table = live.table().expect("the set-up screens");
    check(table.win.invoke_key("n".into(), false, true) && table.page() == Page::Calibrate, "Alt+N: Next: calibrate the play area", &mut fails);
    for p in view().corners_px {
        table.mark(p.x / PX as f64, p.y / PX as f64);
    }
    println!("     calibration: {}", table.calib_result().0);
    check(table.calib_result().1 == 1, "the four corners of the play area calibrate", &mut fails);
    check(table.win.invoke_key("a".into(), false, true), "Alt+A: Accept", &mut fails);
    check(table.rows().iter().any(|r| r.what == "Card deck" && r.read.contains("corner index")), "the deck need not be learned: the corner index is read", &mut fails);
    check(table.win.invoke_key("s".into(), false, true) && live.table().is_none(), "Alt+S: Start with the camera: the Bridge window", &mut fails);
    drop(table);

    let truth = corpus();
    live.typed(&truth.number.to_string());
    live.refresh();
    let setup = BoardSetup::for_number(truth.number);
    check(live.board_number() == truth.number && setup.dealer == truth.dealer && setup.vul == truth.vul, &format!("board {} typed: dealer and vulnerability follow from the number", truth.number), &mut fails);
    println!("     ready: {}", live.prompt());
    check(live.prompt().contains("Shuffle and deal at the table"), "the page says what to do", &mut fails);
    for _ in 0..5 {
        live.poll();
    }
    shots.take("cards_1_ready", &mut fails);
    check(alt(&live, "s") && matches!(live.cards_stage(), Some(Stage::Auction(_))), "Alt+S: Start board: the auction", &mut fails);
    live.refresh();
    check(live.win().get_zones().row_count() == 0, "no cards are shown during the auction (they are not known)", &mut fails);
    shots.take("cards_2_auction", &mut fails);
    let calls = auction_text(&truth);
    let first = sgw::call_text(&sgw::parse_call(&calls[0]).unwrap());
    let id = choice_id(&live, &first);
    check(id.is_some(), &format!("the call {first} is a button"), &mut fails);
    live.press(&id.unwrap());
    live.typed(&calls[1..].join(" "));
    println!("     after the auction: {}", live.prompt());
    check(live.cards_stage() == Some(Stage::Play), "the auction is over: the camera reads the play", &mut fails);
    check(live.cards_reader().is_some_and(|r| r.awaiting_clear()), "the reader waits for the places to be seen empty first", &mut fails);
    push(&queue, &empty, 6);
    drain(&live, &queue);
    check(live.cards_reader().is_some_and(|r| !r.awaiting_clear()), "the empty places are seen: the opening lead is read next", &mut fails);
    let leader = seat_next(truth.contract.unwrap().declarer);
    check(live.cards_reader().is_some_and(|r| r.leader() == leader && Some(r.contract) == truth.contract), "contract, declarer and opening leader from the auction", &mut fails);

    let (mut confirmed, mut fixed, mut notsure_shot, mut took_back, mut stopped, mut diag) = (0, 0, false, false, false, false);
    let t0 = Instant::now();
    for (i, t) in truth.tricks.iter().enumerate() {
        let mut on: Vec<(Seat, Card)> = vec![];
        for (k, &c) in t.cards.iter().enumerate() {
            let seat = ((t.leader as usize + k) % 4) as Seat;
            on.push((seat, c));
            let img = render(&on, i * 4 + k);
            if i == 2 && k == 3 {
                let mut covered = render(&on[..3], i * 4 + k);
                effects::hand(&mut covered, place_px(seat), 160.0, 0.5);
                push(&queue, &covered, 8);
                drain(&live, &queue);
                live.refresh();
                let msg = live.message();
                println!("     hand over {}'s place: {msg}", camtricks_seat(seat));
                check(msg.contains("covers") && live.cards_reader().is_some_and(|r| r.tricks.len() == 2), "a hand over a place: said plainly, the trick waits", &mut fails);
                shots.take("cards_5_unclear", &mut fails);
                check(alt(&live, "f") && live.cards_stage() == Some(Stage::FixSeat), "Alt+F: Fix this trick", &mut fails);
                let letter = ["n", "e", "s", "w"][seat as usize];
                alt(&live, letter);
                live.refresh();
                shots.take("cards_6_fix_card", &mut fails);
                let id = choice_id(&live, &sgw::card_text(c));
                check(id.is_some(), "the card chooser offers the unplayed cards", &mut fails);
                live.press(&id.unwrap());
                fixed += 1;
                check(live.cards_reader().is_some_and(|r| r.tricks.len() == 3), "the card set by hand completes the trick", &mut fails);
                push(&queue, &img, 4);
                continue;
            }
            let hand_at = place_px(seat);
            for m in 0..2 {
                let mut f = img.clone();
                effects::hand(&mut f, Pt::new(hand_at.x + 30.0 * m as f64, hand_at.y + 20.0), 150.0, 0.4 + m as f64);
                push(&queue, &f, 1);
            }
            push(&queue, &img, 7);
            drain(&live, &queue);
            for _ in 0..6 {
                let Some(q) = live.cards_reader().and_then(|r| r.question()) else { break };
                match q {
                    Question::NotSure { seat: s, card } => {
                        let real = on.iter().find(|x| x.0 == s).map(|x| x.1);
                        if !notsure_shot {
                            notsure_shot = true;
                            live.refresh();
                            println!("     not sure: {}", live.prompt());
                            shots.take("cards_4_notsure", &mut fails);
                        }
                        if Some(card) == real {
                            check(alt(&live, "c"), "Alt+C: Confirm card", &mut fails);
                            confirmed += 1;
                        } else {
                            alt(&live, "f");
                            alt(&live, ["n", "e", "s", "w"][s as usize]);
                            let id = choice_id(&live, &sgw::card_text(real.unwrap())).unwrap();
                            live.press(&id);
                            fixed += 1;
                        }
                    }
                    other => {
                        check(false, &format!("trick {}: an unexpected question: {}", i + 1, other.words()), &mut fails);
                        break;
                    }
                }
            }
            if i == 0 && k == 3 {
                live.refresh();
                shots.take("cards_3_trick_done", &mut fails);
            }
        }
        if i == 12 {
            check(live.cards_stage().is_none() && live.board_number() == truth.number + 1, "the 13th trick ends the board: the window waits for the next", &mut fails);
            break;
        }
        let got = live.cards_reader().map(|r| r.tricks.get(i).cloned());
        check(got == Some(Some(t.clone())), &format!("trick {} read: {}", i + 1, t.cards.iter().map(|c| sgw::card_text(*c)).collect::<Vec<_>>().join(" ")), &mut fails);
        if got != Some(Some(t.clone())) {
            println!("     got {got:?}; prompt: {}; message: {}", live.prompt(), live.message());
            break;
        }
        {
            let sh = ctl.shared.lock().unwrap();
            let shown = format!(
                "{} {} {} {}",
                live.prompt(),
                live.message(),
                live.buttons().iter().map(|b| b.label()).collect::<Vec<_>>().join(" "),
                sh.note.status
            )
            .to_lowercase();
            let word = NO_ANALYSIS_WORDS.iter().find(|w| shown.contains(*w));
            check(
                sh.game.is_none() && sh.after.dd.is_none() && word.is_none(),
                &format!("trick {}: no analysis during the play (found {word:?} in: {shown})", i + 1),
                &mut fails,
            );
        }
        if i == 1 && !took_back {
            took_back = true;
            check(alt(&live, "t") && live.cards_reader().is_some_and(|r| r.tricks.len() == 1 && r.question() == Some(Question::TakenBack { trick: 2 })), "Alt+T: Take back the last trick", &mut fails);
            live.refresh();
            shots.take("cards_7_taken_back", &mut fails);
            check(live.buttons().iter().any(|b| b.text == "&Confirm trick"), "the button says Confirm trick", &mut fails);
            check(alt(&live, "c") && live.cards_reader().is_some_and(|r| r.tricks.len() == 2), "Alt+C: Confirm trick: trick 2 counts again", &mut fails);
        }
        if i == 3 && !diag {
            diag = true;
            check(alt(&live, "d") && live.message().contains("analog_diagnostics_"), "Alt+D: Save diagnostic frames", &mut fails);
        }
        push(&queue, &empty, 7);
        drain(&live, &queue);
        if i == 4 && !stopped {
            stopped = true;
            check(alt(&live, "p") && live.cards_stage().is_none(), "Alt+P: Stop the board", &mut fails);
            let kept = analog_live::progress_path(&bridge);
            check(kept.exists(), &format!("the five tricks are kept in {}", kept.display()), &mut fails);
            live.refresh();
            let cont = live.buttons().into_iter().find(|b| b.id == "continue");
            println!("     {}", cont.as_ref().map(|b| b.label()).unwrap_or_default());
            check(cont.is_some_and(|b| b.label() == format!("Continue board {} from trick 6", truth.number)), "Continue board N from trick 6", &mut fails);
            shots.take("cards_8_continue", &mut fails);
            check(alt(&live, "c") && live.cards_reader().is_some_and(|r| r.tricks.len() == 5 && r.leader() == truth.tricks[5].leader), "Alt+C: the board continues from trick 6", &mut fails);
        }
    }
    println!("     play read in {:.0} s: {confirmed} cards confirmed, {fixed} set by hand", t0.elapsed().as_secs_f64());
    let notsure_dirs = std::fs::read_dir(&bridge).map(|r| r.flatten().filter(|e| e.file_name().to_string_lossy().ends_with("_notsure")).count()).unwrap_or(0);
    check(confirmed == 0 || notsure_dirs >= 1, &format!("a Not sure question saved the diagnostics by itself ({notsure_dirs} folders)"), &mut fails);
    check(!analog_live::progress_path(&bridge).exists(), "the kept file goes once the board is finished", &mut fails);

    let c2 = ctl.clone();
    let ok = wait_until(Duration::from_secs(1500), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().is_some_and(|g| g.phase == Phase::Done) && s.score_open && s.after.dd.is_some() && s.after.steps.is_some() && s.can_compare()
    });
    check(ok, "the board ends in the main window: score box, double-dummy data, the closed room in (Compare)", &mut fails);
    let (g, log_text, extras) = {
        let s = ctl.shared.lock().unwrap();
        (s.game.clone(), s.log_text.clone(), s.log_extras())
    };
    let Some(g) = g else { biq_core::game::exit_clean(1) };
    let truth_game = analog::game_from_board(&SgwBoard { auction: calls.iter().map(|c| sgw::parse_call(c).unwrap()).collect(), ..truth.clone() }).unwrap();
    check(g.original == truth_game.original, "the deal put together from the cards played is the real deal", &mut fails);
    check(g.board.tricks == truth.tricks && g.outcome == truth_game.outcome, "the play and the score are the board's", &mut fails);
    println!("     log: {log_text}");
    let logged = log_text.strip_prefix("Logged to ").map(PathBuf::from).and_then(|p| sgw::read_file(&p).ok()).and_then(|f| f.boards.last().cloned());
    let pc = sgw::board_from_game(&truth_game.board, &truth_game.original, &extras);
    check(logged.as_ref().is_some_and(|b| sgw::board_text(b) == sgw::board_text(&pc)), "the log holds the same text the PC-played record of this board has", &mut fails);
    ctl.show();
    shots.main("cards_9_finished", &mut fails);
    ctl.open_compare();
    check(ctl.shared.lock().unwrap().rooms.compare.is_some(), "Compare with the closed room opens", &mut fails);
    ctl.show();
    shots.main("cards_10_compare", &mut fails);
    ctl.run_extra(commands_extra::C_SAVE_ANNOT);
    let saved = ctl.shared.lock().unwrap().annot.last.clone();
    check(saved.as_ref().is_some_and(|s| s.all().iter().all(|p| p.exists())), "the annotated .pbn, .pdf, .sgw and .bdl are written", &mut fails);
    if let Some(s) = &saved {
        let pbn = std::fs::read_to_string(&s.pbn).unwrap_or_default();
        check(biq_ui::pbn_check::check(&pbn).is_ok_and(|g| g.len() == 2), "the annotated PBN passes the strict checker, both rooms", &mut fails);
    }

    let deal = {
        let mut d: Vec<Card> = (0..52u8).map(Card::from_code52).collect();
        let mut r = iq_vision::image::Lcg(5);
        for i in (1..52).rev() {
            d.swap(i, r.next_u32() as usize % (i + 1));
        }
        [0, 1, 2, 3].map(|s| d[s * 13..s * 13 + 13].to_vec())
    };
    check(alt(&live, "s") && matches!(live.cards_stage(), Some(Stage::Auction(_))), "board 113: Start", &mut fails);
    live.typed("1NT P P P");
    check(live.cards_stage() == Some(Stage::Play), "board 113: 1NT by North", &mut fails);
    check(alt(&live, "e") && live.cards_stage() == Some(Stage::ClaimTotal), "Alt+E: Board ended early", &mut fails);
    live.refresh();
    shots.take("cards_11_claim", &mut fails);
    let id = choice_id(&live, "8");
    check(id.is_some(), "the totals 0 to 13 are buttons", &mut fails);
    live.press(&id.unwrap());
    check(live.cards_stage() == Some(Stage::Rest(NORTH)), "then North's cards", &mut fails);
    let words = |h: &[Card]| h.iter().map(|c| c.to_str()).collect::<Vec<_>>().join(" ");
    live.typed(&words(&deal[0]));
    live.typed(&words(&deal[1][..6]));
    live.refresh();
    shots.take("cards_12_hands", &mut fails);
    check(live.cards_stage() == Some(Stage::Rest(EAST)), "East's cards next", &mut fails);
    live.typed(&words(&deal[1][6..]));
    live.typed(&words(&deal[2]));
    check(live.cards_stage().is_none(), "West's cards are the ones left: the board ends", &mut fails);
    let c3 = ctl.clone();
    let ok = wait_until(Duration::from_secs(600), move || {
        let s = c3.shared.lock().unwrap();
        s.game.as_ref().is_some_and(|g| g.board.board_number == 113 && g.phase == Phase::Done) && s.after.dd.is_some()
    });
    let g = ctl.shared.lock().unwrap().game.clone().unwrap();
    let sorted = deal.clone().map(|h| biq_core::game::sorted_cards(&h));
    check(ok && g.original == sorted && g.board.declarer_tricks == 8 && g.board.tricks.is_empty(), "the claimed board: the deal as given, 8 tricks to North-South", &mut fails);
    live.close();
    check(analog_live::current().is_none(), "Close lets the camera go", &mut fails);
    println!("{}", if fails.is_empty() { "analog_cards: all ok".to_string() } else { format!("analog_cards: {} FAIL", fails.len()) });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}

fn camtricks_seat(s: Seat) -> &'static str {
    biq_ui::camtricks::SEAT_WORDS[s as usize]
}
