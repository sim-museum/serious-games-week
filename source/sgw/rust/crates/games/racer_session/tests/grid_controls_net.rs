// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::netrace::NetOpts;
use racer_session::{Session, SessionOpts};
use racer_sim::world::Input;
use std::path::PathBuf;

fn session(data: &std::path::Path) -> Session {
    Session::from_data(data, &data.join("tracks"), "monza", None, "Lotus", 2, SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }).unwrap()
}
fn free_port() -> u16 { std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port().saturating_sub(16).max(20000) }
fn inp(throttle: f64, brake: f64, autoshift: bool) -> Input { Input { throttle, brake, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift } }

#[test]
fn both_humans_drive_independently_on_the_grid_and_leave_at_the_green() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("/home/user/sgw/SAT/jrpkg/data/gamedata"));
    if !data.join("tracks/watglen").exists() { eprintln!("no game data: skipped"); return; }
    let port = free_port();
    let (mut h, mut j) = (session(&data), session(&data));
    let mut ho = NetOpts::host(port);
    ho.seat_names = vec!["Ann".into(), "Bob".into()];
    h.enable_net(ho).unwrap();
    j.enable_net(NetOpts::join("127.0.0.1", port)).unwrap();
    h.set_start_lights(false); j.set_start_lights(false);
    let mut slot: [Option<(f64, f64, f64)>; 2] = [None, None];
    let mut field0: Option<Vec<(f64, f64)>> = None;
    let mut moved_held = [0.0f64; 2];
    let mut v_end = [0.0f64; 2];
    let mut peak = [0.0f64; 2];
    let mut green: [Option<std::time::Instant>; 2] = [None, None];
    let mut held_frames = [0usize; 2];
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_secs_f64() < 20.0 {
        for (i, s) in [&mut h, &mut j].into_iter().enumerate() {
            let on_grid = s.start_holding() && s.next_frame() > 0;
            let n = held_frames[i];
            let input = match (i, on_grid) {
                (0, true) => if n < 20 { inp(0.3, 0.0, true) } else { inp(0.0, 1.0, true) },
                (1, true) => inp(if n % 120 < 60 { 1.0 } else { 0.0 }, 1.0, false),
                (_, false) if s.start_holding() => inp(0.0, 0.0, i == 0),
                _ => inp(0.8, 0.0, true),
            };
            s.step(&input);
            let held = s.start_holding() && s.next_frame() >= 1 && !s.net_held() && s.world.view.net_wait.is_none();
            if held {
                held_frames[i] += 1;
                let c = &s.player.car;
                match slot[i] { None => slot[i] = Some((c.x, c.z, c.t)), Some(p) => {
                    assert_eq!(c.t, p.2, "car {i}: the race clock stands behind the lights");
                    moved_held[i] = moved_held[i].max((c.x - p.0).hypot(c.z - p.1));
                } }
                v_end[i] = c.v;
                peak[i] = peak[i].max(c.rpm);
                if i == 0 {
                    let f: Vec<(f64, f64)> = s.ai.iter().map(|a| (a.car.x, a.car.z)).collect();
                    match &field0 { None => field0 = Some(f), Some(f0) => assert_eq!(&f, f0, "the host's field held on its slots") }
                }
            } else if slot[i].is_some() && green[i].is_none() && !s.start_holding() { green[i] = Some(std::time::Instant::now()); }
        }
        if green.iter().all(|g| g.is_some_and(|g| g.elapsed().as_secs_f64() > 2.0)) { break; }
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
    for (i, s) in [&h, &j].into_iter().enumerate() {
        let (p, c) = (slot[i].expect("held at the lights"), &s.player.car);
        let moved = ((c.x - p.0).powi(2) + (c.z - p.1).powi(2)).sqrt();
        eprintln!("car {i} ({}): {} frames behind the lights, moved up to {:.2} m there, {:.3} m/s at their end, peak {:.0} rpm; 2 s after the green {:.1} m/s, {:.1} m from its slot, gear {}",
                  if i == 0 { "host" } else { "joiner" }, held_frames[i], moved_held[i], v_end[i], peak[i], c.v, moved, c.gear);
        assert!(held_frames[i] >= 200, "car {i}: behind the lights ({} frames)", held_frames[i]);
        assert!(green[i].is_some() && c.v > 5.0 && moved > 3.0, "car {i}: leaves at the green");
    }
    assert!(moved_held[0] > 0.1 && v_end[0] < 0.01, "the host's car drove on the grid and its brake stopped it ({:.3} m, {:.3} m/s)", moved_held[0], v_end[0]);
    assert!(moved_held[1] < 0.01 && peak[1] > 5000.0, "the joiner's car revved in neutral and stood ({:.3} m, {:.0} rpm)", moved_held[1], peak[1]);
    let (gh, gj) = (green[0].unwrap(), green[1].unwrap());
    let skew = if gh > gj { gh - gj } else { gj - gh }.as_secs_f64();
    eprintln!("green on the host and the joiner {skew:.2} s apart (the host's start starts both)");
    assert!(skew < 1.0, "both machines go green together: {skew:.2} s apart");
}
