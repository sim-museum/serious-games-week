// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::classic::{car_of_file, decode_kj1, translate, xply_classicunits};
use crate::garage::{GarageData, GarageMath, garage_dir, write_garage_file};

pub const TRACK_DIRS: [(&str, &str); 5] = [("zandvoort", "zandvort"), ("nurburgring", "nurburg"), ("watglen", "watglen"), ("monza", "monza"), ("spa", "spa")];
const EXT: [(&str, &str); 7] = [("lotus", ".kj1"), ("eagle", ".kg1"), ("ferrari", ".ki1"), ("brabham", ".ka1"), ("cooper", ".ke1"), ("brm", ".kc1"), ("honda", ".kn1")];
const CROSSPLY_MODS: [&str; 2] = ["67x", "67"];
const CROSSPLY_PREFER: [&str; 3] = ["julia_", "dp2", "dark 67v"];

#[derive(Clone, Debug)]
pub struct Roots {
    pub setups: PathBuf,
    pub gamedata: PathBuf,
}

#[derive(Clone)]
pub struct RealClassic {
    pub roots: Roots,
    pub data: Rc<GarageData>,
    pub math: Rc<dyn GarageMath>,
}
impl std::fmt::Debug for RealClassic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RealClassic({:?})", self.roots)
    }
}

pub fn md5_hex(data: &[u8]) -> String {
    const S: [u32; 64] = [7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20,
        4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21];
    let k: Vec<u32> = (0..64).map(|i| ((i as f64 + 1.0).sin().abs() * 4294967296.0) as u32).collect();
    let (mut a0, mut b0, mut c0, mut d0) = (0x67452301u32, 0xefcdab89u32, 0x98badcfeu32, 0x10325476u32);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend(((data.len() as u64) * 8).to_le_bytes());
    for chunk in msg.chunks(64) {
        let m: Vec<u32> = (0..16).map(|i| u32::from_le_bytes(chunk[4 * i..4 * i + 4].try_into().unwrap())).collect();
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let f2 = f.wrapping_add(a).wrapping_add(k[i]).wrapping_add(m[g]);
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(f2.rotate_left(S[i]));
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }
    [a0, b0, c0, d0].iter().flat_map(|x| x.to_le_bytes()).map(|b| format!("{b:02x}")).collect()
}

fn ext_of(car: &str) -> Option<&'static str> {
    EXT.iter().find(|e| e.0 == car).map(|e| e.1)
}

fn setup_dirs(root: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    let subdirs = |p: &Path| -> Vec<PathBuf> {
        let mut v: Vec<PathBuf> = std::fs::read_dir(p).map(|r| r.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect()).unwrap_or_default();
        v.sort();
        v
    };
    for pat in 0..3 {
        let mut hits: Vec<PathBuf> = vec![];
        match pat {
            0 => hits.extend(subdirs(root).into_iter().map(|m| m.join("setups")).filter(|p| p.is_dir())),
            1 => hits.extend(subdirs(root).into_iter().map(|m| m.join("setups").join("setups")).filter(|p| p.is_dir())),
            _ => {
                let old = root.join("old");
                if old.is_dir() {
                    hits.extend(subdirs(&old).into_iter().map(|m| m.join("setups")).filter(|p| p.is_dir()));
                }
            }
        }
        hits.sort();
        out.extend(hits);
    }
    out
}

