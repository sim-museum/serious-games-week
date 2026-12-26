// SPDX-License-Identifier: MPL-2.0

use std::cell::RefCell;
use vu_gd::*;

pub const RHO: f64 = 1.23;
pub const AREA: f64 = 0.0568;
pub const MASS: f64 = 0.175;
pub const CL0: f64 = 0.1;
pub const CLA: f64 = 1.4;
pub const CD0: f64 = 0.08;
pub const CDA: f64 = 2.72;
pub const ALPHA0: f64 = -4.0 * PI / 180.0;
pub const G: Vec3 = Vec3::f32(0.0, -9.81, 0.0);
pub const RADIUS: f64 = 0.137;
pub const COEF_HUMMEL: [f64; 6] = [0.3331, 1.9124, 0.1769, 0.685, -0.0821, 0.4338];
pub const COEF_POTTS: [f64; 6] = [0.2, 2.96, 0.08, 2.72, -0.02, 0.13];
pub const H_CL0: f64 = 0.3331;
pub const H_CLA: f64 = 1.9124;
pub const H_CD0: f64 = 0.1769;
pub const H_CDA: f64 = 0.685;
pub const H_CM0: f64 = -0.0821;
pub const H_CMA: f64 = 0.4338;
pub const H_CMQ: f64 = -1.44e-2;
pub const H_CRR: f64 = 0.00171;
pub const H_CRP: f64 = -1.25e-2;
pub const H_CNR: f64 = -3.41e-5;
pub const H_AREA: f64 = 0.057;
pub const H_D: f64 = 0.269;
pub const IZZ: f64 = 0.00235;
pub const IXX: f64 = 0.00122;
pub const POWER_TWIST: f64 = 45.0;
pub const POWER_TWIST_V: f64 = 27.0;
pub const POWER_LEVEL: f64 = 1.2;
pub const POWER_ALPHA_MAX: f64 = 10.0;

#[derive(Clone, Debug)]
pub struct Cfg {
    pub rigid: bool,
    pub coef: [f64; 6],
    pub power_hover: f64,
}

thread_local! {
    pub static CFG: RefCell<Cfg> = const { RefCell::new(Cfg { rigid: true, coef: COEF_POTTS, power_hover: 0.97 }) };
}

pub fn rigid() -> bool {
    CFG.with(|c| c.borrow().rigid)
}
pub fn set_rigid(r: bool) {
    CFG.with(|c| c.borrow_mut().rigid = r)
}
pub fn coef() -> [f64; 6] {
    CFG.with(|c| c.borrow().coef)
}
pub fn power_hover() -> f64 {
    CFG.with(|c| c.borrow().power_hover)
}

#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub pos: Vec3,
    pub vel: Vec3,
    pub normal: Vec3,
    pub ang: Vec3,
    pub time: f64,
    pub power: bool,
    pub p_roll0: f64,
    pub p_twist: f64,
    pub p_alpha: f64,
    pub p_topped: bool,
}

impl Default for State {
    fn default() -> Self {
        State::new(Vec3::ZERO, Vec3::ZERO, Vec3::UP)
    }
}

impl State {
    pub fn new(p: Vec3, v: Vec3, n: Vec3) -> State {
        State {
            pos: p,
            vel: v,
            normal: n.normalized(),
            ang: Vec3::ZERO,
            time: 0.0,
            power: false,
            p_roll0: 0.0,
            p_twist: 0.0,
            p_alpha: 0.0,
            p_topped: false,
        }
    }
    pub fn set_spin(&mut self, w: f64) {
        self.ang = self.normal * (w * IZZ);
    }
    pub fn spin(&self) -> f64 {
        self.ang.dot(self.normal) / IZZ
    }
    pub fn turn(&mut self, yaw: f64) {
        self.vel = self.vel.rotated(Vec3::UP, yaw);
        self.normal = self.normal.rotated(Vec3::UP, yaw);
        self.ang = self.ang.rotated(Vec3::UP, yaw);
    }
    pub fn copy(&self) -> State {
        let mut s = State::new(self.pos, self.vel, self.normal);
        s.ang = self.ang;
        s.time = self.time;
        s.power = self.power;
        s.p_roll0 = self.p_roll0;
        s.p_twist = self.p_twist;
        s.p_alpha = self.p_alpha;
        s.p_topped = self.p_topped;
        s
    }
}

pub fn angle_of_attack(vel: Vec3, normal: Vec3) -> f64 {
    if vel.length_squared() < 1e-6 {
        return 0.0;
    }
    -clampf(vel.normalized().dot(normal), -1.0, 1.0).asin()
}

