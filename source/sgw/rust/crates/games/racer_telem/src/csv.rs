// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::f16::{f16_bits_to_f64, f64_to_f16_bits};
use crate::ld::{LdData, LdMeta};
use racer_data::jfmt::{f32_string, f64_string, tryparse_f32, tryparse_f64, tryparse_int};
use std::path::Path;

pub const CSV_FORMAT_NAME: &str = "Telemetry CSV File";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Rate { Int(i64), Float(f64) }
impl Rate {
    fn hz(self) -> f64 { match self { Rate::Int(i) => i as f64, Rate::Float(f) => f } }
    fn text(self) -> String { match self { Rate::Int(i) => i.to_string(), Rate::Float(f) => f64_string(f) } }
}

fn f16_digits(h: u16) -> (String, i32) {
    let v = f16_bits_to_f64(h).abs();
    for p in 0..=5 {
        let s = format!("{:.*e}", p, v);
        let back: f64 = s.parse().unwrap();
        if f64_to_f16_bits(back) == h & 0x7fff { return split_sci(&s); }
    }
    split_sci(&format!("{:e}", v))
}
fn split_sci(s: &str) -> (String, i32) {
    let (m, e) = s.split_once('e').unwrap();
    (m.replace('.', ""), e.parse().unwrap())
}

fn f16_string(h: u16) -> String {
    let v = f16_bits_to_f64(h);
    if v.is_nan() || v.is_infinite() || v == 0.0 { return f64_string(v); }
    let (d, e) = f16_digits(h);
    let d = d.trim_end_matches('0');
    let d = if d.is_empty() { "0" } else { d };
    let mut o = String::new();
    if v < 0.0 { o.push('-'); }
    if (-4..=2).contains(&e) {
        if e >= 0 {
            let ip = (e + 1) as usize;
            let mut digs = d.to_string();
            while digs.len() < ip { digs.push('0'); }
            o.push_str(&digs[..ip]);
            o.push('.');
            o.push_str(if digs.len() > ip { &digs[ip..] } else { "0" });
        } else {
            o.push_str("0.");
            for _ in 0..(-e - 1) { o.push('0'); }
            o.push_str(d);
        }
    } else {
        o.push_str(&d[..1]);
        o.push('.');
        o.push_str(if d.len() > 1 { &d[1..] } else { "0" });
        o.push_str(&format!("e{e}"));
    }
    o
}

fn numtext(d: &LdData, i: usize) -> String {
    match d {
        LdData::I16(v) => v[i].to_string(),
        LdData::I32(v) => v[i].to_string(),
        LdData::F16(v) => if f16_bits_to_f64(v[i]).is_nan() { String::new() } else { f16_string(v[i]) },
        LdData::F32(v) => if v[i].is_nan() { String::new() } else { f32_string(v[i]) },
        LdData::F64(v) => if v[i].is_nan() { String::new() } else { f64_string(v[i]) },
    }
}

fn csvq(s: &str) -> String { format!("\"{}\"", s.replace('"', "\"\"")) }

fn round6(x: f64) -> f64 {
    let y = (x * 1e6).round_ties_even() / 1e6;
    if y.is_finite() { y } else { x }
}

pub fn write_csv_string(meta: &LdMeta, rate: Rate, names: &[String], units: &[String], columns: &[LdData], beacons: &[f64]) -> Result<String, String> {
    let nc = columns.len();
    if !(names.len() == nc && nc == units.len()) { return Err("CSV log: names / units / columns differ in number".into()); }
    let n = if nc == 0 { 0 } else { columns[0].len() };
    if !columns.iter().all(|c| c.len() == n) { return Err("CSV log: columns differ in length (one rate per file)".into()); }
    let hz = rate.hz();
    let dur = if n == 0 { 0.0 } else { (n - 1) as f64 / hz };
    let mut o = String::new();
    let mut row = |cells: &[&str]| { o.push_str(&cells.iter().map(|c| csvq(c)).collect::<Vec<_>>().join(",")); o.push('\n'); };
    let durs = f64_string(dur);
    let bs = beacons.iter().map(|b| f64_string(*b)).collect::<Vec<_>>().join(",");
    row(&["Format", CSV_FORMAT_NAME, "", "", "Workbook", ""]);
    row(&["Venue", &meta.venue, "", "", "Worksheet", ""]);
    row(&["Vehicle", &meta.vehicle, "", "", "Vehicle Desc", &meta.vehicle_comment]);
    row(&["Driver", &meta.driver, "", "", "Engine ID", ""]);
    row(&["Device", &meta.device_type, "", "", "Session", &meta.session]);
    row(&["Comment", &meta.short_comment, "", "", "Origin Time", "0", "s"]);
    row(&["Log Date", &meta.date, "", "", "Start Time", "0", "s"]);
    row(&["Log Time", &meta.time, "", "", "End Time", &durs, "s"]);
    row(&["Sample Rate", &rate.text(), "Hz", "", "Duration", &durs, "s"]);
    row(&["Range", "entire outing", "", "", "Beacon Markers", &bs]);
    o.push_str("\n\n");
    let mut h: Vec<&str> = vec!["Time"]; h.extend(names.iter().map(|s| s.as_str()));
    let mut u: Vec<&str> = vec!["s"]; u.extend(units.iter().map(|s| s.as_str()));
    let (hr, ur) = (h, u);
    o.push_str(&hr.iter().map(|c| csvq(c)).collect::<Vec<_>>().join(",")); o.push('\n');
    o.push_str(&ur.iter().map(|c| csvq(c)).collect::<Vec<_>>().join(",")); o.push('\n');
    o.push_str("\n\n");
    for i in 0..n {
        o.push_str(&csvq(&f64_string(round6(i as f64 / hz))));
        for c in columns { o.push(','); o.push_str(&csvq(&numtext(c, i))); }
        o.push('\n');
    }
    Ok(o)
}

