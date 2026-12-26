// SPDX-License-Identifier: MPL-2.0

use crate::e2e_pads::Win;
use vu_sim::key_throw::keys as gk;
use vu_sim::match_::consts::Phase;

fn key(w: &mut Win, code: i64, down: bool) {
    w.h.push_key(code, down, false, false, false, false);
    w.frame();
}

fn tap_key(w: &mut Win, code: i64) {
    key(w, code, true);
    key(w, code, false);
}

fn start(w: &mut Win, what: &str) {
    let mut c = crate::ui::Ctx { h: &mut w.h, sim: &mut w.sim, cam: &mut w.cam };
    crate::ui::menu::choose(&mut w.ui, &mut c, what);
    w.frame();
}

fn still(m: &vu_sim::match_::Match) -> bool {
    m.phase == Phase::HOLD && m.holder.is_some() && m.windup_left <= 0.0 && m.pending.is_none() && m.pick_left <= 0.0 && m.faking <= 0.0
}

fn to_aim(w: &mut Win) {
    if w.until(2400, |w| w.h.pad.aiming && w.sim.m.human_holds() && still(&w.sim.m)) {
        return;
    }
    assert!(w.until(20000, |w| still(&w.sim.m)), "a hold comes");
    let t = w.h.pad.team_of(&w.sim.m);
    let m = &mut w.sim.m;
    m.offence = t;
    let mine = if m.own_on() { m.own_of(t) } else { None };
    let p = mine.unwrap_or_else(|| m.teams[t as usize].iter().copied().find(|&q| !m.pl[q].benched).unwrap());
    m.take_(Some(p));
    m.switch_human();
    assert!(w.until(300, |w| w.h.pad.aiming && w.sim.m.human_holds() && still(&w.sim.m)), "the human holds and aims");
}

fn two_open(w: &mut Win) {
    let m = &mut w.sim.m;
    let h = m.holder.unwrap();
    let t = m.pl[h].team as usize;
    let d = m.dir[t] as f32;
    let hp = m.pl[h].pos;
    let mates: Vec<usize> = m.teams[t].iter().copied().filter(|&q| q != h && !m.pl[q].benched).take(2).collect();
    for (k, q) in mates.into_iter().enumerate() {
        m.pl[q].pos = vu_gd::Vec3::f32(hp.x + d * 9.0, 0.0, hp.z + if k == 0 { 7.0 } else { -7.0 });
    }
    let mk = m.marker_();
    for q in m.teams[1 - t].clone() {
        if Some(q) != mk {
            m.pl[q].pos.x -= d * 40.0;
        }
    }
}

fn next_cut_cycles(w: &mut Win, code: i64, what: &str) {
    to_aim(w);
    w.sim.m.pick_left = 0.0;
    two_open(w);
    let before = (w.h.pad.snapped, w.h.pad.aim);
    tap_key(w, code);
    let first = (w.h.pad.snapped, w.h.pad.aim);
    assert!(w.h.pad.aim_set, "{what}: the aim set by the next cut (note {:?}, snapped {:?}, targets {:?})", w.h.key_note, w.h.pad.snapped, crate::pad::targets(&mut w.sim.m).iter().map(|t| (t.who, t.open)).collect::<Vec<_>>());
    assert!(first.0.is_some(), "{what}: locked on (before {before:?}, note {:?})", w.h.key_note);
    assert_ne!(first.1, before.1, "{what}: the target moved with the lock");
    assert_eq!(w.sim.m.human_aim, w.h.pad.aim, "{what}: the field's green target is the lock's");
    assert!(w.sim.m.human_aiming, "{what}: the green target shown");
    tap_key(w, code);
    let second = (w.h.pad.snapped, w.h.pad.aim);
    assert!(second.0.is_some() && second.0 != first.0, "{what}: the next press, the next cut ({first:?} {second:?})");
}

#[test]
fn keypad_enter_locks_the_next_cut_in_single_player() {
    for what in ["game", "windy game", "pickup", "breakaway"] {
        let mut w = Win::new(&format!("tuemp_ent_{}", what.replace(' ', "_")), &[], "full", "", true);
        match what {
            "game" => {}
            "windy game" => w.sim.m.wind_mode = "gusting".into(),
            "pickup" => start(&mut w, "pickup"),
            _ => start(&mut w, "p_breakaway"),
        }
        next_cut_cycles(&mut w, gk::KP_ENTER, what);
    }
}

#[test]
fn n_and_enter_lock_the_next_cut_too() {
    for (code, name) in [(crate::input::kc::N, "N"), (crate::input::kc::ENTER, "Enter")] {
        let mut w = Win::new(&format!("tuemp_n_{name}"), &[], "full", "", true);
        next_cut_cycles(&mut w, code, name);
    }
}

#[test]
fn a_click_on_a_roster_row_or_the_plan_view_finds_the_player() {
    use bevy::prelude::{Vec2, Vec3};
    crate::args::init(true);
    let mut m = vu_sim::match_::Match::new(3, 0);
    crate::input::setup_match(&mut m);
    let all = crate::pick::pickables(&m);
    let (a, b) = (all[0].clone(), all[3].clone());
    crate::pick::screen_rows(vec![(Vec2::new(18.0, 100.0), Vec2::new(430.0, 16.0), a.clone()), (Vec2::new(18.0, 116.0), Vec2::new(430.0, 16.0), b.clone())]);
    assert_eq!(crate::pick::pick_hit(&m, Vec2::new(200.0, 108.0)), Some(a.clone()), "the first row");
    assert_eq!(crate::pick::pick_hit(&m, Vec2::new(60.0, 124.0)), Some(b.clone()), "the second row");
    crate::pick::screen_rows(vec![]);
    let (o, mw, mh, r, f, across, along) = (Vec2::new(20.0, 600.0), 111.0f32, 300.0f32, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0), 37.0f32, 100.0f32);
    crate::pick::screen_map(o, mw, mh, r, f, across, along);
    let q = crate::pick::pos(&m, &b);
    let q = Vec3::new(q.x as f32, 0.0, q.z as f32);
    let at = o + Vec2::new((0.5 + q.dot(r) / across) * mw, (0.5 - q.dot(f) / along) * mh);
    let got = crate::pick::pick_hit(&m, at + Vec2::new(2.0, -1.0)).expect("a player at her dot");
    assert_eq!(crate::pick::pos(&m, &got), crate::pick::pos(&m, &b), "the dot's player");
    assert!(crate::pick::pick_hit(&m, Vec2::new(1500.0, 20.0)).is_none(), "nothing far from every dot and row");
    for e in all {
        assert_eq!(crate::pick::code_entry(crate::pick::entry_code(&e)), Some(e.clone()));
    }
}
