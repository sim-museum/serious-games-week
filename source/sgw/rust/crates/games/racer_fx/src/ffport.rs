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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ffbdev::FfbDevice;

    #[derive(Default)]
    struct Port(Vec<String>);
    impl FfPort for Port {
        fn set_level(&mut self, l: i16) { self.0.push(format!("level {l}")); }
        fn constant_on(&mut self, on: bool) { self.0.push(format!("constant {on}")); }
        fn set_condition(&mut self, id: u16, k: Cond, c: i16, s: u16) { self.0.push(format!("cond {id} {k:?} {c} {s}")); }
        fn condition_on(&mut self, id: u16, on: bool) { self.0.push(format!("cond {id} {on}")); }
        fn remove_condition(&mut self, id: u16) { self.0.push(format!("remove {id}")); }
        fn set_gain(&mut self, p: u8) { self.0.push(format!("gain {p}")); }
        fn set_autocenter(&mut self, p: u8) { self.0.push(format!("autocenter {p}")); }
        fn close(&mut self) { self.0.push("close".into()); }
    }

    #[test]
    fn the_linux_stream_becomes_the_same_port_calls() {
        let mut d = FfbDevice::open(PortSink::new(Port::default()), true).unwrap();
        assert_eq!(d.id, 0);
        d.set_force(0.5);
        d.set_force(-1.7);
        d.set_gain(65535);
        assert!(d.condition(FF_DAMPER, 0.75));
        d.shutdown();
        let got: Vec<String> = d.sink.port.0.clone();
        assert_eq!(got, ["level 0", "constant true", "autocenter 0", "level 16384", "level -32767", "gain 100",
                         "cond 1 Damper 24575 65535", "cond 1 true", "level 0", "remove 1", "constant false", "level 0", "constant false", "close"]);
        d.sink.close();
        assert_eq!(d.sink.port.0.len(), got.len());
    }

    #[test]
    fn the_centring_stays_when_asked_and_a_second_constant_is_refused() {
        let mut d = FfbDevice::open(PortSink::new(Port::default()), false).unwrap();
        assert!(!d.sink.port.0.iter().any(|l| l.starts_with("autocenter")));
        let mut b = [0u8; EFFSZ];
        b[0..2].copy_from_slice(&FF_CONSTANT.to_le_bytes());
        b[2..4].copy_from_slice(&(-1i16).to_le_bytes());
        assert_eq!(d.sink.upload(&mut b), None);
    }

    #[test]
    fn the_direction_turns_the_level() {
        let mut b = [0u8; EFFSZ];
        b[16..18].copy_from_slice(&1000i16.to_le_bytes());
        b[4..6].copy_from_slice(&0x4000u16.to_le_bytes());
        assert_eq!(constant_level(&b), 1000);
        b[4..6].copy_from_slice(&0xC000u16.to_le_bytes());
        assert_eq!(constant_level(&b), -1000);
        b[4..6].copy_from_slice(&0u16.to_le_bytes());
        assert_eq!(constant_level(&b), 0);
        assert_eq!((pct(0), pct(0x8000), pct(0xFFFF), pct(70000)), (0, 50, 100, 100));
    }
}
