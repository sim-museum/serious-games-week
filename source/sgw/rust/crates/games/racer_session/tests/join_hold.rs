// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::netrace::{NetOpts, NetRace, NO_HOST_TEXT, WAIT_TEXT};
use racer_session::{Session, SessionOpts};
use racer_sim::world::Input;
use std::path::PathBuf;

fn session() -> Session {
    let tracks = PathBuf::from(std::env::var("RACER_DATA_ROOT").unwrap_or_else(|_| "/home/user/sgw/SAT/jrpkg/data/gamedata/tracks".into()));
    let packd = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into()));
    Session::from_data(&tracks, &tracks, "monza", Some(&packd.join("monza.glue")), "Lotus", 1, SessionOpts::default()).unwrap()
}
fn free_port() -> u16 { std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port().saturating_sub(16).max(20000) }
fn pos(s: &Session) -> (f64, f64) { (s.player.car.x, s.player.car.z) }
fn push(s: &mut Session) { s.step(&Input { throttle: 1.0, brake: 0.0, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true }); }

#[test]
fn a_late_host_reply_finds_the_joiners_held_and_gives_each_its_own_slot() {
    let port = free_port();
    let mut ho = NetOpts::host(port);
    ho.seat_names = vec!["Ann".into(), "Bo".into(), "Cy".into()];
    let mut host = NetRace::open(ho).unwrap();
    let (mut a, mut b) = (session(), session());
    a.enable_net(NetOpts::join("127.0.0.1", port)).unwrap();
    b.enable_net(NetOpts::join("127.0.0.1", port)).unwrap();
    let (pa, pb, t_a) = (pos(&a), pos(&b), a.player.car.t);
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_secs_f64() < 5.5 {
        push(&mut a); push(&mut b);
        assert!(a.net_held() && b.net_held() && !a.net_join_timeout());
        assert_eq!(a.world.view.net_wait.as_deref(), Some(WAIT_TEXT));
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
    for s in [&a, &b] { assert_eq!(s.player.car.t, t_a, "the clock is held at its start value"); }
    assert_eq!((pos(&a), pos(&b)), (pa, pb), "the cars did not move");
    host.link.set_state(racer_net::HostState { go: true, race: true, ..Default::default() });
    let line = a.rc.line.clone();
    for _ in 0..100 {
        host.receive(&mut |_, _| 0.0, &|x, z, h| racer_session::proj::project(&line, x, z, h), 1000.0, 2);
        push(&mut a); push(&mut b);
        if !a.net_held() && !b.net_held() { break; }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let ids: Vec<u8> = [&a, &b].iter().map(|s| s.net.as_ref().unwrap().my_id()).collect();
    assert!(!a.net_held() && !b.net_held(), "both got a reply: ids {ids:?}");
    assert!(ids.contains(&2) && ids.contains(&3), "distinct places: {ids:?}");
    for (s, id) in [(&a, ids[0]), (&b, ids[1])] {
        assert_eq!(s.net.as_ref().unwrap().placed_back, 9.0 * (id as f64 - 1.0), "car {id} sits {} m behind the host's slot", 9 * (id - 1));
        assert!(s.world.view.net_wait.is_none());
    }
    assert_ne!(pos(&a), pos(&b), "two joiners do not share a grid place");
    for _ in 0..30 { push(&mut a); }
    assert!(a.player.car.t > t_a + 0.2, "the clock runs once placed");
}

#[test]
fn a_host_that_never_answers_times_out() {
    let mut s = session();
    s.enable_net(NetOpts::join("127.0.0.1", free_port())).unwrap();
    s.net.as_mut().unwrap().link.fake_now = Some(1000.0);
    let t_s = s.player.car.t;
    push(&mut s);
    assert!(s.net_held() && !s.net_join_timeout());
    s.net.as_mut().unwrap().link.fake_now = Some(1029.0);
    push(&mut s);
    assert!(!s.net_join_timeout(), "29 s is not yet the limit");
    s.net.as_mut().unwrap().link.fake_now = Some(1031.0);
    push(&mut s);
    assert!(s.net_join_timeout() && s.world.view.net_wait.as_deref() == Some(NO_HOST_TEXT));
    assert_eq!(s.player.car.t, t_s);
}
