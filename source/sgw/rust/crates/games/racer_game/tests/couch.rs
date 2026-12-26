// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())) }

fn racer(data: &std::path::Path, tmp: &std::path::Path, seat: usize, net: [&str; 2], name: &str) -> std::process::Child {
    Command::new(env!("CARGO_BIN_EXE_racer"))
        .args(["--smoke", "--drive", "auto", "--track", "watglen", "--laps", "1", "--ai", "1", "--monitor", &seat.to_string(), "--name", name])
        .args(net).arg("--data").arg(data).arg("--seat-dir").arg(tmp.join(format!("seat{seat}")))
        .env_clear().env("PATH", std::env::var("PATH").unwrap_or_default()).env("SGW_OFF", "1")
        .env("RACER_GAME_DIR", tmp.join("game")).env("RACER_CAL_DIR", tmp.join("cal")).env("JM_NET_PASSWORD", "couch-test")
        .stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("racer")
}

#[test]
fn a_host_and_a_joiner_on_loopback_connect_and_finish() {
    let data = std::env::var("RACER_DATA").map(PathBuf::from).unwrap_or_else(|_| home().join("sgw/SAT/jrpkg/data/gamedata"));
    if !data.exists() { eprintln!("couch proof SKIPPED: no game data root (RACER_DATA)"); return; }
    let tmp = std::env::temp_dir().join(format!("racer_couch_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    let port = { let s = std::net::UdpSocket::bind("127.0.0.1:0").unwrap(); s.local_addr().unwrap().port() }.saturating_sub(16).max(20000);
    let host = racer(&data, &tmp, 0, ["--host", &port.to_string()], "Ann");
    let join = racer(&data, &tmp, 1, ["--join", &format!("127.0.0.1:{port}")], "Bob");
    let (h, j) = (host.wait_with_output().unwrap(), join.wait_with_output().unwrap());
    for (who, o) in [("host", &h), ("joiner", &j)] {
        let (so, se) = (String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
        assert!(o.status.success() && so.contains("smoke ok"), "{who}: {so}\n{se}");
        let peers: usize = so.lines().find_map(|l| l.strip_prefix("net peers ")).and_then(|n| n.trim().parse().ok()).unwrap_or(0);
        assert!(peers >= 1, "{who} heard from the other car: {so}");
    }
    let hs = String::from_utf8_lossy(&h.stdout);
    let js = String::from_utf8_lossy(&j.stdout);
    assert!(hs.contains("HOSTING on udp/") && js.contains("JOINING 127.0.0.1:"), "roles: {hs} / {js}");
    assert!(js.contains("the host gives us car id 2"), "the joiner was admitted by the host: {js}");
    let _ = std::fs::remove_dir_all(&tmp);
}
