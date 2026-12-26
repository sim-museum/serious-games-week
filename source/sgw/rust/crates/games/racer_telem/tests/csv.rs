// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_telem::csv::{self, CsvType, Rate};
use racer_telem::dump::{bits, hx};
use racer_telem::ld::{LdData, LdMeta};
use std::path::{Path, PathBuf};

fn dir() -> Option<PathBuf> {
    let p = PathBuf::from(std::env::var("RACER_TELEM_CSV_ORACLE").unwrap_or_else(|_| "/home/user/sgw/out/r3-telem/oracle_csv".into()));
    p.join("csv_read.txt").exists().then_some(p)
}
fn unhx(s: &str) -> String {
    let h = &s[1..];
    String::from_utf8((0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap()).collect()).unwrap()
}
fn unhex_bytes(h: &str) -> Vec<u8> { (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap()).collect() }
fn hexs(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

fn data_from(ty: &str, raw: &[u8]) -> LdData {
    match ty {
        "Int16" => LdData::I16(raw.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()),
        "Int32" => LdData::I32(raw.chunks_exact(4).map(|c| i32::from_le_bytes(c.try_into().unwrap())).collect()),
        "Float16" => LdData::F16(raw.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect()),
        "Float32" => LdData::F32(raw.chunks_exact(4).map(|c| f32::from_bits(u32::from_le_bytes(c.try_into().unwrap()))).collect()),
        _ => LdData::F64(raw.chunks_exact(8).map(|c| f64::from_bits(u64::from_le_bytes(c.try_into().unwrap()))).collect()),
    }
}
fn raw_of(d: &LdData) -> Vec<u8> { let mut v = Vec::new(); d.write_le(&mut v); v }

fn read_dump(path: &Path, rel: &str, ty: CsvType, tn: &str, out: &mut String) {
    out.push_str(&format!("FILE {rel} {tn}\n"));
    match csv::read_csv(path, ty) {
        Err(_) => out.push_str("ERR\n"),
        Ok(r) => {
            for (k, v) in &r.meta { out.push_str(&format!("meta {} {}\n", hx(k), v.iter().map(|x| hx(x)).collect::<Vec<_>>().join(" "))); }
            out.push_str(&format!("names {}\n", r.names.iter().map(|x| hx(x)).collect::<Vec<_>>().join(" ")));
            out.push_str(&format!("units {}\n", r.units.iter().map(|x| hx(x)).collect::<Vec<_>>().join(" ")));
            out.push_str(&format!("time {}\n", r.time.iter().map(|x| bits(*x)).collect::<Vec<_>>().join(" ")));
            for c in &r.data { out.push_str(&format!("col {} {}\n", c.len(), hexs(&raw_of(c)))); }
        }
    }
}

#[test]
fn csv_matches_julia() {
    let Some(root) = dir() else { eprintln!("csv oracle missing, skipped"); return };
    let meta = LdMeta {
        driver: "Zoë \"Q\", Müller".into(), vehicle: "Car, 1".into(), venue: "Ring".into(), date: "24/11/2026".into(), time: "13:45:09".into(),
        short_comment: "c".into(), session: "Race".into(), vehicle_comment: "vc".into(), ..LdMeta::default()
    };
    let mut files = Vec::new();
    let mut bytes = 0usize;
    let mut mism = Vec::new();
    let mut names: Vec<_> = std::fs::read_dir(&root).unwrap().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    names.sort();
    for d in &names {
        let rel = format!("{}/out.csv", d.file_name().unwrap().to_string_lossy());
        files.push((d.join("out.csv"), rel.clone()));
        let Ok(dump) = std::fs::read_to_string(d.join("dump.txt")) else { continue };
        let (mut rate, mut nm, mut un, mut bc, mut cols) = (Rate::Int(0), vec![], vec![], vec![], vec![]);
        for l in dump.lines() {
            let f: Vec<&str> = l.split(' ').collect();
            match f[0] {
                "rate" => rate = if f[1] == "i" { Rate::Int(f[2].parse().unwrap()) } else { Rate::Float(f64::from_bits(u64::from_str_radix(f[2], 16).unwrap())) },
                "names" => nm = f[1..].iter().filter(|x| !x.is_empty()).map(|x| unhx(x)).collect(),
                "units" => un = f[1..].iter().filter(|x| !x.is_empty()).map(|x| unhx(x)).collect::<Vec<_>>(),
                "beacons" => bc = f[1..].iter().filter(|x| !x.is_empty()).map(|x| f64::from_bits(u64::from_str_radix(x, 16).unwrap())).collect::<Vec<_>>(),
                "col" => cols.push(data_from(f[1], &unhex_bytes(f.get(3).copied().unwrap_or("")))),
                _ => {}
            }
        }
        let got = csv::write_csv_string(&meta, rate, &nm, &un, &cols, &bc).unwrap();
        let want = std::fs::read(d.join("out.csv")).unwrap();
        bytes += want.len();
        if got.as_bytes() != want.as_slice() {
            let (g, w): (Vec<&str>, Vec<&str>) = (got.lines().collect(), String::from_utf8_lossy(&want).lines().map(|_| "").collect());
            let _ = w;
            let wtxt = String::from_utf8_lossy(&want).to_string();
            let wl: Vec<&str> = wtxt.lines().collect();
            if let Some(i) = g.iter().zip(wl.iter()).position(|(a, b)| a != b) { eprintln!("first diff {rel} line {}:\n  rust  {}\n  julia {}", i + 1, g[i], wl[i]); }
            mism.push(format!("write {rel}"));
        }
    }
    let mut got = String::new();
    for (p, rel) in &files { for (ty, tn) in [(CsvType::F64, "F64"), (CsvType::F32, "F32"), (CsvType::I16, "I16"), (CsvType::I32, "I32")] { read_dump(p, rel, ty, tn, &mut got); } }
    let want = std::fs::read_to_string(root.join("csv_read.txt")).unwrap();
    let (gl, wl): (Vec<&str>, Vec<&str>) = (got.lines().collect(), want.lines().collect());
    let mut rd = 0;
    for (a, b) in gl.iter().zip(wl.iter()) { if a != b { rd += 1; if rd < 4 { eprintln!("read diff:\n  rust  {}\n  julia {}", &a[..a.len().min(200)], &b[..b.len().min(200)]); } } }
    if gl.len() != wl.len() { rd += 1; }
    eprintln!("CSV: {} write cases, {} bytes compared, {} write mismatches; {} files x 4 types read, {} differing lines", names.iter().filter(|d| d.join("dump.txt").exists()).count(), bytes, mism.len(), files.len(), rd);
    assert!(mism.is_empty() && rd == 0, "{mism:?}");
}
