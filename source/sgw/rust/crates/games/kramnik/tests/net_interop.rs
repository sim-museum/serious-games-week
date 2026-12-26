// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::net::{Event, Link};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

const SANS: [&str; 10] = ["e4", "e5", "Nf3", "Nc6", "Bc4", "Bc5", "d3", "d6", "Nc3", "Nf6"];

fn peer_script() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tools/kramnik/net_peer.py").canonicalize().unwrap()
}

type Log = (Vec<String>, Vec<String>);

fn ev_text(e: &Event) -> String {
    match e {
        Event::Connected(n) => format!("connected {n}"),
        Event::Started(c) => format!("started {c}"),
        Event::Moved(p, s) => format!("moved {p} {s}"),
        Event::DrawOffered => "draw_offered".into(),
        Event::DrawAnswered(b) => format!("draw_answered {}", if *b { "True" } else { "False" }),
        Event::Resigned => "resigned".into(),
        Event::Chat(t) => format!("chat {t}"),
        Event::Closed(w) | Event::Lost(w) => format!("closed {w}"),
        other => format!("{other:?}"),
    }
}

fn spawn_py(role: &str, port: u16, build: &str, pw: &str, out: &Path) -> Child {
    Command::new("python3")
        .arg(peer_script())
        .args([role, &port.to_string(), build, pw, &out.to_string_lossy()])
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap()
}

fn wait_ready(c: &mut Child) {
    let mut line = String::new();
    BufReader::new(c.stdout.as_mut().unwrap()).read_line(&mut line).unwrap();
    assert_eq!(line.trim(), "READY");
}

fn read_out(out: &Path) -> Log {
    let v: Value = serde_json::from_slice(&std::fs::read(out).expect("peer output")).unwrap();
    let l = |k: &str| v[k].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect();
    (l("sent"), l("events"))
}

fn rust_peer(role: &str, link: &mut Link) -> Log {
    let rx = link.events();
    let mut events = vec![];
    loop {
        let e = match rx.recv_timeout(Duration::from_secs(20)) {
            Ok(e) => e,
            Err(RecvTimeoutError::Timeout) => {
                events.push("timeout".into());
                break;
            }
            Err(_) => break,
        };
        events.push(ev_text(&e));
        match (role, &e) {
            ("host", Event::Connected(_)) => {
                link.start_game('b');
                link.send_move(0, SANS[0]);
            }
            ("host", Event::Moved(ply, _)) if ply % 2 == 1 => {
                let next = ply + 1;
                if next < 10 {
                    if next == 4 {
                        link.send_simple("draw_offer");
                    }
                    link.send_move(next, SANS[next as usize]);
                } else {
                    link.send_simple("resign");
                }
            }
            ("host", Event::Chat(t)) if t == "thanks" => {
                link.send_chat("gg \u{e9} \u{4e16}\u{754c} \u{1F642}");
                link.close();
            }
            ("guest", Event::Moved(ply, _)) if ply % 2 == 0 => link.send_move(ply + 1, SANS[(ply + 1) as usize]),
            ("guest", Event::DrawOffered) => link.send_simple("draw_decline"),
            ("guest", Event::Resigned) => link.send_chat("thanks"),
            (_, Event::Closed(_) | Event::Lost(_)) => {
                link.close();
                std::thread::sleep(Duration::from_millis(100));
                break;
            }
            _ => {}
        }
    }
    (link.sent(), events)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Combo {
    PyPy,
    RustHost,
    RustGuest,
}

fn run(combo: Combo, port: u16, host_cfg: (&str, &str), guest_cfg: (&str, &str)) -> (Log, Log) {
    let dir = std::env::temp_dir().join(format!("kramnik_net_{}_{port}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (hout, gout) = (dir.join("host.json"), dir.join("guest.json"));
    let (mut hlog, mut glog) = (None, None);
    let mut children = vec![];
    let mut host_thread = None;
    match combo {
        Combo::RustHost => {
            let mut l = Link::new("Host", host_cfg.1, Some(host_cfg.0));
            assert!(l.host(port, Some("127.0.0.1")));
            host_thread = Some(std::thread::spawn(move || {
                let r = rust_peer("host", &mut l);
                drop(l);
                r
            }));
        }
        _ => {
            let mut c = spawn_py("host", port, host_cfg.0, host_cfg.1, &hout);
            wait_ready(&mut c);
            children.push(("host", c));
        }
    }
    if combo == Combo::RustGuest {
        let mut l = Link::new("Guest", guest_cfg.1, Some(guest_cfg.0));
        l.join("127.0.0.1", port);
        glog = Some(rust_peer("guest", &mut l));
    } else {
        children.push(("guest", spawn_py("guest", port, guest_cfg.0, guest_cfg.1, &gout)));
    }
    for (_, c) in children.iter_mut() {
        assert!(c.wait().unwrap().success());
    }
    if let Some(t) = host_thread {
        hlog = Some(t.join().unwrap());
    }
    let h = hlog.unwrap_or_else(|| read_out(&hout));
    let g = glog.unwrap_or_else(|| read_out(&gout));
    let _ = std::fs::remove_dir_all(&dir);
    (h, g)
}

#[test]
fn network_interop() {
    kramnik::fixes::set_all(false);
    let scenarios: [(&str, (&str, &str), (&str, &str)); 2] = [
        ("game", ("", ""), ("", "")),
        ("game with build", ("abc123", ""), ("abc123", "")),
    ];
    let mut compared = 0;
    for (i, (name, h, g)) in scenarios.iter().enumerate() {
        let base = 47900 + (i as u16) * 3;
        let golden = run(Combo::PyPy, base, *h, *g);
        for (k, combo) in [Combo::RustHost, Combo::RustGuest].into_iter().enumerate() {
            let mut got = run(combo, base + 1 + k as u16, *h, *g);
            for l in got.0.0.iter_mut() {
                if let Some(i) = l.find(", \"build\": \"").filter(|_| l.contains("\"t\": \"start\"")) {
                    let rest = &l[i + 12..];
                    let end = rest.find('"').map_or(l.len(), |j| i + 12 + j + 1);
                    l.replace_range(i..end, "");
                }
            }
            assert_eq!(golden.0, got.0, "{name} {combo:?}: host sent lines / events");
            assert_eq!(golden.1, got.1, "{name} {combo:?}: guest sent lines / events");
            compared += golden.0.0.len() + golden.0.1.len() + golden.1.0.len() + golden.1.1.len();
        }
        println!("{name}: host sent {} lines, guest sent {}, events {}+{}", golden.0.0.len(), golden.1.0.len(), golden.0.1.len(), golden.1.1.len());
    }
    let g = run(Combo::PyPy, 47930, ("", ""), ("", ""));
    assert_eq!(g.0.0.iter().filter(|l| l.contains("\"move\"")).count(), 5);
    assert_eq!(g.1.0.iter().filter(|l| l.contains("\"move\"")).count(), 5);
    assert!(g.0.0.iter().any(|l| l.contains("resign")));
    assert!(g.1.1.iter().any(|e| e == "resigned"));
    println!("net interop: {compared} items identical");
    let _ = json!(null);
}
