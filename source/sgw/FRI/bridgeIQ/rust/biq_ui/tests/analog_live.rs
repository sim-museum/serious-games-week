// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/analog_synth.rs"]
mod synth;

use biq_core::game::Phase;
use biq_core::models::*;
use biq_core::sgw;
use biq_ui::analog::{self, TrackerConfig};
use biq_ui::analog_live::{self, AnalogLive, LiveDeps};
use biq_ui::{commands_extra, headless, mnemonics, paths, Ctl, MainWindow};
use iq_ui::analog::button_for_letter;
use iq_ui::analog_ui::Page;
use iq_vision::calib::{self, Surface};
use iq_vision::camera::{Camera, CameraError, CameraInfo, Control, ControlError, Frame, PixelFormat};
use iq_vision::cards::{self, CardId, Deck};
use iq_vision::image::{Gray, Rgb};
use iq_vision::synth::{effects, Item, Scene, View};
use iq_vision::Pt;
use slint::{ComponentHandle, Model};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use synth::*;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {what}", if ok { "ok  " } else { "FAIL" });
    if !ok {
        fails.push(what.to_string());
    }
}

struct FakeCam {
    queue: Arc<Mutex<VecDeque<Rgb>>>,
    last: Option<Rgb>,
    controls: Arc<Mutex<Vec<(Control, i32)>>>,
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
            None => {
                std::thread::sleep(Duration::from_millis(3));
                self.last.clone().ok_or(CameraError::Timeout)?
            }
        };
        self.seq += 1;
        Ok(Frame { width: img.width, height: img.height, format: PixelFormat::Rgb, data: img.data, sequence: self.seq })
    }
    fn set_control(&mut self, control: Control, value: i32) -> Result<(), ControlError> {
        if control == Control::AutoFocus {
            return Err(ControlError::NotOffered);
        }
        self.controls.lock().unwrap().push((control, value));
        Ok(())
    }
}

fn push(q: &Arc<Mutex<VecDeque<Rgb>>>, img: &Rgb, n: usize) {
    let mut g = q.lock().unwrap();
    for _ in 0..n {
        g.push_back(img.clone());
    }
}

fn queue_len(q: &Arc<Mutex<VecDeque<Rgb>>>) -> usize {
    q.lock().unwrap().len()
}

fn one_card(c: Card, seed: u64) -> Rgb {
    render(&[item(c, Pt::new(T / 2.0 + 20.0, T / 2.0 - 10.0), 0.15)], 300 + seed)
}

fn menu_part(dir: &Path, fails: &mut Vec<String>) {
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.start();
    let menus = win.get_menus();
    let fi = menus.iter().position(|d| d.title == "File").expect("File menu");
    let items: Vec<_> = menus.row_data(fi).unwrap().items.iter().collect();
    let live = items.iter().find(|it| it.text.starts_with("A real table with the table camera"));
    let back = items.iter().find(|it| it.text.starts_with("Analog table: play back"));
    check(live.is_some() && back.is_some(), "File has Analog table with the camera beside the play-back item", fails);
    let live = live.unwrap().clone();
    println!("     File > {} (letter {})", live.text, live.mn);
    let same = items.iter().filter(|it| !it.separator && it.mn.to_lowercase() == live.mn.to_lowercase()).count();
    check(live.enabled && !live.mn.is_empty() && same == 1, "it is enabled and has its own letter", fails);
    check(mnemonics::item_of_letter(&ctl.menu_bar(), fi, &live.mn) == Some(commands_extra::C_ANALOG_LIVE), "its letter reaches it", fails);
    check(win.invoke_menu_letter(fi as i32, live.mn.clone()), "the letter runs it", fails);
    let text = win.get_overlay_text().to_string();
    println!("     no camera: {text}");
    check(win.get_overlay_open() && text.contains("No camera was found"), "no camera: the plain message", fails);
    check(analog_live::current().is_none(), "no camera: nothing stays open", fails);
    win.set_overlay_open(false);
    let deps = LiveDeps {
        devices: vec![dir.join("video7")],
        proc_root: dir.join("proc"),
        tracker_home: Some(dir.join("tracker")),
        calibration_path: None,
        pictures_path: None,
        deck_dir: None,
        game_folder: None,
        open: Box::new(|p: &Path| Err(CameraError::NotFound(p.display().to_string()))),
        cfg: TrackerConfig::default(),
    };
    ctl.analog_live_open(deps);
    let text = win.get_overlay_text().to_string();
    println!("     camera fails: {text}");
    check(win.get_overlay_open() && text.contains("did not start"), "a camera that does not start: the plain message", fails);
    check(analog_live::current().is_none(), "it leaves nothing open", fails);
    win.set_overlay_open(false);
}

