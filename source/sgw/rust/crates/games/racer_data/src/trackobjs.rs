// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::{BTreeMap, HashMap, HashSet};

struct F<'a>(&'a [u8]);
impl F<'_> {
    fn u32(&self, o: i64) -> u32 {
        if o < 0 || o as usize + 4 > self.0.len() {
            return 0;
        }
        let o = o as usize;
        u32::from_le_bytes([self.0[o], self.0[o + 1], self.0[o + 2], self.0[o + 3]])
    }
    fn i32(&self, o: i64) -> i64 {
        self.u32(o) as i32 as i64
    }
    fn f32(&self, o: i64) -> f32 {
        f32::from_bits(self.u32(o))
    }
    fn chunks(&self) -> (i64, i64, i64, i64, i64) {
        let (mut prim, mut primsz, mut plan, mut strn, mut strnsz) = (0, 0, 0, 0, 0);
        let mut o = 12i64;
        while o + 12 <= self.0.len() as i64 {
            let t = &self.0[o as usize..o as usize + 4];
            let sz = self.u32(o + 8) as i64;
            let d = o + 12;
            match t {
                b"MIRP" => { prim = d; primsz = sz; }
                b"NALP" => plan = d,
                b"NRTS" => { strn = d; strnsz = sz; }
                _ => {}
            }
            o = d + sz;
            o += (4 - o % 4) % 4;
        }
        (prim, primsz, plan, strn, strnsz)
    }
}

fn isseg(f: &F, prim: i64, g: i64) -> bool {
    f.u32(prim + g) == 0x04 && f.u32(prim + g + 4) == 8 && f.u32(prim + f.i32(prim + g + 36)) == 0x10
}

fn find_segroot(f: &F, prim: i64, require_group_root: bool) -> i64 {
    let root = f.u32(prim) as i64;
    if require_group_root && f.u32(prim + root) != 0x04 {
        return -1;
    }
    for k in 1..=f.u32(prim + root + 4) as i64 {
        let c = f.i32(prim + root + 4 + 4 * k);
        if !(c >= 0 && f.u32(prim + c) == 0x04) {
            continue;
        }
        let n = f.u32(prim + c + 4) as i64;
        if n <= 16 {
            continue;
        }
        let ns = (1..=n.min(64)).filter(|&j| { let g = f.i32(prim + c + 4 + 4 * j); g >= 0 && isseg(f, prim, g) }).count();
        if ns >= 32 {
            return c;
        }
    }
    -1
}

#[derive(Debug, Default, PartialEq)]
pub struct SegVis {
    pub segs: Vec<f64>,
    pub vis: BTreeMap<i64, Vec<bool>>,
    pub bands: BTreeMap<i64, Vec<[bool; 3]>>,
}

