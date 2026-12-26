// SPDX-License-Identifier: MPL-2.0

use bevy::prelude::*;
use vu_sim::field::{HALF_L, HALF_W};
use vu_sim::match_::{Match, Phase};

pub const CAMERAS: [&str; 11] =
    ["thrower", "field", "tower", "sideline", "behind", "above", "head", "player", "upfield", "turn", "end"];
pub const GAME_CAMS: [&str; 4] = ["end", "upfield", "thrower", "turn"];

const UP_BACK: [f32; 2] = [11.0, 32.0];
const UP_RISE: f32 = 0.55;
const UP_AHEAD: f32 = 0.5;
const UP_SPREAD: f32 = 0.7;
const UP_EASE: f32 = 1.5;
const THROWER_BACK: f32 = 6.0;
const THROWER_UP: f32 = 4.2;
const THROWER_LOOK: f32 = 12.0;
const THROWER_ZOOM_MAX: f32 = 4.0;
const THROWER_ZOOM_STEP: f32 = 0.1;
const THROWER_ZOOM_EASE: f32 = 1.5;
const THROWER_EDGE: f32 = 0.04;
const THROWER_FOOT: f32 = 0.14;
const TIGHT_R: f32 = 12.0;
const ABOVE_PITCH: f32 = 38.0;
const ABOVE_FOV: f32 = 50.0;
const TTB_YAW: f32 = 35.0;
const TTB_HIDE: f32 = 0.43;
const ABOVE_MARGIN: f32 = 0.9;
const ABOVE_TOP: f32 = 0.66;
const ABOVE_BOTTOM: f32 = 0.7;
const ABOVE_NEAREST: f32 = 6.0;
const END_FOV2: f32 = 42.0;
const END_UP: f32 = 6.7;
const END_BACK: f32 = 8.0;
const END_SPREAD: f32 = 8.0;
const END_AHEAD: f32 = 26.0;
const END_KEEP_MAX: f32 = 10.0;
const HEAD_BACK: f32 = 0.35;
const HEAD_UP: f32 = 0.3;
const HEAD_FOV: f32 = 70.0;
const HEAD_TURN: f32 = 6.0;
const PLAYER_BACK: f32 = 8.0;
const PLAYER_UP: f32 = 4.0;
const PLAYER_FOV: f32 = 62.0;
const PLAYER_FOOT: f32 = 9.0;
const PLAYER_AIM: f32 = 0.35;
const NEAR: f32 = 0.05;

pub fn turn_pose(head: Vec3, yaw: f32, pitch: f32, in_her_eyes: bool) -> Pose {
    let fwd = Vec3::new(yaw.cos(), 0.0, yaw.sin());
    let mut pos = head - fwd * HEAD_BACK + Vec3::new(0.0, HEAD_UP, 0.0);
    if in_her_eyes {
        pos = head + fwd * 0.1 + Vec3::new(0.0, 0.05, 0.0);
    }
    Pose { pos, target: pos + fwd * pitch.cos() + Vec3::Y * pitch.sin(), fov: HEAD_FOV }
}

#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub pos: Vec3,
    pub target: Vec3,
    pub fov: f32,
}

impl Pose {
    fn basis(&self) -> (Vec3, Vec3, Vec3) {
        let z = (self.pos - self.target).normalize_or_zero();
        let x = Vec3::Y.cross(z).normalize_or_zero();
        let y = z.cross(x);
        (x, y, z)
    }
    pub fn transform(&self) -> Transform {
        Transform::from_translation(self.pos).looking_at(self.target, Vec3::Y)
    }
    fn behind(&self, q: Vec3) -> bool {
        let (_, _, z) = self.basis();
        (q - self.pos).dot(-z) <= NEAR
    }
    fn unproject(&self, q: Vec3, vp: Vec2) -> Vec2 {
        let (x, y, z) = self.basis();
        let d = q - self.pos;
        let depth = d.dot(-z).max(1e-4);
        let th = (self.fov.to_radians() * 0.5).tan();
        let aspect = vp.x / vp.y.max(1.0);
        let nx = d.dot(x) / depth / (th * aspect);
        let ny = d.dot(y) / depth / th;
        Vec2::new(vp.x * 0.5 * (1.0 + nx), vp.y * 0.5 * (1.0 - ny))
    }
}

