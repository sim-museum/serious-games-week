// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ground::Ground;

pub type V3 = [f64; 3];
pub type M3 = [[f64; 3]; 3];
const G: f64 = 9.80665;

#[inline] fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
#[inline] fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
#[inline] fn mul(s: f64, a: V3) -> V3 { [s * a[0], s * a[1], s * a[2]] }
#[inline] fn dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
#[inline] fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
#[inline] fn norm(a: V3) -> f64 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
#[inline] fn normalize(a: V3) -> V3 { mul(1.0 / norm(a), a) }
#[inline] pub fn mv(r: &M3, v: V3) -> V3 {
    [r[0][0] * v[0] + r[1][0] * v[1] + r[2][0] * v[2], r[0][1] * v[0] + r[1][1] * v[1] + r[2][1] * v[2], r[0][2] * v[0] + r[1][2] * v[1] + r[2][2] * v[2]]
}
#[inline] pub fn mtv(r: &M3, v: V3) -> V3 { [dot(r[0], v), dot(r[1], v), dot(r[2], v)] }
fn mm(a: &M3, b: &M3) -> M3 { let mut o = [[0.0; 3]; 3]; for c in 0..3 { o[c] = mv(a, b[c]); } o }
pub const IDENT: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[derive(Clone, Debug)]
pub struct Geometry {
    pub m: f64, pub i: V3, pub hcg: f64,
    pub wheel_x: [f64; 4], pub wheel_z: [f64; 4], pub wheel_r: [f64; 4], pub wheel_w: f64, pub iw: f64,
    pub hull: Vec<V3>,
    pub k_tyre: f64, pub c_tyre: f64, pub k_hull: f64, pub c_hull: f64, pub k_wall: f64, pub c_wall: f64,
    pub k_hedge: f64, pub c_hedge: f64, pub mu_hedge: f64,
    pub mu_tyre: f64, pub mu_hull: f64, pub mu_wall: f64, pub v_reg: f64, pub fcap: f64, pub crr: f64, pub bearing: f64,
    pub tbrake: [f64; 4], pub cda: f64, pub hz: f64,
}
impl Geometry {
    pub fn new(m: f64) -> Geometry {
        Geometry {
            m, i: [120.0, 890.0, 850.0], hcg: 0.30,
            wheel_x: [1.314, 1.314, -1.096, -1.096], wheel_z: [-0.75, 0.75, -0.75, 0.75], wheel_r: [0.30, 0.30, 0.334, 0.334], wheel_w: 0.12, iw: 1.0,
            hull: vec![
                [2.05, -0.14, 0.00], [1.55, -0.20, -0.24], [1.55, -0.20, 0.24], [0.80, -0.22, -0.33], [0.80, -0.22, 0.33],
                [-0.30, -0.22, -0.36], [-0.30, -0.22, 0.36], [-1.20, -0.18, -0.34], [-1.20, -0.18, 0.34], [-1.78, -0.08, 0.00],
                [-1.70, 0.05, -0.26], [-1.70, 0.05, 0.26], [0.40, 0.22, -0.30], [0.40, 0.22, 0.30], [-0.20, 0.33, -0.33], [-0.20, 0.33, 0.33],
                [-0.15, 0.62, 0.00], [-0.38, 0.74, 0.00], [-1.00, 0.30, -0.30], [-1.00, 0.30, 0.30],
            ],
            k_tyre: 40.0e3, c_tyre: 3.0e3, k_hull: 300.0e3, c_hull: 8.0e3, k_wall: 2.0e6, c_wall: 2.0e4, k_hedge: 6.0e4, c_hedge: 1.5e4, mu_hedge: 1.2,
            mu_tyre: 1.1, mu_hull: 0.6, mu_wall: 0.5, v_reg: 0.3, fcap: 1.2e5, crr: 0.02, bearing: 0.5,
            tbrake: [865.0, 865.0, 613.0, 613.0], cda: 0.8, hz: 1200.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Plane { pub x0: f64, pub z0: f64, pub h0: f64, pub gx: f64, pub gz: f64 }
impl Plane {
    pub fn flat(h0: f64) -> Plane { Plane { x0: 0.0, z0: 0.0, h0, gx: 0.0, gz: 0.0 } }
    pub fn normal(&self) -> V3 { normalize([-self.gx, 1.0, -self.gz]) }
    pub fn y(&self, x: f64, z: f64) -> f64 { self.h0 + self.gx * (x - self.x0) + self.gz * (z - self.z0) }
}
pub fn fit_plane(h: &mut dyn FnMut(f64, f64) -> f64, x: f64, z: f64, d: f64) -> Plane {
    let y0 = h(x, z); let yx = h(x + d, z) - h(x - d, z); let yz = h(x, z + d) - h(x, z - d);
    Plane { x0: x, z0: z, h0: y0, gx: yx / (2.0 * d), gz: yz / (2.0 * d) }
}

#[derive(Clone, Copy, Debug)]
pub struct WallPlane { pub p0: V3, pub n: V3, pub soft: bool }

pub struct Terrain<'a> { pub h: &'a dyn Fn(f64, f64, f64) -> f64, pub plane: Plane }
pub enum GroundRef<'a> { Plane(Plane), Terrain(Terrain<'a>) }
impl GroundRef<'_> {
    fn plane(&self) -> Plane { match self { GroundRef::Plane(p) => *p, GroundRef::Terrain(t) => t.plane } }
    fn depth(&self, pw: V3, nrm: V3) -> f64 {
        match self {
            GroundRef::Plane(p) => (p.y(pw[0], pw[2]) - pw[1]) * nrm[1],
            GroundRef::Terrain(t) => {
                let yp = t.plane.y(pw[0], pw[2]);
                if pw[1] - yp > 1.5 { return -1.0; }
                let y = (t.h)(pw[0], pw[2], pw[1] + 0.5);
                (if y.is_finite() { y - pw[1] } else { yp - pw[1] }) * nrm[1]
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Body {
    pub g: Geometry, pub p: V3, pub v: V3, pub r: M3, pub w: V3,
    pub spin: [f64; 4], pub angle: [f64; 4], pub on: [bool; 4], pub dmu: [f64; 4],
    pub still: f64, pub rest: bool, pub t: f64, pub contacts: i64, pub peak_h: f64, pub brake: f64,
    pub wall_peak: f64, pub wall_n: V3, pub gnd_v: [f64; 4], pub inv_f: [f64; 4],
    pub stopped_nonfinite: bool,
}
impl Body {
    pub fn new(g: Geometry) -> Body {
        let hcg = g.hcg;
        Body { g, p: [0.0, hcg, 0.0], v: [0.0; 3], r: IDENT, w: [0.0; 3], spin: [0.0; 4], angle: [0.0; 4], on: [true; 4], dmu: [1.0; 4],
               still: 0.0, rest: false, t: 0.0, contacts: 0, peak_h: 0.0, brake: 0.0, wall_peak: 0.0, wall_n: [0.0; 3], gnd_v: [0.0; 4], inv_f: [0.0; 4], stopped_nonfinite: false }
    }
}

fn roty(a: f64) -> M3 { let (c, s) = (a.cos(), a.sin()); [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]] }
fn rotz(a: f64) -> M3 { let (c, s) = (a.cos(), a.sin()); [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]] }
fn rotx(a: f64) -> M3 { let (c, s) = (a.cos(), a.sin()); [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]] }
fn skew(w: V3) -> M3 { [[0.0, w[2], -w[1]], [-w[2], 0.0, w[0]], [w[1], -w[0], 0.0]] }
fn orthonormalize(r: &M3) -> M3 {
    let x = normalize(r[0]); let d = dot(r[1], x); let y = normalize(sub(r[1], mul(d, x))); let z = cross(x, y);
    [x, y, z]
}

