// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use bob_launcher::model::{Cur, Screen, State};

fn rows(s: &State) -> Vec<(String, String, String)> { s.rows().into_iter().map(|r| (r.id, r.label, r.value)).collect() }
fn at(s: &State, label: &str) -> usize {
    rows(s).iter().position(|r| r.1.trim_start_matches("\u{25b6} ").trim() == label).unwrap_or_else(|| panic!("no row {label}: {:?}", rows(s)))
}
fn tick(s: &mut State, n: usize) { for _ in 0..n { s.controls.as_mut().unwrap().tick(); } }

#[test]
fn settings_open_the_two_ways_and_the_file_goes_to_the_game() {
    let root = std::env::temp_dir().join(format!("bobl-controls-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("cfg")).unwrap();
    let ev = root.join("none.ev");
    std::fs::write(&ev, b"").unwrap();
    let list = root.join("pads.txt");
    std::fs::write(&list, format!("evdev:/by-id/s\tTest stick\t{0}\t\nevdev:/by-id/t\tTest throttle\t{0}\tthrottle\nevdev:/by-id/r\tTest rudder pedals\t{0}\tpedals\n", ev.display())).unwrap();
    unsafe { std::env::set_var("BOB_TEST_PADS", &list); }
    let cfg = root.join("cfg").to_string_lossy().into_owned();
    let mut s = State::new(Box::new(move |k| (k == "XDG_CONFIG_HOME").then(|| cfg.clone())), false, None);
    s.set_screen(Screen::Settings);
    let r = rows(&s);
    assert!(r.iter().any(|x| x.0 == "ctl_wizard") && r.iter().any(|x| x.0 == "ctl_assign" && x.2 == "not set: automatic"), "{r:?}");

    let i = r.iter().position(|x| x.0 == "ctl_assign").unwrap();
    s.use_row(i);
    assert_eq!(s.screen, Screen::Controls);
    let v = |s: &State, l: &str| rows(s)[at(s, l)].2.clone();
    assert!(v(&s, "Roll (ailerons)").contains("Joystick: axis 1 (X)"), "{:?}", rows(&s));
    assert!(v(&s, "Throttle").contains("Throttle: axis 1 (throttle)"), "{}", v(&s, "Throttle"));
    assert!(v(&s, "Rudder").contains("Rudder pedals: axis 1 (gas)"), "{}", v(&s, "Rudder"));
    assert!(!rows(&s).iter().any(|x| x.1.contains("Test ")), "no device's own name on screen");
    let k = at(&s, "Start the engine (Ctrl+S)");
    s.cur = Cur::Row(k);
    s.use_row(k);
    assert!(s.controls.as_ref().unwrap().listening());
    tick(&mut s, 8);
    s.controls.as_mut().unwrap().lives[0].set_button(0x123, true);
    tick(&mut s, 2);
    assert!(v(&s, "Start the engine (Ctrl+S)").contains("Joystick: button 4"), "{}", v(&s, "Start the engine (Ctrl+S)"));
    s.controls.as_mut().unwrap().lives[0].set_button(0x123, false);
    let g = at(&s, "Undercarriage up / down");
    s.adjust(g, 1);
    assert!(v(&s, "Undercarriage up / down").contains("Joystick: axis 1 (X) (+ half)"), "{}", v(&s, "Undercarriage up / down"));
    s.cur = Cur::Row(g);
    s.backspace();
    assert!(v(&s, "Undercarriage up / down").contains('\u{2014}'));
    s.use_row(at(&s, "Fire guns (trigger)"));
    assert!(s.controls_back() && s.screen == Screen::Controls && !s.controls.as_ref().unwrap().listening());
    s.use_row(at(&s, "Save"));
    let dir = root.join("cfg").join("sgw").join("bob_launcher");
    let conf = bob_launcher::controls::conf_path(&dir);
    let text = std::fs::read_to_string(&conf).expect("saved");
    assert!(text.contains("bind start_engine 1 button 0x123") && text.contains("bind throttle 2 axis 0x06 full"), "{text}");
    assert_eq!(bob_launcher::controls::env_of(&dir), Some(("BOB_CONTROLS".into(), conf.to_string_lossy().into_owned())));
    assert!(s.controls_back() && s.screen == Screen::Settings && s.controls.is_none());
    let r = rows(&s);
    assert!(r.iter().any(|x| x.0 == "ctl_assign" && x.2.starts_with("in use: 8 commands on 3 controllers")), "{r:?}");
    assert!(r.iter().any(|x| x.0 == "joystick" && x.2.contains("the assigned controls come first")));

    let i = rows(&s).iter().position(|x| x.0 == "ctl_wizard").unwrap();
    s.use_row(i);
    assert!(rows(&s)[0].1.contains("Step 1 of 33: Pitch (elevator)"), "{:?}", rows(&s)[0]);
    tick(&mut s, 8);
    s.controls.as_mut().unwrap().lives[0].set_axis(1, 0.9);
    tick(&mut s, 2);
    assert!(rows(&s)[0].1.contains("Step 2 of 33: Roll"), "{:?}", rows(&s)[0]);
    s.controls.as_mut().unwrap().lives[0].set_axis(1, 0.0);
    tick(&mut s, 8);
    s.controls.as_mut().unwrap().lives[0].set_button(0x121, true);
    tick(&mut s, 2);
    s.controls.as_mut().unwrap().lives[0].set_button(0x121, false);
    assert!(rows(&s)[0].1.contains("Step 3 of 33: Rudder"), "{:?}", rows(&s)[0]);
    s.use_row(at(&s, "Back"));
    assert!(rows(&s)[0].1.contains("Step 2 of 33"));
    while rows(&s).iter().any(|x| x.1 == "Skip this one") { s.use_row(at(&s, "Skip this one")); }
    assert!(s.info().contains("Done: 1 set, 32 skipped"), "the summary's head on the help line: {}", s.info());
    assert!(rows(&s).iter().any(|x| x.1 == "Throttle" && x.2.ends_with("(skipped)")), "{:?}", rows(&s));
    s.use_row(at(&s, "Save"));
    let text = std::fs::read_to_string(&conf).unwrap();
    assert!(text.contains("bind pitch 1 axis 0x01 full") && text.contains("bind start_engine"), "the skipped keep what they had: {text}");
    let _ = std::fs::remove_dir_all(&root);
}
