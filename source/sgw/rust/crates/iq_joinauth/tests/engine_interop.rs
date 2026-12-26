// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

fn probe() -> Option<String> {
    std::env::var("BOB_JOINAUTH_PROBE").ok().filter(|p| std::path::Path::new(p).is_file())
}

#[test]
fn the_engine_answers_this_crates_challenge() {
    let Some(p) = probe() else { eprintln!("SKIP: BOB_JOINAUTH_PROBE not set"); return };
    let mut g = iq_joinauth::Gate::new("bob", " spitfire ");
    let ch = g.hello("c1", "10.0.0.2:5000").unwrap();
    let out = Command::new(&p).args(["answer", &ch]).env("BOB_NET_PASSWORD", "spitfire").output().unwrap();
    let ans = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(ans, iq_joinauth::answer("bob", "spitfire", &ch).unwrap());
    assert_eq!(g.check("c1", "10.0.0.2:5000", &ans), Ok(()));
    let ch = g.hello("c2", "10.0.0.3:5000").unwrap();
    let out = Command::new(&p).args(["answer", &ch]).env("BOB_NET_PASSWORD", "hurricane").output().unwrap();
    assert_eq!(g.check("c2", "10.0.0.3:5000", String::from_utf8_lossy(&out.stdout).trim()), Err(iq_joinauth::WRONG.into()));
}

#[test]
fn this_crate_answers_the_engines_challenge() {
    let Some(p) = probe() else { eprintln!("SKIP: BOB_JOINAUTH_PROBE not set"); return };
    let mut c = Command::new(&p).arg("host").env("BOB_NET_PASSWORD", "spitfire").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut out = BufReader::new(c.stdout.take().unwrap());
    let mut inp = c.stdin.take().unwrap();
    let mut line = String::new();
    out.read_line(&mut line).unwrap();
    writeln!(inp, "{}", iq_joinauth::answer("bob", "hurricane", line.trim()).unwrap()).unwrap();
    let mut r = String::new();
    out.read_line(&mut r).unwrap();
    assert_eq!(r.trim(), format!("refused: {}", iq_joinauth::WRONG));
    let mut next = String::new();
    out.read_line(&mut next).unwrap();
    assert!(next.starts_with("WAIT Too many wrong passwords"), "{next}");
    drop(inp);
    let _ = c.wait();
    let mut c = Command::new(&p).arg("host").env("BOB_NET_PASSWORD", " spitfire").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut out = BufReader::new(c.stdout.take().unwrap());
    let mut inp = c.stdin.take().unwrap();
    let mut line = String::new();
    out.read_line(&mut line).unwrap();
    writeln!(inp, "{}", iq_joinauth::answer("bob", "spitfire", line.trim()).unwrap()).unwrap();
    let mut r = String::new();
    out.read_line(&mut r).unwrap();
    assert_eq!(r.trim(), "ok");
    drop(inp);
    let _ = c.wait();
}
