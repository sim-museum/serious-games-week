// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_net::room::{self, Hello};
use racer_net::*;
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port()
}

fn pump(links: &mut [&mut NetLink], secs: f64) {
    let t = Instant::now();
    let mut k = 0u32;
    while t.elapsed().as_secs_f64() < secs {
        for (i, l) in links.iter_mut().enumerate() {
            if i > 0 { let id = l.myid_or(2); l.send_pose(id, k, [i as f64, 0.0, 0.0, 0.0, 0.0, 0.0], 1); }
            l.poll(64);
        }
        k += 1;
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn some(s: &str) -> Option<String> { Some(s.to_string()) }

#[test]
fn the_host_relays_every_drivers_aids_and_its_rule_and_an_older_copy_is_not_told() {
    let (ph, pa, pb) = (free_port(), free_port(), free_port());
    let cfg = Config::default();
    let mut host = NetLink::open(ph, None, &cfg).unwrap();
    let mut a = NetLink::open(pa, Some(("127.0.0.1", ph)), &cfg).unwrap();
    let mut b = NetLink::open(pb, Some(("127.0.0.1", ph)), &cfg).unwrap();
    let pal: Vec<String> = vec![];
    host.set_identity("Ann", "sky", &pal);
    a.set_identity("Bob", "orange", &pal);
    b.set_identity("Cy", "green", &pal);
    host.set_my_aids(some("auto_gears"));
    a.set_my_aids(some("auto_gears,ai_driver"));
    pump(&mut [&mut host, &mut a, &mut b], 1.6);
    assert_eq!((a.myid, b.myid), (2, 3));
    let want: std::collections::BTreeMap<u8, Option<String>> = [(1, some("auto_gears")), (2, some("ai_driver,auto_gears")), (3, None)].into_iter().collect();
    assert_eq!(host.aid_table(), want, "the host's table");
    assert!(a.heard_aids && !a.aid_rule_off);
    assert_eq!(a.aid_table(), want, "a joiner has the host's table");
    assert!(!b.heard_aids && b.aids.is_empty(), "an older copy reads none");
    assert!(b.refused.is_empty() && a.refused.is_empty(), "the aids packet is no refusal: {} / {}", a.refused, b.refused);

    a.set_my_aids(some(""));
    pump(&mut [&mut host, &mut a, &mut b], 0.4);
    assert_eq!(host.aid_table().get(&2), Some(&some("")));
    assert_eq!(a.aid_table().get(&2), Some(&some("")));

    host.set_aid_rule(true);
    pump(&mut [&mut host, &mut a, &mut b], 0.4);
    assert!(a.aid_rule_off, "the joiner is told the rule");
    assert!(!b.aid_rule_off, "an older copy cannot know it (the host shows it as against the rule)");
    host.set_aid_rule(false);
    pump(&mut [&mut host, &mut a, &mut b], 0.4);
    assert!(!a.aid_rule_off, "allowed again");
}

#[test]
fn the_aids_packet_and_text() {
    let p = encode_aids("47701\tauto_gears");
    assert_eq!(decode_aids(&p).as_deref(), Some("47701\tauto_gears"));
    assert!(decode_refusal(&p).is_none() && decode_settings(&p).is_none(), "its own magic");
    for m in [MAGIC, REFMAGIC, SETQMAGIC, SETRMAGIC, CHALLENGE_MAGIC, ANSWER_MAGIC, TOKEN_MAGIC, room::ROOMQMAGIC] { assert_ne!(AIDMAGIC, m, "a magic no other packet has"); }
    assert!(p.len() != PKTSIZE && p.len() != CARLESS_PKTSIZE && p.len() != OLDPKTSIZE || u32::from_le_bytes([p[0], p[1], p[2], p[3]]) != MAGIC);
    let t: std::collections::BTreeMap<u8, Option<String>> = [(1, some("")), (2, None), (3, some("ai_driver"))].into_iter().collect();
    let text = aids_table_text(true, &t);
    assert_eq!(text, "rule\t1\n1\t\n2\t?\n3\tai_driver\n");
    assert_eq!(parse_aids_table(&text), (true, t));
    assert_eq!(aid_words(Some("auto_gears,ai_driver")), "automatic gears, AI driver");
    assert_eq!(aid_words(Some("")), "none");
    assert_eq!(aid_words(None), "not told (an older version)");
}

#[test]
fn the_waiting_room_tells_the_rule_and_who_starts_with_which_aids() {
    let h = Hello { id: 9, aids: some("auto_gears"), ..Default::default() };
    assert_eq!(Hello::from_text(&h.to_text()).aids, some("auto_gears"));
    let none = Hello { id: 9, aids: some(""), ..Default::default() };
    assert_eq!(Hello::from_text(&none.to_text()).aids, some(""));
    assert_eq!(Hello::from_text("id 9\nready 1\nleave 0\n").aids, None);
    let text = room::room_aids_text(true, &[(0, some("auto_gears")), (9, None), (11, some(""))]);
    let (rule, of) = room::parse_room_aids(&format!("--track monza\n--room wait\n{text}"));
    assert_eq!(rule, Some(true));
    assert_eq!(of.get(&0), Some(&some("auto_gears")));
    assert_eq!(of.get(&9), Some(&None));
    assert_eq!(of.get(&11), Some(&some("")));
    assert_eq!(room::parse_room_aids("--room wait\n").0, None);
}

#[test]
fn the_host_lobby_answers_with_the_rule_and_each_computers_aids() {
    let port = free_port();
    let cfg = Config::default();
    let mut lobby = HostLobby::open(port, &cfg).unwrap();
    lobby.room_host = vec![room::Driver { name: "Ann".into(), colour: "sky".into(), car: "Eagle".into(), ..Default::default() }];
    lobby.room_aids_off = true;
    lobby.room_host_aids = some("");
    let mut probe = room::RoomProbe::open("127.0.0.1", port, &cfg, Hello { id: 42, drivers: vec![room::Driver { name: "Bo".into(), ..Default::default() }], aids: some("auto_gears"), ..Default::default() }).unwrap();
    let t = Instant::now();
    let mut got = None;
    while t.elapsed().as_secs_f64() < 3.0 && got.is_none() {
        lobby.tick();
        if let Some(Ok(text)) = probe.tick() { if room::parse_room(&text).is_some() && text.contains("--room-aids-of 42") { got = Some(text); } }
        std::thread::sleep(Duration::from_millis(20));
    }
    let text = got.expect("the room's answer with the aids");
    let (rule, of) = room::parse_room_aids(&text);
    assert_eq!(rule, Some(true));
    assert_eq!(of.get(&0), Some(&some("")));
    assert_eq!(of.get(&42), Some(&some("auto_gears")));
}
