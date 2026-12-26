// SPDX-License-Identifier: MPL-2.0

use crate::e2e_pads::Win;
use crate::variety::{self, SAY_NONE, SAY_USED};
use bevy::input::gamepad::GamepadButton as Gb;
use vu_sim::key_throw::keys as gk;
use vu_sim::match_::Phase;

const SHIFT: i64 = 4194325;

fn start(w: &mut Win, what: &str) {
    let mut c = crate::ui::Ctx { h: &mut w.h, sim: &mut w.sim, cam: &mut w.cam };
    crate::ui::menu::choose(&mut w.ui, &mut c, what);
    w.frame();
}

fn to_aim(w: &mut Win) {
    assert!(try_aim(w), "the human holds and aims (phase {:?}, holder {:?})", w.sim.m.phase, w.sim.m.holder);
}

fn try_aim(w: &mut Win) -> bool {
    let still = |m: &vu_sim::match_::Match| m.phase == Phase::HOLD && m.holder.is_some() && m.windup_left <= 0.0 && m.pending.is_none() && m.pick_left <= 0.0 && m.faking <= 0.0;
    if w.until(2400, |w| w.h.pad.aiming && w.sim.m.human_holds() && still(&w.sim.m)) {
        return true;
    }
    if !w.until(20000, |w| still(&w.sim.m)) {
        return false;
    }
    let t = w.h.pad.team_of(&w.sim.m);
    let m = &mut w.sim.m;
    m.offence = t;
    let mine = if m.own_on() { m.own_of(t) } else { None };
    let p = mine.unwrap_or_else(|| m.teams[t as usize].iter().copied().find(|&q| !m.pl[q].benched).unwrap());
    m.take_(Some(p));
    m.switch_human();
    w.until(300, |w| w.h.pad.aiming && w.sim.m.human_holds() && still(&w.sim.m))
}

fn fake_over(w: &mut Win) {
    assert!(w.until(600, |w| w.sim.m.faking <= 0.0), "the fake ends");
    w.frame();
}

fn press(w: &mut Win, b: Gb, down: bool) {
    w.bevy.button(&mut w.h, 0, b, down);
    w.frame();
}

fn key(w: &mut Win, code: i64, down: bool) {
    w.h.push_key(code, down, false, false, code == SHIFT && down, false);
    w.frame();
}

fn tap_key(w: &mut Win, code: i64) {
    key(w, code, true);
    key(w, code, false);
}

fn check_fake(w: &mut Win, id: &str, what: &str, act: impl FnOnce(&mut Win)) {
    let before = w.sim.m.fakes;
    act(w);
    assert_eq!(w.sim.m.fakes, before + 1, "{what}: a fake (action {:?})", w.h.pad.last_action);
    assert!(w.h.pad.variety.is_used(id), "{what}: {id} made ({:?})", w.h.pad.variety.used);
    fake_over(w);
}

fn full_pad() -> Win {
    let mut w = Win::new("variety_full", &["Xbox 360 Controller"], "full", "", false);
    w.h.pad.variety.on = true;
    start(&mut w, "pickup");
    to_aim(&mut w);
    w
}

#[test]
fn every_fake_from_the_full_gamepad() {
    let mut w = full_pad();
    let thrown = w.sim.m.windups;
    for (b, id) in [(Gb::DPadLeft, "fake_bh"), (Gb::DPadRight, "fake_fh"), (Gb::DPadUp, "fake_hammer"), (Gb::DPadDown, "fake_dump")] {
        check_fake(&mut w, id, &format!("A held + {b:?}"), |w| {
            press(w, Gb::South, true);
            press(w, b, true);
            press(w, b, false);
            press(w, Gb::South, false);
        });
    }
    for (b, id) in [(Gb::DPadLeft, "lowfake_bh"), (Gb::DPadRight, "lowfake_fh")] {
        check_fake(&mut w, id, &format!("A + X held + {b:?}"), |w| {
            press(w, Gb::West, true);
            press(w, Gb::South, true);
            press(w, b, true);
            press(w, b, false);
            press(w, Gb::South, false);
            press(w, Gb::West, false);
        });
    }
    check_fake(&mut w, "fake_pivot", "A alone", |w| {
        press(w, Gb::South, true);
        press(w, Gb::South, false);
    });
    check_fake(&mut w, "lowfake_pivot", "X held, A tapped", |w| {
        press(w, Gb::West, true);
        press(w, Gb::South, true);
        press(w, Gb::South, false);
        press(w, Gb::West, false);
    });
    assert_eq!(w.sim.m.windups, thrown, "fakes only: nothing thrown");
    assert_eq!(w.h.pad.variety.used.len(), 8, "the eight fakes, each its own entry");
    let before = w.sim.m.fakes;
    press(&mut w, Gb::South, true);
    press(&mut w, Gb::DPadLeft, true);
    press(&mut w, Gb::DPadLeft, false);
    press(&mut w, Gb::South, false);
    assert_eq!(w.sim.m.fakes, before, "the backhand's fake again: refused");
    assert_eq!(w.h.pad.variety.say, SAY_USED);
    assert!(w.sim.m.human_holds(), "the disc still hers");
}

