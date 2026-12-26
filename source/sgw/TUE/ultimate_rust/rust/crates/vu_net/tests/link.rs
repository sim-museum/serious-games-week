// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};
use vu_net::link::*;
use vu_net::proto::*;
use vu_net::snapshot::*;

fn pump(a: &mut UdpLink, b: &mut UdpLink, ms: u64, ea: &mut Vec<LinkEvent>, eb: &mut Vec<LinkEvent>) {
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(ms) {
        ea.extend(a.poll());
        eb.extend(b.poll());
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn pair(build_a: &str, build_b: &str, loss: f64) -> (UdpLink, UdpLink, u16) {
    let mut h = UdpLink::new("vu", build_a);
    let port = h.listen(0).unwrap();
    let mut j = UdpLink::new("vu", build_b);
    h.set_loss(loss, 1);
    j.set_loss(loss, 2);
    j.connect("127.0.0.1", port).unwrap();
    (h, j, port)
}

#[test]
fn connects_and_carries_reliable_in_order_under_loss() {
    let (mut h, mut j, _) = pair("b1", "b1", 30.0);
    let (mut eh, mut ej) = (vec![], vec![]);
    pump(&mut h, &mut j, 1500, &mut eh, &mut ej);
    assert!(ej.iter().any(|e| matches!(e, LinkEvent::Connected { .. })), "joiner connected despite 30% loss");
    let pid = eh.iter().find_map(|e| if let LinkEvent::Connected { peer, .. } = e { Some(*peer) } else { None }).unwrap();
    for i in 0..200u32 {
        assert!(j.send_reliable(HOST_ID, &i.to_le_bytes()));
        h.send_reliable(pid, &(i + 1000).to_le_bytes());
        h.send_unreliable(pid, &[9]);
    }
    pump(&mut h, &mut j, 6000, &mut eh, &mut ej);
    let got_h: Vec<u32> = eh.iter().filter_map(|e| if let LinkEvent::Reliable { data, .. } = e { Some(u32::from_le_bytes(data[..4].try_into().unwrap())) } else { None }).collect();
    let got_j: Vec<u32> = ej.iter().filter_map(|e| if let LinkEvent::Reliable { data, .. } = e { Some(u32::from_le_bytes(data[..4].try_into().unwrap())) } else { None }).collect();
    assert_eq!(got_h, (0..200).collect::<Vec<_>>(), "host got all, in order");
    assert_eq!(got_j, (1000..1200).collect::<Vec<_>>(), "joiner got all, in order");
    let un = ej.iter().filter(|e| matches!(e, LinkEvent::Unreliable { .. })).count();
    assert!(un > 60 && un < 200, "unreliable lost some ({un}/200)");
    assert!(h.stats().dropped_by_hook > 0 && h.stats().resent > 0);
}

#[test]
fn a_different_build_is_refused() {
    let (mut h, mut j, _) = pair("261214-1530", "dev", 0.0);
    let (mut eh, mut ej) = (vec![], vec![]);
    pump(&mut h, &mut j, 300, &mut eh, &mut ej);
    assert!(ej.iter().any(|e| matches!(e, LinkEvent::Connected { .. })), "same computer: joined");
    std::env::set_var("SGW_TEST_REMOTE", "1");
    for (hb, jb, ok) in [("261214-1530", "261214-1530", true), ("dev", "dev", true), ("261214-1530", "261213-0900", false), ("dev", "261214-1530", false)] {
        let (mut h, mut j, _) = pair(hb, jb, 0.0);
        let (mut eh, mut ej) = (vec![], vec![]);
        pump(&mut h, &mut j, 800, &mut eh, &mut ej);
        let joined = ej.iter().any(|e| matches!(e, LinkEvent::Connected { .. }));
        assert_eq!(joined, ok, "{hb} / {jb}");
        if ok {
            continue;
        }
        let r = ej.iter().find_map(|e| if let LinkEvent::Refused(r) = e { Some(r.clone()) } else { None }).expect("refused");
        assert_eq!(r, Refusal::WrongBuild { host: hb.into(), mine: jb.into() });
        let host_words = eh.iter().find_map(|e| if let LinkEvent::Turned { words, .. } = e { Some(words.clone()) } else { None }).expect("the host says who could not join");
        for w in [r.words("1.2.3.4:5"), host_words] {
            assert!(w.contains(hb) || w.contains("developer build"), "{w}");
            assert!(w.contains(jb) && w.contains("All players need the same release"), "{w}");
        }
        assert!(!eh.iter().any(|e| matches!(e, LinkEvent::Connected { .. })), "host never saw a peer");
    }
    std::env::remove_var("SGW_TEST_REMOTE");
}

#[test]
fn a_wrong_port_says_nobody_hosts() {
    let mut j = UdpLink::new("vu", "b");
    j.connect("127.0.0.1", 47999).unwrap();
    let t = Instant::now();
    let mut ev = vec![];
    while t.elapsed() < Duration::from_secs(5) && ev.is_empty() {
        ev.extend(j.poll());
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(matches!(ev[0], LinkEvent::Refused(Refusal::NoHost)), "{ev:?}");
    assert!(t.elapsed() < Duration::from_secs(2), "quickly");
}

#[test]
fn a_full_game_refuses() {
    let mut h = UdpLink::new("vu", "b");
    let port = h.listen(0).unwrap();
    h.set_max_peers(1);
    let mut a = UdpLink::new("vu", "b");
    a.connect("127.0.0.1", port).unwrap();
    let mut c = UdpLink::new("vu", "b");
    let (mut e1, mut e2) = (vec![], vec![]);
    pump(&mut h, &mut a, 500, &mut e1, &mut e2);
    c.connect("127.0.0.1", port).unwrap();
    let mut e3 = vec![];
    pump(&mut h, &mut c, 800, &mut e1, &mut e3);
    assert!(e3.iter().any(|e| matches!(e, LinkEvent::Refused(Refusal::Full))));
}

#[test]
fn messages_and_snapshots_round_trip() {
    let m = Msg::Roster { you: 1, host_name: "Host".into(), entries: vec![RosterEntry { n: 1, name: "Jo".into(), seat: 1, colour: "sky".into() }], seats: 2 };
    assert_eq!(Msg::decode(&m.encode()), Some(m));
    let m = Msg::Setup { seed: -1234567890123, names: ["A".into(), "B".into()], statics: vec![StaticPlayer { height: 1.83, lefty: true, number: 7 }; 14], pickup: true };
    assert_eq!(Msg::decode(&m.encode()), Some(m));
    let p = PadState { seq: 7, ls: [0.5, -1.0], rs: [0.0, 0.25], lt: 0.5, rt: 1.0, right: [1.0, 0.0], up: [0.0, -1.0] };
    assert_eq!(PadState::decode(&p.encode()), Some(p));
    let mut s = Snapshot { tick: 99, clock: 1.5, phase: 3, offence: 1, holder: Some(4), pull_target: Some([1.0, 0.0, 2.0]), pending: true, pend_bounce: 0.5, ..Default::default() };
    for i in 0..14 {
        s.players.push(PlayerSnap { pos: [i as f32, 0.0, 1.0], vel: [1.0, 0.0, 0.0], role: "cut".into(), cheer: if i == 2 { "wave".into() } else { String::new() }, cheer_n: 1, cheer_face: if i == 2 { [0.5, 0.0, -0.5] } else { [f32::INFINITY; 3] }, gaze: [0.0, 0.0, 1.0], nerves: 0.5, number: i as u8, lift: 0.25, knew: true, crouch: if i == 3 { 0.5 } else { 0.0 }, ..Default::default() });
    }
    s.arrows = vec![(2, 10.5, -3.25), (9, -20.0, 17.0)];
    let b = encode_snapshot(&s);
    assert!(b.len() < 1300, "{} bytes", b.len());
    let d = decode_snapshot(&b).unwrap();
    assert_eq!(d.tick, 99);
    assert_eq!(d.players[3].pos, [3.0, 0.0, 1.0]);
    assert_eq!(d.players[2].cheer, "wave");
    assert!(d.players[3].cheer_face[0].is_infinite());
    assert_eq!(d.pull_target, Some([1.0, 0.0, 2.0]));
    assert_eq!(d.arrows, vec![(2, 10.5, -3.25), (9, -20.0, 17.0)]);
    assert!(decode_snapshot(&b[..b.len() - 5]).is_none());
    let mut e = d.clone();
    e.players[3].pos[0] += 2.0;
    let m = Snapshot::blend(&d, &e, 0.5);
    assert!((m.players[3].pos[0] - 4.0).abs() < 1e-5);
}

#[test]
fn pad_list_one_pad_is_the_old_message_and_two_round_trip() {
    let a = PadState { seq: 7, ls: [0.5, -1.0], rs: [0.0, 0.25], lt: 0.5, rt: 1.0, right: [1.0, 0.0], up: [0.0, -1.0] };
    let b = PadState { seq: 8, ls: [-0.5, 1.0], rs: [0.25, 0.0], lt: 0.0, rt: 0.75, right: [0.0, 1.0], up: [1.0, 0.0] };
    assert_eq!(PadState::encode_list(&[a]), a.encode());
    assert_eq!(PadState::decode_list(&a.encode()), Some(vec![a]));
    let two = PadState::encode_list(&[a, b]);
    assert_eq!(two.len(), a.encode().len() + 1 + (a.encode().len() - 1));
    assert_eq!(PadState::decode(&two), Some(a));
    assert_eq!(PadState::decode_list(&two), Some(vec![a, b]));
    assert_eq!(PadState::decode_list(&two[..two.len() - 3]), Some(vec![a]));
    assert_eq!(PadState::encode_list(&[a, b, a]), two);
}

#[test]
fn turns_round_trip() {
    let t = |src: &str, name: &str, tries, made| TurnWire { src: src.into(), name: name.into(), colour: "teal".into(), tries, made };
    let m = Msg::Turns { cur: 1, between: true, players: vec![t("pad1", "Ann", 3, 2), t("net1", "Bo", 2, 0)] };
    assert_eq!(Msg::decode(&m.encode()), Some(m));
    let none = Msg::Turns { cur: 0, between: false, players: vec![] };
    assert_eq!(Msg::decode(&none.encode()), Some(none));
    let mut b = Msg::Turns { cur: 0, between: false, players: vec![] }.encode();
    b[3] = (TURNS_MAX + 1) as u8;
    assert_eq!(Msg::decode(&b), None);
}

#[test]
fn the_lobby_password_lets_in_only_who_knows_it() {
    let refused = |e: &[LinkEvent]| e.iter().find_map(|e| if let LinkEvent::Refused(r) = e { Some(r.clone()) } else { None });
    let mut h = UdpLink::new("vu", "b");
    h.set_password(" moon ");
    assert!(h.locked());
    let port = h.listen(0).unwrap();
    let (mut eh, mut e) = (vec![], vec![]);
    let mut none = UdpLink::new("vu", "b");
    none.connect("127.0.0.1", port).unwrap();
    pump(&mut h, &mut none, 600, &mut eh, &mut e);
    assert_eq!(refused(&e), Some(Refusal::Password(iq_sgwplay::joinauth::NEEDS.into())));
    let mut bad = UdpLink::new("vu", "b");
    bad.set_password("sun");
    bad.connect("127.0.0.1", port).unwrap();
    let mut e = vec![];
    pump(&mut h, &mut bad, 800, &mut eh, &mut e);
    assert_eq!(refused(&e), Some(Refusal::Password(iq_sgwplay::joinauth::WRONG.into())));
    assert!(eh.iter().any(|x| matches!(x, LinkEvent::Turned { words, .. } if words.ends_with("wrong password."))));
    assert!(!eh.iter().any(|x| matches!(x, LinkEvent::Connected { .. })));
    let mut soon = UdpLink::new("vu", "b");
    soon.set_password("moon");
    soon.connect("127.0.0.1", port).unwrap();
    let mut e = vec![];
    pump(&mut h, &mut soon, 600, &mut eh, &mut e);
    assert!(matches!(refused(&e), Some(Refusal::Password(w)) if w.starts_with("Too many wrong passwords")));
    std::thread::sleep(Duration::from_millis(1100));
    let mut good = UdpLink::new("vu", "b");
    good.set_password("moon");
    good.set_loss(20.0, 7);
    good.connect("127.0.0.1", port).unwrap();
    let mut e = vec![];
    pump(&mut h, &mut good, 1500, &mut eh, &mut e);
    assert!(e.iter().any(|x| matches!(x, LinkEvent::Connected { .. })), "{e:?}");
}

#[test]
fn a_netcheck_hello_is_refused_by_name_and_joins_nobody() {
    let mut h = UdpLink::new(vu_net::GAME, "b1");
    let port = h.listen(0).unwrap();
    let s = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    s.connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(Duration::from_millis(50))).unwrap();
    let mut pkt = vec![0xA5u8, 1];
    for t in ["sgw-netcheck", "netcheck"] {
        pkt.push(t.len() as u8);
        pkt.extend_from_slice(t.as_bytes());
    }
    pkt.extend_from_slice(&0x1234_5678u32.to_le_bytes());
    s.send(&pkt).unwrap();
    let mut events = vec![];
    let mut buf = [0u8; 256];
    let t = Instant::now();
    let got = loop {
        events.extend(h.poll());
        if let Ok(n) = s.recv(&mut buf) {
            break buf[..n].to_vec();
        }
        assert!(t.elapsed() < Duration::from_secs(3), "the host answers");
    };
    assert_eq!(&got[..3], &[0xA5, 3, 2], "REFUSE, code 2: another game");
    let n = got[3] as usize;
    assert_eq!(std::str::from_utf8(&got[4..4 + n]).unwrap(), vu_net::GAME, "named");
    assert_eq!(&got[4 + n..8 + n], &0x1234_5678u32.to_le_bytes(), "the nonce back");
    assert!(events.iter().all(|e| !matches!(e, LinkEvent::Connected { .. } | LinkEvent::Turned { .. })), "nobody joined, nothing said: {events:?}");
    assert!(h.peers().is_empty());
}
