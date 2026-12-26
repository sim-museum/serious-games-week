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

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |k| pairs.iter().find(|(a, _)| *a == k).map(|(_, v)| v.to_string())
    }

    #[test]
    fn the_launcher_opens_first_unless_a_skip_is_asked_for() {
        let screen: &[(&str, &str)] = &[("DISPLAY", ":0")];
        assert_eq!(route(&[], &env(screen)), (true, vec![]));
        assert_eq!(route(&["--direct".into(), "-x".into()], &env(screen)), (false, vec!["-x".to_string()]));
        assert!(!route(&["-x".into()], &env(screen)).0, "engine arguments go straight to the engine");
        assert!(!route(&[], &env(&[("DISPLAY", ":0"), ("SGW_BOB_DIRECT", "1")])).0);
        assert!(!route(&[], &env(&[("DISPLAY", ":0"), ("SGW_BOB_DRYRUN", "1")])).0);
        assert!(!route(&[], &env(&[("DISPLAY", ":0"), ("BOB_LAUNCHER", "0")])).0);
        assert!(!route(&[], &env(&[("DISPLAY", ":0"), ("SGW_CHILD", "1")])).0, "a guest copy is started straight");
        assert!(!route(&[], &env(&[])).0, "no display: nothing to show");
        assert!(route(&[], &env(&[("WAYLAND_DISPLAY", "wayland-0")])).0);
    }

    #[test]
    fn windows_opens_the_launcher_without_a_display_variable() {
        assert_eq!(route(&[], &env(&[])).0, cfg!(windows), "Windows: the launcher; elsewhere no display means nothing to show");
    }
}
