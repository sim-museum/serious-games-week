// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Mutex;

use common::*;
use kramnik::academy;
use kramnik::personalities::EngineKind;
use kramnik::uci_engine::{EngineEnv, engine_starts};
use kramnik_ui::App;
use kramnik_ui::dialogs::ACADEMY;
use kramnik_ui::play::find_root;

static LOCK: Mutex<()> = Mutex::new(());

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
        std::env::set_var("KRAMNIK_HOME", temp_dir("first_home"));
    });
}

fn fake_lc0(tag: &str, body: &str) -> String {
    let p = temp_dir(&format!("{tag}_bin")).join("engine-stand-in");
    std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    p.to_string_lossy().into_owned()
}

fn app(tag: &str, lc0: Option<&str>) -> App {
    let dir = temp_dir(tag);
    let mut a = App::new();
    a.set_data_dir(&dir);
    let mut env = EngineEnv::new(find_root());
    if let Some(b) = lc0 {
        env.lc0_override = Some((b.to_string(), "blas".to_string()));
    }
    a.configure_engines(env);
    a
}

fn app_fsf(tag: &str, binary: &str) -> App {
    let dir = temp_dir(tag);
    let mut a = App::new();
    a.set_data_dir(&dir);
    let mut env = EngineEnv::new(find_root());
    env.binary = binary.to_string();
    a.configure_engines(env);
    a
}

fn computer_moves(a: &mut App) {
    a.side_sel = 1;
    a.mode_sel = 0;
    a.rated_box = false;
    a.start_fresh();
    wait_for(a, 60, "the computer's first move", |a| !a.game.history.is_empty());
}

#[test]
fn daniel_first_then_fairy_stockfish_opponents_of_1500_or_below() {
    hermetic_home();
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let a = app("cands", None);
    let names: Vec<&str> = academy::first_candidates(&a.people).iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Daniel Park", "Priya Gill", "Arjun Sandhu", "Ethan Wong"]);
    let p = academy::first_opponent(&a.people, &mut |p| p.name != "Daniel Park");
    assert_eq!(p.map(|p| p.name.as_str()), Some("Priya Gill"));
    assert!(academy::first_opponent(&a.people, &mut |_| false).is_none());
}

#[test]
fn daniel_when_his_engine_really_starts_here() {
    hermetic_home();
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut a = app("real", None);
    let daniel = a.people.iter().find(|p| p.name == "Daniel Park").expect("Daniel is offered").clone();
    assert_eq!((daniel.engine, daniel.rating), (EngineKind::Fsf, 1500));
    assert!(engine_starts(&daniel, &a.env, 30), "the shipped engine starts");
    a.pick_first_opponent();
    assert_eq!(a.first.clone().flatten(), Some(("Daniel Park".to_string(), 1500)));
    assert_eq!(a.opponent().unwrap().name, "Daniel Park");
    assert!(a.first_game);
    a.open_academy();
    let ac = a.dlg.academy.as_ref().unwrap();
    assert_eq!(ac.play_button, "Play Daniel Park (1500)");
    assert_eq!(ac.opponent(), "Daniel Park");
    a.dlg_play(ACADEMY);
    assert_eq!(a.opp_name(), "Daniel Park", "his engine started for the game");
    assert!(a.first_game);
    a.close_down();
}

