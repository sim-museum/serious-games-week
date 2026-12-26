// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::plan::AiCar;
use crate::branches::{PitP, PitW};
use crate::racecraft::{Flags, Pass, Phys, SideMem, State};
use crate::rng::{Mt, Xoshiro};
use racer_sim::trace::Frame;
use std::collections::HashMap;

pub struct Index { pub m: HashMap<String, usize> }
impl Index {
    pub fn new(f: &Frame) -> Index { Index { m: f.names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect() } }
}

#[derive(Clone, Copy, Debug)]
pub struct Expected { pub thr: f64, pub brk: f64, pub st: f64, pub vt: f64, pub tls: f64, pub tlane: f64, pub oos: bool }

pub struct Rd<'a> { pub ix: &'a Index, pub v: &'a [f64] }
impl Rd<'_> {
    pub fn g(&self, n: &str) -> f64 { self.v[*self.ix.m.get(n).unwrap_or_else(|| panic!("no value {n}"))] }
    pub fn has(&self, n: &str) -> bool { self.ix.m.contains_key(n) }
    pub fn b(&self, n: &str) -> bool { self.g(n) != 0.0 }
    fn xo(&self, p: &str) -> Xoshiro {
        let mut s = [0u64; 4];
        for (w, sw) in s.iter_mut().enumerate() { *sw = ((self.g(&format!("{p}_{}", 2 * w + 1)) as u64) << 32) | self.g(&format!("{p}_{}", 2 * w + 2)) as u64; }
        Xoshiro { s }
    }
    fn tuple(&self, p: &str) -> Vec<f64> { (1..).map_while(|k| { let n = format!("{p}_{k}"); self.has(&n).then(|| self.g(&n)) }).collect() }
}

pub struct DecFrame { pub tape2: Vec<f64>, pub st: State, pub vend: Vec<f64>, pub exp: Vec<Option<Expected>> }