#[allow(clippy::too_many_arguments)]
pub fn start(b: &mut Body, x: f64, z: f64, ground_y: f64, theta: f64, pitch: f64, roll: f64, v: V3, w_body: V3, spin: Option<[f64; 4]>, on: [bool; 4], dmu: [f64; 4]) {
    b.r = mm(&mm(&roty(theta), &rotz(pitch)), &rotx(roll));
    b.p = add([x, ground_y, -z], mv(&b.r, [0.0, b.g.hcg, 0.0]));
    b.v = v; b.w = w_body;
    for i in 0..4 {
        b.on[i] = on[i]; b.dmu[i] = dmu[i]; b.angle[i] = 0.0;
        b.spin[i] = match spin { None => dot(v, b.r[0]) / b.g.wheel_r[i], Some(s) => s[i] };
    }
    b.still = 0.0; b.rest = false; b.t = 0.0; b.contacts = 0; b.peak_h = 0.0;
}

pub fn attitude(b: &Body) -> (f64, f64, f64) {
    let f = b.r[0]; let u = b.r[1]; let r = b.r[2];
    ((-f[2]).atan2(f[0]), f[1].clamp(-1.0, 1.0).asin(), (-r[1]).atan2(u[1]))
}

pub fn kick(b: &mut Body, dv: V3, dyaw: f64) {
    b.v = add(b.v, dv); b.w = add(b.w, mtv(&b.r, [0.0, dyaw, 0.0]));
    b.rest = false; b.still = 0.0;
}

