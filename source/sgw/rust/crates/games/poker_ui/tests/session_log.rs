// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker_ui::session::{Event, Session};

fn play_hand(s: &mut Session) {
    let mut ev = s.deal();
    for _ in 0..500 {
        ev = match ev {
            Event::Turn(snap) => match snap.to_act {
                Some(seat) if seat == poker_ui::session::HERO => s.act('c', 0),
                _ => s.go(),
            },
            _ => break,
        };
    }
    assert!(matches!(ev, Event::HandOver(_)));
}

#[test]
fn log_is_header_only_until_the_first_hand_and_follows_the_play() {
    hermetic_home();
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("session_log_test");
    let _ = std::fs::remove_dir_all(&dir);
    let (mut s, _) = Session::start(7);
    let path = s.start_logging_in(&dir).expect("log opens");
    let name = path.file_name().unwrap().to_string_lossy().to_string();
    assert!(name.starts_with("poker_log_") && name.ends_with(".txt") && name.len() == "poker_log_YYYYmmdd_HHMMSS.txt".len(), "{name}");
    let head = std::fs::read_to_string(&path).unwrap();
    assert!(head.starts_with(&format!("{}\nPOKER LEARNING GAME - SESSION LOG\nStarted: ", "=".repeat(60))));
    assert!(head.ends_with(&format!("{}\n\n", "=".repeat(60))));
    assert_eq!(head.lines().count(), 5);

    play_hand(&mut s);
    let after = std::fs::read_to_string(&path).unwrap();
    assert!(after.starts_with(&head));
    for want in ["=== NEW HAND ===", "HAND #1 - ", "=== GAME STATUS ===", "Hole Cards Dealt:", "--- CHIP COUNT ---", "=== TABLE STATS ===", "HAND INTERPRETATION:"] {
        assert!(after.contains(want), "missing {want}");
    }
    assert!(!after.contains("SESSION SUMMARY"));

    s.close_log();
    s.close_log();
    let end = std::fs::read_to_string(&path).unwrap();
    assert_eq!(end.matches("SESSION SUMMARY").count(), 1);
    assert!(end.contains("=== HOLE CARD STATS (Hero) ===") && end.contains("\nEnded: "));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_session_without_logging_writes_nothing() {
    hermetic_home();
    let (mut s, _) = Session::start(7);
    play_hand(&mut s);
    assert!(s.log_path().is_none());
    assert!(s.window().log_buf.is_empty());
}

#[test]
fn log_folder_follows_the_environment() {
    hermetic_home();
    let d = poker_ui::session::log_dir();
    match (std::env::var_os("POKERIQ_LOG_DIR").filter(|v| !v.is_empty()), std::env::var_os("SGW_PLAYER_DIR").filter(|v| !v.is_empty())) {
        (Some(p), _) => assert_eq!(d, std::path::PathBuf::from(p)),
        (None, Some(x)) => assert_eq!(d, std::path::PathBuf::from(x).join("Poker/logs")),
        (None, None) => assert!(d.ends_with("sgw/Poker/logs")),
    }
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