pub fn read(f: &Frame, ix: &Index, mt: &Mt) -> Option<DecFrame> {
    let r = Rd { ix, v: &f.vals };
    if !r.has("dec.clock") { return None; }
    let n = r.g("dec.n") as usize;
    let mut slp = HashMap::new();
    if r.b("dec.slp_has") { slp.insert(0, (r.g("dec.slp_t"), r.g("dec.slp_l"), r.g("dec.slp_r"))); }
    let envf = r.tuple("dec.env"); let env = envf.chunks(2).map(|c| (c[0], c[1])).collect();
    let (mut cars, mut ph, mut flags) = (vec![], vec![], vec![]);
    let (mut tls, mut latv, mut lprev, mut ps, mut sm, mut mnext, mut spell) = (vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
    let (mut launch, mut mist) = (HashMap::new(), HashMap::new());
    let (mut tls_n, mut latv_n, mut lprev_n, mut ps_n, mut sm_n, mut mn_n, mut sp_n) = (0, 0, 0, 0, 0, 0, 0);
    for i in 1..=n {
        let p = format!("decc{i}."); let g = |s: &str| r.g(&format!("{p}{s}")); let go = |s: &str, d: f64| { let n = format!("{p}{s}"); if r.has(&n) { r.g(&n) } else { d } };
        cars.push(AiCar { s: g("s"), v: g("v"), lap: g("lap") as i64, lane: g("lane"), tlane: g("tlane"), spin: 0.0, follow: g("follow"), pace: g("pace"), mishap: g("mishap"), vlane: 0.0 });
        ph.push(Phys { x: g("x"), z: g("z"), th: g("th"), v: g("pv"), yaw: g("yaw"), tu: g("tu"), tv: g("tv"), wf: g("wf"), wrl: g("wrl"), wrr: g("wrr") });
        flags.push(Flags { gone: g("gone") != 0.0, out: g("out") != 0.0, rec: g("rec") != 0.0, cool: g("cool") != 0.0, repair: g("repair") != 0.0,
            inpit: g("inpit") != 0.0, dsq: g("dsq") != 0.0, onroad: g("onroad") != 0.0,
            rep: (go("rep_k", 0.0) as u8, go("rep_t", 0.0)), cool_st: (go("cool_k", 0.0) as u8, go("cool_t", 0.0)), out_t: go("out_t", f64::NAN),
            spin: (go("spin_k", 0.0) as u8, go("spin_sg", 0.0), go("spin_t", 0.0)), cool_t0: go("cool_t0", f64::NEG_INFINITY), pstop: go("pstop", 0.0) != 0.0,
            bfp: r.has(&format!("decq{i}.bfp")) && r.b(&format!("decq{i}.bfp")), dsqn: if r.has(&format!("decq{i}.dsqn")) { r.b(&format!("decq{i}.dsqn")) } else { g("dsq") != 0.0 },
            pitp: r.has(&format!("decp{i}.sg")).then(|| PitP { sg: r.g(&format!("decp{i}.sg")), close: r.b(&format!("decp{i}.close")), lsp: r.g(&format!("decp{i}.lsp")) }),
            pitw: r.has(&format!("decw{i}.wx")).then(|| PitW { wx: r.g(&format!("decw{i}.wx")), wz: r.g(&format!("decw{i}.wz")), pulling: r.b(&format!("decw{i}.pulling")) }) });
        if g("tls_has") != 0.0 { tls_n = i; } tls.push(g("tls"));
        if g("latv_has") != 0.0 { latv_n = i; } latv.push(g("latv"));
        if g("lprev_has") != 0.0 { lprev_n = i; } lprev.push(g("lprev"));
        if g("ps_has") != 0.0 { ps_n = i; }
        ps.push(Pass { held: g("ps_held"), side: g("ps_side") as i64, passee: g("ps_passee") as i64, until: g("ps_until"), ds0: g("ps_ds0"), entry: g("ps_entry") != 0.0 });
        if g("sm_has") != 0.0 { sm_n = i; }
        sm.push(SideMem { lo: (g("sm_lo_1"), g("sm_lo_2")), hi: (g("sm_hi_1"), g("sm_hi_2")) });
        let l = g("launch"); if l >= 0.0 { launch.insert(i, l != 0.0); }
        if g("sl_has") != 0.0 { slp.insert(i as i64, (g("sl_t"), g("sl_l"), g("sl_r"))); }
        if g("mnext_has") != 0.0 { mn_n = i; } mnext.push(g("mnext"));
        if g("mist_has") != 0.0 { mist.insert(i, (g("mist_a"), g("mist_b"))); }
        if g("spell_has") != 0.0 { sp_n = i; } spell.push((g("spell_until") as i64, g("spell_rolled") as i64));
    }
    tls.truncate(tls_n); latv.truncate(latv_n); lprev.truncate(lprev_n); ps.truncate(ps_n); sm.truncate(sm_n); mnext.truncate(mn_n); spell.truncate(sp_n);
    let st = State { clock: r.g("dec.clock"), ddt: r.g("dec.ddt"), ppr: (r.g("dec.ppr_s"), r.g("dec.ppr_l")), pv: r.g("dec.pv"),
        rng1: r.xo("decx1"), rng2: mt.clone(),
        slp, env, dec: r.tuple("decd"), vprev: r.tuple("decvp"), cars, ph, flags, tls, latv, lprev, ps, sm, launch, mnext, mist, spell, bk: Default::default(), own_pit: false, others: Vec::new() };
    let vend = r.tuple("decv");
    let exp = (1..=n).map(|i| { let p = format!("decq{i}.");
        r.has(&format!("{p}thr")).then(|| { let g = |s: &str| r.g(&format!("{p}{s}"));
            Expected { thr: g("thr"), brk: g("brk"), st: g("st"), vt: g("vt"), tls: g("tls"), tlane: g("tlane"), oos: g("oos") != 0.0 } }) }).collect();
    Some(DecFrame { tape2: r.tuple("dec.tape2"), st, vend, exp })
}