pub fn ground_tears(b: &Body, vtear: f64, finv: f64) -> Vec<usize> { (0..4).filter(|&i| b.on[i] && (b.gnd_v[i] > vtear || b.inv_f[i] > finv)).collect() }

fn contact(b: &Body, r: V3, delta: f64, nrm: V3, k: f64, c: f64, mu: f64) -> V3 {
    let vp = add(b.v, cross(mv(&b.r, b.w), r));
    let vn = dot(vp, nrm);
    let fnn = (k * delta - c * vn).clamp(0.0, b.g.fcap);
    let vt = sub(vp, mul(vn, nrm)); let s = norm(vt);
    add(mul(fnn, nrm), if s > 1e-9 { mul(-mu * fnn * (s / b.g.v_reg).tanh() / s, vt) } else { [0.0; 3] })
}

fn depenetrate(b: &mut Body, walls: &[WallPlane]) {
    for w in walls {
        if w.soft { continue; }
        let mut delta = 0.0f64;
        for q in &b.g.hull { delta = delta.max(dot(sub(w.p0, add(b.p, mv(&b.r, *q))), w.n)); }
        for i in 0..4 {
            if !b.on[i] { continue; }
            let hub = mv(&b.r, [b.g.wheel_x[i], b.g.wheel_r[i] - b.g.hcg, b.g.wheel_z[i]]);
            delta = delta.max(dot(sub(w.p0, add(b.p, hub)), w.n) + b.g.wheel_r[i]);
        }
        if delta > 0.05 {
            b.p = add(b.p, mul(delta - 0.02, w.n));
            let vn = dot(b.v, w.n); if vn < 0.0 { b.v = sub(b.v, mul(vn, w.n)); }
        }
    }
}

pub fn touching(b: &Body, ground: &GroundRef) -> (usize, usize) {
    let nrm = ground.plane().normal();
    let nh = b.g.hull.iter().filter(|q| ground.depth(add(b.p, mv(&b.r, **q)), nrm) > 0.0).count();
    let a = b.r[2]; let mut nt = 0;
    for i in 0..4 {
        if !b.on[i] { continue; }
        let rh = mv(&b.r, [b.g.wheel_x[i], b.g.wheel_r[i] - b.g.hcg, b.g.wheel_z[i]]);
        let nd = sub(nrm, mul(dot(nrm, a), a)); let ndn = norm(nd);
        let rc0 = if ndn > 1e-6 { mul(b.g.wheel_r[i], mul(1.0 / ndn, nd)) } else { [0.0; 3] };
        let rc = sub(sub(rh, rc0), mul(b.g.wheel_w * crate::jsign(dot(nrm, a)), a));
        if ground.depth(add(b.p, rc), nrm) > -0.01 { nt += 1; }
    }
    (nt, nh)
}

