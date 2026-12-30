// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use serde_json::{Map, Value};
use std::path::Path;

pub struct Cfg { pub m: Map<String, Value> }

fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        Value::String(s) => match s.as_str() { "NaN" => Some(f64::NAN), "Inf" => Some(f64::INFINITY), "-Inf" => Some(f64::NEG_INFINITY), _ => None },
        _ => None,
    }
}

impl Cfg {
    pub fn load(p: &Path) -> Result<Cfg, String> {
        let t = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        let v: Value = serde_json::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))?;
        match v { Value::Object(m) => Ok(Cfg { m }), _ => Err("the constants file is not an object".into()) }
    }
    pub fn add_profile_defaults(&mut self) {
        use serde_json::json;
        for (k, v) in [("RAI_KAPPA3", json!(true)), ("RAI_KAPPA3_JOG", json!(true)), ("RAI_KAPPA3_TURN", json!(0.17453292519943295)), ("RAI_CLASSICFLOOR", json!(true)),
                       ("RAI_CLASSICFLOOR_EDGE", json!(true)), ("RAI_CLASSICKCAP", json!(0.0)), ("RAI_CLASSICK_W", json!(20.0)), ("RAI_CLASSICK_DIP", json!(0.5)),
                       ("RAI_CLASSICK_ARC", json!(0.8)), ("RAI_CLASSICK_MIN", json!(0.004)), ("RAI_CLASSICK_MEAN", json!(1.15)), ("RAI_CLASSICK_VCLASSIC", json!(0.9)),
                       ("RAI_CLASSICK_GLAT", json!(8.0)), ("RAI_CLASSICK_GLAT_HI", json!(16.0))] {
            if !self.m.contains_key(k) { self.m.insert(k.into(), v); }
        }
    }
    pub fn has(&self, n: &str) -> bool { self.m.get(n).is_some_and(|v| !v.is_null()) }
    pub fn f(&self, n: &str) -> f64 { self.m.get(n).and_then(num).unwrap_or_else(|| panic!("constant {n} missing or not a number")) }
    pub fn b(&self, n: &str) -> bool { self.f(n) != 0.0 }
    pub fn i(&self, n: &str) -> i64 { self.f(n) as i64 }
    pub fn vf(&self, n: &str) -> Vec<f64> { self.vec_of(self.m.get(n).unwrap_or_else(|| panic!("constant {n} missing")), n) }
    pub fn vf_opt(&self, n: &str) -> Option<Vec<f64>> { self.m.get(n).filter(|v| !v.is_null()).map(|v| self.vec_of(v, n)) }
    fn vec_of(&self, v: &Value, n: &str) -> Vec<f64> {
        v.as_array().unwrap_or_else(|| panic!("constant {n} is not a list")).iter().map(|x| num(x).unwrap_or_else(|| panic!("{n}: a non-number"))).collect()
    }
    pub fn pair_opt(&self, n: &str) -> Option<(Vec<f64>, Vec<f64>)> {
        let v = self.m.get(n).filter(|v| !v.is_null())?; let a = v.as_array()?;
        Some((self.vec_of(&a[0], n), self.vec_of(&a[1], n)))
    }
    pub fn table_pairs(&self, n: &str) -> Vec<(f64, Value)> {
        self.m.get(n).and_then(|v| v.as_array()).map(|a| a.iter().map(|e| { let e = e.as_array().unwrap(); (num(&e[0]).unwrap(), e[1].clone()) }).collect()).unwrap_or_default()
    }
    pub fn vec_value(&self, v: &Value) -> Vec<f64> { self.vec_of(v, "?") }
    pub fn merge_pit(&mut self, o: &Cfg) {
        for (k, v) in &o.m { if (k.starts_with("pit_") || k.starts_with("pitline_") || k == "book_misc" || k.starts_with("rf_pre_")) && !self.m.contains_key(k) { self.m.insert(k.clone(), v.clone()); } }
    }
    pub fn load_merged(dir: &Path, stem: &str) -> Result<Cfg, String> {
        let mut c = Cfg::load(&dir.join(format!("{stem}.cfg.json")))?;
        if !c.has("pit_ref_S0") || !c.has("rf_pre_cr") {
            for cand in ["mzr", "fin4", "mzp", "wgp"] {
                let p = dir.join(format!("{cand}.cfg.json")); if !p.exists() || cand == stem { continue; }
                let o = Cfg::load(&p)?;
                if o.has("pit_T") && c.has("PIT_LAP_") && o.vf("pit_T")[0] == c.f("PIT_LAP_") { c.merge_pit(&o); if c.has("rf_pre_cr") || !o.has("rf_pre_cr") { break; } }
            }
        }
        Ok(c)
    }
}
