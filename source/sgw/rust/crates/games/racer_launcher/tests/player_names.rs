// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;

fn seat(i: i64, name: &str, colour: &str, mon: i64) -> String {
    format!(r#"{{"index":{i},"kind":"here","device":"keyboard","screen":{mon},"name":"{name}","colour":"{colour}"}}"#)
}
fn plan(seats: &[String]) -> String { format!(r#"{{"game":"racer","mode":"local","seats":[{}]}}"#, seats.join(",")) }

fn drive(raw: &str) -> Drive {
    let home = std::env::temp_dir().join(format!("racer_player_names_{}", std::process::id()));
    unsafe { std::env::set_var("HOME", &home); }
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.apply_plan(raw);
    d
}

#[test]
fn start_is_refused_without_a_name_or_a_colour_and_a_clash_gives_the_nearest() {
    let k = iq_sgwplay::seats::PLAYER_COLOURS;
    for (what, raw) in [
        ("blank name", plan(&[seat(0, "", k[0].0, 0), seat(1, "Bo", k[1].0, 1)])),
        ("same name", plan(&[seat(0, "Ann", k[0].0, 0), seat(1, " ann ", k[1].0, 1)])),
    ] {
        let d = drive(&raw);
        assert!(d.player_blocker().is_some(), "{what}: Start must be refused");
        let mut d = d;
        let r = d.launch_engine_seats(&World::default(), &Default::default(), std::path::Path::new("."), None);
        assert!(r.is_err(), "{what}: no racer starts: {r:?}");
    }
    let ok = drive(&plan(&[seat(0, "Ann", k[0].0, 0), seat(1, "Bo", k[1].0, 1)]));
    assert_eq!(ok.player_blocker(), None);
    assert_eq!(ok.seat_name(0), "Ann");
    assert_eq!(ok.seat_name(1), "Bo");
    let p = ok.plan.as_ref().unwrap();
    assert_eq!(p.local.iter().map(|s| s.colour.as_str()).collect::<Vec<_>>(), [k[0].0, k[1].0], "the colour reaches the seat");
    let d = drive(&plan(&[seat(0, "Ann", k[0].0, 0), seat(1, "Bo", k[0].0, 1)]));
    assert_eq!(d.player_blocker(), None, "same colour");
    assert_eq!(d.plan.as_ref().unwrap().local.iter().map(|s| s.colour.as_str()).collect::<Vec<_>>(), ["orange", "red"]);
    assert_eq!(d.plan.as_ref().unwrap().colour_notes, ["", "Orange is already Ann's, so Bo has Red, the nearest free colour. Choose another colour to change it."]);
    for (what, raw, who) in [
        ("no colour", plan(&[seat(0, "Ann", "", 0), seat(1, "Bo", k[1].0, 1)]), "Ann"),
        ("none at all", plan(&[seat(0, "Ann", "", 0), seat(1, "Bo", "", 1)]), "Ann, Bo"),
    ] {
        let d = drive(&raw);
        let why = d.player_blocker().unwrap_or_default();
        assert!(why.contains(&format!("Choose a colour for {who}:")) && !why.contains("Click"), "{what}: {why}");
    }
    let mut d = drive(&plan(&[seat(0, "Ann", "", 0), seat(1, "Bo", k[1].0, 1)]));
    d.pick_player_colour(0, 1);
    assert_eq!(d.plan.as_ref().unwrap().local[0].colour, "", "Bo's sky blue is not Ann's to take");
    d.pick_player_colour(0, 3);
    assert_eq!((d.player_blocker(), d.plan.as_ref().unwrap().local[0].colour.as_str()), (None, "violet"));
}

#[test]
fn a_joiner_needs_its_own_name_and_colour() {
    let join = |name: &str, colour: &str| format!(r#"{{"game":"racer","mode":"join","address":"10.0.0.5:47700","name":"{name}","colour":"{colour}","seats":[{{"index":0,"kind":"here","name":"{name}"}}]}}"#);
    assert!(drive(&join("", "orange")).player_blocker().is_some());
    let d = drive(&join("Cy", ""));
    assert!(d.player_blocker().is_some_and(|w| w.contains("Choose a colour for Cy")));
    let d = drive(&join("Cy", "orange"));
    assert_eq!(d.player_blocker(), None);
    assert_eq!(d.plan.as_ref().unwrap().you_colour, "orange");
}
