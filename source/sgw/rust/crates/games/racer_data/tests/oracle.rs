// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::dump;
use std::path::{Path, PathBuf};

fn oracle() -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var("RACER_ORACLE").unwrap_or("/home/user/sgw/out/r3-data/oracle".into()));
    p.join("tracks.jsonl").exists().then_some(p)
}
fn data_root() -> PathBuf {
    PathBuf::from(std::env::var("RACER_DATA").unwrap_or("/home/user/sgw/SAT/jrpkg/data".into()))
}
fn walk(root: &Path, dir: &Path, out: &mut Vec<String>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_dir() {
            walk(root, &e.path(), out);
        } else {
            out.push(e.path().strip_prefix(root).unwrap().to_string_lossy().into_owned());
        }
    }
}
fn all_files() -> Vec<String> {
    let root = data_root();
    let mut v = Vec::new();
    walk(&root, &root, &mut v);
    v.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    v
}
fn clip(s: &str, i: usize) -> String {
    s.chars().skip(i.saturating_sub(60)).take(160).collect()
}
fn compare(name: &str, ours: Vec<Vec<u8>>) -> usize {
    let theirs = std::fs::read(oracle().unwrap().join(name)).unwrap();
    let theirs: Vec<&[u8]> = theirs.split(|&b| b == b'\n').filter(|l| !l.is_empty() && !l.windows(15).any(|w| w == b"@juliaRacer-mp/")).collect();
    let mut bad = 0;
    assert_eq!(ours.len(), theirs.len(), "{name}: line count");
    for (a, b) in ours.iter().zip(theirs.iter()) {
        if a.as_slice() != *b {
            bad += 1;
            if bad <= 3 {
                let (a, b) = (String::from_utf8_lossy(a), String::from_utf8_lossy(b));
                let i = a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count();
                eprintln!("{name} MISMATCH at char {i}:\n ours  {}\n julia {}", clip(&a, i), clip(&b, i));
            }
        }
    }
    eprintln!("{name}: compared {} lines, {bad} mismatches", ours.len());
    bad
}

#[test]
fn tracks_and_dat() {
    if oracle().is_none() {
        eprintln!("no oracle; skipped");
        return;
    }
    let root = data_root();
    let mut ours = Vec::new();
    for r in all_files() {
        let lr = r.to_lowercase();
        if lr.ends_with(".dat") {
            ours.push(dump::dat_line(&r, &root.join(&r), false));
        } else if lr.ends_with(".trk") {
            ours.push(dump::trk_line(&r, &std::fs::read(root.join(&r)).unwrap()).into_bytes());
        }
    }
    assert_eq!(compare("tracks.jsonl", ours), 0);
}

#[test]
fn dat_legacy() {
    if oracle().is_none() || !oracle().unwrap().join("dat_legacy.jsonl").exists() {
        return;
    }
    let root = data_root();
    let mut ours = Vec::new();
    for r in all_files() {
        if r.to_lowercase().ends_with(".dat") && r.starts_with("gamedata/tracks/") && r != "gamedata/tracks/spa67/spa67.dat" {
            ours.push(dump::dat_line(&r, &root.join(&r), true));
        }
    }
    assert_eq!(compare("dat_legacy.jsonl", ours), 0);
}

#[test]
fn setups_text() {
    if oracle().is_none() {
        return;
    }
    let root = data_root();
    let mut ours = Vec::new();
    for r in all_files() {
        if !r.ends_with(".txt") {
            continue;
        }
        let b = std::fs::read(root.join(&r)).unwrap();
        let head = String::from_utf8_lossy(&b[..b.len().min(400)]).into_owned();
        if !(b.len() > 20 && head.contains("format = julia-racer-setup")) {
            continue;
        }
        ours.push(dump::setup_text_line(&r, &String::from_utf8_lossy(&b)).into_bytes());
    }
    for sub in ["juliaRacer"] {
        let d = format!("/home/user/sgw/SAT/jrpkg/{sub}/JuliaMotorMTK/src/setups");
        let mut fs: Vec<String> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        fs.sort();
        for f in fs {
            let t = std::fs::read(format!("{d}/{f}")).unwrap();
            ours.push(dump::setup_text_line(&format!("@{sub}/{f}"), &String::from_utf8_lossy(&t)).into_bytes());
        }
    }
    assert_eq!(compare("setups_text.jsonl", ours), 0);
}

