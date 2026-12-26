// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::academy::Academy;
use kramnik::fixes;
use kramnik::rating::Profile;
use kramnik::tournament::{Format, Tournament};
use std::sync::Mutex;

static LOCK: Mutex<()> = Mutex::new(());

fn with<R>(on: bool, f: impl FnOnce() -> R) -> R {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    fixes::set_all(on);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
    fixes::set_all(true);
    match r {
        Ok(v) => v,
        Err(e) => std::panic::resume_unwind(e),
    }
}

#[test]
fn rating_preview_respects_the_floor() {
    let p = Profile::new("p", 110, Some(std::env::temp_dir().join("unused-profile.json")));
    assert_eq!(with(false, || p.preview(100))[0], -410);
    let new = with(true, || p.preview(100));
    assert_eq!(new[0], -10);
    assert!(new[1] >= -10 && new[2] > 0);
    let q = Profile::new("q", 1500, None);
    assert_eq!(with(false, || q.preview(1500)), with(true, || q.preview(1500)));
}

fn swiss() -> Tournament {
    let players: Vec<(String, i64)> = ["a", "b", "c"].iter().map(|n| (n.to_string(), 1500)).collect();
    Tournament::new(&players, Format::Swiss, Some(4), false, false, Some(1), None)
}

#[test]
fn swiss_with_more_rounds_than_players_still_pairs() {
    let old = with(false, || {
        std::panic::catch_unwind(|| {
            let mut t = swiss();
            for _ in 0..4 {
                t.pair_next();
            }
        })
    });
    assert!(old.is_err(), "the original runs out of byes and fails");
    with(true, || {
        let mut t = swiss();
        for _ in 0..4 {
            assert!(t.pair_next().is_some());
        }
        assert_eq!(t.rounds[3].len(), 2);
    });
}

#[test]
fn lesson_is_done_only_when_every_position_is_finished() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("fixes-academy");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    unsafe { std::env::set_var("KRAMNIK_HOME", &dir) };
    for on in [false, true] {
        fixes::set_all(on);
        let _ = std::fs::remove_file(dir.join("academy.json"));
        let mut a = Academy::new();
        let li = a.lessons().iter().position(|l| l.exercises.len() > 1).expect("a lesson with several positions");
        a.open_lesson(li);
        let key = a.lessons()[li].key.clone();
        let n = a.lessons()[li].exercises.len();
        a.go(n as i64 - 1);
        a.on_finished(false);
        assert_eq!(a.done.contains(&key), !on, "fix on={on}");
        if on {
            for i in 0..n as i64 - 1 {
                a.go(i);
                a.on_finished(true);
            }
            assert!(a.done.contains(&key));
        }
    }
    fixes::set_all(true);
}

#[test]
fn k6_club_personas_are_tuned_to_their_ratings() {
    use kramnik::personalities::specialists;
    let park = |on| with(on, || specialists().into_iter().find(|p| p.name == "Daniel Park").unwrap());
    let (old, new) = (park(false), park(true));
    assert_eq!((old.randomness, old.adjust, old.search_nodes()), (8, 0, 183));
    assert_eq!((new.randomness, new.adjust), (4, 200));
    assert!(new.search_nodes() > 2 * old.search_nodes());
}

#[test]
fn k6_club_opponents_resign_later() {
    use kramnik::ai::{resign_policy, AiState, RESIGN_MIN_PLY, RESIGN_TURNS};
    assert_eq!(resign_policy(1500), (40, 3));
    assert_eq!(resign_policy(1799), (40, 3));
    assert_eq!(resign_policy(1800), (RESIGN_MIN_PLY, RESIGN_TURNS));
    let ai = AiState::with_seed(1);
    assert_eq!((ai.resign_min_ply, ai.resign_turns), (RESIGN_MIN_PLY, RESIGN_TURNS));
}

fn advice(fen: &str) -> Vec<(String, String)> {
    let (b, turn, ..) = kramnik::from_fen(fen).unwrap();
    let fs = kramnik::insight::features(&b, turn);
    kramnik::insight::ideas(&b, &fs, None, None).into_iter().map(|i| (i.title, i.text)).collect()
}

#[test]
fn advice_states_book_principles_without_names() {
    let fens = [
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b - - 0 1",
        "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b - - 0 1",
        "6k1/5ppp/8/8/8/8/r4PPP/1R4K1 w - - 0 1",
        "6k1/5ppp/4b3/8/8/2B5/5PPP/6K1 w - - 0 1",
        "6k1/5ppp/8/3n4/8/2N5/5PPP/6K1 b - - 0 1",
        "r2q1rk1/pp3ppp/2n5/3p4/3P4/2N5/PP3PPP/R2Q1RK1 w - - 0 1",
        "6k1/p4ppp/8/8/8/8/PP3PPP/6K1 w - - 0 1",
    ];
    let names = ["silman", "seirawan", "soltis", "aagaard", "kramnik", "Kramnik"];
    let mut per_fen: Vec<Vec<String>> = vec![];
    for fen in fens {
        let new = with(true, || advice(fen));
        assert!(!new.is_empty(), "{fen}");
        for (title, text) in &new {
            assert!(title.split_whitespace().filter(|w| !w.chars().any(|c| c.is_ascii_digit())).count() <= 6, "{title}");
            assert!(!text.contains(". ") && text.len() <= 90, "{title}: {text}");
            assert!(!names.iter().any(|n| text.contains(n) || title.contains(n)), "{title}: {text}");
        }
        per_fen.push(new.into_iter().map(|(t, _)| t).collect());
        let old = with(false, || advice(fen));
        assert!(old.iter().all(|(t, _)| !t.starts_with("Develop your") && t != "Keep your rook active" && !t.starts_with("Pawn majority")));
    }
    let has = |i: usize, t: &str| per_fen[i].iter().any(|x| x.starts_with(t));
    for (i, t) in [(0, "Contest the centre"), (0, "Develop your"), (2, "Keep your rook active"), (2, "Count before a pawn ending"), (3, "Bishops on opposite colours"), (4, "Count before a pawn ending"), (5, "Your isolated pawn"), (6, "Ahead: trade pieces, not pawns"), (6, "Pawn majority: make a passed pawn")] {
        assert!(has(i, t), "{t} missing at {i}: {:?}", per_fen[i]);
    }
    for (i, t) in [(0, "Cramped"), (2, "Cramped"), (3, "Count before a pawn ending"), (0, "Use your space"), (2, "Use your space"), (4, "Pawn majority")] {
        assert!(!has(i, t), "{t} should not fire at {i}: {:?}", per_fen[i]);
    }
}
