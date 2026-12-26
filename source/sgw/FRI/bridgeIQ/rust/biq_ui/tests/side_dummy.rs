// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_ui::after::Mark;
use biq_ui::deck::Deck;
use biq_ui::{headless, paths, view, Ctl, MainWindow};
use iq_sgwplay::seats::plan_from_text;
use slint::platform::software_renderer::MinimalSoftwareWindow;
use slint::{ComponentHandle, ModelRc, PhysicalSize, VecModel};
use std::rc::Rc;
use std::time::Duration;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    if !ok {
        println!("FAIL {what}");
        fails.push(what.to_string());
    }
}

const SIZES: [(u32, u32); 7] = [(1000, 700), (1060, 720), (1180, 760), (1280, 800), (1600, 900), (1920, 1080), (1920, 700)];

fn set_size(adapter: &Rc<MinimalSoftwareWindow>, win: &MainWindow, s: (u32, u32)) {
    adapter.set_size(PhysicalSize::new(s.0, s.1));
    win.window().set_size(PhysicalSize::new(s.0, s.1));
}

fn check_geometry(win: &MainWindow, what: &str, fails: &mut Vec<String>) -> usize {
    let sz = win.window().size();
    let (w, h) = (sz.width as f32, sz.height as f32);
    let mut n = 0;
    let felt_l = win.get_felt_x();
    let felt_r = felt_l + win.get_felt_w();
    let (mid_top, mid_bot) = (win.get_mid_top(), win.get_mid_bot());
    for (side, hw, hx, hy, hh, lx, lw) in [
        ("west", win.get_west_hand_w(), win.get_west_hand_x(), win.get_west_hand_y(), win.get_west_h() * win.get_cs(), win.get_west_lx(), win.get_west_lw()),
        ("east", win.get_east_hand_w(), win.get_east_hand_x(), win.get_east_hand_y(), win.get_east_h() * win.get_cs(), win.get_east_lx(), win.get_east_lw()),
    ] {
        if hw <= 0.0 {
            continue;
        }
        n += 1;
        let ctx = format!("{what}: {side} dummy x {hx:.1}..{:.1} of {w}, y {hy:.1}..{:.1} of {h}, label {lx:.1}+{lw:.1}, felt {felt_l:.1}..{felt_r:.1}", hx + hw, hy + hh);
        check(hx >= 0.0 && hx + hw <= w, &format!("{ctx}: the card row lies inside the window"), fails);
        check(hy >= 0.0 && hy + hh <= h, &format!("{ctx}: the rows lie inside the window (vertical)"), fails);
        check(hy >= mid_top - 1.0 && hy + hh <= mid_bot + 1.0, &format!("{ctx}: the rows stay between the top and bottom hands"), fails);
        check(lx >= 0.0 && lx + lw <= w, &format!("{ctx}: the label lies inside the window"), fails);
        let (a, b) = if side == "west" { (hx + hw, lx) } else { (lx + lw, hx) };
        check(a <= b + 0.5, &format!("{ctx}: the label sits beside its hand, not over it"), fails);
        if side == "west" {
            check(lx + lw <= felt_l, &format!("{ctx}: the label is clear of the felt"), fails);
        } else {
            check(lx >= felt_r, &format!("{ctx}: the label is clear of the felt"), fails);
        }
    }
    for (side, x, wid) in [("north", win.get_north_px(), win.get_north_w() * win.get_cs()), ("south", win.get_south_px(), win.get_south_w() * win.get_cs())] {
        if wid > 0.0 {
            check(x >= -0.5 && x + wid <= w + 0.5, &format!("{what}: the {side} hand lies inside the window ({x:.1}..{:.1} of {w})", x + wid), fails);
        }
    }
    n
}

fn hand_of(split: &[(Suit, &[u8])]) -> Vec<Card> {
    split.iter().flat_map(|(s, rs)| rs.iter().map(move |r| Card::new(*s, *r))).collect()
}