fn poll_until(live: &AnalogLive, limit: Duration, mut done: impl FnMut(&AnalogLive) -> bool) -> bool {
    let t0 = Instant::now();
    while t0.elapsed() < limit {
        live.poll();
        if done(live) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

fn choice_id(live: &AnalogLive, label: &str) -> Option<String> {
    live.win().get_choices().iter().find(|c| c.b.label == label).map(|c| c.b.id.to_string())
}

fn live_part(dir: &Path, fails: &mut Vec<String>) {
    let queue: Arc<Mutex<VecDeque<Rgb>>> = Arc::new(Mutex::new(VecDeque::new()));
    let controls: Arc<Mutex<Vec<(Control, i32)>>> = Arc::new(Mutex::new(vec![]));
    let empty = render(&[], 1);
    push(&queue, &empty, 2);
    let env = |k: &str| std::env::var(k).ok();
    let deck_dir = analog_live::deck_dir_with(&env).unwrap();
    let (q2, c2) = (queue.clone(), controls.clone());
    std::fs::create_dir_all(dir.join("proc")).unwrap();
    let deps = LiveDeps {
        devices: vec![dir.join("video0")],
        proc_root: dir.join("proc"),
        tracker_home: Some(dir.join("tracker")),
        calibration_path: calib::path_with(&env),
        pictures_path: None,
        deck_dir: Some(deck_dir.clone()),
        game_folder: Some(dir.join("Bridge")),
        open: Box::new(move |_p: &Path| Ok(Box::new(FakeCam { queue: q2.clone(), last: None, controls: c2.clone(), seq: 0 }) as Box<dyn Camera>)),
        cfg: TrackerConfig { steady_frames: 3, ..Default::default() },
    };
    let live = match AnalogLive::open(deps) {
        Ok(l) => l,
        Err(e) => {
            check(false, &format!("the fake camera opens ({e})"), fails);
            return;
        }
    };
    let done: Rc<RefCell<Option<Result<(analog::SessionResult, String), String>>>> = Rc::new(RefCell::new(None));
    let d2 = done.clone();
    live.on_done(move |r| *d2.borrow_mut() = Some(r));
    let table = live.table().expect("the set-up screens");
    println!("     set-up: {}", table.status_line());
    check(table.setup_message().is_empty(), "the set-up screen started the camera", fails);

    check(table.win.invoke_key("n".into(), false, true) && table.page() == Page::Calibrate, "Alt+N: Next: calibrate", fails);
    for p in view().corners_px {
        table.mark(p.x / PX as f64, p.y / PX as f64);
    }
    println!("     calibration: {}", table.calib_result().0);
    check(table.calib_result().1 == 1, "the four corners calibrate", fails);
    check(table.win.invoke_key("a".into(), false, true), "Alt+A presses Accept", fails);
    let lock = live.lock_report();
    println!("     {}", lock.as_ref().map(|l| l.line()).unwrap_or_default());
    let set = controls.lock().unwrap().clone();
    check(
        lock.as_ref().is_some_and(|l| l.locked == ["automatic exposure", "automatic white balance"] && l.not_offered == ["automatic focus"]),
        "Accept locks exposure and white balance; focus is reported as not offered",
        fails,
    );
    check(set == [(Control::ExposureAuto, 0), (Control::AutoWhiteBalance, 0)], &format!("the camera got the controls through the camera crate ({set:?})"), fails);
    check(table.page() == Page::Corrections && table.rows().iter().any(|r| r.what == "Automatic focus" && r.unsure), "the lock is shown, row by row", fails);
    check(table.win.invoke_key("s".into(), false, true), "Alt+S: Start with the camera", fails);
    check(live.table().is_none(), "the Bridge window takes over", fails);
    drop(table);

    live.refresh();
    let b = live.buttons();
    check(button_for_letter(&b, "d").as_deref() == Some("learn"), "Learn this deck: Alt+D", fails);
    let pts = iq_ui::pointscan::scan(live.win(), None);
    let labels: Vec<String> = pts.iter().map(|p| p.label.clone()).collect();
    println!("     points: {labels:?}");
    check(labels.iter().any(|l| l == "Learn this deck"), "Learn this deck is a point of the pad's grid", fails);
    check(live.deck_len() == 0, "no deck yet", fails);

    check(live.win().invoke_key("d".into(), false, true), "Alt+D starts learning", fails);
    let t0 = Instant::now();
    let mut k = 0;
    let mut backed = false;
    while k < 52 {
        let c = analog_live::learn_order(k);
        push(&queue, &one_card(c, k as u64), 5);
        push(&queue, &empty, 5);
        for _ in 0..10 {
            live.poll();
        }
        let n = live.learning().map(|l| l.0).unwrap_or(52);
        if n != k + 1 && n != 52 {
            check(false, &format!("card {k} ({}) learned: {:?} / {}", sgw::card_text(c), live.learning(), live.message()), fails);
            break;
        }
        if k == 0 && !backed {
            backed = true;
            check(button_for_letter(&live.buttons(), "b").as_deref() == Some("back"), "Back one card: Alt+B", fails);
            live.win().invoke_key("b".into(), false, true);
            check(live.learning().is_some_and(|l| l.0 == 0), "Back one card takes it back", fails);
            continue;
        }
        k += 1;
    }
    println!("     learned 52 cards in {:.1} s; {}", t0.elapsed().as_secs_f64(), live.message());
    let files = std::fs::read_dir(&deck_dir).map(|r| r.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "png")).count()).unwrap_or(0);
    let xdg = PathBuf::from(std::env::var("XDG_CONFIG_HOME").unwrap());
    check(live.deck_len() == 52 && files == 52, "the deck: 52 cards kept", fails);
    check(deck_dir.starts_with(xdg.join("sgw")), &format!("kept in the suite config folder ({})", deck_dir.display()), fails);
    check(!Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(analog_live::DECK_FOLDER).exists(), "nothing written into the repo", fails);
    let (back, note) = analog_live::load_deck(&deck_dir);
    check(back.len() == 52 && note.is_none() && !deck_dir.with_file_name("card_deck.new").exists(), "the kept deck loads back whole", fails);
    let first = analog::to_card_id(analog_live::learn_order(0));
    let file = deck_dir.join(format!("{}.png", first.code()));
    check(back.face(first).is_some_and(|f| file.exists() && (f.width, f.height) == (analog::FACE_W, analog::FACE_H)), &format!("{} holds that card at 100 x 140", file.display()), fails);

    let hands = deal(8);
    let plan = planned(&hands, 23);
    check(button_for_letter(&live.buttons(), "s").as_deref() == Some("start"), "Start board: Alt+S", fails);
    push(&queue, &render(&deal_items(&hands), 1), 4);
    live.win().invoke_key("s".into(), false, true);
    let mut deal_answers = 0;
    let ok = poll_until(&live, Duration::from_secs(600), |l| {
        if let Some(a) = l.pending_ask() {
            if let Some(c) = hands[a.seat as usize].iter().copied().find(|c| a.allowed.contains(c)) {
                deal_answers += 1;
                l.win().invoke_pressed(format!("card:{}", c.code52()).into());
            }
        }
        l.auction_open()
    });
    check(ok, &format!("the deal is read ({deal_answers} cards chosen by the player); the auction is asked for"), fails);
    if !ok {
        return;
    }
    let one_nt = choice_id(&live, "1NT");
    check(one_nt.is_some(), "the auction's pick grid holds 1NT", fails);
    if let Some(id) = one_nt {
        live.win().invoke_pressed(id.into());
    }
    live.win().invoke_typed("P 3NT P P P".into());
    check(!live.auction_open(), &format!("the auction is entered ({})", live.message()), fails);
    push(&queue, &empty, 3);
    for f in play_frames(&hands, &plan, 4, 3, 60) {
        push(&queue, &f, 1);
    }
    let mut play_answers = 0;
    let ok = poll_until(&live, Duration::from_secs(600), |l| {
        if let Some(a) = l.pending_ask() {
            let c = a.play_index.map(|n| plan[n].1).filter(|c| a.allowed.contains(c));
            if let Some(c) = c {
                play_answers += 1;
                l.win().invoke_pressed(format!("card:{}", c.code52()).into());
            }
        }
        l.played() >= Some(4) && queue_len(&queue) == 0
    });
    println!("     status: {}", live.status_line());
    check(ok, &format!("the first trick is read ({play_answers} cards chosen by the player)"), fails);
    if !ok {
        return;
    }
    live.refresh();
    check(button_for_letter(&live.buttons(), "c").as_deref() == Some("claim"), "Claim the rest: Alt+C", fails);
    let pts = iq_ui::pointscan::scan(live.win(), None);
    let claim = pts.iter().find(|p| p.label == "Claim the rest").cloned();
    let bad = iq_pad::grid::unreachable(&pts, iq_pad::Rect::new(0, 0, 1400, 900));
    check(claim.is_some() && bad.is_empty(), &format!("Claim the rest is a point, every point reachable (unreachable {bad:?})"), fails);
    if let Some(p) = claim {
        iq_ui::pointscan::click_id(live.win().window(), &p.id);
    }
    let ok = poll_until(&live, Duration::from_secs(120), |_| done.borrow().is_some());
    check(ok, "the claim ends the board", fails);
    let Some(Ok((res, text))) = done.borrow_mut().take() else {
        check(false, "the board ends well", fails);
        return;
    };
    println!("     {}", text.replace('\n', " / "));
    let score = |c: &Contract, t: i32, v: bool| biq_core::scoring::calculate_contract_score(c, t, v) as i64;
    let mut truth = analog::game_after_auction(&hands, &setup(), &auction_calls()).unwrap();
    for &(_, c) in &plan[..4] {
        truth.play(c, &score).unwrap();
    }
    let claim_total = 13 - truth.board.defense_tricks;
    truth.apply_claim(claim_total, &score).unwrap();
    let g = &res.game;
    check(g.phase == Phase::Done && g.board.tricks == truth.board.tricks && g.outcome == truth.outcome, "the board is the one played, then claimed", fails);
    check(res.events.iter().any(|e| matches!(e, analog::Event::Claimed { declarer_total } if *declarer_total == claim_total)), "the claim is an event", fails);
    let rec = analog::board_record(g);
    let back = sgw::parse_sgw(&analog::sgw_text(&[rec])).ok().and_then(|f| f.boards.into_iter().next());
    check(
        back.as_ref().is_some_and(|b| b.declarer_tricks == Some(claim_total) && analog::game_from_board(b).is_ok_and(|g2| g2.outcome == truth.outcome)),
        "the .sgw record keeps the claim and loads back",
        fails,
    );
    check(live.message().contains("recorded") && button_for_letter(&live.buttons(), "s").as_deref() == Some("start"), "ready for the next board", fails);
    live.close();
    check(live.closed(), "Close", fails);
}