pub fn step(b: &mut Body, dt: f64, ground: &GroundRef, walls: &[WallPlane]) {
    if b.rest { return; }
    b.wall_peak = 0.0; b.gnd_v = [0.0; 4]; b.inv_f = [0.0; 4];
    depenetrate(b, walls);
    let n = ((dt * b.g.hz).ceil() as i64).max(1); let h = dt / n as f64;
    for _ in 0..n {
        let st = (b.p, b.v, b.w, b.r);
        substep(b, h, ground, walls);
        let fin = b.p.iter().chain(b.v.iter()).chain(b.w.iter()).chain(b.r.iter().flatten()).chain(b.spin.iter()).all(|x| x.is_finite());
        if !fin {
            b.p = st.0; b.v = [0.0; 3]; b.w = [0.0; 3]; b.r = st.3; b.spin = [0.0; 4]; b.rest = true; b.stopped_nonfinite = true;
            return;
        }
    }
    b.t += dt;
    let plane = ground.plane();
    b.peak_h = b.peak_h.max(b.p[1] - plane.y(b.p[0], b.p[2]));
    if norm(b.v) < 0.2 && norm(b.w) < 0.2 && b.contacts >= 3 {
        b.still += dt;
        if b.still >= 0.6 { b.rest = true; b.v = [0.0; 3]; b.w = [0.0; 3]; b.spin = [0.0; 4]; }
    } else { b.still = 0.0; }
}

