// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::{branches::*, cfg::Cfg, pitframe::PitFrame, racecraft::Rc};
use std::path::Path;

fn cfg() -> Option<Cfg> {
    let p = std::env::var("RACER_AI_PIT_CFG").unwrap_or_else(|_| "/home/user/sgw/out/r3-ai/mzp.cfg.json".into());
    Path::new(&p).exists().then(|| Cfg::load(Path::new(&p)).unwrap())
}

#[test]
fn locate_inverts_world() {
    let Some(c) = cfg() else { return };
    let pf = PitFrame::from_cfg(&c).unwrap();
    for (s, d) in [(100.0, 0.0), (2000.0, 3.0), (5300.0, -4.5), (5600.0, 6.0)] {
        let (x, z, _) = pf.tworld(s, d);
        let (s2, d2, _) = pf.tlocate(x, z, 0);
        assert!((s2 - s).abs() < 0.05 && (d2 - d).abs() < 0.05, "({s}, {d}) -> ({s2}, {d2})");
    }
}

#[test]
fn stalls_follow_the_humans_and_one_gap() {
    let Some(c) = cfg() else { return };
    let pf = PitFrame::from_cfg(&c).unwrap();
    assert_eq!(pf.stall_k(1), 2); assert_eq!(pf.stall_k(3), 4);
    assert_eq!(pf.stall(1), pf.stall_at(2)); assert!(pf.stall(0).is_none()); assert!(pf.stall_at(-1).is_none());
}

#[test]
fn cool_down_takes_a_box_in_the_pit_window_only() {
    let Some(c) = cfg() else { return };
    let rc = Rc::new(&c); let pf = rc.pit.as_ref().unwrap(); let k = &rc.pk;
    let p = Pc { x: 0.0, z: 0.0, th: 0.0, v: 40.0, yaw: 0.0 };
    let out = |sg: f64, nb: usize| cool_step(k, cool::COOL, 0.0, p, None, (1.0, 0.0, 0.0), Some(pf), nb, 6, Some(PitP { sg, close: false, lsp: f64::NAN }));
    assert_eq!(out(k.pit_in - 100.0, 0).cool.0, cool::COOL);
    assert_eq!(out(k.pit_box + 1.0, 0).cool.0, cool::COOL);
    let o = out(k.pit_in - 30.0, 2); assert_eq!(o.cool.0, cool::PIT); assert_eq!(o.stall_of, Some(3)); assert_eq!(Some(o.cool.1), pf.stall(3).map(|s| s.0));
}

#[test]
fn repair_states_follow_the_pit_line() {
    let Some(c) = cfg() else { return };
    let rc = Rc::new(&c); let pf = rc.pit.as_ref().unwrap(); let mut k = rc.pk.clone_for_test();
    k.is_race = true;
    let p = Pc { x: 0.0, z: 0.0, th: 0.0, v: 0.0, yaw: 0.0 };
    let pit = |sg: f64| (Some(PitP { sg, close: true, lsp: 16.0 }), Some(PitW { wx: 1.0, wz: 0.0, pulling: false }));
    assert_eq!(repair_step(&k, rep::DT, 5.0, 10.0, false, p, pit(k.pit_in - 100.0), (0.0, 0.0, 0.0), Some(pf), 1, 6).rep.0, rep::DT);
    assert_eq!(repair_step(&k, rep::DT, 5.0, 10.0, false, p, pit(k.pit_in - 30.0), (0.0, 0.0, 0.0), Some(pf), 1, 6).rep, (rep::DTPIT, 10.0));
    let o = repair_step(&k, rep::LIMP, 5.0, 10.0, false, p, pit(k.pit_in - 30.0), (0.0, 0.0, 0.0), Some(pf), 2, 6); assert_eq!(o.rep.0, rep::RPIT); assert_eq!(Some(o.rep.1), pf.stall(2).map(|s| s.0));
    let at_box = pit(k.pit_box + 20.0); let t_box = k.pit_box + 20.0;
    let o = repair_step(&k, rep::RPIT, t_box, 10.0, false, p, at_box, (0.0, 0.0, 0.0), Some(pf), 1, 6); assert_eq!(o.rep, (rep::SERVICE, 10.0 + k.service_s));
    let o = repair_step(&k, rep::SERVICE, 18.0, 17.9, false, p, at_box, (0.0, 0.0, 0.0), Some(pf), 1, 6); assert_eq!(o.rep.0, rep::SERVICE); assert!(!o.serviced);
    let o = repair_step(&k, rep::SERVICE, 18.0, 18.0, false, p, at_box, (0.0, 0.0, 0.0), Some(pf), 1, 6); assert_eq!(o.rep.0, rep::PITOUT); assert!(o.serviced);
    let past = pit(k.pit_end + 50.0);
    let o = repair_step(&k, rep::DTPIT, 5.0, 10.0, false, p, past, (0.0, 0.0, 0.0), Some(pf), 1, 6); assert!(o.serve); assert_eq!(o.rep.0, rep::PITOUT);
    let o = repair_step(&k, rep::RPIT, t_box, 10.0, true, p, at_box, (0.0, 0.0, 0.0), Some(pf), 1, 6); assert_eq!(o.draw, Draw::PracticePause);
}