fn straighten(g: &Gray, c: &cards::FoundCard, w: usize, h: usize) -> Gray {
    analog::card_face_at(g, c, (w, h))
}

fn upright(f: Gray) -> Gray {
    let ink = |f: &Gray| (0..f.height * 3 / 14).flat_map(|y| (0..f.width / 4).map(move |x| (x, y))).filter(|&(x, y)| f.get(x, y) < 128).count();
    let t = f.rotated_180();
    if ink(&t) > ink(&f) { t } else { f }
}

fn render_v(items: &[Item], seed: u64, v: &View) -> Rgb {
    let mut s = Scene::new(T, T);
    s.items = items.to_vec();
    let mut img = s.render(v, PPM);
    effects::noise(&mut img, 3.0, seed);
    img
}

struct SizeResult {
    scan_read: usize,
    scan_wrong: usize,
    scan_asked: usize,
    reads: usize,
    right: usize,
    min_margin: f32,
    mean_margin: f32,
    ms_per_read: f64,
}

fn measure(px: usize, w: usize, h: usize) -> SizeResult {
    let v = View::tilted(px, px, 14.0 * px as f64 / PX as f64, 0.08);
    let cal = calib::calibrate("synthetic", Surface::CardTable { north: 0 }, v.corners_px, (px, px), T, T, 1000.0).unwrap();
    let mut deck = Deck::default();
    for (i, suit) in [CLUBS, DIAMONDS, HEARTS, SPADES].into_iter().enumerate() {
        let items: Vec<Item> = (0..13).map(|k| item(Card::new(suit, 12 - k as u8), Pt::new(T / 2.0 + (k as f64 - 6.0) * 66.0, T / 2.0), 0.0)).collect();
        let g = render_v(&items, 900 + i as u64, &v).to_gray();
        let mut seen = analog::cards_on_table(&g, &cal);
        assert_eq!(seen.len(), 13, "deck row at {px} px");
        seen.sort_by(|a, b| a.at_mm.x.total_cmp(&b.at_mm.x));
        for (k, s) in seen.iter().enumerate() {
            deck.learn(analog::to_card_id(Card::new(suit, 12 - k as u8)), &upright(straighten(&g, &s.found, w, h)));
        }
    }
    let all: Vec<CardId> = CardId::all().collect();
    let (mut reads, mut right, mut min_margin, mut sum_margin, mut time) = (0, 0, f32::MAX, 0.0f32, 0.0f64);
    let (mut scan_read, mut scan_wrong, mut scan_asked) = (0, 0, 0);
    for seed in [8u64, 9] {
        let hands = deal(seed);
        let g = render_v(&deal_items(&hands), seed, &v).to_gray();
        let scan = analog::scan_deal_at(&g, &cal, &deck, 0.5, (w, h));
        for s in 0..4 {
            for x in &scan.hands[s] {
                match x {
                    analog::Slot::Read { card, .. } => {
                        scan_read += 1;
                        if !hands[s].contains(card) {
                            scan_wrong += 1;
                        }
                    }
                    _ => scan_asked += 1,
                }
            }
        }
        let laid_at: Vec<(Pt, Card)> = (0..4u8).flat_map(|s| hands[s as usize].iter().enumerate().map(move |(k, &c)| (laid(s, k).0, c))).collect();
        for s in analog::cards_on_table(&g, &cal) {
            let truth = laid_at.iter().min_by(|a, b| a.0.dist(s.at_mm).total_cmp(&b.0.dist(s.at_mm))).unwrap().1;
            let t0 = Instant::now();
            let m = cards::match_card(&straighten(&g, &s.found, w, h), &all, &deck);
            time += t0.elapsed().as_secs_f64();
            let id = analog::to_card_id(truth);
            let own = m.ranking.iter().find(|r| r.0 == id).map_or(-1.0, |r| r.1);
            let other = m.ranking.iter().filter(|r| r.0 != id).map(|r| r.1).fold(-1.0f32, f32::max);
            reads += 1;
            if m.best() == Some(id) {
                right += 1;
            }
            min_margin = min_margin.min(own - other);
            sum_margin += own - other;
        }
    }
    SizeResult { scan_read, scan_wrong, scan_asked, reads, right, min_margin, mean_margin: sum_margin / reads.max(1) as f32, ms_per_read: 1000.0 * time / reads.max(1) as f64 }
}

