// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::netrace::NetOpts;
use racer_session::{Session, SessionOpts};
use racer_sim::world::Input;
use std::path::{Path, PathBuf};

fn stand_s() -> f64 { std::env::var("RACER_STAND_S").ok().and_then(|v| v.parse().ok()).unwrap_or(32.0) }
const CRAWL_S: f64 = 25.0;
const AHEAD_M: f64 = 500.0;
const CRAWL_V: f64 = 20.0;

fn data() -> Option<PathBuf> {
    let d = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("/home/user/sgw/SAT/jrpkg/data/gamedata"));
    d.join("tracks/watglen").exists().then_some(d)
}

fn glue() -> Option<PathBuf> {
    let g = PathBuf::from(std::env::var("RACER_START_DIR").unwrap_or_else(|_| "/home/user/sgw/SAT/racer/start".into())).join("watglen.glue");
    g.exists().then_some(g)
}

fn session(data: &Path) -> Session {
    let opts = SessionOpts { compat: Some(racer_race::Compat::default()), ai_pct: Some(60.0), aggression: Some(0.5), radial55: false, ..Default::default() };
    let mut s = Session::from_data(data, &data.join("tracks"), "watglen", glue().as_deref(), "55s0", 8, opts).unwrap();
    s.prepare_autodrive(&data.join("tracks"));
    s
}

fn inp(throttle: f64, brake: f64) -> Input { Input { throttle, brake, steer: 0.0, clutch: 0.0, shift_up: false, shift_down: false, autoshift: true } }

fn crawl(s: &mut Session) -> Input {
    let mut i = s.autodrive_next();
    i.autoshift = true;
    if s.player.car.v > CRAWL_V { i.throttle = 0.0; i.brake = if s.player.car.v > CRAWL_V + 3.0 { 0.3 } else { 0.0 }; }
    i
}

#[derive(Debug, Default, Clone, Copy)]
struct Hits { grid: usize, track: usize, hard: usize, dmin: f64, near: usize }

fn count(field: &[racer_session::cars::SimCar], car: (f64, f64, f64, f64), on_grid: bool, touching: &mut Vec<bool>, h: &mut Hits) {
    touching.resize(field.len(), false);
    let (px, pz, pth, pv) = car;
    for (k, a) in field.iter().enumerate() {
        let c = &a.car;
        let (dx, dz) = (c.x - px, c.z - pz);
        let d = dx.hypot(dz);
        let touch = d > 1e-3 && d < racer_glue::contact::contact_d(dx, dz, d, pth, c.theta);
        if h.dmin == 0.0 || d < h.dmin { h.dmin = d; }
        if d < 30.0 { h.near += 1; }
        if touch && !touching[k] {
            if on_grid { h.grid += 1 } else { h.track += 1 }
            let (nx, nz) = (dx / d, dz / d);
            let closing = (c.v * c.theta.cos() - pv * pth.cos()) * -nx + (c.v * c.theta.sin() - pv * pth.sin()) * -nz;
            if closing > 3.0 { h.hard += 1; }
        }
        touching[k] = touch;
    }
}

fn put_ahead(s: &mut Session) {
    let c = &s.player.car;
    let at = racer_session::proj::project(&s.rc.line, c.x, c.z, None).0 + AHEAD_M;
    let l = &s.rc.line;
    let (x, _y, z, th) = l.pose_at(at.rem_euclid(l.total), l.racelane(at.rem_euclid(l.total)));
    s.park(x, z, th);
}

