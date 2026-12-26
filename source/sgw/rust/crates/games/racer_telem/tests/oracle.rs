// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_telem::drive::{self, DriveChannel, Row, SampleType};
use racer_telem::ld::{self, LdChannel, LdData, LdFile, LdMeta};
use racer_telem::ldx::{self, LdxInfo};
use racer_telem::session::{self, Sections};
use std::path::{Path, PathBuf};

fn oracle_dir() -> Option<PathBuf> {
    let d = std::env::var("RACER_TELEM_ORACLE").unwrap_or_else(|_| "/home/user/sgw/out/r3-telem/oracle".into());
    let p = PathBuf::from(d);
    if p.join("raw1/dump.txt").exists() { Some(p) } else { None }
}
fn unhx(s: &str) -> String {
    let h = s.strip_prefix('x').expect("x prefix");
    let b: Vec<u8> = (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap()).collect();
    String::from_utf8(b).unwrap()
}
fn unhex_bytes(h: &str) -> Vec<u8> { (0..h.len() / 2).map(|i| u8::from_str_radix(&h[2 * i..2 * i + 2], 16).unwrap()).collect() }

fn parse_meta(line: &str) -> LdMeta {
    let t: Vec<&str> = line.split(' ').collect();
    assert_eq!(t[0], "meta");
    let g = |k: &str| -> &str { let i = t.iter().position(|x| *x == k).unwrap(); t[i + 1] };
    LdMeta {
        driver: unhx(g("driver")), vehicle: unhx(g("vehicle")), venue: unhx(g("venue")), date: unhx(g("date")), time: unhx(g("time")),
        short_comment: unhx(g("short_comment")), event: unhx(g("event")), session: unhx(g("session")), comment: unhx(g("comment")),
        vehicle_type: unhx(g("vehicle_type")), vehicle_comment: unhx(g("vehicle_comment")), vehicle_weight: g("vehicle_weight").parse().unwrap(),
        device_type: unhx(g("device_type")), device_serial: g("device_serial").parse().unwrap(), device_version: g("device_version").parse().unwrap(), raw: vec![],
    }
}

fn data_from(ty: &str, raw: &[u8]) -> LdData {
    match ty {
        "Int16" => LdData::I16(raw.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()),
        "Int32" => LdData::I32(raw.chunks_exact(4).map(|c| i32::from_le_bytes(c.try_into().unwrap())).collect()),
        "Float16" => LdData::F16(raw.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect()),
        "Float32" => LdData::F32(raw.chunks_exact(4).map(|c| f32::from_bits(u32::from_le_bytes(c.try_into().unwrap()))).collect()),
        "Float64" => LdData::F64(raw.chunks_exact(8).map(|c| f64::from_bits(u64::from_le_bytes(c.try_into().unwrap()))).collect()),
        _ => panic!("type {ty}"),
    }
}

struct Tally { files: usize, bytes: usize, mismatches: Vec<String> }

fn compare(t: &mut Tally, case: &str, name: &str, got: &[u8], want_path: &Path) {
    let want = std::fs::read(want_path).unwrap();
    t.files += 1;
    t.bytes += want.len();
    if got != want.as_slice() {
        let at = got.iter().zip(want.iter()).position(|(a, b)| a != b).unwrap_or(got.len().min(want.len()));
        t.mismatches.push(format!("{case}/{name}: got {} bytes, want {}, first difference at {at}", got.len(), want.len()));
    }
}

fn sections_from(lines: &[&str]) -> Sections {
    let mut s: Sections = Vec::new();
    for l in lines {
        let f: Vec<&str> = l.split(' ').collect();
        match f[0] {
            "section" => s.push((unhx(f[1]), Vec::new())),
            "entry" => s.last_mut().unwrap().1.push((unhx(f[1]), unhx(f[2]))),
            _ => {}
        }
    }
    s
}

