// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::UdpSocket;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::time::Duration;

const ROLE_JL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/oracle/role.jl");
const ROLE_RS: &str = env!("CARGO_BIN_EXE_netrole");

type Env = Vec<(&'static str, String)>;

struct Peer {
    child: Child,
    out: BufReader<std::process::ChildStdout>,
    stdin: ChildStdin,
}

fn spawn(julia: bool, role: &str, port: u16, peer: u16, env: &Env, dur: f64) -> Peer {
    let mut c = if julia {
        let mut c = Command::new("julia");
        c.args(["--startup-file=no", ROLE_JL]);
        c
    } else {
        let mut c = Command::new(ROLE_RS);
        c.env("R3_COMPAT", "1");
        c
    };
    c.env_remove("SGW_BUILD").env_remove("JM_NET_PASSWORD").env_remove("JM_NET_ASSIGN").env_remove("JM_NET_ID");
    c.env("ROLE", role).env("PORT", port.to_string()).env("PEER", peer.to_string()).env("DUR", dur.to_string());
    for (k, v) in env {
        c.env(k, v);
    }
    c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = c.spawn().expect("spawn");
    let stdin = child.stdin.take().unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut l = String::new();
    loop {
        l.clear();
        assert!(out.read_line(&mut l).unwrap() > 0, "peer died before READY");
        if l.trim() == "READY" {
            break;
        }
    }
    Peer { child, out, stdin }
}

impl Peer {
    fn go(&mut self) {
        writeln!(self.stdin, "GO").unwrap();
        self.stdin.flush().unwrap();
    }
    fn finish(mut self) -> String {
        let mut s = String::new();
        self.out.read_to_string(&mut s).unwrap();
        let _ = self.child.wait();
        s
    }
}

fn normalise(raw: &str, base: u16) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut said: Vec<String> = Vec::new();
    for l in raw.lines() {
        if l.starts_with("  netplay:") {
            if !said.contains(&l.to_string()) {
                said.push(l.to_string());
            }
        } else if !l.is_empty() {
            lines.push(l.to_string());
        }
    }
    said.sort();
    lines.extend(said);
    let mut out = String::new();
    for l in lines {
        let mut cur = String::new();
        let flush = |cur: &mut String, out: &mut String| {
            if let Ok(n) = cur.parse::<u32>() {
                if n >= base as u32 && n < base as u32 + 12 {
                    out.push_str(&format!("B+{}", n - base as u32));
                    cur.clear();
                    return;
                }
            }
            out.push_str(cur);
            cur.clear();
        };
        for ch in l.chars() {
            if ch.is_ascii_digit() {
                cur.push(ch);
            } else {
                flush(&mut cur, &mut out);
                out.push(ch);
            }
        }
        flush(&mut cur, &mut out);
        out.push('\n');
    }
    out
}

