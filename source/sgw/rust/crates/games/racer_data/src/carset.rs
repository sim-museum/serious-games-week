// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::jfmt::{is_space, strip, tryparse_f64, tryparse_int};
use crate::{dat, value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub key: String,
    pub view: String,
    pub body: String,
    pub wheels: [String; 4],
    pub wrap: String,
    pub driver: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct DriverFactors(pub [f64; 6]);

#[derive(Debug, Default)]
pub struct ModSet {
    pub rows: Vec<Row>,
    pub notes: Vec<String>,
    pub display: BTreeMap<String, String>,
    pub folder: BTreeMap<String, String>,
    pub driver: BTreeMap<String, DriverFactors>,
    pub wav: BTreeMap<String, String>,
}

fn readdir(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|r| r.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    v
}
pub fn ci_find(dir: &Path, name: &str) -> Option<PathBuf> {
    if !dir.is_dir() {
        return None;
    }
    let want = name.to_lowercase();
    readdir(dir).into_iter().find(|f| f.to_lowercase() == want).map(|f| dir.join(f))
}

pub fn ini_get(block: &str, key: &str, ini_newline_bug: bool) -> String {
    let b = block.as_bytes();
    let k = key.as_bytes();
    let ws = |i: usize| -> usize { let mut i = i; while i < b.len() && is_ws_byte(b[i]) { i += 1; } i };
    for p in 0..=b.len() {
        if !(p == 0 || b[p - 1] == b'\n') {
            continue;
        }
        let mut i = ws(p);
        if i + k.len() > b.len() || !b[i..i + k.len()].eq_ignore_ascii_case(k) {
            continue;
        }
        i = ws(i + k.len());
        if b.get(i) != Some(&b'=') {
            continue;
        }
        i = if ini_newline_bug { ws(i + 1) } else { i + 1 + b[i + 1..].iter().take_while(|&&c| c == b' ' || c == b'\t').count() };
        let e = b[i..].iter().position(|&c| c == b'\n').map(|x| i + x).unwrap_or(b.len());
        return block[i..e].trim_end_matches(|c: char| matches!(c, ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r')).to_string();
    }
    String::new()
}
fn is_ws_byte(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

fn blocks(text: &str, prefix: &str, allow_space: bool) -> Vec<(String, String)> {
    let b = text.as_bytes();
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(off) = text[pos..].find('[') {
        let s = pos + off;
        let mut i = s + 1;
        if allow_space {
            while i < b.len() && is_ws_byte(b[i]) { i += 1; }
        }
        if text[i..].starts_with(prefix) {
            let mut j = i + prefix.len();
            let d0 = j;
            while j < b.len() && b[j].is_ascii_digit() { j += 1; }
            let d1 = j;
            if allow_space {
                while j < b.len() && is_ws_byte(b[j]) { j += 1; }
            }
            if d1 > d0 && b.get(j) == Some(&b']') {
                let body_start = j + 1;
                let end = text[body_start..].find("\n[").map(|x| body_start + x).unwrap_or(text.len());
                out.push((text[d0..d1].to_string(), text[body_start..end].to_string()));
                pos = end;
                continue;
            }
        }
        pos = s + 1;
    }
    out
}

pub fn mesh_strings(path: &Path) -> Result<Vec<String>, String> {
    let b = std::fs::read(path).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    let mut s = 0;
    for i in 0..=b.len() {
        let printable = i < b.len() && (0x20..=0x7e).contains(&b[i]);
        if !printable {
            if i - s >= 4 {
                out.push(String::from_utf8_lossy(&b[s..i]).into_owned());
            }
            s = i + 1;
        }
    }
    Ok(out)
}

fn splitext(f: &str) -> (&str, &str) {
    match f.rfind('.') {
        Some(i) if i > 0 && !f[..i].ends_with('/') => (&f[..i], &f[i..]),
        _ => (f, ""),
    }
}
fn fnv_hex(parts: &[String]) -> String {
    let mut h = 0xcbf29ce484222325u64;
    for p in parts {
        for &c in p.as_bytes().iter().chain(std::iter::once(&0u8)) {
            h = (h ^ c as u64).wrapping_mul(0x100000001b3);
        }
    }
    format!("{h:x}")
}

#[cfg(not(unix))]
fn link_or_copy(from: &Path, to: &Path) -> std::io::Result<()> {
    if from.is_dir() {
        std::fs::create_dir_all(to)?;
        for e in std::fs::read_dir(from)? {
            let e = e?;
            link_or_copy(&e.path(), &to.join(e.file_name()))?;
        }
        return Ok(());
    }
    if std::fs::hard_link(from, to).is_err() {
        std::fs::copy(from, to)?;
    }
    Ok(())
}

pub fn folder_view(src: &Path, cache: &Path) -> Result<PathBuf, String> {
    let src = std::fs::canonicalize(src).map_err(|e| e.to_string())?;
    let dats: Vec<PathBuf> = readdir(&src).into_iter().filter(|f| f.to_lowercase().ends_with(".dat")).map(|f| src.join(f)).collect();
    let mut key = vec![src.to_string_lossy().into_owned()];
    for d in &dats {
        let m = std::fs::metadata(d).map_err(|e| e.to_string())?;
        key.push(format!("{}:{}", d.file_name().unwrap().to_string_lossy(), m.len()));
    }
    let name = src.file_name().unwrap().to_string_lossy().into_owned();
    let v = cache.join("classicview").join(format!("{name}-{}", fnv_hex(&key)));
    if v.join(".done").exists() {
        return Ok(v);
    }
    std::fs::create_dir_all(&v).map_err(|e| e.to_string())?;
    let mut loose = std::collections::HashSet::new();
    for f in readdir(&src) {
        if f.ends_with('~') {
            continue;
        }
        loose.insert(f.to_lowercase());
        let l = v.join(&f);
        if std::fs::symlink_metadata(&l).is_err() {
            #[cfg(unix)]
            std::os::unix::fs::symlink(src.join(&f), &l).map_err(|e| e.to_string())?;
            #[cfg(not(unix))]
            link_or_copy(&src.join(&f), &l).map_err(|e| e.to_string())?;
        }
    }
    for d in &dats {
        let archive = dat::parse_dat(d, false)?;
        for nm in archive.entries.keys() {
            if nm.ends_with(b".3do") && !loose.contains(&String::from_utf8_lossy(nm).to_lowercase()) {
                let bytes = archive.file(nm).unwrap();
                std::fs::write(v.join(String::from_utf8_lossy(nm).as_ref()), bytes).map_err(|e| e.to_string())?;
            }
        }
    }
    std::fs::write(v.join(".done"), b"").map_err(|e| e.to_string())?;
    Ok(v)
}

fn alpha_run(s: &str, n: usize) -> bool {
    s.len() >= n && s.as_bytes()[..n].iter().all(|c| c.is_ascii_alphabetic())
}
fn is_driver_wrapper(f: &str) -> bool {
    let l = f.to_ascii_lowercase();
    if !alpha_run(&l, 3) {
        return false;
    }
    match l[3..].strip_suffix("a.3do") {
        Some(d) => !d.is_empty() && d.bytes().all(|c| c.is_ascii_digit()),
        None => false,
    }
}
fn is_chassis_wrapper(f: &str) -> bool {
    let l = f.to_ascii_lowercase();
    match l.strip_suffix("d.3do") {
        Some(d) => !d.is_empty() && d.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
        None => false,
    }
}
fn is_tire_wrapper(s: &str, corner: &str) -> bool {
    let l = s.to_ascii_lowercase();
    match l.strip_suffix(&format!("{corner}tire0")) {
        Some(h) => (1..=3).contains(&h.len()) && h.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()),
        None => false,
    }
}

pub fn modset_specs(root: &Path, set: &str, ident: &str, cache: &Path, ini_newline_bug: bool) -> Result<ModSet, String> {
    let bug = ini_newline_bug;
    let mut ms = ModSet::default();
    let gem = root.join("Mods").join("GEM+");
    let cst = ci_find(&gem, &format!("{ident}.cst")).ok_or_else(|| format!("carset {set}: no {ident}.cst under {}", gem.display()))?;
    let txt = String::from_utf8_lossy(&std::fs::read(&cst).map_err(|e| e.to_string())?).into_owned();
    let head = txt.find("[Carset]").map(|i| { let s = i + 8; let e = txt[s..].find("\n[").map(|x| s + x).unwrap_or(txt.len()); txt[s..e].to_string() }).unwrap_or_default();
    let cardir = ci_find(&root.join("cars"), &ini_get(&head, "CarDir", bug)).ok_or_else(|| format!("carset {set}: car folder {} not found", ini_get(&head, "CarDir", bug)))?;
    let dfile = ci_find(root, &format!("{}.ini", ini_get(&head, "DriverFile", bug)));
    let mut drivers: Vec<(i64, i64, String, String)> = Vec::new();
    if let Some(df) = dfile {
        let dtxt = String::from_utf8_lossy(&std::fs::read(df).map_err(|e| e.to_string())?).into_owned();
        for (_n, b) in blocks_driver(&dtxt) {
            let Some(t) = tryparse_int::<i64>(&ini_get(&b, "team_number", bug)) else { continue };
            let o = tryparse_int::<i64>(&ini_get(&b, "team_order", bug)).unwrap_or(9);
            let (f, l) = (ini_get(&b, "first_name", bug), ini_get(&b, "last_name", bug));
            let name = format!("{}{}", f.chars().next().map(|c| format!("{c} ")).unwrap_or_default(), l);
            drivers.push((t, o, ini_get(&b, "car_number", bug), name.clone()));
            let fx = |k: &str| tryparse_f64(&ini_get(&b, k, bug)).unwrap_or(1.0);
            ms.driver.insert(name, DriverFactors([fx("quickness"), fx("smoothness"), fx("experience"), fx("hype"), fx("magic_grip"), fx("aggression")]));
        }
    }
    let mut rows: Vec<(i64, Row)> = Vec::new();
    for (digits, b) in blocks(&txt, "Car", false) {
        let slot: i64 = digits.parse().map_err(|_| "ArgumentError: slot".to_string())?;
        let folder = ini_get(&b, "CarGraphics", bug);
        let Some(src) = ci_find(&cardir, &folder) else {
            ms.notes.push(format!("slot {slot}: no folder {folder}"));
            continue;
        };
        let view = folder_view(&src, cache)?;
        let files = readdir(&view);
        let lf: Vec<String> = files.iter().map(|f| f.to_lowercase()).collect();
        let has = |n: &str| -> Option<String> { let n = n.to_lowercase(); lf.iter().position(|x| *x == n).map(|i| files[i].clone()) };
        let mut ds: Vec<&(i64, i64, String, String)> = drivers.iter().filter(|d| d.0 == slot).collect();
        ds.sort_by_key(|d| d.1);
        let (mut wrap, mut dname) = (String::new(), String::new());
        for d in ds {
            let last = d.3.split(is_space).filter(|w| !w.is_empty()).last().ok_or("BoundsError")?;
            let first3: String = last.chars().take(3).collect();
            if let Some(w) = has(&format!("{}{}a.3do", first3.to_lowercase(), d.2)) {
                wrap = splitext(&w).0.to_string();
                dname = d.3.clone();
                break;
            }
        }
        if wrap.is_empty() {
            let i = files.iter().position(|f| is_driver_wrapper(f)).or_else(|| files.iter().position(|f| is_chassis_wrapper(f)));
            let Some(i) = i else {
                ms.notes.push(format!("slot {slot}: no wrapper in {folder}"));
                continue;
            };
            wrap = splitext(&files[i]).0.to_string();
            dname = wrap.clone();
        }
        let mut body = has(&format!("{folder}.3do"));
        if body.is_none() {
            let w = has(&format!("{wrap}.3do")).ok_or("ArgumentError: no wrapper file")?;
            for s in mesh_strings(&view.join(w))? {
                if let Some(c) = has(&format!("{}.3do", strip(&s))) {
                    if c.to_lowercase() != format!("{wrap}.3do").to_lowercase() && !c.to_lowercase().contains("pit") {
                        body = Some(c);
                        break;
                    }
                }
            }
        }
        let Some(body) = body else {
            ms.notes.push(format!("slot {slot}: no body for {wrap}"));
            continue;
        };
        let bs = mesh_strings(&view.join(&body))?;
        let mut wheels: Vec<String> = Vec::new();
        for corner in ["lf", "rf", "lr", "rr"] {
            let tw = bs.iter().position(|s| is_tire_wrapper(strip(s), corner));
            let mut mesh: Option<String> = None;
            if let Some(tw) = tw {
                if let Some(tf) = has(&format!("{}.3do", strip(&bs[tw]))) {
                    for s in mesh_strings(&view.join(tf))? {
                        if let Some(c) = has(&format!("{}.3do", strip(&s))) {
                            if !c.to_lowercase().contains("tire") {
                                mesh = Some(splitext(&c).0.to_string());
                                break;
                            }
                        }
                    }
                }
            }
            let mesh = match mesh {
                Some(m) => m,
                None => files
                    .iter()
                    .position(|f| {
                        let l = f.to_lowercase();
                        l.ends_with(&format!("{corner}.3do")) && !(l.contains("tire") || l.contains("drm") || l.contains("brk"))
                    })
                    .map(|i| splitext(&files[i]).0.to_string())
                    .unwrap_or_default(),
            };
            wheels.push(mesh);
        }
        let key = format!("{set}s{slot}");
        ms.display.insert(key.clone(), ini_get(&b, "Name", bug));
        ms.folder.insert(key.clone(), view.to_string_lossy().into_owned());
        let snd = ini_get(&b, "Sound", bug);
        if !snd.is_empty() && root.join("sound").join(format!("{snd}.wav")).is_file() {
            ms.wav.insert(key.clone(), snd);
        }
        let w: [String; 4] = [wheels[0].clone(), wheels[1].clone(), wheels[2].clone(), wheels[3].clone()];
        rows.push((slot, Row { key, view: view.to_string_lossy().into_owned(), body, wheels: w, wrap, driver: dname }));
    }
    rows.sort_by_key(|r| r.0);
    ms.rows = rows.into_iter().map(|r| r.1).collect();
    Ok(ms)
}

fn blocks_driver(text: &str) -> Vec<(String, String)> {
    blocks(text, "driver_", true)
}

pub fn set_pace(set: &str, zd: &Path, env_pace: Option<&str>, ini_newline_bug: bool) -> Result<f64, String> {
    let ini_newline_bug = ini_newline_bug;
    if set == "67" {
        return Ok(1.0);
    }
    if let Some(e) = tryparse_f64(env_pace.unwrap_or("")) {
        return Ok(e);
    }
    let rv = |f: &str| -> Result<Option<f64>, String> {
        let Some(p) = ci_find(zd, f) else { return Ok(None) };
        let t = String::from_utf8_lossy(&std::fs::read(p).map_err(|e| e.to_string())?).into_owned();
        let b = t.as_bytes();
        let key = b"reference_value";
        for p in 0..=b.len() {
            if !(p == 0 || b[p - 1] == b'\n') {
                continue;
            }
            let ws = |mut i: usize| { while i < b.len() && is_ws_byte(b[i]) { i += 1; } i };
            let mut i = ws(p);
            if i + key.len() > b.len() || !b[i..i + key.len()].eq_ignore_ascii_case(key) {
                continue;
            }
            i = ws(i + key.len());
            if b.get(i) != Some(&b'=') {
                continue;
            }
            i = if ini_newline_bug { ws(i + 1) } else { i + 1 + b[i + 1..].iter().take_while(|&&c| c == b' ' || c == b'\t').count() };
            let s = i;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
                i += 1;
            }
            if i == s {
                continue;
            }
            return tryparse_f64(&t[s..i]).map(Some).ok_or_else(|| "ArgumentError: parse".to_string());
        }
        Ok(None)
    };
    let r67 = rv("track.ini")?;
    let rs = rv(&format!("track{set}.ini"))?;
    Ok(match (r67, rs) {
        (Some(a), Some(b)) if (b - a).abs() > 0.01 * a => a / b,
        _ => 1.0 / 1.18,
    })
}

pub fn carset_ident(set: &str) -> Option<&'static str> {
    (set == "55").then_some("classic55")
}

pub fn carset_const(name: &str) -> Option<value::Value> {
    value::carset_consts().get(name).cloned()
}
