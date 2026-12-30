// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i64),
    Bool(bool),
    F64(f64),
    F32(f32),
    Str(String),
    Sym(String),
    Tuple(Vec<Value>),
    Array(Vec<Value>),
    Named(Vec<(String, Value)>),
    Dict(Vec<(String, Value)>),
    Set(Vec<Value>),
    Null,
}
use Value::*;

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Named(v) | Dict(v) => v.iter().find(|e| e.0 == key).map(|e| &e.1),
            _ => None,
        }
    }
    pub fn at(&self, i: usize) -> Option<&Value> {
        match self {
            Tuple(v) | Array(v) | Set(v) => v.get(i),
            _ => None,
        }
    }
    pub fn f64(&self) -> Option<f64> {
        match self {
            F64(x) => Some(*x),
            _ => None,
        }
    }
    pub fn int(&self) -> Option<i64> {
        match self {
            Int(x) => Some(*x),
            _ => None,
        }
    }
    pub fn str(&self) -> Option<&str> {
        match self {
            Str(s) | Sym(s) => Some(s),
            _ => None,
        }
    }
    pub fn to_json(&self) -> String {
        let mut o = String::new();
        self.write(&mut o);
        o
    }
    fn write(&self, o: &mut String) {
        fn list(o: &mut String, v: &[Value]) {
            o.push('[');
            for (i, x) in v.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                x.write(o);
            }
            o.push(']');
        }
        fn pairs(o: &mut String, v: &[(String, Value)]) {
            o.push('[');
            for (i, (k, x)) in v.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                o.push('[');
                esc(o, k);
                o.push(',');
                x.write(o);
                o.push(']');
            }
            o.push(']');
        }
        match self {
            Int(x) => o.push_str(&x.to_string()),
            Bool(b) => o.push_str(if *b { "true" } else { "false" }),
            F64(x) => o.push_str(&format!("\"f:{:016x}\"", x.to_bits())),
            F32(x) => o.push_str(&format!("\"g:{:08x}\"", x.to_bits())),
            Str(s) => esc(o, &format!("s:{s}")),
            Sym(s) => esc(o, &format!("y:{s}")),
            Tuple(v) => {
                o.push_str("{\"t\":");
                list(o, v);
                o.push('}');
            }
            Array(v) => {
                o.push_str("{\"a\":");
                list(o, v);
                o.push('}');
            }
            Set(v) => {
                o.push_str("{\"set\":");
                list(o, v);
                o.push('}');
            }
            Named(v) => {
                o.push_str("{\"n\":");
                pairs(o, v);
                o.push('}');
            }
            Dict(v) => {
                o.push_str("{\"d\":");
                pairs(o, v);
                o.push('}');
            }
            Null => o.push_str("null"),
        }
    }
    pub fn from_json(text: &str) -> Result<Value, String> {
        let b = text.as_bytes();
        let mut i = 0;
        let v = parse(b, &mut i)?;
        if i != b.len() {
            return Err("trailing text".into());
        }
        Ok(v)
    }
}

fn esc(o: &mut String, s: &str) {
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u00{:02x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
}

fn string(b: &[u8], i: &mut usize) -> Result<String, String> {
    if b.get(*i) != Some(&b'"') {
        return Err(format!("expected a string at {i}"));
    }
    *i += 1;
    let mut out = Vec::new();
    while *i < b.len() && b[*i] != b'"' {
        if b[*i] == b'\\' {
            *i += 1;
            match b[*i] {
                b'"' => out.push(b'"'),
                b'\\' => out.push(b'\\'),
                b'u' => {
                    let h = std::str::from_utf8(&b[*i + 1..*i + 5]).map_err(|e| e.to_string())?;
                    let c = char::from_u32(u32::from_str_radix(h, 16).map_err(|e| e.to_string())?).ok_or("bad \\u")?;
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                    *i += 4;
                }
                _ => return Err("bad escape".into()),
            }
        } else {
            out.push(b[*i]);
        }
        *i += 1;
    }
    *i += 1;
    String::from_utf8(out).map_err(|e| e.to_string())
}
fn expect(b: &[u8], i: &mut usize, c: u8) -> Result<(), String> {
    if b.get(*i) == Some(&c) {
        *i += 1;
        Ok(())
    } else {
        Err(format!("expected '{}' at {}", c as char, i))
    }
}
fn items(b: &[u8], i: &mut usize) -> Result<Vec<Value>, String> {
    expect(b, i, b'[')?;
    let mut v = Vec::new();
    while b.get(*i) != Some(&b']') {
        v.push(parse(b, i)?);
        if b.get(*i) == Some(&b',') {
            *i += 1;
        }
    }
    *i += 1;
    Ok(v)
}
fn parse(b: &[u8], i: &mut usize) -> Result<Value, String> {
    match b.get(*i) {
        Some(b'"') => {
            let s = string(b, i)?;
            let (tag, rest) = s.split_at(2.min(s.len()));
            Ok(match tag {
                "f:" => F64(f64::from_bits(u64::from_str_radix(rest, 16).map_err(|e| e.to_string())?)),
                "g:" => F32(f32::from_bits(u32::from_str_radix(rest, 16).map_err(|e| e.to_string())?)),
                "s:" => Str(rest.to_string()),
                "y:" => Sym(rest.to_string()),
                _ => return Err(format!("bad tag {tag}")),
            })
        }
        Some(b'{') => {
            *i += 1;
            let key = string(b, i)?;
            expect(b, i, b':')?;
            let v = match key.as_str() {
                "t" => Tuple(items(b, i)?),
                "a" => Array(items(b, i)?),
                "set" => Set(items(b, i)?),
                "n" | "d" => {
                    let mut out = Vec::new();
                    expect(b, i, b'[')?;
                    while b.get(*i) != Some(&b']') {
                        expect(b, i, b'[')?;
                        let k = string(b, i)?;
                        expect(b, i, b',')?;
                        let v = parse(b, i)?;
                        expect(b, i, b']')?;
                        out.push((k, v));
                        if b.get(*i) == Some(&b',') {
                            *i += 1;
                        }
                    }
                    *i += 1;
                    if key == "n" { Named(out) } else { Dict(out) }
                }
                _ => return Err(format!("bad form {key}")),
            };
            expect(b, i, b'}')?;
            Ok(v)
        }
        Some(b't') if b[*i..].starts_with(b"true") => {
            *i += 4;
            Ok(Bool(true))
        }
        Some(b'f') if b[*i..].starts_with(b"false") => {
            *i += 5;
            Ok(Bool(false))
        }
        Some(b'n') if b[*i..].starts_with(b"null") => {
            *i += 4;
            Ok(Null)
        }
        Some(_) => {
            let s = *i;
            while *i < b.len() && (b[*i] == b'-' || b[*i].is_ascii_digit()) {
                *i += 1;
            }
            std::str::from_utf8(&b[s..*i]).unwrap().parse().map(Int).map_err(|_| format!("bad number at {s}"))
        }
        None => Err("unexpected end".into()),
    }
}
pub fn classic55() -> Value {
    Value::from_json(include_str!("../data/classic55.json")).expect("classic55.json")
}
pub fn carset_consts() -> Value {
    Value::from_json(include_str!("../data/carset_consts.json")).expect("carset_consts.json")
}
