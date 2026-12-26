// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_lobby::{AddHere, KickTarget, Member, Room, StartRule};

const NOTE: &str = "Two players per PC at most in Go (you count as one).";

fn room() -> Room {
    let mut r = Room::host("Go", StartRule::EveryoneReady, "Ann", &["Black", "White", "Seat 3"], 0, None, 47812, vec![]);
    let mut a = AddHere::new(vec![("pad1".into(), "Gamepad 1".into()), ("pad2".into(), "Gamepad 2".into())], vec!["Monitor 1".into()]);
    a.limit = 2;
    a.here = 1;
    a.limit_note = NOTE.into();
    r.add_here = Some(a);
    r
}

#[test]
fn the_add_link_stops_at_the_per_pc_limit() {
    let mut r = room();
    assert_eq!(r.view().add_text, iq_lobby::addhere::LINK, "one player here: the link");
    r.add_toggle();
    let req = r.add_confirm().expect("the first add");
    assert_eq!(req.device, "pad1");
    let v = r.view();
    assert_eq!(v.add_text, "", "two players here: no link");
    assert_eq!(v.add_note, NOTE, "the limit's words in its place");
    assert!(r.add_confirm().is_none(), "Add is refused at the limit");
    r.add_here.as_mut().unwrap().failed("no window");
    assert_eq!(r.view().add_text, iq_lobby::addhere::LINK);
    let mut r = room();
    r.add_here.as_mut().unwrap().limit = 0;
    r.add_here.as_mut().unwrap().here = 5;
    assert_eq!(r.view().add_text, iq_lobby::addhere::LINK);
}

#[test]
fn send_away_is_the_hosts_in_other_peoples_rows() {
    let mut r = room();
    r.joined(1, "Bo", None);
    r.watcher_joined(7, "Dee").unwrap();
    assert!(r.view().rows.iter().all(|x| !x.kick), "off unless the game asks for it");
    r.kick = true;
    let kicks: Vec<bool> = r.view().rows.iter().map(|x| x.kick).collect();
    assert_eq!(kicks, vec![false, true, false, true], "Bo and Dee; not the host, not a free seat");
    assert_eq!(r.kick_target(1), Some(KickTarget::Seat(1)));
    assert_eq!(r.kick_target(3), Some(KickTarget::Watcher(7)));
    assert_eq!(r.kick_target(0), None);
    r.set_member(0, Some(Member::person("Cy", None)));
    r.host_watching = true;
    let v = r.view();
    assert_eq!(v.rows[0].who, "Cy");
    assert!(v.rows[0].kick);
    let mut g = Room::guest("Go", StartRule::EveryoneReady, "Bo", &["Black", "White"], "");
    g.kick = true;
    g.host_said("Ann", 0, 1, None);
    assert!(g.view().rows.iter().all(|x| !x.kick));
}