#[test]
fn every_fake_from_the_simple_gamepad() {
    let mut w = Win::new("variety_simple", &["Xbox 360 Controller"], "simple", "", false);
    w.h.pad.variety.on = true;
    start(&mut w, "pickup");
    to_aim(&mut w);
    for (b, id) in [(Gb::DPadLeft, "fake_bh"), (Gb::DPadRight, "fake_fh"), (Gb::DPadUp, "fake_hammer"), (Gb::DPadDown, "fake_dump")] {
        check_fake(&mut w, id, &format!("Simple: X held + {b:?}"), |w| {
            press(w, Gb::West, true);
            press(w, b, true);
            press(w, b, false);
            press(w, Gb::West, false);
        });
    }
    for (b, id) in [(Gb::DPadLeft, "lowfake_bh"), (Gb::DPadRight, "lowfake_fh")] {
        check_fake(&mut w, id, &format!("Simple: X + LB held + {b:?}"), |w| {
            press(w, Gb::LeftTrigger, true);
            press(w, Gb::West, true);
            press(w, b, true);
            press(w, b, false);
            press(w, Gb::West, false);
            press(w, Gb::LeftTrigger, false);
        });
    }
    check_fake(&mut w, "fake_pivot", "Simple: X alone", |w| {
        press(w, Gb::West, true);
        press(w, Gb::West, false);
    });
    check_fake(&mut w, "lowfake_pivot", "Simple: LB held, X tapped", |w| {
        press(w, Gb::LeftTrigger, true);
        press(w, Gb::West, true);
        press(w, Gb::West, false);
        press(w, Gb::LeftTrigger, false);
    });
    assert_eq!(w.h.pad.variety.list().len(), 43, "Simple's list: the 35 throws it makes (with their trigger boxes) and the 8 fakes");
    assert_eq!(w.h.pad.variety.round(), 20);
}

#[test]
fn every_fake_from_the_keyboard() {
    for release in [false, true] {
        let mut w = Win::with_path("variety_keys", &[], "full", "", true, release);
        w.h.pad.variety.on = true;
        start(&mut w, "pickup");
        to_aim(&mut w);
        let label = if release { "Throw on press NO" } else { "Throw on press YES" };
        for (k, id) in [(gk::LEFT, "fake_bh"), (gk::RIGHT, "fake_fh"), (gk::UP, "fake_hammer"), (gk::DOWN, "fake_dump")] {
            check_fake(&mut w, id, &format!("{label}: Shift + arrow {k}"), |w| {
                key(w, SHIFT, true);
                tap_key(w, k);
                key(w, SHIFT, false);
            });
        }
        for (k, id) in [(gk::LEFT, "lowfake_bh"), (gk::RIGHT, "lowfake_fh")] {
            check_fake(&mut w, id, &format!("{label}: 2, then Shift + arrow {k}"), |w| {
                tap_key(w, gk::KP_2);
                key(w, SHIFT, true);
                tap_key(w, k);
                key(w, SHIFT, false);
            });
        }
        check_fake(&mut w, "fake_pivot", &format!("{label}: 5"), |w| tap_key(w, gk::KP_5));
        check_fake(&mut w, "lowfake_pivot", &format!("{label}: 2, then 5"), |w| {
            tap_key(w, gk::KP_2);
            tap_key(w, gk::KP_5);
        });
        tap_key(&mut w, gk::KP_2);
        let before = w.sim.m.fakes;
        tap_key(&mut w, gk::KP_5);
        assert_eq!(w.sim.m.fakes, before, "{label}: 5 again refused");
        assert_eq!(w.h.key_note, SAY_USED, "{label}");
    }
}

