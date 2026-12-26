// SPDX-License-Identifier: MPL-2.0

use crate::e2e_pads::Win;
use crate::play_hud::{feed_pads, KeyCell, KeysView, PlayHud};
use bevy::prelude::{ButtonInput, KeyCode};
use iq_pad::hints::{terms, InputKind};
use vu_sim::key_throw::keys as gk;
use vu_sim::match_::Match;

const SHIFT: i64 = 4194325;

fn chart(w: &mut Win, team: i64) -> Option<Vec<KeyCell>> {
    let mut hud = PlayHud::default();
    let keys = ButtonInput::<KeyCode>::default();
    feed_pads(&mut hud, &w.h, &mut w.sim.m, &keys);
    let kv = hud.keys.clone()?;
    Some(hud.key_cells(&mut w.sim.m, &kv, None, team))
}

fn cell<'a>(cells: &'a [KeyCell], id: &str) -> &'a KeyCell {
    cells.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no key {id} on the chart: {cells:?}"))
}

fn lit(w: &mut Win, id: &str) -> bool {
    let team = w.sim.m.human_team;
    let cells = chart(w, team).expect("the keyboard chart is up");
    cell(&cells, id).lit
}

fn key(w: &mut Win, code: i64, down: bool) {
    w.h.push_key(code, down, false, false, code == SHIFT && down, false);
    w.frame();
}

fn plain(offence: bool, advanced: bool) -> Vec<KeyCell> {
    let mut m = Match::new(1, 0);
    m.human_team = 0;
    m.offence = if offence { 0 } else { 1 };
    let mut hud = PlayHud::default();
    hud.keys_advanced = advanced;
    let kv = KeysView { thrower: offence, ..KeysView::new() };
    if !offence {
        m.holder = Some(m.teams[1][0]);
    }
    hud.key_cells(&mut m, &kv, None, 0)
}

fn thrower(w: &mut Win) {
    assert!(w.until(20000, |w| {
        let m = &w.sim.m;
        m.phase == vu_sim::match_::Phase::HOLD && m.holder.is_some() && m.windup_left <= 0.0 && m.pending.is_none() && !m.huddle_open && !m.pull_aiming
    }));
    let t = w.h.pad.team_of(&w.sim.m);
    let m = &mut w.sim.m;
    m.offence = t;
    let p = m.own_of(t).unwrap_or_else(|| m.teams[t as usize].iter().copied().find(|&q| !m.pl[q].benched).unwrap());
    m.take_(Some(p));
    m.switch_human();
    assert!(w.until(300, |w| w.h.pad.aiming), "she aims");
    w.h.pad.aim_set = false;
}

