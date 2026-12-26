// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{dat, jfmt, setup_text as st, trk};

pub fn fnv(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for &b in bytes {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    h
}
fn fnvbits(v: &[f64]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for x in v {
        for i in 0..8 {
            h = (h ^ ((x.to_bits() >> (8 * i)) & 0xff)).wrapping_mul(0x100000001b3);
        }
    }
    h
}
fn hx(u: u64) -> String {
    format!("{u:016x}")
}
pub fn jb(x: f64) -> String {
    format!("\"{:016x}\"", x.to_bits())
}
pub fn js(s: &[u8]) -> Vec<u8> {
    let mut o = vec![b'"'];
    for &b in s {
        match b {
            b'"' => o.extend_from_slice(b"\\\""),
            b'\\' => o.extend_from_slice(b"\\\\"),
            0..=0x1f => o.extend_from_slice(format!("\\u00{b:02x}").as_bytes()),
            _ => o.push(b),
        }
    }
    o.push(b'"');
    o
}
pub fn jss(s: &str) -> String {
    String::from_utf8(js(s.as_bytes())).unwrap()
}

fn cldump(pts: &[(f64, f64)]) -> String {
    if pts.is_empty() {
        return "{\"err\":true}".into();
    }
    let flat: Vec<f64> = pts.iter().flat_map(|p| [p.0, p.1]).collect();
    let (f, l) = (pts[0], pts[pts.len() - 1]);
    format!("{{\"n\":{},\"hash\":\"{}\",\"first\":[{},{}],\"last\":[{},{}]}}", pts.len(), hx(fnvbits(&flat)), jb(f.0), jb(f.1), jb(l.0), jb(l.1))
}
pub fn trkdump(b: &[u8]) -> String {
    let mut parts = Vec::new();
    for sd in [20i64, 5, 1] {
        let body = match trk::trk_centreline(b, sd, true) {
            Ok(p) => cldump(&p),
            Err(_) => "{\"err\":true}".into(),
        };
        parts.push(format!("\"cl{sd}\":{body}"));
    }
    let alt = match trk::trk_altitude(b) {
        Ok(ta) => {
            let mut hs = Vec::new();
            let tot = ta.total;
            for k in 0..300i64 {
                for lat in [-14.0, -9.5, -3.2, 0.0, 0.37, 4.9, 8.8, 14.0] {
                    let s = tot * k as f64 / 299.0 + (k % 7) as f64 * 13.37 - 20.0;
                    hs.push(ta.height(s, lat));
                }
            }
            format!(
                "{{\"nsec\":{},\"ntr\":{},\"S0\":\"{}\",\"L\":\"{}\",\"lat\":\"{}\",\"coef\":\"{}\",\"total\":{},\"hsamp\":\"{}\"}}",
                ta.l.len(), ta.lat.len(), hx(fnvbits(&ta.s0)), hx(fnvbits(&ta.l)), hx(fnvbits(&ta.lat)), hx(fnvbits(&ta.coef)), jb(ta.total), hx(fnvbits(&hs))
            )
        }
        Err(_) => "{\"err\":true}".into(),
    };
    parts.push(format!("\"alt\":{alt}"));
    format!("{{{}}}", parts.join(","))
}
pub fn datdump(d: &dat::Dat) -> Vec<u8> {
    let mut o = Vec::new();
    o.extend_from_slice(format!("\"n\":{},\"entries\":[", d.entries.len()).as_bytes());
    for (i, (k, &(off, sz))) in d.entries.iter().enumerate() {
        if i > 0 {
            o.push(b',');
        }
        o.push(b'[');
        o.extend(js(k));
        let bytes = d.file(k).unwrap();
        debug_assert!(off + sz <= d.len_bytes());
        o.extend_from_slice(format!(",{},\"{}\"]", sz, hx(fnv(bytes))).as_bytes());
    }
    o.extend_from_slice(b"],\"trk\":{");
    let mut first = true;
    for k in d.entries.keys() {
        if k.ends_with(b".trk") {
            if !first {
                o.push(b',');
            }
            first = false;
            o.extend(js(k));
            o.push(b':');
            o.extend_from_slice(trkdump(d.file(k).unwrap()).as_bytes());
        }
    }
    o.push(b'}');
    o
}
pub fn dat_line(rel: &str, path: &std::path::Path, legacy: bool) -> Vec<u8> {
    let mut o = format!("{{\"path\":{},", jss(rel)).into_bytes();
    match dat::parse_dat(path, legacy) {
        Ok(d) => o.extend(datdump(&d)),
        Err(e) => o.extend_from_slice(format!("\"err\":{}", jss(&e)).as_bytes()),
    }
    o.push(b'}');
    o
}
pub fn trk_line(rel: &str, b: &[u8]) -> String {
    format!("{{\"path\":{},\"trk\":{}}}", jss(rel), trkdump(b))
}

pub fn docjson(d: &st::SetupDoc) -> String {
    let secs: Vec<String> = d
        .sections
        .iter()
        .map(|(s, es)| {
            let e: Vec<String> = es.iter().map(|(k, v, u)| format!("[{},{},{}]", jss(k), jss(v), jss(u))).collect();
            format!("[{},[{}]]", jss(s), e.join(","))
        })
        .collect();
    format!("[{}]", secs.join(","))
}
fn valjson(v: &st::PVal) -> String {
    match v {
        st::PVal::Num(x) => jb(*x),
        st::PVal::Str(s) => jss(s),
        st::PVal::Gears(g) => format!("[{}]", g.iter().map(|x| jb(*x)).collect::<Vec<_>>().join(",")),
        st::PVal::Corner(c) => format!("[{}]", c.iter().map(|x| jb(*x)).collect::<Vec<_>>().join(",")),
        st::PVal::Shock(c) => format!("[{}]", c.iter().map(|x| format!("[{},{}]", jb(x.0), jb(x.1))).collect::<Vec<_>>().join(",")),
    }
}
pub fn paramsjson(pp: &st::Params) -> String {
    format!("[{}]", pp.iter().map(|(k, v)| format!("[{},{}]", jss(k), valjson(v))).collect::<Vec<_>>().join(","))
}
pub fn textcase(text: &str, source: &str, full: bool) -> String {
    match st::parse_setup_text(text, source) {
        Err(e) => format!("\"err\":{}", jss(&e)),
        Ok(doc) => {
            let dj = docjson(&doc);
            let mut s = format!("\"doc\":{}", if full { dj } else { format!("\"{}\"", hx(fnv(dj.as_bytes()))) });
            s += &format!(",\"text1\":\"{}\"", hx(fnv(st::setup_text_string(&doc, st::DEFAULT_TITLE).as_bytes())));
            match st::setup_params_of(&doc) {
                Ok(pp) => {
                    s += &format!(",\"params\":{}", paramsjson(&pp));
                    let t2 = st::setup_doc(&pp).map(|d| hx(fnv(st::setup_text_string(&d, st::DEFAULT_TITLE).as_bytes())));
                    s += &format!(",\"text2\":\"{}\"", t2.unwrap_or_default());
                }
                Err(e) => s += &format!(",\"perr\":{}", jss(&e)),
            }
            s
        }
    }
}
pub fn setup_text_line(rel: &str, text: &str) -> String {
    format!("{{\"path\":{},{}}}", jss(rel), textcase(text, "f", true))
}
pub fn classic_line(rel: &str, b: &[u8]) -> String {
    let body = (|| -> Result<String, String> {
        let doc = st::classic_import(b)?;
        let out = st::classic_export(&doc)?;
        let t = st::setup_text_string(&doc, st::DEFAULT_TITLE);
        let d2 = st::parse_setup_text(&t, "f")?;
        Ok(format!(
            "\"doc\":\"{}\",\"text\":\"{}\",\"export\":\"{}\",\"same\":{},\"redoc\":\"{}\",\"reexport\":\"{}\"",
            hx(fnv(docjson(&doc).as_bytes())), hx(fnv(t.as_bytes())), hx(fnv(&out)), out == b, hx(fnv(docjson(&d2).as_bytes())), hx(fnv(&st::classic_export(&d2)?))
        ))
    })();
    match body {
        Ok(s) => format!("{{\"path\":{},{}}}", jss(rel), s),
        Err(e) => format!("{{\"path\":{},\"err\":{}}}", jss(rel), jss(&e)),
    }
}

pub fn num_line(s: &str) -> String {
    let f64v = jfmt::tryparse_f64(s).map(jb).unwrap_or("null".into());
    let f32v = jfmt::tryparse_f32(s).map(|v| format!("\"{:08x}\"", v.to_bits())).unwrap_or("null".into());
    format!("{{\"k\":\"num\",\"s\":{},\"f64\":{},\"f32\":{}}}", jss(s), f64v, f32v)
}
