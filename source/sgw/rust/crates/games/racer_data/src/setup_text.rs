// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::jfmt::{f32_string, f64_string, strip, tryparse_f32, tryparse_f64, tryparse_int};
use std::collections::HashSet;

pub const FORMAT_LINE: &str = "julia-racer-setup 1";
pub const CORNERS: [&str; 4] = ["LF", "RF", "LR", "RR"];
pub const CL_SEC: &str = "classic file";
const CL_PAYLOAD: usize = 249;
pub const SECTION_ORDER: [&str; 7] = ["car", "chassis", "drivetrain", "corner LF", "corner RF", "corner LR", "corner RR"];

pub type Entry = (String, String, String);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetupDoc {
    pub sections: Vec<(String, Vec<Entry>)>,
}

impl SetupDoc {
    fn section_idx(&mut self, name: &str) -> usize {
        if let Some(i) = self.sections.iter().position(|p| p.0 == name) {
            return i;
        }
        self.sections.push((name.to_string(), Vec::new()));
        self.sections.len() - 1
    }
    fn section(&mut self, name: &str) -> &mut Vec<Entry> {
        let i = self.section_idx(name);
        &mut self.sections[i].1
    }
    fn has_section(&self, name: &str) -> bool {
        self.sections.iter().any(|p| p.0 == name)
    }
    pub fn get(&self, sec: &str, key: &str) -> Result<&str, String> {
        let s = self.sections.iter().find(|p| p.0 == sec).ok_or_else(|| format!("setup: no section [{sec}]"))?;
        let e = s.1.iter().find(|e| e.0 == key).ok_or_else(|| format!("setup: [{sec}] has no {key}"))?;
        Ok(&e.1)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Num,
    Corner,
    Str,
    Gears,
    Shock,
}
const SCHEMA: [(&str, &str, &str, &str, Kind); 28] = [
    ("corner_weight_N", "corner", "corner_weight", "N", Kind::Corner),
    ("spring_rate_Npmm", "corner", "spring_rate", "N/mm", Kind::Corner),
    ("ride_height_mm", "corner", "ride_height", "mm", Kind::Corner),
    ("camber_deg", "corner", "camber", "deg", Kind::Corner),
    ("cold_pressure_kPa", "corner", "cold_pressure", "kPa", Kind::Corner),
    ("shock_defl_mm", "corner", "shock_static", "mm", Kind::Shock),
    ("packer_mm", "corner", "packer", "mm", Kind::Corner),
    ("perch_mm", "corner", "perch_offset", "mm", Kind::Corner),
    ("brake_bias_pct", "chassis", "brake_bias", "%", Kind::Num),
    ("steering_ratio", "chassis", "steering_ratio", "ratio", Kind::Num),
    ("cross_weight_pct", "chassis", "cross_weight", "%", Kind::Num),
    ("final_drive", "drivetrain", "final_drive", "ratio", Kind::Num),
    ("gear_ratios", "drivetrain", "gear", "ratio", Kind::Gears),
    ("diff_preload_Nm", "drivetrain", "diff_preload", "Nm", Kind::Num),
    ("diff_drive_ramp", "drivetrain", "diff_drive_ramp", "deg", Kind::Num),
    ("diff_coast_ramp", "drivetrain", "diff_coast_ramp", "deg", Kind::Num),
    ("diff_plates", "drivetrain", "diff_plates", "count", Kind::Num),
    ("toe_front_mm", "chassis", "toe_front", "mm", Kind::Num),
    ("toe_rear_mm", "chassis", "toe_rear", "mm", Kind::Num),
    ("arb_front", "chassis", "arb_front", "setting", Kind::Str),
    ("arb_rear", "chassis", "arb_rear", "setting", Kind::Str),
    ("bump_clicks", "corner", "bump", "clicks", Kind::Corner),
    ("rebound_clicks", "corner", "rebound", "clicks", Kind::Corner),
    ("fuel_L", "chassis", "fuel", "L", Kind::Num),
    ("idle_rpm", "car", "idle_rpm", "rpm", Kind::Num),
    ("redline_rpm", "car", "redline_rpm", "rpm", Kind::Num),
    ("shift_rpm", "car", "shift_rpm", "rpm", Kind::Num),
    ("n_gears", "car", "forward_gears", "count", Kind::Num),
];
const SCHEMA_LAST: (&str, &str, &str, &str, Kind) = ("fuel_kg_per_L", "car", "fuel_density", "kg/L", Kind::Num);

fn schema() -> impl Iterator<Item = &'static (&'static str, &'static str, &'static str, &'static str, Kind)> {
    SCHEMA.iter().chain(std::iter::once(&SCHEMA_LAST))
}

