// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

pub struct Dat {
    bytes: Vec<u8>,
    pub entries: BTreeMap<Vec<u8>, (usize, usize)>,
    pub tied_offsets: usize,
}

impl Dat {
    pub fn file(&self, name: &[u8]) -> Option<&[u8]> {
        self.entries.get(name).map(|&(o, s)| &self.bytes[o..o + s])
    }
    pub fn len_bytes(&self) -> usize {
        self.bytes.len()
    }
}

fn u32le(b: &[u8], o: usize) -> Result<u32, String> {
    if o + 4 > b.len() {
        return Err("BoundsError".into());
    }
    Ok(u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]))
}

fn ascii_lower(v: &[u8]) -> Vec<u8> {
    v.iter().map(|c| c.to_ascii_lowercase()).collect()
}

pub fn parse_dat(path: &std::path::Path, legacy: bool) -> Result<Dat, String> {
    let b = std::fs::read(path).map_err(|e| e.to_string())?;
    parse_dat_bytes(b, legacy)
}

pub fn parse_dat_bytes(b: Vec<u8>, legacy: bool) -> Result<Dat, String> {
    if b.len() < 2 {
        return Err("BoundsError".into());
    }
    let count = (b[0] as usize) | ((b[1] as usize) << 8);
    let mut names: Vec<Vec<u8>> = Vec::new();
    let mut offs: Vec<usize> = Vec::new();
    let mut pos = 12usize;
    if legacy {
        for _ in 0..count {
            let s = pos;
            while pos < b.len() && b[pos] != 0 {
                pos += 1;
            }
            if s > pos || pos > b.len() {
                return Err("BoundsError".into());
            }
            names.push(b[s..pos].to_vec());
            pos += 1;
            while pos < b.len() && b[pos] == 0 {
                pos += 1;
            }
            offs.push(u32le(&b, pos)? as usize);
            pos += 14;
        }
    } else {
        for _ in 0..count {
            if pos + 27 > b.len() {
                break;
            }
            let nb = &b[pos..pos + 13];
            let z = nb.iter().position(|&c| c == 0).unwrap_or(13);
            names.push(nb[..z].to_vec());
            offs.push(u32le(&b, pos + 13)? as usize);
            pos += 27;
        }
    }
    let mut order: Vec<usize> = (0..offs.len()).collect();
    order.sort_by_key(|&i| (offs[i], i));
    let mut sizes = vec![0isize; offs.len()];
    let mut tied = 0;
    for (i, &idx) in order.iter().enumerate() {
        let nxt = if i + 1 < order.len() { offs[order[i + 1]] } else { b.len() };
        if i + 1 < order.len() && offs[order[i + 1]] == offs[idx] {
            tied += 1;
        }
        sizes[idx] = nxt as isize - offs[idx] as isize;
    }
    let mut entries = BTreeMap::new();
    for i in 0..names.len() {
        let (o, sz) = (offs[i], sizes[i]);
        if sz > 0 && o + sz as usize <= b.len() {
            entries.insert(ascii_lower(&names[i]), (o, sz as usize));
        }
    }
    Ok(Dat { bytes: b, entries, tied_offsets: tied })
}
