// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

const WINDOWS: &[(&str, &str)] = &[
    ("Menu", "sgw/src/week.rs"),
    ("MainWindow@poker_ui", "games/poker_ui/src/lib.rs"),
    ("MainWindow@go_ui", "games/go_ui/src/lib.rs"),
    ("MainWindow@kramnik_ui", "games/kramnik_ui/src/lib.rs"),
    ("AcademyWindow", "games/kramnik_ui/src/dialogs.rs"),
    ("PostGameWindow", "games/kramnik_ui/src/dialogs.rs"),
    ("RatingWindow", "games/kramnik_ui/src/dialogs.rs"),
    ("TourneyWindow", "games/kramnik_ui/src/lib.rs"),
    ("GameViewerWindow", "games/kramnik_ui/src/viewer.rs"),
    ("LauncherWindow", "games/bob_launcher/src/app.rs"),
    ("ScreenWindow", "games/bob_screens/src/app.rs"),
    ("Launcher", "games/racer_launcher/src/ui.rs"),
    ("DashWindow", "games/racer_launcher/src/dash_ui.rs"),
    ("AnalogTableWindow", "iq_ui/src/analog_ui.rs"),
];

const DEMOS: &[&str] = &["AidsDemo", "FileBrowserDemo", "ZoomDemo", "HelpDemo", "PadDialogSample", "WindowKeysDemo"];

const SMALL: &[(&str, usize)] = &[
    ("iq_ui/ui/lobby.slint", 2),
    ("games/kramnik_ui/ui/analysis.slint", 1),
    ("games/poker_ui/ui/aids.slint", 5),
    ("games/poker_ui/ui/main.slint", 1),
    ("games/go_ui/ui/main.slint", 1),
];

const HOOKS: &[&str] = &["TextZoom", "textzoom", "secondary_key", "on_size_key", "size_keys", "on_text_size"];

fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn slint_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        if p.is_dir() {
            if !["target", ".git", "node_modules"].contains(&name.as_str()) {
                slint_files(&p, out);
            }
        } else if name.ends_with(".slint") {
            out.push(p);
        }
    }
}

fn fixed_fonts(text: &str) -> Vec<f32> {
    let mut v = vec![];
    for (i, _) in text.match_indices("font-size") {
        let rest = &text[i + "font-size".len()..];
        let Some(rest) = rest.trim_start().strip_prefix(':') else { continue };
        let val = rest.split(';').next().unwrap_or("").trim();
        if let Some(n) = val.strip_suffix("px") {
            if let Ok(x) = n.trim().parse::<f32>() {
                v.push(x);
            }
        }
    }
    v
}

fn windows(text: &str) -> Vec<String> {
    let mut v = vec![];
    for line in text.lines() {
        let t = line.trim();
        if let Some(r) = t.strip_prefix("export component ") {
            let mut w = r.split_whitespace();
            if let (Some(name), Some("inherits"), Some(base)) = (w.next(), w.next(), w.next()) {
                if base.trim_end_matches('{') == "Window" {
                    v.push(name.to_string());
                }
            }
        }
    }
    v
}

#[test]
fn every_window_has_a_text_size_and_no_new_small_fixed_fonts() {
    let root = crates_dir();
    let mut files = vec![];
    slint_files(&root, &mut files);
    assert!(files.len() > 20, "found only {} .slint files under {}", files.len(), root.display());
    let mut fails = vec![];
    for f in &files {
        let rel = f.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        let text = std::fs::read_to_string(f).unwrap();
        let fixed = fixed_fonts(&text);
        if let Some(x) = fixed.iter().find(|x| **x < 10.0) {
            fails.push(format!("{rel}: a fixed font of {x} px (the floor is 10 px; use a size the window's text size scales)"));
        }
        let small = fixed.iter().filter(|x| **x < 12.0).count();
        let allowed = SMALL.iter().find(|(p, _)| *p == rel).map(|(_, n)| *n).unwrap_or(0);
        if small > allowed {
            fails.push(format!("{rel}: {small} fixed fonts under 12 px, {allowed} allowed"));
        }
        let crate_dir = rel.split("/ui/").next().unwrap_or("").rsplit('/').next().unwrap_or("").to_string();
        for w in windows(&text) {
            if DEMOS.contains(&w.as_str()) {
                continue;
            }
            let keyed = format!("{w}@{crate_dir}");
            let Some((_, src)) = WINDOWS.iter().find(|(n, _)| *n == keyed || *n == w) else {
                fails.push(format!("{rel}: window {w} is not in WINDOWS (give it a text size and list it)"));
                continue;
            };
            let code = std::fs::read_to_string(root.join(src)).unwrap_or_default();
            if !code.contains(&format!("{w}::new")) {
                fails.push(format!("{src} does not make {w}"));
            }
            if !HOOKS.iter().any(|h| code.contains(h)) {
                fails.push(format!("{src}: {w} has no text size ({HOOKS:?})"));
            }
        }
    }
    for (p, n) in SMALL {
        let text = std::fs::read_to_string(root.join(p)).unwrap_or_default();
        let small = fixed_fonts(&text).iter().filter(|x| **x < 12.0).count();
        if small < *n {
            fails.push(format!("{p}: only {small} fixed fonts under 12 px now: lower SMALL to {small}"));
        }
    }
    assert!(fails.is_empty(), "text size lint:\n  {}", fails.join("\n  "));
}

#[test]
fn the_lint_reads_fonts_and_windows() {
    let t = "export component A inherits Window {\n Text { font-size: 11px; }\n Text { font-size: 13px * root.f; }\n Text { font-size:9px; }\n}\nexport component B inherits Rectangle {}";
    assert_eq!(fixed_fonts(t), vec![11.0, 9.0]);
    assert_eq!(windows(t), vec!["A".to_string()]);
}
