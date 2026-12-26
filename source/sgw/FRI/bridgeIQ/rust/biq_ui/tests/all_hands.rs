// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_core::models::*;
use biq_ui::after::Mark;
use biq_ui::deck::Deck;
use biq_ui::{headless, paths, view, Ctl, MainWindow};
use iq_sgwplay::seats::plan_from_text;
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::{ComponentHandle, Model, ModelRc, PhysicalSize, Timer, TimerMode, VecModel};
use std::rc::Rc;
use std::time::{Duration, Instant};

const SIZES: [(u32, u32); 7] = [(1000, 700), (1060, 720), (1180, 760), (1280, 800), (1600, 900), (1920, 1080), (1920, 700)];

#[derive(Clone, Copy, Debug)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}
impl R {
    fn overlaps(&self, o: &R) -> bool {
        self.x < o.x + o.w - 0.5 && o.x < self.x + self.w - 0.5 && self.y < o.y + o.h - 0.5 && o.y < self.y + self.h - 0.5
    }
}

fn set_size(adapter: &Rc<MinimalSoftwareWindow>, win: &MainWindow, s: (u32, u32)) {
    adapter.set_size(PhysicalSize::new(s.0, s.1));
    win.window().set_size(PhysicalSize::new(s.0, s.1));
}

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    if !ok {
        println!("FAIL {what}");
        fails.push(what.to_string());
    }
}

