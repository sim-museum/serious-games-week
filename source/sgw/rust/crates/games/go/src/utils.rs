// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::query::py_float_repr;
use iq_common::pyrandom::PyRandom;
use serde_json::Value;

pub fn var_to_grid<T: Clone>(array: &[T], size: (i32, i32)) -> Vec<Vec<T>> {
    let (sx, sy) = (size.0.max(0) as usize, size.1.max(0) as usize);
    let mut grid: Vec<Vec<T>> = vec![vec![]; sy];
    let mut ix = 0usize;
    for y in (0..sy).rev() {
        let lo = ix.min(array.len());
        let hi = (ix + sx).min(array.len());
        grid[y] = array[lo..hi].to_vec();
        ix += sx;
    }
    grid
}

pub fn evaluation_class(points_lost: f64, eval_thresholds: &[f64]) -> usize {
    let mut i = 0;
    while i + 1 < eval_thresholds.len() && points_lost < eval_thresholds[i] {
        i += 1;
    }
    i
}

pub fn format_visits(n: i64) -> String {
    let f = n as f64;
    if n < 1000 {
        return n.to_string();
    }
    if f < 1e5 {
        return format!("{:.1}k", f / 1000.0);
    }
    if f < 1e6 {
        return format!("{:.0}k", f / 1000.0);
    }
    format!("{:.0}M", f / 1e6)
}

pub fn weighted_selection_without_replacement<T: Clone>(items: &[T], weight: impl Fn(&T) -> f64, pick_n: usize, rng: &mut PyRandom) -> Vec<T> {
    let mut elt: Vec<(f64, usize)> = items
        .iter()
        .enumerate()
        .map(|(i, it)| (rng.random().ln() / (weight(it) + 1e-18), i))
        .collect();
    elt.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    elt.into_iter().take(pick_n).map(|(_, i)| items[i].clone()).collect()
}

pub fn interp_ix(lst: &[f64], x: f64) -> (usize, f64) {
    let mut i = 0usize;
    while i + 1 + 1 < lst.len() && lst[i + 1] < x {
        i += 1;
    }
    let t = ((x - lst[i]) / (lst[i + 1] - lst[i])).min(1.0).max(0.0);
    (i, t)
}

pub fn interp1d(lst: &[(f64, f64)], x: f64) -> f64 {
    let xs: Vec<f64> = lst.iter().map(|p| p.0).collect();
    let (i, t) = interp_ix(&xs, x);
    (1.0 - t) * lst[i].1 + t * lst[i + 1].1
}

pub fn interp2d(xs: &[f64], ys: &[f64], matrix: &[&[f64]], x: f64, y: f64) -> f64 {
    let (i, t) = interp_ix(xs, x);
    let (j, s) = interp_ix(ys, y);
    matrix[j][i] * (1.0 - t) * (1.0 - s) + matrix[j][i + 1] * t * (1.0 - s) + matrix[j + 1][i] * (1.0 - t) * s + matrix[j + 1][i + 1] * t * s
}

pub fn py_round(x: f64) -> i64 {
    x.round_ties_even() as i64
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PyNum {
    Int(i64),
    Float(f64),
}

impl PyNum {
    pub fn from_value(v: &Value) -> Option<PyNum> {
        match v {
            Value::Bool(b) => Some(PyNum::Int(*b as i64)),
            Value::Number(n) if n.is_i64() => Some(PyNum::Int(n.as_i64().unwrap())),
            Value::Number(n) => n.as_f64().map(PyNum::Float),
            _ => None,
        }
    }
    pub fn f(self) -> f64 {
        match self {
            PyNum::Int(i) => i as f64,
            PyNum::Float(f) => f,
        }
    }
    pub fn is_int(self) -> bool {
        matches!(self, PyNum::Int(_))
    }
    pub fn sub_int(self, k: i64) -> PyNum {
        match self {
            PyNum::Int(i) => PyNum::Int(i - k),
            PyNum::Float(f) => PyNum::Float(f - k as f64),
        }
    }
    pub fn add_int(self, k: i64) -> PyNum {
        self.sub_int(-k)
    }
    pub fn square(self) -> PyNum {
        match self {
            PyNum::Int(i) => PyNum::Int(i * i),
            PyNum::Float(f) => PyNum::Float(f * f),
        }
    }
    pub fn repr(self) -> String {
        match self {
            PyNum::Int(i) => i.to_string(),
            PyNum::Float(f) => py_float_repr(f),
        }
    }
}

pub fn py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        _ => py_repr(v),
    }
}

pub fn py_repr(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Number(n) => {
            if n.is_i64() || n.is_u64() {
                n.to_string()
            } else {
                py_float_repr(n.as_f64().unwrap_or(f64::NAN))
            }
        }
        Value::String(s) => py_str_repr(s),
        Value::Array(a) => format!("[{}]", a.iter().map(py_repr).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!("{{{}}}", o.iter().map(|(k, v)| format!("{}: {}", py_str_repr(k), py_repr(v))).collect::<Vec<_>>().join(", ")),
    }
}

fn py_str_repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut out = String::new();
    out.push(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c as u32 == 0x7f => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}
