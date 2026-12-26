// SPDX-License-Identifier: MPL-2.0

use crate::e2e_pads::Win;
use crate::play_hud::{feed_pads, keys_chart_up, KeyCell, PlayHud};
use bevy::prelude::{ButtonInput, KeyCode};
use vu_sim::key_throw::keys as gk;
use vu_sim::match_::consts::Phase;

const THROW_WORDS: &[&str] = &["hammer", "backhand", "forehand", "dump", "floater", "cloud", "fake", "next\ncut", "aim\n12 m", "pivot", "bent back", "o-in hook", "low\nbackhand", "low\nforehand"];

fn hud(w: &mut Win) -> PlayHud {
    let mut hud = PlayHud::default();
    feed_pads(&mut hud, &w.h, &mut w.sim.m, &ButtonInput::<KeyCode>::default());
    hud
}

fn chart(w: &mut Win) -> Vec<KeyCell> {
    let hud = hud(w);
    let kv = hud.keys.clone().expect("keyboard mode: the chart is up");
    let team = w.h.pad.team_of(&w.sim.m);
    hud.key_cells(&mut w.sim.m, &kv, None, team)
}

fn cell<'a>(cells: &'a [KeyCell], id: &str) -> Option<&'a KeyCell> {
    cells.iter().find(|c| c.id == id)
}

fn what(cells: &[KeyCell], id: &str) -> String {
    cell(cells, id).map_or(String::new(), |c| c.what.clone())
}

fn lit_ids(cells: &[KeyCell]) -> Vec<&'static str> {
    cells.iter().filter(|c| c.lit).map(|c| c.id).collect()
}

fn throws_on(cells: &[KeyCell]) -> Vec<String> {
    cells.iter().filter(|c| THROW_WORDS.iter().any(|t| c.what.contains(t)) || (c.id.starts_with('T') && c.id != "Tab" && !c.what.is_empty())).map(|c| format!("{}={:?}", c.id, c.what)).collect()
}

fn key(w: &mut Win, code: i64, down: bool) {
    w.h.push_key(code, down, false, false, false, false);
    w.frame();
}

fn still(m: &vu_sim::match_::Match) -> bool {
    m.phase == Phase::HOLD && m.holder.is_some() && m.windup_left <= 0.0 && m.pending.is_none() && m.pick_left <= 0.0 && m.faking <= 0.0
}

fn game_hold(tag: &str, who: &str) -> (Win, usize, usize) {
    let mut w = Win::new(tag, &[], "full", "", true);
    assert!(w.until(20000, |w| still(&w.sim.m) && !w.sim.m.huddle_open && !w.sim.m.pull_aiming), "a hold comes");
    let t = w.h.pad.team_of(&w.sim.m);
    let m = &mut w.sim.m;
    m.offence = t;
    assert!(m.own_on(), "a game: the keyboard plays her own player");
    let mine = m.own_of(t).expect("her own player plays");
    let mate = m.teams[t as usize].iter().copied().find(|&q| q != mine && !m.pl[q].benched).unwrap();
    m.take_(Some(if who == "own" { mine } else { mate }));
    m.switch_human();
    w.frame();
    (w, mine, mate)
}

