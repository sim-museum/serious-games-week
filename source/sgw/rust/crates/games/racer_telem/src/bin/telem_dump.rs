// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_telem::{dump, ld, ldx, session};
use std::path::{Path, PathBuf};

fn walk(d: &Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(d) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() { walk(&p, out); } else { out.push(p); }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let root = Path::new(&a[1]);
    let mut files = Vec::new();
    walk(root, &mut files);
    files.retain(|p| { let s = p.to_string_lossy(); s.ends_with(".ld") || s.ends_with(".ldx") || s.ends_with(".session.txt") });
    files.sort_by(|x, y| x.as_os_str().as_encoded_bytes().cmp(y.as_os_str().as_encoded_bytes()));
    let mut out = String::new();
    for p in &files {
        let rel = p.strip_prefix(root).unwrap().to_string_lossy().to_string();
        out.push_str(&format!("FILE {rel}\n"));
        let s = rel.as_str();
        if s.ends_with(".ldx") {
            match ldx::read_ldx(p) { Ok(x) => dump::ldx_dump(&x, &mut out), Err(_) => out.push_str("ERR\n") }
        } else if s.ends_with(".session.txt") {
            match session::read_session_text(p) { Ok(x) => dump::session_dump(&x, &mut out), Err(_) => out.push_str("ERR\n") }
        } else {
            match ld::read_ld(p) { Ok(x) => dump::ld_dump(&x, &mut out), Err(_) => out.push_str("ERR\n") }
        }
    }
    std::fs::write(&a[2], out).unwrap();
    eprintln!("files: {}", files.len());
}
