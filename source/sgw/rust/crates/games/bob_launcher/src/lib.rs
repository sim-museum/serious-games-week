// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod aids;
pub mod app;
pub mod controls;
pub mod data;
pub mod env;
pub mod files;
pub mod help;
pub mod joinwait;
pub mod labwin;
pub mod model;
pub mod padlayer;
pub mod room;
pub mod roomnet;
pub mod settings;
pub mod shot;

pub use app::{run, run_direct};

pub fn route(args: &[String], get: &dyn Fn(&str) -> Option<String>) -> (bool, Vec<String>) {
    let set = |k: &str| get(k).is_some_and(|v| !v.is_empty());
    let direct_flag = args.first().is_some_and(|a| a == "--direct");
    let rest: Vec<String> = if direct_flag { args[1..].to_vec() } else { args.to_vec() };
    let show = !direct_flag
        && rest.is_empty()
        && !set("SGW_BOB_DIRECT")
        && get("SGW_BOB_DRYRUN").as_deref() != Some("1")
        && get("BOB_LAUNCHER").as_deref() != Some("0")
        && !set("SGW_CHILD")
        && (cfg!(any(windows, target_os = "macos")) || set("DISPLAY") || set("WAYLAND_DISPLAY") || set("BOB_LAUNCHER_SHOT"));
    (show, rest)
}

