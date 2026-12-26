// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Env;
use std::path::{Path, PathBuf};

fn is_data_dir(d: &Path) -> bool {
    d.join("systems").join("Precision90M.json").is_file()
}

fn below(d: &Path) -> Vec<PathBuf> {
    vec![d.join("data"), d.join("backend").join("data"), d.join("bridgeIQ").join("backend").join("data")]
}

pub fn package_roots() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = vec![];
    if let Some(a) = std::env::var_os("APPDIR") {
        v.push(PathBuf::from(a).join("usr/share/sgw"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(p) = exe.parent().and_then(|d| d.parent()) {
            v.push(p.join("share/sgw"));
        }
    }
    if let Some(r) = std::env::var_os("SGW_ROOT") {
        v.push(PathBuf::from(r));
    }
    v
}

const PKG_GAME: &str = "FRI/bridgeIQ/bridgeIQ";

pub fn dev_roots() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = vec![];
    let mut starts: Vec<PathBuf> = vec![];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            starts.push(d.to_path_buf());
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    for s in starts {
        for anc in s.ancestors().take(8) {
            v.push(anc.to_path_buf());
        }
    }
    if let Some(r) = std::env::var_os("BIQ_PYQT_ROOT").filter(|r| !r.is_empty()) {
        v.push(PathBuf::from(r));
    }
    if let Some(h) = std::env::var_os("HOME").filter(|h| !h.is_empty()) {
        let h = PathBuf::from(h);
        for rel in ["sgw", "sgl", "261130/sgw_dev_package/home/sgl"] {
            v.push(h.join(rel));
        }
    }
    let mut seen = std::collections::HashSet::new();
    v.retain(|p| seen.insert(p.clone()));
    v
}

pub fn dev_learned_dir() -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = dev_roots().into_iter().map(|r| r.join("FRI/bridge_data/learned_infer")).collect();
    if let Some(h) = std::env::var_os("HOME").filter(|h| !h.is_empty()) {
        let h = PathBuf::from(h);
        c.push(h.join("bridge_data/learned_infer"));
        c.push(h.join("261130/sgw_dev_package/home/bridge_data/learned_infer"));
    }
    c.into_iter().find(|d| d.join("model.npz").is_file())
}

pub fn package_root() -> Option<PathBuf> {
    package_roots().into_iter().find(|r| is_data_dir(&r.join(PKG_GAME).join("backend/data")))
}

pub fn package_learned_dir() -> Option<PathBuf> {
    let d = package_root()?.join("FRI/bridge_data/learned_infer");
    d.join("model.npz").is_file().then_some(d)
}

pub fn user_data_home() -> PathBuf {
    if let Some(h) = std::env::var_os("SGW_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(h);
    }
    let base = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| "/".into())).join(".local/share"));
    base.join("sgw")
}

pub fn player_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("BIQ_COPY_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(d).join("Bridge");
    }
    PathBuf::from(std::env::var_os("HOME").filter(|v| !v.is_empty()).unwrap_or_else(|| "/".into())).join("sgw").join("Bridge")
}

pub fn older_log_dirs() -> Vec<PathBuf> {
    vec![user_data_home().join(PKG_GAME).join("DATA/LOG")]
}

pub fn older_match_dirs() -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = vec![user_data_home()];
    roots.extend(package_roots());
    roots.extend(dev_roots());
    let mut v: Vec<PathBuf> = vec![];
    for r in roots {
        let g = r.join(PKG_GAME);
        for rel in ["DATA/LOCAL-MATCHES", "CONFIG"] {
            let d = g.join(rel);
            if d.is_dir() && !v.contains(&d) {
                v.push(d);
            }
        }
    }
    v
}

pub fn setup_package_env() {
    if std::env::var_os("BIQ_LOG_DIR").is_none() {
        unsafe { std::env::set_var("BIQ_LOG_DIR", player_dir()) };
    }
    if std::env::var_os("BIQ_DATA_DIR").is_some() || package_root().is_none() {
        if std::env::var_os("BIQ_LEARNED_INFER_DIR").is_none() {
            if let Some(d) = dev_learned_dir() {
                unsafe { std::env::set_var("BIQ_LEARNED_INFER_DIR", d) };
            }
        }
        return;
    }
    unsafe {
        if std::env::var_os("BIQ_LEARNED_INFER_DIR").is_none() {
            if let Some(d) = package_learned_dir() {
                std::env::set_var("BIQ_LEARNED_INFER_DIR", d);
            }
        }
    }
}

pub fn find_data_dir() -> Result<PathBuf, String> {
    let mut tried: Vec<PathBuf> = vec![];
    if let Some(v) = std::env::var_os("BIQ_DATA_DIR") {
        let p = PathBuf::from(v);
        if is_data_dir(&p) {
            return Ok(p);
        }
        tried.push(p);
    }
    for r in package_roots() {
        let c = r.join(PKG_GAME).join("backend/data");
        if is_data_dir(&c) {
            return Ok(c);
        }
        tried.push(c);
    }
    let mut starts: Vec<PathBuf> = vec![];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            starts.push(d.to_path_buf());
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    for s in starts {
        for anc in s.ancestors().take(8) {
            for c in below(anc) {
                if is_data_dir(&c) {
                    return Ok(c);
                }
                if !tried.contains(&c) {
                    tried.push(c);
                }
            }
        }
    }
    for r in dev_roots() {
        let c = r.join(PKG_GAME).join("backend/data");
        if is_data_dir(&c) {
            return Ok(c);
        }
        if !tried.contains(&c) {
            tried.push(c);
        }
    }
    let list: Vec<String> = tried.iter().take(6).map(|p| p.display().to_string()).collect();
    Err(format!(
        "Bridge cannot find its data folder (systems/Precision90M.json). Looked in: {} ... Put the data folder next to the program, or set BIQ_DATA_DIR.",
        list.join(", ")
    ))
}