#[test]
fn a_keyboard_cutter_sees_no_throws_and_the_arrows_light_run() {
    vu_sim::throw_bundle::set_udbh_on(false);
    for advanced in [false, true] {
        let (mut w, mine, _) = game_hold(&format!("tuekeys_cut_{advanced}"), "mate");
        w.h.keys_advanced = advanced;
        assert!(w.sim.m.ai_holds(), "the computer holds for her team-mate");
        let cells = chart(&mut w);
        assert!(throws_on(&cells).is_empty(), "advanced {advanced}: a cutter's panel lists no throw: {:?}", throws_on(&cells));
        for a in ["up", "left", "down", "right"] {
            assert_eq!(what(&cells, a), "run", "advanced {advanced}: the arrow {a} runs her");
        }
        assert!(lit_ids(&cells).is_empty(), "nothing lit before a press: {:?}", lit_ids(&cells));
        for (code, id) in [(gk::LEFT, "left"), (gk::UP, "up"), (gk::RIGHT, "right"), (gk::DOWN, "down")] {
            key(&mut w, code, true);
            for _ in 0..5 {
                w.frame();
            }
            let cells = chart(&mut w);
            assert_eq!(lit_ids(&cells), vec![id], "advanced {advanced}: {id} held lights its run only");
            assert!(w.sim.m.pl[mine].steer.length() > 0.3, "advanced {advanced}: {id} runs her");
            assert!(w.sim.m.holder.is_some() && w.sim.m.phase == Phase::HOLD, "advanced {advanced}: {id} threw nothing");
            key(&mut w, code, false);
            assert!(lit_ids(&chart(&mut w)).is_empty(), "advanced {advanced}: {id} let go: unlit");
        }
        for (code, id) in [(49, "T1"), (gk::KP_ENTER, "Ent"), (85, "U")] {
            key(&mut w, code, true);
            assert!(!lit_ids(&chart(&mut w)).contains(&id), "advanced {advanced}: {id} unlit for a cutter");
            key(&mut w, code, false);
        }
    }
}

#[test]
fn the_thrower_sees_the_throws() {
    vu_sim::throw_bundle::set_udbh_on(false);
    let (mut w, _, _) = game_hold("tuekeys_thrower", "own");
    assert!(w.until(300, |w| w.h.pad.aiming && still(&w.sim.m)), "she holds and aims");
    assert!(w.h.keys_thrower(&mut w.sim.m) && !w.h.keys_cutter(&mut w.sim.m));
    let cells = chart(&mut w);
    for (id, wh) in [("up", "hammer"), ("left", "backhand"), ("down", "dump"), ("right", "forehand"), ("Ent", "next\ncut"), ("4", "inside-\nout")] {
        assert_eq!(what(&cells, id), wh, "the thrower's {id}");
    }
    assert!(!what(&cells, "T1").is_empty(), "the top row's throws");
    assert!(cell(&cells, "U").is_none(), "no run to the disc in her hands");
}

#[test]
fn a_receiver_sees_dive_jump_and_run() {
    let (mut w, mine, _) = game_hold("tuekeys_recv", "mate");
    vu_sim::fixes::set("receiver_commands", true);
    let ok = w.until(4000, |w| {
        let m = &mut w.sim.m;
        m.phase == Phase::FLIGHT && m.release.is_some() && m.thrower != Some(mine) && !m.is_pull && m.recv_may_()
    });
    assert!(ok, "the computer throws for her team-mate");
    let cells = chart(&mut w);
    assert!(throws_on(&cells).is_empty(), "a receiver lists no throw: {:?}", throws_on(&cells));
    for (id, wh) in [("7", "dive"), ("9", "jump"), ("U", "to the\ndisc"), ("left", "run")] {
        assert_eq!(what(&cells, id), wh, "the receiver's {id}");
    }
    let card = crate::command_set::lines_now(&mut w.sim.m, crate::command_set::CommandSet::Receiver, true);
    assert_eq!(card.len(), 4, "{card:?}");
    assert!(card[0].contains("Run") && card.iter().any(|l| l.starts_with("U: Go to the disc in the air")), "{card:?}");
}

