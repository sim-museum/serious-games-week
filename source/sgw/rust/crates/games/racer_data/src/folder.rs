// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::mip::{self, Rgba};
use crate::dat::{self, Dat};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct Folder {
    pub dir: PathBuf,
    loose: HashMap<String, PathBuf>,
    dats: Vec<Dat>,
    packed: HashMap<String, usize>,
    tex_cache: std::cell::RefCell<HashMap<String, Option<std::rc::Rc<Rgba>>>>,
}

impl Folder {
    pub fn open(dir: &Path) -> Result<Folder, String> {
        let rd = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        let mut loose = HashMap::new();
        let mut dat_paths = Vec::new();
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_lowercase();
            if name.ends_with(".dat") { dat_paths.push(p.clone()); }
            if p.is_file() { loose.insert(name, p); }
        }
        dat_paths.sort();
        let mut dats = Vec::new();
        let mut packed = HashMap::new();
        for p in &dat_paths {
            if let Ok(d) = dat::parse_dat(p, false) {
                let k = dats.len();
                for n in d.entries.keys() { packed.insert(String::from_utf8_lossy(n).into_owned(), k); }
                dats.push(d);
            }
        }
        Ok(Folder { dir: dir.to_path_buf(), loose, dats, packed, tex_cache: Default::default() })
    }

    pub fn file(&self, name: &str) -> Option<Vec<u8>> {
        let k = name.to_lowercase();
        if let Some(p) = self.loose.get(&k) { return std::fs::read(p).ok(); }
        let i = *self.packed.get(&k)?;
        self.dats[i].file(k.as_bytes()).map(|b| b.to_vec())
    }
    pub fn lend(&self, name: &str, t: std::rc::Rc<Rgba>) { self.tex_cache.borrow_mut().insert(name.to_lowercase(), Some(t)); }
    pub fn names(&self) -> impl Iterator<Item = &String> { self.loose.keys().chain(self.packed.keys()) }
    pub fn has(&self, name: &str) -> bool { let k = name.to_lowercase(); self.loose.contains_key(&k) || self.packed.contains_key(&k) }

    pub fn texture(&self, name: &str) -> Option<std::rc::Rc<Rgba>> {
        let key = name.to_lowercase();
        if let Some(c) = self.tex_cache.borrow().get(&key) { return c.clone(); }
        let r = self.decode(&key).map(|mut t| { mip::alpha_bleed(&mut t); std::rc::Rc::new(t) });
        self.tex_cache.borrow_mut().insert(key, r.clone());
        r
    }
    fn decode(&self, key: &str) -> Option<Rgba> {
        for (ext, srb) in [(".mip", false), (".srb", true)] {
            if let Some(b) = self.file(&format!("{key}{ext}")) {
                if let Ok(t) = if srb { mip::decode_srb(&b) } else { mip::decode_mip(&b) } { return Some(t); }
            }
        }
        if key.len() >= 5 {
            let mut cands: Vec<&String> = self.loose.keys().chain(self.packed.keys()).filter(|k| k.starts_with(key) && (k.ends_with(".mip") || k.ends_with(".srb"))).collect();
            cands.sort();
            for k in cands {
                if let Some(b) = self.file(k) {
                    if let Ok(t) = if k.ends_with(".srb") { mip::decode_srb(&b) } else { mip::decode_mip(&b) } { return Some(t); }
                }
            }
        }
        None
    }
}
