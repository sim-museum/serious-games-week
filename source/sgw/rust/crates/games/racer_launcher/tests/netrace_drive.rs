// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;

fn plan(mode: &str, here: &str, net: &[&str], extra: &str) -> String {
    let mut seats = vec![format!(r#"{{"index":0,"kind":"here","name":"{here}","colour":"orange"}}"#)];
    for (i, n) in net.iter().enumerate() { seats.push(format!(r#"{{"index":{},"kind":"net","name":"{n}"}}"#, i + 1)); }
    format!(r#"{{"game":"racer","mode":"{mode}","name":"{here}","colour":"orange",{extra}"seats":[{}]}}"#, seats.join(","))
}

#[test]
fn the_host_says_who_races_and_never_says_lan() {
    unsafe { iq_common::test_support::scratch_home_once("racer_netrace_drive") };
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.ai = 5;
    d.apply_plan(&plan("host", "Ann", &["Bob"], r#""port":47711,"#));
    let s = d.net_summary(&w);
    assert!(s.starts_with("Network race hosted by you: 2 human drivers (you and Bob) + 5 computer cars."), "{s}");
    assert!(!s.contains("LAN"), "{s}");
}

#[test]
fn a_joiner_shows_the_hosts_race_and_keeps_its_own_saved_settings() {
    unsafe { iq_common::test_support::scratch_home_once("racer_netrace_drive") };
    let w = World::default();
    let mut d = Drive::load(Store::default(), &w);
    d.laps = 1; d.ai = 2;
    d.apply_plan(&plan("join", "Bob", &[], r#""address":"10.0.0.5:47700","#));
    let s = d.net_summary(&w);
    assert!(s.starts_with("Network race hosted at 10.0.0.5.") && !s.contains("LAN"), "{s}");
    d.apply_host_race(&w, "--track monza\n--laps 3\n--ai 6\n--mode race\n--ai-pct 75\n--inc-limit 12\n--inc-max 35\n--qual\n--host-name Ann\n--humans 2\n");
    assert_eq!((d.track, d.laps, d.ai, d.ai_pct, d.inclim, d.incmax, d.qual, d.mode), (4, 3, 6, 75, 12, 35, true, 1));
    let s = d.net_summary(&w);
    assert!(s.starts_with("Network race hosted by Ann: 2 human drivers (you and Ann) + 6 computer cars."), "{s}");
}