fn substep(b: &mut Body, h: f64, ground: &GroundRef, walls: &[WallPlane]) {
    let g = b.g.clone();
    let nrm = ground.plane().normal();
    let mut f: V3 = [0.0, -g.m * G, 0.0];
    let mut tau: V3 = [0.0; 3];
    let mut contacts = 0i64;
    let sp = norm(b.v);
    if sp > 0.0 { f = sub(f, mul(0.5 * 1.2 * g.cda * sp, b.v)); }
    for q in &g.hull {
        let r = mv(&b.r, *q);
        let d = ground.depth(add(b.p, r), nrm);
        if !(d > 0.0) { continue; }
        let fc = contact(b, r, d, nrm, g.k_hull, g.c_hull, g.mu_hull);
        f = add(f, fc); tau = add(tau, cross(r, fc)); contacts += 1;
    }
    let a = b.r[2];
    let s_hat = [-a[0], -a[1], -a[2]];
    for i in 0..4 {
        let rr = g.wheel_r[i];
        let rh = mv(&b.r, [g.wheel_x[i], rr - g.hcg, g.wheel_z[i]]);
        if !b.on[i] {
            let r = sub(rh, mul(0.12, b.r[1]));
            let d = ground.depth(add(b.p, r), nrm);
            if !(d > 0.0) { continue; }
            let fc = contact(b, r, d, nrm, g.k_hull, g.c_hull, g.mu_hull);
            f = add(f, fc); tau = add(tau, cross(r, fc)); contacts += 1;
            continue;
        }
        let nd = sub(nrm, mul(dot(nrm, a), a)); let ndn = norm(nd);
        let rc0 = if ndn > 1e-6 { mul(rr, mul(1.0 / ndn, nd)) } else { [0.0; 3] };
        let rc = sub(sub(rh, rc0), mul(g.wheel_w * crate::jsign(dot(nrm, a)), a));
        let d = ground.depth(add(b.p, rc), nrm);
        if !(d > 0.0) { continue; }
        let mu = g.mu_tyre * b.dmu[i];
        let vp = add(b.v, cross(mv(&b.r, b.w), rc));
        let vn = dot(vp, nrm);
        let fnn = (g.k_tyre * d - g.c_tyre * vn).clamp(0.0, g.fcap);
        b.gnd_v[i] = b.gnd_v[i].max(-vn);
        if dot(b.r[1], nrm) < -0.1 { b.inv_f[i] = b.inv_f[i].max(fnn); }
        let vt = sub(vp, mul(vn, nrm));
        let rho = cross(nrm, a); let rhon = norm(rho);
        let ft;
        if rhon > 0.3 {
            let rho = mul(1.0 / rhon, rho);
            let vrho = dot(vt, rho); let vl = sub(vt, mul(vrho, rho)); let sl = norm(vl);
            let c1 = -mu * fnn * ((vrho - b.spin[i] * rr) / g.v_reg).tanh() - g.crr * fnn * (vrho / 0.1).tanh();
            let c2 = if sl > 1e-9 { mul(-mu * fnn * (sl / g.v_reg).tanh() / sl, vl) } else { [0.0; 3] };
            let mut t = add(mul(c1, rho), c2);
            let n = norm(t); if n > mu * fnn { t = mul(mu * fnn / n, t); }
            ft = t;
        } else {
            let s = norm(vt);
            ft = if s > 1e-9 { mul(-g.mu_hull * fnn * (s / g.v_reg).tanh() / s, vt) } else { [0.0; 3] };
        }
        let fc = add(mul(fnn, nrm), ft);
        let tspin = dot(cross(sub(rc, rh), fc), s_hat);
        let tbrg = g.bearing * b.spin[i] + b.brake * g.tbrake[i] * (b.spin[i] / 0.5).tanh();
        b.spin[i] += h * (tspin - tbrg) / g.iw;
        f = add(f, fc); tau = sub(add(tau, cross(rc, fc)), mul(tspin - tbrg, s_hat));
        contacts += 1;
    }
    for w in walls {
        let (k, c, mu) = if w.soft { (g.k_hedge, g.c_hedge, g.mu_hedge) } else { (g.k_wall, g.c_wall, g.mu_wall) };
        let mut wsum = 0.0;
        for q in &g.hull {
            let r = mv(&b.r, *q);
            let d = dot(sub(w.p0, add(b.p, r)), w.n);
            if !(d > 0.0) { continue; }
            let fc = contact(b, r, d, w.n, k, c, mu);
            f = add(f, fc); tau = add(tau, cross(r, fc)); wsum += dot(fc, w.n);
        }
        for i in 0..4 {
            if !b.on[i] { continue; }
            let rh = mv(&b.r, [g.wheel_x[i], g.wheel_r[i] - g.hcg, g.wheel_z[i]]);
            let d = dot(sub(w.p0, add(b.p, rh)), w.n) + g.wheel_r[i];
            if !(d > 0.0) { continue; }
            let r = sub(rh, mul(g.wheel_r[i], w.n));
            let fc = contact(b, r, d, w.n, k, c, mu);
            f = add(f, fc); tau = add(tau, cross(r, fc)); wsum += dot(fc, w.n);
        }
        if !w.soft && wsum > b.wall_peak { b.wall_peak = wsum; b.wall_n = w.n; }
    }
    for i in 0..4 { let x = b.angle[i] + h * b.spin[i]; let r = x % (2.0 * std::f64::consts::PI); b.angle[i] = if r < 0.0 { r + 2.0 * std::f64::consts::PI } else { r }; }
    b.v = add(b.v, mul(h / g.m, f));
    let tb = mtv(&b.r, tau);
    let w1 = [b.w[0] + h * (tb[0] / g.i[0]), b.w[1] + h * (tb[1] / g.i[1]), b.w[2] + h * (tb[2] / g.i[2])];
    let iw1 = [g.i[0] * w1[0], g.i[1] * w1[1], g.i[2] * w1[2]];
    let cr = cross(w1, iw1);
    let w2 = [w1[0] - h * (cr[0] / g.i[0]), w1[1] - h * (cr[1] / g.i[1]), w1[2] - h * (cr[2] / g.i[2])];
    let e1 = dot(w1, [g.i[0] * w1[0], g.i[1] * w1[1], g.i[2] * w1[2]]);
    let e2 = dot(w2, [g.i[0] * w2[0], g.i[1] * w2[1], g.i[2] * w2[2]]);
    b.w = if e2 > 1e-12 { mul((e1 / e2).sqrt(), w2) } else { w2 };
    b.p = add(b.p, mul(h, b.v));
    let rs = mm(&b.r, &skew(b.w));
    let mut rn = [[0.0; 3]; 3];
    for c in 0..3 { for r in 0..3 { rn[c][r] = b.r[c][r] + h * rs[c][r]; } }
    b.r = orthonormalize(&rn);
    b.contacts = contacts;
}

