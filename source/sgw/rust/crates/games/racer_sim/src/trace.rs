// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::Path;
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Frame {
    pub names: Arc<Vec<String>>,
    pub vals: Vec<f64>,
    pub syms: Arc<Vec<String>>,
}

impl Frame {
    pub fn get(&self, name: &str) -> Option<f64> {
        self.names.iter().position(|n| n == name).map(|i| self.vals[i])
    }
}

pub fn read(path: &Path) -> Result<Vec<Frame>, String> {
    let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&b).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn parse(b: &[u8]) -> Result<Vec<Frame>, String> {
    if !b.starts_with(b"JMTRACE1\n") { return Err("not a tick trace (no JMTRACE1 header)".into()); }
    let mut p = 9usize;
    let i64_at = |p: usize| -> Option<i64> { b.get(p..p + 8).map(|s| i64::from_le_bytes(s.try_into().unwrap())) };
    let mut names: Arc<Vec<String>> = Arc::new(Vec::new());
    let mut syms: Arc<Vec<String>> = Arc::new(Vec::new());
    let mut out = Vec::new();
    while let Some(n) = i64_at(p) {
        p += 8;
        if n == -1 {
            let Some(len) = i64_at(p) else { break };
            p += 8;
            let Some(t) = b.get(p..p + len as usize) else { break };
            p += len as usize;
            let mut v: Vec<String> = std::str::from_utf8(t).map_err(|e| e.to_string())?.split('\t').map(String::from).collect();
            let s = match v.last() { Some(x) if x.starts_with("sym:") => v.pop().unwrap()[4..].to_string(), _ => String::new() };
            syms = Arc::new(if s.is_empty() { Vec::new() } else { s.split(',').map(String::from).collect() });
            names = Arc::new(v);
            continue;
        }
        let n = n as usize;
        let Some(raw) = b.get(p..p + 8 * n) else { break };
        p += 8 * n;
        if n != names.len() { return Err(format!("frame {} has {n} values for {} names", out.len(), names.len())); }
        let vals = raw.chunks_exact(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
        out.push(Frame { names: names.clone(), vals, syms: syms.clone() });
    }
    Ok(out)
}
