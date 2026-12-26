// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::net::client::{Client, ClientEvent};
use poker::net::server::{Server, ServerEvent};
use std::time::{Duration, Instant};

fn outcome(srv: &mut Server, c: &mut Client, refused: &mut Vec<String>) -> Result<String, (String, String)> {
    let t0 = Instant::now();
    loop {
        for e in srv.poll() {
            if let ServerEvent::Refused(w) = e {
                refused.push(w);
            }
        }
        for e in c.poll() {
            match e {
                ClientEvent::Connected(n) => return Ok(n),
                ClientEvent::Failed(w, code) => return Err((w, code)),
                _ => {}
            }
        }
        assert!(t0.elapsed() < Duration::from_secs(10), "no answer");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn the_right_password_joins_a_wrong_one_or_none_is_refused() {
    let mut srv = Server::new("T", 4, 0, "Host", "", " fish ");
    let port = srv.start(0, Some("127.0.0.1")).unwrap();
    let mut refused = vec![];
    let mut c = Client::new("Ann", "", "");
    c.record_wire = true;
    c.connect("127.0.0.1", port, 2000).unwrap();
    assert_eq!(outcome(&mut srv, &mut c, &mut refused), Err((iq_joinauth::NEEDS.to_string(), "wrong_password".to_string())));
    let mut c = Client::new("Ann", "", "fish");
    c.record_wire = true;
    c.connect("127.0.0.1", port, 2000).unwrap();
    assert_eq!(outcome(&mut srv, &mut c, &mut refused), Ok("T".to_string()));
    assert!(!c.wire.iter().any(|l| l.contains("fish") || l.contains(&poker::net::protocol::password_hash("fish"))), "the password never travels: {:?}", c.wire);
    assert!(c.wire.iter().any(|l| l.contains("\"auth\"")));
    let mut c = Client::new("Bo", "", "shark");
    c.connect("127.0.0.1", port, 2000).unwrap();
    assert_eq!(outcome(&mut srv, &mut c, &mut refused), Err((iq_joinauth::WRONG.to_string(), "wrong_password".to_string())));
    assert!(refused.iter().any(|w| w == "Bo could not join: wrong password."), "{refused:?}");
    let mut c = Client::new("Bo", "", "fish");
    c.connect("127.0.0.1", port, 2000).unwrap();
    let (w, code) = outcome(&mut srv, &mut c, &mut refused).unwrap_err();
    assert!(w.starts_with("Too many wrong passwords from this computer") && code == "wrong_password", "{w}");
    std::thread::sleep(Duration::from_millis(1100));
    let mut c = Client::new("Bo", "", "fish");
    c.connect("127.0.0.1", port, 2000).unwrap();
    assert_eq!(outcome(&mut srv, &mut c, &mut refused), Ok("T".to_string()), "after the wait the right password joins");
    srv.stop();
}

#[test]
fn a_table_without_a_password_asks_nothing() {
    let mut srv = Server::new("T", 3, 0, "Host", "", "");
    let port = srv.start(0, Some("127.0.0.1")).unwrap();
    let mut c = Client::new("Ann", "", "whatever");
    c.record_wire = true;
    c.connect("127.0.0.1", port, 2000).unwrap();
    assert_eq!(outcome(&mut srv, &mut c, &mut vec![]), Ok("T".to_string()));
    assert!(!c.wire.iter().any(|l| l.contains("whatever")));
    srv.stop();
}
