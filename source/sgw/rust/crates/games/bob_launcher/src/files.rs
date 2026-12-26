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

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bobl_files_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn the_save_list_has_both_sides_from_a_scratch_folder() {
        let x = scratch("saves");
        let player = x.join("player");
        std::fs::create_dir_all(player.join("SAVEGAME")).unwrap();
        for n in ["Auto Save.BSR", "Kenley.bsr", "Adler.BSL", "notes.txt", "x.bsr.bak"] {
            std::fs::write(player.join("SAVEGAME").join(n), "s").unwrap();
        }
        let old = x.join("c/Program Files/Rowan Software/Battle Of Britain/savegame");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("auto save.bsr"), "old").unwrap();
        std::fs::write(old.join("Old Game.BSL"), "old").unwrap();
        let (p, c) = (player.to_string_lossy().to_string(), x.join("c").to_string_lossy().to_string());
        let get = move |k: &str| match k {
            "BOB_PLAYER_DIR" => Some(p.clone()),
            "BOB_DRIVE_C" => Some(c.clone()),
            _ => None,
        };
        let s = saves(&get);
        let mut names: Vec<(&str, bool)> = s.iter().map(|f| (f.name.as_str(), f.luftwaffe)).collect();
        names.sort();
        assert_eq!(names, [("Adler.BSL", true), ("Auto Save.BSR", false), ("Kenley.bsr", false), ("Old Game.BSL", true)]);
        assert_eq!(s.iter().find(|f| f.name == "Auto Save.BSR").unwrap().path, player.join("SAVEGAME/Auto Save.BSR"), "the new folder wins");
        assert_eq!(s.iter().find(|f| f.name == "Old Game.BSL").unwrap().side_name(), "Luftwaffe");
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn replays_are_the_acmi_files_and_the_viewer_is_found_or_not() {
        let x = scratch("rep");
        let player = x.join("player");
        std::fs::create_dir_all(player.join("VIDEOS")).unwrap();
        for n in ["flight-1.acmi", "flight-1.dat", "b.ACMI"] {
            std::fs::write(player.join("VIDEOS").join(n), "r").unwrap();
        }
        let p = player.to_string_lossy().to_string();
        let get = move |k: &str| (k == "BOB_PLAYER_DIR").then(|| p.clone());
        let mut r: Vec<String> = replays(&get).into_iter().map(|(n, _)| n).collect();
        r.sort();
        assert_eq!(r, ["b.ACMI", "flight-1.acmi"]);
        assert_eq!(replay_viewer(&|_| None), None);
        let v = x.join("viewer");
        std::fs::write(&v, "").unwrap();
        let vs = v.to_string_lossy().to_string();
        assert_eq!(replay_viewer(&move |k| (k == "BOB_REPLAY_VIEWER").then(|| vs.clone())), Some(v));
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_viewer_is_the_games_own_replaylab_live_in_the_image() {
        let x = scratch("bundled");
        let ad = x.join("SUN/bob.AppDir");
        std::fs::create_dir_all(ad.join("usr/bin")).unwrap();
        std::fs::create_dir_all(ad.join("usr/lib")).unwrap();
        std::fs::write(ad.join("AppRun"), "").unwrap();
        std::fs::write(ad.join("usr/bin/replaylab-live"), "").unwrap();
        let root = x.to_string_lossy().to_string();
        let home = x.join("home");
        std::fs::create_dir_all(home.join("replaylab/.venv/bin")).unwrap();
        std::fs::write(home.join("replaylab/.venv/bin/replaylab"), "").unwrap();
        let hs = home.to_string_lossy().to_string();
        let get = move |k: &str| match k { "SGW_ROOT" => Some(root.clone()), "HOME" => Some(hs.clone()), _ => None };
        let v = replay_viewer(&get).unwrap();
        assert_eq!(v, ad.join("usr/bin/replaylab-live"));
        let (args, env) = viewer_command(&v, Path::new("/r/flight-1.acmi"), &get);
        assert_eq!(args, ["/r/flight-1.acmi"]);
        assert_eq!(env, vec![("LD_LIBRARY_PATH".to_string(), ad.join("usr/lib").display().to_string())]);
        let hs2 = home.to_string_lossy().to_string();
        assert_eq!(replay_viewer(&move |k| (k == "HOME").then(|| hs2.clone())), None);
        assert_eq!(viewer_command(Path::new("/usr/bin/replaylab"), Path::new("/r/a.acmi"), &|_| None).0, ["view", "/r/a.acmi"]);
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_kept_flights_are_listed_both_ways_and_their_room_counted() {
        let x = scratch("kept");
        let player = x.join("player");
        std::fs::create_dir_all(player.join("VIDEOS")).unwrap();
        std::fs::write(player.join("VIDEOS/2026-12-11 1549 Campaign 10 Jul Hurricane.cam"), vec![0u8; 3000]).unwrap();
        std::fs::write(player.join("VIDEOS/2026-12-11 1549 Campaign 10 Jul Hurricane.acmi"), vec![0u8; 1000]).unwrap();
        std::fs::write(player.join("VIDEOS/replay.dat"), vec![0u8; 500]).unwrap();
        let p = player.to_string_lossy().to_string();
        let get = move |k: &str| (k == "BOB_PLAYER_DIR").then(|| p.clone());
        assert_eq!(replays(&get).into_iter().map(|(n, _)| n).collect::<Vec<_>>(), ["2026-12-11 1549 Campaign 10 Jul Hurricane.acmi"]);
        assert_eq!(game_replays(&get).into_iter().map(|(n, _)| n).collect::<Vec<_>>(), ["2026-12-11 1549 Campaign 10 Jul Hurricane.cam"]);
        assert_eq!(recordings_room(&get), (player.join("VIDEOS"), 2, 4500));
        let _ = std::fs::remove_dir_all(&x);
    }

    #[test]
    fn the_games_own_replays_are_the_cam_files() {
        let x = scratch("cam");
        let player = x.join("player");
        std::fs::create_dir_all(player.join("VIDEOS")).unwrap();
        for n in ["Raid.cam", "replay.dat", "Raid.acmi"] {
            std::fs::write(player.join("VIDEOS").join(n), "r").unwrap();
        }
        let p = player.to_string_lossy().to_string();
        let get = move |k: &str| (k == "BOB_PLAYER_DIR").then(|| p.clone());
        let r: Vec<String> = game_replays(&get).into_iter().map(|(n, _)| n).collect();
        assert_eq!(r, ["Raid.cam"]);
        let _ = std::fs::remove_dir_all(&x);
    }
}
