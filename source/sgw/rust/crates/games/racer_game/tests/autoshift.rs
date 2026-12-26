// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::{start_gearbox, tracks_dir, AiDrive, Driver, SessionSource};
use racer_launcher::calib::{Ctrl, JoyMap};
use racer_view::input::{InputState, PlayerInput};
use racer_view::live::WorldSource;
use std::path::PathBuf;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }
fn source(driver: Driver) -> Option<SessionSource> {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join("monza.cars.json").exists() || !data.exists() { eprintln!("no start pack / data root: skipped"); return None; }
    let (s, _) = racer_session::Session::free_from_pack(&data, &tracks_dir(&data), &pack, "monza").expect("session");
    Some(SessionSource::new(s, driver))
}
fn pad(map: JoyMap) -> InputState { InputState::new(map, None, false) }

#[test]
fn the_steady_line_shows_while_auto_is_on_and_hides_when_off_and_in_a_replay() {
    let Some(mut src) = source(Driver::Person) else { return };
    src.auto_button = Some("button 5".into());
    assert!(src.auto, "auto starts on");
    src.step(&PlayerInput::default());
    assert_eq!(src.notes().steady.as_deref(), Some("Auto shift: press button 5 to shift yourself"));
    src.step(&PlayerInput { toggle_auto: true, ..Default::default() });
    assert!(!src.auto);
    let n = src.notes();
    assert_eq!((n.steady, n.brief.as_deref()), (None, Some("Automatic shifting off")));
    src.step(&PlayerInput { toggle_auto: true, ..Default::default() });
    let n = src.notes();
    assert!(n.steady.is_some() && n.brief.as_deref() == Some("Automatic shifting on"), "{n:?}");
    for _ in 0..200 { src.step(&PlayerInput::default()); }
    assert_eq!(src.notes().brief, None);
    assert!(src.notes().steady.is_some());
    src.auto_button = None;
    assert_eq!(src.notes().steady.as_deref(), Some("Auto shift: press G to shift yourself"));
    let Some(mut rep) = source(Driver::Auto) else { return };
    rep.step(&PlayerInput::default());
    assert_eq!((rep.notes().steady, rep.notes().brief), (None, None));
    assert!(!rep.can_pause());
}

#[test]
fn the_ai_driver_counts_down_three_seconds_then_drives_and_hands_back() {
    let Some(mut src) = source(Driver::Person) else { return };
    assert!(src.can_pause(), "a local race can pause");
    assert!(src.session.net.is_none() && src.session.net_may_pause());
    src.net = true;
    assert!(src.can_pause(), "no network session: alone, the pause stays");
    src.net = false;
    src.step(&PlayerInput { toggle_ai: true, ..Default::default() });
    assert!(matches!(src.ai_state(), AiDrive::Counting(_)));
    for _ in 0..180 { src.step(&PlayerInput::default()); }
    assert_eq!(src.ai_state(), AiDrive::On);
    assert_eq!(src.notes().steady, None, "the AI is driving: no shift line");
    src.step(&PlayerInput { toggle_ai: true, ..Default::default() });
    assert_eq!(src.ai_state(), AiDrive::Off);
    assert_eq!(src.notes().brief.as_deref(), Some("You are driving"));
}

#[test]
fn a_device_without_shift_buttons_starts_in_automatic_whatever_the_saved_choice() {
    let stick_no_buttons = pad(JoyMap { up_btn: 0, dn_btn: 0, clutch_btn: 0, clutch: Ctrl::new(0, 0.0, 1.0), ..JoyMap::default() });
    let (auto, say) = start_gearbox(true, Some(&stick_no_buttons), 3);
    assert!(auto);
    assert_eq!(say.as_deref(), Some("No shift buttons calibrated: automatic shifting"));
    let no_clutch = pad(JoyMap { clutch_btn: 0, clutch: Ctrl::new(0, 0.0, 1.0), ..JoyMap::default() });
    let (auto, say) = start_gearbox(true, Some(&no_clutch), 3);
    assert!(!auto && say.unwrap().contains("automatic clutch"));
    assert!(racer_game::auto_clutch(Some(&no_clutch), 3));
    let wheel = pad(JoyMap { up_btn: 2, dn_btn: 1, clutch: Ctrl::new(3, 1.0, -1.0), clutch_btn: 0, ..JoyMap::default() });
    let (auto, say) = start_gearbox(true, Some(&wheel), 4);
    assert!(!auto);
    assert!(say.unwrap().contains("shift up button 2, shift down button 1, clutch axis 3"));
    assert_eq!(start_gearbox(false, Some(&wheel), 4), (true, None));
    assert_eq!(start_gearbox(true, Some(&InputState::keyboard()), 0), (true, None));
    assert_eq!(start_gearbox(true, None, 0), (true, None));
}
