// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::net::{Event, Link};
use std::time::{Duration, Instant};

fn pair(hb: &str, gb: &str) -> (Vec<String>, Vec<String>) {
    let mut host = Link::new("Ann", "", Some(hb));
    assert!(host.host(0, Some("127.0.0.1")));
    let hrx = host.events();
    let mut guest = Link::new("Bo", "", Some(gb));
    guest.offer_room();
    let grx = guest.events();
    guest.join("127.0.0.1", host.port);
    let (mut h, mut g) = (vec![], vec![]);
    let end = Instant::now() + Duration::from_secs(4);
    while Instant::now() < end {
        while let Ok(e) = hrx.try_recv() {
            if let Event::Connected(_) = e {
                host.send_room('b', "untimed", &[]);
                host.start_game('b');
            }
            h.push(format!("{e:?}"));
        }
        while let Ok(e) = grx.try_recv() {
            g.push(format!("{e:?}"));
        }
        if g.iter().any(|e| e.starts_with("Started") || e.starts_with("Closed")) && h.iter().any(|e| e.starts_with("Closed") || e.starts_with("Connected")) {
            std::thread::sleep(Duration::from_millis(150));
            h.extend(hrx.try_iter().map(|e| format!("{e:?}")));
            g.extend(grx.try_iter().map(|e| format!("{e:?}")));
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    host.close();
    guest.close();
    (h, g)
}

fn closed(v: &[String]) -> String {
    v.iter().find(|e| e.starts_with("Closed")).cloned().unwrap_or_default()
}

#[test]
fn release_check_on_every_join() {
    let (h, g) = pair("261214-1530", "dev");
    assert!(g.iter().any(|e| e.starts_with("Started")) && closed(&h).is_empty(), "same computer: {h:?} {g:?}");
    unsafe { std::env::set_var("SGW_TEST_REMOTE", "1") };
    for b in ["261214-1530", "dev"] {
        let (h, g) = pair(b, b);
        assert!(g.iter().any(|e| e.starts_with("Started")) && closed(&h).is_empty() && closed(&g).is_empty(), "{b}: {h:?} {g:?}");
    }
    let (h, g) = pair("261214-1530", "261213-0900");
    let (hc, gc) = (closed(&h), closed(&g));
    for c in [&hc, &gc] {
        assert!(c.contains("261214-1530") && c.contains("261213-0900") && c.contains("All players need the same release"), "{h:?} {g:?}");
    }
    assert!(hc.contains("Bo could not join") && gc.contains("this computer has release 261213-0900"), "{hc} / {gc}");
    assert!(!g.iter().any(|e| e.starts_with("Started")));
    for (hb, gb, want) in [("dev", "261214-1530", "developer build"), ("261214-1530", "", "no release")] {
        let (h, g) = pair(hb, gb);
        assert!(closed(&h).contains(want) && closed(&g).contains(want), "{hb}/{gb}: {h:?} {g:?}");
    }
    unsafe { std::env::remove_var("SGW_TEST_REMOTE") };
}
