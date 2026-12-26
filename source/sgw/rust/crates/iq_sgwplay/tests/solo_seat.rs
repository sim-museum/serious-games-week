// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_sgwplay::lobby::{Focus, LobbyModel, Outcome};
use iq_sgwplay::pads::{InjectedPads, PadSource};
use iq_sgwplay::seats::{KEYBOARD, Rules, default_plan, require_names};

fn own_home() {
    let h = std::env::temp_dir().join(format!("iq_sgwplay_solo_seat_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe {
        std::env::set_var("HOME", &h);
        std::env::set_var("XDG_CONFIG_HOME", h.join(".config"));
    }
}

fn racing() -> Rules {
    require_names(Rules { max_here: 2, one_device_per_seat: true, ..Rules::new("racer_solo_seat", "Sim Racing", &["Car 1", "Car 2", "Car 3", "Car 4"], 47700) })
}

fn solo(src: &mut InjectedPads) -> LobbyModel {
    own_home();
    let r = racing();
    LobbyModel::new(r.clone(), Some(default_plan(&r)), "", src.pads(), 1).into_solo()
}

fn player_row_shown(m: &LobbyModel) -> bool {
    let v = m.view();
    v.name_states[0] >= 0 && m.plan.seats[0].kind == "here" && !v.trouble.contains("Nobody plays")
}

#[test]
fn the_keyboard_is_the_default_seat() {
    let mut src = InjectedPads::new();
    let m = solo(&mut src);
    assert_eq!(m.plan.seats[0].device, KEYBOARD);
    assert!(player_row_shown(&m), "{}", m.view().trouble);
    assert_eq!(m.view().rows[0].who, "Keyboard and mouse");
}

#[test]
fn a_pads_presses_never_give_the_seat_to_the_computer() {
    let mut src = InjectedPads::new();
    src.plug("gilrs:0", "Microsoft X-Box 360 pad");
    let mut m = solo(&mut src);
    m.pad_pressed("gilrs:0", "a", false);
    assert_eq!(m.plan.seats[0].device, "gilrs:0");
    for n in ["a", "a", "left", "left", "left", "right", "right", "right", "a"] {
        m.pad_pressed("gilrs:0", n, false);
        assert!(player_row_shown(&m), "after {n}: {:?} {}", m.plan.seats[0], m.view().trouble);
    }
    for d in [-1, -1, -1, 1, 1, 1, 1] {
        m.step_who(0, d);
        assert!(player_row_shown(&m), "step {d}: {:?}", m.plan.seats[0]);
    }
    for k in 0..m.choices(m.mode_key()).len() {
        m.set_who(0, k);
        assert!(player_row_shown(&m), "choice {k}: {:?}", m.plan.seats[0]);
    }
}

#[test]
fn a_pad_pulled_out_hands_the_seat_back_to_the_keyboard() {
    let mut src = InjectedPads::new();
    src.plug("gilrs:0", "Microsoft X-Box 360 pad");
    let mut m = solo(&mut src);
    m.pad_pressed("gilrs:0", "b", false);
    assert_eq!(m.plan.seats[0].device, "gilrs:0");
    m.set_pads(vec![]);
    assert!(player_row_shown(&m), "{:?}", m.plan.seats[0]);
    assert_eq!(m.plan.seats[0].device, KEYBOARD);
    m.set_name(0, "Ann");
    m.set_colour(0, 0);
    assert!(m.ok_enabled(), "{}", m.view().trouble);
}

#[test]
fn a_on_the_players_row_opens_the_name_board() {
    let mut src = InjectedPads::new();
    src.plug("gilrs:0", "Pad");
    let mut m = solo(&mut src);
    m.pad_pressed("gilrs:0", "x", false);
    assert_eq!(m.focus, Focus::Who(0));
    assert_eq!(m.pad_pressed("gilrs:0", "a", false), Outcome::None);
    assert!(m.typing(), "A on the name row types the name");
}

#[test]
fn a_stick_takes_the_seat_only_where_the_game_offers_sticks() {
    let mut src = InjectedPads::new();
    src.plug("gilrs:1", "Logitech Logitech Extreme 3D");
    for controllers in [false, true] {
        own_home();
        let r = Rules { controllers, ..racing() };
        let mut m = LobbyModel::new(r.clone(), Some(default_plan(&r)), "", src.pads(), 1).into_solo();
        for n in ["down", "left", "lstick:0.5,0.5"] {
            m.controller_pressed("gilrs:1", n, false);
            assert_eq!(m.plan.seats[0].device, KEYBOARD, "{n}: directions give no seat");
        }
        m.controller_pressed("gilrs:1", "a", false);
        assert_eq!(m.plan.seats[0].device, if controllers { "gilrs:1" } else { KEYBOARD });
        let f = m.focus;
        m.controller_pressed("gilrs:1", "a", false);
        m.controller_pressed("gilrs:1", "start", false);
        assert_eq!((m.focus, m.typing(), m.accepted.is_none()), (f, false, true), "the stick moves nothing on the form");
        assert!(player_row_shown(&m));
    }
}
