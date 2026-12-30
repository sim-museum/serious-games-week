// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_view::view::{self, Config};
use std::path::PathBuf;

fn arg(args: &[String], k: &str) -> Option<String> {
    args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = arg(&args, "--data").or_else(|| std::env::var("RACER_DATA").ok());
    let Some(data) = data else { eprintln!("racer_view: give the game data root with --data <dir> or RACER_DATA"); std::process::exit(2) };
    let Some(trace) = arg(&args, "--trace") else { eprintln!("racer_view: --trace <tick trace file> is required"); std::process::exit(2) };
    let size = arg(&args, "--size").and_then(|s| { let (w, h) = s.split_once('x')?; Some((w.parse().ok()?, h.parse().ok()?)) }).unwrap_or((view::VIEW_W, view::VIEW_H));
    let shots = match arg(&args, "--shots").map(|s| view::parse_shots(&s)).transpose() { Ok(s) => s.unwrap_or_default(), Err(e) => { eprintln!("racer_view: {e}"); std::process::exit(2) } };
    let cfg = Config {
        data_root: PathBuf::from(data), track: arg(&args, "--track").unwrap_or_else(|| "monza".into()), trace: PathBuf::from(trace), shots,
        out_dir: PathBuf::from(arg(&args, "--out").unwrap_or_else(|| ".".into())), size, objects: !args.iter().any(|a| a == "--no-objects"), fullscreen: false, monitor: None,
        live: args.iter().any(|a| a == "--live"), start: arg(&args, "--start").and_then(|s| s.parse().ok()).unwrap_or(0.0),
        car: arg(&args, "--car").unwrap_or_else(|| "Lotus".into()), nai: arg(&args, "--ai").and_then(|s| s.parse().ok()).unwrap_or(6), hud_smoke: args.iter().any(|a| a == "--hud-smoke"), no_interp: args.iter().any(|a| a == "--no-interp"), cull: !args.iter().any(|a| a == "--no-cull"), show_fps: false, mirror_detail: Default::default(), head: racer_view::headtrack::HeadCfg::from_args(&args),
        label: arg(&args, "--label").unwrap_or_default(), colour: arg(&args, "--colour").and_then(|k| iq_sgwplay::seats::colour_rgb(&k)), msaa: arg(&args, "--msaa").map_or(racer_view::gfx::DEFAULT_MSAA, |v| racer_view::gfx::parse_msaa(&v).unwrap_or_else(|| { eprintln!("racer_view: --msaa {v}: 8, 4, 2 or 0"); std::process::exit(2) })),
    };
    match view::load(cfg) {
        Ok(l) => view::run(l),
        Err(e) => { eprintln!("racer_view: {e}"); std::process::exit(1) }
    }
}
