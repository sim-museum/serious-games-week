// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_phys::cases::{Case, CASES};
use racer_phys::drive::{Car, Settings};
use racer_phys::integ::Integrator;
use serde_json::Value;
use std::path::Path;

pub fn is_runtime_param(name: &str) -> bool {
    matches!(name, "throttle" | "brake" | "δ" | "gear" | "clutch" | "antistall" | "Fx_ext" | "Fy_ext" | "Mz_ext" | "CdA_scale" | "sgx" | "sgy" | "tank₊m_burn")
        || name.starts_with("zr") || name.starts_with("vr") || name.ends_with("₊μscale")
}

pub struct SimCar { pub car: Car, pub case: &'static Case, obs: Vec<f64>,
    mux: Option<([f64; 4], f64)>,
    pub u0: Vec<f64> }

fn num(v: &Value) -> f64 {
    match v { Value::Number(n) => n.as_f64().unwrap(), Value::Bool(b) => *b as i32 as f64,
              Value::String(s) => match s.as_str() { "NaN" => f64::NAN, "Inf" => f64::INFINITY, "-Inf" => f64::NEG_INFINITY, _ => panic!("number {s}") },
              _ => panic!("not a number: {v}") }
}
fn vecn(v: &Value) -> Vec<f64> { v.as_array().unwrap().iter().map(num).collect() }

