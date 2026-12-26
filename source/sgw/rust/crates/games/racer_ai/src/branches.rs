// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{atan, atan2, clamp, cos, hypot, jmod, max, min, sin};

#[derive(Clone, Copy, Debug, Default)]
pub struct PitP { pub sg: f64, pub close: bool, pub lsp: f64 }
#[derive(Clone, Copy, Debug, Default)]
pub struct PitW { pub wx: f64, pub wz: f64, pub pulling: bool }

pub mod cool { pub const NONE: u8 = 0; pub const COOL: u8 = 1; pub const PIT: u8 = 2; pub const STOP: u8 = 3; pub const PARKED: u8 = 4; }
pub mod rep { pub const NONE: u8 = 0; pub const LIMP: u8 = 1; pub const PPIT: u8 = 2; pub const DT: u8 = 3; pub const DTPIT: u8 = 4; pub const RPIT: u8 = 5; pub const SERVICE: u8 = 6; pub const STALL: u8 = 7; pub const PITOUT: u8 = 8; }

#[derive(Clone)]
pub struct PitK {
    pub pit_box: f64, pub pit_end: f64, pub pit_lap: f64, pub cool_pace: f64, pub cool_ramp: f64, pub limp_pace: f64, pub remove_s: f64,
    pub spin_on: bool, pub spin_in: f64, pub spin_out: f64, pub is_race: bool, pub service_s: f64,
    pub pit_in: f64, pub pitpark: bool, pub retire_s: f64, pub race_laps: i64, pub pit_on: bool, pub nosnap: bool, pub nosnap_upset: bool, pub spin_lim: f64, pub limp_ms: f64, pub repair_on: bool,
    pub prac_laps: (f64, f64), pub prac_pause: (f64, f64), pub prac_runs: bool,
}

pub fn cool_pace(k: &PitK, t0: f64, clock: f64) -> f64 {
    if k.cool_ramp <= 0.0 || !t0.is_finite() { return k.cool_pace; }
    1.0 - (1.0 - k.cool_pace) * clamp((clock - t0) / k.cool_ramp, 0.0, 1.0)
}

fn pit_steer(wx: f64, wz: f64, x: f64, z: f64, th: f64, v: f64, yaw: f64) -> f64 {
    let a = atan2(wz - z, wx - x);
    let herr = atan2(sin(a - th), cos(a - th));
    let kap = 2.0 * sin(herr) / max(hypot(wx - x, wz - z), 1.0);
    clamp((atan(2.41 * kap) + 0.06 * (v * kap - yaw)) / 0.30, -1.0, 1.0)
}

#[derive(Clone, Copy, Debug)]
pub struct Pc { pub x: f64, pub z: f64, pub th: f64, pub v: f64, pub yaw: f64 }

#[derive(Clone, Copy, Debug)]
pub struct CoolOut { pub cmd: (f64, f64, f64), pub cool: (u8, f64), pub stall_of: Option<usize> }

