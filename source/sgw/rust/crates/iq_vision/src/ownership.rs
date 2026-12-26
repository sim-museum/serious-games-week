// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const HEAD_TRACKER_MESSAGE: &str = "The head tracker is using the camera: turn the head tracker off to use the table camera, or connect a second camera";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ownership {
    Free,
    HeadTracker,
    OtherProgram { pid: u32, name: String },
}

pub fn default_head_tracker_home() -> Option<PathBuf> {
    head_tracker_home_with(&|k| std::env::var(k).ok())
}

pub fn head_tracker_home_with(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let base = match env("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        Some(x) => PathBuf::from(x),
        None => PathBuf::from(env("HOME").filter(|v| !v.is_empty())?).join(".local/share"),
    };
    Some(base.join("sgw").join("headtracker"))
}

fn kind_uses_camera(kind: &str) -> bool {
    matches!(kind.trim(), "webcam" | "ir-clip")
}

fn recorded_pids(home: &Path) -> Vec<u32> {
    fs::read_to_string(home.join("pids"))
        .map(|s| s.lines().filter_map(|l| l.split_once(' ')?.1.trim().parse().ok()).collect())
        .unwrap_or_default()
}

fn alive(proc_root: &Path, pid: u32) -> bool {
    proc_root.join(pid.to_string()).is_dir()
}

fn parent(proc_root: &Path, pid: u32) -> Option<u32> {
    let s = fs::read_to_string(proc_root.join(pid.to_string()).join("stat")).ok()?;
    let after = &s[s.rfind(')')? + 1..];
    after.split_whitespace().nth(1)?.parse().ok()
}

fn name(proc_root: &Path, pid: u32) -> String {
    fs::read_to_string(proc_root.join(pid.to_string()).join("comm")).map(|s| s.trim().to_string()).unwrap_or_else(|_| format!("process {pid}"))
}

pub fn holders(device: &Path, proc_root: &Path) -> Vec<u32> {
    let want = fs::canonicalize(device).unwrap_or_else(|_| device.to_path_buf());
    let mut out = Vec::new();
    let Ok(rd) = fs::read_dir(proc_root) else { return out };
    for e in rd.flatten() {
        let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
        let Ok(fds) = fs::read_dir(e.path().join("fd")) else { continue };
        if fds.flatten().any(|fd| fs::read_link(fd.path()).is_ok_and(|t| t == want || t == device)) {
            out.push(pid);
        }
    }
    out.sort();
    out
}

fn descends_from(proc_root: &Path, mut pid: u32, roots: &HashSet<u32>) -> bool {
    for _ in 0..64 {
        if roots.contains(&pid) {
            return true;
        }
        match parent(proc_root, pid) {
            Some(p) if p > 1 && p != pid => pid = p,
            _ => return false,
        }
    }
    false
}

pub fn check(device: &Path, proc_root: &Path, head_tracker_home: Option<&Path>) -> Ownership {
    let tracker: HashSet<u32> = head_tracker_home
        .map(recorded_pids)
        .unwrap_or_default()
        .into_iter()
        .filter(|&p| alive(proc_root, p))
        .collect();
    let tracker_kind_camera = head_tracker_home
        .and_then(|h| fs::read_to_string(h.join("kind")).ok())
        .is_some_and(|k| kind_uses_camera(&k));
    let hs = holders(device, proc_root);
    if hs.iter().any(|&p| descends_from(proc_root, p, &tracker)) {
        return Ownership::HeadTracker;
    }
    if let Some(&p) = hs.first() {
        return Ownership::OtherProgram { pid: p, name: name(proc_root, p) };
    }
    if tracker_kind_camera && !tracker.is_empty() {
        let any_video = fs::read_dir(proc_root)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
            .filter(|&p| descends_from(proc_root, p, &tracker))
            .any(|p| {
                fs::read_dir(proc_root.join(p.to_string()).join("fd")).into_iter().flatten().flatten().any(|fd| {
                    fs::read_link(fd.path()).is_ok_and(|t| t.to_string_lossy().starts_with("/dev/video"))
                })
            });
        if !any_video {
            return Ownership::HeadTracker;
        }
    }
    Ownership::Free
}
