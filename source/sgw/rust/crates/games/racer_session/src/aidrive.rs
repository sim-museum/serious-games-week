// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_ai::profile::Prof;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Steer { Auto, Pp, Old }

pub struct AiDrive {
    pub on: bool,
    pub pct: f64,
    pub pace: f64,
    pub steer: Steer,
    pub pitstop: bool,
    pub src: Option<(Prof, f64, f64)>,
    prof: OnceLock<Option<(Vec<f64>, Vec<f64>)>>,
    pub pct2: Option<f64>,
    prof2: OnceLock<Option<(Vec<f64>, Vec<f64>)>>,
    pub forkplan: bool,
    fork: OnceLock<Option<ForkPlan>>,
}

pub struct ForkPlan {
    pub on: Vec<bool>,
    pub v: Vec<f64>,
    pub fork: (Vec<f64>, Vec<f64>),
}

impl ForkPlan {
    pub fn fork_at(&self, total: f64, s: f64) -> f64 {
        let (st, v) = &self.fork;
        let k = (racer_ai::jmod(s, total) / (st[1] - st[0])).floor().max(0.0) as usize;
        v[k.min(v.len() - 1)]
    }
}

impl AiDrive {
    pub fn new(c: Option<&racer_ai::cfg::Cfg>) -> AiDrive {
        let f = |k: &str, d: f64| std::env::var(k).ok().and_then(|s| s.trim().parse::<f64>().ok()).unwrap_or(d);
        let steer = match std::env::var("RACER_AIDRIVE_STEER").map(|s| s.to_lowercase()).as_deref() { Ok("auto") => Steer::Auto, Ok("old") => Steer::Old, _ => Steer::Pp };
        let floor = std::env::var("RACER_AIDRIVE_FLOOR").is_ok_and(|v| v == "1");
        let src = c.and_then(|c| {
            let mut fc = racer_ai::cfg::Cfg { m: c.m.clone() }; fc.add_profile_defaults();
            let g = |n: &str| fc.m.get(n).and_then(|v| v.as_f64());
            let (sg, pm) = (g("RAI_SET_GRIP")?, g("RAI_PLAN_MAX")?);
            std::panic::catch_unwind(|| Prof::from_cfg(&fc)).ok().map(|mut p| { if !floor { p.classic_floor = false; } (p, sg, pm) })
        });
        let pitstop = std::env::var("RACER_AIDRIVE_PITSTOP").is_ok_and(|v| v == "1");
        AiDrive { on: false, pct: f("RACER_AIDRIVE_PCT", 70.0), pace: f("RACER_AIDRIVE_PACE", 0.75), steer, pitstop, src, prof: OnceLock::new(),
                  pct2: std::env::var("RACER_AIDRIVE_PCT_LAP2").ok().and_then(|v| v.trim().parse::<f64>().ok()).filter(|p| *p > 0.0), prof2: OnceLock::new(),
                  forkplan: !std::env::var("RACER_AIDRIVE_FORKPLAN").is_ok_and(|v| v == "0"), fork: OnceLock::new() }
    }
    pub fn plan(pct: f64, set_grip: f64, plan_max: f64) -> (f64, f64) {
        let e = |k: &str| std::env::var(k).ok().and_then(|s| s.trim().parse::<f64>().ok());
        let a = e("RACER_RAI_AMAX").unwrap_or_else(|| racer_ai::pace::amax_paced(pct, set_grip, plan_max));
        let b = e("RACER_RAI_BRAKE").unwrap_or_else(|| racer_ai::pace::brake_paced(a));
        (a, b)
    }
    pub fn lap_profile(&self, line: &racer_ai::line::Line, laps: i64) -> Option<&(Vec<f64>, Vec<f64>)> {
        let Some(p2) = self.pct2.filter(|_| laps >= 1 && self.pct > 0.0) else { return self.pct_profile(line) };
        self.prof2.get_or_init(|| {
            let (pr, sg, pm) = self.src.as_ref()?;
            let (a, b) = Self::plan(p2.clamp(30.0, 200.0), *sg, *pm);
            eprintln!("  [aidrive] from lap 2: pace {p2:.0} % of the field's plan (RACER_AIDRIVE_PCT_LAP2): corners {a:.1} m/s2, braking {b:.1} m/s2");
            Some(pr.profile(line, a, b))
        }).as_ref()
    }
    pub fn pct_profile(&self, line: &racer_ai::line::Line) -> Option<&(Vec<f64>, Vec<f64>)> {
        self.prof.get_or_init(|| {
            if self.pct <= 0.0 { eprintln!("  [aidrive] pace RACER_AIDRIVE_PACE {} x the free profile (RACER_AIDRIVE_PCT=0)", self.pace); return None; }
            let (pr, sg, pm) = self.src.as_ref()?;
            let (a, b) = Self::plan(self.pct.clamp(30.0, 200.0), *sg, *pm);
            let p = pr.profile(line, a, b);
            let (lo, hi) = p.1.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &v| (l.min(v), h.max(v)));
            let at = p.1.iter().position(|&v| v == lo).map_or(f64::NAN, |k| p.0[k]);
            eprintln!("  [aidrive] pace {:.0} % of the field's plan (RACER_AIDRIVE_PCT): corners {:.1} m/s2, braking {:.1} m/s2; lap min {:.0} (s {at:.0}) max {:.0} km/h", self.pct, a, b, 3.6 * lo, 3.6 * hi);
            if let Ok(r) = std::env::var("RACER_AIDRIVE_PROFDBG") { if let Some((x0, x1)) = r.split_once(':') { let (x0, x1): (f64, f64) = (x0.parse().unwrap_or(0.0), x1.parse().unwrap_or(0.0));
                let row: Vec<String> = p.0.iter().zip(&p.1).filter(|(s, _)| **s >= x0 && **s <= x1 && (**s as i64) % 20 == 0).map(|(s, v)| format!("{s:.0}:{:.0}", 3.6 * v)).collect();
                eprintln!("  [aidrive] plan km/h {}", row.join(" ")); } }
            Some(p)
        }).as_ref()
    }
    pub fn fork_profile(&self, cline: &racer_ai::line::Line, fork: &racer_ai::line::Line, spans: &[(f64, f64)]) -> Option<&ForkPlan> {
        self.fork.get_or_init(|| {
            if !self.forkplan || spans.is_empty() { return None; }
            let (fs, fv) = self.pct_profile(cline)?.clone();
            let (pr, sg, pm) = self.src.as_ref()?;
            let (a, b) = Self::plan(self.pct.clamp(30.0, 200.0), *sg, *pm);
            let g = pr.profile(fork, a, b);
            let n = fv.len(); if n < 2 || g.1.len() < 2 { return None; }
            let ds = fs[1] - fs[0];
            let mut fp = ForkPlan { on: vec![false; n], v: fv.clone(), fork: g };
            let mapped = |fp: &ForkPlan, k: usize| { let p = cline.pose_at(fs[k], 0.0); let (sf, _) = crate::proj::project(fork, p.0, p.2, None); fp.fork_at(fork.total, sf) };
            let inspan = |x: f64| spans.iter().any(|&(a, b)| if a <= b { x >= a && x <= b } else { x >= a || x <= b });
            for k in 0..n { if inspan(fs[k]) { fp.on[k] = true; fp.v[k] = mapped(&fp, k); } }
            let brake = |nx: f64, vk: f64| (nx * nx + 2.0 * b * pr.wetk * racer_ai::wet::wet_mu(pr.wet, vk) * racer_ai::wet::wet_mux(pr.wet) * ds).sqrt();
            let ni = n as i64; let m1 = |k: i64| k.rem_euclid(ni) as usize;
            let mut changed = 0usize;
            for e in 0..n {
                if !(fp.on[e] && !fp.on[m1(e as i64 + 1)]) { continue; }
                let mut k = e as i64 - 1;
                while fp.on[m1(k)] && e as i64 - k < ni { let u = m1(k); fp.v[u] = fp.v[u].min(brake(fp.v[m1(k + 1)], fp.v[u])); k -= 1; }
                while e as i64 - k < ni {
                    let u = m1(k); if fp.on[u] { break; }
                    let bound = (fv[u] - brake(fv[m1(k + 1)], fv[u])).abs() <= 1e-6 * fv[u].max(1.0);
                    let c = if bound { fv[u].max(mapped(&fp, u)) } else { fv[u] };
                    let nv = c.min(brake(fp.v[m1(k + 1)], c));
                    if (nv - fv[u]).abs() < 1e-9 { break; }
                    fp.v[u] = nv; changed += 1; k -= 1;
                }
            }
            let lo = |v: &[f64], on: Option<&[bool]>| v.iter().enumerate().filter(|(k, _)| on.is_none_or(|o| o[*k])).fold((f64::INFINITY, 0usize), |m, (k, &x)| if x < m.0 { (x, k) } else { m });
            let (c0, ck) = lo(&fv, Some(&fp.on)); let (f0, fk) = lo(&fp.v, Some(&fp.on));
            eprintln!("  [aidrive] FIX R-21b: the bypass at s {spans:?} takes its own plan: min {:.0} km/h (s {:.0}), CLINE's {:.0} km/h (s {:.0}); {changed} approach stations braked again",
                      3.6 * f0, fs[fk], 3.6 * c0, fs[ck]);
            if let Ok(r) = std::env::var("RACER_AIDRIVE_PROFDBG") { if let Some((x0, x1)) = r.split_once(':') { let (x0, x1): (f64, f64) = (x0.parse().unwrap_or(0.0), x1.parse().unwrap_or(0.0));
                let row: Vec<String> = (0..n).filter(|&k| fs[k] >= x0 && fs[k] <= x1 && (fs[k] as i64) % 20 == 0).map(|k| format!("{:.0}:{:.0}/{:.0}{}", fs[k], 3.6 * fv[k], 3.6 * fp.v[k], if fp.on[k] { "*" } else { "" })).collect();
                eprintln!("  [aidrive] R-21b plan km/h CLINE/new (* bypass) {}", row.join(" ")); } }
            Some(fp)
        }).as_ref()
    }
    pub fn use_pp(&self, crossply: bool) -> bool { match self.steer { Steer::Pp => true, Steer::Old => false, Steer::Auto => crossply } }
    pub fn tc(u: f64, v: f64, wrl: f64, wrr: f64, rw_r: f64) -> f64 {
        let u = u.max(3.0);
        let slip = (wrl.max(wrr) * rw_r - u) / u; let beta = v.atan2(u).abs();
        (1.0 - (slip - 0.06) / 0.06).clamp(0.0, 1.0) * (1.0 - (beta - 5f64.to_radians()) / 5f64.to_radians()).clamp(0.0, 1.0)
    }
}

impl Default for AiDrive { fn default() -> Self { AiDrive::new(None) } }