pub fn cool_step(k: &PitK, kind: u8, box_s: f64, p: Pc, pit: Option<(PitP, PitW)>, cmd0: (f64, f64, f64), pf: Option<&crate::pitframe::PitFrame>, nb: usize, nt: usize, pitp_only: Option<PitP>) -> CoolOut {
    let st = cmd0.2;
    let mut o = CoolOut { cmd: cmd0, cool: (kind, box_s), stall_of: None };
    match kind {
        cool::COOL => {
            let (Some(pf), Some(pp)) = (pf, pitp_only) else { return o };
            if !k.pit_in.is_finite() || !k.pit_lap.is_finite() { return o; }
            let sg = pp.sg;
            if k.pit_in - 60.0 <= sg && sg < k.pit_box {
                let n = max(nt as f64, 1.0);
                let mut bx = if k.pitpark && k.pit_end.is_finite() && k.pit_end - k.pit_box > 30.0 {
                    let sp = min(15.0, (k.pit_end - k.pit_box - 20.0) / max(n - 1.0, 1.0)); max(k.pit_end - 10.0 - sp * nb as f64, k.pit_box + 10.0)
                } else { k.pit_box + 30.0 - 15.0 * nb as f64 };
                if let Some(stl) = pf.stall(nb as i64 + 1) { bx = stl.0; o.stall_of = Some(nb + 1); }
                o.cool = (cool::PIT, bx);
            }
            o
        }
        cool::STOP => { o.cmd = (0.0, if p.v > 0.3 { 0.35 } else { 1.0 }, st); o }
        cool::PARKED => { o.cmd = (0.0, 1.0, 0.0); o }
        _ => {
            let (pp, pw) = pit.expect("a pit drive without the pit frame's answers");
            let st2 = pit_steer(pw.wx, pw.wz, p.x, p.z, p.th, p.v, p.yaw);
            let rem = jmod(box_s - pp.sg + k.pit_lap / 2.0, k.pit_lap) - k.pit_lap / 2.0;
            let vt = min(min(pp.lsp, 16.0), (2.0 * 2.5 * max(rem - 1.5, 0.0)).sqrt());
            let mut thr = if p.v < vt { clamp((vt - p.v) * 0.3, 0.0, 0.5) } else { 0.0 };
            let mut brk = if p.v > vt + 0.5 { clamp((p.v - vt) * 0.4, 0.0, 1.0) } else { 0.0 };
            if rem < 1.5 || (rem < 6.0 && p.v < 0.5) {
                thr = 0.0; brk = 1.0;
                if p.v < 0.3 { o.cool = (cool::PARKED, box_s); }
            }
            o.cmd = (thr, brk, st2); o
        }
    }
}
pub fn cool_drive(k: &PitK, kind: u8, box_s: f64, p: Pc, pit: Option<(PitP, PitW)>, thr: f64, brk: f64, st: f64) -> (f64, f64, f64) {
    cool_step(k, kind, box_s, p, pit, (thr, brk, st), None, 0, 0, None).cmd
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Draw { None, PracticeLaps, PracticePause, BackInRace }

#[derive(Clone, Copy, Debug)]
pub struct RepOut { pub cmd: (f64, f64, f64), pub draw: Draw, pub rep: (u8, f64), pub serve: bool, pub serviced: bool, pub rejoin: bool }

pub fn repair_step(k: &PitK, kind: u8, t: f64, clock: f64, pstop: bool, p: Pc, pit: (Option<PitP>, Option<PitW>), cmd0: (f64, f64, f64), pf: Option<&crate::pitframe::PitFrame>, i: usize, nt: usize) -> RepOut {
    let mut o = RepOut { cmd: cmd0, draw: Draw::None, rep: (kind, t), serve: false, serviced: false, rejoin: false };
    let sg = pit.0.map_or(f64::NAN, |p| p.sg);
    match kind {
        rep::DT => { if pf.is_some() && k.pit_in - 60.0 <= sg && sg < k.pit_box { o.rep = (rep::DTPIT, clock); } return o; }
        rep::LIMP | rep::PPIT => {
            if let Some(pf) = pf {
                if k.pit_in - 60.0 <= sg && sg < k.pit_box {
                    let n = max(nt as f64, 1.0);
                    let mut bx = if k.pit_end.is_finite() && k.pit_end - k.pit_box > 30.0 { k.pit_box + 10.0 + (k.pit_end - k.pit_box - 20.0) * (i as f64 - 1.0) / max(n - 1.0, 1.0) } else { k.pit_box + 10.0 };
                    if let Some(stl) = pf.stall(i as i64) { bx = stl.0; }
                    o.rep = (rep::RPIT, bx);
                }
            }
            return o;
        }
        rep::STALL => { if clock >= t { o.rep = (rep::PITOUT, clock); } o.cmd = (0.0, 1.0, 0.0); return o; }
        rep::SERVICE => { if clock >= t { o.rep = (rep::PITOUT, clock); o.serviced = true; } o.cmd = (0.0, 1.0, 0.0); return o; }
        _ => {}
    }
    let pp = pit.0.expect("a pit drive without the pit frame's answers");
    let inlane = k.pit_box - 20.0 <= sg && sg <= k.pit_end + 30.0;
    if kind == rep::PITOUT {
        if !inlane && pp.close {
            o.rep = (0, 0.0); o.rejoin = true;
            o.draw = if !k.is_race && k.prac_runs { Draw::PracticeLaps } else { Draw::BackInRace };
            return o;
        }
        if clock - t > 90.0 { o.rep = (0, 0.0); return o; }
    }
    let pw = pit.1.expect("a pit drive without its aim point");
    let st2 = pit_steer(pw.wx, pw.wz, p.x, p.z, p.th, p.v, p.yaw);
    let (rem, vt);
    if kind == rep::DTPIT {
        rem = f64::INFINITY; vt = min(pp.lsp, 16.0);
        if k.pit_end.is_finite() && { let m = jmod(sg - k.pit_end, k.pit_lap); 5.0 < m && m < 200.0 } { o.serve = true; o.rep = (rep::PITOUT, clock); }
    }
    else if kind == rep::RPIT { rem = jmod(t - sg + k.pit_lap / 2.0, k.pit_lap) - k.pit_lap / 2.0; vt = min(min(pp.lsp, 16.0), (2.0 * 2.5 * max(rem - 1.5, 0.0)).sqrt()); }
    else { rem = f64::INFINITY; let v0 = if inlane { 16.0 } else { 30.0 }; vt = if pw.pulling { 3.0 } else { v0 }; }
    let mut thr = if p.v < vt { clamp((vt - p.v) * 0.3, 0.0, if kind == rep::PITOUT { 0.8 } else { 0.5 }) } else { 0.0 };
    let mut brk = if p.v > vt + 0.5 { clamp((p.v - vt) * 0.4, 0.0, 1.0) } else { 0.0 };
    if kind == rep::RPIT && (rem < 1.5 || (rem < 6.0 && p.v < 0.5)) {
        thr = 0.0; brk = 1.0;
        if p.v < 0.3 {
            if pstop { o.draw = Draw::PracticePause; }
            else { o.rep = (rep::SERVICE, clock + k.service_s); }
        }
    }
    o.cmd = (thr, brk, st2); o
}

pub fn repair_drive(k: &PitK, kind: u8, t: f64, clock: f64, pstop: bool, p: Pc, pit: (Option<PitP>, Option<PitW>), thr: f64, brk: f64, st: f64) -> ((f64, f64, f64), Draw) {
    let o = repair_step(k, kind, t, clock, pstop, p, pit, (thr, brk, st), None, 1, 1);
    (o.cmd, o.draw)
}

pub fn spin_recover(k: &PitK, ph: (u8, f64, f64), herr_in: (f64, f64), lane: f64, v: f64, clock: f64) -> (bool, (f64, f64, f64), (u8, f64, f64)) {
    let (th, rth) = herr_in;
    let herr = atan2(sin(th - rth), cos(th - rth));
    let mut ph = ph;
    if ph.0 == 0 {
        if !(herr.abs() > k.spin_in) { return (false, (0.0, 0.0, 0.0), ph); }
        let mut sg = if herr.abs() < 150.0 * (std::f64::consts::PI / 180.0) { -crate::jsign(herr) } else if lane < 0.0 { -1.0 } else { 1.0 };
        if sg == 0.0 { sg = 1.0; }
        ph = (if v > 1.5 { 1 } else { 2 }, sg, clock);
    }
    if ph.0 == 1 {
        if v < 1.5 { ph.0 = 2; }
        return (true, (0.0, 1.0, 0.0), ph);
    }
    if herr.abs() < k.spin_out { return (false, (0.0, 0.0, 0.0), (0, 0.0, 0.0)); }
    (true, (if v < 3.0 { 0.35 } else { 0.0 }, if v > 5.0 { 0.4 } else { 0.0 }, ph.1), ph)
}

impl PitK {
    pub fn clone_for_test(&self) -> PitK { self.clone() } }
