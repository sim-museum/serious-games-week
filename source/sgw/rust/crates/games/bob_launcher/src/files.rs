// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct SaveFile {
    pub name: String,
    pub path: PathBuf,
    pub luftwaffe: bool,
    pub modified: u64,
}

impl SaveFile {
    pub fn side_name(&self) -> &'static str {
        if self.luftwaffe { "Luftwaffe" } else { "RAF" }
    }
}

pub fn folders(get: &dyn Fn(&str) -> Option<String>, sub: &str) -> Vec<PathBuf> {
    let g = |k: &str| get(k).filter(|v| !v.is_empty());
    let mut v = vec![];
    let player = g("BOB_PLAYER_DIR").map(PathBuf::from).or_else(|| g("HOME").map(|h| Path::new(&h).join("sgw/Flight Sim/Battle of Britain")));
    if let Some(p) = player {
        v.push(p.join(sub));
    }
    if let Some(c) = bob::drive_c_for(get) {
        v.push(c.join("Program Files/Rowan Software/Battle Of Britain").join(sub));
    }
    v
}

fn files_in(dir: &Path, exts: &[&str]) -> Vec<(String, PathBuf, u64)> {
    let real = if dir.is_dir() { Some(dir.to_path_buf()) } else { dir.parent().and_then(|p| find_ci(p, dir.file_name()?.to_str()?)) };
    let Some(real) = real else { return vec![] };
    let mut out = vec![];
    if let Ok(rd) = std::fs::read_dir(&real) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            let low = name.to_lowercase();
            if !exts.iter().any(|x| low.ends_with(x)) || !e.path().is_file() {
                continue;
            }
            let m = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
            out.push((name, e.path(), m));
        }
    }
    out
}

fn find_ci(parent: &Path, name: &str) -> Option<PathBuf> {
    std::fs::read_dir(parent).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name) && e.path().is_dir()).map(|e| e.path())
}

pub fn saves(get: &dyn Fn(&str) -> Option<String>) -> Vec<SaveFile> {
    let mut out: Vec<SaveFile> = vec![];
    for dir in folders(get, "SAVEGAME") {
        for (name, path, modified) in files_in(&dir, &[".bsr", ".bsl"]) {
            if out.iter().any(|s| s.name.eq_ignore_ascii_case(&name)) {
                continue;
            }
            let luftwaffe = name.to_lowercase().ends_with(".bsl");
            out.push(SaveFile { name, path, luftwaffe, modified });
        }
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    out
}

pub fn replays(get: &dyn Fn(&str) -> Option<String>) -> Vec<(String, PathBuf)> {
    let mut all: Vec<(String, PathBuf, u64)> = vec![];
    for dir in folders(get, "VIDEOS") {
        for f in files_in(&dir, &[".acmi"]) {
            if !all.iter().any(|a| a.0.eq_ignore_ascii_case(&f.0)) {
                all.push(f);
            }
        }
    }
    all.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    all.into_iter().map(|(n, p, _)| (n, p)).collect()
}

pub fn game_replays(get: &dyn Fn(&str) -> Option<String>) -> Vec<(String, PathBuf)> {
    let mut all: Vec<(String, PathBuf, u64)> = vec![];
    for dir in folders(get, "VIDEOS") {
        for f in files_in(&dir, &[".cam"]) {
            if !all.iter().any(|a| a.0.eq_ignore_ascii_case(&f.0)) {
                all.push(f);
            }
        }
    }
    all.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    all.into_iter().map(|(n, p, _)| (n, p)).collect()
}

pub fn recordings_room(get: &dyn Fn(&str) -> Option<String>) -> (PathBuf, usize, u64) {
    let dir = folders(get, "VIDEOS").into_iter().next().unwrap_or_default();
    let mut n = 0;
    let mut bytes = 0;
    for (_, p, _) in files_in(&dir, &[".cam", ".acmi", ".dat"]) {
        let low = p.to_string_lossy().to_lowercase();
        if !low.ends_with(".dat") {
            n += 1;
        }
        bytes += std::fs::metadata(&p).map_or(0, |m| m.len());
    }
    (dir, n, bytes)
}

pub fn replay_viewer(get: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let g = |k: &str| get(k).filter(|v| !v.is_empty());
    if let Some(v) = g("BOB_REPLAY_VIEWER") {
        return Some(PathBuf::from(v)).filter(|p| p.is_file());
    }
    let launcher = bob::find_launcher(g("SGW_BOB_RUN").as_deref(), g("SGW_ROOT").as_deref(), None);
    let bundled = launcher.and_then(|l| l.parent().map(|d| d.join("usr/bin/replaylab-live"))).filter(|p| p.is_file());
    bundled.or_else(|| g("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join("replaylab")).find(|c| c.is_file())))
}

pub fn viewer_command(viewer: &Path, file: &Path, get: &dyn Fn(&str) -> Option<String>) -> (Vec<String>, Vec<(String, String)>) {
    let f = file.to_string_lossy().to_string();
    if viewer.file_name().is_some_and(|n| n == "replaylab-live") {
        let lib = viewer.parent().and_then(|b| b.parent()).map(|u| u.join("lib"));
        let env = match lib.filter(|l| l.is_dir()) {
            Some(l) => {
                let old = get("LD_LIBRARY_PATH").filter(|v| !v.is_empty());
                let v = match old { Some(o) => format!("{}:{o}", l.display()), None => l.display().to_string() };
                vec![("LD_LIBRARY_PATH".to_string(), v)]
            }
            None => vec![],
        };
        (vec![f], env)
    } else {
        (vec!["view".into(), f], vec![])
    }
}