#[test]
fn a_broken_or_silent_engine_never_gives_a_dead_opening() {
    hermetic_home();
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let broken = fake_lc0("fsf_broken", "echo 'cannot start' >&2; exit 1");
    let no_move = fake_lc0("fsf_nomove", "while read l; do case \"$l\" in uci) echo uciok;; isready) echo readyok;; go*) echo 'bestmove (none)';; quit) exit 0;; esac; done");
    for (what, bin) in [("broken", broken), ("no move", no_move)] {
        let mut a = app_fsf(&what.replace(' ', "_"), &bin);
        assert!(!a.people.is_empty(), "the opponents are listed (the binary exists)");
        a.pick_first_opponent();
        assert_eq!(a.first, Some(None), "{what}: no opponent's engine starts");
        assert!(a.first_game);
        computer_moves(&mut a);
        assert_eq!(a.opp_name(), "The computer", "{what}");
        for _ in 0..6 {
            let n = a.game.history.len();
            let m = a.game.legal()[0];
            a.try_move(m);
            wait_for(&mut a, 60, "the computer's answer", |a| a.game.history.len() >= n + 2 || a.game.over.is_some());
        }
        a.close_down();
    }
    let a = app("silent_roster", None);
    let daniel = a.people.iter().find(|p| p.name == "Daniel Park").unwrap().clone();
    let mut env = a.env.clone();
    env.binary = fake_lc0("fsf_silent", "exec sleep 600");
    let t0 = std::time::Instant::now();
    assert!(!engine_starts(&daniel, &env, 2));
    assert!(t0.elapsed().as_secs() < 10, "{:?}", t0.elapsed());
    let me = std::process::id().to_string();
    let left = std::fs::read_dir("/proc").unwrap().flatten().any(|e| {
        let stat = std::fs::read_to_string(e.path().join("stat")).unwrap_or_default();
        let ppid = stat.rsplit_once(')').and_then(|x| x.1.split_whitespace().nth(1).map(String::from));
        ppid.as_deref() == Some(me.as_str()) && std::fs::read_to_string(e.path().join("cmdline")).unwrap_or_default().contains("600")
    });
    assert!(!left, "the silent engine is still running");
}

#[test]
fn an_engine_that_fails_as_the_first_game_starts_still_gives_a_game() {
    hermetic_home();
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let broken = fake_lc0("late", "exit 1");
    let mut a = app_fsf("late", &broken);
    a.first = Some(Some(("Daniel Park".into(), 1500)));
    a.side_sel = 1;
    a.play_first("Daniel Park");
    assert!(a.note.contains("Daniel Park could not be started") && a.note.contains("own engine plays instead"), "{} / {:?} / {:?} / {}", a.note, a.playing, a.opponent().map(|p| p.name.clone()), a.first_game);
    wait_for(&mut a, 60, "the computer's first move", |a| !a.game.history.is_empty());
    a.play_against("Priya Gill");
    assert!(!a.first_game);
    assert_eq!(a.opponent().unwrap().name, "Priya Gill", "the player's own choice stays");
    a.close_down();
}

#[test]
fn the_duplicate_lesson_is_gone_and_old_progress_still_reads() {
    hermetic_home();
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = PathBuf::from(std::env::var("KRAMNIK_HOME").unwrap());
    std::fs::write(home.join("academy.json"), "{\"done\": [\"rules\", \"files\", \"activation\"]}").unwrap();
    let ls = kramnik::lessons::lessons();
    assert_eq!(ls.len(), 7);
    assert!(ls.iter().all(|l| l.key != "files" && !l.title.contains("Opening a file")));
    let titles: Vec<&str> = ls.iter().map(|l| l.title.as_str()).collect();
    assert_eq!(titles[2..4], ["Promotion through your own piece", "Freeing a buried piece"]);
    let mut a = app("lessons", Some("/nonexistent/lc0"));
    a.open_academy();
    {
        let ac = a.dlg.academy.as_ref().unwrap();
        let items = ac.list_items();
        assert_eq!(items.len(), 7);
        assert!(items[0].starts_with('\u{2713}') && items[3].starts_with('\u{2713}') && items[3].contains("Freeing a buried piece"), "{items:?}");
        assert_eq!(items.iter().filter(|i| i.starts_with('\u{2713}')).count(), 2);
        assert_eq!(ac.play_button, "Play Daniel Park (1500)");
    }
    a.dlg_list(3);
    let n = kramnik::lessons::lessons()[3].exercises.len();
    for i in 1..n {
        a.dlg_next(ACADEMY);
        assert_eq!(a.dlg.academy.as_ref().unwrap().index, i);
    }
    assert!(!a.dlg.academy.as_ref().unwrap().next_enabled);
    assert_eq!(a.dlg.academy.as_ref().unwrap().play_button, "Play Daniel Park (1500)");
    a.dlg_list(6);
    for i in 0..kramnik::lessons::lessons()[6].exercises.len() {
        a.dlg.academy.as_mut().unwrap().go(i as i64);
        a.dlg_show(ACADEMY);
    }
    let saved = std::fs::read_to_string(home.join("academy.json")).unwrap();
    for k in ["rules", "files", "activation", "threats"] {
        assert!(saved.contains(&format!("\"{k}\"")), "{k} in {saved}");
    }
    a.close_down();
}