#[test]
fn a_cutters_blank_keys_do_nothing_and_her_card_says_only_what_acts() {
    for advanced in [false, true] {
        let (mut w, _, _) = game_hold(&format!("tuekeys_cutkeys_{advanced}"), "mate");
        w.h.keys_advanced = advanced;
        w.h.keys.clear();
        let (kind, high) = (w.h.kind.clone(), w.h.high);
        for code in [gk::KP_4, gk::KP_6, gk::KP_2, gk::KP_8, gk::KP_7, gk::KP_9, gk::KP_1, gk::KP_3, gk::KP_ADD, 51, 72] {
            key(&mut w, code, true);
            key(&mut w, code, false);
        }
        let k = &w.h.keys;
        assert!(!k.lb && !k.rb && !k.x && !k.y && k.lt_level < 0 && k.rt_level < 0, "advanced {advanced}: no throw option set by a cutter's keys");
        assert_eq!((w.h.kind.clone(), w.h.high), (kind, high), "advanced {advanced}: the top row and H unchanged");
        assert_eq!(w.h.keys_advanced, advanced, "advanced {advanced}");
        assert!(w.sim.m.ai_holds() && w.sim.m.phase == Phase::HOLD, "advanced {advanced}: the team-mate still holds");
    }
    let (mut w, _, _) = game_hold("tuekeys_card", "mate");
    let card = crate::command_set::lines_now(&mut w.sim.m, crate::command_set::CommandSet::Receiver, true);
    assert_eq!(card, vec!["arrows / WASD: Run".to_string()], "a team-mate holds: she runs, nothing in the air");
    w.sim.m.thrower_ctrl = true;
    w.sim.m.holder = None;
    w.sim.m.phase = Phase::PICKUP;
    let card = crate::command_set::lines_now(&mut w.sim.m, crate::command_set::CommandSet::Receiver, true);
    assert!(!card.iter().any(|l| l.contains("Run") || l.contains("in the air")), "no runner, no disc in the air: {card:?}");
}

#[test]
fn a_cut_drill_cutter_holding_the_disc_does_not_run_on_the_arrows() {
    let mut w = Win::new("tuekeys_cutdrill", &[], "full", "", true);
    let mut c = crate::ui::Ctx { h: &mut w.h, sim: &mut w.sim, cam: &mut w.cam };
    crate::ui::menu::choose(&mut w.ui, &mut c, "p_you_cut");
    w.frame();
    assert!(w.until(20000, |w| w.sim.m.cutter_seat.is_some() && still(&w.sim.m)), "the drill's hold");
    let cs = w.sim.m.cutter_seat.unwrap();
    w.sim.m.offence = w.sim.m.pl[cs].team;
    w.sim.m.take_(Some(cs));
    assert!(w.until(300, |w| w.h.pad.aiming), "the cutter holds and aims");
    w.h.pad.aim_set = false;
    assert!(!w.h.keys_cutter(&mut w.sim.m) && w.h.keys_thrower(&mut w.sim.m), "she holds: the thrower's keys");
    assert_eq!(what(&chart(&mut w), "left"), "backhand", "the thrower's chart");
    key(&mut w, gk::LEFT, true);
    for _ in 0..10 {
        w.frame();
    }
    assert_eq!(w.sim.m.holder, Some(cs), "still hers");
    assert!(w.sim.m.pl[cs].steer.length() < 0.01, "the arrow does not run the holder: {:?}", w.sim.m.pl[cs].steer);
    key(&mut w, gk::LEFT, false);
}

#[test]
fn no_disc_in_her_hands_and_no_runner_shows_only_the_options() {
    vu_sim::throw_bundle::set_udbh_on(false);
    let (mut w, _, _) = game_hold("tuekeys_wait", "own");
    w.sim.m.thrower_ctrl = true;
    assert!(!w.sim.m.own_on(), "she throws for whoever holds it");
    w.sim.m.holder = None;
    w.sim.m.phase = Phase::PICKUP;
    assert!(!w.h.keys_cutter(&mut w.sim.m) && !w.h.keys_thrower(&mut w.sim.m));
    let mut hud = hud(&mut w);
    let mut kv = hud.keys.clone().unwrap();
    let team = w.h.pad.team_of(&w.sim.m);
    let cells = hud.key_cells(&mut w.sim.m, &kv, None, team);
    assert!(throws_on(&cells).is_empty(), "no throw without the disc: {:?}", throws_on(&cells));
    assert_eq!(what(&cells, "4"), "inside-\nout", "the options for her next throw stay");
    kv.held = vec![KeyCode::ArrowLeft, KeyCode::Digit1, KeyCode::NumpadEnter];
    assert!(lit_ids(&hud.key_cells(&mut w.sim.m, &kv, None, team)).is_empty(), "an arrow, the top row or Enter held light nothing");
    kv.held = vec![KeyCode::Numpad4];
    assert_eq!(lit_ids(&hud.key_cells(&mut w.sim.m, &kv, None, team)), vec!["4"], "an option held lights");
    hud.keys = Some(kv);
}

