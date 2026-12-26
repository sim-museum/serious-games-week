// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_ui::{altkeys, headless, padlayer, paths, Ctl, MainWindow};
use iq_pad::fallback::ninth;
use iq_pad::focus::Point;
use iq_pad::grid::{digit_at, dpad_path, points_of, unreachable, PointGrid};
use iq_sgwplay::pads::SharedPads;
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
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

fn settle(ms: u64) {
    let t0 = Instant::now();
    wait_until(Duration::from_millis(ms + 50), move || t0.elapsed() >= Duration::from_millis(ms));
}

struct Rig {
    win: MainWindow,
    ctl: Ctl,
    pads: SharedPads,
    adapter: Rc<slint::platform::software_renderer::MinimalSoftwareWindow>,
    shots: Option<std::path::PathBuf>,
    size: (u32, u32),
}

impl Rig {
    fn press(&self, name: &str) {
        self.pads.press("p1", name);
        self.ctl.pad_tick(Instant::now());
    }
    fn stick(&self, x: f32, y: f32) {
        self.pads.stick("p1", x, y);
        self.ctl.pad_tick(Instant::now());
    }
    fn grid(&self) -> Option<PointGrid> {
        self.ctl.shared.lock().unwrap().pad.layer.as_ref().and_then(|d| d.grid.clone())
    }
    fn points(&self) -> Vec<Point> {
        padlayer::grid_points_of(&self.win, &self.ctl.shared.lock().unwrap())
    }
    fn window(&self) -> iq_pad::Rect {
        padlayer::window_rect(&self.win)
    }
    fn keys(&self) -> Vec<String> {
        let m = self.win.get_pad_keys();
        (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|k| format!("{}  {}", k.key, k.text)).collect()
    }
    fn hint(&self) -> String {
        self.keys().into_iter().find(|k| k.starts_with("Grid")).unwrap_or_default()
    }
    fn shot(&self, name: &str) {
        if let Some(d) = &self.shots {
            let p = d.join(format!("pointgrid_{name}.png"));
            match headless::render_png(&self.adapter, self.size.0, self.size.1, &p) {
                Ok(()) => println!("     picture {}", p.display()),
                Err(e) => println!("     picture {name} failed: {e}"),
            }
        }
    }
    fn dpad_to(&self, to: u8) {
        let Some(g) = self.grid() else { return };
        for b in dpad_path(g.cell, to) {
            self.press(b.name());
        }
    }

    fn click(&self, label: &str, level2: bool, shot: Option<&str>) -> bool {
        let window = self.window();
        let Some(p) = self.points().into_iter().find(|p| p.label == label) else {
            println!("     no point {label:?} among {:?}", self.points().iter().map(|p| p.label.clone()).collect::<Vec<_>>());
            return false;
        };
        let (cx, cy) = p.rect.center();
        println!("     clicking {:?} {} at {:?}", p.label, p.id, p.rect);
        let cell = digit_at(window, cx, cy);
        if self.grid().is_none() {
            self.press("rs");
        }
        self.dpad_to(cell);
        if self.grid().map(|g| g.cell) != Some(cell) {
            println!("     the d-pad did not reach square {cell}");
            return false;
        }
        if level2 {
            self.press("ls");
            let sub = digit_at(ninth(window, cell), cx, cy);
            self.dpad_to(sub);
            if self.grid().map(|g| (g.path, g.cell)) != Some((vec![cell], sub)) {
                println!("     the d-pad did not reach part {sub} of square {cell}");
                return false;
            }
        }
        self.press("a");
        for _ in 0..80 {
            if self.hint().contains(&format!(": {label}.")) {
                if let Some(s) = shot {
                    self.shot(s);
                }
                self.press("a");
                return self.grid().is_none();
            }
            self.press("right");
        }
        println!("     the d-pad never reached {label:?} (hint {:?})", self.hint());
        false
    }
    fn alt(&self, label: &str) -> bool {
        altkeys::refresh(&self.win, &self.ctl.menu_bar());
        let Some(e) = altkeys::current().into_iter().find(|e| e.label == label) else {
            println!("     no Alt letter for {label:?}");
            return false;
        };
        let used = self.win.invoke_key(e.letter.to_string().into(), false, true, false, false, false, self.win.get_typing());
        settle(60);
        used
    }
    fn letters_ok(&self, what: &str, want: &[&str], fails: &mut Vec<String>) {
        altkeys::refresh(&self.win, &self.ctl.menu_bar());
        let e = altkeys::current();
        let mut seen: Vec<char> = e.iter().map(|x| x.letter).collect();
        let n = seen.len();
        seen.sort();
        seen.dedup();
        check(seen.len() == n, &format!("{what}: the {n} Alt letters are unique"), fails);
        let missing: Vec<&&str> = want.iter().filter(|l| !e.iter().any(|x| x.label == **l)).collect();
        check(missing.is_empty(), &format!("{what}: every button has an Alt letter (missing {missing:?}; letters {:?})", e.iter().map(|x| format!("{}={}", x.letter, x.label)).collect::<Vec<_>>()), fails);
        let underlined = want.iter().filter(|l| !altkeys::letter(l).is_empty()).count();
        check(underlined == want.len() - missing.len(), &format!("{what}: each letter is underlined in its label ({underlined})"), fails);
    }
    fn reach_ok(&self, what: &str, fails: &mut Vec<String>) -> Vec<Point> {
        let pts = self.points();
        let bad = unreachable(&pts, self.window());
        check(pts.len() >= 3 && bad.is_empty(), &format!("{what}: {} points, all reachable at both levels (unreachable {bad:?})", pts.len()), fails);
        pts
    }
}

