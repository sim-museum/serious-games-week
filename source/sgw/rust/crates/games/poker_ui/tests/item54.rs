// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::window::PanelRow;
use poker_ui::aids::stat_rows;

fn row(name: &str, hero: bool, active: bool, truth: Option<f64>, thinks: Option<f64>) -> PanelRow {
    PanelRow {
        name: name.into(),
        true_eq: truth,
        perceived_eq: truth.map(|_| 0.4),
        pot_odds: 0.4,
        active,
        hero,
        tells: String::new(),
        thinks,
        price: "$2 to call -> $5 pot after you call".into(),
    }
}

#[test]
fn gap_is_green_when_they_are_stronger_than_they_think_and_red_when_weaker() {
    hermetic_home();
    let rows = vec![
        row("A", true, true, Some(0.55), Some(0.30)),
        row("B", false, true, Some(0.20), Some(0.45)),
        row("C", false, true, Some(0.40), Some(0.40)),
        row("D", false, false, None, None),
    ];
    let (title, out) = stat_rows(&rows);
    assert!(title.contains("$2 to call -> $5 pot after you call"), "{title}");
    assert_eq!((out[0].gap, out[1].gap, out[2].gap), (1, 2, 0));
    assert!((out[0].think - 0.30).abs() < 1e-6 && (out[0].truth - 0.55).abs() < 1e-6);
    assert!(out[0].nums.contains("thinks 30%") && out[0].nums.contains("truth 55%"), "{}", out[0].nums);
    assert!(out[0].verdict.contains("$2 to call -> $5 pot after you call"));
    assert!(out[3].bar.is_empty() && out[3].think < 0.0 && out[3].truth < 0.0 && out[3].nums.is_empty());
}

#[test]
fn without_god_mode_only_the_persons_marker_and_no_truth() {
    hermetic_home();
    let mut rows = vec![row("Me", true, true, None, Some(0.33)), row("B", false, true, None, None)];
    for r in &mut rows {
        r.tells = "no data yet".into();
    }
    let (_t, out) = stat_rows(&rows);
    assert!((out[0].think - 0.33).abs() < 1e-6 && out[0].truth < 0.0 && out[0].gap == 0);
    assert!(out[1].think < 0.0 && out[1].nums.is_empty());
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
