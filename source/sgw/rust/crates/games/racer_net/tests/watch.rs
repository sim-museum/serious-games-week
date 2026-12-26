// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_net::*;
use std::time::{Duration, Instant};

fn free_port() -> u16 { std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port() }

fn host(humans: u8) -> (NetLink, u16) {
    let p = free_port();
    let mut h = NetLink::open(p, None, &Config::default()).unwrap();
    h.max_id = humans;
    h.settings = "--track watglen\n--humans 2\n".into();
    h.set_identity("Ann", "orange", &[]);
    (h, p)
}

fn run(h: &mut NetLink, js: &mut [&mut NetLink], ws: &mut [&mut NetLink], secs: f64) {
    let t = Instant::now();
    let mut tick = 0u32;
    while t.elapsed().as_secs_f64() < secs {
        tick += 1;
        h.poll(64);
        h.send_pose(1, tick, [1.0, 0.0, 2.0, 0.0, 30.0, 0.0], 1);
        h.send_pose(AI_ID0, tick, [10.0, 0.0, 2.0, 0.0, 31.0, 0.0], 3);
        h.send_pose(AI_ID0 + 1, tick, [20.0, 0.0, 2.0, 0.0, 32.0, 0.0], 3);
        for j in js.iter_mut() { let id = j.myid_or(2); j.send_pose(id, tick, [5.0, 0.0, 2.0, 0.0, 29.0, 0.0], 2); j.poll(64); }
        for w in ws.iter_mut() {
            assert_eq!(w.send_pose(2, tick, [0.0; 6], 1), 0, "a watcher sends no car");
            w.poll(64);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_watcher_sees_every_car_and_takes_no_place() {
    let (mut h, hp) = host(2);
    let mut a = NetLink::open(free_port(), Some(("127.0.0.1", hp)), &Config::default()).unwrap();
    run(&mut h, &mut [&mut a], &mut [], 0.5);
    assert_eq!(a.myid, 2, "the joiner has its car");
    assert!(h.race_full(), "the race's one joiner place is taken");
    h.set_state(HostState { round: 0, go: true, pause: false, race: true, end: false });
    let mut w = NetLink::watch("127.0.0.1", hp, &Config::default(), "Cy").unwrap();
    run(&mut h, &mut [&mut a], &mut [&mut w], 1.5);
    assert_eq!(h.watcher_names(), ["Cy"], "{:?}", h.log);
    assert!(h.log.iter().any(|l| l.contains("Cy watches from 127.0.0.1")));
    let ids: Vec<u8> = w.remote.keys().copied().collect();
    assert_eq!(ids, [1, 2, AI_ID0, AI_ID0 + 1], "the watcher sees the host's car, the joiner's and the field");
    assert_eq!(w.remote[&2].v, 29.0, "the joiner's car as the host relays it");
    assert!(w.heard_state && w.state.go && w.state.race, "the race's state");
    assert_eq!(w.roster.get(&1).map(|r| r.0.as_str()), Some("Ann"), "the drivers' names");
    assert!(w.refused.is_empty() && w.myid == 0, "no car id for a watcher");
    assert_eq!(h.idof.values().copied().collect::<Vec<_>>(), [2]);
    assert_eq!(h.remote.keys().copied().collect::<Vec<_>>(), [2]);
    let sock = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let forged = encode_pose(buildtag(&Config::default().build), 0, 3, 1, w.port, [0.0; 6], 1);
    let _ = sock.send_to(&forged, ("127.0.0.1", hp));
    run(&mut h, &mut [&mut a], &mut [&mut w], 0.3);
    assert!(!h.remote.contains_key(&3), "a car from the watcher's port is not taken");
    run(&mut h, &mut [&mut a], &mut [], 5.5);
    assert!(h.watcher_names().is_empty());
}

#[test]
fn eight_watch_at_most_and_a_host_may_allow_none() {
    let (mut h, hp) = host(2);
    let mut ws: Vec<NetLink> = (0..9).map(|k| NetLink::watch("127.0.0.1", hp, &Config::default(), &format!("W{k}")).unwrap()).collect();
    { let mut r: Vec<&mut NetLink> = ws.iter_mut().collect(); run(&mut h, &mut [], &mut r, 1.5); }
    assert_eq!(h.watcher_names().len(), MAX_WATCHERS);
    let refused: Vec<&str> = ws.iter().filter(|w| !w.refused.is_empty()).map(|w| w.refused.as_str()).collect();
    assert_eq!(refused, [WATCH_FULL]);
    let (mut h2, hp2) = host(2);
    h2.watchers_ok = false;
    let mut w = NetLink::watch("127.0.0.1", hp2, &Config::default(), "Di").unwrap();
    run(&mut h2, &mut [], &mut [&mut w], 1.5);
    assert_eq!(w.refused, NO_WATCHERS);
    assert!(h2.watcher_names().is_empty() && w.remote.is_empty());
}