pub fn terrain_query<'a>(g: &'a Ground) -> impl Fn(f64, f64, f64) -> f64 + 'a {
    move |x, z, yref| {
        let r = g.terrain.hat3d(x, -z, yref);
        if r.2 { r.0 } else { g.objground_ref(x, -z, yref) }
    }
}

pub fn wreck_walls(p: V3, theta: f64, gaps: Option<&crate::classicwall::Gaps>, solids: &crate::walls::Solids) -> Vec<WallPlane> {
    let (carlf, carw) = (solids.cfg.carlf, solids.cfg.carw);
    let (gx, gz) = (p[0], -p[2]);
    let mut walls = Vec::new();
    if let Some(g) = gaps {
        for (gap, n) in [(g.glo, g.nlo), (g.ghi, g.nhi)] {
            let d = gap + carlf * (crate::cos(theta) * n.0 + crate::sin(theta) * n.1).abs() + carw;
            if !(d.is_finite() && d < 4.0) { continue; }
            walls.push(WallPlane { p0: [gx - d * n.0, p[1], -(gz - d * n.1)], n: [n.0, 0.0, -n.1], soft: false });
        }
        if g.gend.is_finite() && g.gend < 3.0 {
            let d = g.gend + carlf;
            walls.push(WallPlane { p0: [gx - d * g.nend.0, p[1], -(gz - d * g.nend.1)], n: [g.nend.0, 0.0, -g.nend.1], soft: false });
        }
    }
    for (k, s) in solids.solids.iter().enumerate() {
        if !(crate::hypot(s.x - gx, s.z - gz) < s.r + 6.0) { continue; }
        let (g, nx, nz) = solids.solid_gap(gx, gz, k);
        if !(g < 4.0) { continue; }
        walls.push(WallPlane { p0: [gx - g * nx, p[1], -(gz - g * nz)], n: [nx, 0.0, -nz], soft: s.soft });
    }
    walls
}

pub fn wrecked_bump(b: &mut Body, dvx: f64, dvz: f64, dr: f64, dvy: f64) { kick(b, [dvx, dvy, -dvz], dr); }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Writeback { pub x: f64, pub z: f64, pub y: f64, pub theta: f64, pub pitch: f64, pub roll: f64, pub v: f64, pub wvx: f64, pub wvz: f64 }
pub fn writeback(b: &Body) -> Writeback {
    let o = sub(b.p, mv(&b.r, [0.0, b.g.hcg, 0.0]));
    let (theta, pitch, roll) = attitude(b);
    Writeback { x: o[0], z: -o[2], y: o[1], theta, pitch, roll, v: crate::hypot(b.v[0], b.v[2]), wvx: b.v[0], wvz: -b.v[2] }
}

pub fn clamp_body(b: &mut Body, w: &Writeback, st: &mut crate::classicwall::CwState, phys: &crate::classicwall::ClassicWallsPhys, mut obs: Option<(&crate::obstacles::Obstacles, &mut (f64, f64))>) -> crate::classicwall::CwCar {
    let mut car = crate::classicwall::CwCar::from_world(w.x, w.z, w.theta, w.theta, w.wvx, w.wvz);
    let (x0, z0) = (car.x, car.z);
    for _ in 0..2 {
        phys.clamp(st, &mut car);
        if let Some((o, prev)) = obs.as_mut() { o.clamp(prev, &mut car); }
    }
    let (dx, dz) = (car.x - x0, car.z - z0); let dl = crate::hypot(dx, dz);
    if dl > 1e-4 {
        let nr = [dx / dl, 0.0, -dz / dl];
        b.p = add(b.p, [dx, 0.0, -dz]);
        let vn = dot(b.v, nr); if vn < 0.0 { b.v = sub(b.v, mul(vn, nr)); }
    }
    car
}
