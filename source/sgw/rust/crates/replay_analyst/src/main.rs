// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use replay_analyst::{analyze, cache, Options};
use std::path::PathBuf;

fn usage() -> ! {
    eprintln!("usage: replay-analyst FILE.facts.json [--out FILE.analysis.json] [--txt FILE.txt] [--force] [--keep-unsupported] [--print] [--no-cache]");
    std::process::exit(2)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut file: Option<PathBuf> = None;
    let (mut out, mut txt): (Option<PathBuf>, Option<PathBuf>) = (None, None);
    let (mut force, mut keep, mut print, mut no_cache) = (false, false, false, false);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" => out = Some(args.next().unwrap_or_else(|| usage()).into()),
            "--txt" => txt = Some(args.next().unwrap_or_else(|| usage()).into()),
            "--force" => force = true,
            "--keep-unsupported" => keep = true,
            "--print" => print = true,
            "--no-cache" => no_cache = true,
            s if s.starts_with("--") => usage(),
            s => file = Some(s.into()),
        }
    }
    let file = file.unwrap_or_else(|| usage());
    let fail = |m: String| -> ! {
        println!("ERROR {}", m.replace('\n', " "));
        std::process::exit(1)
    };
    let text = std::fs::read_to_string(&file).unwrap_or_else(|_| fail(format!("The facts file {} cannot be read.", file.display())));
    let options = Options {
        cache_base: (!no_cache).then(|| cache::base_for_facts(&file)),
        force,
        keep_unsupported: keep,
        ..Default::default()
    };
    println!("STATUS asking");
    let a = analyze(&text, &options).unwrap_or_else(|e| fail(e.to_string()));
    if a.cached {
        println!("STATUS cached");
    }
    let write = |p: &PathBuf, body: String| {
        if let Err(e) = std::fs::write(p, body) {
            fail(format!("{} cannot be written ({}).", p.display(), e.kind()));
        }
    };
    if let Some(p) = &out {
        write(p, serde_json::to_string_pretty(&a.doc).unwrap_or_default());
    }
    if let Some(p) = &txt {
        write(p, a.text());
    }
    if print {
        println!("{}", a.text());
    }
    match (&a.cache_path, &out) {
        (Some(p), _) => println!("RESULT {}", p.display()),
        (None, Some(p)) => println!("RESULT {}", p.display()),
        _ => println!("RESULT -"),
    }
}
