// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const FF_CONSTANT: u16 = 0x52;
pub const FF_SPRING: u16 = 0x53;
pub const FF_DAMPER: u16 = 0x55;
pub const FF_INERTIA: u16 = 0x56;
pub const FF_GAIN: u16 = 0x60;
pub const FF_AUTOCENTER: u16 = 0x61;
pub const EV_FF: u16 = 0x15;
pub const EFFSZ: usize = 48;
const E: u64 = 0x45;
pub const EVIOCSFF: u64 = (1 << 30) | ((EFFSZ as u64) << 16) | (E << 8) | 0x80;
pub const EVIOCRMFF: u64 = (1 << 30) | (4 << 16) | (E << 8) | 0x81;

fn put16(buf: &mut [u8], off: usize, v: u16) { buf[off] = (v & 0xff) as u8; buf[off + 1] = (v >> 8) as u8; }
fn puti16(buf: &mut [u8], off: usize, v: i16) { put16(buf, off, v as u16) }
fn getu16(buf: &[u8], off: usize) -> u16 { buf[off] as u16 | ((buf[off + 1] as u16) << 8) }

#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    Upload(Vec<u8>),
    Event(Vec<u8>),
    Remove(i16),
    Close,
}

pub trait EffectSink {
    fn upload(&mut self, buf: &mut [u8; EFFSZ]) -> Option<i16>;
    fn event(&mut self, ev: &[u8; 24]) -> bool;
    fn remove(&mut self, id: i16);
    fn close(&mut self);
}

#[derive(Default)]
pub struct RecordSink { pub ops: Vec<Op>, next_id: i16 }
impl EffectSink for RecordSink {
    fn upload(&mut self, buf: &mut [u8; EFFSZ]) -> Option<i16> {
        self.ops.push(Op::Upload(buf.to_vec()));
        if getu16(buf, 2) as i16 == -1 { puti16(buf, 2, self.next_id); self.next_id += 1; }
        Some(getu16(buf, 2) as i16)
    }
    fn event(&mut self, ev: &[u8; 24]) -> bool { self.ops.push(Op::Event(ev.to_vec())); true }
    fn remove(&mut self, id: i16) { self.ops.push(Op::Remove(id)); }
    fn close(&mut self) { self.ops.push(Op::Close); }
}
impl RecordSink {
    pub fn constant_level(&self) -> Option<i16> {
        self.ops.iter().rev().find_map(|o| match o { Op::Upload(b) if getu16(b, 0) == FF_CONSTANT => Some(getu16(b, 16) as i16), _ => None })
    }
}

#[cfg(not(target_os = "linux"))]
mod no_evdev {
    pub unsafe fn open(_path: *const std::ffi::c_char, _flags: i32) -> i32 { -1 }
    pub unsafe fn ioctl<T>(_fd: i32, _req: u64, _arg: T) -> i32 { -1 }
    pub unsafe fn write(_fd: i32, _buf: *const std::ffi::c_void, _n: usize) -> isize { -1 }
    pub unsafe fn close(_fd: i32) -> i32 { 0 }
}
#[cfg(not(target_os = "linux"))]
use no_evdev::*;

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn open(path: *const std::ffi::c_char, flags: i32, ...) -> i32;
    fn ioctl(fd: i32, req: u64, ...) -> i32;
    fn write(fd: i32, buf: *const std::ffi::c_void, n: usize) -> isize;
    fn close(fd: i32) -> i32;
}

pub struct EvdevSink { fd: i32 }
impl EffectSink for EvdevSink {
    fn upload(&mut self, buf: &mut [u8; EFFSZ]) -> Option<i16> {
        let rc = unsafe { ioctl(self.fd, EVIOCSFF, buf.as_mut_ptr()) };
        if rc < 0 { None } else { Some(getu16(buf, 2) as i16) }
    }
    fn event(&mut self, ev: &[u8; 24]) -> bool {
        unsafe { write(self.fd, ev.as_ptr() as *const _, 24) == 24 }
    }
    fn remove(&mut self, id: i16) {
        unsafe { ioctl(self.fd, EVIOCRMFF, id as i64); }
    }
    fn close(&mut self) {
        if self.fd >= 0 { unsafe { close(self.fd); } self.fd = -1; }
    }
}

fn input_event(code: u16, value: i32) -> [u8; 24] {
    let mut ev = [0u8; 24];
    put16(&mut ev, 16, EV_FF);
    put16(&mut ev, 18, code);
    ev[20..24].copy_from_slice(&value.to_le_bytes());
    ev
}

pub fn condition_effect(kind: u16, level: f64) -> [u8; EFFSZ] {
    let mut buf = [0u8; EFFSZ];
    put16(&mut buf, 0, kind);
    puti16(&mut buf, 2, -1);
    put16(&mut buf, 4, 0x4000);
    let c = (level.clamp(0.0, 1.0) * 32767.0).round_ties_even() as i16;
    put16(&mut buf, 16, 0xffff); put16(&mut buf, 18, 0xffff);
    puti16(&mut buf, 20, c); puti16(&mut buf, 22, c);
    buf
}