fn run_case(t: &mut Tally, dir: &Path, case: &str, scratch: &Path) {
    let text = std::fs::read_to_string(dir.join(case).join("dump.txt")).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let kind = lines[0].strip_prefix("kind ").unwrap();
    let meta = parse_meta(lines[1]);
    let cd = dir.join(case);
    let sec_lines: Vec<&str> = lines.iter().copied().filter(|l| l.starts_with("section ") || l.starts_with("entry ")).collect();
    let secs = sections_from(&sec_lines);
    if kind == "raw" {
        let mut chans = Vec::new();
        let mut beacons = Vec::new();
        let mut details = Vec::new();
        let mut title = String::new();
        for l in &lines[2..] {
            let f: Vec<&str> = l.split(' ').collect();
            match f[0] {
                "chan" => {
                    let raw = if f.len() > 11 { unhex_bytes(f[11]) } else { Vec::new() };
                    chans.push(LdChannel {
                        name: unhx(f[1]), short: unhx(f[2]), unit: unhx(f[3]), freq: f[4].parse().unwrap(), data: data_from(f[5], &raw),
                        shift: f[6].parse().unwrap(), mul: f[7].parse().unwrap(), scale: f[8].parse().unwrap(), dec: f[9].parse().unwrap(), raw: vec![],
                    });
                }
                "beacon" => beacons.push(f64::from_bits(u64::from_str_radix(f[1], 16).unwrap())),
                "detail" => details.push((unhx(f[1]), unhx(f[2]))),
                "title" => title = unhx(f[1]),
                _ => {}
            }
        }
        let b = ld::write_ld_bytes(&LdFile { meta, channels: chans }).unwrap();
        compare(t, case, "ld", &b, &cd.join("out.ld"));
        let x = ldx::write_ldx_string(&LdxInfo { details, beacons }).unwrap();
        compare(t, case, "ldx", x.as_bytes(), &cd.join("out.ldx"));
        let s = session::write_session_string(&secs, &title).unwrap();
        compare(t, case, "session.txt", s.as_bytes(), &cd.join("out.session.txt"));
    } else {
        let mut tick = 60;
        let mut setup: Option<racer_data::setup_text::Params> = None;
        let mut chans: Vec<DriveChannel> = Vec::new();
        let mut rows: Vec<Row> = Vec::new();
        for l in &lines[2..] {
            let f: Vec<&str> = l.split(' ').collect();
            match f[0] {
                "setup" => {
                    let doc = racer_data::setup_text::read_setup_text(Path::new(&l[6..])).unwrap();
                    setup = Some(racer_data::setup_text::setup_params_of(&doc).unwrap());
                }
                "tick" => tick = f[1].parse().unwrap(),
                "ctab" => chans.push(DriveChannel {
                    name: unhx(f[1]), k: f[3].parse().unwrap(), unit: unhx(f[4]),
                    ty: match f[2] { "Int16" => SampleType::I16, "Int32" => SampleType::I32, "Float16" => SampleType::F16, "Float32" => SampleType::F32, _ => SampleType::F64 },
                }),
                "row" => rows.push(f[2..].iter().map(|p| { let (k, v) = p.split_once(':').unwrap(); (unhx(k), f64::from_bits(u64::from_str_radix(v, 16).unwrap())) }).collect()),
                _ => {}
            }
        }
        let base = scratch.join(case).join("out");
        let r = drive::write_drive_log(&base, &rows, tick, &meta, setup.as_ref(), if secs.is_empty() { None } else { Some(&secs) }, &chans).unwrap();
        let dropped_line = lines.iter().find(|l| l.starts_with("dropped")).unwrap();
        let want_dropped: Vec<String> = dropped_line.split(' ').skip(1).filter(|x| !x.is_empty()).map(unhx).collect();
        assert_eq!(r.dropped, want_dropped, "{case} dropped names");
        for (ext, name) in [(".ld", "ld"), (".ldx", "ldx")] {
            let got = std::fs::read(format!("{}{ext}", base.display())).unwrap();
            compare(t, case, name, &got, &cd.join(format!("out{ext}")));
        }
        if setup.is_some() {
            let got = std::fs::read(format!("{}.setup.txt", base.display())).unwrap();
            compare(t, case, "setup.txt", &got, &cd.join("out.setup.txt"));
        }
        if !secs.is_empty() {
            let got = std::fs::read(format!("{}.session.txt", base.display())).unwrap();
            compare(t, case, "session.txt", &got, &cd.join("out.session.txt"));
        }
    }
}

#[test]
fn writer_matches_julia_byte_for_byte() {
    drive::set_compat_julia_fastest_format(true); ld::set_compat_cut_mid_char(true);
    let Some(dir) = oracle_dir() else { eprintln!("oracle dir missing, skipped"); return };
    let scratch = dir.parent().unwrap().join("rust_written");
    let mut cases: Vec<String> = std::fs::read_dir(&dir).unwrap().flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().to_string()).collect();
    cases.sort();
    let mut t = Tally { files: 0, bytes: 0, mismatches: Vec::new() };
    for c in &cases { run_case(&mut t, &dir, c, &scratch); }
    eprintln!("ORACLE writer: {} cases, {} files, {} bytes compared, {} mismatches", cases.len(), t.files, t.bytes, t.mismatches.len());
    for m in &t.mismatches { eprintln!("  {m}"); }
    assert!(t.mismatches.is_empty());
}
