// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

#[derive(Clone, Copy, Debug)]
pub struct Target<'a> {
    pub name: &'a str,
    pub size: usize,
    pub fast: u16,
    pub sha256: &'a str,
}

pub const TARGETS: [Target<'static>; 4] = [
    Target { name: "tir4.fw", size: 72743, fast: 33248, sha256: "b9a86beac9d93dcbd5a09cf9b5be30e7afc3e4418b4a98e0842de2ec83d2a490" },
    Target { name: "tir5.fw", size: 36076, fast: 50651, sha256: "5fd3028f8556edd6a5309acc95220e3375c6d58a8f2515f37b963cc430ff79a7" },
    Target { name: "sn4.fw", size: 169289, fast: 61055, sha256: "8add157e4080541586ed7099da23cbcf53ab0946ed323693514bf5a9ef750439" },
    Target { name: "tir5v2.fw", size: 36145, fast: 63093, sha256: "8e64e7693c7b99fd1e91d93e67755f62a9851c3a0d6627973c942fffa83146f3" },
];

const MAX_FILE: u64 = 512 << 20;
const MAX_TREE: u64 = 4 << 30;

fn step(h: u16) -> u16 {
    let h = if h & 0x8000 != 0 { h ^ 3 } else { h };
    h << 2
}

pub fn fast_hash(window: &[u8]) -> u16 {
    window.iter().fold(0u16, |h, &b| step(h) ^ b as u16)
}

fn out_table() -> [u16; 256] {
    let mut t = [0u16; 256];
    for (b, v) in t.iter_mut().enumerate() {
        let mut h = b as u16;
        for _ in 0..32 {
            h = step(h);
        }
        *v = h;
    }
    t
}

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn scan_bytes(data: &[u8], targets: &[Target], found: &mut [Option<Vec<u8>>]) {
    let table = out_table();
    let mut h = 0u16;
    for k in 0..data.len() {
        let out = if k >= 32 { data[k - 32] } else { 0 };
        h = step(h) ^ table[out as usize] ^ data[k] as u16;
        if k + 1 < 32 {
            continue;
        }
        let start = k + 1 - 32;
        for (t, f) in targets.iter().zip(found.iter_mut()) {
            if f.is_none() && t.fast == h && start + t.size <= data.len() {
                let block = &data[start..start + t.size];
                if hex(&Sha256::digest(block)) == t.sha256 {
                    *f = Some(block.to_vec());
                }
            }
        }
    }
}

fn all(found: &[Option<Vec<u8>>]) -> bool {
    found.iter().all(Option::is_some)
}

fn scan_file(f: &Path, targets: &[Target], found: &mut [Option<Vec<u8>>]) -> u64 {
    match fs::metadata(f) {
        Ok(m) if m.is_file() && m.len() <= MAX_FILE => {}
        _ => return 0,
    }
    match fs::read(f) {
        Ok(data) => {
            scan_bytes(&data, targets, found);
            data.len() as u64
        }
        Err(_) => 0,
    }
}

fn scan_tree(dir: &Path, any_ext: bool, targets: &[Target], found: &mut [Option<Vec<u8>>], budget: &mut u64, depth: u32) {
    if depth > 8 || *budget == 0 || all(found) {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    let mut subdirs = vec![];
    for e in entries {
        let Ok(ft) = e.file_type() else { continue };
        let p = e.path();
        if ft.is_dir() {
            if !e.file_name().to_string_lossy().eq_ignore_ascii_case("windows") {
                subdirs.push(p);
            }
        } else if ft.is_file() {
            let ext = p.extension().map(|x| x.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            if any_ext || matches!(ext.as_str(), "dll" | "exe" | "dat") {
                let n = scan_file(&p, targets, found);
                *budget = budget.saturating_sub(n);
                if all(found) || *budget == 0 {
                    return;
                }
            }
        }
    }
    for d in subdirs {
        scan_tree(&d, any_ext, targets, found, budget, depth + 1);
    }
}

#[derive(Debug, Default)]
pub struct Found {
    pub written: Vec<String>,
    pub unpack_problem: Option<String>,
}

fn unpack(file: &Path, to: &Path) -> Result<(), String> {
    let prog = std::env::var("SGW_FW_UNPACKER").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "7z".into());
    let run = |f: &Path, o: &Path| {
        std::process::Command::new(&prog)
            .arg("x")
            .arg("-y")
            .arg(format!("-o{}", o.display()))
            .arg(f)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
    };
    match run(file, to) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err("This file keeps the firmware packed, and the archive program that opens it is not installed on this computer.".into());
        }
        Err(e) => return Err(format!("Could not unpack the file ({e}).")),
        Ok(_) => {}
    }
    let mut nested = vec![];
    collect_nested(to, &mut nested, 0);
    for (i, n) in nested.iter().enumerate() {
        let _ = run(n, &to.join(format!("nested-{i}")));
    }
    Ok(())
}

