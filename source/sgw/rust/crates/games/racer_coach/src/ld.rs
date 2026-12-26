// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::Path;

const HEAD_SIZE: usize = 1762;
const EVENT_SIZE: usize = 1154;
const VENUE_SIZE: usize = 1100;
const VEHICLE_SIZE: usize = 260;
const CHAN_SIZE: usize = 124;
const LD_MARKER: u32 = 0x40;

#[derive(Debug, Clone, Default)]
pub struct Meta {
    pub driver: String, pub vehicle: String, pub venue: String, pub date: String, pub time: String,
    pub short_comment: String, pub event: String, pub session: String, pub comment: String,
}

#[derive(Debug, Clone)]
pub struct Channel {
    pub name: String,
    pub short: String,
    pub unit: String,
    pub freq: u16,
    pub data: Vec<f64>,
}

#[derive(Debug, Clone)]
pub struct LdFile { pub meta: Meta, pub channels: Vec<Channel> }

impl LdFile {
    pub fn channel(&self, name: &str) -> Option<&Channel> { self.channels.iter().find(|c| c.name == name) }
}

fn u16_at(b: &[u8], o: usize) -> u16 { u16::from_le_bytes([b[o], b[o + 1]]) }
fn i16_at(b: &[u8], o: usize) -> i16 { i16::from_le_bytes([b[o], b[o + 1]]) }
fn u32_at(b: &[u8], o: usize) -> u32 { u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }
fn str_at(b: &[u8], o: usize, n: usize) -> Result<String, String> {
    if o + n > b.len() { return Err(format!("block at {o} runs past the end")); }
    let v = &b[o..o + n];
    let k = v.iter().position(|&c| c == 0).unwrap_or(n);
    Ok(String::from_utf8_lossy(&v[..k]).trim().to_string())
}
fn f16_to_f64(h: u16) -> f64 {
    let s = if h & 0x8000 != 0 { -1.0 } else { 1.0 };
    let e = ((h >> 10) & 0x1f) as i32; let m = (h & 0x3ff) as f64;
    match e { 0 => s * m * 2f64.powi(-24), 31 => if m == 0.0 { s * f64::INFINITY } else { f64::NAN },
              _ => s * (1.0 + m / 1024.0) * 2f64.powi(e - 15) }
}

pub fn read_ld(path: &Path) -> Result<LdFile, String> {
    let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let l = b.len();
    let err = |m: String| format!("data-logger .ld {}: {m}", path.display());
    if l < HEAD_SIZE { return Err(err(format!("{l} bytes, shorter than the header"))); }
    if u32_at(&b, 0) != LD_MARKER { return Err(err("bad marker".into())); }
    let meta_ptr = u32_at(&b, 8) as usize; let event_ptr = u32_at(&b, 36) as usize; let nhead = u32_at(&b, 86) as usize;
    let mut meta = Meta {
        driver: str_at(&b, 158, 64)?, vehicle: str_at(&b, 222, 64)?, venue: str_at(&b, 350, 64)?,
        date: str_at(&b, 94, 16)?, time: str_at(&b, 126, 16)?, short_comment: str_at(&b, 1572, 64)?, ..Default::default()
    };
    if event_ptr > 0 {
        if event_ptr + EVENT_SIZE > l { return Err(err("event block past the end".into())); }
        meta.event = str_at(&b, event_ptr, 64)?; meta.session = str_at(&b, event_ptr + 64, 64)?;
        meta.comment = str_at(&b, event_ptr + 128, 1024)?;
        let venue_ptr = u16_at(&b, event_ptr + 1152) as usize;
        if venue_ptr > 0 && venue_ptr + VENUE_SIZE > l { return Err(err("venue block past the end".into())); }
        if venue_ptr > 0 {
            let vp = u16_at(&b, venue_ptr + 1098) as usize;
            if vp > 0 && vp + VEHICLE_SIZE > l { return Err(err("vehicle block past the end".into())); }
        }
    }
    let mut chans = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut p = meta_ptr;
    while p != 0 {
        if !seen.insert(p) { return Err(err(format!("channel list loops at {p}"))); }
        if p + CHAN_SIZE > l { return Err(err(format!("channel descriptor at {p} past the end"))); }
        let nxt = u32_at(&b, p + 4) as usize; let dp = u32_at(&b, p + 8) as usize; let nd = u32_at(&b, p + 12) as usize;
        let (ta, tb) = (u16_at(&b, p + 18), u16_at(&b, p + 20));
        let name = str_at(&b, p + 32, 32)?;
        let size = match (ta, tb) { (7, 2) | (0 | 3 | 5, 2) => 2, (7, 4) | (0 | 3 | 5, 4) => 4, (8, 8) => 8,
                                    _ => return Err(err(format!("channel {name}: unknown sample type ({ta}, {tb})"))) };
        if dp + nd * size > l { return Err(err(format!("channel {name}: data past the end of the file"))); }
        let raw: Vec<f64> = (0..nd).map(|i| {
            let o = dp + i * size;
            match (ta, size) {
                (7, 2) => f16_to_f64(u16_at(&b, o)),
                (7, 4) => f32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as f64,
                (8, 8) => f64::from_le_bytes(b[o..o + 8].try_into().unwrap()),
                (_, 2) => i16_at(&b, o) as f64,
                _ => i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as f64,
            }
        }).collect();
        let (shift, mul, scale, dec) = (i16_at(&b, p + 24), i16_at(&b, p + 26), i16_at(&b, p + 28), i16_at(&b, p + 30));
        let data = if shift == 0 && mul == 1 && scale == 1 && dec == 0 { raw } else {
            raw.iter().map(|&r| (r / scale as f64 * 10f64.powi(-(dec as i32)) + shift as f64) * mul as f64).collect()
        };
        chans.push(Channel { name, short: str_at(&b, p + 64, 8)?, unit: str_at(&b, p + 72, 12)?, freq: u16_at(&b, p + 22), data });
        if chans.len() > 100_000 { return Err(err("implausible channel count".into())); }
        p = nxt;
    }
    if chans.len() != nhead { return Err(err(format!("header says {nhead} channels, the list has {}", chans.len()))); }
    Ok(LdFile { meta, channels: chans })
}

#[derive(Debug, Clone, Default)]
pub struct Ldx { pub details: Vec<(String, String)>, pub beacons: Vec<f64> }

fn attr(tag: &str, name: &str) -> Option<String> {
    let key = format!("{name}=\"");
    let i = tag.find(&key)? + key.len();
    let j = tag[i..].find('"')? + i;
    Some(tag[i..j].replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&"))
}

pub fn read_ldx(path: &Path) -> Result<Ldx, String> {
    let s = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if !s.contains("<LDXFile") { return Err(format!("data-logger .ldx {}: no LDXFile element", path.display())); }
    if !s.contains("</LDXFile>") { return Err(format!("data-logger .ldx {}: truncated", path.display())); }
    let mut x = Ldx::default();
    for (i, _) in s.match_indices("<Marker ") {
        let tag = &s[i..i + s[i..].find('>').unwrap_or(0)];
        let t = attr(tag, "Time").ok_or("marker without a Time")?;
        x.beacons.push(t.parse::<f64>().map_err(|_| format!("bad marker time {t}"))? / 1e6);
    }
    for (i, _) in s.match_indices("<String ") {
        let tag = &s[i..i + s[i..].find('>').unwrap_or(0)];
        if let (Some(k), Some(v)) = (attr(tag, "Id"), attr(tag, "Value")) { x.details.push((k, v)); }
    }
    Ok(x)
}
