// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::netplay::*;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

const PY: &str = "/home/user/sgw/THU/katrain_venv/bin/python";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Impl {
    Py,
    Rust,
}

#[derive(Clone)]
struct Who {
    name: &'static str,
    pw: &'static str,
    build: &'static str,
}

struct PyPeer {
    child: Child,
    lines: Receiver<String>,
}

fn spawn_py(role: &str, scenario: &str, port: u16, who: &Who) -> PyPeer {
    let script = common::tools_dir().join("netplay_peer.py");
    let home = std::env::temp_dir().join(format!("go_netplay_home_{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    let mut child = Command::new(PY)
        .args(["-I", script.to_str().unwrap(), role, scenario, &port.to_string(), who.name, who.pw, who.build])
        .env("HOME", &home)
        .env("SGW_OFF", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("spawn python");
    let out = child.stdout.take().unwrap();
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for l in BufReader::new(out).lines().map_while(Result::ok) {
            let _ = tx.send(l);
        }
    });
    PyPeer { child, lines: rx }
}

impl PyPeer {
    fn port(&self) -> u16 {
        let l = self.lines.recv_timeout(Duration::from_secs(20)).expect("PORT line");
        l.strip_prefix("PORT ").unwrap_or_else(|| panic!("unexpected line {l}")).parse().unwrap()
    }
    fn result(mut self) -> Value {
        loop {
            let l = self.lines.recv_timeout(Duration::from_secs(40)).expect("python peer produced no RESULT");
            if let Some(r) = l.strip_prefix("RESULT ") {
                let v: Value = serde_json::from_str(r).unwrap();
                let _ = self.child.wait();
                return v;
            }
        }
    }
}

type Rx = Receiver<Message>;

fn wait_for(rx: &Rx, events: &mut Vec<Value>, mut pred: impl FnMut(&Message) -> bool, secs: f64) -> Option<Message> {
    let end = Instant::now() + Duration::from_secs_f64(secs);
    while Instant::now() < end {
        if let Ok(m) = rx.recv_timeout(Duration::from_millis(50)) {
            events.push(Value::Object(m.clone()));
            if pred(&m) {
                return Some(m);
            }
        }
    }
    None
}

fn is_t(t: &'static str) -> impl Fn(&Message) -> bool {
    move |m| m.get("t").and_then(|v| v.as_str()) == Some(t)
}

fn finish(link: &mut NetLink, events: Vec<Value>) -> Value {
    let v = json!({"events": events, "sent": link.wire_sent(), "recv": link.wire_recv(), "peer": link.peer_name()});
    link.close();
    v
}

fn rust_host(scenario: &str, who: &Who, ready: impl FnOnce(u16)) -> Value {
    let (mut link, rx) = NetLink::with_channel(who.name, who.pw, Some(who.build));
    link.record_wire();
    link.host(0, "127.0.0.1").unwrap();
    ready(link.port);
    let mut events = vec![];
    match scenario {
        "game" => {
            if wait_for(&rx, &mut events, is_t("hello"), 10.0).is_some() {
                link.send(&[("t", json!("start")), ("name", json!(who.name)), ("you", json!("W")), ("size", json!([19, 19])), ("komi", json!(6.5)), ("rules", json!("japanese")), ("handicap", json!(0))]);
                if wait_for(&rx, &mut events, is_t("move"), 10.0).is_some() {
                    link.send(&[("t", json!("move")), ("n", json!(1)), ("gtp", json!("D4"))]);
                    link.send(&[("t", json!("chat")), ("text", json!("h\u{e9}llo \u{2713} \"q\" \\ ]"))]);
                    if wait_for(&rx, &mut events, is_t("resign"), 10.0).is_some() {
                        link.drop_peer("done");
                    }
                }
            }
        }
        "refuse" => {
            wait_for(&rx, &mut events, is_t("closed"), 6.0);
        }
        "full-host" => {
            if wait_for(&rx, &mut events, is_t("hello"), 10.0).is_some() {
                wait_for(&rx, &mut events, |_| false, 2.5);
                link.drop_peer("end");
            }
        }
        s => panic!("scenario {s}"),
    }
    std::thread::sleep(Duration::from_millis(400));
    finish(&mut link, events)
}

fn rust_guest(scenario: &str, port: u16, who: &Who) -> Value {
    let (mut link, rx) = NetLink::with_channel(who.name, who.pw, Some(who.build));
    link.record_wire();
    link.join("127.0.0.1", port, Duration::from_secs(10)).unwrap();
    let mut events = vec![];
    match scenario {
        "game" => {
            if wait_for(&rx, &mut events, is_t("start"), 10.0).is_some() {
                link.send(&[("t", json!("move")), ("n", json!(0)), ("gtp", json!("Q16"))]);
                let (mut mv, mut chat) = (false, false);
                let got = wait_for(
                    &rx,
                    &mut events,
                    |m| {
                        match m.get("t").and_then(|t| t.as_str()) {
                            Some("move") => mv = true,
                            Some("chat") => chat = true,
                            _ => {}
                        }
                        mv && chat
                    },
                    10.0,
                );
                if got.is_some() {
                    link.send(&[("t", json!("resign"))]);
                    wait_for(&rx, &mut events, is_t("closed"), 6.0);
                }
            }
        }
        "refuse" | "hold" | "late" => {
            wait_for(&rx, &mut events, is_t("closed"), 8.0);
        }
        s => panic!("scenario {s}"),
    }
    std::thread::sleep(Duration::from_millis(200));
    finish(&mut link, events)
}

fn run_pair(h: Impl, g: Impl, scn_h: &str, scn_g: &str, hw: &Who, gw: &Who) -> (Value, Value) {
    let (ptx, prx) = channel::<u16>();
    let host_handle = match h {
        Impl::Rust => {
            let (scn, who) = (scn_h.to_string(), hw.clone());
            let handle = std::thread::spawn(move || rust_host(&scn, &who, move |p| { let _ = ptx.send(p); }));
            Err(handle)
        }
        Impl::Py => {
            let p = spawn_py("host", scn_h, 0, hw);
            let _ = ptx.send(p.port());
            Ok(p)
        }
    };
    let port = prx.recv_timeout(Duration::from_secs(20)).unwrap();
    assert_ne!(port, DEFAULT_PORT);
    let guest_res = match g {
        Impl::Rust => rust_guest(scn_g, port, gw),
        Impl::Py => spawn_py("guest", scn_g, port, gw).result(),
    };
    let host_res = match host_handle {
        Ok(p) => p.result(),
        Err(h) => h.join().unwrap(),
    };
    (host_res, guest_res)
}

fn same(label: &str, what: &str, got: &Value, want: &Value, bad: &mut Vec<String>) {
    let keys: &[&str] = if what.contains("second guest") { &["events", "recv", "peer"] } else { &["events", "sent", "recv", "peer"] };
    for &k in keys {
        if got[k] != want[k] {
            bad.push(format!("{label} {what} {k}:\n  got:  {}\n  want: {}", got[k], want[k]));
        }
    }
}

#[test]
fn netplay_interops_with_python() {
    if !std::path::Path::new(PY).exists() {
        eprintln!("SKIP: katrain venv python not found");
        return;
    }
    let plain = |name| Who { name, pw: "", build: "" };
    let cases: Vec<(&str, &str, Who, Who)> = vec![
        ("game", "game", plain("Hosty"), plain("Guesty")),
        ("game+build", "game", Who { name: "Hosty", pw: "", build: "abc123" }, Who { name: "Guesty", pw: "", build: "abc123" }),
    ];
    let mut bad: Vec<String> = vec![];
    let mut runs = 0;
    let mut events_total = 0;
    for (label, scn, hw, gw) in &cases {
        let (rh, rg) = run_pair(Impl::Py, Impl::Py, scn, scn, hw, gw);
        events_total += rh["events"].as_array().unwrap().len() + rg["events"].as_array().unwrap().len();
        if *scn == "game" {
            assert_eq!(rg["events"].as_array().unwrap().last().unwrap()["why"], "done", "{label}: reference run did not finish");
        } else {
            assert!(rg["events"].as_array().unwrap().iter().any(|e| e["t"] == "closed"), "{label}: reference guest not refused: {rg}");
        }
        let (mh, mg) = run_pair(Impl::Rust, Impl::Py, scn, scn, hw, gw);
        same(label, "rust host / python guest: host", &mh, &rh, &mut bad);
        same(label, "rust host / python guest: guest", &mg, &rg, &mut bad);
        let (mh2, mg2) = run_pair(Impl::Py, Impl::Rust, scn, scn, hw, gw);
        same(label, "python host / rust guest: host", &mh2, &rh, &mut bad);
        same(label, "python host / rust guest: guest", &mg2, &rg, &mut bad);
        let (nh, ng) = run_pair(Impl::Rust, Impl::Rust, scn, scn, hw, gw);
        same(label, "rust host / rust guest: host", &nh, &rh, &mut bad);
        same(label, "rust host / rust guest: guest", &ng, &rg, &mut bad);
        runs += 4;
    }
    let hw = Who { name: "H", pw: "", build: "b9" };
    let g1 = Who { name: "G1", pw: "", build: "b9" };
    let g2 = Who { name: "G2", pw: "", build: "b9" };
    let run_full = |h: Impl, late: Impl| -> (Value, Value, Value) {
        let (ptx, prx) = channel::<u16>();
        let host = match h {
            Impl::Rust => {
                let who = hw.clone();
                Err(std::thread::spawn(move || rust_host("full-host", &who, move |p| { let _ = ptx.send(p); })))
            }
            Impl::Py => {
                let p = spawn_py("host", "full-host", 0, &hw);
                let _ = ptx.send(p.port());
                Ok(p)
            }
        };
        let port = prx.recv_timeout(Duration::from_secs(20)).unwrap();
        let first = spawn_py("guest", "hold", port, &g1);
        std::thread::sleep(Duration::from_millis(1000));
        let second = match late {
            Impl::Rust => rust_guest("late", port, &g2),
            Impl::Py => spawn_py("guest", "late", port, &g2).result(),
        };
        let first = first.result();
        let host = match host {
            Ok(p) => p.result(),
            Err(h) => h.join().unwrap(),
        };
        (host, first, second)
    };
    let (rh, r1, r2) = run_full(Impl::Py, Impl::Py);
    assert_eq!(r2["events"][0]["why"], "this game is full", "{r2}");
    let (mh, m1, m2) = run_full(Impl::Rust, Impl::Py);
    same("full", "rust host: host", &mh, &rh, &mut bad);
    same("full", "rust host: first guest", &m1, &r1, &mut bad);
    same("full", "rust host: second guest", &m2, &r2, &mut bad);
    let (ph, p1, p2) = run_full(Impl::Py, Impl::Rust);
    same("full", "rust late guest: host", &ph, &rh, &mut bad);
    same("full", "rust late guest: first guest", &p1, &r1, &mut bad);
    same("full", "rust late guest: second guest", &p2, &r2, &mut bad);
    runs += 3;

    for (t, want) in [("", ""), ("   ", ""), ("abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")] {
        if password_hash(t) != want {
            bad.push(format!("password_hash({t:?}) = {}", password_hash(t)));
        }
    }
    eprintln!("netplay: {} cases, {runs} interop runs, {events_total} reference events, {} mismatches", cases.len() + 1, bad.len());
    for b in bad.iter().take(10) {
        eprintln!("MISMATCH {b}");
    }
    assert!(bad.is_empty());
}
