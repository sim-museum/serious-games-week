// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::branches::{cool, rep, PitP, PitW, Pc};
use crate::pitframe::PitFrame;
use crate::racecraft::{Rc, State};
use crate::{atan2, clamp, cos, jmod, min, sin};

pub fn own_cool(pf: &PitFrame, hint: &mut i64, pc: &Pc, cs: (u8, f64), _i: usize, stall_i: usize) -> (Option<PitP>, Option<PitW>) {
    let (sg, _, h) = pf.tlocate(pc.x, pc.z, *hint); *hint = h;
    if cs.0 == cool::COOL { return (Some(PitP { sg, close: false, lsp: f64::NAN }), None); }
    let la = clamp(5.0 + 0.4 * pc.v, 5.0, 18.0);
    let rem = jmod(cs.1 - sg + pf.tlap / 2.0, pf.tlap) - pf.tlap / 2.0 - la;
    let w = pf.tworld(sg + la, pf.target_dlat(sg + la, stall_i as i64, rem));
    (Some(PitP { sg, close: false, lsp: pf.pit_lspeed(sg) }), Some(PitW { wx: w.0, wz: w.1, pulling: false }))
}

pub fn own_rep(pf: &PitFrame, hint: &mut i64, pc: &Pc, rs: (u8, f64), i: usize) -> (Option<PitP>, Option<PitW>) {
    let (sg, _, h) = pf.tlocate(pc.x, pc.z, *hint); *hint = h;
    let p = PitP { sg, close: pf.close(sg), lsp: pf.pit_lspeed(sg) };
    if !matches!(rs.0, rep::DTPIT | rep::RPIT | rep::PITOUT) { return (Some(p), None); }
    let mut la = clamp(5.0 + 0.4 * pc.v, 5.0, 18.0);
    let mut pulling = false;
    if rs.0 == rep::PITOUT && pf.pit_box - 20.0 <= sg && sg <= pf.pit_end + 30.0 {
        let (_, dlc, _) = pf.tlocate(pc.x, pc.z, *hint);
        pulling = (dlc - pf.clear_dlat(sg + 4.0)).abs() > 0.6;
        if pulling { la = 4.0; }
    }
    let dl = match rs.0 {
        rep::RPIT => pf.target_dlat(sg + la, i as i64, jmod(rs.1 - sg + pf.tlap / 2.0, pf.tlap) - pf.tlap / 2.0 - la),
        rep::PITOUT => pf.clear_dlat(sg + la),
        _ => pf.pit_dlat(sg + la),
    };
    let w = pf.tworld(sg + la, dl);
    (Some(p), Some(PitW { wx: w.0, wz: w.1, pulling }))
}

