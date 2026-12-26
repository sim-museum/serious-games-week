// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;

fn drive() -> Drive {
    let raw = r#"{"game":"racer","mode":"local","seats":[{"index":0,"kind":"here","device":"keyboard","screen":0,"name":"","colour":""}]}"#;
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.apply_plan(raw);
    d
}

fn name(d: &Drive) -> String {
    let p = d.plan.as_ref().unwrap();
    p.players()[0].1.clone()
}

#[test]
fn the_letter_keys_type_with_the_shared_board() {
    unsafe { iq_common::test_support::scratch_home_once("racer_letter_board") };
    let mut d = drive();
    let rows = d.letter_rows();
    assert_eq!(rows.len(), 3, "three rows: the form keeps its height");
    let ids: Vec<String> = rows.iter().flatten().map(|k| k.0.clone()).collect();
    assert_eq!(ids.len(), iq_pad::letters::OK, "every key of the board but OK and Cancel");
    for want in ["A", "Z", "space", "rubout", "shift", "0", "9", "-", "'"] {
        assert!(ids.iter().any(|i| i == want), "{want}: {ids:?}");
    }
    assert_eq!(rows[0][0], ("A".to_string(), "A".to_string()));
    for k in ["J", "o", "space", "B", "-", "K"] {
        d.letter_key(k);
    }
    assert_eq!(name(&d), "Jo B-K", "a capital at the start of each word (after a space or a hyphen)");
    assert_eq!(d.letter_rows()[0][0].1, "a", "the keys show small letters now");
    d.letter_key("shift");
    assert_eq!(d.letter_rows()[0][0].1, "A", "Shift turns the next letter round");
    d.letter_key("i");
    d.letter_key("7");
    assert_eq!(name(&d), "Jo B-KI7");
    d.letter_key("rubout");
    d.letter_key("rub out");
    assert_eq!(name(&d), "Jo B-K");
}
