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

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(tag: &str) -> PathBuf {
        let base = std::env::var_os("SGW_TEST_HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let d = base.join(format!("htfw-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn noise(n: usize, seed: u32) -> Vec<u8> {
        let mut x = seed.wrapping_mul(2654435761).max(1);
        (0..n)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 17;
                x ^= x << 5;
                (x >> 7) as u8
            })
            .collect()
    }

    fn target_of(name: &'static str, block: &[u8]) -> Target<'static> {
        Target { name, size: block.len(), fast: fast_hash(&block[..32]), sha256: Box::leak(hex(&Sha256::digest(block)).into_boxed_str()) }
    }

    fn gunzip(p: &Path) -> Vec<u8> {
        use std::io::Read;
        let mut v = vec![];
        flate2::read::GzDecoder::new(fs::File::open(p).unwrap()).read_to_end(&mut v).unwrap();
        v
    }

    #[test]
    fn the_rolling_hash_equals_the_window_hash() {
        let data = noise(5000, 7);
        let table = out_table();
        let mut h = 0u16;
        for k in 0..data.len() {
            let out = if k >= 32 { data[k - 32] } else { 0 };
            h = step(h) ^ table[out as usize] ^ data[k] as u16;
            let from = (k + 1).saturating_sub(32);
            assert_eq!(h, fast_hash(&data[from..=k]), "at {k}");
        }
        assert_eq!(fast_hash(&[0xff; 32]), 13107);
        assert_eq!(fast_hash(&(200u8..232).collect::<Vec<_>>()), 33571);
    }

    #[test]
    fn blocks_are_found_inside_a_file_of_a_folder_tree_and_written_gzipped() {
        use std::os::unix::fs::PermissionsExt;
        let root = scratch("tree");
        let (a, b) = (noise(3000, 1), noise(4100, 2));
        let targets = [target_of("one.fw", &a), target_of("two.fw", &b)];
        let inst = root.join("Program Files/Maker/Tracker");
        fs::create_dir_all(inst.join("sub")).unwrap();
        let mut main = noise(10_000, 3);
        main.extend_from_slice(&a);
        main.extend(noise(777, 4));
        fs::write(inst.join("main.exe"), &main).unwrap();
        let mut lib = noise(123, 5);
        lib.extend_from_slice(&b);
        fs::write(inst.join("sub/helper.dll"), &lib).unwrap();
        fs::write(inst.join("readme.txt"), &b).unwrap();
        let dest = root.join("home/fw");
        let r = extract(&inst.join("main.exe"), &dest, &targets);
        let f = r.as_ref().unwrap();
        assert_eq!(f.written, ["one.fw", "two.fw"]);
        assert_eq!(gunzip(&dest.join("one.fw.gz")), a);
        assert_eq!(gunzip(&dest.join("two.fw.gz")), b);
        assert_eq!(fs::metadata(&dest).unwrap().permissions().mode() & 0o777, 0o700);
        assert_eq!(fs::metadata(dest.join("one.fw.gz")).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(message(&r, &inst), "Found the firmware and saved it: one.fw.gz, two.fw.gz.");
        let dest2 = root.join("home/fw2");
        assert_eq!(extract(&inst, &dest2, &targets).unwrap().written, ["one.fw", "two.fw"]);
        let mut bad = a.clone();
        bad[2000] ^= 1;
        let other = root.join("other");
        fs::create_dir_all(&other).unwrap();
        fs::write(other.join("x.dll"), &bad).unwrap();
        let r = extract(&other, &root.join("home/fw3"), &targets);
        assert!(r.as_ref().unwrap().written.is_empty());
        assert!(!root.join("home/fw3").exists(), "no folder made when nothing was found");
        assert!(message(&r, &other).starts_with("No firmware found in"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_packed_installer_is_unpacked_by_the_archive_program() {
        let root = scratch("unpack");
        let a = noise(2048, 9);
        let targets = [target_of("one.fw", &a)];
        let fake = root.join("fake-unpacker.sh");
        let payload = root.join("payload.bin");
        let mut p = noise(500, 10);
        p.extend_from_slice(&a);
        fs::write(&payload, &p).unwrap();
        fs::write(
            &fake,
            format!(
                "#!/bin/sh\nout=\"${{3#-o}}\"\nmkdir -p \"$out\"\ncase \"$4\" in *.cab) cp {} \"$out/fil0a1b2c\";; *) echo cab > \"$out/Data1.cab\";; esac\n",
                payload.display()
            ),
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
        let dl = root.join("downloads");
        fs::create_dir_all(&dl).unwrap();
        fs::write(dl.join("setup.exe"), noise(4000, 11)).unwrap();
        unsafe {
            std::env::set_var("SGW_FW_UNPACKER", &fake);
            std::env::set_var("SGW_FW_TMP", root.join("tmp"));
        }
        let dest = root.join("fw");
        let r = extract(&dl.join("setup.exe"), &dest, &targets);
        assert_eq!(r.as_ref().unwrap().written, ["one.fw"], "{r:?}");
        assert_eq!(gunzip(&dest.join("one.fw.gz")), a);
        assert!(fs::read_dir(root.join("tmp")).unwrap().next().is_none(), "the temporary folder is removed");
        unsafe { std::env::set_var("SGW_FW_UNPACKER", root.join("no-such-program")) };
        let r = extract(&dl.join("setup.exe"), &root.join("fw2"), &targets);
        let m = message(&r, &dl.join("setup.exe"));
        assert!(m.contains("not installed") && m.contains("install folder"), "{m}");
        unsafe {
            std::env::remove_var("SGW_FW_UNPACKER");
            std::env::remove_var("SGW_FW_TMP");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn real_targets_against_a_sample_copy() {
        let Some(dir) = std::env::var_os("SGW_FW_SAMPLE").map(PathBuf::from) else { return };
        let root = scratch("real");
        let mut blob = noise(1000, 12);
        let mut names = vec![];
        for t in TARGETS {
            let f = dir.join(format!("{}.gz", t.name));
            if f.is_file() {
                blob.extend(gunzip(&f));
                blob.extend(noise(333, 13));
                names.push(t.name.to_string());
            }
        }
        assert!(!names.is_empty(), "no sample files in {}", dir.display());
        fs::write(root.join("program.exe"), &blob).unwrap();
        let r = extract(&root.join("program.exe"), &root.join("fw"), &TARGETS).unwrap();
        assert_eq!(r.written, names);
        let _ = fs::remove_dir_all(&root);
    }
}