#[test]
fn the_offence_chart_lists_every_offence_key() {
    vu_sim::throw_bundle::set_udbh_on(false);
    for advanced in [true, false] {
        let cells = plain(true, advanced);
        let named = |id: &str| !cell(&cells, id).what.is_empty();
        let pad_ids = [
            (gk::KP_0, "0"), (gk::KP_1, "1"), (gk::KP_2, "2"), (gk::KP_3, "3"), (gk::KP_4, "4"), (gk::KP_5, "5"), (gk::KP_6, "6"),
            (gk::KP_7, "7"), (gk::KP_8, "8"), (gk::KP_9, "9"), (gk::KP_ADD, "+"), (gk::KP_SUBTRACT, "-"),
        ];
        for (code, id) in pad_ids {
            let mut k = vu_sim::key_throw::KeyThrow::new();
            if k.option(code) && (advanced || !["+", "-"].contains(&id)) {
                assert!(named(id), "advanced {advanced}: the option key {id} is on the chart: {:?}", cell(&cells, id));
            }
        }
        assert_eq!(cell(&cells, "4").what, "inside-\nout", "4: inside-out (the hyzer)");
        assert_eq!(cell(&cells, "6").what, "outside-\nin");
        let hook = if advanced { "bounce" } else { "o-in hook\nbackhand" };
        assert_eq!(cell(&cells, "7").what, hook, "7: the hook");
        if !advanced {
            for (id, what) in [("1", "low\nbackhand"), ("3", "low\nforehand"), ("9", "o-in hook\nforehand"), ("/", "Advanced")] {
                assert_eq!(cell(&cells, id).what, what, "the six throws' key {id}");
            }
        }
        for (id, what) in [("up", "hammer"), ("left", "backhand"), ("down", "dump"), ("right", "forehand"), ("5", "pivot\nfake"), ("Ent", "next\ncut"), (".", "aim\n12 m")] {
            assert_eq!(cell(&cells, id).what, what, "advanced {advanced}: {id}");
        }
        for t in 1..=8 {
            assert!(named(&format!("T{t}")), "the top row's {t}");
        }
        assert_eq!(cell(&cells, "T9").what, "", "9: only with the upside-down backhand on");
        for (_, _, keys) in crate::variety::KEY_ONLY {
            for d in keys.chars().filter(|c| c.is_ascii_digit()) {
                assert!(named(&format!("T{d}")), "{keys}: the top row's {d} is on the chart");
            }
        }
        assert!(named("H") && named("Shift"), "H and Shift on the offence chart");
        assert!(!vu_sim::fixes::thrower_pivot() || (named("Q") && named("E")), "Q and E pivot");
        assert!(!cells.iter().any(|c| c.id == "U"), "U: no run to the disc in her hands");
        for c in &cells {
            terms::assert_for(InputKind::KeyboardMouse, "keyboard chart", &format!("{} {}", c.cap, c.what.replace('\n', " ")));
        }
    }
    vu_sim::throw_bundle::set_udbh_on(true);
    assert_eq!(cell(&plain(true, true), "T9").what, "upside\ndown");
    vu_sim::throw_bundle::set_udbh_on(false);
    let d = plain(false, true);
    for (id, what) in [("4", "force\nbackhand"), ("6", "force\nforehand"), ("7", "lay out"), ("9", "jump"), ("8", "tight\nand low"), ("*", "zone"), ("left", "run")] {
        assert_eq!(cell(&d, id).what, what, "defence: {id}");
    }
    assert!(!d.iter().any(|c| c.id.starts_with('T') && c.id != "Tab" || ["H", "Shift", "Q", "E", "U"].contains(&c.id)), "no top row on defence");
}

#[test]
fn pressing_offence_keys_lights_them() {
    vu_sim::throw_bundle::set_udbh_on(false);
    for advanced in [false, true] {
        let mut w = Win::new(&format!("keypad_lit_{advanced}"), &[], "full", "", true);
        w.h.keys_advanced = advanced;
        thrower(&mut w);
        assert!(chart(&mut w, 0).is_some(), "keyboard mode: the chart is up");
        for (code, id) in [(gk::KP_4, "4"), (gk::KP_6, "6"), (gk::KP_2, "2"), (gk::KP_8, "8")] {
            assert!(!lit(&mut w, id), "advanced {advanced}: {id} unlit at first");
            key(&mut w, code, true);
            assert!(lit(&mut w, id), "advanced {advanced}: {id} lit when pressed");
            key(&mut w, code, false);
            assert!(lit(&mut w, id), "advanced {advanced}: {id}'s option on: still lit");
            key(&mut w, code, true);
            key(&mut w, code, false);
            assert!(!lit(&mut w, id), "advanced {advanced}: {id} off again");
        }
        key(&mut w, gk::KP_7, true);
        assert!(lit(&mut w, "7"), "advanced {advanced}: the hook's 7 lit when pressed");
        key(&mut w, gk::KP_7, false);
        assert_eq!(lit(&mut w, "7"), advanced, "advanced {advanced}: 7 after the release");
        if advanced {
            assert_eq!(cell(&chart(&mut w, 0).unwrap(), "7").pips, 3, "LT's level");
            key(&mut w, gk::KP_7, true);
            key(&mut w, gk::KP_7, false);
        }
        for (code, id) in [(gk::LEFT, "left"), (gk::UP, "up"), (49, "T1"), (52, "T4"), (SHIFT, "Shift"), (gk::KP_ENTER, "Ent")] {
            key(&mut w, code, true);
            assert!(lit(&mut w, id), "advanced {advanced}: {id} lit while held");
            key(&mut w, code, false);
            assert!(!lit(&mut w, id), "advanced {advanced}: {id} unlit when let go");
        }
        key(&mut w, 72, true);
        key(&mut w, 72, false);
        assert!(lit(&mut w, "H"), "H on: lit");
        key(&mut w, 72, true);
        key(&mut w, 72, false);
        assert!(!lit(&mut w, "H"), "H off");
        w.sim.m.offence = 1 - w.sim.m.human_team;
        let d = chart(&mut w, 0).unwrap();
        assert_eq!(cell(&d, "4").what, "force\nbackhand", "on defence 4 forces backhand");
        assert!(!d.iter().any(|c| c.id == "T1"), "no top row on defence");
        w.sim.m.offence = w.sim.m.human_team;
        assert_eq!(cell(&chart(&mut w, 0).unwrap(), "4").what, "inside-\nout", "back on offence");
    }
}