#[derive(Resource)]
pub struct CameraRig {
    pub mode: usize,
    pub cam_fixed: bool,
    pub tight: bool,
    pub vista: Option<[f32; 7]>,
    pub aims: [Option<Vec3>; 2],
    pub target_spot: Option<Vec3>,
    pub head_yaw: f32,
    pub track: Option<(f32, f32)>,
    pub body_yaws: Vec<f32>,
    pub head_stick: bool,
    focus: Vec3,
    pos: Vec3,
    thrower_zoom: f32,
    up_back: f32,
    cam_phase: i64,
    end_focus: Option<Vec3>,
    end_keep: f32,
    main_keep: f32,
    heads: [Option<(usize, Vec3)>; 2],
    pub last: Pose,
}

impl Default for CameraRig {
    fn default() -> Self {
        CameraRig {
            mode: 0,
            cam_fixed: true,
            tight: false,
            vista: None,
            aims: [None, None],
            target_spot: None,
            head_yaw: 0.0,
            track: None,
            body_yaws: vec![],
            head_stick: false,
            focus: Vec3::ZERO,
            pos: Vec3::new(0.0, 30.0, 46.0),
            thrower_zoom: 1.0,
            up_back: 14.0,
            cam_phase: -1,
            end_focus: None,
            end_keep: 0.0,
            main_keep: 0.0,
            heads: [None, None],
            last: Pose { pos: Vec3::new(0.0, 30.0, 46.0), target: Vec3::ZERO, fov: 42.0 },
        }
    }
}

