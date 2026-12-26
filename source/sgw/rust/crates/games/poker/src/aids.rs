// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeSet;

use iq_common::aids::AidDef;
use serde_json::Value;

pub const POKER_AIDS: [AidDef; 2] = [AidDef { id: "god", label: "God Mode" }, AidDef { id: "tells", label: "Show Tells" }];

pub const NOT_AN_AID: &str = "Theory of Mind";

pub fn ids(god: bool, tells: bool) -> BTreeSet<String> {
    [(god, "god"), (tells, "tells")].iter().filter(|(on, _)| *on).map(|(_, k)| k.to_string()).collect()
}

pub fn ids_from_features(f: &Value) -> BTreeSet<String> {
    let on = |k: &str| f.get(k).and_then(Value::as_bool).unwrap_or(false);
    ids(on("god_mode"), on("tells"))
}

pub fn street_words(street: usize) -> &'static str {
    ["before the flop", "the flop", "the turn", "the river"].get(street).copied().unwrap_or("the river")
}

pub fn moment(hand: i64, street: usize, in_hand: bool) -> String {
    if hand <= 0 {
        return "the start".into();
    }
    if in_hand { format!("hand {hand}, {}", street_words(street)) } else { format!("after hand {hand}") }
}

pub const FOLD_PEEK: &str = "Saw the other players' cards after folding";

pub fn not_an_aid(assist: &str) -> bool {
    assist.starts_with(NOT_AN_AID) || assist.starts_with(FOLD_PEEK)
}