struct Scenario {
    name: &'static str,
    host: Env,
    guests: Vec<Env>,
    probe: bool,
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn probe(base: u16, build: &str, has_pw: bool) -> String {
    use racer_net::*;
    let bt = buildtag(build);
    let mut log = String::new();
    let mut send_one = |name: &str, lport: u16, pkt: Vec<u8>, wait_ms: u64, repeat: usize| {
        let s = UdpSocket::bind(("127.0.0.1", lport)).unwrap();
        s.set_read_timeout(Some(Duration::from_millis(wait_ms))).unwrap();
        for _ in 0..repeat {
            s.send_to(&pkt, ("127.0.0.1", base)).unwrap();
        }
        let mut got = Vec::new();
        let mut buf = [0u8; 600];
        while let Ok((n, _)) = s.recv_from(&mut buf) {
            got.push(hex(&buf[..n]));
        }
        log.push_str(&format!("probe {name}: replies={} {}\n", got.len(), got.join(" ")));
    };
    let good = |tag: u32, pw: u32, lport: u16| encode_pose(tag, pw, 2, 5, lport, [1.0; 6], 0);
    let mut old = good(bt, 0, base + 3)[..PKTSIZE].to_vec();
    old.drain(8..12);
    old.truncate(OLDPKTSIZE);
    let carless = good(bt, 0, base + 4)[..CARLESS_PKTSIZE].to_vec();
    let mut badmagic = good(bt, 0, base + 5);
    badmagic[0] ^= 0xff;
    send_one("warm-up (not compared)", base + 1, good(bt ^ 1, 0, base + 1), 1500, 1);
    send_one("old-size", base + 3, old, 300, 1);
    send_one("carless", base + 4, carless, 300, 1);
    send_one("bad-magic", base + 5, badmagic, 300, 1);
    send_one("short-junk", base + 6, vec![1, 2, 3, 4, 5, 6, 7], 300, 1);
    send_one("wrong-build", base + 7, good(bt ^ 1, 0, base + 7), 300, 1);
    send_one("wrong-build-twice-in-1s", base + 8, good(bt ^ 1, 0, base + 8), 400, 2);
    if has_pw {
        send_one("pw-wrong", base + 9, good(bt, 12345, base + 9), 300, 1);
        send_one("pw-none", base + 10, good(bt, 0, base + 10), 300, 1);
    }
    send_one("refusal-sent-to-host", base + 2, encode_refusal(1, "x"), 300, 1);
    log.lines().filter(|l| !l.starts_with("probe warm-up")).map(|l| format!("{l}\n")).collect()
}

fn run_combo(sc: &Scenario, base: u16, host_julia: bool, guest_julia: &dyn Fn(usize) -> bool) -> String {
    let n = sc.guests.len();
    let hdur = 5.5 + 0.4 * n as f64 + if sc.probe { 3.0 } else { 0.0 };
    let mut host = spawn(host_julia, "host", base, 0, &sc.host, hdur);
    let mut gs: Vec<Peer> = sc.guests.iter().enumerate().map(|(i, e)| spawn(guest_julia(i), "join", base + 1 + i as u16, base, e, 3.5)).collect();
    host.go();
    let mut probes = String::new();
    if sc.probe {
        std::thread::sleep(Duration::from_millis(300));
        let build = sc.host.iter().find(|(k, _)| *k == "SGW_BUILD").map(|(_, v)| v.clone()).unwrap_or_default();
        probes = probe(base, &build, sc.host.iter().any(|(k, _)| *k == "JM_NET_PASSWORD"));
    }
    for g in gs.iter_mut() {
        std::thread::sleep(Duration::from_millis(400));
        g.go();
    }
    let mut all = format!("== host\n{}", normalise(&host.finish(), base));
    for (i, g) in gs.into_iter().enumerate() {
        all.push_str(&format!("== guest {i}\n{}", normalise(&g.finish(), base)));
    }
    all.push_str(&probes);
    all
}

fn env(v: &[(&'static str, &str)]) -> Env {
    v.iter().map(|(k, s)| (*k, s.to_string())).collect()
}

#[test]
#[ignore]
fn rust_and_julia_links_agree() {
    let base0: u16 = std::env::var("R3_BASE_PORT").ok().and_then(|s| s.parse().ok()).unwrap_or(48200);
    let scenarios = vec![
        Scenario { name: "join-order", host: env(&[("CAR", "0")]), probe: false, guests: vec![env(&[("ID", "2"), ("CAR", "1")]), env(&[("ID", "2"), ("CAR", "2")]), env(&[("ID", "5"), ("CAR", "3")])] },
        Scenario { name: "version", host: env(&[("SGW_BUILD", "abc123"), ("CAR", "0")]), probe: false, guests: vec![env(&[("SGW_BUILD", "zzz9"), ("ID", "2")]), env(&[("SGW_BUILD", "abc123"), ("ID", "3"), ("CAR", "1")]), env(&[("ID", "4")])] },
        Scenario { name: "password", host: env(&[("JM_NET_PASSWORD", "secret"), ("CAR", "0")]), probe: false, guests: vec![env(&[("ID", "2")]), env(&[("JM_NET_PASSWORD", "wrong"), ("ID", "3")]), env(&[("JM_NET_PASSWORD", "secret"), ("ID", "4"), ("CAR", "2")])] },
        Scenario { name: "open-host-guest-password", host: env(&[("CAR", "0")]), probe: false, guests: vec![env(&[("JM_NET_PASSWORD", "x"), ("ID", "2")])] },
        Scenario { name: "guest-password-host-different", host: env(&[("JM_NET_PASSWORD", "secret")]), probe: false, guests: vec![env(&[("JM_NET_PASSWORD", "other")])] },
        Scenario { name: "assign-off", host: env(&[("JM_NET_ASSIGN", "0")]), probe: false, guests: vec![env(&[("JM_NET_ASSIGN", "0"), ("ID", "2")]), env(&[("JM_NET_ASSIGN", "0"), ("ID", "3")])] },
        Scenario { name: "raw-probe", host: env(&[("SGW_BUILD", "abc123")]), probe: true, guests: vec![] },
        Scenario { name: "raw-probe-password", host: env(&[("SGW_BUILD", "abc123"), ("JM_NET_PASSWORD", "secret")]), probe: true, guests: vec![] },
    ];
    let combos: Vec<(&str, bool, fn(usize) -> bool)> = vec![
        ("julia-host/julia-racers", true, |_| true),
        ("julia-host/rust-racers", true, |_| false),
        ("rust-host/julia-racers", false, |_| true),
        ("rust-host/rust-racers", false, |_| false),
        ("julia-host/mixed-racers", true, |i| i % 2 == 1),
        ("rust-host/mixed-racers", false, |i| i % 2 == 0),
    ];
    let mut bad = 0;
    for (si, sc) in scenarios.iter().enumerate() {
        let results: Vec<String> = std::thread::scope(|s| {
            let hs: Vec<_> = combos.iter().enumerate().map(|(ci, (_, hj, gj))| {
                let base = base0 + (ci as u16) * 12;
                s.spawn(move || run_combo(sc, base, *hj, gj))
            }).collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        println!("--- scenario {} (#{si}): reference output\n{}", sc.name, results[0]);
        for (ci, r) in results.iter().enumerate().skip(1) {
            if *r == results[0] {
                println!("scenario {}: {} SAME as reference", sc.name, combos[ci].0);
            } else {
                bad += 1;
                println!("scenario {}: {} DIFFERS\n{r}", sc.name, combos[ci].0);
            }
        }
    }
    assert_eq!(bad, 0, "{bad} pairing(s) differ from the reference");
}