fn card_size_part() {
    println!("card size: picture px | face | deal scan read/wrong/asked | best-of-52 right/reads | min margin | mean margin | ms per read (debug build: straighten + 52-card match)");
    for px in [PX, 840] {
        for (w, h) in [(50, 70), (75, 105), (100, 140)] {
            let r = measure(px, w, h);
            println!(
                "card size: {px} px ({:.2} px/mm) | {w}x{h} | {}/{}/{} | {}/{} | {:+.3} | {:+.3} | {:.1}",
                (px as f64 - 28.0 * px as f64 / PX as f64) / T,
                r.scan_read,
                r.scan_wrong,
                r.scan_asked,
                r.right,
                r.reads,
                r.min_margin,
                r.mean_margin,
                r.ms_per_read
            );
        }
    }
}

fn main() {
    biq_ui::testenv::isolate();
    let dir = scratch("live");
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", dir.join("log"));
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("BIQ_LAN", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
        std::env::set_var("BIQ_ANALOG_DEVICES", "");
    }
    let mut fails: Vec<String> = vec![];
    let _adapter = headless::install(1400, 900);
    menu_part(&dir, &mut fails);
    live_part(&dir, &mut fails);
    if std::env::var_os("BIQ_SKIP_CARD_SIZE").is_none() {
        card_size_part();
    }
    println!("{}", if fails.is_empty() { "analog_live: all ok".to_string() } else { format!("analog_live: {} FAIL: {fails:?}", fails.len()) });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
