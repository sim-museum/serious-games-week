// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub enum Val {
    I(i64),
    F(f64),
    S(String),
    B(bool),
    L(Vec<Val>),
    T(BTreeMap<String, Val>),
}

impl Val {
    pub fn from_toml(v: &toml::Value) -> Val {
        match v {
            toml::Value::Integer(i) => Val::I(*i),
            toml::Value::Float(f) => Val::F(*f),
            toml::Value::String(s) => Val::S(s.clone()),
            toml::Value::Boolean(b) => Val::B(*b),
            toml::Value::Array(a) => Val::L(a.iter().map(Val::from_toml).collect()),
            toml::Value::Table(t) => Val::T(t.iter().map(|(k, v)| (k.clone(), Val::from_toml(v))).collect()),
            toml::Value::Datetime(d) => Val::S(d.to_string()),
        }
    }
    pub fn f(&self) -> f64 {
        match self {
            Val::I(i) => *i as f64,
            Val::F(f) => *f,
            Val::B(b) => *b as i64 as f64,
            Val::S(s) => s.trim().parse().unwrap_or(f64::NAN),
            _ => f64::NAN,
        }
    }
    pub fn list(&self) -> &[Val] {
        match self {
            Val::L(l) => l,
            _ => &[],
        }
    }
    pub fn flist(&self) -> Vec<f64> {
        self.list().iter().map(|v| v.f()).collect()
    }
    pub fn is_str(&self) -> bool {
        matches!(self, Val::S(_))
    }
    pub fn text(&self) -> String {
        match self {
            Val::I(i) => i.to_string(),
            Val::F(f) => py_repr(*f),
            Val::S(s) => s.clone(),
            Val::B(b) => if *b { "True".into() } else { "False".into() },
            _ => String::new(),
        }
    }
    pub fn fl(v: &[f64]) -> Val {
        Val::L(v.iter().map(|x| Val::F(*x)).collect())
    }
}

pub fn py_eq(a: &Val, b: &Val) -> bool {
    match (a, b) {
        (Val::S(x), Val::S(y)) => x == y,
        (Val::L(x), Val::L(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| py_eq(p, q)),
        (Val::T(x), Val::T(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| py_eq(v, w))),
        (Val::S(_), _) | (_, Val::S(_)) | (Val::L(_), _) | (_, Val::L(_)) | (Val::T(_), _) | (_, Val::T(_)) => false,
        (x, y) => x.f() == y.f(),
    }
}

pub fn py_repr(v: f64) -> String {
    if v.is_nan() {
        return "nan".into();
    }
    if v.is_infinite() {
        return if v > 0.0 { "inf".into() } else { "-inf".into() };
    }
    if v == 0.0 {
        return if v.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    let sign = if v < 0.0 { "-" } else { "" };
    let s = format!("{:e}", v.abs());
    let (m, e) = s.split_once('e').unwrap();
    let exp: i32 = e.parse().unwrap();
    let digits: String = m.replace('.', "");
    if !(-4..16).contains(&exp) {
        let mant = if digits.len() > 1 { format!("{}.{}", &digits[..1], &digits[1..]) } else { digits.clone() };
        format!("{sign}{mant}e{}{:02}", if exp < 0 { '-' } else { '+' }, exp.abs())
    } else if exp >= 0 {
        let il = exp as usize + 1;
        if digits.len() <= il {
            format!("{sign}{digits}{}.0", "0".repeat(il - digits.len()))
        } else {
            format!("{sign}{}.{}", &digits[..il], &digits[il..])
        }
    } else {
        format!("{sign}0.{}{digits}", "0".repeat((-exp - 1) as usize))
    }
}

pub fn fmt_g(v: f64) -> String {
    if v == 0.0 {
        return if v.is_sign_negative() { "-0".into() } else { "0".into() };
    }
    if !v.is_finite() {
        return py_repr(v);
    }
    let s = format!("{:.5e}", v);
    let (m, e) = s.split_once('e').unwrap();
    let exp: i32 = e.parse().unwrap();
    let strip = |t: String| -> String {
        if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t }
    };
    if exp < -4 || exp >= 6 {
        format!("{}e{}{:02}", strip(m.to_string()), if exp < 0 { '-' } else { '+' }, exp.abs())
    } else {
        strip(format!("{:.*}", (5 - exp) as usize, v))
    }
}

pub fn rnd(x: f64) -> f64 {
    x.round_ties_even()
}
pub fn rnd1(x: f64) -> f64 {
    format!("{x:.1}").parse().unwrap()
}
pub fn rnd3(x: f64) -> f64 {
    format!("{x:.3}").parse().unwrap()
}