fn gd(v: vu_gd::Vec3) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}
fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}
fn xz_len(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

impl CameraRig {
    pub fn from_env() -> CameraRig {
        let mut r = CameraRig::default();
        if let Ok(v) = std::env::var("VU_CAM") {
            if v == "vista" {
                r.vista = Some([-30.0, 6.0, HALF_W as f32 + 9.0, -60.0, 18.0, -300.0, 50.0]);
            } else if let Some(i) = CAMERAS.iter().position(|c| *c == v) {
                r.mode = i;
            } else {
                eprintln!("vu_view: VU_CAM={v} is not a camera mode ({CAMERAS:?} or vista)");
            }
        }
        if std::env::var("VU_CAM_FIXED").map(|v| v == "0").unwrap_or(false) {
            r.cam_fixed = false;
        }
        r.tight = std::env::var("VU_TIGHT").map(|v| v == "1").unwrap_or(false);
        if let Some(vs) = std::env::var("VU_VISTA").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse::<f32>().ok()).collect::<Vec<_>>()) {
            if vs.len() >= 6 {
                r.vista = Some([vs[0], vs[1], vs[2], vs[3], vs[4], vs[5], if vs.len() >= 7 { vs[6] } else { 50.0 }]);
            }
        }
        r
    }

    pub fn mode_name(&self) -> &'static str {
        if self.vista.is_some() { "vista" } else { CAMERAS[self.mode] }
    }

    pub fn next(&mut self) {
        let i = GAME_CAMS.iter().position(|c| *c == CAMERAS[self.mode]).map(|i| i + 1).unwrap_or(0);
        let name = GAME_CAMS[i % GAME_CAMS.len()];
        self.mode = CAMERAS.iter().position(|c| *c == name).unwrap();
    }

    pub fn default_mode(&self, realism: f64) -> usize {
        let name = if realism >= 1.0 { "head" } else if self.cam_fixed { "upfield" } else { "turn" };
        CAMERAS.iter().position(|c| *c == name).unwrap()
    }

    fn attack_dir(m: &Match) -> f32 {
        if m.phase == Phase::LINE_UP || (m.phase == Phase::PULL && m.is_pull) {
            m.dir[m.pulling_team() as usize] as f32
        } else {
            m.dir[m.offence as usize] as f32
        }
    }

    pub(crate) fn head_player(m: &mut Match, t: i64) -> Option<usize> {
        if m.phase == Phase::LINE_UP && t == m.pulling_team() {
            return Some(m.teams[t as usize][3]);
        }
        if let Some(c) = m.cutter_seat {
            if m.pl[c].team == t {
                return Some(c);
            }
        }
        if let Some(p) = m.own_of(t) {
            return Some(p);
        }
        if let Some(p) = m.pick_of(t) {
            return Some(p);
        }
        if m.offence == t && !(m.phase == Phase::PULL && m.is_pull) {
            if let Some(h) = m.holder {
                return Some(h);
            }
            if m.phase == Phase::FLIGHT {
                if let Some(th) = m.thrower {
                    if m.pl[th].team == t {
                        return Some(th);
                    }
                }
            }
        } else if let Some(h) = m.human {
            if m.pl[h].team == t && !m.pl[h].benched {
                return Some(h);
            }
        }
        let spot = m.disc.pos;
        m.nearest_(t, spot, None)
    }

    fn local_spots(m: &mut Match, t: i64) -> Vec<Vec3> {
        let mut who = vec![];
        if m.human_team >= 0 {
            let ht = m.human_team;
            if let Some(p) = Self::head_player(m, ht) {
                if !m.pl[p].benched {
                    who.push(p);
                }
            }
        }
        if m.two_players() {
            let h2 = m.human_team2;
            if let Some(p) = Self::head_player(m, h2) {
                if !m.pl[p].benched {
                    who.push(p);
                }
            }
        }
        let mut out = vec![];
        for p in who {
            let ps = &m.pl[p];
            if t >= 0 && ps.team != t {
                continue;
            }
            out.push(Vec3::new(ps.pos.x, 0.05, ps.pos.z));
            out.push(Vec3::new(ps.pos.x, ps.height as f32 + 0.3, ps.pos.z));
        }
        out
    }

    pub(crate) fn eye(m: &Match, p: usize) -> Vec3 {
        let ps = &m.pl[p];
        gd(ps.pos) + Vec3::new(0.0, ps.height as f32 - 0.08, 0.0)
    }

    fn ease(settle: bool, dt: f32, rate: f32) -> f32 {
        if settle { 1.0 } else { (dt * rate).clamp(0.0, 1.0) }
    }

    pub fn thrower_cam_spot(focus: Vec3, dt: f32, z: f32) -> Vec3 {
        let look = focus + Vec3::new(dt * THROWER_LOOK, 0.0, -focus.z * 0.15);
        let near = focus + Vec3::new(-dt * THROWER_BACK, THROWER_UP, 0.0);
        look + (near - look) * z
    }

    fn thrower_zoom_for(m: &Match, focus: Vec3, dt: f32, size: Vec2) -> f32 {
        let mut pts: Vec<Vec3> = vec![];
        let dump = if m.holder.is_some() {
            m.teams[m.offence as usize].iter().copied().find(|&q| Some(q) != m.holder && !(m.pl[q].benched && m.pickup))
        } else {
            None
        };
        for t in 0..2 {
            for &p in &m.teams[t] {
                let ps = &m.pl[p];
                let Some(dump) = dump else { continue };
                if ps.benched || Some(p) == m.holder || !(p == dump || ps.mark == Some(dump)) {
                    continue;
                }
                if (ps.pos.x - focus.x) * dt < 0.0 {
                    pts.push(Vec3::new(ps.pos.x, 0.05, ps.pos.z));
                    pts.push(Vec3::new(ps.pos.x, ps.height as f32, ps.pos.z));
                }
            }
        }
        if pts.is_empty() {
            return 1.0;
        }
        let inset = size * THROWER_EDGE;
        let look = focus + Vec3::new(dt * THROWER_LOOK, 0.0, -focus.z * 0.15);
        let mut z = 1.0f32;
        while z < THROWER_ZOOM_MAX {
            let pose = Pose { pos: Self::thrower_cam_spot(focus, dt, z), target: look, fov: 55.0 };
            let mut all_in = true;
            for &q in &pts {
                if pose.behind(q) {
                    all_in = false;
                    break;
                }
                let sp = pose.unproject(q, size);
                if sp.x < inset.x || sp.x > size.x - inset.x || sp.y > size.y * (1.0 - THROWER_FOOT) || sp.y < 0.0 {
                    all_in = false;
                    break;
                }
            }
            if all_in {
                break;
            }
            z += THROWER_ZOOM_STEP;
        }
        z.min(THROWER_ZOOM_MAX)
    }

    fn frame_above(&mut self, m: &mut Match, k: f32, tight_r: f32, size: Vec2) -> Pose {
        let mut d = m.dir[m.offence as usize] as f32;
        let ht = m.human_team;
        if ht >= 0 && ht != m.offence && !m.two_players() {
            d = m.dir[ht as usize] as f32;
        }
        let at = Vec3::new(m.disc.pos.x, 0.0, m.disc.pos.z);
        let mut pts: Vec<Vec3> = vec![];
        for t in 0..2 {
            for &p in &m.teams[t] {
                let ps = &m.pl[p];
                if !ps.benched && (tight_r <= 0.0 || gd(ps.pos).distance(at) <= tight_r) {
                    pts.push(gd(ps.pos));
                    pts.push(gd(ps.pos) + Vec3::new(0.0, 1.9, 0.0));
                }
            }
        }
        pts.push(gd(m.disc.pos));
        if tight_r > 0.0 {
            pts.push(at + Vec3::new(-tight_r * 0.5, 0.0, -tight_r * 0.5));
            pts.push(at + Vec3::new(tight_r * 0.5, 0.0, tight_r * 0.5));
        }
        if let Some(tm) = self.target_spot {
            if tight_r <= 0.0 || tm.distance(at) <= tight_r * 1.5 {
                pts.push(tm);
            }
        }
        if m.practice == "throw" && m.tp_basket() {
            pts.push(gd(m.basket));
            pts.push(gd(m.basket) + Vec3::new(0.0, 1.5, 0.0));
        }
        if m.ttb {
            for row in m.ttb_rows.items() {
                for path in row.dict().at("paths").arr().items() {
                    if let vu_sim::var::Var::PV3(v) = path {
                        pts.extend(v.iter().step_by(12).map(|q| gd(*q)));
                    }
                }
            }
        }
        let pitch = ABOVE_PITCH.to_radians();
        let mut f = Vec3::new(d * pitch.cos(), -pitch.sin(), 0.0);
        if m.ttb {
            f = Quat::from_axis_angle(Vec3::Y, TTB_YAW.to_radians()) * f;
        }
        let r = f.cross(Vec3::Y).normalize();
        let u = r.cross(f);
        let t = (ABOVE_FOV.to_radians() * 0.5).tan();
        let t_up = t * ABOVE_TOP;
        let t_dn = t * ABOVE_BOTTOM;
        let tx = t * ABOVE_MARGIN * size.x / size.y.max(1.0);
        let tx_r = if m.ttb { tx * (1.0 - 2.0 * TTB_HIDE) } else { tx };
        let (mut lo_r, mut hi_r, mut lo_u, mut hi_u, mut near) = (1e9f32, -1e9f32, 1e9f32, -1e9f32, 1e9f32);
        for q in &pts {
            lo_r = lo_r.min(q.dot(r) + tx * q.dot(f));
            hi_r = hi_r.max(q.dot(r) - tx_r * q.dot(f));
            lo_u = lo_u.min(q.dot(u) + t_dn * q.dot(f));
            hi_u = hi_u.max(q.dot(u) - t_up * q.dot(f));
            near = near.min(q.dot(f));
        }
        let cf = ((lo_r - hi_r) / (tx + tx_r)).min((lo_u - hi_u) / (t_up + t_dn)).min(near - ABOVE_NEAREST);
        let cr = ((lo_r - tx * cf) + (hi_r + tx_r * cf)) * 0.5;
        let cu = ((hi_u + t_up * cf) + (lo_u - t_dn * cf)) * 0.5;
        let want = r * cr + u * cu + f * cf;
        self.focus = self.focus.lerp(want + f * 20.0, k);
        self.pos = self.pos.lerp(want, k);
        Pose { pos: self.pos, target: self.pos + f, fov: ABOVE_FOV }
    }

    fn end_cam(&mut self, m: &mut Match, t: i64, dt: f32, snap: bool, settle: bool) -> Pose {
        let tm = t.max(0);
        let d = m.dir[tm as usize] as f32;
        let mut sum = Vec3::ZERO;
        let mut n = 0.0f32;
        for &p in &m.teams[tm as usize] {
            if m.pl[p].benched {
                continue;
            }
            sum += gd(m.pl[p].pos);
            n += 1.0;
        }
        let mid = sum / n.max(1.0);
        let mut back_x = mid.x * d - END_SPREAD;
        let mut z = mid.z;
        let own = Self::local_spots(m, tm);
        if !own.is_empty() {
            let mut oz = 0.0;
            for q in &own {
                back_x = back_x.min(q.x * d - 5.0);
                oz += q.z;
            }
            z += (oz / own.len() as f32 - z) * 0.5;
        }
        let hw = HALF_W as f32;
        let focus = Vec3::new(back_x * d, 0.0, z.clamp(-hw + 8.0, hw - 8.0));
        let fnow = match self.end_focus {
            Some(f0) if !snap => f0.lerp(focus, Self::ease(settle, dt, 1.5)),
            _ => focus,
        };
        self.end_focus = Some(fnow);
        Pose { pos: fnow + Vec3::new(-d * END_BACK, END_UP, 0.0), target: fnow + Vec3::new(d * END_AHEAD, 0.0, 0.0), fov: END_FOV2 }
    }

    fn head_camera(&mut self, m: &mut Match, t: i64, dt: f32, chase: bool, settle: bool) -> Option<Pose> {
        let p = Self::head_player(m, t)?;
        let head = Self::eye(m, p);
        let ps_pos = gd(m.pl[p].pos);
        let aim = self.aims[t.clamp(0, 1) as usize];
        let aiming = aim.is_some();
        let holder = m.holder;
        let at;
        if chase && m.offence == t && (Some(p) == holder || m.phase == Phase::LINE_UP) {
            let mut down = Vec3::new(Self::attack_dir(m), 0.0, 0.0);
            if let (Some(a), true) = (aim, Some(p) == holder) {
                let to_aim = Vec3::new(a.x - ps_pos.x, 0.0, a.z - ps_pos.z);
                if to_aim.length() > 1.0 {
                    down = (down + to_aim.normalize() * PLAYER_AIM / (1.0 - PLAYER_AIM)).normalize();
                }
            }
            at = ps_pos + down * 20.0 + Vec3::new(0.0, 1.2, 0.0);
        } else if Some(p) == holder && m.offence == t && aiming {
            let a = aim.unwrap();
            at = Vec3::new(a.x, 1.2, a.z);
        } else if Some(p) == holder || (m.phase == Phase::LINE_UP && t == m.pulling_team()) {
            at = ps_pos + Vec3::new(Self::attack_dir(m) * 20.0, 1.2, 0.0);
        } else if m.offence != t && holder.is_some() {
            at = gd(m.pl[holder.unwrap()].pos) + Vec3::new(0.0, 1.3, 0.0);
        } else {
            at = gd(m.disc.pos);
        }
        let ti = t.clamp(0, 1) as usize;
        let mut h = match self.heads[ti] {
            Some((who, a)) if who == p => (who, a),
            _ => (p, at),
        };
        h.1 = h.1.lerp(at, Self::ease(settle, dt, HEAD_TURN));
        self.heads[ti] = Some(h);
        let mut look = h.1;
        let mut fwd = Vec3::new(look.x - head.x, 0.0, look.z - head.z);
        if fwd.length() < 0.3 {
            fwd = Vec3::new(Self::attack_dir(m), 0.0, 0.0);
            look = head + fwd * 10.0;
        }
        fwd = fwd.normalize();
        if chase {
            let pos = head - fwd * PLAYER_BACK + Vec3::new(0.0, PLAYER_UP, 0.0);
            let feet_down = (pos.y - ps_pos.y).atan2(PLAYER_BACK).to_degrees();
            let to_look = look - pos;
            let look_down = (-to_look.y).atan2(Vec2::new(to_look.x, to_look.z).length()).to_degrees();
            let pitch = look_down.max(feet_down - PLAYER_FOV * 0.5 + PLAYER_FOOT).to_radians();
            return Some(Pose { pos, target: pos + fwd * pitch.cos() + Vec3::NEG_Y * pitch.sin(), fov: PLAYER_FOV });
        }
        let pos = head - fwd * HEAD_BACK + Vec3::new(0.0, HEAD_UP, 0.0);
        let target = if look.distance(pos) > 0.5 { look } else { pos + fwd };
        Some(Pose { pos, target, fov: HEAD_FOV })
    }

    fn turn_camera(&mut self, m: &mut Match, snap: bool) -> Option<Pose> {
        let t = m.human_team.max(0);
        let p = Self::head_player(m, t)?;
        if snap {
            self.head_yaw = if m.dir[t as usize] > 0 { 0.0 } else { std::f32::consts::PI };
        }
        let head = Self::eye(m, p);
        let mut yaw = self.head_yaw;
        let mut pitch = (-8.0f32).to_radians();
        if let (Some((ty, tp)), Some(&by)) = (self.track, self.body_yaws.get(p)) {
            (yaw, pitch) = crate::tracker::turn_view(by, ty, tp);
            self.head_yaw = yaw;
        }
        let walk_def = m.practice == "walk_def" && Some(p) == m.human;
        Some(turn_pose(head, yaw, pitch, walk_def))
    }

    pub fn mouse_turn(&mut self, dx: f32) {
        self.head_yaw += dx * crate::tracker::MOUSE_YAW;
    }

    pub fn stick_turn(&mut self, turn: f32, dt: f32) {
        if turn.abs() > 0.15 {
            self.head_yaw += turn * crate::tracker::HEAD_RATE * dt;
        }
    }

    pub fn pad2_pose(&mut self, m: &mut Match, t: i64, dt: f32) -> Option<Pose> {
        let chase = CAMERAS[self.mode] == "player";
        self.head_camera(m, t, dt, chase, dt <= 0.0)
    }

    fn keep_in_view(keep: &mut f32, pose: &mut Pose, pts: &[Vec3], dt: f32, vr: Vec2, cap: f32, settle: bool) {
        let back = pose.basis().2;
        pose.pos += back * *keep;
        if pts.is_empty() {
            *keep += (0.0 - *keep) * Self::ease(settle, dt, 1.5);
            return;
        }
        let mut worst = 0.0f32;
        for &q in pts {
            if pose.behind(q) {
                worst = 2.0;
                continue;
            }
            let sp = pose.unproject(q, vr);
            worst = worst.max(
                ((sp.x - vr.x * 0.5).abs() / (vr.x * 0.5 * 0.92)).max((sp.y - vr.y * 0.5).abs() / (vr.y * 0.5 * 0.88)),
            );
        }
        let mut want = *keep;
        if worst > 1.0 {
            want = *keep + ((worst - 1.0) * 40.0).clamp(2.0, 30.0);
        } else if worst < 0.75 {
            want = (*keep - 6.0).max(0.0);
        }
        *keep = (*keep + (want - *keep) * Self::ease(settle, dt, 3.0)).clamp(0.0, cap);
    }

    pub fn update(&mut self, m: &mut Match, dt: f32, size: Vec2) -> Pose {
        if let Some(v) = self.vista {
            let p = Pose { pos: Vec3::new(v[0], v[1], v[2]), target: Vec3::new(v[3], v[4], v[5]), fov: v[6] };
            self.last = p;
            return p;
        }
        let settle = dt <= 0.0;
        let mut k = Self::ease(settle, dt, 1.8);
        let disc_g = Vec3::new(m.disc.pos.x, 0.0, m.disc.pos.z);
        let snap = m.phase == Phase::LINE_UP && self.cam_phase != Phase::LINE_UP;
        self.cam_phase = m.phase;
        if snap {
            k = 1.0;
        }
        let mode = CAMERAS[self.mode];
        let hw = HALF_W as f32;
        let mut pose: Pose;
        if self.tight {
            pose = self.frame_above(m, Self::ease(settle, dt, 3.0), TIGHT_R, size);
            self.last = pose;
            return pose;
        }
        match mode {
            "thrower" => {
                let d = Self::attack_dir(m);
                let who = match m.holder { Some(h) => gd(m.pl[h].pos), None => disc_g };
                self.focus = self.focus.lerp(Vec3::new(who.x, 0.0, who.z), if snap { 1.0 } else { Self::ease(settle, dt, 2.2) });
                let want = if m.holder.is_some() || snap { Self::thrower_zoom_for(m, self.focus, d, size) } else { self.thrower_zoom };
                self.thrower_zoom = if snap { want } else { self.thrower_zoom + (want - self.thrower_zoom) * Self::ease(settle, dt, THROWER_ZOOM_EASE) };
                self.pos = self.pos.lerp(Self::thrower_cam_spot(self.focus, d, self.thrower_zoom), k);
                pose = Pose { pos: self.pos, target: self.focus + Vec3::new(d * THROWER_LOOK, 0.0, -self.focus.z * 0.15), fov: 55.0 };
            }
            "above" => pose = self.frame_above(m, k, 0.0, size),
            "end" => {
                let t = m.human_team.max(0);
                pose = self.end_cam(m, t, dt, snap, settle);
                self.focus = self.end_focus.unwrap();
                self.pos = pose.pos;
            }
            "head" | "player" => {
                let t = m.human_team.max(0);
                match self.head_camera(m, t, dt, mode == "player", settle) {
                    Some(p) => pose = p,
                    None => pose = self.last,
                }
            }
            "turn" => pose = self.turn_camera(m, snap).unwrap_or(self.last),
            "upfield" => {
                let ht = if m.human_team >= 0 { m.human_team } else { m.offence };
                let d = m.dir[ht as usize] as f32;
                let play = match m.holder { Some(h) => flat(gd(m.pl[h].pos)), None => disc_g };
                self.focus = if snap { play } else { self.focus.lerp(play, Self::ease(settle, dt, 2.0)) };
                let mut spread = 0.0f32;
                if let Some(h) = m.human {
                    if !m.pl[h].benched {
                        spread = xz_len(gd(m.pl[h].pos), self.focus);
                    }
                }
                if let Some(hd) = m.holder {
                    if m.offence == ht {
                        let hx = m.pl[hd].pos.x;
                        for &q in &m.teams[ht as usize] {
                            let qs = &m.pl[q];
                            if q != hd && !qs.benched && (qs.pos.x - hx) * d < 0.0 {
                                spread = spread.max(xz_len(gd(qs.pos), self.focus));
                            }
                        }
                    }
                }
                let want = (UP_BACK[0] + spread * UP_SPREAD).clamp(UP_BACK[0], UP_BACK[1]);
                self.up_back = if snap { want } else { self.up_back + (want - self.up_back) * Self::ease(settle, dt, UP_EASE) };
                self.pos = self.focus + Vec3::new(-d * self.up_back, self.up_back * UP_RISE, 0.0);
                pose = Pose { pos: self.pos, target: self.focus + Vec3::new(d * self.up_back * UP_AHEAD, 0.0, 0.0), fov: 55.0 };
            }
            "behind" => {
                let d = Self::attack_dir(m);
                self.focus = self.focus.lerp(disc_g, k);
                self.pos = self.pos.lerp(self.focus + Vec3::new(-d * 10.0, 5.0, 2.5), k);
                pose = Pose { pos: self.pos, target: self.focus + Vec3::new(d * 12.0, 0.8, 0.0), fov: 42.0 };
            }
            "tower" => {
                self.focus = self.focus.lerp(Vec3::new(disc_g.x.clamp(-32.0, 32.0), 0.0, (disc_g.z * 0.3).clamp(-4.0, 4.0)), k);
                self.pos = Vec3::new(self.focus.x, 18.0, hw + 18.0);
                pose = Pose { pos: self.pos, target: self.focus + Vec3::new(0.0, 0.0, -1.0), fov: 40.0 };
            }
            "sideline" => {
                self.focus = self.focus.lerp(disc_g, Self::ease(settle, dt, 2.5));
                self.pos = Vec3::new(self.focus.x, 10.0, hw + 14.0);
                pose = Pose { pos: self.pos, target: self.focus + Vec3::new(0.0, 0.8, 0.0), fov: 28.0 };
            }
            _ => {
                let f = Vec3::new(disc_g.x.clamp(-38.0, 38.0), 0.0, (disc_g.z * 0.5).clamp(-6.0, 6.0));
                self.focus = self.focus.lerp(f, k);
                self.pos = self.focus + Vec3::new(0.0, 30.0, 46.0);
                pose = Pose { pos: self.pos, target: self.focus + Vec3::new(0.0, 0.0, -2.0), fov: 42.0 };
            }
        }
        if !["head", "player", "turn"].contains(&mode) {
            let pts = Self::local_spots(m, -1);
            let cap = if mode == "end" { END_KEEP_MAX } else { 30.0 };
            let mut keep = self.main_keep;
            Self::keep_in_view(&mut keep, &mut pose, &pts, dt, size, cap, settle);
            self.main_keep = keep;
        }
        let _ = HALF_L;
        self.last = pose;
        pose
    }
}

