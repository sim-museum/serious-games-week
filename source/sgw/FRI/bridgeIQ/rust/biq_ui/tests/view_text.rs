// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/walk.rs"]
mod walk;
use biq_core::game::{Game, Phase};
use biq_ui::{headless, pad, paths, rooms, viewtext, Ctl, MainWindow};
use iq_sgwplay::pads::SharedPads;
use slint::{ComponentHandle, Model, PhysicalSize};
use std::path::PathBuf;
use std::time::Instant;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn finish(fails: Vec<String>) -> ! {
    if fails.is_empty() {
        println!("view_text: all checks passed");
        biq_core::game::exit_clean(0);
    }
    println!("view_text: {} FAILED: {fails:?}", fails.len());
    biq_core::game::exit_clean(1);
}

fn key(win: &MainWindow, t: &str) {
    win.invoke_key(t.into(), false, false, false, false, false, false);
}

const TAG: &str = "test: North";

fn overlaps(a: &walk::El, b: &walk::El) -> bool {
    let same = (a.x - b.x).abs() < 0.01 && (a.y - b.y).abs() < 0.01 && (a.w - b.w).abs() < 0.01 && (a.h - b.h).abs() < 0.01;
    !same && a.x < b.right() - 0.5 && b.x < a.right() - 0.5 && a.y < b.bottom() - 0.5 && b.y < a.bottom() - 0.5
}

fn tag_free(win: &MainWindow, what: &str, fails: &mut Vec<String>) {
    let els = walk::elements(win);
    let Some(tag) = els.iter().find(|e| e.text == TAG && e.h > 0.0) else {
        check(false, &format!("{what}: the tag shows"), fails);
        return;
    };
    let (l, r) = (win.get_cmp_left(), win.get_cmp_right());
    let mine: Vec<String> = [l.title, l.head, l.systems, r.title, r.head, r.systems, "Compare: both rooms, the same deal".into(), "Text \u{2212}".into(), "Text +".into()].iter().map(|s| s.to_string()).collect();
    let hit: Vec<String> = els.iter().filter(|e| mine.contains(&e.text) && e.h > 0.0 && e.w > 0.0 && overlaps(e, tag)).map(|e| format!("{:?}", e.text.chars().take(40).collect::<String>())).collect();
    check(hit.is_empty(), &format!("{what}: the tag ({:.0},{:.0} {:.0}x{:.0}) covers no text {hit:?}", tag.x, tag.y, tag.w, tag.h), fails);
}

fn tag_free_rv(win: &MainWindow, what: &str, fails: &mut Vec<String>) {
    let els = walk::elements(win);
    let tag = els.iter().find(|e| e.text == TAG && e.h > 0.0);
    let bar = els.iter().find(|e| e.text == "Review (drag this bar to move it)" && e.h > 0.0);
    let ok = matches!((tag, bar), (Some(t), Some(b)) if !overlaps(t, b));
    check(ok, &format!("Review {what}: the tag ({:?}) is clear of the review's title ({:?})", tag.map(|t| (t.y, t.bottom())), bar.map(|b| (b.y, b.bottom()))), fails);
}

