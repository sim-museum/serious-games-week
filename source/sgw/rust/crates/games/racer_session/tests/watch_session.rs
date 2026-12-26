// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::netrace::NetOpts;
use racer_session::{Session, SessionOpts};
use racer_sim::world::Input;
use std::path::PathBuf;

fn session(data: &std::path::Path) -> Session {
    Session::from_data(data, &data.join("tracks"), "monza", None, "Lotus", 3, SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }).unwrap()
}
fn inp(throttle: f64, brake: f64) -> Input { Input { throttle, brake, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true } }

#[test]
fn a_watcher_sees_the_race_and_is_not_in_it() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("/home/user/sgw/SAT/jrpkg/data/gamedata"));
    if !data.join("tracks/monza").exists() { eprintln!("no game data: skipped"); return; }
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let (mut h, mut j, mut w) = (session(&data), session(&data), session(&data));
    let mut ho = NetOpts::host(port);
    ho.seat_names = vec!["Ann".into(), "Bob".into()];
    ho.name = "Ann".into();
    h.enable_net(ho).unwrap();
    j.enable_net(NetOpts::join("127.0.0.1", port)).unwrap();
    let mut wo = NetOpts::join("127.0.0.1", port);
    wo.watch = true;
    wo.name = "Cy".into();
    w.enable_net(wo).unwrap();
    for s in [&mut h, &mut j, &mut w] { s.set_start_lights(false); }
    assert!(w.net_watching() && !j.net_watching());
    let t0 = std::time::Instant::now();
    let (mut w_green, mut seen_at) = (None, None);
    while t0.elapsed().as_secs_f64() < 45.0 {
        h.step(&inp(0.6, 0.0));
        j.step(&inp(0.6, 0.0));
        w.step(&inp(1.0, 0.0));
        if w_green.is_none() && !w.start_holding() && w.world.view.net_wait.is_none() && w.next_frame() > 1 { w_green = Some(w.player.car.t); }
        let n = w.net.as_ref().unwrap();
        let ids: Vec<u8> = n.drawn.iter().map(|d| d.id).collect();
        if seen_at.is_none() && ids.contains(&1) && ids.contains(&2) && ids.contains(&racer_net::AI_ID0) && w_green.is_some() && h.race.go { seen_at = Some(t0.elapsed().as_secs_f64()); }
        if seen_at.is_some_and(|s| t0.elapsed().as_secs_f64() > s + 3.0) { break; }
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
    let n = w.net.as_ref().unwrap();
    eprintln!("watcher: green at {w_green:?}, everything seen at {seen_at:?} s; drawn {:?}; host log {:?}", n.drawn.iter().map(|d| d.id).collect::<Vec<_>>(), h.net.as_ref().unwrap().link.log);
    assert!(seen_at.is_some(), "the watcher sees the host's car, the joiner's and the field");
    assert!(w_green.is_some() && !w.net_held(), "the watcher is not held for a car id");
    assert_eq!(n.link.myid, 0, "no car id for a watcher");
    let hl = &h.net.as_ref().unwrap().link;
    assert_eq!(hl.remote.keys().copied().collect::<Vec<_>>(), [2], "the host's race has the joiner's car, nothing of the watcher's");
    assert_eq!(hl.idof.values().copied().collect::<Vec<_>>(), [2]);
    assert_eq!(hl.watcher_names(), ["Cy"]);
    let (hai, wai) = (&h.ai[0].car, &w.ai[0].car);
    let d = (hai.x - wai.x).hypot(hai.z - wai.z);
    assert!(d < 0.4 * hai.v.max(5.0), "the field as the host steps it ({d:.1} m apart at {:.0} m/s)", hai.v);
    let st: Vec<i64> = w.world.extra.iter().filter(|(k, _)| k.starts_with("rc.stand_id_")).map(|(_, v)| *v as i64).collect();
    assert!(!st.is_empty() && !st.contains(&0), "the watcher's car is not in the standings: {st:?}");
}
