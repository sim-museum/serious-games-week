// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let get = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned();
    let (Some(tr), Some(out), Some(track)) = (get("--trace"), get("--out"), get("--track")) else { eprintln!("racer_session_pack --trace <t> (--tab <ground.tab> | --glue <track.glue>) --out <dir> --track <name> [--frames n]"); std::process::exit(2) };
    let (tab, glue) = (get("--tab"), get("--glue"));
    if tab.is_none() && glue.is_none() { eprintln!("--tab or --glue needed"); std::process::exit(2) }
    let n = get("--frames").and_then(|s| s.parse().ok()).unwrap_or(16);
    match racer_session::startpack::make(std::path::Path::new(&tr), tab.as_deref().map(std::path::Path::new), glue.as_deref().map(std::path::Path::new), std::path::Path::new(&out), &track, n) {
        Ok(()) => eprintln!("pack for {track} written to {out}"),
        Err(e) => { eprintln!("{e}"); std::process::exit(1) }
    }
}