#[test]
fn defence_stances_only_with_a_thrower() {
    let (mut w, _, _) = game_hold("tuekeys_def", "own");
    let t = w.h.pad.team_of(&w.sim.m);
    let opp = w.sim.m.teams[1 - t as usize][0];
    w.sim.m.offence = 1 - t;
    w.sim.m.take_(Some(opp));
    let cells = chart(&mut w);
    assert_eq!(what(&cells, "8"), "tight\nand low", "a thrower to mark: the stances");
    assert_eq!(what(&cells, "left"), "run");
    w.sim.m.holder = None;
    w.sim.m.phase = Phase::FLIGHT;
    let hud = hud(&mut w);
    let mut kv = hud.keys.clone().unwrap();
    let cells = hud.key_cells(&mut w.sim.m, &kv, None, t);
    for id in ["8", "2", "3"] {
        assert_eq!(what(&cells, id), "", "no thrower: {id} blank");
    }
    assert_eq!(what(&cells, "9"), "jump", "the jump for the disc");
    let before = lit_ids(&cells);
    kv.held = vec![KeyCode::Numpad8, KeyCode::ArrowUp];
    let now = lit_ids(&hud.key_cells(&mut w.sim.m, &kv, None, t));
    let more: Vec<_> = now.iter().filter(|id| !before.contains(id)).collect();
    assert_eq!(more, vec![&"up"], "the arrow runs (lit), 8 does nothing (unlit)");
}

#[test]
fn no_chart_in_the_huddle_the_pull_or_a_call() {
    let (mut w, _, _) = game_hold("tuekeys_between", "own");
    let m = &mut w.sim.m;
    assert!(keys_chart_up(m), "in play: the chart");
    m.huddle_open = true;
    assert!(!keys_chart_up(m), "the huddle");
    m.huddle_open = false;
    m.pull_aiming = true;
    assert!(!keys_chart_up(m), "the pull's menu");
    m.pull_aiming = false;
    let d = vu_sim::var::Dict::new();
    d.set("caller", 1);
    m.call = d;
    assert!(!keys_chart_up(m), "a call stops the play");
    m.call = vu_sim::var::Dict::new();
    m.pickup = true;
    m.spirit_open = true;
    assert!(!keys_chart_up(m), "the spirit circle");
}

#[test]
fn the_drawn_panel_follows_her_state() {
    let (mut w, _, _) = game_hold("tuekeys_drawn", "mate");
    let texts = |w: &mut Win| {
        let mut hud = hud(w);
        hud.net_min = false;
        let mut cv = crate::canvas::Canvas::for_test();
        hud.draw(&mut cv, &mut w.sim.m);
        cv.texts()
    };
    let t = texts(&mut w);
    assert!(t.iter().any(|s| s.contains("you are a cutter")), "a cutter's title: {t:?}");
    assert!(!t.iter().any(|s| s.contains("throw") && s.starts_with("KEYBOARD")), "no throw in a cutter's title: {t:?}");
    assert!(!t.iter().any(|s| s == "hammer" || s == "backhand" || s == "forehand"), "no throw on her keys: {t:?}");
}