pub fn segment_visibility(b: &[u8], cell_child36: bool) -> SegVis {
    let f = F(b);
    let (prim, primsz, _, _, _) = f.chunks();
    if prim == 0 {
        return SegVis::default();
    }
    let segroot = find_segroot(&f, prim, true);
    if segroot < 0 {
        return SegVis::default();
    }
    let nseg = f.u32(prim + segroot + 4) as usize;
    let segtrees: Vec<i64> = (1..=nseg as i64).map(|k| f.i32(prim + segroot + 4 + 4 * k)).collect();
    let segs: Vec<f64> = segtrees.iter().map(|&g| if isseg(&f, prim, g) { f.i32(prim + f.i32(prim + g + 36) + 8) as f64 / 19685.03937 } else { f64::NAN }).collect();
    let children = |off: i64| -> Vec<i64> {
        let p = prim + off;
        let t = f.u32(p);
        let mut out = vec![];
        if t == 0x04 {
            let n = f.u32(p + 4) as i64;
            if 0 < n && n < 5000 {
                for k in 1..=n { out.push(f.i32(p + 4 + 4 * k)); }
            }
        } else if t == 0x05 {
            out.push(f.i32(p + 4));
        } else if (0x06..=0x0B).contains(&t) {
            let nc = if t == 0x06 { 1 } else if t == 0x07 || t == 0x0B { 2 } else if t == 0x08 { 4 } else { 3 };
            for k in 1..=nc { out.push(f.i32(p + 8 + 4 * (k - 1))); }
        } else if t == 0x0D || t == 0x13 || t == 0x16 {
            out.push(f.i32(p + 32));
        } else if t == 0x19 {
            out.push(f.i32(p + 36));
        } else if t == 0x11 {
            let n = f.u32(p + 16) as i64;
            if 0 < n && n < 4096 {
                for k in 1..=n { out.push(f.i32(p + 24 + 8 * (k - 1))); }
            }
        } else if t == 0x0F {
            let nd = f.i32(p + if cell_child36 { 36 } else { 40 });
            if nd >= 0 { out.push(nd); }
            let n = f.u32(p + 60) as i64;
            if 0 < n && n < 4096 {
                for k in 1..=n { out.push(f.i32(p + 64 + 16 * (k - 1) + 12)); }
            }
        }
        out.into_iter().filter(|&c| 0 <= c && c < primsz).collect()
    };
    let mut vis: BTreeMap<i64, Vec<bool>> = BTreeMap::new();
    let mut bands: BTreeMap<i64, Vec<[bool; 3]>> = BTreeMap::new();
    let slotband = |s: i64| if s <= 4 { 0 } else if s <= 6 { 1 } else { 2 };
    for (k, &g) in segtrees.iter().enumerate() {
        if !isseg(&f, prim, g) {
            continue;
        }
        for s in 1..=7i64 {
            let c = f.i32(prim + g + 4 + 4 * s);
            if !(c >= 0 && c < primsz) {
                continue;
            }
            if f.u32(prim + c) & 0xff == 0x01 {
                continue;
            }
            let mut seen: HashSet<i64> = HashSet::new();
            let mut st = vec![c];
            while let Some(off) = st.pop() {
                if !seen.insert(off) {
                    continue;
                }
                if f.u32(prim + off) == 0x0E {
                    vis.entry(off).or_insert_with(|| vec![false; nseg])[k] = true;
                    bands.entry(off).or_insert_with(|| vec![[false; 3]; nseg])[k][slotband(s)] = true;
                    continue;
                }
                st.extend(children(off));
            }
        }
    }
    SegVis { segs, vis, bands }
}

