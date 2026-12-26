// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::f16::f16_bits_to_f64;
use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

pub const HEAD_SIZE: usize = 1762;
pub const EVENT_SIZE: usize = 1154;
pub const VENUE_SIZE: usize = 1100;
pub const VEHICLE_SIZE: usize = 260;
pub const CHAN_SIZE: usize = 124;
pub const LD_MARKER: u32 = 0x40;

#[derive(Debug, Clone, PartialEq)]
pub struct LdMeta {
    pub driver: String,
    pub vehicle: String,
    pub venue: String,
    pub date: String,
    pub time: String,
    pub short_comment: String,
    pub event: String,
    pub session: String,
    pub comment: String,
    pub vehicle_type: String,
    pub vehicle_comment: String,
    pub vehicle_weight: u32,
    pub device_type: String,
    pub device_serial: u32,
    pub device_version: u16,
    pub raw: Vec<(String, Vec<u8>)>,
}
impl Default for LdMeta {
    fn default() -> Self {
        LdMeta {
            driver: String::new(), vehicle: String::new(), venue: String::new(), date: "01/01/2000".into(),
            time: "00:00:00".into(), short_comment: String::new(), event: String::new(), session: String::new(),
            comment: String::new(), vehicle_type: String::new(), vehicle_comment: String::new(), vehicle_weight: 0,
            device_type: "SGW".into(), device_serial: 0x1f44, device_version: 420, raw: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum LdData {
    I16(Vec<i16>),
    I32(Vec<i32>),
    F16(Vec<u16>),
    F32(Vec<f32>),
    F64(Vec<f64>),
}
impl LdData {
    pub fn len(&self) -> usize {
        match self { LdData::I16(v) => v.len(), LdData::I32(v) => v.len(), LdData::F16(v) => v.len(), LdData::F32(v) => v.len(), LdData::F64(v) => v.len() }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn elem_size(&self) -> usize { match self { LdData::I16(_) | LdData::F16(_) => 2, LdData::I32(_) | LdData::F32(_) => 4, LdData::F64(_) => 8 } }
    pub fn type_name(&self) -> &'static str {
        match self { LdData::I16(_) => "Int16", LdData::I32(_) => "Int32", LdData::F16(_) => "Float16", LdData::F32(_) => "Float32", LdData::F64(_) => "Float64" }
    }
    fn codes(&self) -> (u16, u16) {
        match self { LdData::I16(_) => (3, 2), LdData::I32(_) => (5, 4), LdData::F16(_) => (7, 2), LdData::F32(_) => (7, 4), LdData::F64(_) => (8, 8) }
    }
    pub fn write_le(&self, out: &mut Vec<u8>) {
        match self {
            LdData::I16(v) => v.iter().for_each(|x| out.extend_from_slice(&x.to_le_bytes())),
            LdData::I32(v) => v.iter().for_each(|x| out.extend_from_slice(&x.to_le_bytes())),
            LdData::F16(v) => v.iter().for_each(|x| out.extend_from_slice(&x.to_le_bytes())),
            LdData::F32(v) => v.iter().for_each(|x| out.extend_from_slice(&x.to_bits().to_le_bytes())),
            LdData::F64(v) => v.iter().for_each(|x| out.extend_from_slice(&x.to_bits().to_le_bytes())),
        }
    }
    pub fn get_f64(&self, i: usize) -> f64 {
        match self { LdData::I16(v) => v[i] as f64, LdData::I32(v) => v[i] as f64, LdData::F16(v) => f16_bits_to_f64(v[i]), LdData::F32(v) => v[i] as f64, LdData::F64(v) => v[i] }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LdChannel {
    pub name: String,
    pub short: String,
    pub unit: String,
    pub freq: i64,
    pub data: LdData,
    pub shift: i16,
    pub mul: i16,
    pub scale: i16,
    pub dec: i16,
    pub raw: Vec<(String, Vec<u8>)>,
}
impl LdChannel {
    pub fn new(name: &str, unit: &str, freq: i64, data: LdData) -> Self {
        LdChannel { name: name.into(), short: String::new(), unit: unit.into(), freq, data, shift: 0, mul: 1, scale: 1, dec: 0, raw: Vec::new() }
    }
    pub fn physical(&self) -> Vec<f64> {
        let n = self.data.len();
        if self.shift == 0 && self.mul == 1 && self.scale == 1 && self.dec == 0 {
            return (0..n).map(|i| self.data.get_f64(i)).collect();
        }
        let p = pow10_int(-(self.dec as i32));
        (0..n).map(|i| (self.data.get_f64(i) / self.scale as f64 * p + self.shift as f64) * self.mul as f64).collect()
    }
}

pub fn pow10_int(k: i32) -> f64 {
    let (mut x, mut p) = if k < 0 { (1.0f64 / 10.0, (-(k as i64)) as u64) } else { (10.0f64, k as u64) };
    if p == 1 { return x; }
    if p == 0 { return 1.0; }
    if p == 2 { return x * x; }
    let mut t = p.trailing_zeros() + 1;
    p >>= t;
    loop { t -= 1; if t == 0 { break; } x *= x; }
    let mut y = x;
    while p > 0 {
        let mut t = p.trailing_zeros() + 1;
        p >>= t;
        loop { t -= 1; x *= x; if t == 0 { break; } }
        y *= x;
    }
    y
}

#[derive(Debug, Clone, PartialEq)]
pub struct LdFile {
    pub meta: LdMeta,
    pub channels: Vec<LdChannel>,
}

fn put_u16(b: &mut [u8], off: usize, x: u16) { b[off..off + 2].copy_from_slice(&x.to_le_bytes()); }
fn put_u32(b: &mut [u8], off: usize, x: u32) { b[off..off + 4].copy_from_slice(&x.to_le_bytes()); }
static CUT_MID_CHAR: AtomicBool = AtomicBool::new(false);
pub fn set_compat_cut_mid_char(on: bool) { CUT_MID_CHAR.store(on, Ordering::Relaxed); }

fn put_str(b: &mut [u8], off: usize, s: &str, n: usize, raw: &[(String, Vec<u8>)], name: &str) {
    if let Some((_, bytes)) = raw.iter().find(|(k, _)| k == name) {
        let m = bytes.len().min(n - 1);
        b[off..off + m].copy_from_slice(&bytes[..m]);
        return;
    }
    let u = s.as_bytes();
    let mut m = u.len().min(n - 1);
    if !CUT_MID_CHAR.load(Ordering::Relaxed) { while m > 0 && !s.is_char_boundary(m) { m -= 1; } }
    b[off..off + m].copy_from_slice(&u[..m]);
}

pub fn write_ld_bytes(ld: &LdFile) -> Result<Vec<u8>, String> {
    let n = ld.channels.len();
    if n == 0 { return Err(".ld log: no channels".into()); }
    let event_ptr = HEAD_SIZE;
    let venue_ptr = event_ptr + EVENT_SIZE;
    let vehicle_ptr = venue_ptr + VENUE_SIZE;
    let meta_ptr = vehicle_ptr + VEHICLE_SIZE;
    let data_ptr = meta_ptr + n * CHAN_SIZE;
    let total = data_ptr + ld.channels.iter().map(|c| c.data.len() * c.data.elem_size()).sum::<usize>();
    if total >= u32::MAX as usize { return Err(".ld log: file would exceed 4 GB".into()); }
    let m = &ld.meta;
    let mut b = vec![0u8; data_ptr];
    put_u32(&mut b, 0, LD_MARKER); put_u32(&mut b, 8, meta_ptr as u32); put_u32(&mut b, 12, data_ptr as u32); put_u32(&mut b, 36, event_ptr as u32);
    put_u16(&mut b, 64, 1); put_u16(&mut b, 66, 0x4240); put_u16(&mut b, 68, 0xf);
    put_u32(&mut b, 70, m.device_serial); put_str(&mut b, 74, &m.device_type, 8, &m.raw, "device_type"); put_u16(&mut b, 82, m.device_version); put_u16(&mut b, 84, 0xadb0);
    put_u32(&mut b, 86, n as u32); put_str(&mut b, 94, &m.date, 16, &m.raw, "date"); put_str(&mut b, 126, &m.time, 16, &m.raw, "time");
    put_str(&mut b, 158, &m.driver, 64, &m.raw, "driver"); put_str(&mut b, 222, &m.vehicle, 64, &m.raw, "vehicle"); put_str(&mut b, 350, &m.venue, 64, &m.raw, "venue");
    put_u32(&mut b, 1502, 0xc81a4); put_str(&mut b, 1572, &m.short_comment, 64, &m.raw, "short_comment");
    put_str(&mut b, event_ptr, &m.event, 64, &m.raw, "event"); put_str(&mut b, event_ptr + 64, &m.session, 64, &m.raw, "session"); put_str(&mut b, event_ptr + 128, &m.comment, 1024, &m.raw, "comment");
    put_u16(&mut b, event_ptr + 1152, venue_ptr as u16);
    put_str(&mut b, venue_ptr, &m.venue, 64, &m.raw, "venue"); put_u16(&mut b, venue_ptr + 1098, vehicle_ptr as u16);
    put_str(&mut b, vehicle_ptr, &m.vehicle, 64, &m.raw, "vehicle"); put_u32(&mut b, vehicle_ptr + 192, m.vehicle_weight);
    put_str(&mut b, vehicle_ptr + 196, &m.vehicle_type, 32, &m.raw, "vehicle_type"); put_str(&mut b, vehicle_ptr + 228, &m.vehicle_comment, 32, &m.raw, "vehicle_comment");
    let mut dp = data_ptr;
    for (i0, c) in ld.channels.iter().enumerate() {
        let i = i0 + 1;
        if !(0 < c.freq && c.freq <= u16::MAX as i64) { return Err(format!(".ld log: channel {}: rate {} Hz out of range", c.name, c.freq)); }
        let id = 0x2ee1 + i - 1;
        if id > u16::MAX as usize { return Err(".ld log: too many channels".into()); }
        let o = meta_ptr + i0 * CHAN_SIZE;
        put_u32(&mut b, o, if i == 1 { 0 } else { (o - CHAN_SIZE) as u32 });
        put_u32(&mut b, o + 4, if i == n { 0 } else { (o + CHAN_SIZE) as u32 });
        put_u32(&mut b, o + 8, dp as u32); put_u32(&mut b, o + 12, c.data.len() as u32);
        put_u16(&mut b, o + 16, id as u16);
        let (a, s) = c.data.codes();
        put_u16(&mut b, o + 18, a); put_u16(&mut b, o + 20, s); put_u16(&mut b, o + 22, c.freq as u16);
        put_u16(&mut b, o + 24, c.shift as u16); put_u16(&mut b, o + 26, c.mul as u16); put_u16(&mut b, o + 28, c.scale as u16); put_u16(&mut b, o + 30, c.dec as u16);
        put_str(&mut b, o + 32, &c.name, 32, &c.raw, "name"); put_str(&mut b, o + 64, &c.short, 8, &c.raw, "short"); put_str(&mut b, o + 72, &c.unit, 12, &c.raw, "unit");
        dp += c.data.len() * c.data.elem_size();
    }
    b.reserve(total - data_ptr);
    for c in &ld.channels { c.data.write_le(&mut b); }
    Ok(b)
}

pub fn write_ld(path: &Path, ld: &LdFile) -> Result<(), String> {
    let b = write_ld_bytes(ld)?;
    std::fs::write(path, b).map_err(|e| format!("{}: {e}", path.display()))
}

fn u16_at(b: &[u8], o: usize) -> u16 { u16::from_le_bytes([b[o], b[o + 1]]) }
fn u32_at(b: &[u8], o: usize) -> u32 { u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }

fn strip_bytes(v: &[u8]) -> &[u8] {
    let mut spans: Vec<(usize, usize, bool)> = Vec::new();
    let mut pos = 0;
    for ch in v.utf8_chunks() {
        for (i, c) in ch.valid().char_indices() { spans.push((pos + i, pos + i + c.len_utf8(), crate::is_space(c))); }
        pos += ch.valid().len();
        for _ in 0..ch.invalid().len() { spans.push((pos, pos + 1, false)); pos += 1; }
    }
    let first = spans.iter().position(|s| !s.2);
    let last = spans.iter().rposition(|s| !s.2);
    match (first, last) { (Some(f), Some(l)) => &v[spans[f].0..spans[l].1], _ => &v[0..0] }
}

fn gets_bytes(b: &[u8], o: usize, n: usize) -> &[u8] {
    let v = &b[o..o + n];
    let k = v.iter().position(|&x| x == 0).unwrap_or(n);
    strip_bytes(&v[..k])
}

fn text_field(bytes: &[u8], name: &str, raw: &mut Vec<(String, Vec<u8>)>) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => { raw.push((name.to_string(), bytes.to_vec())); String::from_utf8_lossy(bytes).to_string() }
    }
}

pub fn read_ld_bytes(b: &[u8], what: &str) -> Result<LdFile, String> {
    let l = b.len();
    let err = |m: String| Err(format!(".ld log {what}: {m}"));
    if l < HEAD_SIZE { return err(format!("{l} bytes, shorter than the header")); }
    if u32_at(b, 0) != LD_MARKER { return err("bad marker".into()); }
    let meta_ptr = u32_at(b, 8) as usize;
    let event_ptr = u32_at(b, 36) as usize;
    let nhead = u32_at(b, 86) as usize;
    let mut mraw: Vec<(String, Vec<u8>)> = Vec::new();
    let mut field = |o: usize, n: usize, name: &str| -> Result<String, String> {
        if o + n <= l { Ok(text_field(gets_bytes(b, o, n), name, &mut mraw)) } else { Err(format!(".ld log {what}: block at {o} runs past the end")) }
    };
    let mut ev = (String::new(), String::new(), String::new());
    let mut venue_ptr = 0usize;
    let mut veh = (String::new(), 0u32, String::new(), String::new());
    if event_ptr > 0 {
        if event_ptr + EVENT_SIZE > l { return err("event block past the end".into()); }
        ev = (field(event_ptr, 64, "event")?, field(event_ptr + 64, 64, "session")?, field(event_ptr + 128, 1024, "comment")?);
        venue_ptr = u16_at(b, event_ptr + 1152) as usize;
    }
    if venue_ptr > 0 {
        if venue_ptr + VENUE_SIZE > l { return err("venue block past the end".into()); }
        let vehicle_ptr = u16_at(b, venue_ptr + 1098) as usize;
        if vehicle_ptr > 0 {
            if vehicle_ptr + VEHICLE_SIZE > l { return err("vehicle block past the end".into()); }
            veh = (field(vehicle_ptr, 64, "unused")?, u32_at(b, vehicle_ptr + 192), field(vehicle_ptr + 196, 32, "vehicle_type")?, field(vehicle_ptr + 228, 32, "vehicle_comment")?);
        }
    }
    let (driver, vehicle, venue, date, time) = (field(158, 64, "driver")?, field(222, 64, "vehicle")?, field(350, 64, "venue")?, field(94, 16, "date")?, field(126, 16, "time")?);
    let short_comment = field(1572, 64, "short_comment")?;
    let device_type = field(74, 8, "device_type")?;
    let raw: Vec<(String, Vec<u8>)> = mraw.into_iter().filter(|(k, _)| k != "unused").collect();
    let meta = LdMeta {
        driver, vehicle, venue, date, time, short_comment, event: ev.0, session: ev.1, comment: ev.2,
        vehicle_type: veh.2, vehicle_comment: veh.3, vehicle_weight: veh.1,
        device_type, device_serial: u32_at(b, 70), device_version: u16_at(b, 82), raw,
    };
    let mut chans: Vec<LdChannel> = Vec::new();
    let mut seen: HashSet<usize> = HashSet::new();
    let mut p = meta_ptr;
    while p != 0 {
        if !seen.insert(p) { return err(format!("channel list loops at {p}")); }
        if p + CHAN_SIZE > l { return err(format!("channel descriptor at {p} past the end")); }
        let nxt = u32_at(b, p + 4) as usize;
        let dp = u32_at(b, p + 8) as usize;
        let nd = u32_at(b, p + 12) as usize;
        let (ta, tb) = (u16_at(b, p + 18), u16_at(b, p + 20));
        let kind = match (ta, tb) {
            (7, 2) => 'h', (7, 4) => 'f', (8, 8) => 'd',
            (0 | 3 | 5, 2) => 's', (0 | 3 | 5, 4) => 'i',
            _ => return err(format!("unknown sample type ({ta}, {tb})")),
        };
        if p + 32 + 32 > l { return err("channel name past the end".into()); }
        let mut craw: Vec<(String, Vec<u8>)> = Vec::new();
        let name = text_field(gets_bytes(b, p + 32, 32), "name", &mut craw);
        let sz = match kind { 'h' | 's' => 2, 'f' | 'i' => 4, _ => 8 };
        if dp + nd * sz > l { return err(format!("channel {name}: data past the end of the file")); }
        let raw = &b[dp..dp + nd * sz];
        let data = match kind {
            's' => LdData::I16(raw.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()),
            'i' => LdData::I32(raw.chunks_exact(4).map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()),
            'h' => LdData::F16(raw.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect()),
            'f' => LdData::F32(raw.chunks_exact(4).map(|c| f32::from_bits(u32::from_le_bytes([c[0], c[1], c[2], c[3]]))).collect()),
            _ => LdData::F64(raw.chunks_exact(8).map(|c| f64::from_bits(u64::from_le_bytes(c.try_into().unwrap()))).collect()),
        };
        chans.push(LdChannel {
            name, short: text_field(gets_bytes(b, p + 64, 8), "short", &mut craw), unit: text_field(gets_bytes(b, p + 72, 12), "unit", &mut craw), freq: u16_at(b, p + 22) as i64, data,
            shift: u16_at(b, p + 24) as i16, mul: u16_at(b, p + 26) as i16, scale: u16_at(b, p + 28) as i16, dec: u16_at(b, p + 30) as i16, raw: craw,
        });
        if chans.len() > 100_000 { return err("implausible channel count".into()); }
        p = nxt;
    }
    if chans.len() != nhead { return err(format!("header says {nhead} channels, the list has {}", chans.len())); }
    Ok(LdFile { meta, channels: chans })
}

pub fn read_ld(path: &Path) -> Result<LdFile, String> {
    let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    read_ld_bytes(&b, &path.display().to_string())
}
