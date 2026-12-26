// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_data::carset::folder_view;
use racer_data::parse3do::*;
use std::path::{Path, PathBuf};

const GD: &str = "/home/user/sgw/SAT/jrpkg/data/gamedata";
fn oracle() -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var("RACER_ORACLE").unwrap_or("/home/user/sgw/out/r3-data/oracle".into()));
    p.join("mesh.jsonl").exists().then_some(p)
}
fn hx(u: u64) -> String { format!("{u:016x}") }
fn fnv(b: &[u8]) -> String {
    let mut h = 0xcbf29ce484222325u64;
    for &c in b {
        h = (h ^ c as u64).wrapping_mul(0x100000001b3);
    }
    hx(h)
}
fn f32b(v: &[f32]) -> Vec<u8> { v.iter().flat_map(|x| x.to_bits().to_le_bytes()).collect() }
fn js(s: &str) -> String { String::from_utf8(racer_data::dump::js(s.as_bytes())).unwrap() }

fn dumpmesh(m: &Mesh3do) -> String {
    let (mut p, mut n, mut uv, mut col, mut flat, mut pt) = (vec![], vec![], vec![], vec![], vec![], vec![]);
    for t in &m.tris {
        for i in 0..3 {
            p.extend(t.p[i]);
            n.extend(t.n[i]);
            uv.extend(t.uv[i]);
        }
        col.extend(t.col);
        flat.push(t.flat as u8);
        pt.extend(t.ptype.to_le_bytes());
    }
    let tex = m.tris.iter().map(|t| t.tex.as_str()).collect::<Vec<_>>().join("\0");
    let g: Vec<u8> = m.groups.iter().flat_map(|x| x.to_le_bytes()).collect();
    format!("\"n\":{},\"textures\":[{}],\"p\":\"{}\",\"nn\":\"{}\",\"uv\":\"{}\",\"col\":\"{}\",\"flat\":\"{}\",\"pt\":\"{}\",\"tex\":\"{}\",\"g\":\"{}\"",
        m.tris.len(), m.textures.iter().map(|t| js(t)).collect::<Vec<_>>().join(","), fnv(&f32b(&p)), fnv(&f32b(&n)), fnv(&f32b(&uv)), fnv(&f32b(&col)), fnv(&flat), fnv(&pt), fnv(tex.as_bytes()), fnv(&g))
}
fn bandump(p: &Parsed) -> String {
    let Some(bt) = &p.bandtag else { return "null".into() };
    if bt.is_empty() { return "null".into(); }
    let mut ks: Vec<(&[i32; 3], &i32)> = bt.iter().collect();
    ks.sort();
    let mut bytes = vec![];
    for (k, v) in ks {
        for x in k { bytes.extend(x.to_le_bytes()); }
        bytes.extend(v.to_le_bytes());
    }
    let s = p.bandstat.unwrap();
    format!("{{\"h\":\"{}\",\"stat\":[{},{},{},{},{}]}}", fnv(&bytes), s[0], s[1], s[2], s[3], s[4])
}

fn variants() -> Vec<(&'static str, ParseOpts)> {
    let d = ParseOpts::default;
    let mut v = vec![("default", d())];
    let mut o = d(); o.env = o.env.with_switch_spec("14=0"); v.push(("sw14=0", o));
    let mut o = d(); o.env = o.env.with_switch_spec("14,15"); v.push(("swv", o));
    let mut o = d(); o.env.hide_parked = true; v.push(("hidepark", o));
    let mut o = d(); o.env.park_ident = true; v.push(("parkident", o));
    let mut o = d(); o.env.lod_pick_max = true; v.push(("lodmax", o));
    let mut o = d(); o.env.lod_nulls = true; v.push(("lodnulls", o));
    let mut o = d(); o.eye = Some([0.1, 0.5, 0.0]); v.push(("eye", o));
    let mut o = d(); o.eye = Some([-30.0, 2.0, 500.0]); v.push(("eye2", o));
    let mut o = d(); o.lappos = 2.5e6; o.laplen = 5.0e6; v.push(("lap", o));
    let mut o = d(); o.env.lod_lappos = false; o.lappos = 1.0e6; v.push(("lap0", o));
    let mut o = d(); o.env.track_slots = [1, 2, 3, 4].into_iter().collect(); v.push(("slots", o));
    let mut o = d(); o.env.hide_group_env = vec!["0".into(), "3560".into(), "6600".into()]; v.push(("hidegroup", o));
    v
}

