// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{startpack, Session, SessionOpts};
use racer_sim::world::Input;
use std::path::PathBuf;

struct Run { overlaps: u64, contacts: u64, min_dist: f64, ai_dist: Vec<f64> }

fn spd(s: &Session, k: usize) -> f64 { if k == 0 { s.player.car.v } else { s.ai[k - 1].car.v } }

fn run(simple: bool, secs: f64, park: bool) -> Option<Run> {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()));
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home.join("sgw/SAT/jrpkg/data/gamedata"));
    let dir = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home.join("sgw/SAT/racer/start"));
    let tracks = data.join("tracks");
    if !tracks.join("watglen").is_dir() { eprintln!("no game data: skipped"); return None; }
    let glue = startpack::find_glue(&dir, "watglen");
    let mut s = Session::from_data(&data, &tracks, "watglen", glue.as_deref(), "Lotus", 5, SessionOpts { no_stall_start: true, simple_ai: simple, ..Default::default() }).expect("session");
    s.race.cfg.laps_r = 5; s.rc.pk.race_laps = 5;
    s.aid.on = !park;
    let (cl, cw) = (s.rc.k.car_l, s.rc.k.car_w);
    let total = s.cline.total;
    let i = Input { throttle: 0.0, brake: if park { 1.0 } else { 0.0 }, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true };
    let n = s.ai.len();
    let mut prev: Vec<f64> = vec![f64::NAN; n]; let mut dist = vec![0.0; n];
    let (mut overlaps, mut t_go, mut min_dist) = (0u64, f64::NAN, f64::INFINITY);
    for _ in 0..200_000 {
        s.step(&i);
        if !s.race.go { continue; }
        let t = s.player.car.t;
        if t_go.is_nan() { t_go = t; }
        if t - t_go > secs { break; }
        let mut pos: Vec<(f64, f64)> = vec![racer_session::proj::project(&s.cline, s.player.car.x, s.player.car.z, None)];
        for (k, a) in s.ai.iter().enumerate() {
            let p = racer_session::proj::project(&s.cline, a.car.x, a.car.z, None);
            if !prev[k].is_nan() { let d = (p.0 - prev[k] + total / 2.0).rem_euclid(total) - total / 2.0; if d.abs() < 50.0 { dist[k] += d; } }
            prev[k] = p.0; pos.push(p);
        }
        let xz: Vec<(f64, f64)> = std::iter::once((s.player.car.x, s.player.car.z)).chain(s.ai.iter().map(|a| (a.car.x, a.car.z))).collect();
        for a in 0..pos.len() { for b in a + 1..pos.len() {
            let ds = (pos[a].0 - pos[b].0 + total / 2.0).rem_euclid(total) - total / 2.0;
            if ds.abs() < cl && (pos[a].1 - pos[b].1).abs() < cw {
                overlaps += 1;
                if overlaps <= 4 { eprintln!("  overlap t {:.1}: car {a} s {:.0} lat {:.2} v {:.1} / car {b} s {:.0} lat {:.2} v {:.1}", t - t_go, pos[a].0, pos[a].1, spd(&s, a), pos[b].0, pos[b].1, spd(&s, b)); }
            }
            min_dist = min_dist.min(((xz[a].0 - xz[b].0).powi(2) + (xz[a].1 - xz[b].1).powi(2)).sqrt());
        } }
    }
    Some(Run { overlaps, contacts: s.stats.player_contacts, min_dist, ai_dist: dist })
}

#[test]
fn the_simple_field_laps_and_keeps_off_each_other_and_you() {
    let secs = std::env::var("RACER_SIMPLE_AI_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(150.0);
    let Some(simple) = run(true, secs, false) else { return };
    let full = run(false, secs, false).unwrap();
    let parked = run(true, secs, true).unwrap();
    let full_parked = run(false, secs, true).unwrap();
    for (nm, r) in [("simple", &simple), ("full", &full), ("simple, you parked on the grid", &parked), ("full, you parked on the grid", &full_parked)] {
        eprintln!("{nm}: {} overlapping frames, {} contacts with you, closest centres {:.2} m, each car's distance {:?}", r.overlaps, r.contacts, r.min_dist,
            r.ai_dist.iter().map(|d| d.round()).collect::<Vec<_>>());
    }
    assert!(simple.ai_dist.iter().all(|d| *d > 3000.0), "every simple car laps: {:?}", simple.ai_dist);
    assert_eq!(simple.overlaps, 0, "no two cars' bodies overlap");
    assert_eq!(simple.contacts, 0, "the simple field never runs into you");
    assert!(parked.ai_dist.iter().all(|d| *d > 3000.0), "the field laps round your parked car: {:?}", parked.ai_dist);
    assert!(parked.overlaps == 0 && parked.contacts == 0, "the simple field steps round your parked car (the full field nudges it today)");
}
