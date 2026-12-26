// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ld::{LdFile, LdMeta};
use crate::ldx::LdxInfo;
use crate::session::Sections;

pub fn hx(s: &str) -> String {
    let mut o = String::from("x");
    for b in s.as_bytes() { o.push_str(&format!("{b:02x}")); }
    o
}
pub fn bits(x: f64) -> String { format!("{:x}", x.to_bits()) }

fn hxr(s: &str, raw: &[(String, Vec<u8>)], name: &str) -> String {
    match raw.iter().find(|(k, _)| k == name) {
        Some((_, b)) => { let mut o = String::from("x"); for x in b { o.push_str(&format!("{x:02x}")); } o }
        None => hx(s),
    }
}

pub fn meta_line(m: &LdMeta) -> String {
    format!("meta driver {} vehicle {} venue {} date {} time {} short_comment {} event {} session {} comment {} vehicle_type {} vehicle_comment {} vehicle_weight {} device_type {} device_serial {} device_version {}",
        hxr(&m.driver, &m.raw, "driver"), hxr(&m.vehicle, &m.raw, "vehicle"), hxr(&m.venue, &m.raw, "venue"), hxr(&m.date, &m.raw, "date"), hxr(&m.time, &m.raw, "time"), hxr(&m.short_comment, &m.raw, "short_comment"), hxr(&m.event, &m.raw, "event"), hxr(&m.session, &m.raw, "session"), hxr(&m.comment, &m.raw, "comment"),
        hxr(&m.vehicle_type, &m.raw, "vehicle_type"), hxr(&m.vehicle_comment, &m.raw, "vehicle_comment"), m.vehicle_weight, hxr(&m.device_type, &m.raw, "device_type"), m.device_serial, m.device_version)
}

pub fn fnv(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in bytes { h = (h ^ b as u64).wrapping_mul(0x00000100000001b3); }
    h
}

pub fn ld_dump(ld: &LdFile, out: &mut String) {
    out.push_str(&meta_line(&ld.meta)); out.push('\n');
    for c in &ld.channels {
        let mut raw = Vec::with_capacity(c.data.len() * c.data.elem_size());
        c.data.write_le(&mut raw);
        let mut phys = Vec::new();
        for x in c.physical() { phys.extend_from_slice(&x.to_bits().to_le_bytes()); }
        out.push_str(&format!("chan {} {} {} {} {} {} {} {} {} {} {:x} {:x}\n", hxr(&c.name, &c.raw, "name"), hxr(&c.short, &c.raw, "short"), hxr(&c.unit, &c.raw, "unit"), c.freq, c.data.type_name(),
            c.shift, c.mul, c.scale, c.dec, c.data.len(), fnv(&raw), fnv(&phys)));
    }
}
pub fn ldx_dump(x: &LdxInfo, out: &mut String) {
    out.push_str("ldx ");
    out.push_str(&x.beacons.iter().map(|b| bits(*b)).collect::<Vec<_>>().join(" "));
    out.push('\n');
    for (k, v) in &x.details { out.push_str(&format!("detail {} {}\n", hx(k), hx(v))); }
}
pub fn session_dump(s: &Sections, out: &mut String) {
    for (sec, es) in s {
        out.push_str(&format!("section {}\n", hx(sec)));
        for (k, v) in es { out.push_str(&format!("entry {} {}\n", hx(k), hx(v))); }
    }
}