pub fn drive_camera(
    mut sim: NonSendMut<crate::sim::Sim>,
    mut rig: ResMut<CameraRig>,
    time: Res<Time>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut cam: Query<(&mut Transform, &mut Projection), With<crate::MainCam>>,
    mut logged: Local<bool>,
) {
    let Ok((mut t, mut proj)) = cam.single_mut() else { return };
    let size = windows.iter().next().map(|w| Vec2::new(w.width(), w.height())).unwrap_or_else(|| { let (w, h) = crate::shot::size(); Vec2::new(w as f32, h as f32) });
    let dt = if sim.ticks < 2 { 0.0 } else { time.delta_secs() };
    let pose = rig.update(&mut sim.m, dt, size);
    *t = pose.transform();
    if let Projection::Perspective(p) = &mut *proj {
        p.fov = pose.fov.to_radians();
    }
    if std::env::var("VU_CAM_LOG").is_ok() && !*logged && sim.ticks > 0 {
        *logged = true;
        eprintln!(
            "vu_view: camera {} tick {} pos ({:.4}, {:.4}, {:.4}) target ({:.4}, {:.4}, {:.4}) fov {:.2}",
            rig.mode_name(), sim.ticks, pose.pos.x, pose.pos.y, pose.pos.z, pose.target.x, pose.target.y, pose.target.z, pose.fov
        );
        let m = &sim.m;
        let h = m.holder.map(|h| gd(m.pl[h].pos));
        eprintln!(
            "vu_view: camera inputs disc ({:.4}, {:.4}, {:.4}) holder {:?} offence {} dir {:?} phase {}",
            m.disc.pos.x, m.disc.pos.y, m.disc.pos.z, h.map(|v| (v.x, v.z)), m.offence, m.dir, m.phase
        );
    }
}

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(CameraRig::from_env()).add_systems(Update, drive_camera.after(crate::sim::place_disc));
    }
}