pub fn find_classic_setups(root: &Path, car: &str, track: &str) -> Vec<(String, PathBuf, String)> {
    let (Some(ext), Some(tdir)) = (ext_of(car), TRACK_DIRS.iter().find(|t| t.0 == track).map(|t| t.1)) else { return vec![] };
    if !root.is_dir() {
        return vec![];
    }
    let mut dirs: Vec<(PathBuf, String)> = vec![];
    for s in setup_dirs(root) {
        let Ok(rd) = std::fs::read_dir(&s) else { continue };
        for d in rd.flatten() {
            let name = d.file_name().to_string_lossy().to_string();
            if name.to_lowercase() == tdir && d.path().is_dir() {
                let rel: Vec<String> = d.path().strip_prefix(root).unwrap().components().map(|c| c.as_os_str().to_string_lossy().to_string()).collect();
                let last = rel.last().cloned().unwrap_or_default();
                let m = rel.iter().filter(|p| p.as_str() != "setups" && **p != last).cloned().collect::<Vec<_>>().join("/").replace("__Driver", "");
                dirs.push((d.path(), m));
            }
        }
    }
    let mut seen = HashSet::new();
    let mut out = vec![];
    for (d, m) in dirs {
        let mut files: Vec<String> = std::fs::read_dir(&d).map(|r| r.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
        files.sort();
        for f in files {
            if !f.to_lowercase().ends_with(ext) {
                continue;
            }
            let p = d.join(&f);
            let Ok(b) = std::fs::read(&p) else { continue };
            if decode_kj1(&b).is_err() {
                continue;
            }
            if !seen.insert(md5_hex(&b)) {
                continue;
            }
            let stem = Path::new(&f).file_stem().unwrap().to_string_lossy().to_string();
            out.push((stem, p, m.clone()));
        }
    }
    out.sort_by(|a, b| (a.0.to_lowercase(), &a.2).cmp(&(b.0.to_lowercase(), &b.2)));
    out
}

pub fn find_classic_setups_all(root: &Path, car: &str, first: Option<&str>) -> Vec<(String, PathBuf, String, String)> {
    let mut order: Vec<(usize, &str)> = TRACK_DIRS.iter().enumerate().map(|(i, t)| (i, t.0)).collect();
    order.sort_by_key(|(i, t)| (Some(*t) != first, *i));
    let mut out = vec![];
    for (_, t) in order {
        for (s, p, m) in find_classic_setups(root, car, t) {
            out.push((s, p, m, t.to_string()));
        }
    }
    out
}

pub fn crossply_mod_default(roots: &Roots, car: &str) -> Option<PathBuf> {
    let ext = ext_of(car)?;
    let mut ps: Vec<PathBuf> = std::fs::read_dir(roots.gamedata.join("setups")).ok()?.flatten().map(|e| e.path()).collect();
    ps.sort();
    for p in ps {
        if p.file_name().unwrap().to_string_lossy().to_lowercase() == "setupx67" {
            for f in std::fs::read_dir(&p).ok()?.flatten() {
                if f.file_name().to_string_lossy().to_lowercase() == format!("setux67{ext}") {
                    return Some(f.path());
                }
            }
        }
    }
    None
}

pub fn crossply_setup(roots: &Roots, car: &str, track: &str) -> Option<(PathBuf, String)> {
    let cands: Vec<_> = find_classic_setups(&roots.setups, car, track).into_iter().filter(|c| CROSSPLY_MODS.contains(&c.2.as_str())).collect();
    for pre in CROSSPLY_PREFER.iter().chain([&""]) {
        for (stem, path, m) in &cands {
            if stem.to_lowercase().starts_with(pre) {
                return Some((path.clone(), format!("{stem} [{m}]")));
            }
        }
    }
    crossply_mod_default(roots, car).map(|p| (p, "setux67 [67x default]".to_string()))
}

pub fn classic_import(gd: &GarageData, m: &dyn GarageMath, path: &Path, write: bool, crossply: bool) -> Option<(PathBuf, String, Vec<String>)> {
    let b = std::fs::read(path).ok()?;
    let d = garage_dir().join("classic");
    let suffix = if crossply { format!("{}{}", if std::env::var("JM_XPLY_RAMPS").map_or(true, |v| v != "0") { "_xp7" } else { "_xp6" }, if xply_classicunits() { "u" } else { "" }) } else { String::new() };
    let out = d.join(format!("{}{suffix}.toml", md5_hex(&b)));
    let g = decode_kj1(&b).ok()?;
    let fname = path.file_name()?.to_string_lossy().to_lowercase();
    let base = if fname.starts_with("julia_ww103") { "ww103" } else { "default" };
    let (k, notes) = translate(gd, m, &g, &gd.sessions[base].knobs, crossply, car_of_file(&path.to_string_lossy()), Some(&b));
    if write && !out.exists() {
        std::fs::create_dir_all(&d).ok()?;
        write_garage_file(&out, &k, base, None, None, None).ok()?;
    }
    Some((out, format!("Classic {}", path.file_stem()?.to_string_lossy()), notes))
}
