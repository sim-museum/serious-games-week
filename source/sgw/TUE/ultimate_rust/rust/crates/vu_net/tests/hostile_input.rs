// SPDX-License-Identifier: MPL-2.0

use std::net::UdpSocket;
use std::time::{Duration, Instant};
use vu_net::link::*;
use vu_net::proto::*;
use vu_net::snapshot::*;

struct R(u64);
impl R {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| self.next() as u8).collect()
    }
}

fn all_decoders(b: &[u8]) {
    let _ = Msg::decode(b);
    let _ = PadState::decode(b);
    let _ = decode_snapshot(b);
    let _ = Snapshot::decode(b);
}

#[test]
fn decoders_survive_random_truncated_and_mutated_packets() {
    let mut r = R(0x9E3779B97F4A7C15);
    for i in 0..60_000usize {
        let n = (r.next() % if i % 10 == 0 { 9000 } else { 300 }) as usize;
        let b = r.bytes(n);
        all_decoders(&b);
        for tag in 0u8..16 {
            let mut t = vec![tag];
            t.extend_from_slice(&b[..b.len().min(64)]);
            all_decoders(&t);
        }
    }
    let snap = encode_snapshot(&Snapshot::default());
    let pad = PadState::default().encode();
    let pick = Msg::Pick { on: true, you: 1, note: "x is taken".into(), humans: vec![PickWire { name: "Ann".into(), pick: Some((0, 3, 1)), ring: None, colour: "orange".into() }, PickWire { name: "Bo".into(), pick: None, ring: Some((1, 2, 2)), colour: String::new() }] };
    assert_eq!(Msg::decode(&pick.encode()), Some(pick.clone()));
    let ctl = Msg::Controls { device: "Pad Alpha".into(), pad: true };
    assert_eq!(Msg::decode(&ctl.encode()), Some(ctl.clone()));
    let lobby = Msg::Lobby {
        started: false,
        solo: true,
        choosing: true,
        choice: "Practice: Cuts".into(),
        people: vec![vu_net::proto::LobbyPerson { name: "Hosta".into(), controls: "Keyboard and mouse".into(), seat: 0, host: true, ready: false }, vu_net::proto::LobbyPerson { name: "Jo".into(), controls: "Pad Alpha".into(), seat: -1, host: false, ready: true }],
        settings: vec!["Speed on offence 100 %".into()],
        hold: "Hosta paused the game".into(),
    };
    assert_eq!(Msg::decode(&lobby.encode()), Some(lobby.clone()));
    let ready = Msg::Ready { on: true };
    assert_eq!(Msg::decode(&ready.encode()), Some(ready.clone()));
    let aids = Msg::Aids { ids: "cam_fixed,path".into() };
    assert_eq!(Msg::decode(&aids.encode()), Some(aids.clone()));
    let table = Msg::AidTable { off: true, rows: vec![(0, Some(String::new())), (1, Some("path".into())), (2, None)] };
    assert_eq!(Msg::decode(&table.encode()), Some(table.clone()));
    let here = Msg::Here { players: vec![vu_net::proto::HerePlayer { name: "Ed".into(), colour: "green".into(), controls: "Gamepad 2".into() }] };
    assert_eq!(Msg::decode(&here.encode()), Some(here.clone()));
    let too_many = Msg::Here { players: vec![Default::default(); 40] };
    assert!(matches!(Msg::decode(&too_many.encode()), Some(Msg::Here { players }) if players.len() == vu_net::proto::LOBBY_MAX));
    let ad = Msg::AutoDef { on: vec![false, true] };
    assert_eq!(Msg::decode(&ad.encode()), Some(ad.clone()));
    let too_many = Msg::AutoDef { on: vec![true; 40] };
    assert!(matches!(Msg::decode(&too_many.encode()), Some(Msg::AutoDef { on }) if on.len() == vu_net::proto::AUTO_DEF_MAX));
    let mut forged = vec![16u8, 200];
    forged.extend(std::iter::repeat_n(1u8, 200));
    assert_eq!(Msg::decode(&forged), None, "a longer list than AUTO_DEF_MAX is refused");
    for real in [snap, pad, pick.encode(), ctl.encode(), lobby.encode(), aids.encode(), table.encode(), here.encode(), ad.encode()] {
        for k in 0..=real.len() {
            all_decoders(&real[..k]);
        }
        for _ in 0..20_000 {
            let mut m = real.clone();
            for _ in 0..1 + r.next() % 4 {
                let at = (r.next() as usize) % m.len().max(1);
                if !m.is_empty() {
                    m[at] = r.next() as u8;
                }
            }
            all_decoders(&m);
        }
    }
}

#[test]
fn host_flooded_with_garbage_still_takes_a_real_joiner() {
    let mut h = UdpLink::new("vu", "b1");
    let port = h.listen(0).unwrap();
    let flood = UdpSocket::bind("127.0.0.1:0").unwrap();
    let mut r = R(42);
    for i in 0..3000usize {
        let n = (r.next() % 600) as usize;
        let mut b = r.bytes(n);
        if i % 3 == 0 && !b.is_empty() {
            b[0] = (i % 8) as u8;
        }
        let _ = flood.send_to(&b, ("127.0.0.1", port));
        if i % 50 == 0 {
            let _ = h.poll();
        }
    }
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(300) {
        let _ = h.poll();
        std::thread::sleep(Duration::from_millis(1));
    }
    let mut j = UdpLink::new("vu", "b1");
    j.connect("127.0.0.1", port).unwrap();
    let (mut eh, mut ej) = (vec![], vec![]);
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(2000) {
        eh.extend(h.poll());
        ej.extend(j.poll());
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(ej.iter().any(|e| matches!(e, LinkEvent::Connected { .. })), "the real joiner connected after the flood");
    assert!(eh.iter().any(|e| matches!(e, LinkEvent::Connected { .. })), "the host saw the real joiner");
}
