// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub type Env = BTreeMap<String, String>;

#[derive(Clone, Debug, PartialEq)]
pub struct RacerPaths {
    pub data: PathBuf,
    pub start: PathBuf,
    pub glue: PathBuf,
    pub ffb_table: PathBuf,
    pub build: PathBuf,
    pub cal: PathBuf,
}

fn get<'a>(env: &'a Env, k: &str) -> Option<&'a str> {
    env.get(k).map(|s| s.as_str()).filter(|s| !s.is_empty())
}

pub fn cal_dir(env: &Env) -> Option<PathBuf> {
    if let Some(d) = get(env, "RACER_GAME_DIR") {
        return Some(PathBuf::from(d));
    }
    if let Some(x) = get(env, "XDG_CONFIG_HOME") {
        return Some(Path::new(x).join("sgw/racer"));
    }
    get(env, "HOME").map(|h| Path::new(h).join(".config/sgw/racer"))
}

pub fn cal_for_racer(env: &Env, cal: &Path) -> PathBuf {
    if !cal.join("joystick.conf").is_file() {
        if let Some(r) = get(env, "SGW_ROOT") {
            let old = Path::new(r).join("SAT/jrpkg/juliaRacer/demo/native");
            if old.join("joystick.conf").is_file() {
                return old;
            }
        }
    }
    cal.to_path_buf()
}

pub fn sim_racing_dir(env: &Env) -> Option<PathBuf> {
    if let Some(d) = get(env, "SIM_RACING_DIR") {
        return Some(PathBuf::from(d));
    }
    let home = Path::new(get(env, "HOME")?).join("sgw");
    Some(home.join("Sim Racing"))
}

pub fn sim_racing_dir_proc() -> PathBuf {
    let env: Env = std::env::vars().collect();
    sim_racing_dir(&env).unwrap_or_else(|| PathBuf::from("Sim Racing"))
}

pub fn resolve(env: &Env) -> Result<RacerPaths, String> {
    let root = get(env, "SGW_ROOT").map(PathBuf::from);
    let need_root = || root.clone().ok_or_else(|| "SGW_ROOT is not set (the Serious Games Week menu sets it)".to_string());
    let data = match get(env, "RACER_DATA") {
        Some(d) => PathBuf::from(d),
        None => need_root()?.join("SAT/jrpkg/data/gamedata"),
    };
    let sat = |sub: &str| need_root().map(|r| r.join("SAT/racer").join(sub));
    let cal = cal_dir(env).ok_or("no calibration folder: set RACER_GAME_DIR or HOME")?;
    if let Some(r) = &root {
        if cal.starts_with(r) {
            return Err(format!("the calibration folder {} is inside SGW_ROOT; it must be writable and per user", cal.display()));
        }
    }
    let build = match get(env, "RACER_BUILD_DATA") { Some(d) => PathBuf::from(d), None => need_root()?.join("SAT/racer") };
    Ok(RacerPaths { data, start: sat("start")?, glue: sat("glue")?, ffb_table: sat("ffb")?.join("crossply_ffb_data.jl"), build, cal })
}

pub fn find_racer(env: &Env, exe_dir: Option<&Path>) -> Option<PathBuf> {
    let is_exec = |p: &Path| iq_common::platform::is_executable(p);
    if let Some(b) = get(env, "SGW_RACER_BIN") {
        let p = PathBuf::from(b);
        if is_exec(&p) {
            return Some(p);
        }
    }
    let mut dirs: Vec<PathBuf> = vec![];
    dirs.extend(exe_dir.map(|d| d.to_path_buf()));
    dirs.extend(get(env, "SGW_ROOT").map(|r| Path::new(r).join("rust/target/release")));
    let sep = if cfg!(windows) { ';' } else { ':' };
    dirs.extend(get(env, "PATH").into_iter().flat_map(|p| p.split(sep).filter(|d| !d.is_empty()).map(PathBuf::from).collect::<Vec<_>>()));
    let name = iq_common::platform::exe_name("racer");
    dirs.into_iter().map(|d| d.join(&name)).find(|p| is_exec(p))
}

pub fn garage_tables(env: &Env, here: &Path) -> (PathBuf, PathBuf) {
    if let Some(r) = get(env, "SGW_ROOT") {
        let g = Path::new(r).join("SAT/racer/garage");
        if g.join("garage_lotus49.toml").is_file() {
            return (g.clone(), g.join("radial_tyre.toml"));
        }
    }
    (here.join("../../JuliaMotorMTK/src"), here.join("../../JuliaMotorMTK/data/radial_tyre.toml"))
}

pub fn classic_data_root(env: &Env, here: &Path) -> Option<PathBuf> {
    get(env, "JR_DATA").map(PathBuf::from).into_iter()
        .chain(get(env, "SGW_ROOT").map(|r| Path::new(r).join("SAT/jrpkg/data")))
        .chain([here.join("../../../data")])
        .find(|d| d.join("JRDATA.txt").is_file())
}
