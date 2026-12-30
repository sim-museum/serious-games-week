// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub const MAGIC: u32 = 0x4A4D_5231;
pub const REFMAGIC: u32 = 0x4A4D_5246;
pub const AI_ID0: u8 = 10;
pub const KNOCK_TICK: u32 = u32::MAX;
pub const PKTSIZE: usize = 4 + 4 + 4 + 1 + 4 + 2 + 6 * 4 + 1;
pub const CARLESS_PKTSIZE: usize = PKTSIZE - 1;
pub const OLDPKTSIZE: usize = CARLESS_PKTSIZE - 4;
pub const DEFAULT_PORT: u16 = 47700;
pub const REF_VERSION: u8 = 1;
pub const REF_NEEDPW: u8 = 2;
pub const REF_BADPW: u8 = 3;
pub const REF_CAR: u8 = 4;
pub const REF_ID: u8 = 5;
pub const REF_WHO: u8 = 6;
pub const REF_ROSTER: u8 = 7;
pub const REF_STATE: u8 = 8;
pub const REF_ACK: u8 = 9;
pub const REF_FULL: u8 = 11;
pub const REF_WATCH: u8 = 12;
pub const MAX_WATCHERS: usize = 8;
pub const WATCH_FULL: &str = "Nobody more may watch this race: 8 people are watching it already.";
pub const NO_WATCHERS: &str = "The host does not allow watchers in this race.";
pub const LOBBY_FULL: &str = "The lobby is full: the host has no place for another player.";
pub fn is_lobby_full(text: &str) -> bool { text.starts_with("The lobby is full") }
pub const RACE_FULL: &str = "The race is full: it has started and every driver's place is taken.";
pub const LEFT_S: f64 = 10.0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HostState { pub round: u32, pub go: bool, pub pause: bool, pub race: bool, pub end: bool }

impl HostState {
    pub fn to_text(&self) -> String {
        format!("round={} go={} pause={} race={} end={}", self.round, self.go as u8, self.pause as u8, self.race as u8, self.end as u8)
    }
    pub fn parse(t: &str) -> Option<HostState> {
        let mut s = HostState::default();
        let mut seen = false;
        for kv in t.split_whitespace() {
            let (k, v) = kv.split_once('=')?;
            match k {
                "round" => { s.round = v.parse().ok()?; seen = true; }
                "go" => s.go = v == "1",
                "pause" => s.pause = v == "1",
                "race" => s.race = v == "1",
                "end" => s.end = v == "1",
                _ => {}
            }
        }
        seen.then_some(s)
    }
}
pub const NOREPLY_S: f64 = 10.0;
pub const EXTRAP_MAX: f64 = 0.25;
pub const STALE_S: f64 = 2.0;
pub const ID_OFFSET: usize = 12;

pub fn fnv1a32(s: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in s.bytes() {
        h = (h ^ b as u32).wrapping_mul(0x0100_0193);
    }
    h
}

pub fn passwordtag(s: &str) -> u32 {
    let t = s.trim();
    if t.is_empty() { 0 } else { fnv1a32(t) }
}

pub fn buildtag(build: &str) -> u32 {
    passwordtag(build)
}

pub fn buildname(build: &str) -> String {
    let b = build.trim();
    if b.is_empty() { "unknown".to_string() } else { b.to_string() }
}

pub fn build_ok(tag: u32, mine: u32, from: std::net::IpAddr) -> bool {
    tag == mine || iq_common::release::same_pc(from)
}

pub fn chassis_slot(id: i64, nmodels: i64) -> i64 {
    if nmodels <= 0 {
        0
    } else if id >= AI_ID0 as i64 {
        (id - AI_ID0 as i64 + 1).clamp(1, nmodels)
    } else {
        1
    }
}

