// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const PLAIN: &[(&str, &str)] = &[
    ("Tequila Jacks / Justin Timberlake (suited)", "Ten-Jack (suited)"),
    ("Big Slick (offsuit) — Anna Kournikova", "Big Slick (offsuit)"),
    ("Big Slick (suited) — Anna Kournikova", "Big Slick (suited)"),
    ("American Airlines / Pocket Rockets", "Pocket Rockets"),
    ("Gay Waiter / San Francisco Busboy", "Queen-Three (offsuit)"),
    ("Bankroll separation (Hilger Ch 7)", "Bankroll separation"),
    ("Push-or-Fold (Nash Equilibrium)", "Push-or-Fold (Equilibrium)"),
    ("Colt 45 / Jesse James (suited)", "Five-Four (suited)"),
    ("Hockey Sticks / Sunset Strip", "Hockey Sticks"),
    (" (Chen Ch 22: exp(-2μB/σ²))", " (exp(-2μB/σ²))"),
    ("scored by Brier score (mean", "scored by the calibration score (mean"),
    ("Jam-or-Fold (Nash) Trainer", "Jam-or-Fold Trainer"),
    ("Calibration — Brier score", "Calibration score"),
    ("Calibration (Brier score)", "Calibration score"),
    ("AKQ Toy Game (Chen Ch 13)", "AKQ Toy Game"),
    ("Advisor: Gordon's script", "Advisor: standard script"),
    ("Nash indifference bluff%", "Indifference bluff%"),
    ("Ladies / Hilton Sisters", "Ladies"),
    ("outside Nash push range", "outside the game-theory push range"),
    ("Range Narrowing (Bayes)", "Range Narrowing"),
    ("<b>Gordon's script</b>", "<b>Standard script</b>"),
    ("(Bayes: P(hand|action)", "(P(hand|action)"),
    ("Mindset Coach (Hilger)", "Mindset Coach"),
    ("Jackson Five / Motown", "Jack-Five (offsuit)"),
    ("Per Chen, this equals", "This equals"),
    ("AKQ Game (Chen Ch 13)", "AKQ Game"),
    ("Speed Limit / Presto", "Speed Limit"),
    ("GTO solution (Chen):", "Game-theory solution:"),
    ("Cowboys / King Kong", "Cowboys"),
    ("Oldsmobile (suited)", "Nine-Eight (suited)"),
    ("Gordon's 5 reasons:", "the 5 reasons:"),
    ("<b>Brier score:</b>", "<b>Calibration score:</b>"),
    ("Sailboats / Magnum", "Sailboats"),
    ("AJ (suited) — Ajax", "AJ (suited)"),
    ("Nash push range at", "Game-theory push range at"),
    ("half-Kelly buy-in", "half-size buy-in"),
    ("Bayes walkthrough", "Range-narrowing walkthrough"),
    ("Kojak (offsuit)", "King-Jack (offsuit)"),
    ("Kelly fraction:", "Growth-optimal fraction:"),
    ("Ajax (offsuit)", "AJ (offsuit)"),
    ("Kojak (suited)", "King-Jack (suited)"),
    ("Gordon's rule:", "Standard rule:"),
    ("German Virgin", "Nines"),
    ("Doyle Brunson", "Ten-Deuce (offsuit)"),
    ("Mike Sexton", "Six-Five (suited)"),
    ("Brier score", "Calibration score"),
    ("pure Nash.", "pure game theory."),
    ("Nash says", "Game theory says"),
    ("Route 66", "Sixty-six"),
    ("Gordon: ", "Standard advice: "),
    ("(Nash @ ", "(game theory @ "),
];

pub fn plain(s: &str) -> String {
    let mut out = s.to_string();
    for (from, to) in PLAIN {
        if out.contains(from) {
            out = out.replace(from, to);
        }
    }
    out
}

pub fn plain_value(v: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match v {
        Value::String(s) => Value::String(plain(&s)),
        Value::Array(a) => Value::Array(a.into_iter().map(plain_value).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, plain_value(v))).collect()),
        other => other,
    }
}

pub fn original(s: &str) -> String {
    let mut rev: Vec<(&str, &str)> = PLAIN.iter().map(|(a, b)| (*b, *a)).collect();
    rev.sort_by_key(|(to, _)| std::cmp::Reverse(to.len()));
    let mut out = s.to_string();
    for (to, from) in rev {
        if out.contains(to) {
            out = out.replace(to, from);
        }
    }
    out
}