pub fn find_libdds() -> Result<(), String> {
    #[cfg(windows)]
    return find_dds_dll();
    #[cfg(target_vendor = "apple")]
    return find_libdds_dylib();
    #[cfg(not(any(windows, target_vendor = "apple")))]
    find_libdds_so()
}

#[cfg(target_vendor = "apple")]
fn find_libdds_dylib() -> Result<(), String> {
    let name = biq_core::dds::LIB_NAME;
    let dir = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    for c in dir.iter().flat_map(|d| [d.join(name), d.join("lib").join(name)]) {
        if c.is_file() {
            let lib = unsafe { libloading::Library::new(&c) }.map_err(|e| format!("{}: {e}", c.display()))?;
            std::mem::forget(lib);
            biq_core::dds::use_library_at(&c);
            return Ok(());
        }
    }
    Err(format!("Bridge cannot find the double-dummy solver {name}: it belongs next to biq. Unzip the whole Serious Games Week folder again."))
}

#[cfg(windows)]
fn find_dds_dll() -> Result<(), String> {
    let name = biq_core::dds::LIB_NAME;
    let dir = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    for c in dir.iter().flat_map(|d| [d.join(name), d.join("lib").join(name)]) {
        if c.is_file() {
            let lib = unsafe { libloading::Library::new(&c) }.map_err(|e| format!("{}: {e}", c.display()))?;
            std::mem::forget(lib);
            return Ok(());
        }
    }
    Err(format!("Bridge cannot find the double-dummy solver {name}: it belongs next to biq.exe. Unpack the whole Serious Games Week folder again."))
}

#[cfg(not(any(windows, target_vendor = "apple")))]
fn find_libdds_so() -> Result<(), String> {
    let mut cands: Vec<PathBuf> = vec![];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            cands.push(d.join("lib").join("libdds.so.0"));
            if let Some(p) = d.parent() {
                cands.push(p.join("lib").join("libdds.so.0"));
            }
            cands.push(d.join("libdds.so.0"));
        }
    }
    for c in &cands {
        if c.is_file() {
            let lib = unsafe { libloading::Library::new(c) }.map_err(|e| format!("{}: {e}", c.display()))?;
            std::mem::forget(lib);
            return Ok(());
        }
    }
    match unsafe { libloading::Library::new("libdds.so.0") } {
        Ok(lib) => {
            std::mem::forget(lib);
            Ok(())
        }
        Err(e) => Err(format!("Bridge cannot load the double-dummy solver libdds.so.0 ({e}). Install it (Ubuntu: sudo apt install libdds0) or put it in lib/ next to the program.")),
    }
}

pub fn find_deck_dir(data_dir: Option<&Path>) -> Option<PathBuf> {
    let mut starts: Vec<PathBuf> = vec![];
    if let Some(d) = data_dir {
        starts.push(d.to_path_buf());
    }
    starts.extend(package_roots().into_iter().map(|r| r.join(PKG_GAME)));
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            starts.push(d.to_path_buf());
        }
    }
    starts.extend(dev_roots().into_iter().map(|r| r.join(PKG_GAME)));
    for s in starts {
        for anc in s.ancestors().take(8) {
            for rel in ["ui/assets/deck/svg", "bridgeIQ/ui/assets/deck/svg", "assets/deck/svg", "deck/svg"] {
                let c = anc.join(rel);
                if c.join("AS.svgz").is_file() || c.join("AS.svg").is_file() {
                    return Some(c);
                }
            }
        }
    }
    None
}

pub fn find_config_dir(data_dir: Option<&Path>) -> Option<PathBuf> {
    if let Some(v) = std::env::var_os("BIQ_CONFIG_DIR") {
        let p = PathBuf::from(v);
        if p.join("B-PREFER.CFG").is_file() {
            return Some(p);
        }
    }
    let mut starts: Vec<PathBuf> = vec![];
    if let Some(d) = data_dir {
        starts.push(d.to_path_buf());
    }
    starts.extend(package_roots().into_iter().map(|r| r.join(PKG_GAME)));
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            starts.push(d.to_path_buf());
        }
    }
    starts.extend(dev_roots().into_iter().map(|r| r.join(PKG_GAME)));
    for s in starts {
        for anc in s.ancestors().take(8) {
            for rel in ["CONFIG", "bridgeIQ/CONFIG"] {
                let c = anc.join(rel);
                if c.join("B-PREFER.CFG").is_file() {
                    return Some(c);
                }
            }
        }
    }
    None
}

pub fn find_env() -> Result<Env, String> {
    let data = find_data_dir()?;
    find_libdds()?;
    Ok(Env { sys_dir: data.join("systems"), data_dir: data })
}
