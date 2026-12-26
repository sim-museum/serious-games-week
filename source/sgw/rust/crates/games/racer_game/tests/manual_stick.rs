// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::{start_gearbox, tracks_dir, Driver, SessionSource};
use racer_launcher::calib::{CalPaths, Ctrl, JoyMap};
use racer_launcher::evdev::DevClass;
use racer_view::input::{DeviceFrame, InputState, Keys};
use racer_view::live::WorldSource;
use std::path::PathBuf;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

fn session(track: &str) -> Option<SessionSource> {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    let pack = std::env::var("RACER_START_DIR").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/out/r3-loop/start"));
    if !pack.join(format!("{track}.cars.json")).exists() || !data.exists() { eprintln!("no start pack / data root: skipped"); return None; }
    let (s, _) = racer_session::Session::free_from_pack(&data, &tracks_dir(&data), &pack, track).expect("session");
    Some(SessionSource::new(s, Driver::Person))
}

const REST: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

fn drive(track: &str, secs: f64, saved_slider_clutch: bool, automatic: bool) -> Option<(f64, i64, bool)> {
    let mut src = session(track)?;
    let dir = std::env::temp_dir().join(format!("racer_manual_stick_{}_{track}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let paths = CalPaths { conf: dir.join("joystick.conf"), profile_dir: dir.join("joystick_profiles"), builtin_dir: dir.join("controller_profiles") };
    if saved_slider_clutch {
        let m = JoyMap { clutch: Ctrl::new(4, -1.0, 1.0), ..JoyMap::class_default(DevClass::Stick, 4).unwrap() };
        m.save(&paths.device_file("Virtual Extreme 3D"), &[("device".into(), "Virtual Extreme 3D".into())]).unwrap();
    }
    let (mut st, srcline) = InputState::from_launcher(&paths, "Virtual Extreme 3D", DevClass::Stick, &REST, "", 10.0, &dir);
    let note = racer_game::set_aside_held_clutch(&mut st, &REST);
    assert_eq!(note.is_some(), saved_slider_clutch, "{note:?}");
    if let Some(n) = &note { eprintln!("{track}: {n}"); }
    let (start_auto, say) = start_gearbox(true, Some(&st), REST.len());
    src.auto = start_auto || automatic;
    src.auto_clutch = racer_game::auto_clutch(Some(&st), REST.len());
    eprintln!("{track}: map {srcline}; start auto {start_auto}: {say:?}; automatic clutch {}", src.auto_clutch);
    let keys = Keys::default();
    let dt = 1.0 / 60.0;
    let n = (secs / dt).round() as usize;
    let mut peak = 0.0f64;
    for k in 0..n {
        let mut buttons = vec![0i64; 12];
        let (gear, rpm) = (src.session.gear(), src.session.rpm());
        if (gear == 0 || rpm > 8600.0) && k % 30 < 2 { buttons[0] = 1; }
        let steer = src.session.autodrive().steer;
        let frame = DeviceFrame { axes: vec![(-steer).clamp(-1.0, 1.0), -1.0, 0.0, 1.0], buttons };
        let inp = st.read(dt, &keys, Some(&frame), None);
        let clutch_in = inp.clutch;
        src.step(&inp);
        let v = src.session.player.car.v * 3.6;
        peak = peak.max(v);
        if k % 60 == 59 { eprintln!("{track}{} t {:4.1} s  speed {v:6.1} km/h  gear {}  rpm {:5.0}  clutch input {clutch_in:.2}  sent {:.2}", if automatic { " (automatic)" } else { "" }, (k + 1) as f64 * dt, src.session.gear(), src.session.rpm(), src.last_input.clutch); }
    }
    let _ = std::fs::remove_dir_all(&dir);
    Some((peak, src.session.gear(), src.auto))
}

#[test]
fn manual_with_a_flight_stick_pulls_away_from_the_grid() {
    for (track, saved) in [("monza", false), ("watglen", false), ("monza", true)] {
        let Some((peak, gear, auto)) = drive(track, 10.0, saved, false) else { continue };
        assert!(!auto, "{track}: the gearbox stayed manual");
        assert!(gear >= 1, "{track}: in gear ({gear})");
        if track == "monza" {
            assert!(peak > 60.0, "{track}: {peak:.1} km/h after 10 s with the throttle held in manual (the PO: 10 km/h or less)");
        } else {
            let (auto_peak, _, _) = drive(track, 10.0, saved, true).unwrap();
            eprintln!("{track}: manual peak {peak:.1} km/h, automatic {auto_peak:.1} km/h");
            assert!(peak > 40.0 && peak > 0.8 * auto_peak, "{track}: manual {peak:.1} km/h, automatic {auto_peak:.1} km/h");
        }
    }
}
