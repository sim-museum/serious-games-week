// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::textmode::TextMode;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;

fn usage_error(msg: &str) -> ! {
    eprintln!("usage: pokeriq_text [--god] [--tells] [--theoryOfMind] [--seed N] [--log-dir DIR]");
    eprintln!("pokeriq_text: error: {msg}");
    std::process::exit(2);
}

fn main() {
    let (mut god, mut tells, mut tom) = (false, false, false);
    let mut seed: Option<u128> = std::env::var("POKERIQ_SEED").ok().and_then(|s| s.trim().parse().ok());
    let mut dir: PathBuf = std::env::var("POKERIQ_LOG_DIR").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."));
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "-textmode" | "--textmode" => {}
            "-god" | "--god" => god = true,
            "-tells" | "--tells" => tells = true,
            "-theoryOfMind" | "--theoryOfMind" => tom = true,
            "--seed" => match args.next().and_then(|s| s.trim().parse().ok()) {
                Some(n) => seed = Some(n),
                None => usage_error("--seed needs a non-negative integer"),
            },
            "--log-dir" => match args.next() {
                Some(d) => dir = PathBuf::from(d),
                None => usage_error("--log-dir needs a directory"),
            },
            other => usage_error(&format!("unrecognized argument: {other}")),
        }
    }
    if tom && (god || tells) {
        usage_error("--theoryOfMind cannot be combined with --god or --tells");
    }
    let seed = seed.unwrap_or_else(|| {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1);
        t ^ ((std::process::id() as u128) << 64)
    });
    let _ = std::fs::create_dir_all(&dir);
    let stdin = std::io::stdin();
    let clear = std::io::stdout().is_terminal();
    let out = std::io::BufWriter::new(std::io::stdout());
    let mut game = TextMode::new(seed, god, tells, tom, stdin.lock(), out, &dir, clear);
    game.run();
    let _ = std::io::stdout().flush();
}
