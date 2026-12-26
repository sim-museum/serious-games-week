// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;
use std::time::{Duration, Instant};

use go::sgf::{Colour, Tree};
use go_ui::engine;
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, LogicalSize, SharedString};

struct Rnd(u64);
impl Rnd {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn chance(&mut self, pct: u64) -> bool {
        self.next() % 100 < pct
    }
}

fn env_n(name: &str, default: usize) -> usize {
    std::env::var(name).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(default)
}

fn scratch(tag: &str) -> PathBuf {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    let d = base.join(format!("go_soak_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn key(win: &go_ui::MainWindow, text: impl Into<SharedString>) {
    let t: SharedString = text.into();
    win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
}

fn special(win: &go_ui::MainWindow, k: Key) {
    key(win, char::from(k).to_string());
}

fn pid_alive(pid: u32) -> bool {
    std::path::Path::new(&format!("/proc/{pid}")).exists()
}

type Rig = (go_ui::MainWindow, std::rc::Rc<std::cell::RefCell<go_ui::App>>);

fn save_through_browser(win: &go_ui::MainWindow, name: &str) {
    use slint::Model;
    win.invoke_menu_activated(go_ui::C_SAVE as i32);
    assert!(win.get_fb_open(), "Save SGF did not open the browser");
    for c in name.chars() {
        key(win, c.to_string());
    }
    special(win, Key::Return);
    if win.get_fb_open() && !win.get_fb_data().confirm.is_empty() {
        special(win, Key::Return);
    }
    assert!(!win.get_fb_open(), "the browser stayed open after Save: {}", win.get_fb_data().error);
    let _ = win.get_fb_data().rows.row_count();
}

fn load_through_browser(win: &go_ui::MainWindow, name: &str) {
    use slint::Model;
    win.invoke_menu_activated(go_ui::C_LOAD as i32);
    assert!(win.get_fb_open(), "Load SGF did not open the browser");
    let rows: Vec<String> = win.get_fb_data().rows.iter().map(|r| r.name.to_string()).collect();
    let i = rows.iter().position(|r| r == name).unwrap_or_else(|| panic!("{name} not listed in {rows:?} at {}", win.get_fb_data().path));
    for _ in 0..=i {
        special(win, Key::DownArrow);
    }
    special(win, Key::Return);
    assert!(!win.get_fb_open(), "Load did not close the browser: {}", win.get_fb_data().error);
    assert_eq!(win.get_dialog(), 0, "{}", win.get_fb_data().error);
}

fn pump_until(rig: &Rig, secs: u64, what: &str, mut cond: impl FnMut(&go_ui::App) -> bool) {
    let t0 = Instant::now();
    loop {
        go_ui::tick(&rig.0, &rig.1);
        {
            let a = rig.1.borrow();
            if cond(&a) {
                return;
            }
            assert!(!a.status.starts_with("AI move failed"), "{}", a.status);
            assert!(t0.elapsed() < Duration::from_secs(secs), "timed out after {secs} s waiting for {what}; status: {}; thinking {}; next {:?}", a.status, a.ai_thinking(), a.next_player());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn random_move(a: &mut go_ui::App, r: &mut Rnd) -> bool {
    for _ in 0..40 {
        let (x, y) = (r.below(9) as i32, r.below(9) as i32);
        let before = a.game.tree.nodes.len();
        if a.play_at(x, y) {
            assert!(a.game.tree.nodes.len() >= before, "a move removed nodes");
            return true;
        }
    }
    false
}

#[test]
#[ignore]
fn soak_go() {
    hermetic_home();
    unsafe {
        std::env::set_var("GO_KATAGO_BUILD", "cpu");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("SGW_OFF", "1");
    }
    let root = scratch("all");
    unsafe {
        std::env::set_var("GO_DATA_DIR", &root);
    }
    if let Err(e) = engine::discover(false) {
        eprintln!("SKIP soak_go: {e}");
        return;
    }
    i_slint_backend_testing::init_no_event_loop();
    let games = env_n("SOAK_GAMES", 2);
    let (win, st) = go_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.use_py_config = false;
        a.cfg.path = None;
        a.visits = 12;
        a.sgf_dir = Some(root.display().to_string());
    }
    let rig: Rig = (win, st);
    let mut r = Rnd(0x9E3779B97F4A7C15);
    let t0 = Instant::now();
    let (mut ended, mut undos, mut branches, mut navs) = (0, 0, 0, 0);
    let mut pid = None;
    for g in 0..games {
        let ai_black = g % 4 == 3;
        let ai = if ai_black { Colour::B } else { Colour::W };
        {
            let mut a = rig.1.borrow_mut();
            a.new_game(9, "7", 0, "japanese").unwrap();
            a.set_player(ai, true, false, Some("ai:default"));
            a.set_player(ai.opponent(), false, false, None);
            pid = a.analyzer.as_ref().and_then(|an| an.pid).or(pid);
        }
        go_ui::refresh(&rig.0, &rig.1);
        let max_depth = (40 + r.below(60)) as i32;
        let mut passes_after_cap = 0;
        let mut idle_ai_turn = 0;
        let mut finished = false;
        for step in 0..1200 {
            let wait = Instant::now();
            loop {
                go_ui::tick(&rig.0, &rig.1);
                let a = rig.1.borrow();
                if a.end_result().is_some() {
                    finished = true;
                    break;
                }
                if !a.ai_thinking() && !a.player(a.next_player()).ai {
                    break;
                }
                assert!(!a.status.starts_with("AI move failed"), "game {g} step {step}: {}", a.status);
                if !a.ai_thinking() && a.player(a.next_player()).ai {
                    let parked = !a.game.tree.node(a.game.current).children.is_empty();
                    assert!(parked || rig.0.get_dialog() == 0, "game {g} step {step}: AI's turn at the end of a line and no job; status {}", a.status);
                    drop(a);
                    idle_ai_turn += 1;
                    assert!(idle_ai_turn < 200, "game {g} step {step}: stuck on the AI's turn");
                    let mut a = rig.1.borrow_mut();
                    a.nav(2);
                    a.maybe_start_ai();
                    continue;
                }
                assert!(wait.elapsed() < Duration::from_secs(120), "game {g} step {step}: no AI reply after 120 s; status {}", a.status);
                drop(a);
                std::thread::sleep(Duration::from_millis(20));
            }
            if finished {
                break;
            }
            let mut a = rig.1.borrow_mut();
            let depth = a.game.tree.depth(a.game.current).unwrap();
            let before_cur = a.game.current;
            if depth >= max_depth {
                passes_after_cap += 1;
                a.pass();
                if passes_after_cap > 12 {
                    break;
                }
                continue;
            }
            match r.below(100) {
                0..=5 => {
                    a.pass();
                }
                6..=11 if depth > 4 => {
                    a.undo();
                    undos += 1;
                    assert!(a.game.tree.depth(a.game.current).unwrap() < depth, "game {g}: undo did not go back");
                }
                12..=16 if depth > 4 => {
                    a.undo();
                    undos += 1;
                    if random_move(&mut a, &mut r) {
                        branches += 1;
                    }
                }
                17..=20 if depth > 6 => {
                    let t = &a.game.tree;
                    let nodes: Vec<usize> = t.nodes_in_tree();
                    let n = nodes[r.below(nodes.len())];
                    a.goto(n);
                    navs += 1;
                    assert_eq!(a.game.current, n);
                }
                21..=24 if depth > 3 => {
                    let d = [-1, -5, 1, -4, -6, -2, 2][r.below(7)];
                    a.nav(d);
                    navs += 1;
                }
                _ => {
                    if !random_move(&mut a, &mut r) {
                        a.pass();
                    }
                }
            }
            let _ = before_cur;
            let t = &a.game.tree;
            let mut n = a.game.current;
            let mut hops = 0;
            while let Some(p) = t.node(n).parent {
                assert!(t.node(p).children.contains(&n), "game {g}: node {n} is not a child of its parent {p}");
                n = p;
                hops += 1;
                assert!(hops < 5000);
            }
            assert_eq!(n, Tree::ROOT);
            if step % 10 == 0 {
                drop(a);
                go_ui::refresh(&rig.0, &rig.1);
            }
        }
        if finished {
            ended += 1;
        }
        {
            let mut a = rig.1.borrow_mut();
            a.cancel_ai();
            a.open_form(go_ui::forms::FormId::Report);
        }
        go_ui::refresh(&rig.0, &rig.1);
        rig.0.invoke_form_button(0);
        let sgf1 = rig.1.borrow_mut().save_sgf_text().expect("SGF text");
        let name = format!("g{g}.sgf");
        save_through_browser(&rig.0, &name);
        let on_disk = std::fs::read_to_string(root.join(&name)).expect("the SGF file");
        assert!(on_disk.starts_with("(;"), "game {g}: {on_disk:.40}");
        let nodes = rig.1.borrow().game.tree.nodes_in_tree().len();
        load_through_browser(&rig.0, &name);
        let nodes2 = rig.1.borrow().game.tree.nodes_in_tree().len();
        assert_eq!(nodes, nodes2, "game {g}: the node count changed over the SGF round trip");
        let sgf2 = rig.1.borrow_mut().save_sgf_text().expect("SGF text");
        let strip = |t: &str| {
            let mut out = String::new();
            let mut rest = t;
            while let Some(i) = rest.find("P") {
                let (head, tail) = rest.split_at(i);
                out.push_str(head);
                if (tail.starts_with("PB[") || tail.starts_with("PW[")) && tail.find(']').is_some() {
                    rest = &tail[tail.find(']').unwrap() + 1..];
                } else {
                    out.push('P');
                    rest = &tail[1..];
                }
            }
            out + rest
        };
        assert_eq!(strip(&sgf1), strip(&sgf2), "game {g}: the SGF changed over save + load + save");
        {
            let mut a = rig.1.borrow_mut();
            a.nav(-2);
            a.nav(2);
        }
        go_ui::refresh(&rig.0, &rig.1);
        eprintln!("soak go: game {}/{games} done (finished {finished}, {nodes} nodes) {:?}", g + 1, t0.elapsed());
    }
    rig.1.borrow_mut().shutdown();
    if let Some(p) = pid {
        let t = Instant::now();
        while pid_alive(p) && t.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(!pid_alive(p), "KataGo process {p} is still alive");
    }
    eprintln!("soak go: {games} games, {ended} ended by two passes, {undos} undos, {branches} variations, {navs} navigations in {:?}", t0.elapsed());
    let _ = std::fs::remove_dir_all(&root);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
