// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::*;
use crate::pick::Entry;
use iq_sgwplay::seats::{Plan, Seat};

fn x360(id: i64) -> Dev {
    Dev { id, name: "Xbox 360 Controller".into(), raw: Default::default(), entity: None }
}

fn defence() -> (Match, Human) {
    let c = crate::args::init(true);
    let mut m = Match::new(7, c.human_side());
    m.async_ai = false;
    setup_match(&mut m);
    m.start_practice("defence", 1);
    let mut h = Human::new(c);
    h.devices.push(x360(0));
    h.keyboard = false;
    for _ in 0..1200 {
        h.drive(&mut m);
        let t = h.pad.team_of(&m);
        if m.human.is_some() && t >= 0 && m.offence != t && m.phase == Phase::HOLD {
            return (m, h);
        }
        m.step(DT);
    }
    panic!("the defence practice: the human never defended");
}

fn me(m: &Match) -> usize {
    m.human.expect("the human's defender")
}

fn frames(m: &mut Match, h: &mut Human, n: usize) {
    for _ in 0..n {
        h.drive(m);
        m.step(DT);
    }
}

#[test]
fn rt_crossing_half_way_jumps_once_per_press_on_defence() {
    let (mut m, mut h) = defence();
    let p = me(&m);
    let j0 = m.jumps;
    h.push_pad_axis(0, ja::TRIGGER_RIGHT, 0.3);
    frames(&mut m, &mut h, 2);
    assert_eq!(m.jumps, j0, "a light touch: no jump");
    h.push_pad_axis(0, ja::TRIGGER_RIGHT, 0.6);
    h.drive(&mut m);
    assert_eq!((m.jumps, m.jump_by), (j0 + 1, Some(p)), "past half-way: she jumps (action {:?})", h.pad.last_action);
    assert!(m.pl[p].air > 0.0 && m.pl[p].jump_h > 0.0);
    m.step(DT);
    h.push_pad_axis(0, ja::TRIGGER_RIGHT, 0.95);
    frames(&mut m, &mut h, 240);
    assert_eq!(m.jumps, j0 + 1, "RT held: one jump, not one after another");
    h.push_pad_axis(0, ja::TRIGGER_RIGHT, 0.0);
    frames(&mut m, &mut h, 2);
    assert_eq!(m.pl[p].air, 0.0, "landed");
    h.push_pad_axis(0, ja::TRIGGER_RIGHT, 1.0);
    frames(&mut m, &mut h, 1);
    assert_eq!(m.jumps, j0 + 2, "pressed again: the next jump");
}

#[test]
fn rt_from_bevy_analogue_and_digital_triggers_jumps_on_defence() {
    use bevy::input::gamepad::{GamepadAxis, GamepadButton as B, RawGamepadAxisChangedEvent, RawGamepadButtonChangedEvent, RawGamepadEvent};
    for (mode, ramp) in [("analogue button", &[0.2f32, 0.45, 0.7, 1.0][..]), ("axis 0..1", &[0.2, 0.45, 0.7, 1.0][..]), ("axis -1..1", &[-1.0, -0.2, 0.4, 1.0][..]), ("digital", &[1.0][..])] {
        let (mut m, h) = defence();
        let p = me(&m);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin)).add_message::<CursorMoved>().insert_resource(h).add_systems(First, collect_input);
        let pad = app.world_mut().spawn_empty().id();
        let conn = GamepadConnectionEvent::new(pad, GamepadConnection::Connected { name: "Xbox 360 Controller".into(), vendor_id: Some(0x045e), product_id: Some(0x028e) });
        app.world_mut().write_message(RawGamepadEvent::Connection(conn.clone()));
        app.world_mut().write_message(conn);
        app.update();
        app.update();
        let send = |app: &mut App, v: f32| {
            if mode.starts_with("axis") {
                app.world_mut().write_message(RawGamepadEvent::Axis(RawGamepadAxisChangedEvent::new(pad, GamepadAxis::RightZ, v)));
                app.world_mut().write_message(RawGamepadAxisChangedEvent::new(pad, GamepadAxis::RightZ, v));
            } else {
                app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, B::RightTrigger2, v)));
                app.world_mut().write_message(RawGamepadButtonChangedEvent::new(pad, B::RightTrigger2, v));
            }
            app.update();
            app.update();
        };
        let j0 = m.jumps;
        let mut steps = 0;
        for &v in ramp {
            send(&mut app, v);
            let mut h = app.world_mut().remove_resource::<Human>().unwrap();
            frames(&mut m, &mut h, 1);
            steps += 1;
            if m.jumps == j0 {
                assert!(v < 0.5 || mode == "axis -1..1", "{mode}: at {v} she should have jumped");
            }
            app.insert_resource(h);
        }
        assert_eq!((m.jumps, m.jump_by), (j0 + 1, Some(p)), "{mode}: one jump over {steps} readings");
        let back = if mode == "axis -1..1" { -1.0 } else { 0.0 };
        send(&mut app, back);
        let h = app.world_mut().remove_resource::<Human>().unwrap();
        assert!(h.read_pad(0).2[1] < 0.05, "{mode}: let go reads 0");
    }
}

