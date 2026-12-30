// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{atan2, cos, hypot, jmod, line::Line, max, min, mod1, sin};

pub struct Prof {
    pub kappa3: bool, pub kappa3_jog: bool, pub kappa3_turn: f64,
    pub classic_floor: bool, pub classic_floor_edge: bool, pub classicv: Option<Vec<f64>>,
    pub kcap: f64, pub kcap_w: f64, pub kcap_dip: f64, pub kcap_arc: f64, pub kcap_min: f64, pub kcap_mean: f64, pub kcap_vclassic: f64,
    pub kcap_glat: f64, pub kcap_glat_hi: f64, pub classick: Option<(Vec<f64>, Vec<f64>)>,
    pub wet: u8, pub wetk: f64,
}

impl Prof {
    pub fn from_cfg(c: &crate::cfg::Cfg) -> Prof {
        let f = |n: &str| c.f(n); let b = |n: &str| c.b(n);
        Prof {
            kappa3: b("RAI_KAPPA3"), kappa3_jog: b("RAI_KAPPA3_JOG"), kappa3_turn: f("RAI_KAPPA3_TURN"),
            classic_floor: b("RAI_CLASSICFLOOR"), classic_floor_edge: b("RAI_CLASSICFLOOR_EDGE"), classicv: c.vf_opt("CLASSICV_"),
            kcap: f("RAI_CLASSICKCAP"), kcap_w: f("RAI_CLASSICK_W"), kcap_dip: f("RAI_CLASSICK_DIP"), kcap_arc: f("RAI_CLASSICK_ARC"),
            kcap_min: f("RAI_CLASSICK_MIN"), kcap_mean: f("RAI_CLASSICK_MEAN"), kcap_vclassic: f("RAI_CLASSICK_VCLASSIC"),
            kcap_glat: f("RAI_CLASSICK_GLAT"), kcap_glat_hi: f("RAI_CLASSICK_GLAT_HI"), classick: c.pair_opt("RAI_CLASSICK_"),
            wet: if c.has("WETNESS") { c.f("WETNESS") as u8 } else { 1 },
            wetk: if c.has("RAI_WETK") { c.f("RAI_WETK") } else { 1.0 },
        }
    }

