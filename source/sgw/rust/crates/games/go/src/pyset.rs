// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub type Pt = (i32, i32);

pub trait PyKey: Copy + PartialEq {
    fn py_hash(&self) -> i64;
}

impl PyKey for Pt {
    fn py_hash(&self) -> i64 {
        hash_pt(*self)
    }
}

impl PyKey for i32 {
    fn py_hash(&self) -> i64 {
        if *self == -1 { -2 } else { *self as i64 }
    }
}

const XXPRIME_1: u64 = 11400714785074694791;
const XXPRIME_2: u64 = 14029467366897019727;
const XXPRIME_5: u64 = 2870177450012600261;
const MINSIZE: usize = 8;
const LINEAR_PROBES: usize = 9;
const PERTURB_SHIFT: u32 = 5;

fn int_hash(n: i32) -> u64 {
    if n >= 0 {
        n as u64
    } else {
        let h = (n as i64).unsigned_abs();
        let r = (-(h as i64)) as u64;
        if r == (-1i64) as u64 { (-2i64) as u64 } else { r }
    }
}

pub fn hash_pt(p: Pt) -> i64 {
    let mut acc = XXPRIME_5;
    for lane in [int_hash(p.0), int_hash(p.1)] {
        acc = acc.wrapping_add(lane.wrapping_mul(XXPRIME_2));
        acc = acc.rotate_left(31);
        acc = acc.wrapping_mul(XXPRIME_1);
    }
    acc = acc.wrapping_add(2 ^ (XXPRIME_5 ^ 3527539));
    if acc == u64::MAX { 1546275796 } else { acc as i64 }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Slot<K> {
    Empty,
    Dummy,
    Full(K, i64),
}

#[derive(Clone, Debug)]
pub struct PySet<K = Pt> {
    table: Vec<Slot<K>>,
    fill: usize,
    used: usize,
    finger: usize,
}

impl<K: PyKey> Default for PySet<K> {
    fn default() -> Self {
        PySet::new()
    }
}

impl<K: PyKey> PySet<K> {
    pub fn new() -> PySet<K> {
        PySet { table: vec![Slot::Empty; MINSIZE], fill: 0, used: 0, finger: 0 }
    }

    pub fn from_points<I: IntoIterator<Item = K>>(it: I) -> PySet<K> {
        let mut s = PySet::new();
        for p in it {
            s.add(p);
        }
        s
    }

    pub fn from_dict_keys<I: IntoIterator<Item = K>>(it: I) -> PySet<K> {
        let keys: Vec<K> = it.into_iter().collect();
        let mut s = PySet::new();
        s.update_dict(&keys);
        s
    }

    fn mask(&self) -> usize {
        self.table.len() - 1
    }

    pub fn len(&self) -> usize {
        self.used
    }

    pub fn is_empty(&self) -> bool {
        self.used == 0
    }

    fn resize(&mut self, minused: usize) {
        let mut newsize = MINSIZE;
        while newsize <= minused {
            newsize <<= 1;
        }
        let old = std::mem::replace(&mut self.table, vec![Slot::Empty; newsize]);
        let newmask = newsize - 1;
        self.fill = self.used;
        for s in old {
            if let Slot::Full(p, h) = s {
                insert_clean(&mut self.table, newmask, p, h);
            }
        }
    }

    pub fn add(&mut self, p: K) {
        let hash = p.py_hash();
        self.add_entry(p, hash);
    }

    fn add_entry(&mut self, key: K, hash: i64) {
        let mask = self.mask();
        let mut i = (hash as u64 as usize) & mask;
        let mut freeslot: Option<usize> = None;
        let mut perturb = hash as u64 as usize;
        loop {
            let probes = if i + LINEAR_PROBES <= mask { LINEAR_PROBES } else { 0 };
            let mut idx = i;
            let mut left = probes as isize;
            loop {
                match self.table[idx] {
                    Slot::Empty => {
                        if let Some(f) = freeslot {
                            self.used += 1;
                            self.table[f] = Slot::Full(key, hash);
                            return;
                        }
                        self.fill += 1;
                        self.used += 1;
                        self.table[idx] = Slot::Full(key, hash);
                        if self.fill * 5 >= mask * 3 {
                            let m = if self.used > 50000 { self.used * 2 } else { self.used * 4 };
                            self.resize(m);
                        }
                        return;
                    }
                    Slot::Full(k, h) => {
                        if h == hash && k == key {
                            return;
                        }
                    }
                    Slot::Dummy => {
                        freeslot = Some(idx);
                    }
                }
                idx += 1;
                if left == 0 {
                    break;
                }
                left -= 1;
            }
            perturb >>= PERTURB_SHIFT;
            i = (i.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb)) & mask;
        }
    }

    fn find(&self, key: K, hash: i64) -> Option<usize> {
        let mask = self.mask();
        let mut i = (hash as u64 as usize) & mask;
        let mut perturb = hash as u64 as usize;
        loop {
            let probes = if i + LINEAR_PROBES <= mask { LINEAR_PROBES } else { 0 };
            let mut idx = i;
            let mut left = probes as isize;
            loop {
                match self.table[idx] {
                    Slot::Empty => return None,
                    Slot::Full(k, h) if h == hash && k == key => return Some(idx),
                    _ => {}
                }
                idx += 1;
                if left == 0 {
                    break;
                }
                left -= 1;
            }
            perturb >>= PERTURB_SHIFT;
            i = (i.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb)) & mask;
        }
    }

    pub fn contains(&self, p: K) -> bool {
        self.find(p, p.py_hash()).is_some()
    }

    pub fn discard(&mut self, p: K) {
        if let Some(idx) = self.find(p, p.py_hash()) {
            self.table[idx] = Slot::Dummy;
            self.used -= 1;
        }
    }

    pub fn pop(&mut self) -> Option<K> {
        if self.used == 0 {
            return None;
        }
        let mask = self.mask();
        let mut idx = self.finger & mask;
        loop {
            if let Slot::Full(p, _) = self.table[idx] {
                self.table[idx] = Slot::Dummy;
                self.used -= 1;
                self.finger = idx + 1;
                return Some(p);
            }
            idx += 1;
            if idx > mask {
                idx = 0;
            }
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = K> + '_ {
        self.table.iter().filter_map(|s| if let Slot::Full(p, _) = s { Some(*p) } else { None })
    }

    pub fn to_vec(&self) -> Vec<K> {
        self.iter().collect()
    }

    pub fn ior(&mut self, other: &PySet<K>) {
        if other.used == 0 || std::ptr::eq(self, other) {
            return;
        }
        let mask = self.mask();
        if (self.fill + other.used) * 5 >= mask * 3 {
            self.resize((self.used + other.used) * 2);
        }
        if self.fill == 0 && self.table.len() == other.table.len() && other.fill == other.used {
            self.table.clone_from(&other.table);
            self.fill = other.fill;
            self.used = other.used;
            return;
        }
        if self.fill == 0 {
            let newmask = self.mask();
            self.fill = other.used;
            self.used = other.used;
            for s in &other.table {
                if let Slot::Full(p, h) = s {
                    insert_clean(&mut self.table, newmask, *p, *h);
                }
            }
            return;
        }
        for s in &other.table {
            if let Slot::Full(p, h) = s {
                self.add_entry(*p, *h);
            }
        }
    }

    pub fn copy(&self) -> PySet<K> {
        let mut s = PySet::new();
        s.ior(self);
        s
    }

    pub fn union(&self, other: &PySet<K>) -> PySet<K> {
        let mut r = self.copy();
        r.ior(other);
        r
    }

    fn update_dict(&mut self, keys: &[K]) {
        let dictsize = keys.len();
        let mask = self.mask();
        if (self.fill + dictsize) * 5 >= mask * 3 {
            self.resize((self.used + dictsize) * 2);
        }
        for &p in keys {
            self.add(p);
        }
    }

    pub fn difference(&self, other: &PySet<K>) -> PySet<K> {
        if (self.used >> 2) > other.used {
            let mut r = self.copy();
            for p in other.iter() {
                r.discard(p);
            }
            if r.fill - r.used > r.mask() / 4 {
                let m = if r.used > 50000 { r.used * 2 } else { r.used * 4 };
                r.resize(m);
            }
            return r;
        }
        let mut r = PySet::new();
        for p in self.iter() {
            if !other.contains(p) {
                r.add(p);
            }
        }
        r
    }
}

fn insert_clean<K: Copy + PartialEq>(table: &mut [Slot<K>], mask: usize, key: K, hash: i64) {
    let mut perturb = hash as u64 as usize;
    let mut i = (hash as u64 as usize) & mask;
    loop {
        if table[i] == Slot::Empty {
            table[i] = Slot::Full(key, hash);
            return;
        }
        if i + LINEAR_PROBES <= mask {
            for j in 1..=LINEAR_PROBES {
                if table[i + j] == Slot::Empty {
                    table[i + j] = Slot::Full(key, hash);
                    return;
                }
            }
        }
        perturb >>= PERTURB_SHIFT;
        i = (i.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb)) & mask;
    }
}
