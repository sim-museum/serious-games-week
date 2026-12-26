// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::time::{Duration, Instant};

use common::*;
use kramnik::uci_engine::EngineEnv;
use kramnik_ui::play::find_root;
use kramnik_ui::tourney::{KINDS, NewTourney};

#[test]
fn round_robin_runs_to_the_end_and_resumes_from_disk() {
    hermetic_home();
    let (mut a, dir) = app_with_engines("tour");
    a.open_new_tournament();
    assert_eq!(a.dialog, 7);
    let n = NewTourney { event: 0, kind: 0, size: 3, rounds: 5, lo: 0, hi: 3000, tc: 1, rated: false, kansas: false };
    assert_eq!(KINDS[n.kind].1, "rr");
    a.start_tournament(&n, Some(7));
    assert_eq!(a.dialog, 0);
    assert!(a.tourney_open);
    let (title, rest) = a.tourney_title();
    assert_eq!(title, "Round robin");
    assert!(rest.contains("4 players") && rest.contains("round 1 of 3"), "{rest}");
    let games = a.tourney_games();
    assert_eq!(games.len(), 2, "four players: two games a round");
    assert!(dir.join("tournament.json").exists());
    let me = kramnik_ui::play::player_name();
    for round in 0..3 {
        let pending = a.tourney.as_ref().unwrap().t.pending(None);
        assert_eq!(pending.len(), 2, "round {round}");
        for (w, b) in pending {
            a.tourney_record(&w, b.as_deref().unwrap(), if w == me { 1.0 } else { 0.5 });
        }
        if round < 2 {
            let (_, _, next, _) = a.tourney_buttons();
            assert!(next, "the next round is open");
            a.tourney_next_round();
        }
    }
    assert!(a.tourney.as_ref().unwrap().t.finished());
    let (_, rest) = a.tourney_title();
    assert!(rest.contains("finished"), "{rest}");
    let (cols, rows) = a.tourney_standings();
    assert_eq!(cols.len(), 4 + 4);
    assert_eq!(rows.len(), 4);
    assert!(rows[0].1 && rows[0].0[0].starts_with("1. "), "the player won every game: {:?}", rows[0]);
    let mut b = kramnik_ui::App::new();
    b.set_data_dir(&dir);
    assert!(b.tournament_resume());
    assert_eq!(b.tourney_standings().1.len(), 4);
    assert!(b.tourney.as_ref().unwrap().t.finished());
    let mut c = kramnik_ui::App::new();
    c.set_data_dir(&temp_dir("tour_none"));
    assert!(!c.tournament_resume());
    assert_eq!(c.note, "No saved tournament.");
}

#[test]
fn a_series_event_sets_its_fields_and_opens_the_next() {
    hermetic_home();
    let (mut a, dir) = app_with_engines("series");
    let mut n = NewTourney::new(1400);
    n.event = 1;
    n.fill();
    assert!(n.rated && n.kind == 2 && n.size == 7 && n.rounds == 5 && (n.lo, n.hi) == (1000, 1500));
    assert_eq!(kramnik_ui::tourney::series_open(&a.series_passed()), ["club"]);
    n.size = 3;
    n.rounds = 3;
    a.start_tournament(&n, Some(3));
    let me = kramnik_ui::play::player_name();
    let mut guard = 0;
    while !a.tourney.as_ref().unwrap().t.finished() {
        guard += 1;
        assert!(guard < 10);
        for (w, b) in a.tourney.as_ref().unwrap().t.pending(None) {
            a.tourney_record(&w, b.as_deref().unwrap(), if w == me { 1.0 } else if b.as_deref() == Some(me.as_str()) { 0.0 } else { 0.5 });
        }
        a.tourney_next_round();
    }
    let (_, rest) = a.tourney_title();
    assert!(rest.contains("you placed") && rest.contains("The County Championship is now open"), "{rest}");
    assert_eq!(a.series_passed(), ["club"]);
    assert!(dir.join("series.json").exists());
    assert_eq!(kramnik_ui::tourney::series_open(&a.series_passed()), ["club", "county"]);
}

#[test]
fn quick_results_come_back_from_the_worker() {
    hermetic_home();
    let (mut a, _dir) = app_with_engines("quick");
    a.open_new_tournament();
    let n = NewTourney { event: 0, kind: 0, size: 3, rounds: 5, lo: 0, hi: 3000, tc: 1, rated: false, kansas: false };
    a.start_tournament(&n, Some(5));
    a.env = {
        let mut e = EngineEnv::new(find_root());
        e.binary = "/nonexistent/none/x".into();
        e
    };
    let me = kramnik_ui::play::player_name();
    let others = a.tourney.as_ref().unwrap().t.pending(None).iter().filter(|(w, b)| *w != me && b.as_deref() != Some(me.as_str())).count();
    assert_eq!(others, 1);
    a.tourney_quick();
    assert!(a.tourney.as_ref().unwrap().quick_running);
    assert!(a.tourney_buttons().3.starts_with("Playing 1 game"));
    let end = Instant::now() + Duration::from_secs(10);
    while a.tourney.as_ref().unwrap().quick_running {
        assert!(Instant::now() < end, "quick results never finished");
        a.pump();
        std::thread::sleep(Duration::from_millis(10));
    }
    let t = &a.tourney.as_ref().unwrap().t;
    assert!(t.pending(None).iter().all(|(w, b)| *w == me || b.as_deref() == Some(me.as_str())), "the computer game has a result");
    assert_eq!(a.tourney_buttons().3, "Quick results");
}

#[test]
fn my_tournament_game_starts_on_the_main_board_and_its_result_is_recorded() {
    hermetic_home();
    let (mut a, _dir) = app_with_engines("mine");
    a.open_new_tournament();
    let n = NewTourney { event: 0, kind: 0, size: 3, rounds: 5, lo: 0, hi: 3000, tc: 1, rated: false, kansas: false };
    a.start_tournament(&n, Some(9));
    let (w, b) = a.my_game().expect("my game");
    a.tourney_play_mine();
    assert_eq!(a.mode_sel, 0);
    let me = kramnik_ui::play::player_name();
    assert_eq!(a.side_sel, if w == me { 0 } else { 1 });
    assert_eq!(a.opponent().unwrap().name, if w == me { b.clone() } else { w.clone() });
    assert_eq!(a.preset, 1);
    assert!(a.tourney_game.is_some());
    a.resign();
    let t = &a.tourney.as_ref().unwrap().t;
    assert!(t.pending(None).iter().all(|(x, y)| !(*x == w && y.as_deref() == Some(b.as_str()))), "the pairing has its result");
    a.close_down();
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
