// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cases::aux_43041f19be501af0 as model;
use crate::jmath::basic;

pub const N_IN: usize = 8;
pub const N_OUT: usize = model::N_OBSERVED;

pub struct EngAux {
    pub u: Vec<f64>,
    pub p: Vec<f64>,
    pub ini: Vec<f64>,
    pub u0: Vec<f64>,
    pub out: Vec<f64>,
    pub t: f64,
    pub acc: f64,
    pub dt: f64,
    in_ix: [usize; N_IN],
    repair_ix: [usize; 6],
    du: Vec<f64>, k1: Vec<f64>, k2: Vec<f64>, k3: Vec<f64>, ut: Vec<f64>,
}

impl EngAux {
    pub fn new(u0: &[f64], p: &[f64], ini: &[f64], dt: f64) -> Self {
        let n = model::N_STATES;
        assert!(u0.len() == n && p.len() == model::N_PARAMS && ini.len() == model::N_INITIALS);
        let mut in_ix = [0usize; N_IN];
        for (k, name) in model::INPUTS.iter().enumerate() {
            in_ix[k] = model::PARAMS.iter().position(|q| q == name).unwrap_or_else(|| panic!("engaux input {name} not a parameter"));
        }
        let st = |nm: &str| model::STATES.iter().position(|q| *q == nm).unwrap_or_else(|| panic!("engaux state {nm}"));
        let repair_ix = [st("coolant₊m(t)"), st("oil₊m(t)"), st("wear₊wv(t)"), st("wear₊wb(t)"), st("wear₊wh(t)"), st("blk(t)")];
        let mut s = EngAux { u: u0.to_vec(), p: p.to_vec(), ini: ini.to_vec(), u0: u0.to_vec(), out: vec![0.0; N_OUT],
            t: 0.0, acc: 0.0, dt, in_ix, repair_ix, du: vec![0.0; n], k1: vec![0.0; n], k2: vec![0.0; n], k3: vec![0.0; n], ut: vec![0.0; n] };
        s.read();
        s
    }
    pub fn inputs(&mut self, v: &[f64; N_IN]) { for k in 0..N_IN { self.p[self.in_ix[k]] = v[k]; } }
    pub fn reset(&mut self) { self.u.copy_from_slice(&self.u0); self.t = 0.0; self.acc = 0.0; self.read(); }
    pub fn repair(&mut self) {
        let r = self.repair_ix;
        self.u[r[0]] = self.u0[r[0]]; self.u[r[1]] = self.u0[r[1]];
        for &i in &r[2..] { self.u[i] = 0.0; }
        self.read();
    }
    fn read(&mut self) { model::observed(&mut self.out, &self.u, &self.p, &self.ini, self.t); }
    fn rk4(&mut self, h: f64) {
        let n = self.u.len(); let tt = self.t;
        let (p, ini) = (&self.p, &self.ini);
        model::rhs(&mut self.k1, &self.u, p, ini, tt);
        for i in 0..n { self.ut[i] = self.u[i] + (0.5 * h) * self.k1[i]; }
        model::rhs(&mut self.k2, &self.ut, p, ini, tt + 0.5 * h);
        for i in 0..n { self.ut[i] = self.u[i] + (0.5 * h) * self.k2[i]; }
        model::rhs(&mut self.k3, &self.ut, p, ini, tt + 0.5 * h);
        for i in 0..n { self.ut[i] = self.u[i] + h * self.k3[i]; }
        model::rhs(&mut self.du, &self.ut, p, ini, tt + h);
        for i in 0..n {
            self.u[i] = self.u[i] + h / 6.0 * (self.k1[i] + 2.0 * self.k2[i] + 2.0 * self.k3[i] + self.du[i]);
        }
        self.t = tt + h;
    }
    pub fn advance(&mut self, dt: f64) -> bool {
        self.acc += basic::max(dt, 0.0);
        let mut n = 0;
        while self.acc >= self.dt && n < 40 { self.rk4(self.dt); self.acc -= self.dt; n += 1; }
        self.acc = basic::min(self.acc, self.dt);
        if n > 0 { self.read(); }
        n > 0
    }
}
