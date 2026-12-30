// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

pub const LANGUAGES: [(&str, &str); 11] = [
    ("en", "English"),
    ("de", "Deutsch"),
    ("es", "Español"),
    ("fr", "Français"),
    ("ru", "Русский"),
    ("ua", "Українська"),
    ("tr", "Türkçe"),
    ("cn", "中文 (简体)"),
    ("tw", "中文 (繁體)"),
    ("jp", "日本語"),
    ("ko", "한국어"),
];

fn mo_bytes(lang: &str) -> &'static [u8] {
    match lang {
        "de" => include_bytes!("../data/katrain_de.mo"),
        "es" => include_bytes!("../data/katrain_es.mo"),
        "fr" => include_bytes!("../data/katrain_fr.mo"),
        "ru" => include_bytes!("../data/katrain_ru.mo"),
        "ua" => include_bytes!("../data/katrain_ua.mo"),
        "tr" => include_bytes!("../data/katrain_tr.mo"),
        "cn" => include_bytes!("../data/katrain_cn.mo"),
        "tw" => include_bytes!("../data/katrain_tw.mo"),
        "jp" => include_bytes!("../data/katrain_jp.mo"),
        "ko" => include_bytes!("../data/katrain_ko.mo"),
        _ => include_bytes!("../data/katrain_en.mo"),
    }
}

static LANG: RwLock<&'static str> = RwLock::new("en");

fn u32_at(b: &[u8], off: usize, big: bool) -> usize {
    let a = [b[off], b[off + 1], b[off + 2], b[off + 3]];
    (if big { u32::from_be_bytes(a) } else { u32::from_le_bytes(a) }) as usize
}

fn parse_mo(b: &[u8]) -> HashMap<String, String> {
    let mut cat = HashMap::new();
    if b.len() < 28 {
        return cat;
    }
    let magic = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let big = match magic {
        0x950412de => false,
        0xde120495 => true,
        _ => return cat,
    };
    let n = u32_at(b, 8, big);
    let (o, t) = (u32_at(b, 12, big), u32_at(b, 16, big));
    for i in 0..n {
        let (ol, oo) = (u32_at(b, o + 8 * i, big), u32_at(b, o + 8 * i + 4, big));
        let (tl, to) = (u32_at(b, t + 8 * i, big), u32_at(b, t + 8 * i + 4, big));
        let (Ok(k), Ok(v)) = (std::str::from_utf8(&b[oo..oo + ol]), std::str::from_utf8(&b[to..to + tl])) else {
            continue;
        };
        if k.contains('\0') || k.is_empty() {
            continue;
        }
        cat.insert(k.to_string(), v.to_string());
    }
    cat
}

fn catalog() -> &'static HashMap<String, String> {
    static C: OnceLock<HashMap<String, String>> = OnceLock::new();
    C.get_or_init(|| parse_mo(mo_bytes("en")))
}

type LangMap = RwLock<HashMap<&'static str, &'static HashMap<String, String>>>;

fn lang_catalog(lang: &'static str) -> &'static HashMap<String, String> {
    static C: OnceLock<LangMap> = OnceLock::new();
    let m = C.get_or_init(|| RwLock::new(HashMap::new()));
    if let Some(c) = m.read().unwrap_or_else(|e| e.into_inner()).get(lang) {
        return c;
    }
    let c: &'static HashMap<String, String> = Box::leak(Box::new(parse_mo(mo_bytes(lang))));
    m.write().unwrap_or_else(|e| e.into_inner()).insert(lang, c);
    c
}

pub fn set_lang(code: &str) -> bool {
    match LANGUAGES.iter().find(|(c, _)| *c == code) {
        Some((c, _)) => {
            *LANG.write().unwrap_or_else(|e| e.into_inner()) = c;
            true
        }
        None => false,
    }
}

pub fn lang() -> &'static str {
    *LANG.read().unwrap_or_else(|e| e.into_inner())
}

pub fn tr(msgid: &str) -> String {
    let l = lang();
    if l != "en" {
        if let Some(s) = lang_catalog(l).get(msgid).filter(|s| !s.is_empty()) {
            return s.clone();
        }
    }
    catalog().get(msgid).cloned().unwrap_or_else(|| msgid.to_string())
}

#[derive(Debug, Clone)]
pub enum Arg {
    S(String),
    I(i64),
    F(f64),
}

impl From<&str> for Arg {
    fn from(s: &str) -> Arg {
        Arg::S(s.to_string())
    }
}
impl From<String> for Arg {
    fn from(s: String) -> Arg {
        Arg::S(s)
    }
}
impl From<i64> for Arg {
    fn from(i: i64) -> Arg {
        Arg::I(i)
    }
}
impl From<i32> for Arg {
    fn from(i: i32) -> Arg {
        Arg::I(i as i64)
    }
}
impl From<f64> for Arg {
    fn from(f: f64) -> Arg {
        Arg::F(f)
    }
}
impl From<Option<String>> for Arg {
    fn from(s: Option<String>) -> Arg {
        Arg::S(s.unwrap_or_else(|| "None".to_string()))
    }
}

fn fmt_spec(a: &Arg, spec: &str) -> String {
    let f = match a {
        Arg::F(f) => *f,
        Arg::I(i) => *i as f64,
        Arg::S(s) => return s.clone(),
    };
    if let Some(p) = spec.strip_prefix('.') {
        if let Some(n) = p.strip_suffix('f').and_then(|n| n.parse::<usize>().ok()) {
            return format!("{f:.n$}");
        }
        if let Some(n) = p.strip_suffix('%').and_then(|n| n.parse::<usize>().ok()) {
            return format!("{:.n$}%", f * 100.0);
        }
    }
    match a {
        Arg::I(i) => i.to_string(),
        _ => crate::query::py_float_repr(f),
    }
}

pub fn pyfmt(template: &str, args: &[(&str, Arg)]) -> String {
    let cs: Vec<char> = template.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        match cs[i] {
            '{' if cs.get(i + 1) == Some(&'{') => {
                out.push('{');
                i += 2;
            }
            '}' if cs.get(i + 1) == Some(&'}') => {
                out.push('}');
                i += 2;
            }
            '{' => {
                let end = cs[i..].iter().position(|&c| c == '}').map(|p| i + p).unwrap_or(cs.len());
                let field: String = cs[i + 1..end].iter().collect();
                let (name, spec) = field.split_once(':').unwrap_or((&field, ""));
                match args.iter().find(|(k, _)| *k == name) {
                    Some((_, a)) => out.push_str(&fmt_spec(a, spec)),
                    None => panic!("pyfmt: no argument {name} for {template:?}"),
                }
                i = end + 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

pub fn trf(msgid: &str, args: &[(&str, Arg)]) -> String {
    pyfmt(&tr(msgid), args)
}