pub type Planes = [[f64; 4]; 4];
pub fn object_cells(b: &[u8]) -> BTreeMap<i64, (f64, Vec<Planes>)> {
    let f = F(b);
    let (prim, primsz, plan, _, _) = f.chunks();
    let mut out: BTreeMap<i64, (f64, Vec<Planes>)> = BTreeMap::new();
    if prim == 0 || plan == 0 {
        return out;
    }
    let pl = |k: i64, sg: f64| -> [f64; 4] { [sg * f.f32(plan + 16 * k) as f64, sg * f.f32(plan + 16 * k + 4) as f64, sg * f.f32(plan + 16 * k + 8) as f64, sg * f.f32(plan + 16 * k + 12) as f64] };
    let segroot = find_segroot(&f, prim, false);
    if segroot < 0 {
        return out;
    }
    for k in 1..=f.u32(prim + segroot + 4) as i64 {
        let g = f.i32(prim + segroot + 4 + 4 * k);
        if !isseg(&f, prim, g) {
            continue;
        }
        for s in 1..=4i64 {
            let c0 = f.i32(prim + g + 4 + 4 * s);
            if !(c0 >= 0 && c0 < primsz) {
                continue;
            }
            let mut seen: HashSet<i64> = HashSet::new();
            let mut st = vec![c0];
            while let Some(off) = st.pop() {
                if seen.contains(&off) || off < 0 || off >= primsz {
                    continue;
                }
                seen.insert(off);
                let p = prim + off;
                let t = f.u32(p);
                if t == 0x0F {
                    let idx = [f.i32(p + 4), f.i32(p + 12), f.i32(p + 20), f.i32(p + 28)];
                    let planes: Planes = std::array::from_fn(|j| if idx[j] < 0 { [0.0, 0.0, 0.0, 1.0] } else { pl(idx[j], if j <= 1 { -1.0 } else { 1.0 }) });
                    let n = f.u32(p + 60) as i64;
                    for e in 1..=(if 0 < n && n < 4096 { n } else { 0 }) {
                        let q = f.i32(p + 64 + 16 * (e - 1) + 12);
                        if !(q >= 0 && q < primsz) {
                            continue;
                        }
                        let r = if f.u32(prim + q) == 0x13 { f.i32(prim + q + 32) } else { q };
                        if !(r >= 0 && r < primsz && f.u32(prim + r) == 0x0E) {
                            continue;
                        }
                        let ent = out.entry(r).or_insert_with(|| (f.f32(prim + r + 24) as f64, vec![]));
                        if !ent.1.iter().any(|x| *x == planes) {
                            ent.1.push(planes);
                        }
                    }
                    let c40 = f.i32(p + 40);
                    if c40 >= 0 { st.push(c40); }
                } else if t == 0x04 {
                    let nn = f.u32(p + 4) as i64;
                    if 0 < nn && nn < 5000 {
                        for j in 1..=nn { st.push(f.i32(p + 4 + 4 * j)); }
                    }
                } else if (0x06..=0x0B).contains(&t) {
                    let nc = if t == 0x06 { 1 } else if t == 0x07 || t == 0x0B { 2 } else if t == 0x08 { 4 } else { 3 };
                    for j in 1..=nc { st.push(f.i32(p + 8 + 4 * (j - 1))); }
                } else if t == 0x05 {
                    st.push(f.i32(p + 4));
                } else if t == 0x0D || t == 0x13 || t == 0x16 {
                    st.push(f.i32(p + 32));
                } else if t == 0x11 {
                    let nn = f.u32(p + 16) as i64;
                    if 0 < nn && nn < 4096 {
                        for j in 1..=nn { st.push(f.i32(p + 24 + 8 * (j - 1))); }
                    }
                }
            }
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct ObjInst {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub yaw: f64,
    pub scale: f64,
    pub pitch: f64,
    pub roll: f64,
    pub node: i64,
}

fn name_table(f: &F, strn: i64, strnsz: i64) -> HashMap<i64, String> {
    let mut m = HashMap::new();
    let (mut cur, mut p) = (Vec::<u8>::new(), 0i64);
    for i in strn..strn + strnsz {
        let c = f.0[i as usize];
        if c == 0xFF {
            break;
        } else if c == 0 {
            m.insert(p, String::from_utf8_lossy(&cur).into_owned());
            p += cur.len() as i64 + 1;
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    m
}

pub fn trackside_objects(b: &[u8], objnames: &HashSet<String>) -> Vec<ObjInst> {
    let f = F(b);
    let (prim, _, _, strn, strnsz) = f.chunks();
    if strn == 0 || prim == 0 {
        return vec![];
    }
    let names = name_table(&f, strn, strnsz);
    let mut out = vec![];
    let primlen = b.len() as i64 - prim;
    let mut k = 0i64;
    while k + 44 <= primlen {
        if f.u32(prim + k) == 14 && f.u32(prim + k + 8) == 0 && f.u32(prim + k + 12) == 19 {
            let wn = f.u32(prim + k + 4) as i64;
            if let Some(nm) = names.get(&wn) {
                let low = nm.to_lowercase();
                if objnames.contains(&low) {
                    let (x, y, z, yaw, sc) = (f.f32(prim + k + 16), f.f32(prim + k + 20), f.f32(prim + k + 24), f.f32(prim + k + 28), f.f32(prim + k + 40));
                    if [x, y, z, yaw, sc].iter().all(|v| v.is_finite()) && x.abs() < 50000.0 && y.abs() < 50000.0 && z.abs() < 5000.0 && 0.0 < sc && sc < 1000.0 {
                        let (mut pt, mut rl) = (f.f32(prim + k + 32) as f64, f.f32(prim + k + 36) as f64);
                        if !(pt.is_finite() && pt.abs() < 1.6) { pt = 0.0; }
                        if !(rl.is_finite() && rl.abs() < 1.6) { rl = 0.0; }
                        out.push(ObjInst { name: low, x: x as f64, y: y as f64, z: z as f64, yaw: yaw as f64, scale: sc as f64, pitch: pt, roll: rl, node: k });
                    }
                }
            }
        }
        k += 4;
    }
    out
}

pub fn classic_placements(b: &[u8]) -> Result<Vec<(String, [f64; 7])>, String> {
    if b.len() < 4 || &b[0..4] != b"4OD3" {
        return Err("not a 3DO4 file".into());
    }
    let f = F(b);
    let (prim, primsz, _, strn, strnsz) = f.chunks();
    let names = name_table(&f, strn, strnsz);
    let mut res = vec![];
    let mut n = prim;
    while n <= prim + primsz - 44 {
        if f.u32(n) == 14 && f.u32(n + 8) == 0 && f.u32(n + 12) == 19 {
            if let Some(nm) = names.get(&(f.u32(n + 4) as i64)) {
                if !nm.is_empty() {
                    res.push((nm.clone(), std::array::from_fn(|i| f.f32(n + 16 + 4 * i as i64) as f64)));
                }
            }
        }
        n += 4;
    }
    Ok(res)
}