#[test]
fn a_repeat_throw_is_refused_another_goes_and_none_left_lets_it_go() {
    let mut w = full_pad();
    w.h.pad.variety.made("fh");
    let (thrown, holder) = (w.sim.m.windups, w.sim.m.holder);
    let stall = w.sim.m.stall_called;
    press(&mut w, Gb::DPadRight, true);
    press(&mut w, Gb::DPadRight, false);
    assert_eq!(w.sim.m.windups, thrown, "the forehand again: nothing thrown ({:?})", w.h.pad.last_action);
    assert_eq!(w.sim.m.holder, holder, "the disc still hers");
    assert_eq!(w.h.pad.variety.refusals, 1);
    assert_eq!(w.h.pad.variety.say, SAY_USED);
    assert!(w.sim.m.stall_called >= stall, "the count runs on");
    press(&mut w, Gb::DPadLeft, true);
    press(&mut w, Gb::DPadLeft, false);
    assert_eq!(w.sim.m.windups, thrown + 1, "the backhand goes");
    assert!(w.h.pad.variety.is_used("bh"));
    let mut w = full_pad();
    w.h.pad.variety.used = variety::makeable(false).into_iter().filter(|e| !e.fake).map(|e| e.id).collect();
    let thrown = w.sim.m.windups;
    let q = std::time::Instant::now();
    let hp = w.sim.m.pl[w.sim.m.holder.unwrap()].pos;
    let far = hp + vu_gd::Vec3::new(150.0, 0.0, 0.0);
    let mut none = variety::Variety::default();
    none.on = true;
    let reached = variety::other_reaches(&mut w.sim.m, far, &none, false);
    eprintln!("[variety] the slowest reach question (every row asked, 150 m): {:.1} ms (reached {reached}, debug build)", q.elapsed().as_secs_f64() * 1000.0);
    press(&mut w, Gb::DPadRight, true);
    press(&mut w, Gb::DPadRight, false);
    assert_eq!(w.sim.m.windups, thrown + 1, "nothing else reaches: the repeat goes");
    assert_eq!((w.h.pad.variety.fallbacks, w.h.pad.variety.refusals), (1, 0));
    assert!(w.h.pad.variety.said >= 1);
    let _ = SAY_NONE;
}

#[test]
fn the_challenge_off_refuses_nothing() {
    let mut w = full_pad();
    w.h.pad.variety.on = false;
    w.h.pad.variety.used = vec!["fh".into()];
    let thrown = w.sim.m.windups;
    press(&mut w, Gb::DPadRight, true);
    press(&mut w, Gb::DPadRight, false);
    assert_eq!(w.sim.m.windups, thrown + 1);
}

#[test]
fn the_setting_is_off_at_first_and_kept() {
    let s = crate::settings::Settings::default();
    assert!(!s.throw_variety && !s.throw_variety2, "off by default");
    let mut s2 = s.clone();
    s2.throw_variety = true;
    let back = crate::settings::Settings::from_config(&s2.to_config(), true);
    assert!(back.throw_variety && !back.throw_variety2, "saved and read back");
}

#[test]
#[ignore]
fn variety_stats() {
    let holds = crate::env_i64("VU_VARIETY_HOLDS", 120) as usize;
    let mut w = full_pad();
    let (mut none, mut rounds, mut n) = (0usize, 0u32, 0usize);
    let t0 = std::time::Instant::now();
    let mut ask_ms = 0.0f64;
    while n < holds {
        if !try_aim(&mut w) {
            eprintln!("[variety] hold {n}: a new pickup game (phase {:?})", w.sim.m.phase);
            let v = w.h.pad.variety.clone();
            w = full_pad();
            w.h.pad.variety = v;
            continue;
        }
        let at = w.h.pad.aim;
        let simple = false;
        let q = std::time::Instant::now();
        let reaches = variety::other_reaches(&mut w.sim.m, at, &w.h.pad.variety, simple);
        ask_ms = ask_ms.max(q.elapsed().as_secs_f64() * 1000.0);
        n += 1;
        if !reaches {
            none += 1;
            eprintln!("[variety] hold {n}: nothing unused reaches {:.1} m (made {})", {
                let hp = w.sim.m.pl[w.sim.m.holder.unwrap()].pos;
                ((at.x - hp.x).powi(2) + (at.z - hp.z).powi(2)).sqrt()
            }, w.h.pad.variety.used.len());
        }
        let side = w.sim.m.side_throw(at);
        let hp = w.sim.m.pl[w.sim.m.holder.unwrap()].pos;
        let dist = ((at.x - hp.x).powi(2) + (at.z - hp.z).powi(2)).sqrt() as f64;
        let mut pick = None;
        for e in variety::makeable(simple) {
            if e.fake || w.h.pad.variety.is_used(&e.id) {
                continue;
            }
            let r = vu_sim::throw_bundle::row(&e.row);
            let s = e.bin.map_or(0.0, |b| (b as f64 + 0.5) / 4.0);
            let ko = vu_sim::throw_bundle::opts_for(&r, s, &side, dist);
            if w.sim.m.bundle_release(at, &ko.at(0).s(), ko.at(1).dict(), false).is_some_and(|r| r.borrow().reachable) {
                let [lt, rt] = vu_sim::throw_bundle::triggers(&r, s);
                pick = Some((ko, lt, rt));
                break;
            }
        }
        let (ko, lt, rt) = pick.unwrap_or_else(|| (vu_sim::throw_bundle::opts_for(&vu_sim::throw_bundle::row("bh"), 0.0, &side, dist), 0.0, 0.0));
        w.h.pad.lt = lt;
        w.h.pad.rt = rt;
        w.h.pad.variety.bins = Default::default();
        let before = w.sim.m.windups;
        let ok = w.h.pad.send_throw(&mut w.sim.m, at, &ko.at(0).s(), ko.at(1).dict());
        assert!(ok && w.sim.m.windups == before + 1, "hold {n}: thrown");
        rounds = w.h.pad.variety.rounds;
        w.h.pad.lt = 0.0;
        w.h.pad.rt = 0.0;
        w.until(600, |w| w.sim.m.phase != Phase::HOLD);
    }
    eprintln!(
        "[variety] {n} holds in {:.0} s: nothing unused reached the target {none} times ({:.1}%); rounds completed {rounds}; fallbacks {} refusals {}; the slowest reach question {ask_ms:.1} ms (debug build)",
        t0.elapsed().as_secs_f64(),
        100.0 * none as f64 / n as f64,
        w.h.pad.variety.fallbacks,
        w.h.pad.variety.refusals
    );
}

