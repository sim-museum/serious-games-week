// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ffb::FfbExtra;
use racer_phys::drive::{Car, FfbObs};
use racer_phys::jmath::{basic, trig};
use racer_phys::cases::tables;

fn sign(x: f64) -> f64 { if x < 0.0 { -1.0 } else if x > 0.0 { 1.0 } else { x } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LowSpeed { pub v1: f64, pub v2: f64 }
impl Default for LowSpeed { fn default() -> LowSpeed { LowSpeed { v1: 6.0, v2: 10.0 } } }
impl LowSpeed {
    pub fn from_env() -> LowSpeed {
        let e = std::env::var("JM_FFB_XPLY_LOWV").unwrap_or_else(|_| "6:10".into());
        let mut it = e.split(':');
        let v1 = it.next().and_then(|x| x.trim().parse::<f64>().ok()).unwrap_or(6.0);
        let v2 = it.next().map(|x| x.trim().parse::<f64>().unwrap_or(v1 + 4.0)).unwrap_or(v1 + 4.0);
        if v1 > 0.0 { LowSpeed { v1, v2: v2.max(v1 + 0.1) } } else { LowSpeed { v1: 0.0, v2: 0.0 } }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarFfb {
    pub tau: f64,
    pub q: Option<[f64; 8]>,
    pub classic: Option<[f64; 8]>,
}

pub fn classic_state(o: &FfbObs, c55: bool) -> Option<[f64; 8]> {
    let (u, v, r) = (o.u?, o.v?, o.r?);
    let (fz, ca, mu) = (o.fz?, o.calpha?, o.muye?);
    let (a, tf, delta, toe) = (o.a?, o.tf?, o.delta?, o.toe_f?);
    let cf: fn(f64) -> f64 = if c55 { tables::cp_c55 } else { tables::cp_c };
    let mut out = [0.0f64; 8];
    for (k, yi, st) in [(0usize, tf / 2.0, delta - toe), (1usize, -tf / 2.0, delta + toe)] {
        let vx = u - r * yi;
        let vy = v + r * a;
        let vxw = vx * trig::cos(st) + vy * trig::sin(st);
        let vyw = vy * trig::cos(st) - vx * trig::sin(st);
        let alpha = -trig::atan2(vyw, basic::max(basic::abs(vxw), 6.0));
        let fzc = basic::max(fz[k], 50.0);
        let m = basic::max(mu[k], 1e-3);
        let sl = basic::abs(ca[k] * alpha) / (m * fzc);
        out[k] = alpha;
        out[2 + k] = fz[k];
        out[4 + k] = m * fzc * cf(sl) * sign(alpha);
        out[6 + k] = sl;
    }
    Some(out)
}

pub fn lowspeed(q: [f64; 8], classic: Option<[f64; 8]>, v: f64, low: LowSpeed) -> [f64; 8] {
    if !(low.v1 > 0.0 && v.abs() < low.v2) { return q; }
    let Some(qc) = classic else { return q };
    let w = basic::clamp((low.v2 - v.abs()) / (low.v2 - low.v1), 0.0, 1.0);
    let mut out = [0.0; 8];
    for i in 0..8 { out[i] = w * qc[i] + (1.0 - w) * q[i]; }
    out
}

pub fn car_state(car: &mut Car, speed: f64, xffb_on: bool, c55: bool, low: LowSpeed) -> CarFfb {
    let o = car.ffb_obs();
    state_from_obs(&o, speed, xffb_on, c55, low)
}

pub fn state_from_obs(o: &FfbObs, speed: f64, xffb_on: bool, c55: bool, low: LowSpeed) -> CarFfb {
    let tau = o.tau.unwrap_or(f64::NAN);
    let have_q = xffb_on && o.alpha.is_some() && o.fz.is_some() && o.fy.is_some() && o.s.is_some();
    if !have_q { return CarFfb { tau, q: None, classic: None }; }
    let (al, fz, fy, s) = (o.alpha.unwrap(), o.fz.unwrap(), o.fy.unwrap(), o.s.unwrap());
    let q = [al[0], al[1], fz[0], fz[1], fy[0], fy[1], s[0], s[1]];
    let classic = classic_state(o, c55);
    CarFfb { tau, q: Some(lowspeed(q, classic, speed, low)), classic }
}

impl FfbExtra {
    pub fn from_obs(o: &FfbObs, speed: f64, xffb_on: bool, c55: bool, low: LowSpeed, rest: FfbExtra) -> FfbExtra {
        let c = state_from_obs(o, speed, xffb_on, c55, low);
        FfbExtra { tau: c.tau, q: c.q, ..rest }
    }
    pub fn from_car(car: &mut Car, speed: f64, xffb_on: bool, c55: bool, low: LowSpeed, rest: FfbExtra) -> FfbExtra {
        let c = car_state(car, speed, xffb_on, c55, low);
        FfbExtra { tau: c.tau, q: c.q, ..rest }
    }
}

#[derive(Clone, Debug)]
pub struct TrailTable { x0: f64, inv: f64, k1: f64, k0: f64, table: Vec<f64> }
impl TrailTable {
    pub fn eval(&self, s: f64) -> f64 {
        let t = &self.table;
        let x = (s - self.x0) * self.inv;
        let n = t.len() as i64 - 2;
        let f = x.floor();
        if !(f.is_finite() && f >= -9.223372036854776e18 && f < 9.223372036854776e18) { return f64::NAN; }
        let i = (f as i64).clamp(0, n);
        let xi = basic::clamp(x, 0.0, n as f64 + 1.0);
        let iu = i as usize;
        (t[iu] + (t[iu + 1] - t[iu]) * (xi - i as f64)) * self.k1 - self.k0
    }
    pub fn parse(text: &str) -> Result<TrailTable, String> {
        let num = |key: &str| -> Result<f64, String> {
            let i = text.find(&format!("{key} = ")).ok_or(format!("no {key}"))? + key.len() + 3;
            let rest = &text[i..];
            let end = rest.find(|c: char| c == ',' || c == ')' || c == '\n').unwrap_or(rest.len());
            rest[..end].trim().parse::<f64>().map_err(|e| format!("{key}: {e}"))
        };
        let i = text.find("table = [").ok_or("no table")? + 9;
        let rest = &text[i..];
        let end = rest.find(']').ok_or("table not closed")?;
        let table: Result<Vec<f64>, _> = rest[..end].split(',').map(|x| x.trim()).filter(|x| !x.is_empty()).map(|x| x.parse::<f64>()).collect();
        Ok(TrailTable { x0: num("x0")?, inv: num("inv")?, k1: num("k1")?, k0: num("k0")?, table: table.map_err(|e| e.to_string())? })
    }
    pub fn load(path: &std::path::Path) -> Result<TrailTable, String> {
        TrailTable::parse(&std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?)
    }
}
