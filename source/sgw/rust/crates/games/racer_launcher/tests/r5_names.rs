// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::names::{force_show, TEST_SURNAMES};

#[test]
fn the_car_list_has_no_driver_names_unless_switched() {
    let _turn = racer_data::names::test_switch();
    force_show(Some(false));
    let cars = racer_launcher::model::player_cars();
    assert_eq!(cars.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(), ["Lotus 49", "Eagle T1G", "Ferrari 312", "Brabham BT24", "Cooper T86", "Honda RA300", "BRM P115"]);
    for (label, _) in &cars { for bad in TEST_SURNAMES { assert!(!label.contains(bad), "{bad} in {label}"); } }
    assert_eq!(racer_launcher::ui::default_car_names().len(), 7);
    force_show(Some(true));
    let cars = racer_launcher::model::player_cars();
    assert_eq!(cars[0].0, "Lotus 49 (Clarkin)");
    assert_eq!(cars[6].0, "BRM P115 (Stewell)");
    assert_eq!(cars.iter().map(|c| c.1.as_str()).collect::<Vec<_>>(), ["lotus", "eagle", "ferrari", "brabham", "cooper", "honda", "brm"]);
    force_show(None);
}

#[test]
fn a_recording_with_names_shows_labels_in_the_analyser() {
    let _turn = racer_data::names::test_switch();
    let hdr = r#"{"format":"jrt","version":1,"track":"monza","laplen":5750.0,"line_total":5750.0,"fps":15,"ncar":3,"nframes":0,"names":["You","J Stewell (BRM)","M Hawthorpe (55s0)"],"tele_player":[],"tele_ai":[]}"#;
    force_show(Some(false));
    let names: Vec<String> = serde_json::from_str::<serde_json::Value>(hdr).unwrap()["names"].as_array().unwrap().iter().enumerate()
        .map(|(i, n)| racer_data::names::scrub_recorded(i, n.as_str().unwrap())).collect();
    assert_eq!(names, ["You", "Driver 1 (BRM)", "Driver 2 (55s0)"]);
    force_show(None);
}

#[test]
fn the_names_show_by_default_and_old_recordings_stay_scrubbed() {
    use racer_data::names::{force_mode, Names};
    let _turn = racer_data::names::test_switch();
    force_mode(Some(Names::Fictional));
    let cars = racer_launcher::model::player_cars();
    assert_eq!(cars[0].0, "Lotus 49 (Clarkin)");
    let load = |names: &[&str], fictional: bool| -> Vec<String> { names.iter().enumerate().map(|(i, n)| racer_data::names::scrub_recorded_in(i, n, fictional)).collect() };
    let rec = ["You", "J Stewell (BRM)", "M Hawthorpe (55s0)"];
    assert_eq!(load(&rec, true), ["You", "J Stewell (BRM)", "M Hawthorpe (55s0)"]);
    assert_eq!(load(&rec, false), ["You", "Driver 1 (BRM)", "Driver 2 (55s0)"]);
    force_mode(Some(Names::Off));
    assert_eq!(load(&rec, true), ["You", "Driver 1 (BRM)", "Driver 2 (55s0)"]);
    assert_eq!(racer_launcher::model::player_cars()[0].0, "Lotus 49");
    force_mode(None);
}
