// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::cases::Case;
use crate::jmath::basic;

const D: f64 = 1.0 / (2.0 + std::f64::consts::SQRT_2);

pub fn jeps(x: f64) -> f64 {
    if !x.is_finite() { return f64::NAN; }
    let a = x.abs();
    if a >= f64::MIN_POSITIVE {
        let e = ((a.to_bits() >> 52) & 0x7ff) as i32 - 1023;
        f64::from_bits(((e - 52 + 1023) as u64) << 52)
    } else {
        f64::from_bits(1)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum Retcode { Default = 0, DtNaN = 1, Unstable = 2 }

struct Lu { n: usize, a: Vec<f64>, b: Vec<f64>, x: Vec<f64>, pivots: Vec<usize>, perms: Vec<usize>, info: usize }

impl Lu {
    fn new(n: usize) -> Self {
        Lu { n, a: vec![0.0; n * n], b: vec![0.0; n], x: vec![0.0; n], pivots: vec![0; n], perms: vec![0; n], info: 0 }
    }
    fn factorize(&mut self, w: &[f64]) {
        let n = self.n;
        self.a.copy_from_slice(w);
        let a = &mut self.a;
        for i in 0..n { self.perms[i] = i; }
        for k in 0..n {
            let mut kp = k;
            let mut amax = 0.0f64;
            for i in k..n {
                let absi = a[i + k * n].abs();
                if absi > amax { kp = i; amax = absi; }
            }
            self.pivots[k] = kp;
            self.perms.swap(k, kp);
            if a[kp + k * n] != 0.0 {
                if k != kp {
                    for i in 0..n { a.swap(k + i * n, kp + i * n); }
                }
                let akkinv = 1.0 / a[k + k * n];
                for i in (k + 1)..n { a[i + k * n] *= akkinv; }
            } else if self.info == 0 {
                self.info = k + 1;
            }
            for j in (k + 1)..n {
                let akj = a[k + j * n];
                for i in (k + 1)..n { a[i + j * n] -= a[i + k * n] * akj; }
            }
        }
    }
    fn solve(&mut self, b: &[f64], out: &mut [f64]) {
        let n = self.n;
        let a = &self.a;
        self.b.copy_from_slice(b);
        for i in 0..n { self.x[i] = self.b[self.perms[i]]; }
        for i in 1..n {
            let mut s = 0.0f64;
            for j in 0..i { s += a[i + j * n] * self.x[j]; }
            self.x[i] -= s;
        }
        self.x[n - 1] /= a[(n - 1) + (n - 1) * n];
        for i in (0..n - 1).rev() {
            let mut s = 0.0f64;
            for j in (i + 1)..n { s += a[i + j * n] * self.x[j]; }
            self.x[i] -= s;
            self.x[i] /= a[i + i * n];
        }
        out.copy_from_slice(&self.x);
    }
}

#[derive(Clone, Debug)]
pub struct Clock { t: f64, tprev: f64, dt: f64, iter: u64, tstops: Vec<f64> }

pub struct Integrator {
    case: &'static Case,
    n: usize,
    pub u: Vec<f64>,
    pub uprev: Vec<f64>,
    pub p: Vec<f64>,
    pub ini: Vec<f64>,
    pub t: f64,
    pub tprev: f64,
    pub dt: f64,
    dtcache: f64,
    dtpropose: f64,
    dtmin: f64,
    dtmax: f64,
    t0: f64,
    tf: f64,
    u0: Vec<f64>,
    tstops: Vec<f64>,
    next_step_tstop: bool,
    tstop_target: f64,
    pub iter: u64,
    derivative_discontinuity: bool,
    pub retcode: Retcode,
    pub fsalfirst: Vec<f64>,
    k1: Vec<f64>,
    k2: Vec<f64>,
    f1: Vec<f64>,
    tmp: Vec<f64>,
    linsolve_tmp: Vec<f64>,
    lin_u: Vec<f64>,
    jm: Vec<f64>,
    w: Vec<f64>,
    lu: Lu,
    pub julia_stale_first_step: bool,
}

impl Integrator {
    pub fn new(case: &'static Case, u0: &[f64], p: &[f64], ini: &[f64], t0: f64, tf: f64, dt: f64, dtmin: f64, dtmax: f64) -> Self {
        let n = case.n_states;
        assert!(u0.len() == n && p.len() == case.n_params && ini.len() == case.n_initials);
        let mut s = Integrator {
            case, n, u: u0.to_vec(), uprev: u0.to_vec(), p: p.to_vec(), ini: ini.to_vec(), t: t0, tprev: t0, dt,
            dtcache: dt, dtpropose: dt, dtmin, dtmax, t0, tf, u0: u0.to_vec(), tstops: Vec::with_capacity(16),
            next_step_tstop: false, tstop_target: 0.0, iter: 0, derivative_discontinuity: false, retcode: Retcode::Default,
            fsalfirst: vec![0.0; n], k1: vec![0.0; n], k2: vec![0.0; n], f1: vec![0.0; n], tmp: vec![0.0; n],
            linsolve_tmp: vec![0.0; n], lin_u: vec![0.0; n], jm: vec![0.0; n * n], w: vec![0.0; n * n], lu: Lu::new(n),
            julia_stale_first_step: false,
        };
        s.tstops.push(tf);
        s.initialize();
        s
    }

    fn initialize(&mut self) {
        (self.case.rhs)(&mut self.fsalfirst, &self.uprev, &self.p, &self.ini, self.t);
    }

    pub fn reinit(&mut self) {
        self.u.copy_from_slice(&self.u0);
        self.uprev.copy_from_slice(&self.u);
        self.t = self.t0;
        self.tprev = self.t0;
        self.tstops.clear();
        self.tstops.push(self.tf);
        self.iter = 0;
        self.derivative_discontinuity = false;
        self.retcode = Retcode::Default;
        self.initialize();
    }

    pub fn set_clock(&mut self, t: f64, iter: u64, tstops: &[f64], modified: bool) {
        self.t = t; self.tprev = t; self.iter = iter; self.derivative_discontinuity = modified;
        self.tstops.clear(); self.tstops.extend_from_slice(tstops);
        self.tstops.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        self.retcode = Retcode::Default;
    }

    pub fn save_clock(&self) -> Clock { Clock { t: self.t, tprev: self.tprev, dt: self.dt, iter: self.iter, tstops: self.tstops.clone() } }
    pub fn restore_clock(&mut self, c: Clock) {
        self.t = c.t; self.tprev = c.tprev; self.dt = c.dt; self.iter = c.iter; self.tstops = c.tstops; self.derivative_discontinuity = true;
        self.retcode = Retcode::Default;
    }

    pub fn u_modified(&mut self) { self.derivative_discontinuity = true; }

    pub fn add_tstop(&mut self, t: f64) -> bool {
        if t - self.t < 0.0 { return false; }
        let at = self.tstops.partition_point(|&x| x < t);
        self.tstops.insert(at, t);
        true
    }

    pub fn step_to(&mut self, dt: f64) -> Retcode {
        let next_t = self.t + dt;
        if !self.add_tstop(next_t) { return self.retcode; }
        while self.t < next_t {
            self.step();
            if self.retcode != Retcode::Default { break; }
        }
        self.retcode
    }

    pub fn step(&mut self) -> Retcode {
        if self.retcode != Retcode::Default { return self.retcode; }
        self.loopheader();
        if let Some(rc) = self.check_error() { self.retcode = rc; return rc; }
        self.perform_step();
        self.loopfooter();
        self.handle_tstop();
        self.retcode
    }

    fn loopheader(&mut self) {
        if self.iter > 0 {
            self.uprev.copy_from_slice(&self.u);
            self.dt = self.dtpropose;
            self.reset_fsal();
            self.modify_dt_for_tstops();
        } else if self.derivative_discontinuity || !self.julia_stale_first_step {
            self.uprev.copy_from_slice(&self.u);
            self.reset_fsal();
        }
        self.iter += 1;
        self.dt = basic::min(self.dtmax, self.dt);
        let dtmin = basic::max(jeps(self.t), self.dtmin).abs();
        self.dt = basic::max(self.dt, dtmin);
        self.modify_dt_for_tstops();
    }

    fn reset_fsal(&mut self) {
        (self.case.rhs)(&mut self.fsalfirst, &self.u, &self.p, &self.ini, self.t);
    }

    fn modify_dt_for_tstops(&mut self) {
        if let Some(&tstop) = self.tstops.first() {
            let distance = (tstop - self.t).abs();
            let tol = if tstop.is_finite() && self.t.is_finite() {
                100.0 * jeps(basic::max(self.t.abs(), tstop.abs()))
            } else { 0.0 };
            if self.dtcache.abs() + tol < distance {
                self.next_step_tstop = false;
            } else {
                self.next_step_tstop = true;
                self.tstop_target = tstop;
            }
            self.dt = basic::min(self.dtcache.abs(), distance);
        } else {
            self.next_step_tstop = false;
        }
    }

    fn check_error(&self) -> Option<Retcode> {
        if self.dt.is_nan() { return Some(Retcode::DtNaN); }
        if self.u.iter().any(|x| x.is_nan()) { return Some(Retcode::Unstable); }
        None
    }

    fn loopfooter(&mut self) {
        self.derivative_discontinuity = false;
        let ttmp = self.t + self.dt;
        self.tprev = self.t;
        self.t = if self.next_step_tstop { self.next_step_tstop = false; self.tstop_target } else { ttmp };
        self.dtpropose = self.dt;
    }

    fn handle_tstop(&mut self) {
        if let Some(&first) = self.tstops.first() {
            if self.t == first {
                while self.tstops.first() == Some(&self.t) { self.tstops.remove(0); }
            }
        }
    }

    fn perform_step(&mut self) {
        let n = self.n;
        let (t, dt) = (self.t, self.dt);
        let dtg = dt * D;
        let neginvdtg = -(1.0 / dtg);
        let dto2 = dt / 2.0;
        let (rhs, jac) = (self.case.rhs, self.case.jac);
        jac(&mut self.jm, &self.uprev, &self.p, &self.ini, t);
        self.w.copy_from_slice(&self.jm);
        let invdtg = 1.0 / dtg;
        for i in 0..n { self.w[i + i * n] = (-1.0f64).mul_add(invdtg, self.jm[i + i * n]); }
        for i in 0..n { self.linsolve_tmp[i] = self.fsalfirst[i] + dtg * 0.0; }
        self.lu.factorize(&self.w);
        self.lu.solve(&self.linsolve_tmp, &mut self.lin_u);
        for i in 0..n { self.k1[i] = self.lin_u[i] * neginvdtg; }
        for i in 0..n { self.u[i] = dto2.mul_add(self.k1[i], self.uprev[i]); }
        rhs(&mut self.f1, &self.u, &self.p, &self.ini, t + dto2);
        self.tmp.copy_from_slice(&self.k1);
        for i in 0..n { self.linsolve_tmp[i] = self.f1[i] - self.tmp[i]; }
        self.lu.solve(&self.linsolve_tmp, &mut self.lin_u);
        for i in 0..n { self.k2[i] = self.lin_u[i].mul_add(neginvdtg, self.k1[i]); }
        for i in 0..n { self.u[i] = dt.mul_add(self.k2[i], self.uprev[i]); }
    }
}