fn run(oracle_file: &str, lod_all: bool, cache: &str) {
    let Some(o) = oracle() else { eprintln!("no oracle; skipped"); return };
    let theirs = std::fs::read_to_string(o.join(oracle_file)).unwrap();
    let mut tl = theirs.lines();
    let cache = PathBuf::from(cache);
    let _ = std::fs::remove_dir_all(&cache);
    let mut folders: Vec<String> = vec![];
    let rd = |p: &Path| -> Vec<String> { let mut v: Vec<String> = std::fs::read_dir(p).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect(); v.sort(); v };
    for t in rd(&Path::new(GD).join("tracks")) { folders.push(format!("tracks/{t}")); }
    for g in ["1967-X", "cars55", "cars67"] {
        for c in rd(&Path::new(GD).join("cars").join(g)) {
            if Path::new(GD).join("cars").join(g).join(&c).is_dir() { folders.push(format!("cars/{g}/{c}")); }
        }
    }
    let vars = variants();
    let (mut n, mut bad, mut errs) = (0usize, 0usize, 0usize);
    for f in &folders {
        let view = folder_view(&Path::new(GD).join(f), &cache).unwrap();
        let files: Vec<String> = rd(&view).into_iter().filter(|x| x.to_lowercase().ends_with(".3do")).collect();
        let mut by_size: Vec<(i64, &String)> = files.iter().map(|x| (-(std::fs::metadata(view.join(x)).unwrap().len() as i64), x)).collect();
        by_size.sort();
        let mut big: Vec<&String> = by_size.iter().take(3).map(|x| x.1).collect();
        if f.starts_with("tracks/") {
            let want = format!("{}.3do", f.rsplit('/').next().unwrap());
            big = files.iter().filter(|x| x.to_lowercase() == want.to_lowercase()).collect();
        }
        for fn_ in &files {
            for (vn, opts) in &vars {
                if *vn != "default" && (!big.contains(&fn_) || lod_all) { continue; }
                let mut opts = opts.clone();
                opts.env.lod_all = lod_all;
                let body = match parse_3do(&view.join(fn_), &opts) {
                    Ok(p) => format!("{},\"pc\":{},\"bt\":{}", dumpmesh(&p.mesh), p.planecull, bandump(&p)),
                    Err(_) => { errs += 1; "\"err\":true".to_string() }
                };
                let line = format!("{{\"f\":{},\"v\":\"{vn}\",{body}}}", js(&format!("{f}/{fn_}")));
                let t = tl.next().expect("oracle ended early");
                n += 1;
                if line != t {
                    bad += 1;
                    if bad <= 4 {
                        let i = line.chars().zip(t.chars()).take_while(|(a, b)| a == b).count();
                        let clip = |s: &str| s.chars().skip(i.saturating_sub(60)).take(220).collect::<String>();
                        eprintln!("MISMATCH {f}/{fn_} {vn} at {i}\n ours  {}\n julia {}", clip(&line), clip(t));
                    }
                }
            }
        }
    }
    assert!(tl.next().is_none(), "oracle has more lines");
    eprintln!("{oracle_file}: compared {n} parses ({errs} errors on both sides), {bad} mismatches");
    assert_eq!(bad, 0);
}

#[test]
fn meshes_match_julia() {
    run("mesh.jsonl", false, "/home/user/sgw/out/r3-data/views_rust");
}

#[test]
fn meshes_match_julia_lod_all() {
    if oracle().map_or(true, |o| !o.join("mesh_lodall.jsonl").exists()) { return; }
    run("mesh_lodall.jsonl", true, "/home/user/sgw/out/r3-data/views_rust_lodall");
}