fn main() {
    biq_ui::testenv::isolate();
    let mut fails = vec![];
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let adapter = headless::install(1060, 720);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let deck = Deck::default();
    let none = |_: Card| Mark::default();
    let shapes: Vec<(&str, Vec<Card>)> = vec![
        ("5-4-3-1", hand_of(&[(SPADES, &[0, 3, 5, 7, 9]), (HEARTS, &[1, 4, 8, 12]), (DIAMONDS, &[2, 6, 10]), (CLUBS, &[11])])),
        ("7-3-2-1", hand_of(&[(SPADES, &[0, 1, 2, 4, 6, 8, 10]), (HEARTS, &[3, 5, 7]), (DIAMONDS, &[9, 11]), (CLUBS, &[12])])),
        ("13-0-0-0", hand_of(&[(SPADES, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])])),
        ("1 card", hand_of(&[(CLUBS, &[12])])),
    ];
    let label_sets = [("E: Dummy (computer)", "W: Declarer (computer)"), ("E: Dummy (Gus the Great Bridge Player)", "W: Declarer (Dana von Oberammergau)")];
    let full = hand_of(&[(SPADES, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12])]);
    let mut sides_checked = 0usize;
    for (name, cards) in &shapes {
        for (el, wl) in label_sets {
            for size in SIZES {
                set_size(&adapter, &win, size);
                for (left, right, top) in [(true, false, false), (false, true, false), (true, true, false), (false, false, true)] {
                    let (rows, rw, rh) = view::rows_hand(&deck, cards, &none);
                    let (e, ew, eh, wv, ww, wh) = if right && left { let (a, b, c) = view::rows_hand(&deck, cards, &none); (rows.clone(), rw, rh, a, b, c) } else if right { (rows.clone(), rw, rh, vec![], 0.0, 0.0) } else if left { (vec![], 0.0, 0.0, rows.clone(), rw, rh) } else { (vec![], 0.0, 0.0, vec![], 0.0, 0.0) };
                    win.set_phase("play".into());
                    win.set_east(ModelRc::new(VecModel::from(e)));
                    win.set_west(ModelRc::new(VecModel::from(wv)));
                    win.set_east_w(ew);
                    win.set_west_w(ww);
                    win.set_east_h(eh);
                    win.set_west_h(wh);
                    win.set_east_label(el.into());
                    win.set_west_label(wl.into());
                    let (n, nw) = if top { view::row_hand(&deck, cards, &|_| false, None, &none) } else { (vec![], 0.0) };
                    win.set_north(ModelRc::new(VecModel::from(n)));
                    win.set_north_w(nw);
                    let (s, sw) = view::row_hand(&deck, &full, &|_| false, None, &none);
                    win.set_south(ModelRc::new(VecModel::from(s)));
                    win.set_south_w(sw);
                    let what = format!("{name} {}x{} labels {} left={left} right={right} top={top}", size.0, size.1, el.len());
                    sides_checked += check_geometry(&win, &what, &mut fails);
                    if let (Some(d), "5-4-3-1", true, 0, true) = (&shots, *name, true, label_sets.iter().position(|l| l.0 == el).unwrap(), (left ^ right) && (size == (1060, 720) || size == (1920, 1080))) {
                        let tag = format!("{}_{}x{}", if left { "dummy_left" } else { "dummy_right" }, size.0, size.1);
                        let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("rust_synth_{tag}.png")));
                    }
                }
            }
        }
    }
    for size in SIZES {
        set_size(&adapter, &win, size);
        for (a, b) in [(0usize, 1usize), (1, 2), (2, 3), (3, 0)] {
            let (ha, hb) = (&shapes[a].1, &shapes[b].1);
            let (n, nw) = view::row_hand(&deck, &full, &|_| false, None, &none);
            let (s, sw) = view::row_hand(&deck, &full, &|_| false, None, &none);
            let (e, ew, eh) = view::rows_hand(&deck, ha, &none);
            let (wv, ww, wh) = view::rows_hand(&deck, hb, &none);
            win.set_phase("done".into());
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
            win.set_east_label("E: Dummy (computer)".into());
            win.set_west_label("W: Declarer (computer)".into());
            sides_checked += check_geometry(&win, &format!("four hands {a}/{b} {}x{}", size.0, size.1), &mut fails);
        }
    }
    println!("synthetic part: {sides_checked} side hands checked at {} sizes; failures so far {}", SIZES.len(), fails.len());
    set_size(&adapter, &win, (1060, 720));
    win.set_east(ModelRc::new(VecModel::from(vec![])));
    win.set_west(ModelRc::new(VecModel::from(vec![])));
    win.set_east_w(0.0);
    win.set_west_w(0.0);
    win.set_north(ModelRc::new(VecModel::from(vec![])));
    win.set_north_w(0.0);
    win.set_phase("starting".into());

    let env = paths::find_env();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", std::env::temp_dir().join(format!("biq_test_log_{}", std::process::id())));
    }
    let ctl = Ctl::new(&win, env, 5);
    let mut live_sides = 0usize;
    for human in [SOUTH, WEST, NORTH, EAST] {
        let kind = |seat: Seat, idx: u8| if seat == human { format!(r#"{{"index":{idx},"kind":"here","device":"keyboard","screen":0}}"#) } else { format!(r#"{{"index":{idx},"kind":"ai"}}"#) };
        let plan = format!(r#"{{"game":"bridgeiq","mode":"local","seats":[{},{},{},{}]}}"#, kind(NORTH, 0), kind(EAST, 1), kind(SOUTH, 2), kind(WEST, 3));
        let p = plan_from_text(&plan);
        let sg = p.and_then(|p| biq_ui::seating::from_plan(&p));
        let Some(sg) = sg else {
            check(false, &format!("a plan seating the person at {} was read", seat_to_char(human)), &mut fails);
            continue;
        };
        ctl.set_seating(sg.seat, sg.partner_human);
        let adapter2 = adapter.clone();
        let win_w = win.as_weak();
        let fails_cell = Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let seen = Rc::new(std::cell::Cell::new(0usize));
        let hook: Rc<dyn Fn(Rc<std::cell::Cell<bool>>)> = {
            let fails_cell = fails_cell.clone();
            let seen = seen.clone();
            Rc::new(move |busy| {
                if let Some(win) = win_w.upgrade() {
                    let mut f = fails_cell.borrow_mut();
                    for size in [(1000u32, 700u32), (1060, 720), (1600, 900), (1920, 1080)] {
                        set_size(&adapter2, &win, size);
                        seen.set(seen.get() + check_geometry(&win, &format!("live, person at {}, mid-play {}x{}", seat_to_char(human), size.0, size.1), &mut f));
                    }
                    set_size(&adapter2, &win, (1060, 720));
                }
                busy.set(false);
            })
        };
        let r = headless::play_board_hooked(&win, &ctl, adapter.clone(), (1060, 720), None, Duration::from_secs(1500), false, Some(hook));
        check(!r.timed_out && r.finished, &format!("live, person at {}: the board was played to the score screen", seat_to_char(human)), &mut fails);
        fails.extend(fails_cell.borrow().iter().cloned());
        let mut f = vec![];
        for size in [(1000u32, 700u32), (1060, 720), (1600, 900), (1920, 1080)] {
            set_size(&adapter, &win, size);
            live_sides += check_geometry(&win, &format!("live, person at {}, board over {}x{}", seat_to_char(human), size.0, size.1), &mut f);
        }
        set_size(&adapter, &win, (1060, 720));
        fails.extend(f);
        live_sides += seen.get();
        println!("live, person at {}: dummy side hands checked so far {live_sides}", seat_to_char(human));
    }
    check(live_sides > 0, "the live boards showed at least one side hand", &mut fails);
    println!("{}", if fails.is_empty() { "SIDE DUMMY TEST PASSED" } else { "SIDE DUMMY TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
