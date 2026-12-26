// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use racer_launcher::model::{Drive, World};
use racer_launcher::qsettings::Store;
use racer_launcher::shot;
use racer_launcher::ui::App;
use racer_net::{Config, HostState, NetLink};
use slint::ComponentHandle;

const W: u32 = 1280;
const H: u32 = 720;

fn base() -> BTreeMap<String, String> {
    let d = std::env::temp_dir().join(format!("racer_rejoin_game_{}", std::process::id()));
    [("SGW_ROOT", "/nonexistent-sgw-root".to_string()), ("SGW_RACER_BIN", "/bin/true".into()), ("RACER_GAME_DIR", d.display().to_string()), ("HOME", d.display().to_string())]
        .into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

#[test]
fn a_guest_back_from_practice_presses_ready_and_joins_again_but_not_during_the_race() {
    unsafe { iq_common::test_support::scratch_home_once("racer_room_rejoin") };
    let d = std::env::temp_dir().join(format!("racer_rejoin_{}", std::process::id()));
    unsafe { std::env::set_var("SIM_RACING_DIR", d.join("files")) };
    let win = shot::install(W, H);
    let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut host = NetLink::open(port, None, &Config::default()).unwrap();
    host.settings = "--track monza\n--set 67\n--laps 3\n--ai 6\n--mode race\n--qual\n--host-name Ann\n--humans 2\n".into();
    host.set_state(HostState { go: true, race: false, ..Default::default() });
    let w = World::default();
    let mut dr = Drive::load(Store::default(), &w);
    dr.apply_plan(&format!(r#"{{"game":"racer","mode":"join","name":"Dan","colour":"sky","address":"127.0.0.1:{port}","seats":[{{"index":0,"kind":"here","name":"Dan","colour":"sky"}}]}}"#));
    let runs = std::rc::Rc::new(std::cell::RefCell::new(Vec::<Vec<String>>::new()));
    let rec = runs.clone();
    let app = App::new(dr, w, base(), std::env::temp_dir(), None, Box::new(move |spec| { rec.borrow_mut().push(spec.args.clone()); Ok(None) }));
    app.win.show().unwrap();
    let g = &app.win;
    fn pump(win: &slint::platform::software_renderer::MinimalSoftwareWindow, host: &mut NetLink, secs: f64, until: &mut dyn FnMut() -> bool) -> bool {
        let t = Instant::now();
        while t.elapsed().as_secs_f64() < secs {
            slint::platform::update_timers_and_animations();
            host.poll(64);
            shot::render(win, W, H);
            if until() { return true; }
            std::thread::sleep(Duration::from_millis(40));
        }
        false
    }
    assert!(pump(&win, &mut host, 10.0, &mut || g.get_room_can_start() && g.get_room_start_text() == "Ready"), "Ready in practice: {:?} / {:?}", g.get_room_status(), g.get_room_error());
    assert!(g.get_room_error().contains("practice or qualifying is under way"), "{}", g.get_room_error());
    g.invoke_room_start();
    assert!(pump(&win, &mut host, 5.0, &mut || !runs.borrow().is_empty()), "Ready joins the running session: {:?}", g.get_room_error());
    assert!(runs.borrow()[0].iter().any(|a| a == &format!("127.0.0.1:{port}")), "{:?}", runs.borrow()[0]);
    pump(&win, &mut host, 0.5, &mut || false);
    app.state.borrow_mut().running = false;
    assert!(pump(&win, &mut host, 10.0, &mut || g.get_page() == "room" && g.get_room_can_start() && g.get_room_start_text() == "Ready"), "Ready again after practice: {:?} / {:?}", g.get_room_status(), g.get_room_error());
    g.invoke_room_start();
    assert!(pump(&win, &mut host, 5.0, &mut || runs.borrow().len() == 2), "and he joins again");
    host.set_state(HostState { go: true, race: true, ..Default::default() });
    pump(&win, &mut host, 0.3, &mut || false);
    app.state.borrow_mut().running = false;
    let ok = pump(&win, &mut host, 10.0, &mut || g.get_page() == "room" && !g.get_room_can_start() && g.get_room_error().contains("race is under way"));
    assert!(ok, "Ready greyed during the race: can_start {} / {:?}", g.get_room_can_start(), g.get_room_error());
    assert_eq!(runs.borrow().len(), 2, "not started during the race");
}
