// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;

use std::path::PathBuf;
use std::sync::Mutex;

use common::*;
use kramnik_ui::App;
use kramnik_ui::settings::{Settings, config_path, qsettings_path};

static LOCK: Mutex<()> = Mutex::new(());

fn config_dir(tag: &str) -> PathBuf {
    let d = temp_dir(tag);
    unsafe {
        iq_common::test_support::isolate_home(&d);
        std::env::set_var("XDG_CONFIG_HOME", &d);
    }
    d
}

const QT: &str = "[General]\nopponent=Daniel Park\nrated=true\ntimecontrol=2\ncoach=true\ncues=\"capture,pin\"\noverlay=danger\nblunder_alert=true\nblunder_threshold=250\nshow_targets=true\nboard_style=2d\n";

#[test]
fn the_toml_file_roundtrips() {
    let mut s = Settings::new();
    s.set_str("opponent", "Grace \"G\" Liu\\x");
    s.set_bool("rated", true);
    s.set_int("window_width", 1600);
    s.set_str("cues", "capture,pin");
    s.set_str("empty", "");
    s.set_str("digits", "12");
    let t = s.to_toml();
    let back = Settings::from_toml(&t);
    assert_eq!(back.str("opponent"), Some("Grace \"G\" Liu\\x"));
    assert_eq!(back.bool("rated"), Some(true));
    assert_eq!(back.int("window_width"), Some(1600));
    assert_eq!(back.str("cues"), Some("capture,pin"));
    assert_eq!(back.str("empty"), Some(""));
    assert_eq!(back.int("digits"), Some(12));
}

#[test]
fn the_pyqt_settings_are_imported_once_and_left_alone() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = config_dir("import");
    assert_eq!(config_path(), dir.join("sgw/kramnik.toml"));
    assert_eq!(qsettings_path(), dir.join("sim-museum/kramnikChess.conf"));
    std::fs::create_dir_all(dir.join("sim-museum")).unwrap();
    std::fs::write(qsettings_path(), QT).unwrap();
    let before = (std::fs::read(qsettings_path()).unwrap(), std::fs::metadata(qsettings_path()).unwrap().modified().unwrap());
    let s = Settings::load_or_import(&config_path(), &qsettings_path());
    assert_eq!(s.str("opponent"), Some("Daniel Park"));
    assert_eq!(s.bool("rated"), Some(true));
    assert_eq!(s.int("timecontrol"), Some(2));
    assert_eq!(s.str("cues"), Some("capture,pin"));
    assert_eq!(s.str("overlay"), Some("danger"));
    assert_eq!(s.int("blunder_threshold"), Some(250));
    assert!(config_path().exists(), "the toml file was written");
    let after = (std::fs::read(qsettings_path()).unwrap(), std::fs::metadata(qsettings_path()).unwrap().modified().unwrap());
    assert_eq!(before, after, "the QSettings file is never modified");
    std::fs::write(qsettings_path(), "[General]\nopponent=Someone Else\n").unwrap();
    let s2 = Settings::load_or_import(&config_path(), &qsettings_path());
    assert_eq!(s2.str("opponent"), Some("Daniel Park"));
}

#[test]
fn the_app_keeps_its_choices_between_runs() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = config_dir("app");
    std::fs::create_dir_all(dir.join("sim-museum")).unwrap();
    std::fs::write(qsettings_path(), QT).unwrap();
    let (mut a, _d) = app_with_engines("settings1");
    a.use_settings_file(config_path(), &qsettings_path());
    assert_eq!(a.opponent().unwrap().name, "Daniel Park");
    assert!(a.rated_box && a.aids.coach && a.aids.blunder_alert && a.show_targets);
    assert_eq!(a.preset, 2);
    assert_eq!(a.aids.overlay, "danger");
    assert_eq!(a.aids.cues, vec!["capture".to_string(), "pin".to_string()]);
    assert_eq!(a.aids.threshold, 250);
    assert_eq!(a.aids.on, [false, true, false, false, false, true, false, false], "the analysis boxes are not in the Python settings: the Python defaults");
    assert!(a.set_opponent("Grace Liu"));
    a.mode_sel = 1;
    a.side_sel = 1;
    a.rated_box = false;
    a.preset = 1;
    a.set_aid("advice", true);
    a.set_aid("rows", true);
    a.aids.cues.clear();
    a.aids.overlay = "both".into();
    a.set_geometry(1280, 800, Some((10, 20)));
    a.save_settings();
    let text = std::fs::read_to_string(config_path()).unwrap();
    assert!(text.contains("opponent = \"Grace Liu\"") && text.contains("side = \"b\"") && text.contains("window_width = 1280"), "{text}");
    let (mut b, _d2) = app_with_engines("settings2");
    b.use_settings_file(config_path(), &qsettings_path());
    assert_eq!(b.opponent().unwrap().name, "Grace Liu");
    assert_eq!((b.mode_sel, b.side_sel, b.rated_box, b.preset), (1, 1, false, 1));
    assert!(b.aid("advice") && b.aid("rows") && !b.aid("moves"));
    assert!(b.aids.cues.is_empty());
    assert_eq!(b.aids.overlay, "both");
    assert_eq!(b.saved_geometry(), Some((1280, 800, Some((10, 20)))));
    a.close_down();
    b.close_down();
}

#[test]
fn no_settings_at_all_means_the_defaults() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _dir = config_dir("none");
    let (mut a, _d) = app_with_engines("settings3");
    let (opp, mode, preset) = (a.opp, a.mode_sel, a.preset);
    a.use_settings_file(config_path(), &qsettings_path());
    assert_eq!((a.opp, a.mode_sel, a.preset), (opp, mode, preset));
    assert_eq!(kramnik_ui::clock::PRESETS[a.preset], ("10 minutes + 3 seconds a move", kramnik_ui::clock::Control::Fischer(10, 3)));
    assert!(a.aids.on == [false, true, false, false, false, true, false, false] && a.aids.coach && !a.aids.blunder_alert && !a.aids.mentor_board);
    assert!(a.saved_geometry().is_none());
    a.close_down();
    let _: Option<&App> = None;
}

#[test]
fn a_saved_time_control_beats_the_10_plus_3_default() {
    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let _dir = config_dir("tc");
    for (saved, want) in [(Some(0), 0), (Some(3), 3), (None, kramnik_ui::clock::DEFAULT_PRESET), (Some(99), kramnik_ui::clock::DEFAULT_PRESET)] {
        let mut a = App::new();
        let mut s = Settings::new();
        if let Some(i) = saved {
            s.set_int("timecontrol", i);
        }
        a.apply_settings(&s);
        assert_eq!(a.preset, want, "saved {saved:?}");
        assert_eq!(a.collect_settings().int("timecontrol"), Some(want as i64));
    }
}