#[cfg(test)]
mod vb13_tests {
    use super::*;

    fn above_rig() -> CameraRig {
        let mut r = CameraRig::default();
        r.mode = CAMERAS.iter().position(|c| *c == "above").unwrap();
        r
    }

    #[test]
    fn above_keeps_the_target_marker_in_view() {
        let size = Vec2::new(1600.0, 900.0);
        let mut m = Match::new(3, 0);
        m.async_ai = false;
        let far = Vec3::new(-40.0, 0.08, 30.0);
        let mut plain = above_rig();
        let p0 = plain.update(&mut m, 0.0, size);
        let mut with = above_rig();
        with.target_spot = Some(far);
        let p1 = with.update(&mut m, 0.0, size);
        let inside = |p: &Pose| {
            if p.behind(far) {
                return false;
            }
            let s = p.unproject(far, size);
            s.x >= 0.0 && s.x <= size.x && s.y >= 0.0 && s.y <= size.y
        };
        assert!(!inside(&p0), "the spot is outside the plain framing (else the test shows nothing)");
        assert!(inside(&p1), "with the target marker the spot is in the picture");
    }

    #[test]
    fn above_turns_for_the_throw_bundle() {
        let size = Vec2::new(1600.0, 900.0);
        let mut m = Match::new(3, 0);
        m.async_ai = false;
        let mut a = above_rig();
        let plain = a.update(&mut m, 0.0, size);
        m.start_ttb(false);
        let mut b = above_rig();
        let ttb = b.update(&mut m, 0.0, size);
        let fa = (plain.target - plain.pos).normalize();
        let fb = (ttb.target - ttb.pos).normalize();
        let pitch = ABOVE_PITCH.to_radians();
        let want = pitch.cos() * pitch.cos() * TTB_YAW.to_radians().cos() + pitch.sin() * pitch.sin();
        assert!((fa.dot(fb) - want).abs() < 1e-3, "forward turned by TTB_YAW about up: {} vs {}", fa.dot(fb), want);
    }
}