fn collect_nested(dir: &Path, out: &mut Vec<PathBuf>, depth: u32) {
    if depth > 6 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        let p = e.path();
        if ft.is_dir() {
            collect_nested(&p, out, depth + 1);
        } else if ft.is_file() {
            let ext = p.extension().map(|x| x.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            if matches!(ext.as_str(), "cab" | "msi") {
                out.push(p);
            }
        }
    }
}

fn temp_dir() -> PathBuf {
    let base = std::env::var_os("SGW_FW_TMP").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    base.join(format!("sgw-firmware-{}", std::process::id()))
}

fn private_dir(d: &Path) -> std::io::Result<()> {
    if let Some(parent) = d.parent() {
        fs::create_dir_all(parent)?;
    }
    #[cfg(not(unix))]
    return fs::create_dir_all(d);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        if !d.exists() {
            fs::DirBuilder::new().mode(0o700).create(d)?;
        }
        fs::set_permissions(d, fs::Permissions::from_mode(0o700))
    }
}

pub fn extract(chosen: &Path, dest: &Path, targets: &[Target]) -> Result<Found, String> {
    let mut found: Vec<Option<Vec<u8>>> = vec![None; targets.len()];
    let mut budget = MAX_TREE;
    let is_file = chosen.is_file();
    if is_file {
        budget = budget.saturating_sub(scan_file(chosen, targets, &mut found));
    }
    let dir = if is_file { chosen.parent().map(Path::to_path_buf).unwrap_or_default() } else { chosen.to_path_buf() };
    if !all(&found) {
        scan_tree(&dir, false, targets, &mut found, &mut budget, 0);
    }
    let mut out = Found::default();
    let ext = chosen.extension().map(|x| x.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    if is_file && found.iter().all(Option::is_none) && matches!(ext.as_str(), "exe" | "msi") {
        let tmp = temp_dir();
        let _ = fs::remove_dir_all(&tmp);
        private_dir(&tmp).map_err(|e| format!("Cannot make a temporary folder: {e}"))?;
        match unpack(chosen, &tmp) {
            Ok(()) => {
                let mut b = MAX_TREE;
                scan_tree(&tmp, true, targets, &mut found, &mut b, 0);
            }
            Err(m) => out.unpack_problem = Some(m),
        }
        let _ = fs::remove_dir_all(&tmp);
    }
    if found.iter().any(Option::is_some) {
        private_dir(dest).map_err(|e| format!("Cannot create {}: {e}", dest.display()))?;
    }
    for (t, f) in targets.iter().zip(&found) {
        let Some(block) = f else { continue };
        let to = dest.join(format!("{}.gz", t.name));
        write_gz(&to, block).map_err(|e| format!("Cannot write {}: {e}", to.display()))?;
        out.written.push(t.name.to_string());
    }
    Ok(out)
}

fn write_gz(to: &Path, data: &[u8]) -> std::io::Result<()> {
    let mut o = fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    let f = o.open(to)?;
    let mut gz = flate2::write::GzEncoder::new(f, flate2::Compression::best());
    gz.write_all(data)?;
    gz.finish()?.sync_all()
}

pub fn message(r: &Result<Found, String>, chosen: &Path) -> String {
    match r {
        Err(e) => e.clone(),
        Ok(f) if !f.written.is_empty() => {
            let names: Vec<String> = f.written.iter().map(|n| format!("{n}.gz")).collect();
            format!("Found the firmware and saved it: {}.", names.join(", "))
        }
        Ok(f) => {
            let mut m = format!("No firmware found in {}.", chosen.display());
            if let Some(p) = &f.unpack_problem {
                m.push(' ');
                m.push_str(p);
            }
            m.push_str(" Install the head tracker's own software (on Windows, or with a Windows compatibility layer on this computer), then choose its install folder or the main program file in it.");
            m
        }
    }
}