pub fn is_stale(age: f64) -> bool {
    age >= STALE_S
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WirePose {
    pub build_tag: u32,
    pub pw_tag: u32,
    pub id: u8,
    pub tick: u32,
    pub port: u16,
    pub vals: [f32; 6],
    pub car: u8,
}

pub fn encode_pose(build_tag: u32, pw_tag: u32, id: u8, tick: u32, port: u16, vals: [f64; 6], car: u8) -> Vec<u8> {
    let mut b = Vec::with_capacity(PKTSIZE);
    b.extend_from_slice(&MAGIC.to_le_bytes());
    b.extend_from_slice(&build_tag.to_le_bytes());
    b.extend_from_slice(&pw_tag.to_le_bytes());
    b.push(id);
    b.extend_from_slice(&tick.to_le_bytes());
    b.extend_from_slice(&port.to_le_bytes());
    for f in vals {
        b.extend_from_slice(&(f as f32).to_le_bytes());
    }
    b.push(car);
    b
}

pub fn decode_pose(buf: &[u8]) -> Option<WirePose> {
    if buf.len() != PKTSIZE || u32le(buf, 0) != MAGIC {
        return None;
    }
    let mut vals = [0f32; 6];
    for (i, v) in vals.iter_mut().enumerate() {
        *v = f32::from_le_bytes(buf[19 + 4 * i..23 + 4 * i].try_into().unwrap());
    }
    Some(WirePose {
        build_tag: u32le(buf, 4),
        pw_tag: u32le(buf, 8),
        id: buf[12],
        tick: u32le(buf, 13),
        port: u16::from_le_bytes([buf[17], buf[18]]),
        vals,
        car: buf[43],
    })
}

pub fn u32le(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

pub fn encode_refusal(reason: u8, text: &str) -> Vec<u8> {
    let v = &text.as_bytes()[..text.len().min(255)];
    let mut b = Vec::with_capacity(6 + v.len());
    b.extend_from_slice(&REFMAGIC.to_le_bytes());
    b.push(reason);
    b.push(v.len() as u8);
    b.extend_from_slice(v);
    b
}

pub fn decode_refusal(buf: &[u8]) -> Option<(u8, String)> {
    if buf.len() < 6 || u32le(buf, 0) != REFMAGIC {
        return None;
    }
    let nv = buf[5] as usize;
    let end = buf.len().min(6 + nv);
    Some((buf[4], String::from_utf8_lossy(&buf[6..end]).into_owned()))
}

pub fn refusal_text(reason: u8, hostver: &str, build: &str) -> String {
    match reason {
        REF_VERSION => iq_common::release::mismatch(build, if hostver.trim() == "unknown" { "" } else { hostver }),
        REF_NEEDPW => "This race needs a password. Leave, then join again with the host's password.".to_string(),
        REF_BADPW => "Wrong password for this race. Leave, then join again with the host's password.".to_string(),
        REF_CAR => format!("The host drives the {hostver}. Leave, pick another car on the launcher's Drive list, then join again."),
        10 => hostver.to_string(),
        REF_FULL => match hostver.trim() {
            "race" => RACE_FULL.to_string(),
            "watch" => WATCH_FULL.to_string(),
            "nowatch" => NO_WATCHERS.to_string(),
            h => match h.strip_prefix("lobby ").and_then(|n| n.trim().parse::<usize>().ok()).filter(|n| *n > 0) {
                Some(n) => format!("The lobby is full: {}.", crate::link::places_words(n)),
                None => LOBBY_FULL.to_string(),
            },
        },
        r => format!("The host refused this racer (reason {r})."),
    }
}

pub fn password_words(text: &str) -> Option<String> {
    if text == refusal_text(REF_NEEDPW, "", "") {
        Some(iq_joinauth::NEEDS.to_string())
    } else if text == refusal_text(REF_BADPW, "", "") {
        Some(iq_joinauth::WRONG.to_string())
    } else {
        iq_joinauth::is_password_refusal(text).then(|| text.to_string())
    }
}

pub const SETQMAGIC: u32 = 0x4A4D_5251;
pub const SETRMAGIC: u32 = 0x4A4D_5253;
pub const SETQSIZE: usize = 12;
pub const SETTINGS_MAX: usize = 1200;

pub fn encode_settings_request(build_tag: u32, pw_tag: u32) -> Vec<u8> {
    let mut b = Vec::with_capacity(SETQSIZE);
    b.extend_from_slice(&SETQMAGIC.to_le_bytes());
    b.extend_from_slice(&build_tag.to_le_bytes());
    b.extend_from_slice(&pw_tag.to_le_bytes());
    b
}

pub fn encode_settings_request_car(build_tag: u32, pw_tag: u32, car: &str) -> Vec<u8> {
    let mut b = encode_settings_request(build_tag, pw_tag);
    let mut n = car.len().min(32);
    while !car.is_char_boundary(n) { n -= 1; }
    b.push(n as u8);
    b.extend_from_slice(&car.as_bytes()[..n]);
    b
}

pub fn is_settings_request(buf: &[u8]) -> bool { buf.len() >= SETQSIZE && u32le(buf, 0) == SETQMAGIC }

pub fn decode_settings_request(buf: &[u8]) -> Option<(u32, u32)> {
    decode_settings_request_car(buf).map(|(b, p, _)| (b, p))
}

pub fn decode_settings_request_car(buf: &[u8]) -> Option<(u32, u32, Option<String>)> {
    decode_settings_request_who(buf).map(|(b, p, car, _)| (b, p, car))
}

pub fn encode_settings_request_who(build_tag: u32, pw_tag: u32, car: &str, name: &str) -> Vec<u8> {
    let cut = |t: &str| { let mut n = t.len().min(32); while !t.is_char_boundary(n) { n -= 1; } t.as_bytes()[..n].to_vec() };
    let (c, n) = (cut(car), cut(name.trim()));
    if n.is_empty() { return if c.is_empty() { encode_settings_request(build_tag, pw_tag) } else { encode_settings_request_car(build_tag, pw_tag, car) }; }
    let mut b = encode_settings_request(build_tag, pw_tag);
    b.push(c.len() as u8);
    b.extend_from_slice(&c);
    b.push(n.len() as u8);
    b.extend_from_slice(&n);
    b
}

pub fn decode_settings_request_who(buf: &[u8]) -> Option<(u32, u32, Option<String>, Option<String>)> {
    if !is_settings_request(buf) { return None; }
    let txt = |b: &[u8]| Some(String::from_utf8_lossy(b).into_owned()).filter(|t| !t.is_empty());
    let (car, name) = if buf.len() == SETQSIZE { (None, None) } else {
        let c = buf[SETQSIZE] as usize;
        let after = SETQSIZE + 1 + c;
        if buf.len() == after && c > 0 { (txt(&buf[SETQSIZE + 1..after]), None) }
        else if buf.len() > after && buf.len() == after + 1 + buf[after] as usize && buf[after] > 0 { (txt(&buf[SETQSIZE + 1..after]), txt(&buf[after + 1..])) }
        else { return None }
    };
    Some((u32le(buf, 4), u32le(buf, 8), car, name))
}

pub fn encode_settings(text: &str) -> Vec<u8> {
    let mut n = text.len().min(SETTINGS_MAX);
    while !text.is_char_boundary(n) { n -= 1; }
    let mut b = Vec::with_capacity(6 + n);
    b.extend_from_slice(&SETRMAGIC.to_le_bytes());
    b.extend_from_slice(&(n as u16).to_le_bytes());
    b.extend_from_slice(&text.as_bytes()[..n]);
    b
}

pub fn decode_settings(buf: &[u8]) -> Option<String> {
    if buf.len() < 6 || u32le(buf, 0) != SETRMAGIC { return None; }
    let n = u16::from_le_bytes([buf[4], buf[5]]) as usize;
    (buf.len() == 6 + n).then(|| String::from_utf8_lossy(&buf[6..]).into_owned())
}

pub fn roster_text(r: &std::collections::BTreeMap<u8, (String, String)>) -> String {
    let mut out = String::new();
    for (id, (name, colour)) in r {
        let mut n = name.trim().replace(['\t', '\n'], " ");
        let mut k = n.len().min(16);
        while !n.is_char_boundary(k) { k -= 1; }
        n.truncate(k);
        let line = format!("{id}\t{colour}\t{n}\n");
        if out.len() + line.len() > 255 { break; }
        out += &line;
    }
    out
}

pub const AIDMAGIC: u32 = 0x4A4D_5244;
pub const AID_AUTO_GEARS: &str = "auto_gears";
pub const AID_AI_DRIVER: &str = "ai_driver";
pub const AID_RECOVER: &str = "recover";
pub const AID_DEFS: &[iq_common::aids::AidDef] = &[
    iq_common::aids::AidDef { id: AID_AUTO_GEARS, label: "automatic gears" },
    iq_common::aids::AidDef { id: AID_AI_DRIVER, label: "AI driver" },
    iq_common::aids::AidDef { id: AID_RECOVER, label: "put back on the road (Shift+R)" },
];
pub fn aid_words(ids: Option<&str>) -> String {
    let Some(ids) = ids else { return iq_common::aids::NOT_TOLD_TEXT.to_string() };
    let set = iq_common::aids::decode(ids);
    let v: Vec<&str> = AID_DEFS.iter().filter(|d| set.contains(d.id)).map(|d| d.label).collect();
    if v.is_empty() { "none".into() } else { v.join(", ") }
}
pub const AIDS_MAX: usize = 900;

pub fn encode_aids(text: &str) -> Vec<u8> {
    let mut n = text.len().min(AIDS_MAX);
    while !text.is_char_boundary(n) { n -= 1; }
    let mut b = Vec::with_capacity(6 + n);
    b.extend_from_slice(&AIDMAGIC.to_le_bytes());
    b.extend_from_slice(&(n as u16).to_le_bytes());
    b.extend_from_slice(&text.as_bytes()[..n]);
    b
}

pub fn decode_aids(buf: &[u8]) -> Option<String> {
    if buf.len() < 6 || u32le(buf, 0) != AIDMAGIC { return None; }
    let n = u16::from_le_bytes([buf[4], buf[5]]) as usize;
    (buf.len() == 6 + n).then(|| String::from_utf8_lossy(&buf[6..]).into_owned())
}

pub fn aids_table_text(rule_off: bool, table: &std::collections::BTreeMap<u8, Option<String>>) -> String {
    let mut t = format!("rule\t{}\n", rule_off as u8);
    for (id, ids) in table {
        t += &format!("{id}\t{}\n", ids.as_deref().unwrap_or("?"));
    }
    t
}

pub fn parse_aids_table(text: &str) -> (bool, std::collections::BTreeMap<u8, Option<String>>) {
    let mut off = false;
    let mut m = std::collections::BTreeMap::new();
    for l in text.lines() {
        let (k, v) = l.split_once('\t').unwrap_or((l, ""));
        if k == "rule" { off = v.trim() == "1"; continue; }
        if let Ok(id) = k.trim().parse::<u8>() {
            if (1..AI_ID0).contains(&id) { m.insert(id, if v.trim() == "?" { None } else { Some(v.trim().to_string()) }); }
        }
    }
    (off, m)
}

pub fn parse_roster(text: &str) -> std::collections::BTreeMap<u8, (String, String)> {
    let mut r = std::collections::BTreeMap::new();
    for l in text.lines() {
        let mut f = l.splitn(3, '\t');
        let (Some(id), Some(c), Some(n)) = (f.next(), f.next(), f.next()) else { continue };
        if let Ok(id) = id.trim().parse::<u8>() { if (1..AI_ID0).contains(&id) { r.insert(id, (n.to_string(), c.trim().to_string())); } }
    }
    r
}

pub fn own_or_free_colour(want: &str, taken: &[String], palette: &[String]) -> String {
    let want = want.trim();
    let ok = |c: &str| !c.is_empty() && (palette.is_empty() || palette.iter().any(|p| p == c)) && !taken.iter().any(|t| t == c);
    if ok(want) { return want.to_string(); }
    nearest_free_colour(want, taken, palette).unwrap_or_else(|| want.to_string())
}

pub const PLAYER_RGB: [(&str, (u8, u8, u8)); 7] = [
    ("orange", (230, 159, 0)), ("sky", (86, 180, 233)), ("yellow", (240, 228, 66)), ("violet", (145, 115, 255)),
    ("magenta", (190, 10, 180)), ("pink", (204, 121, 167)), ("red", (213, 94, 0)),
];

pub fn nearest_free_colour(want: &str, taken: &[String], palette: &[String]) -> Option<String> {
    let rgb = |k: &str| PLAYER_RGB.iter().find(|c| c.0 == k).map(|c| c.1);
    let free = palette.iter().filter(|p| !taken.iter().any(|t| t == *p));
    let Some(w) = rgb(want.trim()) else { return free.cloned().next() };
    let dist = |c: &str| -> f64 {
        let Some(c) = rgb(c) else { return f64::MAX };
        let r = (w.0 as f64 + c.0 as f64) / 2.0;
        let (dr, dg, db) = (w.0 as f64 - c.0 as f64, w.1 as f64 - c.1 as f64, w.2 as f64 - c.2 as f64);
        (2.0 + r / 256.0) * dr * dr + 4.0 * dg * dg + (2.0 + (255.0 - r) / 256.0) * db * db
    };
    let mut best: Option<(&String, f64)> = None;
    for p in free {
        let d = dist(p);
        if best.as_ref().map_or(true, |b| d < b.1) { best = Some((p, d)); }
    }
    best.map(|b| b.0.clone())
}
