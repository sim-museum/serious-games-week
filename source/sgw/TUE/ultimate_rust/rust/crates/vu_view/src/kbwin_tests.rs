// SPDX-License-Identifier: MPL-2.0

use crate::e2e_pads::Win;
use bevy::input::gamepad::GamepadButton as Gb;
use iq_pad::hints::{terms, InputKind};
use vu_sim::key_throw::keys as gk;
use vu_sim::match_::{Match, Phase};
use vu_sim::throw_bundle as tb;

const SHIFT: i64 = 4194325;
const DT: f64 = vu_sim::match_::consts::DT;

fn key(w: &mut Win, code: i64, down: bool) {
    w.h.push_key(code, down, false, false, code == SHIFT && down, false);
    w.frame();
}

fn tap_key(w: &mut Win, code: i64) {
    key(w, code, true);
    key(w, code, false);
}

fn holds_still(m: &mut Match) -> bool {
    m.phase == Phase::HOLD && m.human_holds() && m.windup_left <= 0.0 && m.faking <= 0.0
}

fn bundle(w: &mut Win, what: &str) -> crate::ribbon::RibbonState {
    let mut c = crate::ui::Ctx { h: &mut w.h, sim: &mut w.sim, cam: &mut w.cam };
    crate::ui::menu::choose(&mut w.ui, &mut c, what);
    let mut st = crate::ribbon::RibbonState::default();
    for _ in 0..3000 {
        if w.h.pad.aiming && holds_still(&mut w.sim.m) {
            break;
        }
        w.sim.m.pr_hold = false;
        w.sim.m.pr_wait_start = false;
        w.ui.dialog_up = false;
        w.frame();
        crate::ribbon::ttb_view(&mut st, &mut w.h, &mut w.sim.m, DT);
    }
    assert!(w.h.pad.aiming && holds_still(&mut w.sim.m), "{what}: the human holds and aims (phase {:?})", w.sim.m.phase);
    crate::ribbon::ttb_view(&mut st, &mut w.h, &mut w.sim.m, DT);
    w.sim.m.ttb_work(0.0, false);
    assert!(w.sim.m.ttb_ready(), "{what}: every flight worked out");
    st
}

fn row_ids(m: &mut Match, f: impl Fn(&mut Match, i64) -> bool) -> Vec<String> {
    let rows = tb::rows();
    (0..m.ttb_rows.len() as i64).filter(|&i| f(m, i)).map(|i| rows.at(i).dict().at("id").s().to_string()).collect()
}

fn live(m: &mut Match, i: i64) -> bool {
    m.ttb_live(i).has(&vu_sim::var::Var::Bool(true))
}

fn index_of(id: &str) -> i64 {
    let rows = tb::rows();
    (0..rows.len() as i64).find(|&i| &*rows.at(i).dict().at("id").s() == id).unwrap()
}

fn table_texts(w: &mut Win) -> Vec<String> {
    let mut cv = crate::ui::canvas::Canvas::new(bevy::prelude::Vec2::new(1600.0, 900.0));
    let mut c = crate::ui::Ctx { h: &mut w.h, sim: &mut w.sim, cam: &mut w.cam };
    crate::ui::ttb::draw(&mut c, &mut cv);
    crate::ui::room::row_texts(&cv)
}

