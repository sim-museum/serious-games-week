// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ffbdev::{EffectSink, EFFSZ, EV_FF, FF_AUTOCENTER, FF_CONSTANT, FF_DAMPER, FF_GAIN, FF_INERTIA, FF_SPRING};
use iq_pad::haptic::{Cond, FfPort};

fn get16(b: &[u8], o: usize) -> u16 { u16::from_le_bytes([b[o], b[o + 1]]) }

pub struct PortSink<P: FfPort> {
    pub port: P,
    constant: bool,
    next_cond: i16,
    closed: bool,
}

impl<P: FfPort> PortSink<P> {
    pub fn new(port: P) -> PortSink<P> { PortSink { port, constant: false, next_cond: 1, closed: false } }
}

pub fn constant_level(buf: &[u8; EFFSZ]) -> i16 {
    let level = get16(buf, 16) as i16;
    match get16(buf, 4) {
        0x4000 => level,
        0xC000 => (-(level as i32)).clamp(-32767, 32767) as i16,
        d => (level as f64 * (d as f64 / 65536.0 * std::f64::consts::TAU).sin()).round().clamp(-32767.0, 32767.0) as i16,
    }
}

fn pct(v: i32) -> u8 { ((v.clamp(0, 0xFFFF) as i64 * 100 + 0x7FFF) / 0xFFFF) as u8 }

impl<P: FfPort> EffectSink for PortSink<P> {
    fn upload(&mut self, buf: &mut [u8; EFFSZ]) -> Option<i16> {
        if self.closed { return None; }
        let id = get16(buf, 2) as i16;
        match get16(buf, 0) {
            FF_CONSTANT => {
                if id == -1 {
                    if self.constant { return None; }
                    self.constant = true;
                    buf[2..4].copy_from_slice(&0i16.to_le_bytes());
                    self.port.set_level(constant_level(buf));
                    Some(0)
                } else if id == 0 && self.constant {
                    self.port.set_level(constant_level(buf));
                    Some(0)
                } else { None }
            }
            t @ (FF_SPRING | FF_DAMPER | FF_INERTIA) => {
                let kind = match t { FF_SPRING => Cond::Spring, FF_DAMPER => Cond::Damper, _ => Cond::Inertia };
                let id = if id == -1 { let n = self.next_cond; self.next_cond += 1; buf[2..4].copy_from_slice(&n.to_le_bytes()); n } else if id >= 1 { id } else { return None };
                self.port.set_condition(id as u16, kind, get16(buf, 20) as i16, get16(buf, 16));
                Some(id)
            }
            _ => None,
        }
    }
    fn event(&mut self, ev: &[u8; 24]) -> bool {
        if self.closed || get16(ev, 16) != EV_FF { return false; }
        let (code, value) = (get16(ev, 18), i32::from_le_bytes([ev[20], ev[21], ev[22], ev[23]]));
        match code {
            FF_GAIN => self.port.set_gain(pct(value)),
            FF_AUTOCENTER => self.port.set_autocenter(pct(value)),
            0 if self.constant => self.port.constant_on(value > 0),
            c if c >= 1 && (c as i16) < self.next_cond => self.port.condition_on(c, value > 0),
            _ => return false,
        }
        true
    }
    fn remove(&mut self, id: i16) {
        if self.closed { return; }
        if id == 0 && self.constant {
            self.port.set_level(0);
            self.port.constant_on(false);
            self.constant = false;
        } else if id >= 1 {
            self.port.remove_condition(id as u16);
        }
    }
    fn close(&mut self) {
        if !self.closed { self.closed = true; self.port.close(); }
    }
}

