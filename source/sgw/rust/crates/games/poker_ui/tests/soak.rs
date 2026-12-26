// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

use iq_common::files::Event;
use poker_ui::session::HERO;
use poker_ui::App;
use slint::{ComponentHandle, LogicalSize};

struct Rnd(u64);
impl Rnd {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
    fn chance(&mut self, pct: u64) -> bool {
        self.below(100) < pct
    }
}

fn env_n(name: &str, default: u64) -> u64 {
    std::env::var(name).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(default)
}

fn scratch(tag: &str) -> PathBuf {
    let base = std::env::var_os("TEST_SCRATCH").map_or_else(|| PathBuf::from(env!("CARGO_TARGET_TMPDIR")), PathBuf::from);
    let d = base.join(format!("poker_soak_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn fold_or_check(a: &mut App) {
    if a.can_check() {
        a.check();
    } else {
        a.fold();
    }
}

fn human_acts(a: &mut App, r: &mut Rnd) {
    if a.confirm.is_some() {
        if r.chance(80) {
            a.confirm_ok();
        } else {
            a.confirm = None;
            fold_or_check(a);
        }
        return;
    }
    let (fold, check, call, raise) = (a.can_fold(), a.can_check(), a.can_call(), a.can_raise());
    assert!(fold || check, "hero's turn with no fold/check: {:?}", a.snap.to_act);
    let mut opts: Vec<u8> = vec![];
    if fold {
        opts.push(0);
    }
    if check {
        opts.extend([1, 1]);
    }
    if call {
        opts.extend([2, 2, 2]);
    }
    if raise {
        opts.extend([3, 3, 4]);
    }
    match opts[r.below(opts.len() as u64) as usize] {
        0 => a.fold(),
        1 => a.check(),
        2 => a.call(),
        k => {
            a.raise_open();
            if let Some(rs) = a.raise.as_mut() {
                rs.value = if k == 4 { rs.max } else { rs.min + r.below((rs.max - rs.min + 1) as u64) as i64 };
                a.raise_ok();
            }
        }
    }
}

fn ws(a: &App) -> Vec<i64> {
    a.window().g.players.iter().map(|p| p.stack).collect()
}

fn total(a: &App) -> i64 {
    ws(a).iter().sum()
}

#[test]
#[ignore]
fn soak_many_seeds_many_hands() {
    hermetic_home();
    unsafe {
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
    }
    i_slint_backend_testing::init_no_event_loop();
    let seeds = env_n("SOAK_SEEDS", 3);
    let hands = env_n("SOAK_HANDS", 40);
    let root = scratch("all");
    let t0 = std::time::Instant::now();
    let (mut total_hands, mut buys, mut saves, mut loads, mut games) = (0u64, 0u64, 0u64, 0u64, 0u64);
    for seed in 1..=seeds {
        let mut r = Rnd(0x9E3779B97F4A7C15 ^ seed.wrapping_mul(0x1234567));
        let (win, st) = poker_ui::build_seeded(1000 + seed as u128);
        win.window().set_size(LogicalSize::new(1800.0, 1000.0));
        win.show().unwrap();
        {
            let mut a = st.borrow_mut();
            a.think_ms = 0;
            a.lan_beacon = false;
            a.files_dir = Some(root.clone());
        }
        let mut expected = total(&st.borrow());
        let mut last_hand = 0i64;
        let mut saved: Option<(PathBuf, Vec<i64>, i64)> = None;
        let mut done = 0u64;
        while done < hands {
            {
                let mut a = st.borrow_mut();
                assert!(!a.in_hand);
                if r.chance(15) {
                    a.toggle_god();
                }
                if r.chance(15) {
                    a.toggle_tells();
                }
                if r.chance(15) {
                    a.toggle_tom();
                }
                if r.chance(10) {
                    a.show_screen(r.below(3) as usize);
                    drop(a);
                    poker_ui::sync(&win, &st);
                    a = st.borrow_mut();
                    a.close_view();
                }
                if r.chance(10) && a.summary_available() {
                    a.summary_open = true;
                    drop(a);
                    poker_ui::sync(&win, &st);
                    a = st.borrow_mut();
                    a.summary_open = false;
                }
                if r.chance(15) {
                    let id = 150 + r.below(6) as usize;
                    a.open_hub(id);
                    assert!(a.hub_view().is_some(), "Review page {id}");
                    drop(a);
                    poker_ui::sync(&win, &st);
                    a = st.borrow_mut();
                    a.hub = None;
                }
                if r.chance(5) {
                    a.open_hub(130 + r.below(2) as usize);
                    drop(a);
                    poker_ui::sync(&win, &st);
                    a = st.borrow_mut();
                    a.hub = None;
                }
                if r.chance(8) {
                    a.open_hub(if r.chance(50) { 101 } else { 102 });
                    assert!(a.fb.is_some());
                    for _ in 0..r.below(6) {
                        match r.below(5) {
                            0 => a.fb_event(Event::Up),
                            1 => a.fb_event(Event::Navigate(1)),
                            2 => a.fb_event(Event::Navigate(-1)),
                            3 => a.fb_event(Event::Place(r.below(3) as usize)),
                            _ => a.fb_event(Event::Select(0)),
                        }
                        if a.fb.is_none() {
                            break;
                        }
                        drop(a);
                        poker_ui::sync(&win, &st);
                        a = st.borrow_mut();
                    }
                    a.fb_cancel();
                }
                if r.chance(6) {
                    let p = root.join(format!("seed{seed}.json"));
                    a.open_hub(101);
                    a.fb = None;
                    a.hub_set_path(&p.display().to_string());
                    a.hub_button(0);
                    let note = a.hub.as_ref().unwrap().note.clone();
                    assert!(note.starts_with("Game saved"), "{note}");
                    a.hub = None;
                    saved = Some((p, ws(&a), a.window().g.hand_number));
                    saves += 1;
                } else if let (true, Some((p, stacks, hn))) = (r.chance(5), saved.clone()) {
                    a.open_hub(102);
                    a.fb = None;
                    a.hub_set_path(&p.display().to_string());
                    a.hub_button(0);
                    let note = a.hub.as_ref().unwrap().note.clone();
                    assert!(note.starts_with("Loaded game"), "{note}");
                    a.hub = None;
                    assert_eq!(ws(&a), stacks, "loaded stacks (seed {seed})");
                    assert_eq!(a.window().g.hand_number, hn, "loaded hand number");
                    expected = total(&a);
                    last_hand = hn;
                    loads += 1;
                    a.game_over = None;
                }
                if a.game_over.is_some() {
                    let broke = ws(&a)[HERO] <= 0;
                    if broke && r.chance(60) {
                        let before = ws(&a);
                        a.open_hub(103);
                        a.hub_spin_changed(100 + r.below(400) as i64);
                        a.hub_spin_pressed();
                        a.hub = None;
                        let after = ws(&a);
                        let gain = after[HERO] - before[HERO];
                        assert!(gain >= 0 && after[1..] == before[1..], "buy-in touched others: {before:?} -> {after:?}");
                        expected += gain;
                        buys += 1;
                        a.game_over = None;
                        if after[HERO] <= 0 {
                            a.new_game();
                            expected = total(&a);
                            games += 1;
                        }
                    } else {
                        a.game_over = None;
                        a.new_game();
                        expected = total(&a);
                        games += 1;
                    }
                    last_hand = a.window().g.hand_number;
                    assert_eq!(total(&a), expected);
                }
                if r.chance(3) {
                    let before = total(&a);
                    a.open_hub(103);
                    a.hub_spin_changed(50 + r.below(200) as i64);
                    a.hub_spin_pressed();
                    a.hub = None;
                    let gain = total(&a) - before;
                    assert!(gain >= 0);
                    expected += gain;
                    if gain > 0 {
                        buys += 1;
                    }
                }
                assert!(a.new_hand_enabled(), "New Hand disabled between hands: game_over {:?}", a.game_over);
                a.new_hand();
                assert!(a.in_hand || a.game_over.is_some(), "New Hand did not deal (seed {seed} hand {done})");
            }
            let mut steps = 0;
            loop {
                steps += 1;
                if steps > 3000 {
                    let a = st.borrow();
                    panic!("hang: seed {seed} hand {done}: in_hand {} to_act {:?} runout {} confirm {:?} log {:?}", a.in_hand, a.snap.to_act, a.snap.runout, a.confirm, a.snap.log.iter().rev().take(4).collect::<Vec<_>>());
                }
                let mut a = st.borrow_mut();
                if !a.in_hand {
                    break;
                }
                if a.hero_turn() {
                    human_acts(&mut a, &mut r);
                } else if a.bot_turn() {
                    a.bot_go();
                } else if a.confirm.is_some() {
                    a.confirm_ok();
                } else {
                    panic!("stuck: seed {seed} hand {done}: to_act {:?} runout {} in_hand {}", a.snap.to_act, a.snap.runout, a.in_hand);
                }
                if steps % 7 == 0 {
                    drop(a);
                    poker_ui::sync(&win, &st);
                }
            }
            let a = st.borrow();
            assert_eq!(total(&a), expected, "chips not conserved: seed {seed} hand {done} stacks {:?}", ws(&a));
            assert!(ws(&a).iter().all(|&s| s >= 0), "negative stack {:?}", ws(&a));
            let hn = a.window().g.hand_number;
            assert!(hn > last_hand, "hand number did not advance: {last_hand} -> {hn} (seed {seed})");
            last_hand = hn;
            done += 1;
            total_hands += 1;
        }
        poker_ui::sync(&win, &st);
        eprintln!("soak poker: seed {seed}/{seeds} done, {done} hands, elapsed {:?}", t0.elapsed());
        drop(win);
    }
    eprintln!("soak poker: {seeds} seeds, {total_hands} hands, {games} new games, {buys} buy-ins, {saves} saves, {loads} loads in {:?}", t0.elapsed());
    let _ = std::fs::remove_dir_all(&root);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