#[derive(Clone, Debug, PartialEq)]
pub enum PVal {
    Num(f64),
    Str(String),
    Gears(Vec<f64>),
    Corner([f64; 4]),
    Shock([(f64, f64); 4]),
}
pub type Params = Vec<(&'static str, PVal)>;

pub fn setup_doc(pp: &Params) -> Result<SetupDoc, String> {
    let mut doc = SetupDoc::default();
    for s in SECTION_ORDER {
        doc.section(s);
    }
    for &(f, sec, key, unit, kind) in schema() {
        let v = &pp.iter().find(|p| p.0 == f).ok_or("setup: missing field")?.1;
        match (kind, v) {
            (Kind::Num, PVal::Num(x)) => doc.section(sec).push((key.into(), f64_string(*x), unit.into())),
            (Kind::Str, PVal::Str(s)) => {
                if s.contains('#') || s.contains('\n') {
                    return Err(format!("setup: {key} text may not hold '#' or a newline"));
                }
                doc.section(sec).push((key.into(), s.clone(), unit.into()))
            }
            (Kind::Gears, PVal::Gears(g)) => {
                for (i, x) in g.iter().enumerate() {
                    doc.section(sec).push((format!("gear_{}", i + 1), f64_string(*x), unit.into()));
                }
            }
            (Kind::Corner, PVal::Corner(c)) => {
                for (i, n) in CORNERS.iter().enumerate() {
                    doc.section(&format!("corner {n}")).push((key.into(), f64_string(c[i]), unit.into()));
                }
            }
            (Kind::Shock, PVal::Shock(c)) => {
                for (i, n) in CORNERS.iter().enumerate() {
                    let s = doc.section(&format!("corner {n}"));
                    s.push(("shock_static".into(), f64_string(c[i].0), unit.into()));
                    s.push(("shock_max".into(), f64_string(c[i].1), unit.into()));
                }
            }
            _ => return Err("setup: field of the wrong type".into()),
        }
    }
    Ok(doc)
}

fn fnum(s: &str, what: &str) -> Result<f64, String> {
    tryparse_f64(s).ok_or_else(|| format!("setup: {what} = \"{s}\" is not a number"))
}

pub fn setup_params_of(doc: &SetupDoc) -> Result<Params, String> {
    let mut vals: Params = Vec::new();
    for &(f, sec, key, _unit, kind) in schema() {
        let v = match kind {
            Kind::Num => PVal::Num(fnum(doc.get(sec, key)?, key)?),
            Kind::Str => PVal::Str(doc.get(sec, key)?.to_string()),
            Kind::Gears => {
                let es = &doc.sections.iter().find(|p| p.0 == sec).ok_or("setup: no section")?.1;
                let n = es.iter().filter(|e| e.0.starts_with("gear_")).count();
                if n == 0 {
                    return Err(format!("setup: [{sec}] has no gear_1"));
                }
                let mut g = Vec::new();
                for i in 1..=n {
                    let k = format!("gear_{i}");
                    g.push(fnum(doc.get(sec, &k)?, &k)?);
                }
                PVal::Gears(g)
            }
            Kind::Corner => {
                let mut c = [0.0; 4];
                for (i, n) in CORNERS.iter().enumerate() {
                    c[i] = fnum(doc.get(&format!("corner {n}"), key)?, key)?;
                }
                PVal::Corner(c)
            }
            Kind::Shock => {
                let mut c = [(0.0, 0.0); 4];
                for (i, n) in CORNERS.iter().enumerate() {
                    let s = format!("corner {n}");
                    let a = fnum(doc.get(&s, "shock_static")?, "shock_static")?;
                    let b = fnum(doc.get(&s, "shock_max")?, "shock_max")?;
                    c[i] = (a, b);
                }
                PVal::Shock(c)
            }
        };
        vals.push((f, v));
    }
    Ok(vals)
}

#[derive(Clone, Copy, PartialEq)]
enum Ty {
    F32,
    I32,
    U8,
}
impl Ty {
    fn size(self) -> usize {
        match self {
            Ty::U8 => 1,
            _ => 4,
        }
    }
}
const L4: [&str; 4] = ["LF", "RF", "LR", "RR"];
const GEARS9: [&str; 9] = ["R", "N", "1", "2", "3", "4", "5", "6", "final"];
const CL_FIELDS: [(&str, usize, Ty, &str, &[&str]); 19] = [
    ("ratio", 0x0C, Ty::F32, "ratio", &GEARS9),
    ("gear_index", 0x30, Ty::I32, "index", &GEARS9),
    ("ramp", 0x54, Ty::F32, "deg", &["coast", "power"]),
    ("pressure", 0x5C, Ty::F32, "psi", &L4),
    ("wheel_rate", 0x6C, Ty::F32, "lb/in", &L4),
    ("bump", 0x7C, Ty::I32, "clicks", &L4),
    ("rebound", 0x8C, Ty::I32, "clicks", &L4),
    ("camber", 0x9C, Ty::F32, "deg", &L4),
    ("const_a", 0xAC, Ty::F32, "raw", &["1", "2", "3", "4"]),
    ("const_b", 0xBC, Ty::F32, "raw", &["1", "2", "3", "4"]),
    ("bump_rubber", 0xCC, Ty::F32, "in", &L4),
    ("toe", 0xDC, Ty::F32, "in", &["front", "rear"]),
    ("arb", 0xE4, Ty::F32, "lb/in", &["front", "rear"]),
    ("ride", 0xEC, Ty::F32, "in", &["front", "rear"]),
    ("clutches", 0xF4, Ty::I32, "count", &[""]),
    ("fuel", 0xF8, Ty::F32, "gal", &[""]),
    ("steering_ratio", 0xFC, Ty::F32, "ratio", &[""]),
    ("brake_bias", 0x100, Ty::I32, "%", &[""]),
    ("flag", 0x104, Ty::U8, "raw", &[""]),
];

fn clkey(k: &str, s: &str) -> String {
    if s.is_empty() { k.to_string() } else { format!("{k}_{s}") }
}
fn cl_unit(key: &str) -> Option<&'static str> {
    for &(k, _, _, u, ss) in &CL_FIELDS {
        for s in ss {
            if clkey(k, s) == key {
                return Some(u);
            }
        }
    }
    None
}