pub fn acceleration(vel: Vec3, normal: Vec3, wind: Vec3) -> Vec3 {
    let air = vel - wind;
    let v2 = air.length_squared();
    if v2 < 1e-6 {
        return G;
    }
    let vhat = air / v2.sqrt();
    let alpha = -clampf(vhat.dot(normal), -1.0, 1.0).asin();
    let q = 0.5 * RHO * v2 * AREA;
    let lift_dir = normal - normal.dot(vhat) * vhat;
    let mut lift = Vec3::ZERO;
    if lift_dir.length_squared() > 1e-9 {
        lift = lift_dir.normalized() * q * (CL0 + CLA * alpha);
    }
    let drag = -vhat * q * (CD0 + CDA * (alpha - ALPHA0) * (alpha - ALPHA0));
    G + (lift + drag) / MASS
}

pub fn omega(ang: Vec3, n: Vec3) -> Vec3 {
    let along = ang.dot(n);
    (ang - n * along) / IXX + n * (along / IZZ)
}

pub fn rigid_rates(v: Vec3, n: Vec3, l: Vec3, wind: Vec3) -> (Vec3, Vec3) {
    let coef = coef();
    let air = v - wind;
    let v2 = air.length_squared();
    let w = omega(l, n);
    let w_spin = w.dot(n);
    if v2 < 1e-6 {
        return (G, n * (H_CNR * w_spin));
    }
    let vm = v2.sqrt();
    let vhat = air / vm;
    let vn = air.dot(n);
    let vp = air - n * vn;
    let vp_len = vp.length();
    let alpha = (-vn).atan2(vp_len);
    let q = 0.5 * RHO * v2 * H_AREA;
    let u_vp = if vp_len > 1e-6 { vp / vp_len } else { Vec3::ZERO };
    let u_pitch = u_vp.cross(n);
    let cl = coef[0] + coef[1] * alpha;
    let a0 = -coef[0] / coef[1];
    let cd = coef[2] + coef[3] * (alpha - a0) * (alpha - a0);
    let lift_dir = u_pitch.cross(vhat);
    let acc = G + (lift_dir * (cl * q) - vhat * (cd * q)) / MASS;
    let roll = q * H_D * ((H_D / 9.81).sqrt() * H_CRR * (-w_spin) + H_CRP * w.dot(u_vp));
    let pitch = q * H_D * (coef[4] + coef[5] * alpha + H_CMQ * w.dot(u_pitch));
    let torque = u_vp * roll + u_pitch * pitch + n * (H_CNR * w_spin);
    (acc, torque)
}

pub fn rigid_step(s: &mut State, dt: f64, wind: Vec3) {
    let p0 = s.pos;
    let v0 = s.vel;
    let n0 = s.normal;
    let l0 = s.ang;
    let k1 = rigid_rates(v0, n0, l0, wind);
    let nd1 = omega(l0, n0).cross(n0);
    let v1 = v0 + k1.0 * (dt * 0.5);
    let n1 = (n0 + nd1 * (dt * 0.5)).normalized();
    let l1 = l0 + k1.1 * (dt * 0.5);
    let k2 = rigid_rates(v1, n1, l1, wind);
    let nd2 = omega(l1, n1).cross(n1);
    let v2 = v0 + k2.0 * (dt * 0.5);
    let n2 = (n0 + nd2 * (dt * 0.5)).normalized();
    let l2 = l0 + k2.1 * (dt * 0.5);
    let k3 = rigid_rates(v2, n2, l2, wind);
    let nd3 = omega(l2, n2).cross(n2);
    let v3 = v0 + k3.0 * dt;
    let n3 = (n0 + nd3 * dt).normalized();
    let l3 = l0 + k3.1 * dt;
    let k4 = rigid_rates(v3, n3, l3, wind);
    let nd4 = omega(l3, n3).cross(n3);
    s.pos = p0 + (v0 + v1 * 2.0 + v2 * 2.0 + v3) * (dt / 6.0);
    s.vel = v0 + (k1.0 + k2.0 * 2.0 + k3.0 * 2.0 + k4.0) * (dt / 6.0);
    s.normal = (n0 + (nd1 + nd2 * 2.0 + nd3 * 2.0 + nd4) * (dt / 6.0)).normalized();
    s.ang = l0 + (k1.1 + k2.1 * 2.0 + k3.1 * 2.0 + k4.1) * (dt / 6.0);
    s.time += dt;
}