#[test]
fn keyboard_modes_bundle_has_its_own_throws_and_the_fakes() {
    tb::set_udbh_on(false);
    let mut w = Win::new("kbwin_ttb_kbd", &[], "full", "", true);
    bundle(&mut w, "ttb_adv");
    assert_eq!(crate::ribbon::ttb_device_of(&w.h), "kbd");
    let m = &mut w.sim.m;
    assert_eq!(m.ttb_device, "kbd");
    let own_live = row_ids(m, |m, i| tb::rows().at(i).dict().at("id").s().starts_with("k_") && live(m, i));
    let own_goals = row_ids(m, |m, i| tb::rows().at(i).dict().at("id").s().starts_with("k_") && m.ttb_goal(i));
    assert!(!own_live.is_empty(), "some of the keyboard's own throws reach the basket");
    assert_eq!(own_goals, own_live, "the keyboard's own throws are goals wherever they reach");
    let pad_rows = row_ids(m, |m, i| {
        let r = tb::rows().at(i).dict();
        tb::made_with(&r, "pad") && &*r.at("id").s() != "udbh" && live(m, i)
    });
    let pad_goals = row_ids(m, |m, i| tb::made_with(&tb::rows().at(i).dict(), "pad") && m.ttb_goal(i));
    assert_eq!(pad_goals, pad_rows, "the gamepad's rows the number pad makes are goals still");
    assert!(m.ttb_fakes_on(), "the fakes are goals");
    let ids: Vec<&str> = m.ttb_fakes.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(ids, crate::variety::FAKES.iter().map(|f| f.0).collect::<Vec<_>>());
    let c = m.ttb_count();
    assert_eq!((c.at(0).i(), c.at(1).i()), (0, (pad_goals.len() + own_goals.len() + 8) as i64), "made of goals");
    let seen = table_texts(&mut w);
    for t in &seen {
        terms::assert_for(InputKind::KeyboardMouse, "the bundle's table", t);
    }
    assert!(seen.iter().any(|t| t == "top row: H on, then 1"), "{seen:?}");
    assert!(seen.iter().any(|t| t == "Fake: backhand") && seen.iter().any(|t| t == "Shift + ←"), "{seen:?}");
    assert!(!seen.iter().any(|t| t.contains(", click")), "no mouse recipe in keyboard mode: {seen:?}");
    let tries = w.sim.m.ttb_tries;
    key(&mut w, SHIFT, true);
    tap_key(&mut w, gk::LEFT);
    key(&mut w, SHIFT, false);
    assert!(w.sim.m.ttb_fakes.iter().any(|f| f.0 == "fake_bh" && f.1), "Shift + ←: the backhand fake made ({:?})", w.sim.m.ttb_fakes);
    assert_eq!(w.sim.m.ttb_count().at(0).i(), 1);
    assert_eq!(w.sim.m.ttb_tries, tries + 1, "a press");
    assert!(w.until(600, |w| holds_still(&mut w.sim.m)), "the fake ends");
    tap_key(&mut w, gk::KP_5);
    assert!(w.sim.m.ttb_fakes.iter().any(|f| f.0 == "fake_pivot" && f.1), "5: the pivot fake made ({:?})", w.sim.m.ttb_fakes);
    assert!(w.until(600, |w| holds_still(&mut w.sim.m)), "the fake ends");
    let own = own_goals[0].clone();
    let (code, mods): (i64, &[i64]) = match own.as_str() {
        "k_high_bh" => (49, &[72]),
        "k_high_fh" => (50, &[72]),
        "k_io_bh" => (49, &[SHIFT]),
        "k_io_fh" => (50, &[SHIFT]),
        "k_blade" => (52, &[]),
        "k_scoober" => (53, &[]),
        "k_push" => (54, &[]),
        _ => (56, &[]),
    };
    for &k in mods {
        if k == SHIFT { key(&mut w, SHIFT, true) } else { tap_key(&mut w, k) }
    }
    tap_key(&mut w, code);
    let i = index_of(&own);
    let done = w.sim.m.ttb_rows.at(i).dict().at("done").arr();
    assert!(done.at(0).truthy(), "{own}: made from the top row");
}

#[test]
fn a_gamepads_bundle_is_unchanged() {
    tb::set_udbh_on(false);
    let mut w = Win::new("kbwin_ttb_pad", &["Xbox 360 Controller"], "full", "", false);
    bundle(&mut w, "ttb_adv");
    let m = &mut w.sim.m;
    assert_eq!(m.ttb_device, "pad");
    assert!(!m.ttb_fakes_on() && m.ttb_fakes.is_empty(), "no fakes as goals");
    let goals = row_ids(m, |m, i| m.ttb_goal(i));
    assert!(!goals.is_empty() && goals.iter().all(|id| !id.starts_with("k_")), "the gamepad's rows only: {goals:?}");
    let pad_live = row_ids(m, |m, i| tb::made_with(&tb::rows().at(i).dict(), "pad") && &*tb::rows().at(i).dict().at("id").s() != "udbh" && live(m, i));
    assert_eq!(goals, pad_live);
    assert_eq!(m.ttb_count().at(1).i(), goals.len() as i64);
    let tries = m.ttb_tries;
    w.bevy.button(&mut w.h, 0, Gb::South, true);
    w.frame();
    w.bevy.button(&mut w.h, 0, Gb::South, false);
    w.frame();
    assert_eq!(w.sim.m.ttb_tries, tries, "A alone (the pivot fake) is no bundle press");
    assert_eq!(w.sim.m.ttb_count().at(0).i(), 0);
}