#[test]
fn the_keyboards_own_throws_from_the_top_row() {
    let mut w = Win::new("variety_numbers", &[], "full", "", true);
    w.h.pad.variety.on = true;
    w.h.pad2.variety.on = true;
    start(&mut w, "pickup");
    let cases: [(&[i64], i64, &str, &str); 10] = [
        (&[], 49, "bh", "backhand"),
        (&[], 50, "fh", "forehand"),
        (&[], 51, "hammer", "hammer"),
        (&[], 52, "k_blade", "blade"),
        (&[], 53, "k_scoober", "scoober"),
        (&[], 54, "k_push", "push"),
        (&[], 55, "floater", "cloud"),
        (&[], 56, "k_lefty", "lefty"),
        (&[72], 49, "k_high_bh", "high_backhand"),
        (&[SHIFT], 50, "k_io_fh", "forehand"),
    ];
    for (mods, code, id, kind) in cases {
        to_aim(&mut w);
        let before = w.sim.m.windups;
        for &m in mods {
            if m == SHIFT {
                key(&mut w, SHIFT, true);
            } else {
                tap_key(&mut w, m);
            }
        }
        tap_key(&mut w, code);
        if mods.contains(&SHIFT) {
            key(&mut w, SHIFT, false);
        }
        if mods.contains(&72) {
            tap_key(&mut w, 72);
        }
        assert_eq!(w.sim.m.windups, before + 1, "key {code} {mods:?}: thrown (note {:?})", w.h.key_note);
        assert!(w.sim.m.windup_kind.contains(kind), "key {code} {mods:?}: a {kind}, threw a {}", w.sim.m.windup_kind);
        assert!(w.h.pad.variety.is_used(id), "key {code}: {id} made ({:?})", w.h.pad.variety.used);
        assert!(!w.h.pad.variety.keyboard || w.h.pad.variety.list().iter().any(|e| e.id == id), "{id} on the keyboard's list");
    }
    assert_eq!(w.h.pad.variety.used.len(), 10, "each once");
    assert_eq!(w.h.pad.variety.list().len(), 43, "N_kb");
    assert!(w.h.pad2.variety.used.is_empty(), "the second player's round untouched");
    assert!(!w.h.pad2.variety.keyboard, "the second player's list: the gamepad's");
    to_aim(&mut w);
    let before = w.sim.m.windups;
    tap_key(&mut w, 54);
    assert_eq!(w.sim.m.windups, before, "6 again: refused");
    assert_eq!(w.h.key_note, SAY_USED);
    assert!(w.sim.m.human_holds());
    let before = w.sim.m.windups;
    tap_key(&mut w, gk::KP_1);
    assert_eq!(w.sim.m.windups, before + 1, "number pad 1: the low backhand");
    assert!(w.h.pad.variety.is_used("bh_low"));
}

#[test]
fn the_mouse_click_throw_still_works_with_keyboard_mode_off() {
    let mut w = full_pad();
    w.h.pad.variety.on = false;
    w.h.auto_device = false;
    w.h.kind = "push".into();
    let at = w.h.pad.aim;
    let before = w.sim.m.windups;
    w.h.queue.push_back(crate::input::RawEv::MouseButton { right: false, pressed: true, ground: Some(at) });
    w.frame();
    assert_eq!(w.sim.m.windups, before + 1, "the click throws");
    assert!(w.sim.m.windup_kind.contains("push"), "{}", w.sim.m.windup_kind);
    assert!(variety::entries().iter().all(|e| !e.row.starts_with("k_")), "the gamepad's list has no keyboard throws");
}