fn check_all(win: &MainWindow, what: &str, fails: &mut Vec<String>) -> usize {
    let sz = win.window().size();
    let (w, h) = (sz.width as f32, sz.height as f32);
    let cs = win.get_cs();
    let mh = win.get_menu_h();
    let band_top = mh + win.get_body_y();
    let band_bot = band_top + win.get_body_h();
    let phase = win.get_phase().to_string();
    let bidding = phase == "bidding" || phase == "starting";
    let mut hands: Vec<(&str, R)> = vec![];
    if win.get_north_w() > 0.0 {
        hands.push(("north", R { x: win.get_north_px(), y: mh + win.get_north_y(), w: win.get_north_w() * cs, h: win.get_ch() }));
    }
    if win.get_south_w() > 0.0 {
        hands.push(("south", R { x: win.get_south_px(), y: mh + win.get_south_y(), w: win.get_south_w() * cs, h: win.get_ch() }));
    }
    if win.get_west_w() > 0.0 {
        hands.push(("west", R { x: win.get_west_hand_x(), y: mh + win.get_west_hand_y(), w: win.get_west_hand_w(), h: win.get_west_h() * cs }));
    }
    if win.get_east_w() > 0.0 {
        hands.push(("east", R { x: win.get_east_hand_x(), y: mh + win.get_east_hand_y(), w: win.get_east_hand_w(), h: win.get_east_h() * cs }));
    }
    let mut panels: Vec<(&str, R)> = vec![];
    if bidding {
        panels.push(("auction grid", R { x: win.get_tab_x(), y: mh + win.get_tab_y(), w: win.get_tab_w(), h: win.get_tab_h() }));
        panels.push(("bidding box", R { x: win.get_bb_x(), y: mh + win.get_bb_y(), w: win.get_bb_w(), h: win.get_bb_h() }));
        let k = win.get_bb_k();
        check(k >= 0.68, &format!("{what}: bidding box scale {k} < 0.68 in {w}x{h}"), fails);
        check(53.0 * k >= 36.0 && 33.0 * k >= 22.0 && 26.0 * k >= 17.0, &format!("{what}: bidding box buttons too small at scale {k}"), fails);
        check(win.get_bb_x() >= 0.0 && win.get_bb_x() + win.get_bb_w() <= w + 0.5 && win.get_bb_y() >= band_top - 0.5 && win.get_bb_y() + win.get_bb_h() <= band_bot + 0.5, &format!("{what}: bidding box outside the window / table band in {w}x{h}"), fails);
        if win.get_info_on() {
            panels.push(("bidding information", R { x: win.get_info_x(), y: mh + win.get_info_y(), w: win.get_info_w(), h: win.get_info_h() }));
        }
    } else {
        panels.push(("felt", R { x: win.get_felt_x(), y: mh + win.get_felt_y(), w: win.get_felt_w(), h: win.get_felt_h() }));
    }
    panels.push(("contract box", R { x: win.get_info_x(), y: mh + win.get_corner_y(), w: 150.0, h: 58.0 }));
    if !win.get_tricks_text().is_empty() {
        panels.push(("tricks box", R { x: w - 166.0, y: mh + win.get_corner_y(), w: 160.0, h: 58.0 }));
    }
    panels.push(("dealer box", R { x: w - 166.0, y: mh + win.get_dealer_y(), w: 160.0, h: 52.0 }));
    if win.get_chat_open() {
        let c = R { x: 8.0, y: band_bot + 2.0, w: (w - 16.0).min(520.0), h: win.get_chat_res() - 4.0 };
        let bar_top = h - win.get_bot_h();
        check(c.x >= 0.0 && c.x + c.w <= w && c.y >= band_bot && c.y + c.h <= bar_top + 0.5, &format!("{what}: the chat box lies in its own strip {c:?} (band bottom {band_bot}, bar {bar_top})"), fails);
        for (n, r) in &hands {
            check(!c.overlaps(r), &format!("{what}: the chat box covers the {n} hand"), fails);
        }
        for (n, r) in &panels {
            check(!c.overlaps(r), &format!("{what}: the chat box covers the {n}"), fails);
        }
    }
    let labels = [
        ("west label", R { x: win.get_west_lx(), y: mh + win.get_west_ly(), w: win.get_west_lw(), h: 28.0 }),
        ("east label", R { x: win.get_east_lx(), y: mh + win.get_east_ly(), w: win.get_east_lw(), h: 28.0 }),
    ];
    for (n, r) in &labels {
        let ctx = format!("{what}: {n} {r:?}");
        check(r.x >= 0.0 && r.x + r.w <= w + 0.5 && r.y >= band_top - 0.5 && r.y + r.h <= band_bot + 0.5, &format!("{ctx} lies inside the table band"), fails);
        for (hn, hr) in &hands {
            check(!r.overlaps(hr), &format!("{ctx} covers the {hn} hand {hr:?}"), fails);
        }
        for (pn, pr) in &panels {
            if *pn != "felt" {
                check(!r.overlaps(pr), &format!("{ctx} lies under the {pn} {pr:?}"), fails);
            }
        }
    }
    for (i, (n, r)) in hands.iter().enumerate() {
        let ctx = format!("{what}: {n} hand {r:?} in {w}x{h}");
        check(r.x >= -0.5 && r.x + r.w <= w + 0.5, &format!("{ctx}: inside the window (horizontal)"), fails);
        check(r.y >= band_top - 0.5 && r.y + r.h <= band_bot + 0.5, &format!("{ctx}: inside the table band {band_top}..{band_bot}"), fails);
        for (pn, pr) in &panels {
            check(!r.overlaps(pr), &format!("{ctx}: covered by the {pn} {pr:?}"), fails);
        }
        for (n2, r2) in hands.iter().skip(i + 1) {
            check(!r.overlaps(r2), &format!("{ctx}: overlaps the {n2} hand {r2:?}"), fails);
        }
    }
    hands.len()
}

fn hand_of(split: &[(Suit, &[u8])]) -> Vec<Card> {
    split.iter().flat_map(|(s, rs)| rs.iter().map(move |r| Card::new(*s, *r))).collect()
}