fn hex_lower(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn hex2bytes(s: &str) -> Result<Vec<u8>, String> {
    if s.len() % 2 != 0 {
        return Err("hex2bytes: odd length".into());
    }
    let mut out = Vec::new();
    for i in (0..s.len()).step_by(2) {
        out.push(u8::from_str_radix(s.get(i..i + 2).ok_or("hex2bytes: bad digit")?, 16).map_err(|_| "hex2bytes: bad digit".to_string())?);
    }
    Ok(out)
}

fn default_tail(n: usize) -> Vec<u8> {
    vec![b' '; n.wrapping_neg() & 3]
}

fn rd_i32(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

pub fn classic_import(b: &[u8]) -> Result<SetupDoc, String> {
    if !(b.len() >= 12 && &b[0..4] == b"PGTS") {
        return Err("classic setup: no 'PGTS' header".into());
    }
    let ver = rd_i32(b, 4);
    let plen = rd_i32(b, 8) as i64;
    if plen < CL_PAYLOAD as i64 {
        return Err(format!("classic setup: payload of {plen} bytes, shorter than the {CL_PAYLOAD}-byte field block"));
    }
    if (b.len() as i64) < 12 + plen {
        return Err("classic setup: file shorter than its payload".into());
    }
    let plen = plen as usize;
    let mut doc = SetupDoc::default();
    let sec = doc.section(CL_SEC);
    sec.push(("version".into(), ver.to_string(), "count".into()));
    for &(k, off, ty, u, ss) in &CL_FIELDS {
        for (i, s) in ss.iter().enumerate() {
            let o = off + i * ty.size();
            let text = match ty {
                Ty::F32 => {
                    let bits = u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
                    let x = f32::from_bits(bits);
                    if x.is_nan() { format!("0x{bits:08x}") } else { f32_string(x) }
                }
                Ty::I32 => rd_i32(b, o).to_string(),
                Ty::U8 => b[o].to_string(),
            };
            sec.push((clkey(k, s), text, u.into()));
        }
    }
    let extra = &b[12 + CL_PAYLOAD..12 + plen];
    if !extra.is_empty() {
        sec.push(("extra".into(), hex_lower(extra), "hex".into()));
    }
    let tail = &b[12 + plen..];
    if tail != default_tail(12 + plen).as_slice() {
        sec.push(("tail".into(), hex_lower(tail), "hex".into()));
    }
    Ok(doc)
}

pub fn classic_export(doc: &SetupDoc) -> Result<Vec<u8>, String> {
    if !doc.has_section(CL_SEC) {
        return Err(format!("classic setup: the document has no [{CL_SEC}] section"));
    }
    let g = |k: &str| doc.get(CL_SEC, k);
    let es = &doc.sections.iter().find(|p| p.0 == CL_SEC).unwrap().1;
    let has = |k: &str| es.iter().any(|e| e.0 == k);
    let extra = if has("extra") { hex2bytes(g("extra")?)? } else { Vec::new() };
    let plen = CL_PAYLOAD + extra.len();
    let mut b = vec![0u8; 12 + plen];
    b[0..4].copy_from_slice(b"PGTS");
    let ver = tryparse_int::<i32>(g("version")?).ok_or("ArgumentError: version is not an Int32")?;
    b[4..8].copy_from_slice(&ver.to_le_bytes());
    b[8..12].copy_from_slice(&(plen as i32).to_le_bytes());
    for &(k, off, ty, _u, ss) in &CL_FIELDS {
        for (i, s) in ss.iter().enumerate() {
            let key = clkey(k, s);
            let t = g(&key)?;
            let o = off + i * ty.size();
            let bad = || format!("classic setup: {key} = \"{t}\" is not a {}", match ty { Ty::F32 => "Float32", Ty::I32 => "Int32", Ty::U8 => "UInt8" });
            match ty {
                Ty::F32 => {
                    let v = if t.starts_with("0x") {
                        f32::from_bits(tryparse_int_hex_u32(t).ok_or_else(bad)?)
                    } else {
                        tryparse_f32(t).ok_or_else(bad)?
                    };
                    b[o..o + 4].copy_from_slice(&v.to_le_bytes());
                }
                Ty::I32 => b[o..o + 4].copy_from_slice(&tryparse_int::<i32>(t).ok_or_else(bad)?.to_le_bytes()),
                Ty::U8 => b[o] = tryparse_int::<u8>(t).ok_or_else(bad)?,
            }
        }
    }
    b[12 + CL_PAYLOAD..].copy_from_slice(&extra);
    let tail = if has("tail") { hex2bytes(g("tail")?)? } else { default_tail(b.len()) };
    b.extend_from_slice(&tail);
    Ok(b)
}

fn tryparse_int_hex_u32(t: &str) -> Option<u32> {
    u32::from_str_radix(strip(t).strip_prefix("0x")?, 16).ok()
}

fn expected_unit(sec: &str, key: &str) -> Option<&'static str> {
    if sec == CL_SEC {
        if key == "version" {
            return Some("count");
        }
        if key == "extra" || key == "tail" {
            return Some("hex");
        }
        return cl_unit(key);
    }
    let sname = if sec.starts_with("corner ") { "corner" } else { sec };
    for &(_f, s, k, u, kind) in schema() {
        if s != sname {
            continue;
        }
        if kind == Kind::Gears && is_gear_key(key) {
            return Some(u);
        }
        if kind == Kind::Shock && (key == "shock_static" || key == "shock_max") {
            return Some(u);
        }
        if k == key {
            return Some(u);
        }
    }
    None
}
fn is_gear_key(key: &str) -> bool {
    match key.strip_prefix("gear_") {
        Some(d) => d.as_bytes().first().is_some_and(|c| (b'1'..=b'9').contains(c)) && d.bytes().all(|c| c.is_ascii_digit()),
        None => false,
    }
}
fn is_section(s: &str) -> bool {
    SECTION_ORDER.contains(&s) || s == CL_SEC
}
fn is_cl_nan_hex(v: &str) -> bool {
    v.len() == 10 && v.starts_with("0x") && v[2..].bytes().all(|c| c.is_ascii_hexdigit())
}

fn rpad(s: &str, w: usize) -> String {
    let n = s.chars().count();
    let mut o = s.to_string();
    for _ in n..w {
        o.push(' ');
    }
    o
}

pub fn setup_text_string(doc: &SetupDoc, title: &str) -> String {
    let mut o = String::new();
    o.push_str(&format!("# {title}\n"));
    o.push_str("# One \"key = value  # unit\" per line; [corner LF/RF/LR/RR] = left front, right front, left rear, right rear.\n");
    o.push_str(&format!("format = {FORMAT_LINE}\n"));
    for (sec, es) in &doc.sections {
        if es.is_empty() {
            continue;
        }
        o.push_str(&format!("\n[{sec}]\n"));
        let w = es.iter().map(|e| e.0.chars().count()).max().unwrap();
        let wv = es.iter().map(|e| e.1.chars().count()).max().unwrap();
        for (k, v, u) in es {
            o.push_str(&format!("{} = {}  # {}\n", rpad(k, w), rpad(v, wv), u));
        }
    }
    o
}
pub const DEFAULT_TITLE: &str = "julia racer car setup";

pub fn write_setup_text(path: &std::path::Path, doc: &SetupDoc, title: &str) -> std::io::Result<()> {
    std::fs::write(path, setup_text_string(doc, title))
}

pub fn parse_setup_text(text: &str, source: &str) -> Result<SetupDoc, String> {
    let mut doc = SetupDoc::default();
    let mut sec = String::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut fmt = false;
    for (i, raw) in text.split('\n').enumerate() {
        let ln = i + 1;
        let line = raw.trim_end_matches(['\r', ' ', '\t']);
        let bad = |msg: &str| -> String { format!("{source}:{ln}: {msg}  [{line}]") };
        let s = strip(line);
        if s.is_empty() || s.starts_with('#') {
            continue;
        }
        if s.starts_with('[') {
            if !s.ends_with(']') {
                return Err(bad("section header without ']'"));
            }
            sec = strip(&s[1..s.len() - 1]).to_string();
            if !is_section(&sec) {
                return Err(bad(&format!("unknown section [{sec}]")));
            }
            if doc.has_section(&sec) {
                return Err(bad(&format!("section [{sec}] appears twice")));
            }
            doc.section(&sec);
            continue;
        }
        let k = s.find('=').ok_or_else(|| bad("no '='"))?;
        let key = strip(&s[..k]);
        let rest = &s[k + 1..];
        let h = rest.find('#');
        let val = strip(match h { Some(h) => &rest[..h], None => rest });
        let unit: String = match h {
            Some(h) => {
                let t = format!("{} ", strip(&rest[h + 1..]));
                t.split(' ').next().unwrap().to_string()
            }
            None => String::new(),
        };
        if key.is_empty() {
            return Err(bad("empty key"));
        }
        if val.is_empty() {
            return Err(bad("empty value"));
        }
        if sec.is_empty() {
            if key != "format" {
                return Err(bad(&format!("'{key}' before the first section (only 'format' may be there)")));
            }
            if val != FORMAT_LINE {
                return Err(bad(&format!("unknown format '{val}' (this reader knows '{FORMAT_LINE}')")));
            }
            fmt = true;
            continue;
        }
        let eu = expected_unit(&sec, key).ok_or_else(|| bad(&format!("unknown key '{key}' in [{sec}]")))?;
        if !unit.is_empty() && unit != eu {
            return Err(bad(&format!("'{key}' is in {eu}, the line says {unit}")));
        }
        if !(eu == "setting" || eu == "hex" || tryparse_f64(val).is_some() || (sec == CL_SEC && is_cl_nan_hex(val))) {
            return Err(bad(&format!("'{key}' = '{val}' is not a number")));
        }
        if !seen.insert((sec.clone(), key.to_string())) {
            return Err(bad(&format!("'{key}' appears twice in [{sec}]")));
        }
        doc.section(&sec).push((key.to_string(), val.to_string(), eu.to_string()));
    }
    if !fmt {
        return Err(format!("{source}: no 'format = {FORMAT_LINE}' line"));
    }
    Ok(doc)
}

pub fn read_setup_text(path: &std::path::Path) -> Result<SetupDoc, String> {
    let b = std::fs::read(path).map_err(|e| e.to_string())?;
    parse_setup_text(&String::from_utf8_lossy(&b), &path.to_string_lossy())
}
