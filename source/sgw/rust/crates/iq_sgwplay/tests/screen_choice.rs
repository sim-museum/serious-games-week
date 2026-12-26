// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_sgwplay::lobby::{Focus, LobbyModel};
use iq_sgwplay::seats::{KEYBOARD, Plan, Rules, default_plan};

fn own_home() {
    let h = std::env::temp_dir().join(format!("iq_sgwplay_screen_choice_{}", std::process::id()));
    std::fs::create_dir_all(&h).unwrap();
    unsafe {
        std::env::set_var("HOME", &h);
        std::env::set_var("XDG_CONFIG_HOME", h.join(".config"));
    }
}

fn either() -> Rules {
    Rules { max_here: 2, layout: "either".into(), ..Rules::new("go", "Go", &["Black", "White"], 47812) }
}

fn lobby(rules: Rules, screens: i64) -> LobbyModel {
    own_home();
    let plan = default_plan(&rules);
    LobbyModel::new(rules, Some(plan), "Dan", vec![], screens)
}

fn two_here(m: &mut LobbyModel) {
    m.set_pads(vec![iq_sgwplay::pads::PadInfo { path: "padB".into(), name: "Pad two".into() }]);
    m.set_who(1, 2);
}

#[test]
fn the_choice_appears_only_for_either_games_with_two_players_here() {
    let mut m = lobby(either(), 2);
    assert_eq!(m.view().layout_text, "", "one player here: nothing to choose");
    two_here(&mut m);
    assert_eq!(m.view().layout_text, "Each player on their own monitor");
    m.set_mode_key("join");
    assert_eq!(m.view().layout_text, "", "not when joining");
    for layout in ["own_screen", "shared"] {
        let mut k = lobby(Rules { layout: layout.into(), ..either() }, 2);
        two_here(&mut k);
        assert_eq!(k.view().layout_text, "", "{layout}");
        k.step_layout(1);
        assert!(!k.plan.share_screen);
    }
}

#[test]
fn own_monitors_gives_distinct_monitors_and_the_count_warning_with_one() {
    let mut m = lobby(either(), 2);
    two_here(&mut m);
    let s: Vec<i64> = m.plan.here().iter().map(|s| s.screen).collect();
    assert_eq!(s.len(), 2);
    assert_ne!(s[0], s[1], "the lobby spreads the players over the monitors: {s:?}");
    assert!(m.ok_enabled(), "{:?}", m.trouble);
    let mut one = lobby(either(), 1);
    two_here(&mut one);
    assert!(!one.ok_enabled());
    assert_eq!(one.trouble, vec![iq_pad::seat::monitor_warning(2, 1).unwrap()]);
    one.set_share_screen(true);
    assert!(one.ok_enabled(), "{:?}", one.trouble);
    assert!(one.plan.share_screen);
    assert_eq!(one.view().layout_text, "Share one screen");
    one.step_layout(1);
    assert!(!one.plan.share_screen);
    assert!(!one.ok_enabled());
}

#[test]
fn sharing_puts_everyone_on_the_main_players_monitor_and_has_no_copies() {
    let mut m = lobby(either(), 2);
    two_here(&mut m);
    assert_eq!(m.plan.child_seats().len(), 1, "own monitors: the other player gets a window");
    m.set_share_screen(true);
    let screens: Vec<i64> = m.plan.here().iter().map(|s| s.screen).collect();
    assert_eq!(screens[0], screens[1]);
    assert!(m.plan.child_seats().is_empty());
    assert_eq!(m.plan.main_seat().map(|s| s.device.as_str()), Some(KEYBOARD));
    assert!(m.accept().is_ok());
}

#[test]
fn the_row_is_a_pad_stop_only_when_offered() {
    let mut m = lobby(either(), 2);
    assert!(!m.stops().contains(&Focus::Layout));
    two_here(&mut m);
    assert_eq!(m.stops()[..2], [Focus::Mode, Focus::Layout]);
    m.focus = Focus::Layout;
    assert!(m.view().layout_focus);
    m.nav("right");
    assert!(m.plan.share_screen);
    m.nav("a");
    assert!(!m.plan.share_screen);
}

#[test]
fn the_plan_json_carries_the_choice_only_when_it_is_not_the_default() {
    let r = either();
    let mut p = default_plan(&r);
    assert!(!p.to_json().contains("share_screen"), "the default is not written");
    p.share_screen = true;
    let text = p.to_json();
    assert!(text.contains("\"share_screen\": true"), "{text}");
    assert!(Plan::from_json(&text).unwrap().share_screen);
    assert!(!Plan::from_json(&default_plan(&r).to_json()).unwrap().share_screen);
}
