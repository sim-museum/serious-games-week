// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::{startdata, Session, SessionOpts};
use racer_sim::world::Input;
use std::path::PathBuf;

fn roots() -> (PathBuf, PathBuf) {
    (PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into())),
     PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into())))
}

#[test]
fn pit_data_per_track() {
    let (tracks, packd) = roots();
    let mut built = vec![];
    for t in ["monza", "watglen", "spa67", "zandvort", "nurburg", "rouen"] {
        let glue = packd.join(format!("{t}.glue"));
        let ds = match startdata::build(&tracks, &tracks, t, if glue.exists() { Some(&glue) } else { None }, "Lotus", 6, &SessionOpts::default()) { Ok(d) => d, Err(e) => { eprintln!("  [{t}] no start: {e}"); continue } };
        let f = |k: &str| ds.cfg.m.get(k).and_then(|v| v.as_f64()).unwrap_or(f64::NAN);
        let stalls = ds.cfg.m.get("PIT_STALLS").and_then(|v| v.as_array()).map_or(0, |a| a.len());
        let has = ds.cfg.m.contains_key("pit_ref_S0");
        eprintln!("  [{t}] pit frame {} PIT_IN {} PIT_BOX {} PIT_END {} lap {} stalls {}  notes: {:?}", has, f("PIT_IN"), f("PIT_BOX"), f("PIT_END"), f("PIT_LAP_"), stalls, ds.notes.iter().filter(|n| n.contains("pit")).collect::<Vec<_>>());
        if has { built.push(t); }
    }
    assert!(built.contains(&"monza") && built.contains(&"watglen"), "Monza and Watkins Glen build their pit frames");
}

fn hat(s: &mut Session, frames: usize) { for _ in 0..frames { s.step(&Input { throttle: 0.0, brake: 1.0, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true }); } }

#[test]
fn the_pit_flow_on_monza_and_watkins_glen() { practice_field_leaves_its_stalls_and_returns_to_the_race(); a_black_flag_is_served_through_the_pit_lane_at_watkins_glen(); }

fn practice_field_leaves_its_stalls_and_returns_to_the_race() {
    let (tracks, packd) = roots();
    unsafe { std::env::set_var("JM_PRACTICE_OUT", "5,30"); std::env::set_var("JM_PRACTICE_LAPS", "1,1"); std::env::set_var("JM_PRACTICE_PAUSE", "4,4"); }
    let mut s = Session::from_data(&tracks, &tracks, "monza", Some(&packd.join("monza.glue")), "Lotus", 6, SessionOpts { practice: true, ..Default::default() }).unwrap();
    assert!(s.pitx.lines.iter().any(|l| l.contains("in stall_2") && l.contains("leaves at t 7.3")), "AI 1 parks in stall_2 and is released at 7.3 s: {:?}", s.pitx.lines);
    hat(&mut s, 60 * 80);
    let st = s.ai_states();
    assert!(st.iter().all(|f| f.0 != racer_ai::branches::rep::STALL), "all six released by 80 s: {:?}", st);
    assert!(st.iter().filter(|f| f.0 == 0).count() >= 4, "most are back in the race: {:?}", st);
}

fn a_black_flag_is_served_through_the_pit_lane_at_watkins_glen() {
    let (tracks, packd) = roots();
    unsafe { std::env::set_var("RACER_FLAG_AT", "5:2"); std::env::set_var("RACER_AD_PACE", "0.8"); std::env::set_var("RACER_AD_PROFILE", "plan"); }
    let mut s = Session::from_data(&tracks, &tracks, "watglen", Some(&packd.join("watglen.glue")), "Lotus", 6, SessionOpts::default()).unwrap();
    let mut served_at = None;
    for k in 0..(60 * 150) {
        let inp = s.autodrive_next();
        s.step(&inp);
        if k > 60 * 6 && served_at.is_none() && !s.race.inc.pending(2) { served_at = Some(s.player.car.t); }
    }
    assert!(served_at.is_some_and(|t| t > 30.0 && t < 150.0), "AI 2's drive-through was served: {served_at:?}");
}

#[test]
fn your_practice_starts_in_your_own_stall() {
    let (tracks, packd) = roots();
    for track in ["monza", "watglen"] {
        let mut s = Session::from_data(&tracks, &tracks, track, Some(&packd.join(format!("{track}.glue"))), "Lotus", 6, SessionOpts { practice: true, ..Default::default() }).unwrap();
        assert!(s.pitx.lines.iter().any(|l| l.contains("you start in your stall")), "{track}: {:?}", s.pitx.lines);
        let pf = s.rc.pit.as_ref().unwrap();
        let (sd, sl) = pf.stall_at(0).unwrap(); let w = pf.tworld(sd, sl);
        let p0 = (s.player.car.x, s.player.car.z);
        assert!(((p0.0 - w.0).powi(2) + (p0.1 - w.1).powi(2)).sqrt() < 1.0, "{track}: placed on your stall {:?} vs {:?}", p0, w);
        hat(&mut s, 120);
        let p1 = (s.player.car.x, s.player.car.z);
        assert!(((p1.0 - p0.0).powi(2) + (p1.1 - p0.1).powi(2)).sqrt() < 0.01, "{track}: held in the stall");
        let mut vmax = 0.0f64;
        for _ in 0..900 { s.step(&Input { throttle: 1.0, brake: 0.0, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true }); vmax = vmax.max(s.player.car.v); }
        assert!(s.pitx.lines.iter().any(|l| l.contains("you leave your stall")), "{track}: released");
        assert!(vmax > 10.0, "{track}: drove off, top speed {vmax}");
    }
}
