// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_ui::{analysis_ui, headless, padlayer, paths, Ctl, MainWindow, PadRing};
use iq_pad::fallback::{ninth, digit_at};
use iq_pad::Rect;
use iq_sgwplay::pads::SharedPads;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn rings(win: &MainWindow) -> Vec<PadRing> {
    let m = win.get_pad_rings();
    (0..m.row_count()).filter_map(|i| m.row_data(i)).collect()
}

fn same(r: &PadRing, rect: Rect) -> bool {
    r.x as i32 == rect.x && r.y as i32 == rect.y && r.w as i32 == rect.w && r.h as i32 == rect.h
}

fn south_colour() -> slint::Color {
    let c = biq_ui::youare::COLOURS[2];
    slint::Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn moves_to(d: u8) -> Vec<&'static str> {
    let (c, r) = iq_common::zoom::cell_of_digit(d).unwrap_or((1, 1));
    let mut v = vec![];
    v.extend(std::iter::repeat_n(if c < 1 { "left" } else { "right" }, (c as i32 - 1).unsigned_abs() as usize));
    v.extend(std::iter::repeat_n(if r < 1 { "up" } else { "down" }, (r as i32 - 1).unsigned_abs() as usize));
    v
}

#[derive(Default)]
struct St {
    stage: usize,
    fails: Vec<String>,
    tricks_before: usize,
    lit: Option<u8>,
    t0: Option<Instant>,
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 860u32);
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", std::env::temp_dir().join(format!("biq_padlayer_log_{}", std::process::id())));
        std::env::set_var("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    let pads = SharedPads::new();
    pads.plug("p1", "Pad one");
    biq_ui::pad::set_source(Box::new(pads.clone()));
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    ctl.set_seating(biq_core::models::SOUTH, true);
    ctl.pad_attach("p1");
    use slint::platform::WindowEvent;
    win.window().dispatch_event(WindowEvent::WindowActiveChanged(true));
    ctl.start();

    let st = Rc::new(RefCell::new(St { t0: Some(Instant::now()), ..Default::default() }));
    let timer = Timer::default();
    let (w, c, p, s2, sh, ad) = (win.as_weak(), ctl.clone(), pads.clone(), st.clone(), shots.clone(), adapter.clone());
    timer.start(TimerMode::Repeated, Duration::from_millis(30), move || {
        let Some(win) = w.upgrade() else { return };
        let mut st = s2.borrow_mut();
        let press = |name: &str| {
            p.press("p1", name);
            c.pad_tick(Instant::now());
        };
        let shot = |name: &str| {
            if let Some(d) = &sh {
                let _ = headless::render_png(&ad, size.0, size.1, &d.join(format!("padlayer_{name}.png")));
            }
        };
        let (phase, tricks, thinking) = c.info();
        if st.t0.unwrap().elapsed() > Duration::from_secs(600) {
            let why = format!("timed out in stage {}", st.stage);
            st.fails.push(why);
            let _ = slint::quit_event_loop();
            return;
        }
        let mut f = std::mem::take(&mut st.fails);
        let my_card_turn = phase == Some(Phase::Play) && (win.get_play_south() || win.get_play_north()) && !win.get_can_next_card() && !thinking;
        match st.stage {
            0 if phase == Some(Phase::Bidding) && win.get_bidding_open() && win.get_can_pass() && !thinking => {
                press("down");
                press("right");
                let want = if biq_ui::pad::bid_ok(&c.shared.lock().unwrap(), (2, 1)) {
                    (2usize, 1usize)
                } else {
                    press("up");
                    press("up");
                    press("left");
                    (0, 0)
                };
                let r = rings(&win);
                let rect = padlayer::call_rect(&win, want.0, want.1);
                check(r.iter().any(|x| x.kind == 0 && same(x, rect) && x.colour == south_colour()), &format!("the seat's ring in South's colour is on the framed call {want:?} ({rect:?})"), &mut f);
                check(r.iter().any(|x| x.kind == 0 && x.label == "You"), "the ring's tab says whose it is (You, playing alone)", &mut f);
                shot("2_framed_bid");
                let before = c.shared.lock().unwrap().game.as_ref().map(|g| g.board.auction.len()).unwrap_or(0);
                press("a");
                let after = c.shared.lock().unwrap().game.as_ref().map(|g| g.board.auction.len()).unwrap_or(0);
                check(after > before, &format!("A makes the framed call (auction {before} -> {after})"), &mut f);
                st.stage = 1;
            }
            1 if phase == Some(Phase::Bidding) && win.get_bidding_open() && win.get_can_pass() && !thinking => press("x"),
            1 if phase == Some(Phase::Play) => st.stage = 2,
            1 if phase == Some(Phase::Done) => {
                f.push("passed out: no play to test".into());
                let _ = slint::quit_event_loop();
            }
            2 if my_card_turn => {
                press("right");
                let sel = c.shared.lock().unwrap().sel;
                let pts = padlayer::points(&c, &win);
                let pt = sel.and_then(|code| pts.iter().find(|p| p.id == format!("card:{code}")).cloned());
                check(pt.is_some(), &format!("right frames a legal card ({sel:?})"), &mut f);
                if let Some(pt) = pt {
                    let r = rings(&win);
                    check(r.iter().any(|x| x.kind == 0 && same(x, pt.rect) && x.colour == south_colour()), &format!("the seat's ring is on the framed card {} ({:?})", pt.label, pt.rect), &mut f);
                    let hand = if win.get_play_south() { win.get_south() } else { win.get_north() };
                    let raised = (0..hand.row_count()).filter_map(|i| hand.row_data(i)).any(|cv| Some(cv.code as u8) == sel && cv.sel);
                    check(raised, "the framed card is raised (lit)", &mut f);
                }
                shot("1_framed_card");
                st.tricks_before = tricks;
                st.lit = sel;
                press("a");
                st.stage = 3;
            }
            3 if phase == Some(Phase::Play) && tricks > st.tricks_before => {
                let in_trick = c.shared.lock().unwrap().game.as_ref().is_some_and(|g| g.board.tricks.get(st.tricks_before).is_some_and(|t| t.cards.iter().any(|x| Some(x.code52()) == st.lit)));
                check(in_trick, &format!("A played the framed card ({:?}) into the trick", st.lit), &mut f);
                check(true, &format!("a whole trick was played with the pad ({} -> {tricks} tricks)", st.tricks_before), &mut f);
                st.stage = 4;
            }
            3 if phase == Some(Phase::Play) && !thinking && win.get_can_next_card() => press("a"),
            3 if my_card_turn => {
                press("right");
                press("a");
            }
            4 if my_card_turn => {
                press("y");
                check(win.get_an_open(), "Y opens the analysis board", &mut f);
                let geo = analysis_ui::geo(&win);
                let pane = |d: u8| {
                    let (x, y, w, h) = analysis_ui::pane_rect(&geo, d);
                    Rect::new(x, y, w, h)
                };
                check(rings(&win).iter().any(|x| x.kind == 1 && same(x, pane(5))), "the frame ring is on the middle pane", &mut f);
                press("right");
                check(rings(&win).iter().any(|x| x.kind == 1 && same(x, pane(6))), "right moves the frame to pane 6", &mut f);
                shot("3_pick_board");
                press("a");
                check(win.get_zoomed() && win.get_an_open(), "A magnifies the framed pane", &mut f);
                press("a");
                check(!win.get_zoomed() && win.get_an_open(), "A again returns to the nine", &mut f);
                press("b");
                check(!win.get_an_open(), "B on the nine returns to the table", &mut f);
                st.stage = 5;
            }
            5 if my_card_turn => {
                press("rs");
                let grid = |win: &MainWindow| rings(win).into_iter().filter(|x| x.kind >= 2).count();
                let gr = |win: &MainWindow| -> Vec<PadRing> { let m = win.get_pad_grid_rings(); (0..m.row_count()).filter_map(|i| m.row_data(i)).collect() };
                check(grid(&win) == 0 && gr(&win).iter().filter(|x| x.kind >= 2).count() == 9, "R3 opens the point grid: nine cells over the whole window", &mut f);
                press("b");
                check(gr(&win).is_empty(), "B closes it", &mut f);
                let window = padlayer::window_rect(&win);
                let pts = padlayer::grid_points_of(&win, &c.shared.lock().unwrap());
                match pts.iter().find(|p| p.id == "tb:8") {
                    None => f.push("no Scores button among the grid's points".into()),
                    Some(sc) => {
                        let (cx, cy) = sc.rect.center();
                        let cell = digit_at(window, cx, cy);
                        press("rs");
                        for b in iq_pad::grid::dpad_to(cell) {
                            press(b.name());
                        }
                        press("a");
                        let here = iq_pad::grid::points_of(&pts, ninth(window, cell));
                        let at = here.iter().position(|p| p.id == "tb:8").unwrap_or(0);
                        for _ in 0..at {
                            press("rb");
                        }
                        shot("4_grid_scores");
                        press("a");
                        check(win.get_scores_open(), &format!("cell {cell}, point {at}: A clicks Scores"), &mut f);
                        press("b");
                        check(!win.get_scores_open(), "B closes the scores (the screen's own pad handling)", &mut f);
                    }
                }
                st.stage = 6;
            }
            6 if my_card_turn || phase.is_some() => {
                let names = |c: &Ctl| -> Vec<String> { c.shared.lock().unwrap().palette.as_ref().map(|p| p.rows().iter().map(|r| r.name.clone()).collect()).unwrap_or_default() };
                press("start");
                let host_rows = names(&c);
                check(host_rows.iter().any(|n| n.contains("New deal")) && host_rows.iter().any(|n| n.contains("Undo")), &format!("the host's Start opens the whole palette ({} rows, New deal and Undo among them)", host_rows.len()), &mut f);
                press("b");
                check(!win.get_palette_open(), "B closes the host's palette", &mut f);
                c.shared.lock().unwrap().child = Some(iq_sgwplay::local::ChildRole { host: "127.0.0.1".into(), port: 7777, seat: 0, screen: 0, pad: String::new(), name: "G".into(), password: String::new(), colour: String::new() });
                press("start");
                let rows = names(&c);
                check(win.get_palette_open() && !rows.is_empty(), &format!("a guest's Start opens a menu ({} rows)", rows.len()), &mut f);
                for bad in ["New deal", "Next deal", "Undo", "Autoplay", "Preferences", "Quit", "Save", "Restore", "Host or join", "Match control", "Enter a deal", "Systems", "Systems", "Open", "Players", "Deal filter", "Ready for the next board", "Variations", "Convert"] {
                    check(!rows.iter().any(|n| n.contains(bad)), &format!("a guest's menu has no \"{bad}\" ({rows:?})"), &mut f);
                }
                check(rows.iter().any(|n| n.contains("Scores")), "a guest's menu has Scores", &mut f);
                check(rows.iter().any(|n| n.contains("Larger text")) || rows.iter().any(|n| n.contains("text")), "a guest's menu has the text size", &mut f);
                press("b");
                let e0 = c.shared.lock().unwrap().epoch;
                press("back");
                press("back");
                check(c.shared.lock().unwrap().epoch == e0, "a guest's Back does not deal", &mut f);
                check(c.guest_deal_blocked(), "a guest with no table has no next deal by pad", &mut f);
                check(!padlayer::points(&c, &win).iter().any(|p| p.id == "tb:0"), "no Next deal button among a guest's points", &mut f);
                c.shared.lock().unwrap().child = None;
                check(!c.guest_deal_blocked(), "the host is not a guest", &mut f);
                st.stage = 7;
                let _ = slint::quit_event_loop();
            }
            _ => {}
        }
        st.fails = f;
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    let st = st.borrow();
    let mut fails = st.fails.clone();
    check(st.stage == 7, &format!("the whole script ran (stage {})", st.stage), &mut fails);
    println!("{}", if fails.is_empty() { "PAD LAYER TEST PASSED" } else { "PAD LAYER TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