#[test]
fn a_pad_cutter_wheel_has_no_throws() {
    let (mut w, _, _) = game_hold("tuekeys_pad", "mate");
    w.h.keyboard = false;
    let mut hud = hud(&mut w);
    hud.net_min = false;
    assert!(hud.keys.is_none(), "a pad: no keyboard chart");
    assert!(hud.pad.as_ref().is_some_and(|p| p.no_disc), "her team's disc, not hers");
    let mut cv = crate::canvas::Canvas::for_test();
    hud.draw(&mut cv, &mut w.sim.m);
    let t = cv.texts();
    assert!(t.iter().any(|s| s == "left stick: run"), "the cutter's wheel: {t:?}");
    assert!(!t.iter().any(|s| s == "hammer" || s == "LT bounce" || s.starts_with("Throw:")), "no throws on a cutter's wheel: {t:?}");
    let team = w.h.pad.team_of(&w.sim.m);
    for s in hud.pad_cutter_lines(&mut w.sim.m, team) {
        iq_pad::hints::terms::assert_for(iq_pad::hints::InputKind::Pad, "pad cutter wheel", &s);
    }
}

#[test]
fn two_pads_here_each_wheel_shows_its_own_state() {
    let mut w = Win::new("tuekeys_two", &["Xbox 360 Controller", "Xbox 360 Controller #2"], "full", crate::e2e_pads::PO_X360, false);
    assert!(w.h.set_players(&mut w.sim.m, 2), "two pads: two players");
    assert!(w.until(20000, |w| still(&w.sim.m) && !w.sim.m.huddle_open && !w.sim.m.pull_aiming), "a hold comes");
    let t2 = w.sim.m.human_team2;
    let m = &mut w.sim.m;
    m.offence = t2;
    let p = m.seat_for(t2).or(m.own_of(t2)).unwrap_or(m.teams[t2 as usize][0]);
    m.take_(Some(p));
    m.switch_human();
    let held = w.until(300, |w| w.h.pad2.aiming);
    let drawn = |w: &mut Win| {
        let mut hud = hud(w);
        hud.net_min = false;
        let mut cv = crate::canvas::Canvas::for_test();
        hud.draw(&mut cv, &mut w.sim.m);
        (hud.pad.as_ref().map(|p| p.no_disc), hud.pad2.as_ref().map(|p| p.no_disc), cv.texts())
    };
    if held {
        let (n1, n2, t) = drawn(&mut w);
        assert_eq!((n1, n2), (Some(false), Some(false)), "the second pad's player holds: its throws; the first defends");
        assert!(t.iter().any(|s| s.starts_with("Throw:")) && t.iter().any(|s| s.starts_with("Defence:")), "{t:?}");
        assert!(!t.iter().any(|s| s == "Cutter"), "{t:?}");
    }
    w.sim.m.holder = None;
    w.sim.m.phase = Phase::FLIGHT;
    w.h.pad2.aiming = false;
    let (n1, n2, t) = drawn(&mut w);
    assert_eq!((n1, n2), (Some(false), Some(true)), "the second pad's player has no disc; the first defends");
    assert_eq!(t.iter().filter(|s| *s == "Cutter").count(), 1, "one cutter's wheel: {t:?}");
    assert!(t.iter().any(|s| s.starts_with("Defence:")), "the first pad's defence wheel: {t:?}");
    assert!(!t.iter().any(|s| s.starts_with("Throw:")), "no throws on either wheel: {t:?}");
}

