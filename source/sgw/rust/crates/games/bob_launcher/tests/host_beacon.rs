// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::{Duration, Instant};

use bob_launcher::app::{host_beacon, App};
use bob_launcher::model::State;
use iq_sgwplay::seats::Plan;

fn heard(b: &mut iq_sgwplay::browser::Browser, port: i64, secs: f64) -> Option<iq_sgwplay::browser::FoundGame> {
    let t = Instant::now();
    while t.elapsed().as_secs_f64() < secs {
        b.poll(Instant::now());
        if let Some(g) = b.games().into_iter().find(|g| g.port == port) { return Some(g); }
        std::thread::sleep(Duration::from_millis(50));
    }
    None
}

#[test]
fn a_hosting_launcher_is_listed_at_once_and_a_joiners_is_not() {
    let bport = std::net::UdpSocket::bind("0.0.0.0:0").unwrap().local_addr().unwrap().port();
    unsafe { std::env::set_var("SGW_BEACON_PORT", bport.to_string()) };
    let mut b = iq_sgwplay::browser::Browser::on_port(Some("bob"), bport);
    let plan = Plan::from_json(r#"{"game":"bob","mode":"host","seats":[{"index":0,"kind":"here","device":"keyboard","name":"Ann"},{"index":1,"kind":"net","name":""}],"address":"","port":47631,"password":"","name":"Ann","extra":[]}"#).unwrap();
    let mut a = App::new(State::new(Box::new(|_| None), false, Some(plan.clone())));
    a.cfg.plan = Some(plan);
    host_beacon(&mut a);
    let g = heard(&mut b, 47631, 3.0).expect("the host's game is listed within 3 s");
    assert_eq!((g.game.as_str(), g.name.as_str(), g.title.as_str()), ("bob", "Ann", "Combat Flight Sim 1940"), "{g:?}");
    eprintln!("listed: {}", g.line());
    a.beacon = None;

    let join = Plan::from_json(r#"{"game":"bob","mode":"join","seats":[{"index":0,"kind":"here","device":"keyboard","name":"Bob"}],"address":"127.0.0.1:47632","port":0,"password":"","name":"Bob","extra":[]}"#).unwrap();
    let mut j = App::new(State::new(Box::new(|_| None), false, Some(join.clone())));
    j.cfg.plan = Some(join);
    host_beacon(&mut j);
    assert!(j.beacon.is_none(), "a joiner announces nothing");
}
