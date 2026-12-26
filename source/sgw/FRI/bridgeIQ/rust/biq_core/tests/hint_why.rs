// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::hint_why::report;
use biq_core::models::*;
use biq_core::play::nopeek::HintStats;

fn board() -> BoardState {
    BoardState {
        contract: Some(Contract {
            level: 3,
            suit: NOTRUMP,
            doubled: false,
            redoubled: false,
            declarer: NORTH,
        }),
        vulnerability: Some(Vulnerability::None),
        ..Default::default()
    }
}

fn card(s: &str) -> Card {
    Card::from_str(s).unwrap()
}

fn stats(defending: bool, a: &[i32], b: &[i32]) -> HintStats {
    let n = a.len();
    let dj = 1u64 << card("DJ").code52();
    let worlds: Vec<[u64; 4]> = (0..n)
        .map(|i| {
            if i < n / 2 {
                [0, 0, 0, dj]
            } else {
                [dj, 0, 0, 0]
            }
        })
        .collect();
    HintStats {
        seat: if defending { EAST } else { NORTH },
        declarer: NORTH,
        defending,
        cards: vec![card("S4").code52(), card("H2").code52()],
        tricks: vec![a.to_vec(), b.to_vec()],
        weights: vec![1.0; n],
        worlds,
        hidden: vec![NORTH, WEST],
    }
}

#[test]
fn a_defender_values_the_set_over_the_average() {
    let st = stats(true, &[5, 5, 5, 5, 5, 0, 0, 0, 0, 0], &[4; 10]);
    let r = report(&board(), &st, card("H2")).unwrap();
    assert_eq!(r.need, 5);
    assert!(
        r.changed && r.card == card("S4"),
        "the card that sets half the time beats the higher average: {:?}",
        r.card
    );
    let l = r.lines.iter().find(|l| l.card == r.card).unwrap();
    assert_eq!(l.goal_layouts, 5);
    assert!(
        r.text.contains("5 of 10") && r.text.contains("would play \u{2665}2"),
        "{}",
        r.text
    );
    let k = r.key.as_ref().expect("the DJ splits the layouts");
    assert_eq!(k.card, card("DJ"));
    assert!(
        r.text.contains("It depends on the \u{2666}J")
            && r.text.contains(
                "West (your partner) holds it in 5 layouts, and \u{2660}4 beats 3NT in 5 of them"
            )
            && r.text
                .contains("North (declarer) holds it in 5 layouts, and \u{2660}4 beats 3NT in 0"),
        "{}",
        r.text
    );
}

#[test]
fn a_declarer_values_the_contract_over_an_overtrick() {
    let st = stats(
        false,
        &[9, 9, 9, 9, 9, 9, 9, 9, 6, 6],
        &[13, 13, 13, 13, 13, 5, 5, 5, 5, 5],
    );
    let r = report(&board(), &st, card("H2")).unwrap();
    assert!(r.changed && r.card == card("S4"), "{}", r.text);
    assert!(r.text.contains("makes 3NT in 8 of 10"), "{}", r.text);
}

#[test]
fn the_engine_card_stays_when_it_is_as_good() {
    let st = stats(
        true,
        &[5, 5, 5, 0, 0, 0, 0, 0, 0, 0],
        &[5, 5, 5, 5, 5, 0, 0, 0, 0, 0],
    );
    let r = report(&board(), &st, card("H2")).unwrap();
    assert!(!r.changed && r.card == card("H2"));
    assert!(
        r.text.contains("beats 3NT in 5 of 10") && !r.text.contains("ordinary search"),
        "{}",
        r.text
    );
}

#[test]
fn no_card_beats_it_and_every_card_beats_it() {
    let r = report(&board(), &stats(true, &[3; 10], &[4; 10]), card("S4")).unwrap();
    assert!(
        r.text.contains("No card beat 3NT in any of 10"),
        "{}",
        r.text
    );
    assert!(r.key.is_none());
    let r = report(&board(), &stats(true, &[5; 10], &[6; 10]), card("S4")).unwrap();
    assert!(
        r.text.contains("Every card keeps 3NT beaten in all 10"),
        "{}",
        r.text
    );
}