pub fn latv_push(rc: &Rc, st: &mut State, k: i64, t: f64, lat: f64) {
    match st.slp.get(&k).copied() {
        Some(p) if 0.0 < t - p.0 && t - p.0 <= 1.0 => {
            let dt = t - p.0; let r = clamp((lat - p.1) / dt, -8.0, 8.0);
            st.slp.insert(k, (t, lat, p.2 + min(dt / 0.25, 1.0) * (r - p.2)));
        }
        _ => { st.slp.insert(k, (t, lat, 0.0)); }
    }
    if k == 0 && rc.k.slowenv_on {
        let h = &mut st.env;
        if !h.is_empty() && !(0.0 <= t - h[h.len() - 1].0 && t - h[h.len() - 1].0 <= 1.0) { h.clear(); }
        if h.is_empty() || t - h[h.len() - 1].0 >= 0.1 { h.push((t, lat)); }
        while !h.is_empty() && t - h[0].0 > rc.k.slowenv_t + 0.2 { h.remove(0); }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Notes { pub crossings: u32, pub cool_starts: u32, pub in_laps: u32, pub rec_set: u32, pub rec_clear: u32, pub retired: u32, pub limps: u32 }

pub fn pre_step(rc: &Rc, st: &mut State) -> Notes {
    let mut nt = Notes::default();
    let k = &rc.pk; let total = rc.line.total; let n = st.ph.len();
    while st.bk.prev_s.len() < n { st.bk.prev_s.push(f64::NAN); }
    for i in 1..=n {
        if !st.bk.hit.get(i - 1).copied().unwrap_or(false) { continue; }
        let f = st.flags[i - 1];
        if k.repair_on && k.is_race && f.out_t.is_nan() && !f.gone && f.rep.0 == 0 && f.cool_st.0 == 0 && rc.pitt && k.pit_in.is_finite()
            && st.bk.abs.get(i - 1).copied().unwrap_or(0.0) >= k.limp_ms * k.limp_ms {
            st.flags[i - 1].rep = (rep::LIMP, st.clock); st.flags[i - 1].refresh(); nt.limps += 1;
        }
    }
    for i in 1..=n {
        if st.flags[i - 1].gone { continue; }
        let prevs = st.bk.prev_s[i - 1]; let s = st.cars[i - 1].s; let lat = st.cars[i - 1].lane;
        if prevs > total * 0.7 && s < total * 0.3 {
            st.cars[i - 1].lap += 1; nt.crossings += 1;
            let f = st.flags[i - 1];
            if !k.is_race && st.bk.prun.contains_key(&i) && f.rep.0 == 0 && f.out_t.is_nan() {
                let e = st.bk.prun.get_mut(&i).unwrap(); *e -= 1;
                if *e <= 0 && rc.pitt && k.pit_in.is_finite() {
                    st.bk.prun.remove(&i); st.flags[i - 1].pstop = true; st.flags[i - 1].rep = (rep::PPIT, st.clock); nt.in_laps += 1;
                }
            }
            if k.pit_on && k.is_race && (st.bk.player_laps >= k.race_laps || st.cars.iter().any(|a| a.lap >= k.race_laps)) {
                let f = &mut st.flags[i - 1];
                if f.cool_st.0 == 0 { f.cool_st = (cool::COOL, st.cars[i - 1].lap as f64); f.cool_t0 = st.clock; nt.cool_starts += 1; }
                else if f.cool_st.0 == cool::COOL && !rc.pitt { f.cool_st = (cool::STOP, 0.0); }
            }
            st.flags[i - 1].refresh();
        }
        if k.nosnap && !st.flags[i - 1].inpit {
            let f = st.flags[i - 1]; let ph = st.ph[i - 1];
            let prog = st.cars[i - 1].lap as f64 * total + s;
            let mut pt = st.bk.progt.get(&i).copied().unwrap_or((st.clock, prog));
            if prog > pt.1 + 10.0 { pt = (st.clock, prog); }
            st.bk.progt.insert(i, pt);
            let upset = st.bk.upset.get(i - 1).copied().unwrap_or(false);
            if !f.out_t.is_nan() {  }
            else if upset && k.nosnap_upset {
                st.flags[i - 1].out_t = st.clock; st.flags[i - 1].rec = false; nt.retired += 1; st.flags[i - 1].refresh();
            }
            else {
                let rth = rc.line.pose_at(s, 0.0).3;
                let d = atan2(sin(ph.th - rth), cos(ph.th - rth));
                let spun = d.abs() > k.spin_lim || upset;
                if (lat.abs() > 9.0 || spun) && !f.rec {
                    st.flags[i - 1].rec = true; nt.rec_set += 1;
                    while st.tls.len() < i { st.tls.push(f64::NAN); }
                    st.tls[i - 1] = lat - rc.line.racelane(s);
                } else if f.rec && !spun && ph.v > 10.0 && (lat - rc.line.racelane(s)).abs() < 2.0 {
                    st.flags[i - 1].rec = false; nt.rec_clear += 1;
                }
                let f = st.flags[i - 1];
                if st.clock - pt.0 > k.retire_s && f.cool_st.0 == 0 && f.rep.0 == 0 {
                    st.flags[i - 1].out_t = st.clock; st.flags[i - 1].rec = false; nt.retired += 1;
                }
                st.flags[i - 1].refresh();
            }
        }
    }
    nt
}