fn main() {
    biq_ui::testenv::isolate();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| biq_ui::testenv::real_home().join("sgw/out/bridge-textsize-1214"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_vt_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let cfg = PathBuf::from(std::env::var("XDG_CONFIG_HOME").unwrap_or_default()).join("sgw");
    let mut fails: Vec<String> = vec![];
    let size = (1402u32, 895u32);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let pads = SharedPads::new();
    pads.plug("p1", "Pad one");
    pad::set_source(Box::new(pads.clone()));
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    ctl.set_seating(biq_core::models::NORTH, true);
    ctl.start();
    let env = ctl.shared.lock().unwrap().env.clone().expect("env");
    let st = ctl.shared.lock().unwrap().settings.clone();
    st.apply_process();
    check((win.get_cmp_text() - 1.0).abs() < 1e-4 && (win.get_rv_text() - 1.0).abs() < 1e-4, "nothing kept: both screens start at the normal size", &mut fails);
    adapter.set_size(PhysicalSize::new(size.0, size.1));
    win.window().set_size(PhysicalSize::new(size.0, size.1));
    ctl.apply_font_scale(&win);

    let mut pairs = vec![];
    let play_pair = |n: i64| {
        let mut a = Game::new_board(&env, n).expect("board");
        a.play_all_computer(&env, &st).expect("open room");
        if a.phase != Phase::Done || a.board.tricks.len() != 13 {
            return None;
        }
        let open = rooms::run_of_game(&a, "open", &st);
        let mut b = Game::new_board(&env, n).expect("board");
        let _own = rooms::own_stream(&b.board);
        b.play_all_computer(&env, &st).expect("closed room");
        let closed = rooms::run_of_game(&b, "closed", &st);
        (closed.tricks.len() == 13).then_some((open, closed, a.board.dealer))
    };
    let show = || {
        ctl.show();
        win.set_ya_label(TAG.into());
        win.set_ya_colour(slint::Color::from_rgb_u8(0xff, 0x8c, 0x00));
    };
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    let open_cmp = |p: &(biq_ui::rooms::BoardRun, biq_ui::rooms::BoardRun, biq_core::models::Seat), step: usize| {
        let (open, closed, dealer) = p.clone();
        let mut s = ctl.shared.lock().unwrap();
        s.rooms.cmp = Some((open, Some(closed), dealer));
        s.rooms.compare = Some(step);
        s.rooms.compare_closed = None;
    };
    for n in [10i64, 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12] {
        let Some(p) = play_pair(n) else { continue };
        open_cmp(&p, 14);
        show();
        let e = win.get_cmp_left().errors.row_count().min(win.get_cmp_right().errors.row_count());
        println!("  board {n}: at least {e} cards in each error list");
        pairs.push(p);
        if e >= 2 {
            break;
        }
    }
    if pairs.is_empty() {
        check(false, "found a deal played out in both rooms", &mut fails);
        finish(fails);
    }
    let pair = pairs.pop().unwrap();

    open_cmp(&pair, 14);
    show();
    check(win.get_cmp_open(), "Compare is open", &mut fails);
    for (f, tag) in [(0.7f32, "small"), (1.0, "normal"), (1.3, "larger"), (2.0, "large")] {
        win.set_cmp_text(f);
        show();
        let els = walk::elements(&win);
        let head = els.iter().find(|e| e.text == open_head(&win) && e.h > 0.0);
        check(head.is_some_and(|h| (h.h - 20.0 * f).abs() < 1.0), &format!("Compare {tag}: the room's contract line is {:.1} px tall (20 x {f})", head.map_or(0.0, |h| h.h)), &mut fails);
        tag_free(&win, &format!("Compare {tag}"), &mut fails);
        let sum = win.get_cmp_summary().to_string();
        let first_btn = els.iter().filter(|e| e.text == "|< First").map(|e| e.y).fold(f32::MAX, f32::min);
        let sv = els.iter().find(|e| e.text == sum && e.h > 0.0);
        check(sv.is_some_and(|s| s.bottom() <= first_btn + 0.5 && s.y >= 0.0), &format!("Compare {tag}: the verdict ({:?}) lies above the buttons (top {first_btn:.0})", sv.map(|s| (s.y, s.bottom()))), &mut fails);
        let rows: Vec<&walk::El> = els.iter().filter(|e| e.id.ends_with("::et") && e.h > 0.0).collect();
        let bad = rows.iter().enumerate().any(|(i, a)| rows.iter().skip(i + 1).any(|b| overlaps(a, b)));
        check(!bad, &format!("Compare {tag}: {} error rows, none over another", rows.len()), &mut fails);
        shot(&format!("compare_{tag}_{}x{}.png", size.0, size.1));
    }
    win.set_cmp_text(1.0);

    key(&win, "+");
    check((win.get_cmp_text() - 1.15).abs() < 1e-4, &format!("+ makes Compare's text larger ({})", win.get_cmp_text()), &mut fails);
    key(&win, "-");
    key(&win, "-");
    check((win.get_cmp_text() - 0.9).abs() < 1e-4, &format!("- - makes it smaller ({})", win.get_cmp_text()), &mut fails);
    win.invoke_cmp_text_size(1);
    check((win.get_cmp_text() - 1.0).abs() < 1e-4, &format!("Text + steps up ({})", win.get_cmp_text()), &mut fails);
    for _ in 0..12 {
        win.invoke_cmp_text_size(1);
    }
    check((win.get_cmp_text() - 2.0).abs() < 1e-4, "the largest is 2.0", &mut fails);
    let saved = std::fs::read_to_string(cfg.join("text_size_bridge_compare")).unwrap_or_default();
    check(saved.trim() == "2.00", &format!("the size is kept in <config>/sgw/text_size_bridge_compare ({:?})", saved.trim()), &mut fails);
    win.set_cmp_text(1.0);
    viewtext::load_into(&win);
    check((win.get_cmp_text() - 2.0).abs() < 1e-4, "read back at the start", &mut fails);
    ctl.pad_attach("p1");
    show();
    let press = |name: &str| {
        pads.press("p1", name);
        ctl.pad_tick(Instant::now());
    };
    press("lt");
    press("lt");
    check((win.get_cmp_text() - 1.5).abs() < 1e-4, &format!("LT LT on the pad: smaller ({})", win.get_cmp_text()), &mut fails);
    press("rt");
    check((win.get_cmp_text() - 1.75).abs() < 1e-4, &format!("RT: larger ({})", win.get_cmp_text()), &mut fails);
    press("a");
    check(win.get_cmp_pos().starts_with("Card 52/52"), &format!("A: the end ({})", win.get_cmp_pos()), &mut fails);
    press("back");
    check(win.get_cmp_pos().starts_with("Card 0/52"), &format!("View: the start ({})", win.get_cmp_pos()), &mut fails);
    let k: Vec<String> = win.get_pad_keys().iter().chain(win.get_pad_keys2().iter()).map(|k| format!("{}  {}", k.key, k.text)).collect();
    check(k.iter().any(|t| t.contains("LT/RT") && t.contains("text")), &format!("the key bar names LT/RT: text ({k:?})"), &mut fails);
    press("b");
    check(!win.get_cmp_open(), "B closes Compare", &mut fails);

    ctl.new_deal();
    win.invoke_autoplay();
    {
        let t0 = Instant::now();
        let timer = slint::Timer::default();
        let c2 = ctl.clone();
        timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(30), move || {
            let ready = {
                let s = c2.shared.lock().unwrap();
                s.game.as_ref().is_some_and(|g| g.phase == Phase::Done) && s.after.steps.is_some()
            };
            if ready || t0.elapsed().as_secs() > 600 {
                let _ = slint::quit_event_loop();
            }
        });
        slint::run_event_loop().expect("event loop");
    }
    ctl.open_review(true);
    show();
    check(win.get_review_open(), "the Review is open", &mut fails);
    for (f, tag) in [(0.7f32, "small"), (1.0, "normal"), (2.0, "large")] {
        win.set_rv_text(f);
        show();
        let els = walk::elements(&win);
        let rows: Vec<&walk::El> = els.iter().filter(|e| e.id.ends_with("::rt") && e.h > 0.0 && !e.text.is_empty()).collect();
        if f == 1.0 {
            println!("  review row ids: {:?}", rows.iter().take(3).map(|e| (&e.id, &e.text, e.y, e.h)).collect::<Vec<_>>());
        }
        tag_free_rv(&win, tag, &mut fails);
        let bad = rows.iter().enumerate().any(|(i, a)| rows.iter().skip(i + 1).any(|b| overlaps(a, b)));
        check(!rows.is_empty() && !bad, &format!("Review {tag}: {} rows, none over another", rows.len()), &mut fails);
        shot(&format!("review_{tag}_{}x{}.png", size.0, size.1));
    }
    win.set_rv_text(1.0);
    key(&win, "+");
    check((win.get_rv_text() - 1.15).abs() < 1e-4, &format!("+ in the Review: larger ({})", win.get_rv_text()), &mut fails);
    press("rt");
    check((win.get_rv_text() - 1.3).abs() < 1e-4, &format!("RT in the Review: larger ({})", win.get_rv_text()), &mut fails);
    win.invoke_rv_text_size(-1);
    check((win.get_rv_text() - 1.15).abs() < 1e-4, "Text - in the Review: smaller", &mut fails);
    let saved = std::fs::read_to_string(cfg.join("text_size_bridge_review")).unwrap_or_default();
    check(saved.trim() == "1.15", &format!("kept in <config>/sgw/text_size_bridge_review ({:?})", saved.trim()), &mut fails);
    finish(fails);
}

fn open_head(win: &MainWindow) -> String {
    win.get_cmp_left().head.to_string()
}