pub fn write_csv(path: &Path, meta: &LdMeta, rate: Rate, names: &[String], units: &[String], columns: &[LdData], beacons: &[f64]) -> Result<(), String> {
    let s = write_csv_string(meta, rate, names, units, columns, beacons)?;
    std::fs::write(path, s).map_err(|e| format!("{}: {e}", path.display()))
}

#[derive(Debug, Clone, PartialEq)]
pub struct CsvLog {
    pub meta: Vec<(String, Vec<String>)>,
    pub names: Vec<String>,
    pub units: Vec<String>,
    pub time: Vec<f64>,
    pub data: Vec<LdData>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CsvType { F64, F32, I16, I32 }

fn splitcsv(line: &str) -> Result<Vec<String>, String> {
    let mut cells = Vec::new();
    let mut buf = String::new();
    let mut q = false;
    let cs: Vec<char> = line.trim_end_matches(['\r', '\n']).chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '"' {
            if q && i + 1 < cs.len() && cs[i + 1] == '"' { buf.push('"'); i += 1; } else { q = !q; }
        } else if c == ',' && !q {
            cells.push(std::mem::take(&mut buf));
        } else {
            buf.push(c);
        }
        i += 1;
    }
    if q { return Err(format!("CSV log: unbalanced quote in \"{line}\"")); }
    cells.push(buf);
    Ok(cells)
}

enum Col { F64(Vec<f64>), F32(Vec<f32>), I16(Vec<i16>), I32(Vec<i32>) }

pub fn read_csv_str(text: &str, what: &str, ty: CsvType) -> Result<CsvLog, String> {
    let e = |m: String| Err(format!("CSV log {what}: {m}"));
    let lines: Vec<&str> = text.lines().collect();
    if !(lines.is_empty() || lines[0].starts_with(&format!("\"Format\",\"{CSV_FORMAT_NAME}\""))) { return e("no Format line".into()); }
    let mut meta = Vec::new();
    let mut i = 0;
    while i < lines.len() && !crate::strip(lines[i]).is_empty() {
        let mut c = splitcsv(lines[i])?;
        let k = c.remove(0);
        meta.push((k, c));
        i += 1;
    }
    while i < lines.len() && crate::strip(lines[i]).is_empty() { i += 1; }
    if i + 1 >= lines.len() { return e("no channel header".into()); }
    let hdr = splitcsv(lines[i])?;
    let uni = splitcsv(lines[i + 1])?;
    i += 2;
    if hdr.is_empty() || hdr[0] != "Time" { return e("header row does not start with Time".into()); }
    if uni.len() != hdr.len() { return e(format!("units row has {} cells, header {}", uni.len(), hdr.len())); }
    let nc = hdr.len() - 1;
    let mut time = Vec::new();
    let mut cols: Vec<Col> = (0..nc).map(|_| match ty { CsvType::F64 => Col::F64(vec![]), CsvType::F32 => Col::F32(vec![]), CsvType::I16 => Col::I16(vec![]), CsvType::I32 => Col::I32(vec![]) }).collect();
    for l in &lines[i..] {
        if crate::strip(l).is_empty() { continue; }
        let c = splitcsv(l)?;
        if c.len() != nc + 1 { return e(format!("row with {} cells, header has {}", c.len(), nc + 1)); }
        let Some(t) = tryparse_f64(&c[0]) else { return e(format!("bad time \"{}\"", c[0])) };
        time.push(t);
        for j in 0..nc {
            let s = &c[j + 1];
            let bad = || Err(format!("CSV log {what}: bad value \"{s}\" in {}", hdr[j + 1]));
            match &mut cols[j] {
                Col::F64(v) => if s.is_empty() { v.push(f64::NAN) } else { match tryparse_f64(s) { Some(x) => v.push(x), None => return bad() } },
                Col::F32(v) => if s.is_empty() { v.push(f32::NAN) } else { match tryparse_f32(s) { Some(x) => v.push(x), None => return bad() } },
                Col::I16(v) => if s.is_empty() { return e("empty cell in an integer column".into()) } else { match tryparse_int::<i16>(s) { Some(x) => v.push(x), None => return bad() } },
                Col::I32(v) => if s.is_empty() { return e("empty cell in an integer column".into()) } else { match tryparse_int::<i32>(s) { Some(x) => v.push(x), None => return bad() } },
            }
        }
    }
    let data = cols.into_iter().map(|c| match c { Col::F64(v) => LdData::F64(v), Col::F32(v) => LdData::F32(v), Col::I16(v) => LdData::I16(v), Col::I32(v) => LdData::I32(v) }).collect();
    Ok(CsvLog { meta, names: hdr[1..].to_vec(), units: uni[1..].to_vec(), time, data })
}

pub fn read_csv(path: &Path, ty: CsvType) -> Result<CsvLog, String> {
    let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let s = String::from_utf8(b).map_err(|_| format!("{}: not UTF-8", path.display()))?;
    read_csv_str(&s, &path.display().to_string(), ty)
}
