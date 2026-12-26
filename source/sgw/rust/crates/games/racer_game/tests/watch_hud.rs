// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_game::{Driver, SessionSource, Watch};
use racer_session::netrace::NetOpts;
use racer_session::{Session, SessionOpts};
use racer_sim::world::{Input, Rank};
use racer_view::input::PlayerInput;
use racer_view::live::WorldSource;
use std::path::PathBuf;

fn session(data: &std::path::Path) -> Session {
    Session::from_data(data, &data.join("tracks"), "monza", None, "Lotus", 3, SessionOpts { compat: Some(racer_race::Compat::default()), ..Default::default() }).unwrap()
}

#[test]
fn a_watchers_gauges_and_place_are_the_followed_cars() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("/home/user/sgw/SAT/jrpkg/data/gamedata"));
    if !data.join("tracks/monza").exists() { eprintln!("SKIPPED: no game data at {}", data.display()); return; }
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let (mut h, mut w) = (session(&data), session(&data));
    let mut ho = NetOpts::host(port);
    ho.seat_names = vec!["Ann".into()];
    ho.name = "Ann".into();
    h.enable_net(ho).unwrap();
    let mut wo = NetOpts::join("127.0.0.1", port);
    wo.watch = true;
    wo.name = "Cy".into();
    w.enable_net(wo).unwrap();
    for s in [&mut h, &mut w] { s.set_start_lights(false); }
    let nai = w.ai.len();
    let mut src = SessionSource::new(w, Driver::Person);
    src.net = true;
    src.watch = Some(Watch::default());
    let host_step = |h: &mut Session| { let i: Input = h.autodrive_next(); h.step(&i); };
    let t0 = std::time::Instant::now();
    let mut ok = false;
    while t0.elapsed().as_secs_f64() < 60.0 {
        host_step(&mut h);
        src.step(&PlayerInput::default());
        let on_host = src.session.world.view.focus == nai + 1;
        if !on_host && src.session.net.as_ref().is_some_and(|n| n.drawn.iter().any(|d| d.id == 1)) { src.watch.as_mut().unwrap().next = true; }
        if on_host && src.focus_drive().is_some_and(|f| f.v > 20.0) && h.player.car.v > 20.0 { ok = true; break; }
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
    assert!(ok, "the watcher follows the host's car at speed (host {:.1} m/s, followed {:?})", h.player.car.v, src.focus_drive());
    let f = src.focus_drive().unwrap();
    let wd = src.session.world.view.focus;
    assert_eq!(wd, nai + 1, "the host's car (id 1)");
    assert!(src.session.player.car.v.abs() < 1.0, "the watcher's own car stands ({:.2} m/s)", src.session.player.car.v);
    assert!((f.v - h.player.car.v).abs() < 5.0, "the followed car's speed {:.1} vs the host's {:.1}", f.v, h.player.car.v);
    assert_eq!((f.rpm, f.gear), racer_game::replay::gear_rpm(f.v), "gear and revs from its speed");
    assert!(f.rpm > 4000.0 && f.gear >= 1);
    assert!(!f.auto, "a person's gearbox mode is an aid: not shown during the race");
    let (wc, oc) = f.engine_c.expect("the followed car's temperatures");
    assert!((50.0..130.0).contains(&wc) && (50.0..140.0).contains(&oc), "{wc:.1} {oc:.1}");
    assert_eq!(src.session.world.view.engine_c, f.engine_c, "the dials read the followed car's engine");
    match src.session.world.view.rank {
        Rank::Of { pos, field, laps } => { assert!(field == nai + 1 && (1..=field).contains(&pos) && laps >= 0, "{pos}/{field} lap {laps}"); }
        r => panic!("the followed car's place: {r:?}"),
    }
    let lab = src.session.world.view.follow.clone().expect("a watcher's label").0;
    assert!(lab.ends_with(": Lotus") && lab.len() > ": Lotus".len(), "{lab}");
    src.watch.as_mut().unwrap().next = true;
    for _ in 0..30 { host_step(&mut h); src.step(&PlayerInput::default()); std::thread::sleep(std::time::Duration::from_millis(16)); }
    assert_eq!(src.session.world.view.focus, 1, "C moves to the field's first car");
    let f1 = src.focus_drive().unwrap();
    let hv = h.ai[0].car.v;
    assert!((f1.v - hv).abs() < 5.0, "the computer car's speed {:.1} vs the host's {:.1}", f1.v, hv);
    assert!(f1.auto, "a computer car shifts itself");
    assert_eq!(src.watch.as_ref().unwrap().eng.as_ref().map(|e| e.0), Some(1), "the engine model is the followed car's");
    assert!(matches!(src.session.world.view.rank, Rank::Of { .. }), "{:?}", src.session.world.view.rank);
    let lab1 = src.session.world.view.follow.clone().expect("a watcher's label").0;
    assert!(lab1 != lab && lab1.contains(": "), "the computer car's driver and car: {lab1}");
}
