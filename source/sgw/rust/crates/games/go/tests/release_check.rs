// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use go::netplay::NetLink;
use serde_json::json;
use std::time::{Duration, Instant};

fn pair(hb: &str, host_says: bool, gb: &str) -> (Vec<String>, Vec<String>) {
    let (mut host, hrx) = NetLink::with_channel("Ann", "", Some(hb));
    host.host(0, "127.0.0.1").unwrap();
    let (mut guest, grx) = NetLink::with_channel("Bo", "", Some(gb));
    guest.join("127.0.0.1", host.port, Duration::from_secs(5)).unwrap();
    let (mut h, mut g) = (vec![], vec![]);
    let end = Instant::now() + Duration::from_secs(4);
    let done = |v: &[String]| v.iter().any(|m| m.contains("\"closed\"") || m.contains("\"start\""));
    while Instant::now() < end {
        while let Ok(m) = hrx.try_recv() {
            if m.get("t").and_then(|t| t.as_str()) == Some("hello") {
                let mut start = vec![("t", json!("start")), ("name", json!("Ann")), ("you", json!("W")), ("size", json!([9, 9])), ("komi", json!(6.5)), ("rules", json!("japanese")), ("handicap", json!(0))];
                if host_says {
                    start.push(("build", json!(host.build())));
                }
                host.send(&start);
            }
            h.push(serde_json::Value::Object(m).to_string());
        }
        while let Ok(m) = grx.try_recv() {
            g.push(serde_json::Value::Object(m).to_string());
        }
        if done(&g) && (h.iter().any(|m| m.contains("\"closed\"")) || g.iter().any(|m| m.contains("\"start\""))) {
            std::thread::sleep(Duration::from_millis(150));
            h.extend(hrx.try_iter().map(|m| serde_json::Value::Object(m).to_string()));
            g.extend(grx.try_iter().map(|m| serde_json::Value::Object(m).to_string()));
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    host.close();
    guest.close();
    (h, g)
}

fn closed(v: &[String]) -> String {
    v.iter().find(|m| m.contains("\"closed\"")).cloned().unwrap_or_default()
}

fn started(v: &[String]) -> bool {
    v.iter().any(|m| m.contains("\"start\""))
}

#[test]
fn release_check_on_every_join() {
    let (h, g) = pair("261214-1530", true, "dev");
    assert!(started(&g) && closed(&h).is_empty(), "same computer: not checked: {h:?} {g:?}");
    unsafe { std::env::set_var("SGW_TEST_REMOTE", "1") };
    for b in ["261214-1530", "dev"] {
        let (h, g) = pair(b, true, b);
        assert!(started(&g) && closed(&h).is_empty() && closed(&g).is_empty(), "{b}: {h:?} {g:?}");
    }
    let (h, g) = pair("261214-1530", true, "261213-0900");
    let (hc, gc) = (closed(&h), closed(&g));
    for c in [&hc, &gc] {
        assert!(c.contains("261214-1530") && c.contains("261213-0900") && c.contains("All players need the same release"), "{h:?} {g:?}");
    }
    assert!(hc.contains("Bo could not join") && gc.contains("this computer has release 261213-0900") && !started(&g), "{hc} / {gc}");
    for (hb, gb, want) in [("dev", "261214-1530", "developer build"), ("261214-1530", "", "no release")] {
        let (h, g) = pair(hb, true, gb);
        assert!(closed(&h).contains(want) && closed(&g).contains(want), "{hb}/{gb}: {h:?} {g:?}");
    }
    let (h, g) = pair("261214-1530", false, "261214-1530");
    assert!(closed(&g).contains("no release") && closed(&h).contains("no release") && !started(&g), "{h:?} {g:?}");
    unsafe { std::env::remove_var("SGW_TEST_REMOTE") };
}