fn wait_until(limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(20), move || {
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

fn all_sizes(adapter: &Rc<MinimalSoftwareWindow>, win: &MainWindow, what: &str, shots: &Option<std::path::PathBuf>, shot_tag: &str, fails: &mut Vec<String>) -> usize {
    let mut n = 0;
    for size in SIZES {
        set_size(adapter, win, size);
        for chat in [false, true] {
            win.set_chat_open(chat);
            win.set_chat_lines("Gus: hello\nBob: thanks".into());
            n += check_all(win, &format!("{what} {}x{} chat={chat}", size.0, size.1), fails);
            if let Some(d) = shots {
                if (size == SIZES[0] || size == SIZES[5]) && chat == (size == SIZES[0]) && !shot_tag.is_empty() {
                    let _ = headless::render_png(adapter, size.0, size.1, &d.join(format!("rust_{shot_tag}_{}x{}.png", size.0, size.1)));
                }
            }
        }
        win.set_chat_open(false);
    }
    set_size(adapter, win, SIZES[1]);
    n
}

fn main() {
    biq_ui::testenv::isolate();
    let mut fails = vec![];
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    if let Some(d) = &shots {
        let _ = std::fs::create_dir_all(d);
    }
    let adapter = headless::install(1060, 720);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let deck = Deck::default();
    let none = |_: Card| Mark::default();
    let shapes: Vec<(&str, Vec<Card>)> = vec![
        ("5-4-3-1", hand_of(&[(SPADES, &[0, 3, 5, 7, 9]), (HEARTS, &[1, 4, 8, 12]), (DIAMONDS, &[2, 6, 10]), (CLUBS, &[11])])),
        ("7-3-2-1", hand_of(&[(SPADES, &[0, 1, 2, 4, 6, 8, 10]), (HEARTS, &[3, 5, 7]), (DIAMONDS, &[9, 11]), (CLUBS, &[12])])),
        ("13-0-0-0", hand_of(&[(SPADES, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])),
        ("4-3-3-3", hand_of(&[(SPADES, &[0, 3, 5, 7]), (HEARTS, &[1, 4, 8]), (DIAMONDS, &[2, 6, 10]), (CLUBS, &[9, 11, 12])])),
    ];
    let label_sets = [
        ("N: Computer", "W: Computer", "E: Computer", "S: You"),
        ("N: Dummy (Gus the Great Bridge Player)", "W: Declarer (Dana von Oberammergau)", "E: Dummy (Gus the Great Bridge Player)", "S: You (declarer)"),
    ];
    let mut hands_checked = 0usize;
    for phase in ["bidding", "play", "done"] {
        for (name, cards) in &shapes {
            for (nl, wl, el, sl) in label_sets {
                let full = hand_of(&[(SPADES, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])]);
                let (n, nw) = view::row_hand(&deck, &full, &|_| false, None, &none);
                let (s, sw) = view::row_hand(&deck, if *name == "13-0-0-0" { &full } else { cards }, &|_| false, None, &none);
                let (e, ew, eh) = view::rows_hand(&deck, cards, &none);
                let (wv, ww, wh) = view::rows_hand(&deck, &shapes[2].1, &none);
                win.set_phase(phase.into());
                win.set_all_open(true);
                win.set_info_on(false);
                win.set_tricks_text(if phase == "bidding" { "".into() } else { "NS 3 - EW 2".into() });
                win.set_north(ModelRc::new(VecModel::from(n)));
                win.set_south(ModelRc::new(VecModel::from(s)));
                win.set_north_w(nw);
                win.set_south_w(sw);
                win.set_east(ModelRc::new(VecModel::from(e)));
                win.set_west(ModelRc::new(VecModel::from(wv)));
                win.set_east_w(ew);
                win.set_west_w(ww);
                win.set_east_h(eh);
                win.set_west_h(wh);
                win.set_north_label(nl.into());
                win.set_west_label(wl.into());
                win.set_east_label(el.into());
                win.set_south_label(sl.into());
                let tag = if *name == "13-0-0-0" && nl.len() > 20 { format!("synth_{phase}") } else { String::new() };
                hands_checked += all_sizes(&adapter, &win, &format!("synthetic {phase} {name} labels {}", wl.len()), &shots, &tag, &mut fails);
            }
        }
    }
    win.set_all_open(false);
    win.set_phase("starting".into());
    println!("synthetic part: {hands_checked} hands checked; failures so far {}", fails.len());

    let env = paths::find_env();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", std::env::temp_dir().join(format!("biq_test_log_{}", std::process::id())));
    }
    let ctl = Ctl::new(&win, env, 7);
    let mut live = 0usize;
    for human in [SOUTH, WEST, NORTH, EAST] {
        let kind = |seat: Seat, idx: u8| if seat == human { format!(r#"{{"index":{idx},"kind":"here","device":"keyboard","screen":0}}"#) } else { format!(r#"{{"index":{idx},"kind":"ai"}}"#) };
        let plan = format!(r#"{{"game":"bridgeiq","mode":"local","seats":[{},{},{},{}]}}"#, kind(NORTH, 0), kind(EAST, 1), kind(SOUTH, 2), kind(WEST, 3));
        let sg = plan_from_text(&plan).and_then(|p| biq_ui::seating::from_plan(&p));
        let Some(sg) = sg else {
            check(false, &format!("a plan seating the person at {} was read", seat_to_char(human)), &mut fails);
            continue;
        };
        ctl.set_seating(sg.seat, sg.partner_human);
        ctl.new_deal();
        let c2 = ctl.clone();
        let w2 = win.as_weak();
        let ready = wait_until(Duration::from_secs(120), move || {
            let phase = c2.shared.lock().unwrap().game.as_ref().map(|g| g.phase);
            phase == Some(Phase::Bidding) && w2.upgrade().map(|w| w.get_bidding_open() && w.get_can_pass()).unwrap_or(false)
        });
        check(ready, &format!("person at {}: the auction reached the person's turn", seat_to_char(human)), &mut fails);
        if ready {
            win.invoke_key("H".into(), true, false, true, false, false, false);
            check(win.get_all_open() && win.get_east().row_count() > 0 && win.get_west().row_count() > 0 && win.get_north().row_count() > 0, "Open All Hands: all four hands face up in the auction", &mut fails);
            live += all_sizes(&adapter, &win, &format!("live auction, person at {}", seat_to_char(human)), &shots, if human == SOUTH { "live_auction" } else { "" }, &mut fails);
            win.invoke_key("H".into(), true, false, true, false, false, false);
        }
        let adapter2 = adapter.clone();
        let win_w = win.as_weak();
        let fails_cell = Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let seen = Rc::new(std::cell::Cell::new(0usize));
        let shots2 = shots.clone();
        let hook: Rc<dyn Fn(Rc<std::cell::Cell<bool>>)> = {
            let fails_cell = fails_cell.clone();
            let seen = seen.clone();
            Rc::new(move |busy| {
                if let Some(win) = win_w.upgrade() {
                    let mut f = fails_cell.borrow_mut();
                    win.invoke_key("H".into(), true, false, true, false, false, false);
                    seen.set(seen.get() + all_sizes(&adapter2, &win, &format!("live play, person at {}", seat_to_char(human)), &shots2, if human == SOUTH { "live_play" } else { "" }, &mut f));
                    win.invoke_key("H".into(), true, false, true, false, false, false);
                }
                busy.set(false);
            })
        };
        let r = headless::play_board_hooked(&win, &ctl, adapter.clone(), (1060, 720), None, Duration::from_secs(1500), false, Some(hook));
        check(!r.timed_out && r.finished, &format!("live, person at {}: the board was played to the score screen", seat_to_char(human)), &mut fails);
        fails.extend(fails_cell.borrow().iter().cloned());
        live += seen.get();
        println!("live, person at {}: hands checked so far {live}", seat_to_char(human));
    }
    check(live > 0, "the live boards showed hands", &mut fails);
    println!("{}", if fails.is_empty() { "ALL HANDS TEST PASSED" } else { "ALL HANDS TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
