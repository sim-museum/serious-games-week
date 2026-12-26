// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::line::Line;
use crate::{atan, atan2, clamp, hypot, jsign, max, min, sin, wrap_pi};

#[derive(Clone, Debug)]
pub struct CtlCfg { pub lane_max: f64, pub pp_la_t: f64, pub pp_wheelbase: f64, pub pp_maxsteer: f64, pub pp_yawk: f64, pub spin_lo: f64, pub spin_hi: f64, pub ai_trail: bool }

#[derive(Clone, Copy, Debug)]
pub struct CtlArgs { pub power: f64, pub pp: bool, pub amax: f64, pub lo: f64, pub hi: f64, pub holdwall: bool, pub la_max: f64, pub vlat: f64, pub pathk: bool, pub steerln: bool }

pub fn path_curv(l: &Line, c: &CtlCfg, s: f64, dev: f64) -> f64 {
    let h = 5.0;
    let at = |ss: f64| l.pose_at(ss, clamp(l.racelane(ss) + dev, -c.lane_max, c.lane_max));
    let a = at(s - h); let b = at(s); let cc = at(s + h);
    let cr = (b.0 - a.0) * (cc.2 - b.2) - (b.2 - a.2) * (cc.0 - b.0);
    (2.0 * cr).abs() / max(hypot(b.0 - a.0, b.2 - a.2) * hypot(cc.0 - b.0, cc.2 - b.2) * hypot(cc.0 - a.0, cc.2 - a.2), 1e-9)
}

#[allow(clippy::too_many_arguments)]
pub fn controller(l: &Line, c: &CtlCfg, cs: f64, clane: f64, dev: f64, tv: f64, cx: f64, cz: f64, cth: f64, cv: f64, r: f64, a: &CtlArgs) -> (f64, f64, f64) {
    let mut la = clamp(6.0 + cv * 0.35, 6.0, 20.0);
    let mut kloc = max(max(l.curv_at(cs), l.curv_at(cs + 0.5 * la)), 1e-4);
    if a.steerln { kloc = max(max(l.steer_at(cs).1, l.steer_at(cs + 0.5 * la).1), 1e-4); }
    if a.pathk { kloc = max(max(path_curv(l, c, cs, dev), path_curv(l, c, cs + 0.5 * la, dev)), 1e-4); }
    let ppt = a.pp && c.pp_la_t > 0.0;
    if ppt { la = max(la, c.pp_la_t * cv); }
    la = clamp(min(la, 0.32 / kloc), 4.0, if ppt { 45.0 } else { 20.0 });
    la = min(la, max(a.la_max, 4.0));
    let mut tlane = clamp((if a.steerln { l.steer_at(cs + la).0 } else { l.racelane(cs + la) }) + dev, -c.lane_max, c.lane_max);
    tlane = clamp(tlane, a.lo, a.hi);
    let mut here = clamp((if a.steerln { l.steer_at(cs).0 } else { l.racelane(cs) }) + dev, -c.lane_max, c.lane_max);
    if a.holdwall { here = clamp(here, a.lo, a.hi); }
    let lp = l.pose_at(cs + la, tlane);
    let mut psit = atan2(lp.2 - cz, lp.0 - cx);
    if a.vlat.is_finite() && cv > 5.0 {
        let kp = l.pose_at(cs + la, clamp(clane, -c.lane_max, c.lane_max)); let psik = atan2(kp.2 - cz, kp.0 - cx);
        let cap = atan(a.vlat / cv); let dpsi = wrap_pi(psit - psik);
        if dpsi.abs() > cap { psit = psik + jsign(dpsi) * cap; }
    }
    let herr = wrap_pi(psit - cth);
    let slide = clamp((r.abs() - c.spin_lo) / (c.spin_hi - c.spin_lo), 0.0, 1.0);
    let hgain = 3.0 * (1.0 - 0.45 * slide);
    let yawd = 0.22 + 0.55 * slide;
    let mut steer = clamp(hgain * herr - 0.24 * (clane - here) - yawd * r, -1.0, 1.0);
    if a.pp {
        let d = max(hypot(lp.0 - cx, lp.2 - cz), 1.0);
        let cm = max(cv, 5.0); let cm2 = cm * cm;
        let kd = clamp(2.0 * sin(herr) / d - 0.04 * (clane - here) / max(d, 4.0), -a.amax / cm2, a.amax / cm2);
        let delta = atan(c.pp_wheelbase * kd) + c.pp_yawk * (cv * kd - r);
        steer = clamp(delta / c.pp_maxsteer, -1.0, 1.0);
    }
    let thr = (if cv < tv { clamp((tv - cv) * 0.25, 0.0, 1.0) * clamp(1.4 - 2.2 * steer.abs(), if cv < 3.0 { 0.35 } else { 0.0 }, 1.0) } else { 0.0 })
        * a.power * (1.0 - 0.75 * slide);
    let mut brk = if cv > tv + 1.0 { clamp((cv - tv) * 0.25, 0.0, 1.0) } else { 0.0 };
    if c.ai_trail && brk < 0.05 && steer.abs() > 0.2 && cv > tv * 0.92 { brk = clamp(0.10 * steer.abs(), 0.0, 0.18); }
    (thr, brk, steer)
}

#[allow(clippy::too_many_arguments)]
pub fn brake_ease(brk: f64, wf: f64, wrl: f64, wrr: f64, u: f64, rwf: f64, rwr: f64, slip: f64, band: f64, mn: f64, loaded: bool) -> f64 {
    let ub = max(u, 3.0);
    let lk = max(1.0 - wf * rwf / ub, 1.0 - (if loaded { max(wrl, wrr) } else { min(wrl, wrr) }) * rwr / ub);
    if lk > slip { brk * clamp(1.0 - (lk - slip) / band, mn, 1.0) } else { brk }
}
