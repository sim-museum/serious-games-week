// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;

use iq_sgwplay::pads::SharedPads;
use sgw::week::{Child, LaunchCmd, Spawner, Week, build_menu_with};
use slint::{ComponentHandle, Model};

struct FakeChild;

impl Child for FakeChild {
    fn running(&mut self) -> bool {
        false
    }
}

#[derive(Clone, Default)]
struct Fake(Rc<RefCell<Vec<LaunchCmd>>>);

impl Spawner for Fake {
    fn spawn(&self, cmd: &LaunchCmd) -> io::Result<Box<dyn Child>> {
        self.0.borrow_mut().push(cmd.clone());
        Ok(Box::new(FakeChild))
    }
}

const BANNED: [&str; 6] = ["More player", "more player", "another player", "+ A player", "players here", "this computer:"];

#[test]
fn setup_first_then_join_and_host_stay_simple_in_every_game() {
    i_slint_backend_testing::init_no_event_loop();
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("sgw_first_screens_{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    unsafe {
        iq_common::test_support::isolate_home(&home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("SGW_SCREENS", "2");
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
    }
    let fake = Fake::default();
    let pads = SharedPads::new();
    let week = Week::new(Box::new(fake.clone()), PathBuf::from("/fake/path/sgw"), Some(PathBuf::from("/fake/suite")));
    let (menu, _t, ctl) = build_menu_with(week, Box::new(pads.clone()), false);
    menu.show().unwrap();
    pads.plug("/dev/pad1", "Pad One");
    pads.plug("/dev/pad2", "Pad Two");
    let mut checked = vec![];
    for (day, game) in [(0usize, "Poker"), (1, "Vancouver Ultimate"), (2, "Kramnik Chess"), (3, "Go"), (4, "Bridge"), (5, "Sim Racing"), (6, "Flight sim")] {
      for mode in ["join", "host"] {
        ctl.open_lobby(day);
        ctl.pump();
        if !menu.get_lobby_open() {
            continue;
        }
        let s = menu.get_lobby_setup();
        assert!(s.choose && !s.on, "{game}: Host or Join first");
        assert_eq!(menu.get_lobby().ok_text, "", "{game}: no OK button on the choice");
        assert_eq!(menu.get_lobby().modes.row_count(), 0, "{game}: no chips on the choice");
        menu.invoke_lobby_setup_act(mode.into(), -1, 0, "".into());
        ctl.pump();
        let s = menu.get_lobby_setup();
        assert!(s.on && !s.choose && s.back, "{game} {mode}: the rows after the choice");
        assert_eq!(s.rows.row_count(), if mode == "host" { 2 } else { 1 }, "{game} {mode}");
        assert_eq!(s.rows.row_data(0).unwrap().label, "You");
        assert_eq!(s.add_here, "+ Add another player on this PC (not common)", "{game}");
        assert_eq!(s.add_net, "", "{game} {mode}: the network row is Host's, there from the start");
        assert_eq!(menu.get_lobby().ok_text, "Next");
        assert_eq!(menu.get_lobby().modes.row_count(), 0, "{game}: no Join / Host on the rows");
        menu.invoke_lobby_setup_act("name".into(), 0, 0, "Ann".into());
        menu.invoke_lobby_setup_act("add-here".into(), -1, 0, "".into());
        menu.invoke_lobby_setup_act("name".into(), 1, 0, "Bo".into());
        assert_eq!(menu.get_lobby_setup().rows.row_data(1).unwrap().name, "Bo", "{game}: a player on this PC");
        assert!(menu.get_lobby().ok_enabled, "{game}: {}", menu.get_lobby().trouble);
        menu.invoke_lobby_ok();
        ctl.pump();
        let s = menu.get_lobby_setup();
        assert!(!s.on && s.back, "{game}: Next goes to {mode}");
        {
            for b in ["a", "x"] {
                pads.press("/dev/pad1", b);
                pads.press("/dev/pad2", b);
                ctl.pump();
            }
            let l = menu.get_lobby();
            assert!(menu.get_lobby_open(), "{game} {mode}: still open");
            assert_eq!(if mode == "join" { l.join } else { !l.join }, true, "{game}: {mode}");
            assert_eq!(l.modes.row_count(), 0, "{game}: the way was chosen first: no chips");
            let extra_states: Vec<i32> = menu.get_lobby_extra_name_states().iter().collect();
            let shown_extras: Vec<String> = l.extras.iter().zip(extra_states.iter().chain(std::iter::repeat(&8))).filter(|(_, s)| **s != -2).map(|(r, _)| format!("{} {}", r.seat, r.who)).collect();
            assert!(shown_extras.is_empty(), "{game} {mode}: more-player rows shown: {shown_extras:?}");
            let name_states: Vec<i32> = menu.get_lobby_name_states().iter().collect();
            assert!(name_states.iter().all(|s| *s < 0), "{game} {mode}: no name box again: {name_states:?}");
            assert!(menu.get_lobby_join_pcolours().row_count() == 0 && !menu.get_lobby_join_name_need(), "{game} {mode}: no name or colour again");
            let summary = menu.get_lobby_setup().summary.to_string();
            assert!(summary.contains("Ann") && summary.contains("Bo"), "{game} {mode}: the players named once: {summary}");
            let words = format!(
                "{} | {} | {} | {} | {} | {} | {} | {} | {} | {}",
                l.title, l.head, menu.get_lobby_mode_words(), l.hint, l.trouble, l.pad_seen, menu.get_lobby_ok_why(), menu.get_lobby_layout_text(), menu.get_lobby_table_text(), menu.get_lobby_tell()
            );
            for b in BANNED {
                assert!(!words.contains(b), "{game} {mode}: {b:?} on Join / Host: {words}");
            }
            checked.push(format!("{game} {mode}"));
        }
        menu.invoke_lobby_cancel();
        ctl.pump();
      }
    }
    for g in ["Poker", "Kramnik Chess", "Go", "Bridge", "Sim Racing", "Flight sim"] {
        assert!(checked.iter().any(|c| c.starts_with(g)), "{g}'s week-menu lobby was checked: {checked:?}");
    }
    assert!(fake.0.borrow().is_empty(), "nothing started");
}