    pub fn profile(&self, line: &Line, a: f64, b: f64) -> (Vec<f64>, Vec<f64>) { self.profile_wk(line, a, b, self.wetk, true) }
    pub fn profile_dry(&self, line: &Line, a: f64, b: f64) -> (Vec<f64>, Vec<f64>) { self.profile_wk(line, a, b, 1.0, false) }
    pub fn profile_wk(&self, line: &Line, a: f64, b: f64, wk: f64, wet: bool) -> (Vec<f64>, Vec<f64>) {
        let lvl = self.wet;
        let wmu = |u: f64| if wet { wk * crate::wet::wet_mu(lvl, u) } else { 1.0 };
        let wmux = if wet { crate::wet::wet_mux(lvl) } else { 1.0 };
        let ds = 2.0; let tot = line.total;
        let n = max(2.0, (tot / ds).floor()) as usize;
        let st: Vec<f64> = (0..n).map(|k| k as f64 * ds).collect();
        let offs = [-4.0, -2.0, 0.0, 2.0, 4.0];
        let mut kap: Vec<f64> = st.iter().map(|&x| {
            let mut m = f64::NEG_INFINITY;
            for d in offs { m = max(m, line.curv_at(jmod(x + d, tot)).abs()); }
            m
        }).collect();
        let pp = |x: f64| { let x_ = jmod(x, tot); let p = line.pose_at(x_, line.racelane(x_)); (p.0, p.2) };
        if self.kappa3 {
            let k3 = |x: f64, l: f64| {
                let (p1, p2, p3) = (pp(x - l), pp(x), pp(x + l));
                let d12 = hypot(p2.0 - p1.0, p2.1 - p1.1); let d23 = hypot(p3.0 - p2.0, p3.1 - p2.1); let d31 = hypot(p1.0 - p3.0, p1.1 - p3.1);
                let cr = (p2.0 - p1.0) * (p3.1 - p1.1) - (p2.1 - p1.1) * (p3.0 - p1.0);
                2.0 * cr.abs() / max(d12 * d23 * d31, 1e-6)
            };
            let k3max = |x: f64, l: f64| { let mut m = f64::NEG_INFINITY; for d in offs { m = max(m, k3(x + d, l)); } m };
            if self.kappa3_jog {
                let cc = |x: f64| { let x_ = jmod(x, tot); let p = line.pose_at(x_, 0.0); (p.0, p.2) };
                let turn = |x: f64| {
                    let (a1, a2, b1, b2) = (cc(x - 40.0), cc(x - 20.0), cc(x + 20.0), cc(x + 40.0));
                    let h1 = atan2(a2.1 - a1.1, a2.0 - a1.0); let h2 = atan2(b2.1 - b1.1, b2.0 - b1.0);
                    atan2(sin(h2 - h1), cos(h2 - h1)).abs()
                };
                let old = kap.clone();
                for (k, &x) in st.iter().enumerate() {
                    kap[k] = if turn(x) < self.kappa3_turn { min(old[k], k3max(x, 20.0)) } else { min(old[k], k3max(x, 8.0)) };
                }
            } else {
                let old = kap.clone();
                for (k, &x) in st.iter().enumerate() { kap[k] = min(old[k], k3max(x, 20.0)); }
            }
        }
        let ni = n as i64;
        if self.classic_floor {
            if let Some(g) = &self.classicv {
                let ng = g.len() as i64; let rec = tot / g.len() as f64;
                let gat = |x: f64| g[((jmod(x, tot) / rec).floor() as i64).rem_euclid(ng) as usize];
                let gvs: Vec<f64> = st.iter().map(|&x| gat(x)).collect();
                let flat: Vec<bool> = st.iter().enumerate().map(|(k, &x)| {
                    let mut m = f64::NEG_INFINITY; let mut d = -150.0; while d <= 150.0 { m = max(m, gat(x + d)); d += 10.0; }
                    gvs[k] >= 0.95 * m && (a / max(kap[k], 1e-5)).sqrt() < gvs[k]
                }).collect();
                let mut fl: Vec<bool> = (0..n).map(|k| flat[k] && (a / max(kap[k], 1e-5)).sqrt() < 0.8 * gvs[k]).collect();
                if self.classic_floor_edge {
                    for _ in 0..2 { for k in 1..=ni { let u = (k - 1) as usize; if flat[u] && !fl[u] && fl[(mod1(k - 1, ni) - 1) as usize] { fl[u] = true; } } }
                    for _ in 0..2 { for k in (1..=ni).rev() { let u = (k - 1) as usize; if flat[u] && !fl[u] && fl[(mod1(k + 1, ni) - 1) as usize] { fl[u] = true; } } }
                }
                for k in 0..n { if fl[k] { kap[k] = min(kap[k], a / (gvs[k] * gvs[k])); } }
            }
        }
        if self.kcap > 0.0 {
            if let Some((kg, kgm)) = self.classick.as_ref().filter(|p| p.0.len() == n) {
                let k0 = kap.clone(); let w_ = self.kcap_w; let wi = max(1.0, crate::rint(w_ / ds) as f64) as i64;
                let kmean = |x: f64| {
                    let (a1, a2, b1, b2) = (pp(x - w_ - 10.0), pp(x - w_), pp(x + w_), pp(x + w_ + 10.0));
                    let h1 = atan2(a2.1 - a1.1, a2.0 - a1.0); let h2 = atan2(b2.1 - b1.1, b2.0 - b1.0);
                    atan2(sin(h2 - h1), cos(h2 - h1)).abs() / (2.0 * w_ + 10.0)
                };
                for k in 1..=ni {
                    let u = (k - 1) as usize;
                    let mut c_ = self.kcap * kg[u];
                    if !(k0[u] > c_) { continue; }
                    let mut jd = 0usize;
                    for d in -wi..=wi {
                        let q = (mod1(k + d, ni) - 1) as usize;
                        if kg[q] > max(self.kcap_min, self.kcap_arc * kg[u]) && k0[q] < self.kcap_dip * kg[q] { jd = q + 1; break; }
                    }
                    if jd == 0 { continue; }
                    let km = kmean(st[u]);
                    if self.kcap_mean > 0.0 && km > self.kcap_mean * kgm[u] { continue; }
                    if let Some(g) = &self.classicv {
                        if self.kcap_vclassic > 0.0 || self.kcap_glat > 0.0 {
                            let ng = g.len() as i64; let rec = tot / g.len() as f64;
                            let mut gv = f64::INFINITY; let mut d = -w_;
                            while d <= w_ { gv = min(gv, g[((jmod(st[u] + d, tot) / rec).floor() as i64).rem_euclid(ng) as usize]); d += 2.0; }
                            if self.kcap_glat > 0.0 && !(self.kcap_glat <= gv * gv * kg[u] && gv * gv * kg[u] <= self.kcap_glat_hi) { continue; }
                            if self.kcap_vclassic > 0.0 { let q = self.kcap_vclassic * gv; c_ = max(c_, a / (q * q)); }
                            if !(k0[u] > c_) { continue; }
                        }
                    }
                    kap[u] = c_;
                }
            }
        }
        let vc = |k: f64| {
            let mut v = min((a / max(k, 1e-5)).sqrt(), 80.0);
            for _ in 0..6 { v = min((a * wmu(v) / max(k, 1e-5)).sqrt(), 80.0); }
            v
        };
        let mut v: Vec<f64> = kap.iter().map(|&k| vc(k)).collect();
        for _ in 0..2 {
            for k in (0..n).rev() {
                let bw = b * wmu(v[k]) * wmux;
                let nx = v[if k == n - 1 { 0 } else { k + 1 }];
                v[k] = min(v[k], (nx * nx + 2.0 * bw * ds).sqrt());
            }
        }
        (st, v)
    }
}
