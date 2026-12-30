// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::sgw::{convert_file, Format};
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let force = args.iter().any(|a| a == "--force");
    let rest: Vec<&String> = args.iter().filter(|a| *a != "--force").collect();
    let usage = "usage: sgw_convert INPUT OUTPUT [--force]  |  sgw_convert INPUT --to sgw|bdl|pbn [--force]";
    let (input, output) = match rest.as_slice() {
        [i, flag, f] if flag.as_str() == "--to" => match Format::of_name(f) {
            Some(fmt) => (PathBuf::from(i), PathBuf::from(i).with_extension(fmt.ext())),
            None => {
                eprintln!("unknown format {f}\n{usage}");
                std::process::exit(2);
            }
        },
        [i, o] => (PathBuf::from(i), PathBuf::from(o)),
        _ => {
            eprintln!("{usage}");
            std::process::exit(2);
        }
    };
    match convert_file(&input, &output, force) {
        Ok(n) => println!("{} -> {}: {n} board{}", input.display(), output.display(), if n == 1 { "" } else { "s" }),
        Err(e) => {
            eprintln!("sgw_convert: {e}");
            std::process::exit(1);
        }
    }
}