#[test]
fn setups_classic() {
    if oracle().is_none() {
        return;
    }
    let root = data_root();
    let mut ours = Vec::new();
    for r in all_files() {
        let p = root.join(&r);
        let mut h = [0u8; 4];
        use std::io::Read;
        let n = std::fs::File::open(&p).unwrap().read(&mut h).unwrap();
        if n == 4 && &h == b"PGTS" {
            ours.push(dump::classic_line(&r, &std::fs::read(&p).unwrap()).into_bytes());
        }
    }
    assert_eq!(compare("setups_classic.jsonl", ours), 0);
}

#[test]
fn edge_cases() {
    if oracle().is_none() {
        return;
    }
    let theirs = std::fs::read_to_string(oracle().unwrap().join("edge.jsonl")).unwrap();
    let (mut n, mut bad) = (0, 0);
    for l in theirs.lines() {
        let ours: Option<String> = if l.starts_with("{\"k\":\"num\"") {
            let s = l.split("\"s\":\"").nth(1).unwrap().split("\",\"f64\"").next().unwrap();
            Some(dump::num_line(s))
        } else if l.starts_with("{\"k\":\"fmt64\"") {
            let bits = u64::from_str_radix(l.split("\"bits\":\"").nth(1).unwrap().get(..16).unwrap(), 16).unwrap();
            Some(format!("{{\"k\":\"fmt64\",\"bits\":\"{bits:016x}\",\"text\":\"{}\"}}", racer_data::jfmt::f64_string(f64::from_bits(bits))))
        } else if l.starts_with("{\"k\":\"fmt32\"") {
            let bits = u32::from_str_radix(l.split("\"bits\":\"").nth(1).unwrap().get(..8).unwrap(), 16).unwrap();
            Some(format!("{{\"k\":\"fmt32\",\"bits\":\"{bits:08x}\",\"text\":\"{}\"}}", racer_data::jfmt::f32_string(f32::from_bits(bits))))
        } else if l.starts_with("{\"k\":\"text\"") {
            let t = l.split("\"text\":\"").nth(1).unwrap();
            let t = &t[..t.find("\",\"doc\"").or_else(|| t.find("\",\"err\"")).unwrap()];
            let t = unescape(t);
            let i = l.split("\"i\":").nth(1).unwrap().split(',').next().unwrap();
            let body = dump::textcase(&t, "src", true);
            Some(format!("{{\"k\":\"text\",\"i\":{i},\"text\":{},{body}}}", String::from_utf8(dump::js(t.as_bytes())).unwrap()))
        } else {
            None
        };
        if let Some(o) = ours {
            n += 1;
            if o != l {
                bad += 1;
                eprintln!("edge MISMATCH\n ours  {}\n julia {}", clip(&o, 0), clip(l, 0));
            }
        }
    }
    eprintln!("edge: compared {n} lines (numbers, formatting, malformed text), {bad} mismatches");
    assert_eq!(bad, 0);
}

fn unescape(s: &str) -> String {
    let mut o = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            o.push(c);
            continue;
        }
        match it.next().unwrap() {
            '"' => o.push('"'),
            '\\' => o.push('\\'),
            'u' => {
                let h: String = it.by_ref().take(4).collect();
                o.push(char::from_u32(u32::from_str_radix(&h, 16).unwrap()).unwrap());
            }
            c => panic!("escape {c}"),
        }
    }
    o
}