pub fn xply_conditions(damper: &str, inertia: Option<f64>, car_is_1955: bool) -> (f64, f64) {
    let d = damper.trim().to_lowercase();
    let (dmp, inr) = if d == "classic" { if car_is_1955 { (0.75, 0.2) } else { (0.0, 0.0) } } else { (d.parse::<f64>().unwrap_or(0.0).clamp(0.0, 1.0), 0.0) };
    (dmp, inertia.map(|i| i.clamp(0.0, 1.0)).unwrap_or(inr))
}

pub struct FfbDevice<S: EffectSink> {
    pub sink: S,
    pub id: i16,
    buf: [u8; EFFSZ],
    cond: Vec<i16>,
    pub ok: bool,
}

impl<S: EffectSink> FfbDevice<S> {
    pub fn open(mut sink: S, autocenter_off: bool) -> Option<FfbDevice<S>> {
        let mut buf = [0u8; EFFSZ];
        put16(&mut buf, 0, FF_CONSTANT);
        puti16(&mut buf, 2, -1);
        put16(&mut buf, 4, 0x4000);
        put16(&mut buf, 10, 0);
        put16(&mut buf, 12, 0);
        puti16(&mut buf, 16, 0);
        let id = sink.upload(&mut buf)?;
        let mut d = FfbDevice { sink, id, buf, cond: vec![], ok: true };
        d.play(true);
        if autocenter_off { d.sink.event(&input_event(FF_AUTOCENTER, 0)); }
        Some(d)
    }
    fn play(&mut self, on: bool) { self.sink.event(&input_event(self.id as u16, if on { 1 } else { 0 })); }
    pub fn play_again(&mut self) { if self.ok { self.play(true); } }
    pub fn set_gain(&mut self, g: i32) { if self.ok { self.sink.event(&input_event(FF_GAIN, g.clamp(0, 65535))); } }
    pub fn set_force(&mut self, f: f64) {
        if !self.ok { return; }
        puti16(&mut self.buf, 16, crate::ffb::ffb_level(f));
        let mut b = self.buf;
        self.sink.upload(&mut b);
    }
    pub fn level(&self) -> i16 { getu16(&self.buf, 16) as i16 }
    pub fn condition(&mut self, kind: u16, level: f64) -> bool {
        if !self.ok || level <= 0.0 { return false; }
        let mut b = condition_effect(kind, level);
        let Some(id) = self.sink.upload(&mut b) else { return false };
        self.cond.push(id);
        self.sink.event(&input_event(id as u16, 1));
        true
    }
    pub fn apply(&mut self, e: &crate::ffb::FfbEffect) {
        if e.write { self.set_force(e.force); if e.play { self.play_again(); } }
    }
    pub fn shutdown(&mut self) { self.set_force(0.0); self.close(); }
    pub fn close(&mut self) {
        if !self.ok { return; }
        for id in std::mem::take(&mut self.cond) { self.sink.remove(id); }
        self.play(false);
        self.sink.remove(self.id);
        self.sink.close();
        self.ok = false;
    }
}

pub fn cap_bit(mask: &str, bit: usize) -> bool {
    let words: Vec<u64> = mask.split_whitespace().filter_map(|w| u64::from_str_radix(w, 16).ok()).collect();
    let n = words.len();
    let (wi, bi) = (bit / 64, bit % 64);
    wi < n && (words[n - 1 - wi] >> bi) & 1 == 1
}

pub fn find_event_node() -> Option<String> {
    let want = std::env::var("SGW_FFB_MATCH").ok().filter(|s| !s.is_empty());
    let mut names: Vec<String> = std::fs::read_dir("/sys/class/input").ok()?.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("event")).collect();
    names.sort();
    for d in names {
        let base = format!("/sys/class/input/{d}/device");
        let ok = match &want {
            Some(m) => std::fs::read_to_string(format!("{base}/name")).map(|n| n.contains(m.as_str())).unwrap_or(false),
            None => std::fs::read_to_string(format!("{base}/capabilities/ff")).map(|c| cap_bit(&c, FF_CONSTANT as usize)).unwrap_or(false),
        };
        if ok { return Some(format!("/dev/input/{d}")); }
    }
    None
}

pub fn open_device(autocenter_off: bool) -> Option<FfbDevice<EvdevSink>> {
    let path = std::ffi::CString::new(find_event_node()?).ok()?;
    let fd = unsafe { open(path.as_ptr(), 2) };
    if fd < 0 { return None; }
    let mut sink = EvdevSink { fd };
    let b = FfbDevice::open(EvdevSink { fd }, autocenter_off);
    if b.is_none() { sink.close(); }
    b
}
