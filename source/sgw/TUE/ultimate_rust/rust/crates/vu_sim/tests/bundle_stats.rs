// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use std::collections::BTreeMap;
use vu_sim::match_::bundle::BUNDLE_27;
use vu_sim::match_::consts::DT;
use vu_sim::match_::Match;

fn pickup(seed: i64, realism: bool) -> Match {
    let mut m = Match::new(seed, -1);
    m.async_ai = false;
    m.natural_wind = true;
    m.adapt_d = true;
    m.def_model = true;
    m.cont_cuts = true;
    m.set_qualities(true);
    m.set_real_pace(true);
    m.realism_1217 = realism;
    m.apply_wind_setting();
    m.start_pickup(false);
    m.apply_wind_setting();
    m
}

#[test]
fn bundle_draw_uniform() {
    let draws = |seed: i64| -> Vec<String> {
        let mut m = pickup(seed, true);
        assert!(m.bundle_on(), "pickup with the flag draws from the bundle");
        (0..270)
            .map(|_| {
                m.bundle_pick = None;
                m.bundle_row_(0)
            })
            .collect()
    };
    let mut n: BTreeMap<String, usize> = BTreeMap::new();
    let mut total = 0usize;
    for seed in 1..=200 {
        for r in draws(seed) {
            *n.entry(r).or_default() += 1;
            total += 1;
        }
    }
    assert_eq!(n.len(), 28, "every row drawn, nothing else: {n:?}");
    for row in BUNDLE_27.iter().copied().chain(["udbh"]) {
        let sh = *n.get(row).unwrap_or(&0) as f64 / total as f64;
        eprintln!("{row:>18} {:.2}%", 100.0 * sh);
        assert!((sh - 1.0 / 28.0).abs() < 0.005, "{row}: {:.2}% of the draws", 100.0 * sh);
    }
    assert_eq!(draws(7), draws(7), "the same seed, the same draws");
    let mut m = pickup(3, true);
    let a = m.bundle_row_(2);
    assert_eq!(m.bundle_row_(2), a);
    assert_eq!(m.bs.drawn.values().sum::<i64>(), 1);
}

fn play(m: &mut Match, secs: f64) {
    for _ in 0..(secs / DT) as usize {
        m.step(DT);
    }
}

#[test]
fn bundle_pickup_short() {
    vu_sim::fixes::enable_from_env();
    let mut a = pickup(5, true);
    play(&mut a, 180.0);
    let mut b = pickup(5, true);
    play(&mut b, 180.0);
    let n: i64 = a.bs.thrown.values().sum();
    eprintln!("{n} throws {:?}", a.bs.thrown);
    assert!(n >= 25, "throws in 3 min: {n}");
    assert!(a.bs.thrown.len() >= 15, "rows thrown: {:?}", a.bs.thrown);
    assert_eq!(a.bs.thrown, b.bs.thrown, "the same seed, the same throws");
    assert_eq!(a.stats.at("turnovers").i(), b.stats.at("turnovers").i());
    let mut off = pickup(5, false);
    play(&mut off, 120.0);
    assert!(off.bs.drawn.is_empty() && off.bs.thrown.is_empty(), "VU_REALISM=0: pickup as before");
    let mut g = Match::new(5, -1);
    g.async_ai = false;
    g.realism_1217 = true;
    g.set_real_pace(true);
    play(&mut g, 120.0);
    assert!(!g.bundle_on() && g.bs.drawn.is_empty(), "a full game: no bundle draw");
}
