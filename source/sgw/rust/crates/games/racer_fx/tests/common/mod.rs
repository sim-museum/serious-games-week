// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]
use racer_sim::trace::Frame;
use std::collections::HashMap;
use std::path::PathBuf;

pub fn out_dir() -> PathBuf {
    std::env::var("FX_OUT").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(format!("{}/sgw/out/r3-fx", std::env::var("HOME").unwrap_or_default())))
}
pub fn trace_names() -> Vec<String> {
    std::env::var("FX_TRACES").unwrap_or_else(|_| "fxm,fxw,fxk".into()).split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
}
pub fn index(f: &Frame) -> HashMap<String, usize> { f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect() }
pub fn get(f: &Frame, ix: &HashMap<String, usize>, n: &str) -> Option<f64> { ix.get(n).map(|&i| f.vals[i]) }
pub fn bits_eq(a: f64, b: f64) -> bool { a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) }
