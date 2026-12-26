// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_net::*;
use std::time::{Duration, Instant};

fn free_port() -> u16 {
    std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port()
}


fn pump(links: &mut [&mut NetLink], secs: f64) {
    let t = Instant::now();
    while t.elapsed().as_secs_f64() < secs {
        for l in links.iter_mut() {
            l.poll(64);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn ids_in_join_order_and_relay() {
    let p48500 = free_port();
    let p48501 = free_port();
    let p48502 = free_port();
    let cfg = Config::default();
    let mut host = NetLink::open(p48500, None, &cfg).unwrap();
    let mut a = NetLink::open(p48501, Some(("127.0.0.1", p48500)), &cfg).unwrap();
    let mut b = NetLink::open(p48502, Some(("127.0.0.1", p48500)), &cfg).unwrap();
    a.send_pose(2, KNOCK_TICK, [0.0; 6], 1);
    pump(&mut [&mut host, &mut a, &mut b], 0.3);
    b.send_pose(2, KNOCK_TICK, [0.0; 6], 2);
    pump(&mut [&mut host, &mut a, &mut b], 0.3);
    assert_eq!((a.myid, b.myid), (2, 3));
    host.send_pose(1, 10, [100.0, 0.0, 0.0, 0.0, 0.0, 0.0], 0);
    a.send_pose(a.myid_or(2), 20, [7.0, 0.0, 0.0, 0.0, 0.0, 0.0], 1);
    b.send_pose(b.myid_or(2), 30, [8.0, 0.0, 0.0, 0.0, 0.0, 0.0], 2);
    pump(&mut [&mut host, &mut a, &mut b], 0.4);
    let ids = |l: &NetLink| l.remote.keys().copied().collect::<Vec<_>>();
    assert_eq!(ids(&host), vec![2, 3]);
    assert_eq!(ids(&a), vec![1, 3]);
    assert_eq!(ids(&b), vec![1, 2]);
    assert_eq!(a.remote[&3].x, 8.0);
    assert!(host.relayed >= 2);
}

#[test]
fn version_and_password_refusals() {
    unsafe { std::env::set_var("SGW_TEST_REMOTE", "1") };
    let p48510 = free_port();
    let p48511 = free_port();
    let p48512 = free_port();
    let p48513 = free_port();
    let hc = Config { build: "v1".into(), password: "pw".into(), ..Config::default() };
    let mut host = NetLink::open(p48510, None, &hc).unwrap();
    let mut old = NetLink::open(p48511, Some(("127.0.0.1", p48510)), &Config { build: "v0".into(), password: "pw".into(), ..Config::default() }).unwrap();
    let mut nopw = NetLink::open(p48512, Some(("127.0.0.1", p48510)), &Config { build: "v1".into(), ..Config::default() }).unwrap();
    let mut badpw = NetLink::open(p48513, Some(("127.0.0.1", p48510)), &Config { build: "v1".into(), password: "no".into(), token: 12345, ..Config::default() }).unwrap();
    for l in [&mut old, &mut nopw, &mut badpw] {
        l.send_pose(2, 1, [0.0; 6], 0);
    }
    pump(&mut [&mut host, &mut old, &mut nopw, &mut badpw], 0.4);
    assert!(old.refused.contains("this computer has release v0, the other computer has release v1. All players need the same release."), "{}", old.refused);
    assert!(nopw.refused.starts_with("This race needs a password"));
    assert!(badpw.refused.starts_with("Wrong password"));
    assert_eq!(old.send_pose(2, 2, [0.0; 6], 0), 0, "a refused racer stops sending");
    assert!(host.remote.is_empty());
}

#[test]
fn silence_and_knock_are_not_cars() {
    let mut l = NetLink::open(0, None, &Config::default()).unwrap();
    let p = RemotePose { tick: 1, x: 0.0, y: 0.0, z: 0.0, yaw: 0.0, v: 10.0, steer: 0.0, car: 0 };
    l.remote.insert(2, p);
    l.remote.insert(3, RemotePose { tick: KNOCK_TICK, ..p });
    l.remote.insert(4, p);
    l.rxtime.insert(2, 100.0);
    l.rxtime.insert(3, 100.0);
    l.rxtime.insert(4, 97.0);
    let r = l.remote_poses_at(100.5);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].0, 2);
    assert!((r[0].1.x - 10.0 * EXTRAP_MAX).abs() < 1e-12);
}

#[test]
fn a_joiner_gets_the_hosts_race_settings() {
    let port = free_port();
    let mut cfg = Config::default();
    cfg.password = "tulip".into();
    let mut host = NetLink::open(port, None, &cfg).unwrap();
    host.settings = "--track zandvort\n--laps 3\n--ai 7\n--set 55\n--field-car 55s0\n".into();
    let mut probe = SettingsProbe::open("127.0.0.1", port, &cfg).unwrap();
    let mut wrong_cfg = cfg.clone();
    wrong_cfg.password = "rose".into();
    let mut wrong = SettingsProbe::open("127.0.0.1", port, &wrong_cfg).unwrap();
    let (mut got, mut refused) = (None, None);
    let t = Instant::now();
    while t.elapsed().as_secs_f64() < 3.0 && (got.is_none() || refused.is_none()) {
        host.poll(64);
        if got.is_none() { got = probe.tick(); }
        if refused.is_none() { refused = wrong.tick(); }
        std::thread::sleep(Duration::from_millis(5));
    }
    let text = got.expect("no answer").unwrap();
    let s = racer_net::settings::parse(&text);
    assert_eq!(racer_net::settings::get(&s, "--laps"), Some("3"));
    assert_eq!(racer_net::settings::get(&s, "--field-car"), Some("55s0"));
    assert!(refused.expect("no refusal").unwrap_err().contains("Wrong password"));
    assert_eq!(host.settings_sent, 1);
    assert!(host.remote.is_empty(), "a settings request is not a car");
}

#[test]
fn a_host_answers_before_its_first_poll_and_books_each_joiners_car() {
    let set = ["55s0", "55s1", "55s2", "55s3", "55s4", "55s5", "55s6", "55s7", "55s8"];
    let cfg = Config::default();
    let gport = free_port();
    let mut a = SettingsProbe::open("127.0.0.1", gport, &cfg).unwrap().with_car("55s5", &cfg);
    let mut b = SettingsProbe::open("127.0.0.1", gport, &cfg).unwrap().with_car("55s5", &cfg);
    let asker = std::thread::spawn(move || { let t = Instant::now(); let mut got = 0; while t.elapsed().as_secs_f64() < 2.5 { if a.tick().is_some() || b.tick().is_some() { got += 1; } std::thread::sleep(Duration::from_millis(20)); } got });
    let mut book = racer_net::settings::CarBook::new(&set, "55s0");
    let t = Instant::now();
    assert_eq!(gather_joiners(gport, &cfg, &mut book, 2, 5.0).unwrap(), 2);
    assert!(t.elapsed().as_secs_f64() < 2.0, "the gather ends when both joiners have asked");
    assert_eq!(book.given.iter().map(|g| g.1.as_str()).collect::<Vec<_>>(), ["55s5", "55s1"]);
    assert_eq!(book.skip(), ["55s5", "55s1"]);
    assert_eq!(asker.join().unwrap(), 0, "nothing answered while the host gathers");
    let port = free_port();
    let mut host = NetLink::open(port, None, &cfg).unwrap();
    host.settings = "--track zandvort\n--laps 3\n--ai 7\n--set 55\n--field-car 55s0\n".into();
    let mut book = racer_net::settings::CarBook::new(&set, "55s0");
    book.taken.extend(["55s1", "55s2", "55s3", "55s4", "55s5", "55s6", "55s7"].map(String::from));
    host.book = Some(book);
    assert!(host.start_pump() && host.pumping());
    let mut probe = SettingsProbe::open("127.0.0.1", port, &cfg).unwrap().with_car("55s0", &cfg);
    let mut joiner = NetLink::open(free_port(), Some(("127.0.0.1", port)), &cfg).unwrap();
    joiner.send_pose(2, 5, [3.0, 0.0, 4.0, 0.0, 0.0, 0.0], 8);
    let t = Instant::now();
    let mut got = None;
    while t.elapsed().as_secs_f64() < 3.0 && got.is_none() { got = probe.tick(); std::thread::sleep(Duration::from_millis(5)); }
    let s = racer_net::settings::parse(&got.expect("no answer before the first poll").unwrap());
    assert_eq!(racer_net::settings::get(&s, "--laps"), Some("3"));
    assert_eq!(racer_net::settings::get(&s, "--your-car"), Some("55s8"), "the host's car and the field's are taken: the free one");
    assert!(host.pumping() && host.remote.is_empty());
    host.poll(64);
    assert!(!host.pumping() && host.settings_sent >= 1);
    assert!(host.remote.contains_key(&2), "the pose that came while the host answered from its thread is handled at the first poll");
    assert_eq!(host.book.as_ref().unwrap().given.len(), 1);
}

#[test]
fn a_restarted_game_takes_its_silent_old_id_back() {
    let (ph, pa, pb) = (free_port(), free_port(), free_port());
    let cfg = Config::default();
    let mut host = NetLink::open(ph, None, &cfg).unwrap();
    let mut a = NetLink::open(pa, Some(("127.0.0.1", ph)), &cfg).unwrap();
    a.send_pose(2, 5, [1.0, 0.0, 0.0, 0.0, 0.0, 0.0], 1);
    pump(&mut [&mut host, &mut a], 0.3);
    assert_eq!(a.myid, 2);
    host.fake_now = Some(host.now() + STALE_S + 1.0);
    let mut b = NetLink::open(pb, Some(("127.0.0.1", ph)), &cfg).unwrap();
    b.send_pose(2, 1, [2.0, 0.0, 0.0, 0.0, 0.0, 0.0], 1);
    pump(&mut [&mut host, &mut b], 0.3);
    assert_eq!(b.myid, 2, "the host gives it the old game's id");
    assert_eq!(host.idof.values().copied().collect::<Vec<_>>(), vec![2], "{:?}", host.idof);
    assert!(host.peers.iter().all(|p| p.1 != pa), "the old game's address is dropped: {:?}", host.peers);
    let pc = free_port();
    let mut c = NetLink::open(pc, Some(("127.0.0.1", ph)), &cfg).unwrap();
    c.send_pose(2, 1, [3.0, 0.0, 0.0, 0.0, 0.0, 0.0], 1);
    pump(&mut [&mut host, &mut b, &mut c], 0.3);
    assert_eq!(c.myid, 3);
}

#[test]
fn the_hosts_state_and_the_joiners_readiness() {
    let (ph, pa) = (free_port(), free_port());
    let cfg = Config::default();
    let mut host = NetLink::open(ph, None, &cfg).unwrap();
    let mut a = NetLink::open(pa, Some(("127.0.0.1", ph)), &cfg).unwrap();
    a.send_pose(2, 5, [1.0, 0.0, 0.0, 0.0, 0.0, 0.0], 1);
    pump(&mut [&mut host, &mut a], 0.3);
    assert!(a.heard_state && a.state == HostState::default(), "{:?}", a.state);
    host.set_state(HostState { round: 3, go: true, pause: true, race: true, end: false });
    a.set_ready_gen(3);
    a.send_pose(2, 6, [1.0, 0.0, 0.0, 0.0, 0.0, 0.0], 1);
    pump(&mut [&mut host, &mut a], 0.3);
    assert_eq!(a.state, HostState { round: 3, go: true, pause: true, race: true, end: false });
    assert_eq!(host.ready_for(3), vec![2]);
    assert!(host.ready_for(2).is_empty());
    assert_eq!(HostState::parse(&a.state.to_text()), Some(a.state.clone()));
    assert_eq!(HostState::parse("nonsense"), None);
}