#[test]
fn rt_jumps_with_a_let_go_calibration_loaded() {
    let (mut m, mut h) = defence();
    let broken = r#"{"a":{"button":0},"b":{"button":1},"back":{"button":4},"down":{"button":12},"guide":{"button":5},
        "l3":{"button":7},"lb":{"button":9},"left":{"button":13},"ls":{"x":0,"sx":1,"y":1,"sy":1},"lt":{"axis":4,"sign":1},
        "r3":{"button":8},"rb":{"button":10},"right":{"button":14},"rs":{"x":2,"sx":1,"y":3,"sy":1},"rt":{"axis":4,"sign":-1},
        "start":{"button":6},"up":{"button":11},"x":{"button":2},"y":{"button":3}}"#;
    assert!(h.bind1.from_json(broken));
    let j0 = m.jumps;
    h.push_pad_axis(0, ja::TRIGGER_RIGHT, 1.0);
    frames(&mut m, &mut h, 1);
    assert_eq!(m.jumps, j0 + 1, "RT jumps");
    h.push_pad_axis(0, ja::TRIGGER_RIGHT, 0.0);
    frames(&mut m, &mut h, 90);
    let l0 = m.layouts;
    h.push_pad_axis(0, ja::TRIGGER_LEFT, 1.0);
    frames(&mut m, &mut h, 1);
    assert_eq!(m.layouts, l0 + 1, "LT lays out");
}

#[test]
fn keypad_9_jumps_on_defence() {
    let (mut m, mut h) = defence();
    h.keyboard = true;
    let j0 = m.jumps;
    h.push_key(kt::keys::KP_9, true, false, false, false, false);
    frames(&mut m, &mut h, 1);
    h.push_key(kt::keys::KP_9, false, false, false, false, false);
    assert_eq!((m.jumps, m.jump_by), (j0 + 1, m.human), "9: a jump");
}

fn match_with(pads: &[i64]) -> (Match, Human, Vec<i64>) {
    let c = crate::args::init(true);
    let mut m = Match::new(7, c.human_side());
    m.async_ai = false;
    setup_match(&mut m);
    let mut h = Human::new(c);
    for &d in pads {
        h.devices.push(x360(d));
    }
    h.keyboard = false;
    let mut seats: Vec<Seat> = pads.iter().map(|d| Seat::with(*d, "here", &format!("gilrs:{d}"), 0)).collect();
    for (s, n) in seats.iter_mut().zip(["Ann", "Bo"]) {
        s.name = n.into();
    }
    h.apply_here_plan(&Plan::new("ultimate", "local", seats));
    h.pick_sync();
    h.pick.on = true;
    let mut out = vec![];
    for (k, src) in ["pad1", "pad2"].iter().take(pads.len()).enumerate() {
        let i = h.pick.humans.iter().position(|x| x.src == *src).unwrap();
        h.pick.humans[i].pick = Some(Entry { team: 0, slot: 2 + 2 * k as i64, line: "both" });
        out.push(i as i64);
    }
    h.pick_start(&mut m);
    let seats = out.iter().map(|&i| h.pick.humans[i as usize].seat).collect();
    (m, h, seats)
}

fn until(m: &mut Match, h: &mut Human, ok: impl Fn(&Match) -> bool) -> bool {
    for _ in 0..30000 {
        h.drive(m);
        if ok(m) {
            return true;
        }
        m.step(DT);
    }
    false
}

#[test]
fn two_pads_here_each_rt_jumps_its_own_defender() {
    let (mut m, mut h, seats) = match_with(&[0, 1]);
    let (s1, s2) = (seats[0], seats[1]);
    assert!(s1 >= 0 && s2 >= 0, "both seated");
    let free = |m: &Match, s: i64| m.seat_player(s).is_some_and(|p| m.pl[p].air <= 0.0);
    assert!(until(&mut m, &mut h, |m| m.offence == 1 && m.phase == Phase::HOLD && free(m, s1) && free(m, s2)), "team 0 defends");
    let (p1, p2) = (m.seat_player(s1).unwrap(), m.seat_player(s2).unwrap());
    h.push_pad_axis(1, ja::TRIGGER_RIGHT, 1.0);
    frames(&mut m, &mut h, 1);
    assert!(m.pl[p2].air > 0.0 && m.pl[p1].air <= 0.0, "pad 2's RT: Bo's player jumps, Ann's stays down");
    h.push_pad_axis(0, ja::TRIGGER_RIGHT, 1.0);
    frames(&mut m, &mut h, 1);
    assert!(m.pl[p1].air > 0.0, "pad 1's RT: Ann's player jumps");
}

#[test]
fn rt_on_offence_jumps_only_the_receiver_while_the_disc_flies() {
    vu_sim::fixes::set("receiver_commands", true);
    let (mut m, mut h, seats) = match_with(&[0]);
    let s = seats[0];
    let mine = |m: &Match| m.seat_player(s).filter(|&p| m.pl[p].air <= 0.0 && m.holder != Some(p) && m.thrower != Some(p));
    assert!(until(&mut m, &mut h, |m| m.offence == 0 && m.phase == Phase::HOLD && mine(m).is_some()), "team 0 has the disc");
    let j0 = m.jumps;
    h.push_pad_axis(0, ja::TRIGGER_RIGHT, 1.0);
    h.drive(&mut m);
    assert_eq!(m.jumps, j0, "a team-mate holds the disc: RT jumps nobody");
    h.push_pad_axis(0, ja::TRIGGER_RIGHT, 0.0);
    assert!(until(&mut m, &mut h, |m| m.offence == 0 && m.phase == Phase::FLIGHT && !m.is_pull && m.release.is_some() && mine(m).is_some()), "a throw in the air");
    let p = mine(&m).unwrap();
    let j0 = m.jumps;
    h.push_pad_axis(0, ja::TRIGGER_RIGHT, 1.0);
    h.drive(&mut m);
    assert_eq!((m.jumps, m.jump_by), (j0 + 1, Some(p)), "the disc in the air: RT jumps her");
}
