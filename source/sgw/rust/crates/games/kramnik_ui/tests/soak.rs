// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;
use std::time::{Duration, Instant};

use kramnik::personalities::EngineKind;
use kramnik::uci_engine::EngineEnv;
use kramnik::{Color, Mode, Over};
use kramnik_ui::play::{find_root, Confirm};
use kramnik_ui::App;
use slint::{ComponentHandle, LogicalSize};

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
    let d = base.join(format!("kramnik_soak_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn new_app(dir: &std::path::Path, engines: bool) -> App {
    let mut a = App::new();
    a.set_data_dir(dir);
    a.book_mem_path = Some(dir.join("book_mem.json"));
    if engines {
        a.configure_engines(EngineEnv::new(find_root()));
    }
    a
}

fn weakest_fsf(a: &App) -> usize {
    a.people.iter().enumerate().filter(|(_, p)| matches!(p.engine, EngineKind::Fsf)).min_by_key(|(_, p)| p.rating).map(|(i, _)| i).expect("a Fairy-Stockfish personality")
}

fn assert_history_legal(a: &App, tag: &str) {
    for (i, h) in a.game.history.iter().enumerate() {
        let legal = kramnik::legal_moves(&h.board, h.turn, h.ep);
        assert!(legal.iter().any(|m| m.frm == h.m.frm && m.to == h.m.to && m.promo == h.m.promo), "{tag}: ply {} ({}) is not legal", i + 1, h.san);
    }
}

fn assert_legal_result(a: &App, tag: &str) {
    let g = &a.game;
    let over = g.over.as_ref().unwrap_or_else(|| panic!("{tag}: no result"));
    match over {
        Over::Mate { winner } => {
            assert!(g.legal().is_empty() && g.in_check(), "{tag}: mate claimed but the side to move has moves or is not in check");
            assert_eq!(*winner, g.turn.opp(), "{tag}: mate winner is the side to move");
        }
        Over::Stalemate => assert!(g.legal().is_empty() && !g.in_check(), "{tag}: stalemate claimed in a live position"),
        Over::Draw { reason } => assert!(!reason.is_empty(), "{tag}: empty draw reason"),
        Over::Resign { .. } | Over::Time { .. } => {}
    }
    assert!(!g.result_str().is_empty() && g.result_str() != "*", "{tag}: result string {:?}", g.result_str());
}

fn hotseat(a: &mut App, r: &mut Rnd, tag: &str, win: Option<&kramnik_ui::MainWindow>, st: Option<&std::rc::Rc<std::cell::RefCell<App>>>) -> usize {
    a.mode_sel = 1;
    a.start_fresh();
    assert_eq!(a.game.mode, Mode::Human);
    let (mut undos, mut plies_played) = (0, 0usize);
    let limit = 2500;
    while a.game.over.is_none() {
        plies_played += 1;
        assert!(plies_played < limit, "{tag}: no result after {limit} plies; last SANs {:?}", a.game.history.iter().rev().take(6).map(|h| h.san.clone()).collect::<Vec<_>>());
        let legal = a.game.legal();
        assert!(!legal.is_empty(), "{tag}: no legal move and no result (ply {})", a.game.history.len());
        if r.chance(2) && !a.game.history.is_empty() {
            let n = a.game.history.len();
            a.undo();
            assert!(a.game.history.len() < n, "{tag}: take-back did not take back");
            assert!(a.game.over.is_none());
            undos += 1;
            continue;
        }
        if r.chance(1) {
            a.offer_draw();
            if a.offer.is_some() {
                if r.chance(50) {
                    a.accept_draw();
                    assert!(matches!(a.game.over, Some(Over::Draw { .. })));
                    break;
                }
                a.decline_draw();
            }
        }
        let m = legal[r.below(legal.len())];
        let n = a.game.history.len();
        a.play(m);
        assert_eq!(a.game.history.len(), n + 1, "{tag}: a legal move was not played");
        if let (Some(w), Some(s)) = (win, st) {
            if n % 40 == 0 {
                kramnik_ui::pump_ui(w, s);
            }
        }
    }
    assert_legal_result(a, tag);
    assert_history_legal(a, tag);
    let n = a.game.history.len();
    if n > 2 {
        a.nav(-2);
        assert_eq!(a.review, Some(0));
        a.nav(1);
        a.nav(2);
        assert!(a.review.is_none());
    }
    let pgn = a.save_pgn_text();
    let mut b = App::new();
    b.set_data_dir(&scratch("pgn"));
    let bad = b.load_pgn_text(&pgn);
    assert!(bad.is_none(), "{tag}: PGN round trip rejected a move: {bad:?}");
    let sans = |x: &App| x.game.history.iter().map(|h| h.san.clone()).collect::<Vec<_>>();
    if matches!(a.game.over, Some(Over::Resign { .. }) | Some(Over::Time { .. })) {
    }
    assert_eq!(sans(a), sans(&b), "{tag}: PGN round trip changed the moves");
    assert_eq!(a.game.current_fen(), b.game.current_fen(), "{tag}: PGN round trip changed the position");
    undos + n
}

fn vs_computer(a: &mut App, r: &mut Rnd, tag: &str, human_black: bool, max_moves: usize, tick_clock: bool) -> usize {
    a.mode_sel = 0;
    a.side_sel = usize::from(human_black);
    a.opp = weakest_fsf(a);
    a.preset = if human_black { 0 } else { 1 };
    a.start_fresh();
    if !human_black {
        a.clock.restore([6000.0, 6000.0], [0, 0]);
    }
    assert!(a.engine.is_some() || a.thinking, "{tag}: no engine process");
    let mut my_moves = 0;
    let mut last_progress = (a.game.history.len(), Instant::now());
    let mut undone = false;
    while a.game.over.is_none() {
        a.pump();
        if tick_clock {
            a.tick();
        }
        if a.game.history.len() != last_progress.0 {
            last_progress = (a.game.history.len(), Instant::now());
        }
        assert!(last_progress.1.elapsed() < Duration::from_secs(90), "{tag}: no progress for 90 s: ply {}, thinking {}, engine {} out {} wait {}, to move {:?}, over {:?}, confirm {}", a.game.history.len(), a.thinking, a.engine.is_some(), a.engine_out, a.wait_engine, a.game.turn, a.game.over, a.confirm.is_some());
        if a.confirm.is_some() {
            a.answer(r.below(2));
            continue;
        }
        if a.thinking || !a.game.local_to_move() {
            std::thread::sleep(Duration::from_millis(10));
            continue;
        }
        if my_moves >= max_moves {
            a.resign();
            break;
        }
        if !undone && my_moves == 6 && r.chance(40) {
            undone = true;
            let n = a.game.history.len();
            a.undo();
            assert!(a.game.history.len() < n, "{tag}: take-back did not take back");
            last_progress = (a.game.history.len(), Instant::now());
            continue;
        }
        let legal = a.game.legal();
        assert!(!legal.is_empty(), "{tag}: human to move, no moves, no result");
        let m = legal[r.below(legal.len())];
        a.play(m);
        my_moves += 1;
    }
    for _ in 0..5 {
        a.pump();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_legal_result(a, tag);
    assert_history_legal(a, tag);
    a.game.history.len()
}

#[test]
#[ignore]
fn soak_kramnik() {
    hermetic_home();
    unsafe {
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("KRAMNIK_POSTGAME", "0");
    }
    i_slint_backend_testing::init_no_event_loop();
    let (n_ai, n_hot, n_rated, n_sum) = (env_n("SOAK_AI", 4), env_n("SOAK_HOTSEAT", 3), env_n("SOAK_RATED", 1), env_n("SOAK_SUMMARY", 1));
    let t0 = Instant::now();
    let root = scratch("all");
    let mut r = Rnd(0x2545F4914F6CDD1D);

    let (win, st) = kramnik_ui::build();
    win.window().set_size(LogicalSize::new(1600.0, 960.0));
    win.show().unwrap();
    st.borrow_mut().set_data_dir(&root.join("hot"));
    st.borrow_mut().book_mem_path = Some(root.join("hot_book.json"));
    kramnik_ui::pump_ui(&win, &st);
    let mut plies = 0;
    for g in 0..n_hot {
        let mut a = st.borrow_mut();
        plies += hotseat(&mut a, &mut r, &format!("hotseat {g}"), None, None);
        drop(a);
        kramnik_ui::pump_ui(&win, &st);
        eprintln!("soak kramnik: hotseat {}/{n_hot} done ({plies} plies) {:?}", g + 1, t0.elapsed());
    }
    drop(win);
    drop(st);

    let env = EngineEnv::new(find_root());
    if !env.available() {
        eprintln!("soak kramnik: engine not available, AI / rated / summary parts skipped");
        return;
    }
    let mut a = new_app(&root.join("ai"), true);
    let mut summaries_left = n_sum;
    let mut results = std::collections::BTreeMap::<String, usize>::new();
    for g in 0..n_ai {
        let human_black = g % 6 == 5;
        let tag = format!("ai game {g}");
        let max_moves = if human_black { 14 } else { 60 };
        let n = vs_computer(&mut a, &mut r, &tag, human_black, max_moves, g % 3 == 0);
        *results.entry(a.game.over.as_ref().map(Over::status).unwrap_or_default()).or_default() += 1;
        if summaries_left > 0 && n > 8 {
            summaries_left -= 1;
            a.start_postgame();
            let end = Instant::now() + Duration::from_secs(240);
            while a.dlg.post.as_ref().is_some_and(|p| p.facts.is_none()) {
                assert!(Instant::now() < end, "{tag}: post-game summary never finished");
                a.pump();
                std::thread::sleep(Duration::from_millis(20));
            }
            assert!(a.dlg.post.as_ref().is_some_and(|p| p.facts.is_some()), "{tag}: no summary facts");
        }
        a.close_down();
        eprintln!("soak kramnik: ai game {}/{n_ai} done ({n} plies, {}) {:?}", g + 1, a.game.over.as_ref().map(Over::status).unwrap_or_default(), t0.elapsed());
    }
    a.close_down();
    drop(a);

    for g in 0..n_rated {
        let dir = root.join(format!("rated{g}"));
        std::fs::create_dir_all(&dir).unwrap();
        let mut a = new_app(&dir, true);
        a.opp = weakest_fsf(&a);
        a.rated_box = true;
        a.mode_sel = 0;
        a.new_game();
        assert!(matches!(a.confirm, Some(Confirm::Experience(_))));
        a.answer(0);
        assert!(a.rated.is_some(), "rated game {g}: not rated");
        let tok = ["a2a3", "h2h3", "b2b3"][g % 3];
        assert!(a.play_token(tok));
        a.new_game();
        assert!(matches!(a.confirm, Some(Confirm::RatedUnfinished)));
        a.answer(0);
        assert!(matches!(a.confirm, Some(Confirm::Resume(_))), "rated game {g}: the adjourned game is not offered");
        a.answer(0);
        assert_eq!(a.game.history[0].san, &tok[2..4]);
        match g % 3 {
            0 => a.resign(),
            1 => {
                a.close_down();
                assert!(dir.join("adjourned.json").exists());
            }
            _ => {
                a.new_game();
                a.answer(1);
            }
        }
        a.close_down();
        eprintln!("soak kramnik: rated {}/{n_rated} done {:?}", g + 1, t0.elapsed());
    }
    eprintln!("soak kramnik: {n_hot} hotseat games ({plies} plies), {n_ai} computer games {results:?}, {n_rated} rated, {n_sum} summaries in {:?}", t0.elapsed());
    let _ = std::fs::remove_dir_all(&root);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
