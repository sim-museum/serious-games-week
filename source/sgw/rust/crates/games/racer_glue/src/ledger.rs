// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct Cfg { pub abs_on: bool, pub onset: f64, pub limp_ms: f64, pub hit_out_ms: f64 }

#[derive(Default, Clone, Debug)]
pub struct Ledger { pub abs: BTreeMap<i64, (f64, i64)>, dmgt: BTreeMap<(i64, i64), f64> }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Out { pub sum: f64, pub hits: i64, pub flag: u8 }

impl Ledger {
    fn get(&self, i: i64) -> (f64, i64) { self.abs.get(&i).copied().unwrap_or((0.0, 0)) }
    fn limp_check(&self, i: i64, elig: bool, limp_ms: f64) -> bool { elig && self.get(i).0 >= limp_ms * limp_ms }
    pub fn dmg_add(&mut self, cfg: &Cfg, clock: f64, i: i64, k: i64, dv2: f64, elig: bool) -> Out {
        if k >= 0 {
            let last = self.dmgt.get(&(i, k)).copied().unwrap_or(f64::NEG_INFINITY);
            if clock - last < 0.5 { let a = self.get(i); return Out { sum: a.0, hits: a.1, flag: 0 }; }
            self.dmgt.insert((i, k), clock);
            let a = self.get(i); self.abs.insert(i, (a.0 + dv2, a.1 + 1));
        }
        let a = self.get(i);
        Out { sum: a.0, hits: a.1, flag: self.limp_check(i, elig, cfg.limp_ms) as u8 }
    }
    pub fn solid_hit(&mut self, cfg: &Cfg, i: i64, hcl: f64, elig: bool) -> Out {
        let a = self.get(i); let a = (a.0 + hcl * hcl, a.1 + 1); self.abs.insert(i, a);
        if a.1 >= 2 && a.0 >= cfg.hit_out_ms * cfg.hit_out_ms { Out { sum: a.0, hits: a.1, flag: 2 } }
        else { Out { sum: a.0, hits: a.1, flag: self.limp_check(i, elig, cfg.limp_ms) as u8 } }
    }
    pub fn dmg_at(&mut self, i: i64, ms: f64) -> Out { let a = self.get(i); let a = (a.0 + ms * ms, a.1 + 1); self.abs.insert(i, a); Out { sum: a.0, hits: a.1, flag: 0 } }
    pub fn clear(&mut self, i: i64) { self.abs.remove(&i); }
}

