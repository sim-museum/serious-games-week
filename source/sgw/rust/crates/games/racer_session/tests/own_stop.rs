// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{Session, SessionOpts};
use std::path::PathBuf;

fn roots() -> (PathBuf, PathBuf) {
    (PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into())),
     PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into())))
}

#[test]
fn damage_from_contacts_and_your_own_stop() {
    let (tracks, packd) = roots();
    unsafe { std::env::set_var("RACER_LIMP_MS", "5"); std::env::set_var("RACER_PIT_LOG", "1"); }
    let mut s = Session::from_data(&tracks, &tracks, "spa67", Some(&packd.join("spa67.glue")), "Lotus", 6, SessionOpts { ai_pct: Some(76.0), ..Default::default() }).unwrap();
    for _ in 0..4000 { let i = s.autodrive_next(); s.step(&i); }
    let limps: Vec<&String> = s.pitx.lines.iter().filter(|l| l.contains("repair limp")).collect();
    assert!(!limps.is_empty(), "an AI car limps from a real contact: ledger {:?}", s.ledger.abs);
    let total_hits: i64 = s.ledger.abs.values().map(|a| a.1).sum();
    assert!(total_hits >= 2, "contacts were counted: {:?}", s.ledger.abs);
    assert!(limps.iter().all(|l| !l.contains("test hook")), "no hook involved");
    unsafe { std::env::remove_var("RACER_LIMP_MS"); std::env::set_var("RACER_DMG_AT", "20:0:0.3"); std::env::set_var("RACER_AD_PACE", "0.8"); std::env::set_var("RACER_AD_PROFILE", "plan"); }
    for julia in [false, true] {
        if julia { unsafe { std::env::set_var("RACER_PITBOX", "julia"); } }
        let mut s = Session::from_data(&tracks, &tracks, "monza", Some(&packd.join("monza.glue")), "Lotus", 6, SessionOpts::default()).unwrap();
        assert_eq!(s.race.pits.as_ref().unwrap().own.is_some(), !julia);
        let start_l = s.fuel.as_ref().unwrap().start_l;
        let (mut t_serv, mut t_done, mut dmg_at_done, mut litres_at_done, mut min_l) = (None, None, f64::NAN, f64::NAN, f64::INFINITY);
        for _ in 0..(60 * 215) {
            let i = s.autodrive_next(); s.step(&i);
            min_l = min_l.min(s.fuel.as_ref().unwrap().litres);
            let st = s.race.pits.as_ref().unwrap().p.st; let t = s.player.car.t;
            if st == 1 && t_serv.is_none() { t_serv = Some(t); }
            if st == 2 && t_done.is_none() { t_done = Some(t); dmg_at_done = s.pre.damage.iter().sum(); litres_at_done = s.fuel.as_ref().unwrap().litres; }
        }
        let (a, b) = (t_serv.expect("your service began"), t_done.expect("your service finished"));
        let want = if julia { 8.0 } else { racer_race::pit::repair_secs(0.3) };
        assert!((b - a - want).abs() < 0.05, "the service takes {want} s: {}", b - a);
        assert_eq!(dmg_at_done, 0.0, "damage repaired");
        if julia {
            assert!(litres_at_done > start_l - 1e-3 && min_l < start_l - 0.3, "the tank burnt down and was refilled: start {start_l} at done {litres_at_done} min {min_l}");
        } else {
            assert!(litres_at_done < start_l - 0.3, "the own-stall rule repairs the damage only: the tank is not refilled ({start_l} -> {litres_at_done})");
            let o = s.race.pits.as_ref().unwrap().own.as_ref().unwrap();
            assert_eq!(o.stops.len(), 1); assert!(o.stops[0].done && (o.stops[0].dmg - 0.3).abs() < 1e-9);
            assert!(s.pitx.lines.iter().any(|l| l.contains("stopped in your stall (stall_0)")), "{:?}", s.pitx.lines);
            let rep = s.pit_report();
            assert!(rep.contains("pit_stop_1") && rep.contains("damage 0.30 repaired in 17.5 s"), "{rep}");
            println!("own-stall stop on Monza: {}", rep.trim());
        }
    }
    unsafe { std::env::remove_var("RACER_PITBOX"); }
}
