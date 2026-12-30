// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ld::{read_ld, LdChannel, LdFile};
use crate::session::{read_session_text, Sections};
use racer_data::setup_text::{read_setup_text, setup_params_of, Params};
use std::collections::BTreeMap;
use std::path::Path;

pub struct RefLogFile {
    pub path: String,
    pub tick_rate: i64,
    pub nrows: usize,
    pub ld: LdFile,
}

impl RefLogFile {
    pub fn open(path: &str) -> Result<Self, String> {
        let base = path.strip_suffix(".ld").unwrap_or(path);
        let file = format!("{base}.ld");
        let ld = read_ld(Path::new(&file))?;
        let tick = ld.channels.iter().map(|c| c.freq).min().ok_or("no channels")?;
        let rows = ld.channels.iter().find(|c| c.freq == tick).unwrap();
        let nrows = rows.data.len();
        Ok(RefLogFile { path: file, tick_rate: tick, nrows, ld })
    }
    pub fn channels(&self) -> Vec<String> {
        let mut v: Vec<String> = self.ld.channels.iter().map(|c| c.name.clone()).collect();
        v.sort(); v.dedup(); v
    }
    pub fn haschannel(&self, name: &str) -> bool { self.chan(name).is_some() }
    fn chan(&self, name: &str) -> Option<&LdChannel> { self.ld.channels.iter().rev().find(|c| c.name == name) }
    pub fn channel_rate(&self, name: &str) -> Result<i64, String> { self.chan(name).map(|c| c.freq).ok_or_else(|| format!("RefLog: no channel \"{name}\"")) }
    pub fn channel_samples(&self, name: &str) -> Result<Vec<f64>, String> {
        self.chan(name).map(|c| c.physical()).ok_or_else(|| format!("RefLog: no channel \"{name}\""))
    }
    pub fn channel(&self, name: &str, idx: usize) -> Result<Vec<f64>, String> {
        let c = self.chan(name).ok_or_else(|| format!("RefLog: no channel \"{name}\""))?;
        let k = (c.freq / self.tick_rate) as usize;
        if !(c.freq == k as i64 * self.tick_rate && c.data.len() == k * self.nrows) { return Err(format!("RefLog: {name} at {} Hz is not a multiple of the rows", c.freq)); }
        if !(1 <= idx && idx <= k) { return Err(format!("RefLog: {name} has {k} sample(s) per row, idx = {idx}")); }
        let v = c.physical();
        Ok(if k == 1 { v } else { v.into_iter().skip(idx - 1).step_by(k).collect() })
    }

    fn base(&self) -> &str { self.path.strip_suffix(".ld").unwrap_or(&self.path) }
    pub fn setup(&self) -> Result<Params, String> {
        setup_params_of(&read_setup_text(Path::new(&format!("{}.setup.txt", self.base())))?)
    }
    pub fn session_sections(&self) -> Result<Sections, String> { read_session_text(Path::new(&format!("{}.session.txt", self.base()))) }
    pub fn session(&self) -> Result<BTreeMap<String, BTreeMap<String, String>>, String> {
        Ok(self.session_sections()?.into_iter().map(|(s, es)| (s, es.into_iter().collect())).collect())
    }
    pub fn session_find(&self, parts: &[&str], section: Option<&str>) -> Result<Option<String>, String> {
        Ok(session_find(&self.session_sections()?, parts, section))
    }
}

pub fn session_find(secs: &Sections, parts: &[&str], section: Option<&str>) -> Option<String> {
    let last = *parts.last()?;
    for (s, es) in secs {
        if section.is_some_and(|w| w != s) { continue; }
        for (k, v) in es {
            let comps: Vec<&str> = k.split('.').collect();
            let mut j = 0;
            for c in &comps { if j < parts.len() && *c == parts[j] { j += 1; } }
            if j >= parts.len() && comps.last() == Some(&last) { return Some(v.clone()); }
        }
    }
    None
}
