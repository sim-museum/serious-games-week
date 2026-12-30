// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const SCALARS: [&str; 90] = [
    "t", "seq", "phase", "speed", "rpm", "gear", "throttle", "brake", "clutch", "steer", "laps", "racelaps", "lapdist", "laplen", "laptime", "lastlap", "bestlap", "fuel", "fuelmax", "ax", "ay", "ontrack", "wet", "crossply", "bias", "braket", "brakefade", "oilt", "watert", "oilp", "fuelp", "shiftrpm", "revlimit", "ngears", "final", "gr1", "gr2", "gr3", "gr4", "gr5", "gr6", "wrecked", "rw", "delta", "dvalid", "nsec", "cursec", "sn1", "sn2", "sn3", "sn4", "sn5", "sl1", "sl2", "sl3", "sl4", "sl5", "sb1", "sb2", "sb3", "sb4", "sb5", "sd1", "sd2", "sd3", "sd4", "sd5", "tlo", "thi", "lsd", "dlaw", "dpre", "drp", "drc", "dpl", "dk", "tlsd", "tcap", "tin", "luse", "tcapf", "dmg", "edmg", "x", "z", "trainer", "tallow", "tvoid", "session", "carset",
];
pub const WFIELDS: [&str; 18] = ["spd", "kap", "alp", "fz", "fx", "fy", "si", "sm", "so", "ci", "cm", "co", "wear", "mu", "pc", "ph", "po", "cam"];

pub fn names() -> Vec<String> {
    let mut v: Vec<String> = SCALARS.iter().map(|s| s.to_string()).collect();
    for w in ["FL", "FR", "RL", "RR"] {
        for f in WFIELDS {
            v.push(format!("{w}_{f}"));
        }
    }
    v
}

pub fn schema_packet(track: &str, car: &str, setup: &str) -> Vec<u8> {
    let mut b = b"JRMS".to_vec();
    b.extend(format!("v1|{track}|{car}|{setup}|{}", names().join(",")).bytes());
    b
}

pub fn data_packet(vals: &[f32]) -> Vec<u8> {
    let mut b = b"JRMD".to_vec();
    for v in vals {
        b.extend(v.to_le_bytes());
    }
    b
}

pub const LOCK_KAP: f64 = -0.15;
pub const SPIN_KAP: f64 = 0.20;
pub const SLIDE_ALP: f64 = 0.16;
pub fn traction_lost(kap: f64, alp: f64) -> bool {
    let k = if kap.is_finite() { kap } else { 0.0 };
    let a = if alp.is_finite() { alp.abs() } else { 0.0 };
    let lon = if k < 0.0 { k / LOCK_KAP } else { k / SPIN_KAP };
    lon.hypot(a / SLIDE_ALP) > 1.0
}

pub fn trainer_packet(allowed: bool, armed: i64, pts: &[(String, f64, String)]) -> Vec<u8> {
    let clean = |s: &str| s.replace([';', '@', '|'], " ");
    let list: Vec<String> = pts.iter().map(|(n, s, sec)| format!("{}@{}@{}", clean(n), s.round() as i64, clean(sec))).collect();
    let mut b = b"JRMT".to_vec();
    b.extend(format!("v1|{}|{}|{}", allowed as u8, armed, list.join(";")).bytes());
    b
}

pub fn map_packet(lap: f64, secs: &[f64], xz: &[(f64, f64)]) -> Vec<u8> {
    let mut b = b"JRMG".to_vec();
    let mut put = |v: f64| b.extend((v as f32).to_le_bytes());
    put(lap);
    put(secs.len() as f64);
    secs.iter().for_each(|s| put(*s));
    put(xz.len() as f64);
    xz.iter().for_each(|(x, z)| { put(*x); put(*z); });
    b
}

pub fn key_packet(k: &str) -> Vec<u8> {
    let mut b = b"JRMK".to_vec();
    b.extend(k.bytes());
    b
}

pub fn cmd_packet(text: &str) -> Vec<u8> {
    let mut b = b"JRMC".to_vec();
    b.extend(text.bytes());
    b
}

pub fn cmd_port(data_port: u16, env: Option<&str>) -> u16 {
    env.and_then(|v| v.parse::<u32>().ok()).unwrap_or(data_port as u32 + 1).clamp(1024, 65535) as u16
}

pub const END_PACKET: &[u8] = b"JRME";

#[derive(Clone, Debug, PartialEq)]
pub enum Packet {
    Schema { track: String, car: String, setup: String, names: Vec<String> },
    Data(Vec<f32>),
    End,
    Map(Vec<u8>),
    Trainer(String),
    Key(String),
    Cmd(String),
}

pub fn parse(b: &[u8]) -> Option<Packet> {
    if b.len() < 4 {
        return None;
    }
    match &b[..4] {
        b"JRMS" => {
            let t = String::from_utf8_lossy(&b[4..]).to_string();
            let f: Vec<&str> = t.splitn(5, '|').collect();
            (f.len() == 5 && f[0] == "v1").then(|| Packet::Schema { track: f[1].into(), car: f[2].into(), setup: f[3].into(), names: f[4].split(',').map(String::from).collect() })
        }
        b"JRMD" => Some(Packet::Data(b[4..].chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())),
        b"JRME" => Some(Packet::End),
        b"JRMG" => Some(Packet::Map(b[4..].to_vec())),
        b"JRMT" => Some(Packet::Trainer(String::from_utf8_lossy(&b[4..]).to_string())),
        b"JRMC" => Some(Packet::Cmd(String::from_utf8_lossy(&b[4..]).to_string())),
        b"JRMK" => Some(Packet::Key(String::from_utf8_lossy(&b[4..]).to_string())),
        _ => None,
    }
}