impl SimCar {
    fn from_json(c: &Value) -> Result<SimCar, String> {
        let n: Vec<usize> = c["n"].as_array().ok_or("no n")?.iter().map(|x| x.as_u64().unwrap() as usize).collect();
        let (states, params) = (c["states"].as_str().unwrap_or(""), c["params"].as_str().unwrap_or(""));
        let (u, p, ini, t) = (vecn(&c["u"]), vecn(&c["p"]), vecn(&c["ini"]), num(&c["t"]));
        let rhs0 = if c["rhs"].is_null() { None } else { Some(vecn(&c["rhs"])) };
        let cands: Vec<&'static Case> = CASES.iter().filter(|k| k.n_states == n[0] && k.n_params == n[1] && k.n_initials == n[2]
            && k.state_names.join("\n") == states && (params.is_empty() || k.param_names.join("\n") == params)).collect();
        let mut pick = None;
        for k in &cands {
            let Some(r) = rhs0.as_ref() else { pick = Some(*k); break };
            let mut out = vec![0.0; k.n_states];
            (k.rhs)(&mut out, &u, &p, &ini, t);
            if out.iter().zip(r).all(|(a, b)| a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())) { pick = Some(*k); break; }
        }
        let case = pick.ok_or_else(|| format!("no racer_phys case computes this car ({} candidates by layout)", cands.len()))?;
        let ts = vecn(&c["tspan"]);
        let mut integ = Integrator::new(case, &vecn(&c["u0"]), &p, &ini, ts[0], ts[1], num(&c["dt"]), num(&c["dtmin"]), num(&c["dtmax"]));
        integ.u.copy_from_slice(&u);
        integ.uprev.copy_from_slice(&vecn(&c["uprev"]));
        integ.fsalfirst.copy_from_slice(&vecn(&c["fsal"]));
        integ.set_clock(t, c["iter"].as_u64().unwrap(), &vecn(&c["tstops"]), c["dd"].as_i64().unwrap() != 0);
        integ.julia_stale_first_step = true;
        let mut set = Settings::from_flat(&vecn(&c["settings"]));
        set.hypot_fma = false;
        let mut car = Car::new(case, integ, set);
        car.from_fields(&vecn(&c["fields"]));
        Ok(SimCar { car, case, obs: vec![0.0; case.n_observed], mux: None, u0: vecn(&c["u0"]) })
    }

    pub fn from_built(b: racer_build::build::BuiltCar) -> SimCar {
        let case = b.case;
        let mut car = b.car;
        car.integ.julia_stale_first_step = true;
        car.set.hypot_fma = false;
        SimCar { car, case, obs: vec![0.0; case.n_observed], mux: None, u0: b.u0 }
    }

    pub fn adopt_build(&mut self, b: &racer_build::build::BuiltCar) -> Result<(usize, usize, usize), String> {
        if b.case.fingerprint != self.case.fingerprint { return Err(format!("build case {} != pack case {}", b.case.fingerprint, self.case.fingerprint)); }
        let same = |a: f64, b: f64| a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan());
        let (mut dp, mut di, mut ds) = (0, 0, 0);
        for (i, n) in self.case.param_names.iter().enumerate() {
            if is_runtime_param(n) { continue; }
            if !same(self.car.integ.p[i], b.p[i]) { dp += 1; self.car.integ.p[i] = b.p[i]; }
        }
        for (i, v) in b.ini.iter().enumerate() { if !same(self.car.integ.ini[i], *v) { di += 1; self.car.integ.ini[i] = *v; } }
        let mut set = Settings::from_flat(&b.settings);
        set.hypot_fma = self.car.set.hypot_fma;
        let old = self.car.set.clone();
        if format!("{old:?}") != format!("{set:?}") { ds = 1; }
        self.car.set = set;
        Ok((dp, di, ds))
    }

    pub fn wheel_mu(&mut self, mu: [f64; 4]) {
        let p = self.case.params;
        for (ix, m) in [p.FL_mu_scale, p.FR_mu_scale, p.RL_mu_scale, p.RR_mu_scale].into_iter().zip(mu) {
            if let Some(i) = ix { self.car.integ.p[i] = racer_ai::clamp(m, 0.05, 1.0); }
        }
    }
    pub fn wheel_mux(&mut self, k: f64) {
        let p = self.case.params;
        let ix = [p.FL_mu_x, p.FR_mu_x, p.RL_mu_x, p.RR_mu_x];
        if ix.iter().any(|i| i.is_none()) { return; }
        let (orig, cur) = *self.mux.get_or_insert_with(|| ([0, 1, 2, 3].map(|j| self.car.integ.p[ix[j].unwrap()]), 1.0));
        if cur == k { return; }
        for j in 0..4 { self.car.integ.p[ix[j].unwrap()] = orig[j] * k; }
        self.mux = Some((orig, k));
    }

    pub fn x55_slip(&mut self) -> Option<crate::x55::Slip> {
        let (o, st) = (self.case.obs, self.case.states);
        let (k, d) = ([o.FL_kappa?, o.FR_kappa?, o.RL_kappa?, o.RR_kappa?], [o.FL_Dd?, o.FR_Dd?, o.RL_Dd?, o.RR_Dd?]);
        let al = [st.FL_alpha?, st.FR_alpha?, st.RL_alpha?, st.RR_alpha?];
        let fz = [o.FzFL?, o.FzFR?, o.FzRL?, o.FzRR?];
        let fx = [o.FL_Fx?, o.FR_Fx?, o.RL_Fx?, o.RR_Fx?]; let fy = [o.FL_Fy?, o.FR_Fy?, o.RL_Fy?, o.RR_Fy?];
        let u = self.car.integ.u.clone();
        let ob = self.observe();
        let g = |ix: [usize; 4]| [ob[ix[0]], ob[ix[1]], ob[ix[2]], ob[ix[3]]];
        Some(crate::x55::Slip { alpha: [u[al[0]], u[al[1]], u[al[2]], u[al[3]]], kappa: g(k), dd: g(d), fz: g(fz), fx: g(fx), fy: g(fy) })
    }
    pub fn x55_write(&mut self, kp: [f64; 4], muyv: [f64; 4]) {
        let p = self.case.params;
        for (j, ix) in [p.FL_kp, p.FR_kp, p.RL_kp, p.RR_kp].into_iter().enumerate() { if let Some(i) = ix { self.car.integ.p[i] = kp[j]; } }
        for (j, ix) in [p.FL_mu_yv, p.FR_mu_yv, p.RL_mu_yv, p.RR_mu_yv].into_iter().enumerate() { if let Some(i) = ix { self.car.integ.p[i] = muyv[j]; } }
    }

    pub fn observe(&mut self) -> &[f64] {
        let i = &self.car.integ;
        (self.case.observed)(&mut self.obs, &i.u, &i.p, &i.ini, i.t);
        &self.obs
    }
    fn st(&self, ix: Option<usize>) -> f64 { ix.map_or(f64::NAN, |i| self.car.integ.u[i]) }
    pub fn telemetry(&self) -> (f64, f64, f64, f64, f64, f64) {
        let s = self.case.states;
        (self.st(s.u), self.st(s.v), self.st(s.r), self.st(s.omega_f), self.st(s.omega_RL).max_nan(self.st(s.omega_r)), self.st(s.omega_RR).max_nan(self.st(s.omega_r)))
    }
    pub fn world_velocity(&mut self) -> (f64, f64) {
        let o = self.case.obs;
        let (th, u, v) = { let ob = self.observe(); (ob[o.psi.unwrap()], ob[o.u.unwrap()], ob[o.v.unwrap()]) };
        (u * racer_ai::cos(th) - v * racer_ai::sin(th), u * racer_ai::sin(th) + v * racer_ai::cos(th))
    }
    pub fn cw_car(&mut self) -> racer_glue::classicwall::CwCar {
        let o = self.case.obs;
        let (psi, u, v) = { let ob = self.observe(); (ob[o.psi.unwrap()], ob[o.u.unwrap()], ob[o.v.unwrap()]) };
        racer_glue::classicwall::CwCar { x: self.car.x, z: self.car.z, th: self.car.theta, th_i: psi, u, v }
    }
    pub fn apply_cw(&mut self, c: &racer_glue::classicwall::CwCar) {
        let st = self.case.states;
        let i = &mut self.car.integ;
        i.u[st.X.unwrap()] = c.x; i.u[st.Y.unwrap()] = c.z; i.u[st.u.unwrap()] = c.u; i.u[st.v.unwrap()] = c.v; i.u_modified();
        self.car.x = c.x; self.car.z = c.z;
    }
    pub fn yaw(&self) -> f64 { self.st(self.case.states.r) }

    pub fn bump(&mut self, dvx: f64, dvz: f64, dr: f64) { self.bump6(dvx, dvz, dr, 0.0, 0.0, 0.0) }

    pub fn bump6(&mut self, dvx: f64, dvz: f64, dr: f64, dvy: f64, dpp: f64, dq: f64) {
        let o = self.case.obs;
        let (th, u, v) = { let ob = self.observe(); (ob[o.psi.unwrap()], ob[o.u.unwrap()], ob[o.v.unwrap()]) };
        let (c, s) = (racer_ai::cos(th), racer_ai::sin(th));
        let wvx = u * c - v * s + dvx;
        let wvz = u * s + v * c + dvz;
        let nu = wvx * racer_ai::cos(th) + wvz * racer_ai::sin(th);
        let nv = -wvx * racer_ai::sin(th) + wvz * racer_ai::cos(th);
        let st = self.case.states;
        self.car.integ.u[st.u.unwrap()] = nu; self.car.integ.u[st.v.unwrap()] = nv; self.car.integ.u_modified();
        if dr != 0.0 { let r = st.r.unwrap(); self.car.integ.u[r] += dr; self.car.integ.u_modified(); }
        if dvy != 0.0 { if let Some(i) = st.w { self.car.integ.u[i] += dvy; self.car.integ.u_modified(); } }
        if dpp != 0.0 { if let Some(i) = st.pp { self.car.integ.u[i] += dpp; self.car.integ.u_modified(); } }
        if dq != 0.0 { if let Some(i) = st.q { self.car.integ.u[i] += dq; self.car.integ.u_modified(); } }
        self.car.v = (nu * nu + nv * nv).sqrt();
    }
}

trait MaxNan { fn max_nan(self, o: f64) -> f64; }
impl MaxNan for f64 { fn max_nan(self, o: f64) -> f64 { if self.is_nan() { o } else { self } } }

pub fn load(p: &Path) -> Result<Vec<SimCar>, String> {
    let t = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    let v: Value = serde_json::from_str(&t).map_err(|e| format!("{}: {e}", p.display()))?;
    v["cars"].as_array().ok_or("no cars")?.iter().enumerate().map(|(k, c)| SimCar::from_json(c).map_err(|e| format!("car {k}: {e}"))).collect()
}
