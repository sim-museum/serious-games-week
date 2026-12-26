#![cfg(feature = "match")]
// SPDX-License-Identifier: MPL-2.0

use vu_sim::match_::consts::{Phase, DT};
use vu_sim::match_::stop::STOP_SHOW;
use vu_sim::match_::Match;

#[derive(Default, Debug)]
struct Seen {
    stops: usize,
    resets: usize,
    kinds: std::collections::BTreeSet<String>,
}

fn run(seed: i64, practice: &str, secs: f64) -> Seen {
    let mut m = Match::new(seed, if practice.is_empty() { -1 } else { 0 });
    m.async_ai = false;
    if !practice.is_empty() {
        m.start_practice(practice, 1);
        m.pr_wait_start = false;
    }
    let mut seen = Seen::default();
    let (mut was, mut n) = (m.phase, m.stop_n);
    for _ in 0..(secs / DT) as usize {
        if !practice.is_empty() && m.phase == Phase::HOLD && m.holder.is_some() && !m.ai_holds() {
            m.ai_throw_();
        }
        m.step(DT);
        if m.stop_n != n {
            n = m.stop_n;
            let (what, next) = m.stop_shown().expect("a fresh stop is shown");
            assert!(!what.is_empty() && !next.is_empty(), "{practice} {seed}: what and next: {what:?} {next:?}");
            assert!(what.chars().next().unwrap().is_uppercase(), "{what}");
            assert!(!what.contains("CAUGHT UP") && !what.contains("STOPPED"), "plain words, not the drill's shouted result: {what}");
            if what.starts_with("Reset") {
                seen.resets += 1;
                assert!(next.contains("has the disc"), "{next}");
            } else {
                seen.stops += 1;
                assert!(what.contains("Play stops") || what.contains("play stops") || what.starts_with("Stopped"), "{what}");
                seen.kinds.insert(what.split([':', '!', '.']).next().unwrap_or("").to_string());
            }
        }
        if !practice.is_empty() && was != Phase::GOAL && m.phase == Phase::GOAL {
            assert!(m.stop_shown().is_some_and(|s| !s.0.starts_with("Reset")), "{practice} {seed}: the play's end has words ({})", m.pr_result);
            if m.pr_result.starts_with("CAUGHT UP WITH") {
                assert!(m.stop_what.starts_with("Too close: a chaser was within 2 m of the receiver"), "{}", m.stop_what);
            }
        }
        was = m.phase;
    }
    if m.stop_n > 0 && m.phase != Phase::GOAL {
        let at = m.stop_at;
        assert!(m.clock - at >= STOP_SHOW || m.stop_shown().is_some());
    }
    seen
}

#[test]
fn every_stop_has_words_for_every_screen() {
    let (mut stops, mut resets) = (0, 0);
    for seed in 1..=8 {
        let s = run(seed, "breakaway", 60.0);
        eprintln!("breakaway seed {seed}: {s:?}");
        stops += s.stops;
        resets += s.resets;
    }
    assert!(stops >= 3 && resets >= 3, "breakaway: {stops} stops, {resets} resets");
    let mut game = std::collections::BTreeSet::new();
    for seed in 1..=2 {
        let s = run(seed, "", 240.0);
        eprintln!("game seed {seed}: {s:?}");
        assert!(s.stops >= 2, "a game's stops: {s:?}");
        game.extend(s.kinds);
    }
    assert!(game.contains("Goal") && game.contains("Turnover"), "a game: goals and turnovers: {game:?}");
}

#[test]
fn the_breakaways_ends_in_words() {
    for (result, want) in [
        ("CAUGHT UP WITH: a chaser within 2 m at the catch. A chain of 2 (best 3)", "Too close: a chaser was within 2 m of the receiver at the catch. Play stops (a chain of"),
        ("GOAL: a chain of 5 with the goal's 3 (best 5)", "Goal! Caught in the end zone: play stops"),
        ("STOPPED: #7 drops it", "Turnover: #7 drops it. Play stops"),
        ("STOPPED: out of bounds", "Turnover: out of bounds. Play stops"),
        ("STOPPED: stall", "Turnover: stalled out. Play stops"),
        ("STOPPED: Maroon #14 blocks it", "Turnover: Maroon #14 blocks it. Play stops"),
    ] {
        let mut m = Match::new(3, 0);
        m.async_ai = false;
        m.start_practice("breakaway", 1);
        m.pr_wait_start = false;
        m.pr_result = result.into();
        m.set_phase(Phase::GOAL);
        let (what, next) = m.stop_shown().expect("shown");
        assert!(what.starts_with(want), "{result} -> {what}");
        let th = m.teams[m.human_team as usize][1];
        assert_eq!(next, format!("Next: a new breakaway from the start, {} #{} has the disc", m.names[m.human_team as usize], m.pl[th].number));
        for _ in 0..(10.0 / DT) as usize {
            m.step(DT);
        }
        assert!(m.stop_what.starts_with("Reset: a new breakaway"), "{}", m.stop_what);
        assert!(m.stop_next.ends_with("has the disc at the start"), "{}", m.stop_next);
    }
}
