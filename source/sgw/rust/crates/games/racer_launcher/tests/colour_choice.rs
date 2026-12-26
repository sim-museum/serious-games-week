// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::Path;

use racer_launcher::model::{Drive, World};
use racer_launcher::netroom::colour_taken_note;
use racer_launcher::qsettings::Store;
use racer_net::room::{self, Driver};

fn seat(i: i64, name: &str, colour: &str) -> String {
    format!(r#"{{"index":{i},"kind":"here","device":"keyboard","screen":{i},"name":"{name}","colour":"{colour}"}}"#)
}
fn plan(seats: &[String]) -> String { format!(r#"{{"game":"racer","mode":"local","seats":[{}]}}"#, seats.join(",")) }

fn drive(raw: &str) -> Drive {
    let mut d = Drive::load(Store::default(), &World::default());
    d.apply_plan(raw);
    d
}
fn colours(d: &Drive) -> Vec<String> { d.plan.as_ref().unwrap().players().into_iter().map(|p| p.2).collect() }
fn start(d: &mut Drive) { let _ = d.launch_engine_seats(&World::default(), &Default::default(), Path::new("."), None); }

#[test]
fn a_players_own_colour_is_remembered_changed_and_kept_on_a_clash() {
    let home = std::env::temp_dir().join(format!("racer_colour_choice_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    unsafe { std::env::set_var("HOME", &home); }
    let k = iq_sgwplay::seats::PLAYER_COLOURS;

    let mut d = drive(&plan(&[seat(0, "Ann", "")]));
    assert!(d.player_blocker().is_some_and(|w| w.contains("Choose a colour for Ann")));
    d.pick_player_colour(0, 2);
    assert_eq!((colours(&d), d.player_blocker()), (vec!["yellow".to_string()], None));
    assert_eq!(iq_sgwplay::me::colour_of("Ann"), "", "remembered when the race starts, not on every click");
    start(&mut d);
    assert_eq!(iq_sgwplay::me::colour_of(" ann "), "yellow", "kept under her name (letter case and spaces aside)");
    let d = drive(&plan(&[seat(0, "Ann", "")]));
    assert_eq!((colours(&d), d.player_blocker()), (vec!["yellow".to_string()], None), "her next race: her own colour, nothing to choose");
    let d = drive(&plan(&[seat(0, "Ann", k[0].0)]));
    assert_eq!(colours(&d), ["yellow"], "her own colour before the one a lobby gave her");

    let mut d = drive(&plan(&[seat(0, "Ann", "")]));
    d.pick_player_colour(0, 3);
    start(&mut d);
    assert_eq!(iq_sgwplay::me::colour_of("Ann"), "violet");

    iq_sgwplay::me::remember_colour("Zed", "red");
    let mut d = drive(&plan(&[seat(0, "Ann", ""), seat(1, "Bo", "sky")]));
    let rows = d.colour_rows();
    assert_eq!(rows, [("Ann".to_string(), "violet".to_string(), Some(0)), ("Bo".into(), "sky".into(), Some(1)), ("Zed".into(), "red".into(), None)]);
    assert_eq!(d.colour_row_states(0), [0, 2, 0, 1, 0, 0, 0], "Ann's violet is ringed; Bo's sky blue is not hers to take");
    assert_eq!(d.colour_row_states(2), [0, 0, 0, 0, 0, 0, 1], "Zed is not here: nothing crossed");
    d.set_row_colour(0, 1);
    assert_eq!(colours(&d), ["violet", "sky"], "Bo's colour stays his");
    d.set_row_colour(0, 5);
    assert_eq!((colours(&d), iq_sgwplay::me::colour_of("Ann")), (vec!["pink".to_string(), "sky".into()], "pink".to_string()));
    d.set_row_colour(2, 1);
    assert_eq!(iq_sgwplay::me::colour_of("Zed"), "sky", "a remembered player not here may have any colour");
    d.forget_row_colour(2);
    assert_eq!(iq_sgwplay::me::colour_of("Zed"), "");
    assert_eq!(d.colour_rows().len(), 2);

    iq_sgwplay::me::remember_colour("Bo", "pink");
    let d = drive(&plan(&[seat(0, "Ann", ""), seat(1, "Bo", "")]));
    assert_eq!(colours(&d), ["pink", "violet"], "Bo's pink is Ann's (she is first): violet looks most like it");
    assert_eq!(d.plan.as_ref().unwrap().colour_notes[1], "Pink is already Ann's, so Bo has Violet, the nearest free colour. Choose another colour to change it.");
    let d = drive(&plan(&[seat(0, "Bo", ""), seat(1, "Ann", "")]));
    assert_eq!(colours(&d), ["pink", "violet"], "the other way round, Bo is first");
    assert!(d.plan.as_ref().unwrap().colour_notes[1].starts_with("Pink is already Bo's, so Ann has Violet"));
    let mut d = drive(&plan(&[seat(0, "Ann", ""), seat(1, "Bo", "")]));
    d.set_player_name(0, "Ann");
    assert!(!d.plan.as_ref().unwrap().colour_notes[1].is_empty());
    d.pick_player_colour(1, 6);
    assert_eq!((colours(&d), d.plan.as_ref().unwrap().colour_notes[1].as_str()), (vec!["pink".to_string(), "red".into()], ""));
    let mut d = drive(&plan(&[seat(0, "", ""), seat(1, "Cy", "")]));
    d.pick_player_colour(1, 5);
    d.set_player_name(0, "Ann");
    assert_eq!(colours(&d), ["violet", "pink"], "Cy picked pink first: Ann (pink) gets the nearest free one");
    assert!(d.plan.as_ref().unwrap().colour_notes[0].starts_with("Pink is already Cy's, so Ann has Violet"));

    let pal: Vec<String> = k.iter().map(|c| c.0.to_string()).collect();
    let dr = |n: &str, c: &str| Driver { name: n.into(), colour: c.into(), car: String::new(), slot: 0, ctl: String::new() };
    let seats = room::seats(&[dr("Ann", "sky")], &[(5, vec![dr("Bo", "sky")], false), (9, vec![dr("Cy", "orange")], false), (11, vec![dr("Di", "violet")], false)], &pal, 0, &[]);
    let got: Vec<(&str, &str)> = seats.iter().map(|s| (s.name.as_str(), s.colour.as_str())).collect();
    assert_eq!(got, [("Ann", "sky"), ("Bo", "violet"), ("Cy", "orange"), ("Di", "pink")], "Bo after Ann: violet; Di after Bo: pink");
    assert_eq!(colour_taken_note(&[dr("Bo", "sky")], &seats, 5).as_deref(), Some("Sky blue is already Ann's (they joined first), so you drive in Violet, the nearest free colour."));
    assert_eq!(colour_taken_note(&[dr("Cy", "orange")], &seats, 9), None, "Cy has his own");
    assert!(colour_taken_note(&[dr("Di", "violet")], &seats, 11).is_some_and(|n| n.starts_with("Violet is already Bo's")));
    assert_eq!(racer_net::codec::own_or_free_colour("sky", &["sky".into()], &pal), "violet");
    assert_eq!(racer_net::codec::own_or_free_colour("orange", &["sky".into()], &pal), "orange");
    let mut d = drive(&format!(r#"{{"game":"racer","mode":"join","address":"10.0.0.5:47700","name":"Bo","colour":"pink","seats":[{{"index":0,"kind":"here","name":"Bo"}}]}}"#));
    assert_eq!(colours(&d), ["pink"]);
    d.set_player_colour(0, 3);
    assert_eq!(colours(&d), ["violet"], "the host's colour stands over Bo's own");
    start(&mut d);
    assert_eq!(iq_sgwplay::me::colour_of("Bo"), "pink", "Bo's own colour is still pink");

    let rgb: Vec<(&str, (u8, u8, u8))> = k.iter().map(|c| (c.0, c.2)).collect();
    assert_eq!(rgb, racer_net::codec::PLAYER_RGB.to_vec());
    let _ = std::fs::remove_dir_all(&home);
}