#[test]
fn a_defender_always_sees_jump_and_lay_out() {
    for (state, flying) in [("marking", false), ("disc in the air", true)] {
        let (mut w, _, _) = game_hold(&format!("tuekeys_defjump_{flying}"), "own");
        let t = w.h.pad.team_of(&w.sim.m);
        let opp = w.sim.m.teams[1 - t as usize][0];
        w.sim.m.offence = 1 - t;
        w.sim.m.take_(Some(opp));
        w.sim.m.switch_human();
        if flying {
            w.sim.m.holder = None;
            w.sim.m.phase = Phase::FLIGHT;
        } else {
            let mk = w.sim.m.marker_();
            w.sim.m.human = mk;
            assert!(w.sim.m.human.is_some(), "she marks the thrower");
        }
        let h0 = hud(&mut w);
        let mut kv = h0.keys.clone().unwrap();
        let cells = h0.key_cells(&mut w.sim.m, &kv, None, t);
        assert_eq!(what(&cells, "7"), "lay out", "{state}: 7 lays out");
        assert_eq!(what(&cells, "9"), "jump", "{state}: 9 jumps");
        let before = lit_ids(&cells);
        for (code, id) in [(KeyCode::Numpad7, "7"), (KeyCode::Numpad9, "9")] {
            kv.held = vec![code];
            let now = lit_ids(&h0.key_cells(&mut w.sim.m, &kv, None, t));
            let more: Vec<_> = now.into_iter().filter(|i| !before.contains(i)).collect();
            assert_eq!(more, vec![id], "{state}: {id} held lights itself only");
        }
        for simple in [false, true] {
            w.h.keyboard = false;
            let mut h1 = hud(&mut w);
            h1.net_min = false;
            if let Some(p) = h1.pad.as_mut() {
                p.simple = simple;
            }
            let mut cv = crate::canvas::Canvas::for_test();
            h1.draw(&mut cv, &mut w.sim.m);
            let texts = cv.texts();
            assert!(texts.iter().any(|s| s.contains("LT lay out") && s.contains("RT jump")), "{state}, simple {simple}: the pad's lay out and jump: {texts:?}");
            w.h.keyboard = true;
        }
    }
}

#[test]
fn the_cutter_wheel_is_never_empty_and_the_keyboard_sees_its_chart() {
    let (mut w, _, _) = game_hold("tuekeys_wheel_netmin", "mate");
    for net_min in [true, false] {
        w.h.keyboard = false;
        let mut h = hud(&mut w);
        h.net_min = net_min;
        let mut cv = crate::canvas::Canvas::for_test();
        h.draw(&mut cv, &mut w.sim.m);
        let t = cv.texts();
        assert!(t.iter().any(|s| s == "NO DISC") && t.iter().any(|s| s == "left stick: run"), "net_min {net_min}: the pad cutter's wheel has its lines: {t:?}");
        assert!(!t.iter().any(|s| s == "hammer" || s == "LT bounce"), "net_min {net_min}: no throws: {t:?}");
        w.h.keyboard = true;
        let mut h = hud(&mut w);
        h.net_min = net_min;
        assert!(h.keys.is_some(), "the keyboard chart");
        let mut cv = crate::canvas::Canvas::for_test();
        h.draw(&mut cv, &mut w.sim.m);
        let t = cv.texts();
        assert!(t.iter().filter(|s| *s == "run").count() == 4, "net_min {net_min}: the four arrows run: {t:?}");
        assert!(!t.iter().any(|s| s == "hammer" || s == "backhand" || s == "forehand" || s == "dump" || s == "NO DISC"), "net_min {net_min}: no throws, no wheel: {t:?}");
    }
    vu_sim::fixes::set("receiver_commands", true);
    let mine = w.sim.m.own_of(w.h.pad.team_of(&w.sim.m)).unwrap();
    assert!(w.until(4000, |w| { let m = &mut w.sim.m; m.phase == Phase::FLIGHT && m.thrower != Some(mine) && !m.is_pull && m.recv_may_() }), "a team-mate's throw in the air");
    w.h.keyboard = false;
    let mut h = hud(&mut w);
    h.net_min = true;
    let mut cv = crate::canvas::Canvas::for_test();
    h.draw(&mut cv, &mut w.sim.m);
    let t = cv.texts();
    assert!(t.iter().any(|s| s == "LT: dive") && t.iter().any(|s| s == "RT: jump"), "in the air: {t:?}");
}