fn alone(data: &Path) -> Hits {
    let mut s = session(data);
    s.set_start_lights(false);
    let (mut h, mut touching, mut green_t) = (Hits::default(), vec![], None::<f64>);
    for _ in 0..60 * 120 {
        let holding = s.start_holding();
        let t = s.player.car.t;
        if !holding && green_t.is_none() && s.next_frame() > 0 { green_t = Some(t); put_ahead(&mut s); }
        let since = green_t.map_or(-1.0, |g| t - g);
        let input = if since < stand_s() { inp(0.0, 1.0) } else { crawl(&mut s) };
        s.step(&input);
        let c = &s.player.car;
        if green_t.is_some() { count(&s.ai, (c.x, c.z, c.theta, c.v), since < stand_s(), &mut touching, &mut h); }
        if since > stand_s() + CRAWL_S { break; }
    }
    let (c, l) = (&s.player.car, &s.rc.line);
    let js = racer_session::proj::project(l, c.x, c.z, None).0;
    eprintln!("solo end: t {:.1} v {:.1}; the field (metres ahead along the line, speed): {:?}", c.t, c.v,
        s.ai.iter().map(|a| (((racer_session::proj::project(l, a.car.x, a.car.z, None).0 - js + l.total / 2.0).rem_euclid(l.total) - l.total / 2.0).round(), a.car.v.round())).collect::<Vec<_>>());
    h
}

fn together(data: &Path) -> Hits {
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let (mut host, mut joiner) = (session(data), session(data));
    let mut ho = NetOpts::host(port);
    ho.seat_names = vec!["host".into(), "side".into()];
    host.enable_net(ho).unwrap();
    joiner.enable_net(NetOpts::join("127.0.0.1", port)).unwrap();
    host.set_start_lights(false);
    joiner.set_start_lights(false);
    let (mut h, mut touching, mut green_t) = (Hits::default(), vec![], None::<f64>);
    let t0 = std::time::Instant::now();
    let tick = std::time::Duration::from_micros(16_667);
    let mut next = std::time::Instant::now();
    while t0.elapsed().as_secs_f64() < 150.0 {
        let hold = host.start_holding() || host.world.view.net_wait.is_some();
        let hi = if hold { inp(0.0, 1.0) } else { host.autodrive_next() };
        host.step(&hi);
        let t = joiner.player.car.t;
        let jhold = joiner.start_holding() || joiner.net_held() || joiner.world.view.net_wait.is_some();
        if !jhold && green_t.is_none() && joiner.next_frame() > 1 { green_t = Some(t); put_ahead(&mut joiner); }
        let since = green_t.map_or(-1.0, |g| t - g);
        let input = if since < stand_s() { inp(0.0, 1.0) } else { crawl(&mut joiner) };
        joiner.step(&input);
        let c = &joiner.player.car;
        if green_t.is_some() { count(&host.ai, (c.x, c.z, c.theta, c.v), since < stand_s(), &mut touching, &mut h); }
        if since > stand_s() + CRAWL_S { break; }
        next += tick;
        if let Some(w) = next.checked_duration_since(std::time::Instant::now()) { std::thread::sleep(w); }
    }
    assert!(green_t.is_some(), "the race started");
    let (c, l) = (&joiner.player.car, &host.rc.line);
    let js = racer_session::proj::project(l, c.x, c.z, None).0;
    eprintln!("end: {:.0} s wall, joiner t {:.1} (green {:?}) v {:.1}; the field (metres ahead of the joiner along the line, speed): {:?}", t0.elapsed().as_secs_f64(), c.t, green_t, c.v,
        host.ai.iter().map(|a| (((racer_session::proj::project(l, a.car.x, a.car.z, None).0 - js + l.total / 2.0).rem_euclid(l.total) - l.total / 2.0).round(), a.car.v.round())).collect::<Vec<_>>());
    h
}

#[test]
fn the_computer_cars_avoid_the_joiners_car_as_they_avoid_yours() {
    let Some(data) = data() else { eprintln!("no game data: skipped"); return };
    let solo = alone(&data);
    if std::env::var("SOLO_ONLY").is_ok() { eprintln!("{solo:?}"); return; }
    let net = together(&data);
    eprintln!("computer cars' contacts with the second human's car: single player (your car) {solo:?}; network race (the joiner's) {net:?}");
    assert!(net.near > 0 && solo.near > 0, "the field came up to the car: {net:?} / {solo:?}");
    assert!(net.grid + net.track <= solo.grid + solo.track + 1, "the joiner's car is seen as yours is: {net:?} vs {solo:?}");
    assert!(net.hard <= solo.hard + 1, "no more hard hits than on your car: {net:?} vs {solo:?}");
    assert!(net.dmin > 1.0, "no computer car drives through it: {net:?}");
}
