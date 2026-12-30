// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::f16::f64_to_f16_bits;
use crate::ld::{write_ld, LdChannel, LdData, LdFile, LdMeta};
use crate::ldx::{write_ldx, LdxInfo};
use crate::session::{write_session_text, Sections};
use racer_data::setup_text::{setup_doc, write_setup_text, Params};
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SampleType { I16, I32, F16, F32, F64 }

#[derive(Debug, Clone, PartialEq)]
pub struct DriveChannel {
    pub name: String,
    pub ty: SampleType,
    pub k: usize,
    pub unit: String,
}

fn parse_type(s: &str) -> Option<SampleType> {
    Some(match s { "int16" => SampleType::I16, "int32" => SampleType::I32, "float16" => SampleType::F16, "float32" => SampleType::F32, "float64" => SampleType::F64, _ => return None })
}

pub fn parse_channels(text: &str, path: &str) -> Result<Vec<DriveChannel>, String> {
    let mut out: Vec<DriveChannel> = Vec::new();
    for (i, l) in text.lines().enumerate() {
        let ln = i + 1;
        if crate::strip(l).is_empty() || l.starts_with('#') { continue; }
        let f: Vec<&str> = l.split('|').map(crate::strip).collect();
        if f.len() != 4 { return Err(format!("{path}:{ln}: expected 4 fields")); }
        let ty = parse_type(f[1]).ok_or_else(|| format!("{path}:{ln}: unknown type {}", f[1]))?;
        let k: usize = f[2].parse().map_err(|_| format!("{path}:{ln}: bad samples per row"))?;
        out.push(DriveChannel { name: f[0].into(), ty, k, unit: f[3].into() });
    }
    let mut names: Vec<&str> = out.iter().map(|c| c.name.as_str()).collect();
    names.sort();
    if names.windows(2).any(|w| w[0] == w[1]) { return Err(format!("{path}: a channel is listed twice")); }
    Ok(out)
}

pub const JULIA_CHANNELS: &str = include_str!("drive_log_channels.txt");
pub fn julia_channels() -> Vec<DriveChannel> { parse_channels(JULIA_CHANNELS, "drive_log_channels.txt").expect("the shipped channel table") }

pub fn read_channels(path: &Path) -> Result<Vec<DriveChannel>, String> {
    let s = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse_channels(&s, &path.display().to_string())
}

fn conv_int(x: f64, lo: f64, hi: f64) -> f64 {
    if x.is_nan() { 0.0 } else { x.clamp(lo, hi).round_ties_even() }
}

static JULIA_FASTEST_FORMAT: AtomicBool = AtomicBool::new(false);
pub fn set_compat_julia_fastest_format(on: bool) { JULIA_FASTEST_FORMAT.store(on, Ordering::Relaxed); }

pub fn fastest_seconds_text(r: f64) -> String {
    if JULIA_FASTEST_FORMAT.load(Ordering::Relaxed) { let s = jl_f64(r); format!("{}{}", "0".repeat(6usize.saturating_sub(s.len())), s) } else { format!("{r:06.3}") }
}

pub type Row = Vec<(String, f64)>;

pub struct DriveResult { pub dropped: Vec<String> }

fn jl_f64(x: f64) -> String { format!("{x:?}") }

fn round3(x: f64) -> f64 {
    let y = (x * 1000.0).round_ties_even() / 1000.0;
    if y.is_finite() { y } else { x }
}

fn fld60(t: f64) -> f64 { ((t - t % 60.0) / 60.0).round_ties_even() }

pub fn write_drive_log(base: &Path, rows: &[Row], tick: i64, meta: &LdMeta, setup: Option<&Params>, session: Option<&Sections>, chans: &[DriveChannel]) -> Result<DriveResult, String> {
    let idx: HashMap<&str, usize> = chans.iter().enumerate().map(|(i, c)| (c.name.as_str(), i)).collect();
    let mut unknown: BTreeSet<String> = BTreeSet::new();
    for r in rows { for (k, _) in r { if !idx.contains_key(k.as_str()) { unknown.insert(k.clone()); } } }
    if !unknown.is_empty() {
        eprintln!("DriveLog: channel(s) not in the table, not written: {}", unknown.iter().cloned().collect::<Vec<_>>().join(", "));
    }
    let n = rows.len();
    let mut data: Vec<LdData> = chans.iter().map(|c| {
        let m = n * c.k;
        match c.ty { SampleType::I16 => LdData::I16(vec![0; m]), SampleType::I32 => LdData::I32(vec![0; m]), SampleType::F16 => LdData::F16(vec![0; m]),
                     SampleType::F32 => LdData::F32(vec![0.0; m]), SampleType::F64 => LdData::F64(vec![0.0; m]) }
    }).collect();
    for (r, row) in rows.iter().enumerate() {
        for (name, v) in row {
            let Some(&i) = idx.get(name.as_str()) else { continue };
            let k = chans[i].k;
            for j in 0..k {
                let at = r * k + j;
                match &mut data[i] {
                    LdData::I16(d) => d[at] = conv_int(*v, -32768.0, 32767.0) as i16,
                    LdData::I32(d) => d[at] = conv_int(*v, -2147483648.0, 2147483647.0) as i32,
                    LdData::F16(d) => d[at] = f64_to_f16_bits(*v),
                    LdData::F32(d) => d[at] = *v as f32,
                    LdData::F64(d) => d[at] = *v,
                }
            }
        }
    }
    let beacons = {
        let mut b: Vec<f64> = Vec::new();
        if let Some(&li) = idx.get("lap") {
            let k = chans[li].k;
            for r in 2..=n { if data[li].get_f64((r - 1) * k) > data[li].get_f64((r - 2) * k) { b.push((r - 1) as f64 / tick as f64); } }
        }
        b
    };
    let ld = LdFile { meta: meta.clone(), channels: chans.iter().zip(data).map(|(c, d)| LdChannel::new(&c.name, &c.unit, tick * c.k as i64, d)).collect() };
    if let Some(dir) = base.parent() { if !dir.as_os_str().is_empty() { std::fs::create_dir_all(dir).map_err(|e| e.to_string())?; } }
    let with = |ext: &str| { let mut s = base.as_os_str().to_owned(); s.push(ext); std::path::PathBuf::from(s) };
    write_ld(&with(".ld"), &ld)?;
    let mut det = vec![("Total Laps".to_string(), (beacons.len() + 1).to_string())];
    if beacons.len() >= 2 {
        let d: Vec<f64> = beacons.windows(2).map(|w| w[1] - w[0]).collect();
        let mut j = 0;
        for (i, x) in d.iter().enumerate() { if *x < d[j] { j = i; } }
        let t = d[j];
        let q = fld60(t);
        let r = round3(t - 60.0 * q);
        let s = fastest_seconds_text(r);
        det.push(("Fastest Time".into(), format!("{}:{}", q as i64, s)));
        det.push(("Fastest Lap".into(), (j + 2).to_string()));
    }
    write_ldx(&with(".ldx"), &LdxInfo { details: det, beacons })?;
    if let Some(pp) = setup {
        let bn = base.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let doc = setup_doc(pp)?;
        write_setup_text(&with(".setup.txt"), &doc, &format!("car setup of the drive {bn}")).map_err(|e| e.to_string())?;
    }
    if let Some(sec) = session {
        let bn = base.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        write_session_text(&with(".session.txt"), sec, &format!("session details of the drive {bn}"))?;
    }
    Ok(DriveResult { dropped: unknown.into_iter().collect() })
}