pub fn power_normal(s: &State, air: Vec3, t: f64, alpha: f64) -> Vec3 {
    let vhat = air.normalized();
    let mut up = Vec3::UP - vhat * vhat.y as f64;
    if up.length_squared() < 1e-9 {
        up = Vec3::RIGHT;
    }
    up = up.normalized();
    let roll = s.p_roll0 + s.p_twist * smoothstep(0.0, POWER_LEVEL, t);
    (up.rotated(vhat, roll) * alpha.cos() - vhat * alpha.sin()).normalized()
}

pub fn power_alpha(s: &State, air: Vec3) -> f64 {
    if !s.p_topped {
        return s.p_alpha;
    }
    let coef = coef();
    let q = 0.5 * RHO * air.length_squared() * H_AREA;
    let a0 = -coef[0] / coef[1];
    if q < 1e-6 {
        return deg_to_rad(POWER_ALPHA_MAX);
    }
    let cl = power_hover() * MASS * 9.81 / q;
    clampf((cl - coef[0]) / coef[1], a0, deg_to_rad(POWER_ALPHA_MAX))
}

pub fn power_acc(s: &State, v: Vec3, t: f64, wind: Vec3) -> Vec3 {
    let air = v - wind;
    let v2 = air.length_squared();
    if v2 < 1e-6 {
        return G;
    }
    let coef = coef();
    let alpha = power_alpha(s, air);
    let n = power_normal(s, air, t, alpha);
    let vhat = air / v2.sqrt();
    let mut lift_dir = n - vhat * n.dot(vhat);
    if lift_dir.length_squared() > 1e-9 {
        lift_dir = lift_dir.normalized();
    }
    let a0 = -coef[0] / coef[1];
    let q = 0.5 * RHO * v2 * H_AREA;
    let cl = coef[0] + coef[1] * alpha;
    let cd = coef[2] + coef[3] * (alpha - a0) * (alpha - a0);
    G + (lift_dir * (cl * q) - vhat * (cd * q)) / MASS
}

pub fn power_step(s: &mut State, dt: f64, wind: Vec3) {
    let a1 = power_acc(s, s.vel, s.time, wind);
    let v_mid = s.vel + a1 * (dt * 0.5);
    let a2 = power_acc(s, v_mid, s.time + dt * 0.5, wind);
    s.pos += v_mid * dt;
    let was_up = s.vel.y > 0.0;
    s.vel += a2 * dt;
    s.time += dt;
    if !s.p_topped && was_up && s.vel.y <= 0.0 {
        s.p_topped = true;
    }
    let w = s.spin();
    let air = s.vel - wind;
    if air.length_squared() > 1e-6 {
        s.normal = power_normal(s, air, s.time, power_alpha(s, air));
    }
    s.ang = s.normal * (w * IZZ);
}

pub fn step(s: &mut State, dt: f64, wind: Vec3) {
    if s.power {
        power_step(s, dt, wind);
        return;
    }
    if rigid() {
        rigid_step(s, dt, wind);
        return;
    }
    let a1 = acceleration(s.vel, s.normal, wind);
    let v_mid = s.vel + a1 * (dt * 0.5);
    let a2 = acceleration(v_mid, s.normal, wind);
    s.pos += v_mid * dt;
    s.vel += a2 * dt;
    s.time += dt;
}

pub fn attitude(heading: Vec3, pitch: f64, roll: f64) -> Vec3 {
    let right = heading.cross(Vec3::UP).normalized();
    let n = Vec3::UP.rotated(right, pitch);
    n.rotated(heading, roll).normalized()
}

pub fn simulate(s0: &State, dt: f64, catch_height: f64, max_time: f64, wind: Vec3) -> Vec<(f64, Vec3)> {
    let mut s = s0.copy();
    let mut path = vec![(0.0, s.pos)];
    while s.time < max_time {
        let prev = s.pos;
        step(&mut s, dt, wind);
        path.push((s.time, s.pos));
        if s.pos.y as f64 <= catch_height && s.vel.y < 0.0 && prev.y as f64 > catch_height {
            break;
        }
        if s.pos.y <= 0.0 {
            break;
        }
    }
    path
}

pub fn simulate_to(
    s0: &State,
    dt: f64,
    from: Vec3,
    heading: Vec3,
    dist: f64,
    max_time: f64,
    wind: Vec3,
) -> Vec<(f64, Vec3)> {
    let mut s = s0.copy();
    let mut path = vec![(0.0, s.pos)];
    let o = Vec3::f32(from.x, 0.0, from.z);
    while s.time < max_time {
        step(&mut s, dt, wind);
        path.push((s.time, s.pos));
        if s.pos.y <= 0.0 || (Vec3::f32(s.pos.x, 0.0, s.pos.z) - o).dot(heading) >= dist {
            break;
        }
    }
    path
}

pub const DT: f64 = 1.0 / 120.0;
