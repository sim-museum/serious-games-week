// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_gd::Vec3;
use vu_sim::match_::consts::*;
use vu_sim::match_::{Match, Phase};
use vu_sim::var::Dict;

fn pickup(seed: i64, human: bool, nh: bool) -> Match {
    let mut m = Match::new(seed, if human { 0 } else { -1 });
    m.async_ai = false;
    m.natural_wind = true;
    m.adapt_d = true;
    m.def_model = true;
    m.cont_cuts = true;
    m.pk_mix = true;
    m.def_by_stick = true;
    m.own_want = true;
    m.auto_def = [true, false];
    m.set_qualities(true);
    m.set_real_pace(true);
    m.realism_1217 = true;
    m.zonebeat = true;
    m.ez_rules = true;
    m.zonec = true;
    m.no_hammers = [true, nh];
    m.thrower_ctrl = human;
    m.apply_wind_setting();
    m.start_pickup(false);
    m.apply_wind_setting();
    m
}

#[derive(Default, Debug)]
struct Count {
    ai: i64,
    ai_hammers: i64,
    ai_blades: i64,
    ai_scoobers: i64,
    h_hammers: i64,
    swat: [i64; 2],
    h_contests: [i64; 2],
}

fn play(seed: i64, human: bool, nh: bool, secs: f64) -> Count {
    let mut m = pickup(seed, human, nh);
    let mut c = Count::default();
    let mut was = m.phase;
    let mut held: Option<f64> = None;
    let mut k = 0usize;
    let mut contested0 = (0i64, 0i64);
    let mut by_human = false;
    for _ in 0..(secs / DT) as usize {
        if m.phase == Phase::OVER {
            break;
        }
        if human && m.phase == Phase::HOLD && m.holder.is_some() && m.is_human(m.offence) && !m.ai_holds() {
            let t = *held.get_or_insert(m.clock);
            if m.clock - t > 1.2 {
                let h = m.holder.unwrap();
                let mates: Vec<usize> = m.teams[m.offence as usize].iter().copied().filter(|&q| q != h && !m.pl[q].benched).collect();
                if !mates.is_empty() {
                    k += 1;
                    let to = mates[k % mates.len()];
                    let opts = Dict::new();
                    opts.set("to", Some(to));
                    if m.user_throw_opts(m.pl[to].pos, "hammer", opts) {
                        held = None;
                    }
                }
            }
        } else {
            held = None;
        }
        m.step(DT);
        if was == Phase::HOLD && m.phase == Phase::FLIGHT && !m.is_pull {
            let kind = m.release.as_ref().map_or(String::new(), |r| r.borrow().kind.clone());
            by_human = m.human_threw;
            contested0 = (m.rs.contested, m.rs.contest_recv);
            if by_human {
                c.h_hammers += (kind == "hammer") as i64;
            } else {
                c.ai += 1;
                c.ai_hammers += (kind == "hammer") as i64;
                c.ai_blades += (kind == "blade") as i64;
                c.ai_scoobers += (kind == "scoober") as i64;
            }
        }
        if was == Phase::FLIGHT && m.phase != Phase::FLIGHT && by_human {
            c.h_contests[0] += m.rs.contested - contested0.0;
            c.h_contests[1] += m.rs.contest_recv - contested0.1;
        }
        was = m.phase;
    }
    c.swat = m.jb.swat;
    c
}

#[test]
fn no_computer_hammer_with_the_setting() {
    let mut on = Count::default();
    let mut off = Count::default();
    for seed in 1..=3 {
        let a = play(seed, false, true, 240.0);
        let b = play(seed, false, false, 240.0);
        for (t, x) in [(&mut on, a), (&mut off, b)] {
            t.ai += x.ai;
            t.ai_hammers += x.ai_hammers;
            t.ai_blades += x.ai_blades;
            t.ai_scoobers += x.ai_scoobers;
        }
    }
    eprintln!("pickup, the computer's throws: setting on {on:?}; off {off:?}");
    assert!(on.ai > 100 && off.ai > 100, "{on:?} {off:?}");
    assert_eq!(on.ai_hammers, 0, "the computer threw a hammer with No hammers on");
    assert!(off.ai_hammers > 0, "pickup's bundle without the setting: no hammer at all? {off:?}");
    assert!(on.ai_blades + on.ai_scoobers > 0, "No hammers on: the computer threw no blade and no scoober {on:?}");
}

#[test]
fn no_hammer_rows_keep_the_blade_and_the_scoober() {
    let v = Match::no_hammer_rows(Match::bundle_rows());
    assert!(v.iter().all(|r| !Match::is_hammer_row(r)), "{v:?}");
    assert!(v.contains(&"k_blade") && v.contains(&"k_scoober"), "{v:?}");
    for r in ["k_blade", "k_scoober"] {
        let ko = vu_sim::throw_bundle::opts_for(&vu_sim::throw_bundle::row(r), 0.0, "backhand", 10.0);
        assert_ne!(&*ko.at(0).s(), "hammer", "{r} flies as a hammer");
    }
    assert_eq!(v.len(), Match::bundle_rows().len() - 2);
}

#[test]
fn a_humans_hammer_is_likely_batted_away() {
    let mut on = Count::default();
    let mut off = Count::default();
    for seed in 1..=4 {
        let a = play(seed, true, true, 300.0);
        let b = play(seed, true, false, 300.0);
        for (t, x) in [(&mut on, a), (&mut off, b)] {
            t.h_hammers += x.h_hammers;
            t.swat[0] += x.swat[0];
            t.swat[1] += x.swat[1];
            t.h_contests[0] += x.h_contests[0];
            t.h_contests[1] += x.h_contests[1];
        }
    }
    eprintln!("the human's hammers: setting on {on:?}; off {off:?}");
    assert!(on.h_hammers >= 20, "too few hammers thrown: {on:?}");
    assert!(on.swat[0] >= 8, "too few hammers contested with the setting: {on:?}");
    assert!(on.swat[1] as f64 >= 0.7 * on.swat[0] as f64, "the defence won {} of {}", on.swat[1], on.swat[0]);
    assert_eq!(off.swat, [0, 0], "no swat rule without the setting");
    let recv_off = off.h_contests[1] as f64 / off.h_contests[0].max(1) as f64;
    let recv_on = on.h_contests[1] as f64 / on.h_contests[0].max(1) as f64;
    assert!(recv_on + 0.1 < recv_off, "the receiver's share: on {recv_on:.2}, off {recv_off:.2}");
    let _ = Vec3::ZERO;
}
