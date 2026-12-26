// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::process::Command;

#[test]
fn help_prints_the_options_and_exits() {
    for flag in ["--help", "-h"] {
        let out = Command::new(env!("CARGO_BIN_EXE_racer"))
            .arg(flag)
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("DISPLAY")
            .env("RACER_DATA", "/nonexistent")
            .env("SIM_RACING_DIR", std::env::temp_dir().join("racer_help_test"))
            .output()
            .expect("run racer");
        assert!(out.status.success(), "{flag}: exit {:?}", out.status.code());
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains("Sim Racing: racer [options]"), "{flag}: {text}");
        assert!(text.contains("--track") && text.contains("--help"), "{flag}: {text}");
    }
}

#[test]
fn an_unknown_option_is_refused() {
    let out = Command::new(env!("CARGO_BIN_EXE_racer"))
        .args(["--track", "monza", "--bogus-option"])
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .env("RACER_DATA", "/nonexistent")
        .env("SIM_RACING_DIR", std::env::temp_dir().join("racer_help_test"))
        .output()
        .expect("run racer");
    assert_eq!(out.status.code(), Some(2));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("unknown option --bogus-option") && err.contains("Sim Racing: racer [options]"), "{err}");
}

#[test]
fn show_fps_is_a_known_option() {
    let out = Command::new(env!("CARGO_BIN_EXE_racer")).arg("--help").output().expect("run racer");
    assert!(String::from_utf8_lossy(&out.stdout).contains("--show-fps"));
    let src = include_str!("../src/main.rs");
    let flags = &src[src.find("const FLAGS").expect("the FLAGS list")..];
    assert!(flags[..flags.find("];").unwrap()].contains("\"--show-fps\""), "listed among the FLAGS");
}

#[test]
fn the_launchers_options_are_all_known() {
    let src = include_str!("../../racer_launcher/src/launch.rs");
    let known = include_str!("../src/main.rs");
    let mut missing = vec![];
    for (i, _) in src.match_indices("\"--") {
        let rest = &src[i + 1..];
        let end = rest.find('"').unwrap_or(0);
        let opt = &rest[..end];
        if opt.len() > 2 && opt.chars().skip(2).all(|c| c.is_ascii_alphanumeric() || c == '-') && !known.contains(&format!("\"{opt}\"")) {
            missing.push(opt.to_string());
        }
    }
    missing.sort();
    missing.dedup();
    assert!(missing.is_empty(), "launcher options the game does not list: {missing:?}");
}

#[test]
fn msaa_is_known_and_a_bad_count_is_refused() {
    let out = Command::new(env!("CARGO_BIN_EXE_racer")).arg("--help").output().expect("run racer");
    assert!(String::from_utf8_lossy(&out.stdout).contains("--msaa 8|4|2|0"));
    let out = Command::new(env!("CARGO_BIN_EXE_racer"))
        .args(["--track", "monza", "--msaa", "3"])
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .env("RACER_DATA", "/nonexistent")
        .env("SIM_RACING_DIR", std::env::temp_dir().join("racer_help_test"))
        .output()
        .expect("run racer");
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("--msaa 3: 8, 4, 2 or 0"), "{err}");
}

#[test]
fn the_help_says_modern_tyres_are_the_default() {
    let out = Command::new(env!("CARGO_BIN_EXE_racer"))
        .arg("--help")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("DISPLAY")
        .env("RACER_DATA", "/nonexistent")
        .env("SIM_RACING_DIR", std::env::temp_dir().join("racer_help_test"))
        .output()
        .expect("run racer");
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().find(|l| l.contains("--tyre")).unwrap_or_else(|| panic!("no --tyre line: {text}"));
    assert!(line.contains("modern (the default") && line.contains("period") && !line.contains("period (period accurate, the default"), "{line}");
    assert_eq!(racer_session::opts::radial55_from_tyre(None), Ok(true));
    assert_eq!(racer_session::opts::radial55_from_tyre(Some("period")), Ok(false));
}