#[test]
fn opponents_show_name_and_rating_only() {
    hermetic_home();
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut a = app("names", Some("/nonexistent/lc0"));
    assert!(a.set_opponent("Daniel Park"));
    assert_eq!(a.blurb(), "Daniel Park, rated 1500.");
    for (l, p) in a.who_labels().iter().zip(&a.people) {
        assert_eq!(*l, format!("{} ({})", p.name, p.rating));
    }
    a.open_chooser();
    a.chooser.query = "attacker".into();
    a.chooser_refill(None);
    assert!(a.chooser.rows.is_empty());
    a.chooser.query = "cindy".into();
    a.chooser_refill(None);
    assert_eq!(a.chooser.rows.len(), usize::from(a.people.iter().any(|p| p.name == "Cindy Lam")));
    let mut s = kramnik::academy::PuzzleSession::new(3);
    s.next_puzzle();
    assert!(!s.play_button.contains("who plays") && s.play_button.ends_with(')'), "{}", s.play_button);
    let steps = academy::tour_steps(&academy::load_puzzles());
    let Some(academy::TourStep::End(end)) = steps.last() else { panic!("the tour ends with the Play page") };
    for word in ["Daniel", "habit", "specialist", "eight"] {
        assert!(!end.contains(word), "{word} in {end}");
    }
    a.close_down();
}

#[test]
fn the_tour_has_three_boards_and_an_old_saved_step_still_reads() {
    hermetic_home();
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let home = PathBuf::from(std::env::var("KRAMNIK_HOME").unwrap());
    let puzzles = academy::load_puzzles();
    let steps = academy::tour_steps(&puzzles);
    let boards: Vec<&kramnik::lessons::Exercise> = steps.iter().filter_map(|s| if let academy::TourStep::Ex(e) = s { Some(e) } else { None }).collect();
    assert_eq!(boards.len(), 3, "three boards");
    assert_eq!(steps.len(), 6, "intro, three boards, what the app shows, the end");
    assert!(boards[0].quiz, "the rules lesson's quiz first");
    assert_eq!(boards.iter().filter(|e| e.prompt.starts_with("Mate in one")).count(), 1, "one mate in one");
    assert!(boards.iter().all(|e| e.fen != "8/8/8/1r5p/8/5k1K/8/8 b - - 2 47"), "the bare-king copy of the mate is gone");
    assert!(matches!(steps[4], academy::TourStep::Text(ref h) if h.contains("Seeing it in your games")));
    for (old, now) in [(0usize, 0usize), (3, 3), (4, 4), (5, 4), (6, 5)] {
        std::fs::write(home.join("academy.json"), format!("{{\"tour_step\": {old}}}")).unwrap();
        let t = academy::Tour::new(&puzzles);
        assert_eq!(t.step, now, "old step {old}");
    }
    let mut t = academy::Tour::new(&puzzles);
    t.go(5);
    let st = academy::load_state();
    assert_eq!((st["tour_step"].as_i64(), st["tour_len"].as_i64()), (Some(5), Some(6)));
    assert_eq!(academy::Tour::new(&puzzles).step, 5);
    let mut t = academy::Tour::new(&puzzles);
    assert_eq!(t.go(0).head, "<b>Getting started</b> \u{b7} step 1 of 6");
    std::fs::remove_file(home.join("academy.json")).unwrap();
}
