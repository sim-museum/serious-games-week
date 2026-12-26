// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use bob_launcher::app::{pad_events, poll_game, refresh, start_game, App, GameCfg, LauncherWindow};
use bob_launcher::controls::{self, Calib};
use bob_launcher::model::{Screen, State};
use bob_launcher::{room, shot};
use iq_lobby::Controller;
use iq_pad::bind::RowId;
use iq_pad::dev::PadEvent;
use iq_sgwplay::seats::Plan;
use slint::ComponentHandle;

const W: u32 = 1280;
const H: u32 = 720;
const STICK: &str = "evdev:/by-id/usb-test-twist-stick-event-joystick";

fn state(tag: &str, plan: &Plan) -> (State, std::path::PathBuf) {
    let x = std::env::temp_dir().join(format!("bobl_sunctl_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&x);
    std::fs::create_dir_all(&x).unwrap();
    let xs = x.to_string_lossy().to_string();
    let st = State::new(Box::new(move |k| match k { "XDG_CONFIG_HOME" | "HOME" => Some(xs.clone()), "BOB_PLAYER_DIR" => Some(format!("{xs}/p")), "BOB_DRIVE_C" => Some(format!("{xs}/c")), _ => None }), false, Some(plan.clone()));
    (st, x)
}

fn shot(sw: &slint::platform::software_renderer::MinimalSoftwareWindow, name: &str) {
    let rgb = shot::render(sw, W, H);
    if let Ok(d) = std::env::var("SUNCTL_SHOT_DIR") {
        shot::write_png(&rgb, W, H, &format!("{d}/{name}.png")).unwrap();
    }
}

fn press(win: &LauncherWindow, a: &mut App, name: &str) {
    pad_events(win, a, vec![PadEvent { pad: String::new(), name: name.into(), repeat: false }]);
}

fn settings_value(a: &App, id: &str) -> String {
    a.st.rows_for(Screen::Settings).into_iter().find(|r| r.id == id).map(|r| r.value).unwrap_or_default()
}

fn stick(a: &mut App) -> &mut iq_pad::bind::Live {
    a.st.controls.as_mut().unwrap().lives.iter_mut().find(|l| l.id == STICK).unwrap()
}
fn tick(a: &mut App, n: usize) {
    for _ in 0..n {
        a.st.controls.as_mut().unwrap().tick();
    }
}

#[test]
fn the_wizard_from_the_room_registers_every_step_and_the_room_says_calibrated() {
    let sw = shot::install(W, H);
    let root = std::env::temp_dir().join(format!("bobl_sunctl_pads_{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let ev = root.join("none.ev");
    std::fs::write(&ev, b"").unwrap();
    let list = root.join("pads.txt");
    std::fs::write(&list, format!("evdev:/by-id/usb-test-pad-event-joystick\tTest pad\t{0}\tpad\n{STICK}\tTest twist stick\t{0}\tstick3d\n", ev.display())).unwrap();
    unsafe {
        std::env::set_var("BOB_TEST_PADS", &list);
        std::env::set_var("SGW_BEACON_PORT", std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port().to_string());
    }
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let plan = Plan::from_json(&format!(r#"{{"game":"bob","mode":"host","seats":[{{"index":0,"kind":"here","device":"{STICK}","name":"Ann","colour":"orange"}},{{"index":1,"kind":"net","name":""}}],"address":"","port":{port},"password":"","name":"Ann","extra":[]}}"#)).unwrap();
    let (mut st, _x) = state("host", &plan);
    st.joys = vec![bob_launcher::settings::Joy { path: STICK.into(), name: "Joystick".into() }];
    let mut a = App::new(st);
    a.cfg.plan = Some(plan);
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(W, H));
    win.show().unwrap();
    room::tick(&mut a);
    assert!(a.room.is_some(), "the host's waiting room");
    let dir = a.st.store.dir.clone();

    assert_eq!(controls::calibration(&dir), Calib::Automatic);
    assert_eq!(room::my_controller(&a), Controller::device("joystick", true), "no warning for a stick the game flies with");
    assert_eq!(settings_value(&a, "ctl_assign"), "not set: automatic");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(controls::conf_path(&dir), format!("device 1 {STICK} Test twist stick\nbind roll 1 axis 0x00 full\n")).unwrap();
    assert_eq!(controls::calibration(&dir), Calib::Problem("Pitch (elevator) has no control".into()));
    assert_eq!(room::my_controller(&a), Controller::device("joystick", false));
    assert_eq!(settings_value(&a, "ctl_assign"), "check them: Pitch (elevator) has no control");
    room::tick(&mut a);
    refresh(&win, &mut a);
    assert!(win.get_room_status().contains("Controller not calibrated yet: Ann"), "{}", win.get_room_status());
    shot(&sw, "1_room_not_calibrated");

    room::calibrate(&mut a);
    room::tick(&mut a);
    refresh(&win, &mut a);
    assert!(a.room_cal && a.st.screen == Screen::Controls);
    press(&win, &mut a, "a");
    assert!(a.room.is_some() && a.room_cal, "the room is still there, under the Controllers screen");
    assert!(a.st.controls.as_ref().unwrap().panel.wizard.is_some(), "A on the first row started the wizard");
    refresh(&win, &mut a);
    shot(&sw, "2_wizard_step1_pitch");
    let rest = |a: &mut App| {
        let s = stick(a);
        for (c, v) in [(0u16, 509.0 / 1023.0 * 2.0 - 1.0), (1, 531.0 / 1023.0 * 2.0 - 1.0), (5, 120.0 / 255.0 * 2.0 - 1.0)] {
            s.set_axis(c, v);
        }
    };
    let step_no = |a: &App| a.st.controls.as_ref().unwrap().panel.wizard.as_ref().map_or(usize::MAX, |w| w.step);
    for (k, moves) in [vec![(1u16, 1.0), (5, -0.4)], vec![(0, 1.0)], vec![(5, 1.0)], vec![(6, -1.0)]].into_iter().enumerate() {
        tick(&mut a, 8);
        for (c, v) in moves {
            stick(&mut a).set_axis(c, v);
        }
        tick(&mut a, 2);
        rest(&mut a);
        tick(&mut a, 2);
        assert_eq!(step_no(&a), k + 1, "step {} registered: {}", k + 1, a.st.controls.as_ref().unwrap().panel.wizard.as_ref().unwrap().msg);
        if k == 1 {
            refresh(&win, &mut a);
            shot(&sw, "3_wizard_step3_rudder");
        }
    }
    for _ in 0..2 {
        tick(&mut a, 8);
        stick(&mut a).set_button(0x121, true);
        tick(&mut a, 2);
        stick(&mut a).set_button(0x121, false);
        tick(&mut a, 1);
    }
    assert_eq!(step_no(&a), 6, "the levers skipped");
    tick(&mut a, 8);
    stick(&mut a).set_button(0x120, true);
    tick(&mut a, 2);
    stick(&mut a).set_button(0x120, false);
    tick(&mut a, 2);
    assert_eq!(step_no(&a), 7, "the trigger fires");
    while step_no(&a) < controls::CMDS.len() {
        let s = a.st.controls.as_mut().unwrap();
        let i = s.rows().iter().position(|r| r.id == RowId::Skip).unwrap();
        s.act(i);
    }
    refresh(&win, &mut a);
    shot(&sw, "4_wizard_summary");
    tick(&mut a, 2);
    stick(&mut a).set_button(0x122, true);
    tick(&mut a, 2);
    stick(&mut a).set_button(0x122, false);
    let text = std::fs::read_to_string(controls::conf_path(&dir)).expect("the wizard saved");
    for line in ["bind pitch 1 axis 0x01 full", "bind roll 1 axis 0x00 full", "bind rudder 1 axis 0x05 full", "bind throttle 1 axis 0x06 full", "bind fire 1 button 0x120"] {
        assert!(text.contains(line), "{line} in\n{text}");
    }
    assert!(text.contains("axis 1 0x06 min -1 centre 0 max 1 invert 1"), "the slider forward is open: {text}");
    assert_eq!(controls::calibration(&dir), Calib::Saved);
    assert_eq!(room::my_controller(&a), Controller::device("joystick", true), "the room says calibrated at once");
    assert!(settings_value(&a, "ctl_assign").starts_with("in use: "), "{}", settings_value(&a, "ctl_assign"));
    refresh(&win, &mut a);
    shot(&sw, "5_controls_after_wizard_saved");

    press(&win, &mut a, "a");
    assert!(a.st.controls.as_ref().unwrap().panel.wizard.is_some());
    press(&win, &mut a, "b");
    assert!(a.st.controls.as_ref().unwrap().panel.wizard.is_none() && a.st.screen == Screen::Controls && a.room.is_some());
    assert!(a.st.controls.as_ref().unwrap().panel.msg.starts_with("Wizard stopped"));
    press(&win, &mut a, "b");
    room::tick(&mut a);
    assert!(a.st.screen != Screen::Controls && !a.room_cal && a.room.is_some(), "back in the room, not out of it");
    refresh(&win, &mut a);
    assert!(win.get_room_open() && !win.get_room_status().contains("not calibrated"), "{}", win.get_room_status());
    shot(&sw, "6_room_calibrated");

    let _ = std::fs::remove_file(controls::conf_path(&dir));
    room::calibrate(&mut a);
    let s = a.st.controls.as_mut().unwrap();
    let k = s.rows().iter().position(|r| r.id == RowId::Cmd(controls::CMDS.iter().position(|c| c.id == "gear").unwrap())).unwrap();
    s.act(k);
    tick(&mut a, 8);
    stick(&mut a).set_button(0x125, true);
    tick(&mut a, 2);
    stick(&mut a).set_button(0x125, false);
    press(&win, &mut a, "b");
    let text = std::fs::read_to_string(controls::conf_path(&dir)).expect("kept on leaving");
    assert!(text.contains("bind gear 1 button 0x125"), "{text}");
    assert!(a.st.note.starts_with("Saved"), "{}", a.st.note);
    assert_eq!(controls::calibration(&dir), Calib::Saved);
    a.beacon = None;
}

#[test]
fn a_joiner_waits_on_screen_and_stops_with_a_plain_message() {
    let sw = shot::install(W, H);
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let join = Plan::from_json(&format!(r#"{{"game":"bob","mode":"join","seats":[{{"index":0,"kind":"here","device":"keyboard","name":"Bob","colour":"sky"}}],"address":"127.0.0.1:{port}","port":0,"password":"","name":"Bob","extra":[]}}"#)).unwrap();
    let (st, x) = state("join", &join);
    let mut j = App::new(st);
    let script = x.join("never.sh");
    std::fs::write(&script, "#!/bin/sh\nexit 1\n").unwrap();
    j.cfg = GameCfg { launcher: Some(script), plan: Some(join), join_wait: Duration::from_millis(200), join_patience: Duration::from_secs(4), ..GameCfg::default() };
    let l = j.st.mp_launch();
    start_game(&mut j, l);
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(W, H));
    win.show().unwrap();
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(1300) {
        room::tick(&mut j);
        std::thread::sleep(Duration::from_millis(50));
    }
    refresh(&win, &mut j);
    let status = win.get_room_status().to_string();
    assert!(status.starts_with(&format!("Waiting for the host to open the Ready Room at 127.0.0.1:{port}\u{2026} 0:01")), "{status}");
    assert_eq!(win.get_room_leave_text().to_string(), "Cancel (Esc)");
    shot(&sw, "7_joiner_waiting");
    let t = Instant::now();
    while j.game.is_some() && t.elapsed() < Duration::from_secs(20) {
        room::tick(&mut j);
        poll_game(&win, &mut j);
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(j.game.is_none(), "the wait stopped at its limit");
    assert!(j.st.note.starts_with(&format!("No game opened at 127.0.0.1:{port} in ")) && j.st.note.contains("sgw netcheck 127.0.0.1"), "{}", j.st.note);
    refresh(&win, &mut j);
    shot(&sw, "8_joiner_gave_up");
}