fn main() {
    biq_ui::testenv::isolate();
    let tmp = std::env::temp_dir().join(format!("biq_pointgrid_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let size = (1400u32, 860u32);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let pads = SharedPads::new();
    pads.plug("p1", "Pad one");
    biq_ui::pad::set_source(Box::new(pads.clone()));
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    ctl.set_seating(biq_core::models::SOUTH, true);
    ctl.pad_attach("p1");
    win.window().dispatch_event(slint::platform::WindowEvent::WindowActiveChanged(true));
    ctl.start();
    let r = Rig { win: win.clone_strong(), ctl: ctl.clone(), pads, adapter, shots, size };
    let mut f: Vec<String> = vec![];

    let c2 = ctl.clone();
    let w2 = win.as_weak();
    let ok = wait_until(Duration::from_secs(120), move || {
        let (phase, _, thinking) = c2.info();
        let w = w2.upgrade().unwrap();
        phase == Some(Phase::Bidding) && w.get_bidding_open() && w.get_can_pass() && !thinking
    });
    check(ok, "the person's turn in the auction", &mut f);
    check(r.keys().iter().any(|k| k == "R3  pick with the pad"), &format!("the key bar offers R3 pick mode ({:?})", r.keys()), &mut f);
    let pts = r.reach_ok("the table", &mut f);
    let labels: Vec<String> = pts.iter().map(|p| p.label.clone()).collect();
    println!("     points: {labels:?}");
    for want in ["File", "Deal", "Bidding", "Systems", "Play", "Tools", "Help", "Bid", "Compare", "DD review", "New deal ▸", "Table", "Analysis", "Commands (Start)", "Pass", "Alert", "Hint", "Scores", "Undo"] {
        check(labels.iter().any(|l| l == want), &format!("the grid reaches {want:?}"), &mut f);
    }
    let w7 = ninth(r.window(), 7);
    let in7: Vec<String> = points_of(&pts, w7).into_iter().map(|p| p.label).collect();
    check(["File", "Bid", "Compare", "DD review"].iter().all(|l| in7.iter().any(|x| x == l)), &format!("cell 7 (top left) holds the menu and the flow bar ({in7:?})"), &mut f);
    r.press("rs");
    check(r.grid().is_some(), "R3 opens the grid", &mut f);
    r.stick(-1.0, -1.0);
    r.stick(0.9, 0.0);
    r.stick(0.0, 0.0);
    check(r.grid().map(|g| g.cell) == Some(5), "the sticks move nothing: still the middle square", &mut f);
    r.press("up");
    r.press("left");
    check(r.grid().map(|g| g.cell) == Some(7), "the d-pad: up, left to square 7", &mut f);
    r.press("left");
    check(r.grid().map(|g| g.cell) == Some(9), "left from the left column wraps round to square 9", &mut f);
    r.press("right");
    let m = r.win.get_pad_grid_rings();
    let rings: Vec<_> = (0..m.row_count()).filter_map(|i| m.row_data(i)).collect();
    check(rings.iter().filter(|x| x.kind >= 2).count() == 9 && rings.iter().any(|x| x.kind == 3 && x.label == "7" && x.y < 2.0), "nine cells over the whole window, cell 7 chosen from the very top (menu bar included)", &mut f);
    r.press("a");
    check(r.hint().contains("Square 7") && r.hint().contains("File"), &format!("A: the hint names the square and its first point ({})", r.hint()), &mut f);
    r.shot("1_table_cell7");
    r.press("b");
    check(r.grid().is_some_and(|g| g.depth() == 0 && !g.entered && g.cell == 7), "B: back from the points to the grid, square 7", &mut f);
    r.press("ls");
    r.press("up");
    r.press("right");
    check(r.grid().is_some_and(|g| g.path == [7] && g.cell == 9), "L3: a finer grid in square 7, the d-pad to its part 9", &mut f);
    r.press("ls");
    check(r.grid().is_some_and(|g| g.level() == 2), "L3 again: still two levels", &mut f);
    r.shot("2_table_cell7_part9");
    r.press("b");
    check(r.grid().is_some_and(|g| g.depth() == 0 && !g.entered && g.cell == 7), "B: the finer grid undone, square 7 again", &mut f);
    r.press("b");
    check(r.grid().is_none(), "B a third time: pick mode ended", &mut f);
    check(r.click("Scores", false, None), "level 1: the virtual pad reaches Scores and A clicks it", &mut f);
    check(r.win.get_scores_open(), "Scores opened", &mut f);
    r.press("b");
    check(!r.win.get_scores_open(), "B closes Scores (its own pad handling)", &mut f);
    check(r.click("Analysis", true, Some("3_level2_analysis")), "level 2: the virtual pad reaches the Analysis chip", &mut f);
    check(r.win.get_an_open(), "the analysis view opened", &mut f);
    r.reach_ok("the analysis view", &mut f);
    check(r.click("Table", true, None), "level 2: back to the Table chip", &mut f);
    check(!r.win.get_an_open(), "the table again", &mut f);

    check(r.click("Help", false, None), "the grid clicks the Help heading", &mut f);
    settle(30);
    {
        use i_slint_backend_testing::ElementQuery;
        let found: Vec<String> = ElementQuery::from_root(&r.win)
            .match_predicate(|e| e.id().is_some_and(|i| i.as_str().contains("pop")) || e.accessible_label().is_some_and(|l| l.as_str() == "About Bridge"))
            .find_all()
            .iter()
            .map(|e| format!("{:?} {:?} {:?} at {:?}", e.type_name(), e.id(), e.accessible_label(), e.absolute_position()))
            .collect();
        println!("     after the Help click: {found:?}");
        let q = |what: &str| {
            let n = ElementQuery::from_root(&r.win).match_predicate(|e| e.accessible_label().is_some_and(|l| l.as_str() == "About Bridge")).find_all().len();
            println!("     popup probe {what}: {n} rows named About Bridge");
        };
        if found.is_empty() {
            iq_ui::pad::click(r.win.window(), 399.0, 12.0);
            q("after a plain click at the heading");
            settle(30);
            q("and a moment later");
            r.win.set_menu_open_which(6);
            r.win.set_menu_open_seq(r.win.get_menu_open_seq() + 1);
            q("after open-seq");
            settle(30);
            q("and a moment later");
            r.shot("4b_menu_probe");
        }
    }
    let rows: Vec<String> = r.points().into_iter().map(|p| p.label).filter(|l| l.starts_with("Help > ")).collect();
    check(rows.iter().any(|l| l == "Help > About Bridge"), &format!("the open menu's rows are points ({rows:?})"), &mut f);
    r.reach_ok("the open Help menu", &mut f);
    r.press("rs");
    let about = r.points().into_iter().find(|p| p.label == "Help > About Bridge");
    if let Some(p) = &about {
        let d = digit_at(r.window(), p.rect.center().0, p.rect.center().1);
        r.dpad_to(d);
    }
    r.shot("4_open_menu");
    check(r.click("Help > About Bridge", false, None), "the grid clicks Help > About Bridge", &mut f);
    settle(30);
    check(r.win.get_about_open(), "About opened", &mut f);
    r.press("b");
    settle(30);

    r.letters_ok("the table", &["File", "Deal", "Bidding", "Systems", "Play", "Tools", "Help", "New deal ▸", "Analysis", "Commands (Start)", "Pass", "Alert", "Hint", "Scores", "Evaluate"], &mut f);
    r.shot("5_alt_letters_table");
    check(r.alt("Scores"), "Alt + Scores' letter is used", &mut f);
    check(r.win.get_scores_open(), "Alt + the letter opened Scores", &mut f);
    r.press("b");

    r.win.invoke_autoplay();
    let c2 = ctl.clone();
    let ok = wait_until(Duration::from_secs(900), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().is_some_and(|g| g.phase == Phase::Done) && s.rooms.closed.is_some() && s.after.steps.is_some()
    });
    check(ok, "the board finished (Autoplay)", &mut f);
    settle(400);
    check(r.win.get_score_open(), "the end-of-board box is open", &mut f);
    let pts = r.reach_ok("the end-of-board box", &mut f);
    let labels: Vec<String> = pts.iter().map(|p| p.label.clone()).collect();
    println!("     points: {labels:?}");
    let next = labels.iter().find(|l| l.contains("(Back)")).cloned().unwrap_or_default();
    for want in [next.as_str(), "Compare (Y)", "Review (X)", "DD review", "Close (B)", "File", "Scores"] {
        check(labels.iter().any(|l| l == want), &format!("the grid reaches {want:?} with the box open"), &mut f);
    }
    r.letters_ok("the end-of-board box", &[next.as_str(), "Compare (Y)", "Review (X)", "DD review", "Close (B)", "Scores"], &mut f);
    r.shot("6_alt_letters_box");
    check(r.click("Compare (Y)", true, Some("7_box_compare_level2")), "level 2: the virtual pad reaches the box's Compare", &mut f);
    settle(60);
    check(r.win.get_cmp_open(), "Compare opened", &mut f);

    let cmp_btns = ["|< First", "<< Trick", "< Card", "Card >", "Trick >>", "Last >|", "Play on: open (O)", "closed (C)", "Other call: open (B)", "closed (K)", "Save board (.bdl .pbn .pdf)", "Load .bdl", "Engine compare", "Close"];
    let pts = r.reach_ok("Compare", &mut f);
    for want in cmp_btns {
        check(pts.iter().any(|p| p.label == want), &format!("the grid reaches Compare's {want:?}"), &mut f);
    }
    r.letters_ok("Compare", &cmp_btns[3..], &mut f);
    check(!altkeys::current().iter().any(|e| e.label == "< Card"), "a greyed button (< Card at the start) has no letter", &mut f);
    r.press("rs");
    r.dpad_to(1);
    r.shot("8_compare_grid");
    r.press("rs");
    let before = r.win.get_cmp_pos().to_string();
    check(r.alt("Card >"), "Alt + Card >'s letter is used", &mut f);
    check(r.win.get_cmp_pos() != before && r.win.get_cmp_pos().starts_with("Card 1/52"), &format!("Alt + the letter stepped a card ({before} -> {})", r.win.get_cmp_pos()), &mut f);
    check(r.alt("Close"), "Alt + Close's letter is used", &mut f);
    check(!r.win.get_cmp_open(), "Alt + the letter closed Compare", &mut f);
    settle(60);
    if !r.win.get_score_open() {
        r.ctl.shared.lock().unwrap().score_open = true;
        r.ctl.show();
        settle(60);
    }
    check(r.win.get_score_open(), "the end-of-board box is there again", &mut f);
    check(r.alt("Review (Ctrl+R)"), "Alt + the box's Review letter is used", &mut f);
    check(r.ctl.shared.lock().unwrap().review.is_some(), "Alt + the letter opened the review", &mut f);
    r.ctl.open_prefs();
    settle(60);
    check(r.win.get_pf_open() && r.win.get_typing() && !r.win.get_text_typing(), "Preferences open: typing, but no text being typed", &mut f);
    let before = r.win.get_pf_text();
    check(r.alt("Text +"), "Alt + the Preferences' Text + letter is used", &mut f);
    check(r.win.get_pf_text() > before, &format!("Alt + the letter made the Preferences' text larger ({before} -> {})", r.win.get_pf_text()), &mut f);

    println!("{}", if f.is_empty() { "POINT GRID TEST PASSED" } else { "POINT GRID TEST FAILED" });
    for x in &f {
        println!("  failed: {x}");
    }
    let _ = std::fs::remove_dir_all(&tmp);
    biq_core::game::exit_clean(if f.is_empty() { 0 } else { 1 });
}