#[test]
fn f_key_mode_lights_the_number_pad_key() {
    let mut w = Win::new("keypad_fk", &[], "full", "", true);
    w.h.fkeys = true;
    w.h.keys_advanced = true;
    thrower(&mut w);
    let f4 = crate::input::key_code_by_name("F4").unwrap();
    key(&mut w, f4, true);
    assert!(lit(&mut w, "4"), "F4 held: the 4 lit");
    key(&mut w, f4, false);
    assert!(lit(&mut w, "4"), "inside-out on: still lit");
}

#[test]
fn the_chart_follows_the_possession_everywhere() {
    let mut w = Win::new("keypad_where", &[], "full", "", true);
    for what in ["game", "pickup", "practice"] {
        match what {
            "pickup" => w.sim.m.pickup = true,
            "practice" => w.sim.m.practice = "p_swings".into(),
            _ => {}
        }
        for o in [true, false] {
            w.sim.m.offence = if o { w.sim.m.human_team } else { 1 - w.sim.m.human_team };
            let team = w.sim.m.human_team;
            if o {
                let m = &mut w.sim.m;
                let p = m.seat_for(team).or(m.own_of(team)).unwrap_or(m.teams[team as usize][0]);
                m.take_(Some(p));
                m.phase = vu_sim::match_::Phase::HOLD;
                m.huddle_open = false;
                m.pull_aiming = false;
            }
            let cells = chart(&mut w, team).expect("the chart is up");
            assert_eq!(cells.iter().any(|c| c.id == "T1"), o, "{what}: the top row on offence only");
            assert_eq!(cell(&cells, "4").what, if o { "inside-\nout" } else { "force\nbackhand" }, "{what}: offence {o}");
        }
    }
    let mut plan = iq_sgwplay::seats::Plan::new(
        "ultimate",
        "local",
        vec![iq_sgwplay::seats::Seat::with(0, "here", "keyboard", 0), iq_sgwplay::seats::Seat::with(1, "here", "gilrs:0", 1)],
    );
    plan.seats[0].name = "Ann".into();
    plan.seats[1].name = "Bo".into();
    let mut w = Win::new("keypad_two", &["Xbox 360 Controller"], "full", "", true);
    w.h.apply_here_plan(&plan);
    w.h.note_device(&crate::input::RawEv::Pad(crate::bindings::PadEvent::Button { device: 0, index: 0, pressed: true }));
    w.sim.m.human_team = 0;
    for o in [0, 1] {
        w.sim.m.offence = o;
        if o == 0 {
            let m = &mut w.sim.m;
            let p = m.seat_for(0).or(m.own_of(0)).unwrap_or(m.teams[0][0]);
            m.take_(Some(p));
            m.phase = vu_sim::match_::Phase::HOLD;
        }
        let cells = chart(&mut w, 0).expect("the keyboard's seat keeps its chart beside the pad's");
        assert_eq!(cell(&cells, "4").what, if o == 0 { "inside-\nout" } else { "force\nbackhand" }, "two here, offence {o}");
    }
}