#[test]
fn keyboard_modes_basic_bundle_stays_the_six() {
    let mut w = Win::new("kbwin_ttb_basic", &[], "full", "", true);
    bundle(&mut w, "ttb");
    let m = &mut w.sim.m;
    assert_eq!(m.ttb_device, "kbd");
    assert!(!m.ttb_fakes_on());
    let goals = row_ids(m, |m, i| m.ttb_goal(i));
    assert!(goals.iter().all(|id| vu_sim::match_::consts::TTB_BASIC.contains(&id.as_str())), "{goals:?}");
}

#[test]
fn windows_first_person_switch_is_l3_held() {
    for windows in [true, false] {
        let mut w = Win::new("kbwin_l3", &["Xbox 360 Controller"], "full", "", false);
        w.h.pad.camera_on_l3 = windows;
        let mut c = crate::ui::Ctx { h: &mut w.h, sim: &mut w.sim, cam: &mut w.cam };
        crate::ui::menu::choose(&mut w.ui, &mut c, "pickup");
        w.frame();
        assert!(w.until(20000, |w| holds_still(&mut w.sim.m)), "a hold");
        let t = w.h.pad.team_of(&w.sim.m);
        {
            let m = &mut w.sim.m;
            m.offence = t;
            let p = m.teams[t as usize].iter().copied().find(|&q| !m.pl[q].benched).unwrap();
            m.take_(Some(p));
            m.switch_human();
        }
        assert!(w.until(300, |w| w.h.pad.aiming && holds_still(&mut w.sim.m)), "aiming");
        w.h.head_mode = true;
        let cams = w.h.out.cam_next;
        let was = w.h.head_stick;
        w.bevy.button(&mut w.h, 0, Gb::LeftThumb, true);
        w.frame();
        if windows {
            assert_eq!(w.h.head_stick, was, "Windows: not on the press");
            for _ in 0..(crate::pad::LOOK_HOLD / DT) as usize + 2 {
                assert!(!w.h.pad.l3_down, "the pad does not hear the held L3");
                w.frame();
            }
        }
        assert_ne!(w.h.head_stick, was, "windows {windows}: L3 held switches the left stick");
        w.bevy.button(&mut w.h, 0, Gb::LeftThumb, false);
        w.frame();
        assert_ne!(w.h.head_stick, was, "windows {windows}: letting go switches nothing back");
        assert_eq!(w.h.out.cam_next, cams, "windows {windows}: the switch is not the camera");
        assert!(w.h.l3_look.is_none());
        if windows {
            let was = w.h.head_stick;
            w.h.pad.aiming = false;
            w.bevy.button(&mut w.h, 0, Gb::LeftThumb, true);
            w.bevy.button(&mut w.h, 0, Gb::LeftThumb, false);
            w.frame();
            assert_eq!(w.h.head_stick, was, "a short L3 switches nothing");
            assert_eq!(w.h.out.cam_next, cams + 1, "a short L3 is L3's own: the camera");
        }
    }
}

#[test]
fn help_calibration_and_hints_agree_on_the_camera() {
    let cam = crate::pad::CAMERA.pad.unwrap();
    let rows = crate::ui::screens::HELP_ROWS;
    let help = rows.iter().find(|r| r.0.starts_with("Camera")).unwrap();
    assert!(help.1.starts_with(cam), "help {:?}, hints {cam}", help.1);
    assert!(rows.iter().all(|r| !r.1.contains("Back (tap)")));
    let eyes = rows.iter().find(|r| r.0 == "Your own eyes: look round").unwrap();
    assert!(eyes.1.contains(crate::pad::RECENTRE.pad.unwrap()), "{:?}", eyes.1);
    assert!(rows.iter().any(|r| r.1 == crate::pad::LOOK_SWITCH.pad.unwrap() && r.2 == "."), "the switch's row");
    for win in [false, true] {
        let cam = crate::pad::camera_ctl(win).pad.unwrap();
        let guide = crate::ui::calib::step_label("guide", "", win);
        assert!(guide.contains("the camera"), "{guide}");
        assert_eq!(guide.contains("the camera is L3"), cam == "L3", "{guide}");
        let l3 = crate::ui::calib::step_label("l3", "L3 as it was", win);
        assert_eq!(l3.contains("the camera"), win, "{l3}");
        let r3 = crate::ui::calib::step_label("r3", "R3 as it was", win);
        assert_eq!(r3.contains("recentre"), win, "{r3}");
    }
}
