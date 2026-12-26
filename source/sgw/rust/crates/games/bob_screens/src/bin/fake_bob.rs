// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use bob_screens::fake_bob::FakeBob;
use bob_screens::proto::{ToBob, SCREENS};

fn main() {
    let path = std::env::args().nth(1).or_else(|| std::env::var("BOB_SCREENS_SOCK").ok()).unwrap_or_default();
    if path.is_empty() {
        eprintln!("usage: fake_bob SOCK (or set BOB_SCREENS_SOCK)");
        std::process::exit(2);
    }
    let mut b = match FakeBob::connect(std::path::Path::new(&path), std::time::Duration::from_secs(10)) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("fake_bob: {path}: {e}");
            std::process::exit(1);
        }
    };
    b.timeout(std::time::Duration::from_secs(600));
    let screen = std::env::var("BOB_SCREENS_SCREEN").ok().and_then(|v| v.parse().ok());
    match b.hello(0, screen) {
        Some(ToBob::Hello { version, screens }) => println!("hello version={version} screens={screens:?}"),
        other => {
            eprintln!("fake_bob: no hello ({other:?})");
            std::process::exit(1);
        }
    }
    let mut ok = true;
    for n in SCREENS {
        let (id, r) = b.open_sample(n);
        let want = match n {
            "debrief" | "intercept" => "ok",
            "rafdirectives" | "lwdirectives" => "accept",
            _ => "continue",
        };
        match r {
            Some(ToBob::Result { id: rid, action, .. }) if rid == id && action == want => println!("{n} id={id} -> result {action}"),
            other => {
                println!("{n} id={id} -> UNEXPECTED {other:?}");
                ok = false;
            }
        }
    }
    std::process::exit(if ok { 0 } else { 1 });
}
