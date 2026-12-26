// SPDX-License-Identifier: MPL-2.0

use bevy::math::{Vec2, Vec3};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct Kit {
    pub jersey: [f32; 3],
    pub shorts: [f32; 3],
    pub sleeves: [f32; 3],
    pub number: [f32; 3],
    pub outline: [f32; 3],
}

pub const KITS: [Kit; 2] = [
    Kit { jersey: [0.93, 0.93, 0.95], shorts: [0.1, 0.13, 0.28], sleeves: [0.08, 0.1, 0.2], number: [0.1, 0.13, 0.3], outline: [0.9, 0.9, 0.95] },
    Kit { jersey: [0.42, 0.08, 0.12], shorts: [0.06, 0.05, 0.06], sleeves: [0.05, 0.04, 0.05], number: [0.97, 0.97, 0.97], outline: [0.1, 0.02, 0.03] },
];

pub const LIGHT_SHIRTS: [[f32; 3]; 6] = [[0.95, 0.95, 0.95], [0.84, 0.85, 0.87], [0.96, 0.93, 0.82], [0.97, 0.9, 0.58], [0.72, 0.84, 0.95], [0.95, 0.8, 0.82]];
pub const DARK_SHIRTS: [[f32; 3]; 6] = [[0.06, 0.06, 0.07], [0.1, 0.13, 0.3], [0.2, 0.21, 0.23], [0.1, 0.25, 0.15], [0.35, 0.07, 0.1], [0.22, 0.12, 0.3]];
pub const SHORTS: [[f32; 3]; 7] = [[0.06, 0.06, 0.07], [0.12, 0.14, 0.3], [0.4, 0.4, 0.42], [0.62, 0.55, 0.4], [0.15, 0.28, 0.18], [0.6, 0.1, 0.1], [0.2, 0.35, 0.65]];

pub fn pickup_kit(t: usize, style: i64) -> Kit {
    let shirts = if t == 0 { &LIGHT_SHIRTS } else { &DARK_SHIRTS };
    let shorts = SHORTS[((style / 7) as usize) % SHORTS.len()];
    Kit { jersey: shirts[(style as usize) % shirts.len()], shorts, sleeves: shorts, number: [0.0, 0.0, 0.0], outline: [0.0, 0.0, 0.0] }
}

pub const ROSTERS: [[&str; 7]; 2] = [["as1", "as4", "as2", "w2", "as3", "as5", "as1"], ["w4", "w2", "as3", "me1", "w2", "as2", "w4"]];

pub fn roster_variant(t: usize, i: usize, line_on: i64) -> &'static str {
    let n = ROSTERS[t].len();
    ROSTERS[t][(i as i64 + 3 * line_on).rem_euclid(n as i64) as usize]
}

pub fn hair_tint(v: &str) -> Option<[f32; 3]> {
    Some(match v {
        "as1" | "as4" | "c" => [0.22, 0.2, 0.19],
        "as2" => [0.3, 0.27, 0.25],
        "as3" | "as5" => [0.4, 0.37, 0.35],
        "sa1" => [0.18, 0.16, 0.15],
        "sa2" | "se1" => [0.2, 0.18, 0.17],
        "se2" => [0.22, 0.2, 0.19],
        "me1" => [0.28, 0.22, 0.18],
        "me2" => [0.25, 0.2, 0.17],
        "om1" => [0.75, 0.72, 0.68],
        "om2" => [0.5, 0.48, 0.46],
        "w2" => [0.45, 0.33, 0.22],
        _ => return None,
    })
}
pub fn skin_tint(v: &str) -> Option<[f32; 3]> {
    Some(match v {
        "sa1" => [0.66, 0.5, 0.4],
        "sa2" => [0.64, 0.48, 0.38],
        "se1" => [0.9, 0.8, 0.68],
        "se2" => [0.88, 0.77, 0.65],
        "me1" => [0.86, 0.74, 0.62],
        "me2" => [0.84, 0.72, 0.6],
        _ => return None,
    })
}
pub const HAIR_NODES: [&str; 6] = ["ponytail", "braid", "bob", "short0", "afro", "long0"];

pub const TURN_RATE: f32 = 9.0;
pub const FACE_MOVE: f32 = 2.2;
pub const STANCE_STILL: f32 = 2.5;
pub const MARK_FACE_RANGE: f32 = 5.0;
pub const SHUFFLE_RATE_MAX: f32 = 2.2;
pub const GUARD_EASE: f32 = 0.25;
pub const GUARD_MOVE_DROP: f32 = 0.14;
pub const THRUST_TIME: f32 = 0.35;
pub const STANCE_EASE: f32 = 4.0;
pub const CATCH_HIGH_FROM: f32 = 0.82;
pub const CATCH_LOW_BELOW: f32 = 0.6;
pub const THROW_LEAD: f32 = 0.15;
pub const FULL_MARGIN: f32 = 0.15;
pub const STEP_NEEDED: f32 = 0.8;
pub const FREE_ARM_TOP: f32 = 1.3;
pub const STEP_OUT_FROM: f32 = 14.5;
pub const STEP_OUT_CLIP: &str = "forehand_step_v";
pub const CHEER_HOLD_BACK: f32 = 0.45;
pub const EASY_LOW: f32 = 0.35;
pub const EASY_HIGH: f32 = 1.08;
pub const MARK_DROP: f32 = 0.22;
pub const TIGHT_DROP: f32 = 0.28;
pub const DENY_DROP: f32 = 0.04;
pub const CUP_DROP: f32 = 0.10;
pub const LUNGE_DROP: f32 = 0.18;
pub const DRIVE_DROP: f32 = 0.12;
pub const READY_DROP: f32 = 0.05;
pub const READY_SPEED: f32 = 1.5;
pub const DROP_EASE: f32 = 0.8;
pub const CUT_DROP: f32 = 0.16;
pub const CUT_DROP_EASE: f32 = 1.6;
pub const UPRIGHT: f32 = 0.3;
pub const MOVE_FADE_IN: f32 = 0.06;
pub const MOVE_FADE_OUT: f32 = 0.18;
pub const DEF_ROLES: [&str; 4] = ["guard", "mark", "zone", "cover"];
pub const FACE_THROW: [&str; 11] = [
    "backhand_keyed", "backhand_full", "forehand", "forehand_full", "forehand_fake", "low_forehand", "low_forehand_v",
    "forehand_step_v", "low_forehand_full", "forehand_bounce", "forehand_bounce_full",
];
pub const CHEER_LOOPED: [&str; 1] = ["cheer_jump"];

pub fn throw_clips(kind: &str) -> &'static [&'static str] {
    match kind {
        "backhand" | "pull" => &["backhand_keyed"],
        "pull_forehand" | "forehand" => &["forehand"],
        "hammer" => &["hammer"],
        "scoober" => &["scoober"],
        "high_backhand" | "cloud" => &["high_backhand"],
        "high_forehand" => &["high_forehand"],
        "low_backhand" => &["low_backhand"],
        "low_forehand" => &["low_forehand_v"],
        "fake" => &["fake"],
        "blade" => &["backhand", "backhand2"],
        "push" | "upside_down_backhand" => &["forehand"],
        "freestyle" => &["freestyle"],
        "lefty_forehand" => &["lefty_forehand"],
        "forehand_bounce" => &["forehand_bounce"],
        "layout" => &["layout2"],
        "drop_down" => &["drop_down"],
        "pile_dive" => &["pile_dive"],
        "pile_kneel" => &["pile_kneel"],
        "knees_head" => &["knees_head"],
        "pile_lean" => &["pile_lean"],
        "cheer_jump" => &["cheer_jump"],
        "pull_taps" => &["pull_taps"],
        _ => &["backhand_keyed"],
    }
}
pub fn cheer_loop(clip: &str) -> &'static str {
    match clip {
        "drop_down" => "drop_down_after",
        "pile_dive" => "pile_dive_after",
        "pile_kneel" => "pile_kneel_after",
        "pile_lean" => "pile_lean_after",
        "knees_head" => "knees_head_after",
        _ => "",
    }
}
pub fn full_clip(kind: &str) -> &'static str {
    match kind {
        "backhand" => "backhand_full",
        "forehand" => "forehand_full",
        "low_forehand" => "low_forehand_full",
        "forehand_bounce" => "forehand_bounce_full",
        _ => "",
    }
}
pub fn release_forward(kind: &str) -> f32 {
    match kind {
        "backhand" | "pull" => 1.0,
        "forehand" | "pull_forehand" => 0.475,
        "low_forehand" => 0.7,
        _ => 0.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct Clip {
    pub looped: bool,
    pub length: f32,
    pub release: Option<f32>,
    pub vel: HashMap<String, (f32, f32)>,
    pub first_vel: (f32, f32),
}

#[derive(Debug, Default)]
pub struct ClipDb {
    pub fps: f32,
    pub names: Vec<String>,
    pub clips: Vec<Clip>,
    index: HashMap<String, usize>,
}

impl ClipDb {
    pub fn load(path: &std::path::Path) -> ClipDb {
        let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("clips.json {}: {e}", path.display()));
        let j: serde_json::Value = serde_json::from_str(&text).expect("clips.json parses");
        let mut db = ClipDb { fps: j["fps"].as_f64().unwrap_or(30.0) as f32, ..Default::default() };
        for (name, c) in j["clips"].as_object().expect("clips") {
            let mut clip = Clip {
                looped: c["loop"].as_bool().unwrap_or(false),
                length: c["length"].as_f64().unwrap_or(0.0) as f32,
                release: c["release"].as_f64().map(|v| v as f32),
                ..Default::default()
            };
            if let Some(vs) = c["velocity"].as_object() {
                for (k, v) in vs {
                    clip.vel.insert(k.clone(), (v["right"].as_f64().unwrap_or(0.0) as f32, v["forward"].as_f64().unwrap_or(0.0) as f32));
                }
                if let Some((_, v)) = vs.iter().next() {
                    clip.first_vel = (v["right"].as_f64().unwrap_or(0.0) as f32, v["forward"].as_f64().unwrap_or(0.0) as f32);
                }
            }
            db.index.insert(name.clone(), db.names.len());
            db.names.push(name.clone());
            db.clips.push(clip);
        }
        db
    }
    pub fn id(&self, name: &str) -> Option<usize> {
        self.index.get(name).copied().or_else(|| self.names.iter().position(|n| n.starts_with(name)))
    }
    pub fn has(&self, name: &str) -> bool {
        self.index.contains_key(name)
    }
    pub fn release(&self, id: usize) -> f32 {
        self.clips[id].release.unwrap_or(0.0)
    }
}

#[derive(Clone, Debug)]
pub struct Loco {
    pub pts: Vec<(Vec2, usize)>,
    tris: Vec<[usize; 3]>,
    pub run_speed: f32,
}

const SPACE_MIN: Vec2 = Vec2::new(-4.0, -3.0);
const SPACE_MAX: Vec2 = Vec2::new(4.0, 8.0);

impl Loco {
    pub fn new(db: &ClipDb, variant: &str) -> Loco {
        let mut pts = vec![];
        let mut run_speed = 1.0f32;
        for (ci, c) in db.clips.iter().enumerate() {
            if !c.looped || db.names[ci] == "mark" {
                continue;
            }
            let v = c.vel.get(variant).copied().unwrap_or(c.first_vel);
            let mut p = Vec2::new(v.0, v.1);
            if db.names[ci] == "idle" {
                p = Vec2::ZERO;
            }
            if p.y > run_speed {
                run_speed = p.y;
            }
            pts.push((p, ci));
        }
        let n = pts.len();
        let mut tris = vec![];
        for i in 0..n {
            for j in i + 1..n {
                for k in j + 1..n {
                    let (a, b, c) = (pts[i].0, pts[j].0, pts[k].0);
                    let area = (b - a).perp_dot(c - a);
                    if area.abs() < 1e-5 {
                        continue;
                    }
                    if (0..n).filter(|&m| m != i && m != j && m != k).all(|m| !in_circumcircle(a, b, c, pts[m].0)) {
                        tris.push([i, j, k]);
                    }
                }
            }
        }
        Loco { pts, tris, run_speed }
    }

    pub fn weights(&self, at: Vec2) -> Vec<(usize, f32)> {
        let p = at.clamp(SPACE_MIN, SPACE_MAX);
        for t in &self.tris {
            let (a, b, c) = (self.pts[t[0]].0, self.pts[t[1]].0, self.pts[t[2]].0);
            let d = (b - a).perp_dot(c - a);
            let wb = (p - a).perp_dot(c - a) / d;
            let wc = (b - a).perp_dot(p - a) / d;
            let wa = 1.0 - wb - wc;
            if wa >= -1e-5 && wb >= -1e-5 && wc >= -1e-5 {
                return vec![(self.pts[t[0]].1, wa.max(0.0)), (self.pts[t[1]].1, wb.max(0.0)), (self.pts[t[2]].1, wc.max(0.0))];
            }
        }
        let mut best = (f32::MAX, 0usize, 0usize, 0.0f32);
        for t in &self.tris {
            for (u, v) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                let (a, b) = (self.pts[u].0, self.pts[v].0);
                let ab = b - a;
                let s = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
                let d = (a + ab * s).distance_squared(p);
                if d < best.0 {
                    best = (d, u, v, s);
                }
            }
        }
        if best.0 == f32::MAX {
            return self.pts.first().map(|p| vec![(p.1, 1.0)]).unwrap_or_default();
        }
        vec![(self.pts[best.1].1, 1.0 - best.3), (self.pts[best.2].1, best.3)]
    }

    pub fn covered(&self, at: Vec2) -> Vec2 {
        let mut v = Vec2::ZERO;
        for (ci, w) in self.weights(at) {
            if let Some(p) = self.pts.iter().find(|p| p.1 == ci) {
                v += p.0 * w;
            }
        }
        v
    }
}

fn in_circumcircle(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let (ax, ay, bx, by, cx, cy) = (a.x - d.x, a.y - d.y, b.x - d.x, b.y - d.y, c.x - d.x, c.y - d.y);
    let det = (ax * ax + ay * ay) * (bx * cy - cx * by) - (bx * bx + by * by) * (ax * cy - cx * ay)
        + (cx * cx + cy * cy) * (ax * by - bx * ay);
    let orient = (b - a).perp_dot(c - a);
    (if orient > 0.0 { det } else { -det }) > 1e-6
}

#[derive(Clone, Debug, Default)]
pub struct OneShot {
    pub active: bool,
    fading_out: bool,
    pub amount: f32,
    pub clip: usize,
    pub time: f32,
    pub rate: f32,
    pub looped: bool,
    pub fade_in: f32,
    pub fade_out: f32,
}

impl OneShot {
    pub fn new(fade_in: f32, fade_out: f32) -> OneShot {
        OneShot { fade_in, fade_out, rate: 1.0, ..Default::default() }
    }
    pub fn fire(&mut self, clip: usize, at: f32, rate: f32) {
        self.active = true;
        self.fading_out = false;
        self.clip = clip;
        self.time = at;
        self.rate = rate;
    }
    pub fn fade_out_now(&mut self) {
        if self.active {
            self.fading_out = true;
        }
    }
    pub fn step(&mut self, dt: f32, len: f32) {
        if !self.active {
            return;
        }
        self.time += dt * self.rate;
        if self.looped && len > 0.0 {
            self.time = self.time.rem_euclid(len);
        } else if self.time > len {
            self.time = len;
        }
        if self.fading_out {
            self.amount -= dt / self.fade_out.max(1e-4);
            if self.amount <= 0.0 {
                self.amount = 0.0;
                self.active = false;
                self.fading_out = false;
            }
        } else {
            self.amount = (self.amount + dt / self.fade_in.max(1e-4)).min(1.0);
            if !self.looped && self.rate > 0.0 && len - self.time <= self.fade_out {
                self.fading_out = true;
            }
        }
    }
    pub fn weight(&self) -> f32 {
        if self.active { self.amount } else { 0.0 }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PoseClip {
    pub clip: usize,
    pub weight: f32,
    pub time: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Inputs {
    pub look: Vec3,
    pub step: Vec3,
    pub crouch: f32,
    pub face_dir: Vec3,
    pub mark_pose: MarkPose,
    pub thrower: Option<Vec3>,
    pub thrower_move: bool,
    pub disc_at: Vec3,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum MarkPose {
    #[default]
    None,
    Tight,
    DenyHigh,
}

#[derive(Clone, Debug, Default)]
pub struct PlayerView {
    pub pos: Vec3,
    pub vel: Vec3,
    pub role: String,
    pub zone_role: String,
    pub cheer: String,
    pub cheer_n: i64,
    pub cheer_face: Vec3,
    pub plant: i64,
    pub drive: i64,
    pub plant_way: Vec3,
    pub lift: f32,
    pub burst: f32,
    pub benched: bool,
    pub height: f32,
    pub lefty: bool,
    pub nerves: f32,
    pub slump: f32,
    pub crouch: f32,
}

pub struct AthleteState {
    pub variant: String,
    pub team: usize,
    pub number: i64,
    pub kit: Kit,
    pub loco: Loco,
    pub drawn_h: f32,
    pub body_k: f32,
    pub lefty: bool,
    pub model_top: f32,
    pub pos: Vec3,
    pub prev_pos: Vec3,
    pub yaw: f32,
    pub visible: bool,
    drawn_step: Vec3,
    lift: f32,
    pub throw: OneShot,
    pub catch: OneShot,
    pub mv: OneShot,
    pub stance: f32,
    pub drop: f32,
    pub adj: crate::adjust::AdjustIn,
    loco_clock: Vec<f32>,
    stance_clock: f32,
    loco_b: Vec2,
    loco_s: f32,
    pub throwing: String,
    pub throw_clock: f32,
    throw_rate: f32,
    throw_wait: f32,
    pub throw_heading: Vec3,
    fake_stop: f32,
    cheer_seen: i64,
    cheer_hold: f32,
    pub cheering: bool,
    pub dive_lock: f32,
    pub catching: f32,
    pub catch_clip: String,
    plant_seen: i64,
    drive_seen: i64,
    move_left: f32,
    move_kind: String,
    move_face: Vec3,
    rng: u32,
    c_mark: Option<usize>,
    pub guard: f32,
    guard_t: f32,
    thrust_clock: f32,
    thrust_seen: bool,
}

fn atan2_xz(v: Vec3) -> f32 {
    v.x.atan2(v.z)
}

impl AthleteState {
    pub fn new(db: &ClipDb, variant: &str, team: usize, number: i64, height: f32, lefty: bool, seed: u32) -> AthleteState {
        let throw = OneShot::new(0.08, 0.35);
        let mut catch = OneShot::new(0.06, 0.25);
        catch.rate = 1.0;
        AthleteState {
            variant: variant.to_string(),
            team,
            number,
            kit: KITS[team.min(1)],
            loco: Loco::new(db, variant),
            drawn_h: height,
            body_k: 1.0,
            lefty,
            model_top: 0.0,
            pos: Vec3::ZERO,
            prev_pos: Vec3::ZERO,
            yaw: 0.0,
            visible: true,
            drawn_step: Vec3::ZERO,
            lift: 0.0,
            throw,
            catch,
            mv: OneShot::new(MOVE_FADE_IN, MOVE_FADE_OUT),
            stance: 0.0,
            drop: 0.0,
            adj: crate::adjust::AdjustIn { body_k: 1.0, ..Default::default() },
            loco_clock: vec![0.0; db.names.len()],
            stance_clock: 0.0,
            loco_b: Vec2::ZERO,
            loco_s: 1.0,
            throwing: String::new(),
            throw_clock: 0.0,
            throw_rate: 1.0,
            throw_wait: 0.0,
            throw_heading: Vec3::ZERO,
            fake_stop: -1.0,
            cheer_seen: 0,
            cheer_hold: -1.0,
            cheering: false,
            dive_lock: 0.0,
            catching: 0.0,
            catch_clip: String::new(),
            plant_seen: 0,
            drive_seen: 0,
            move_left: 0.0,
            move_kind: String::new(),
            move_face: Vec3::ZERO,
            rng: seed.wrapping_mul(2654435761).wrapping_add(12345),
            c_mark: db.id("mark"),
            guard: 0.0,
            guard_t: 0.0,
            thrust_clock: -1.0,
            thrust_seen: false,
        }
    }

    fn rand(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rng >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn set_body(&mut self, height: f32, lefty: bool) {
        self.body_k = if self.model_top > 1.0 { height / self.model_top } else { 1.0 };
        self.drawn_h = height;
        self.lefty = lefty;
    }

    pub fn is_throwing(&self) -> bool {
        self.throw.active
    }

    pub fn update(&mut self, db: &ClipDb, p: &PlayerView, inp: &Inputs, dt: f32) {
        let mut step = inp.step;
        let mut crouch = inp.crouch;
        self.prev_pos = self.pos;
        if p.cheer_n != self.cheer_seen {
            self.cheer_seen = p.cheer_n;
            self.start_cheer(db, &p.cheer, p.cheer_face, p.pos);
        }
        self.throw_clock += dt * self.throw_rate;
        self.adj.reach.clock = self.throw_clock;
        self.adj.reach.finish();
        if self.cheer_hold >= 0.0 && self.throw_clock >= self.cheer_hold {
            self.cheer_hold = -1.0;
            let lp = cheer_loop(&self.throwing);
            if !self.cheer_loop(db, lp) {
                self.throw.rate = 0.0;
            }
        }
        self.lift += (p.lift - self.lift) * (1.0 - (-5.0 * dt).exp());
        let to_thrower = inp.thrower.map(|t| Vec3::new(t.x - p.pos.x, 0.0, t.z - p.pos.z)).unwrap_or(Vec3::ZERO);
        let shuffle = p.role == "mark" && !self.is_throwing() && to_thrower.length() > 0.1 && to_thrower.length() < MARK_FACE_RANGE;
        self.move_cues(db, p, dt, shuffle);
        if self.throw_wait > 0.0 {
            self.throw_wait -= dt;
            if self.throw_wait <= 0.0 {
                self.fire_throw(db, 0.0);
            }
        }
        if self.fake_stop >= 0.0 {
            self.fake_stop -= dt;
            if self.fake_stop < 0.0 {
                self.throw_wait = 0.0;
                self.throw.rate = 0.0;
                self.throw.fade_out_now();
            }
        }
        self.catching += dt;
        self.dive_lock = (self.dive_lock - dt).max(0.0);
        let facing = self.throw_heading != Vec3::ZERO && self.is_throwing();
        if !facing && self.throw_heading != Vec3::ZERO && self.throw_clock > 0.5 {
            self.throw_heading = Vec3::ZERO;
        }
        if facing {
            step = Vec3::ZERO;
            crouch = 0.0;
        }
        self.drawn_step = self.drawn_step.lerp(step, 1.0 - (-14.0 * dt).exp());
        self.pos = Vec3::new(p.pos.x + self.drawn_step.x, self.lift, p.pos.z + self.drawn_step.z);
        let v = Vec3::new(p.vel.x, 0.0, p.vel.z);
        let speed = v.length();
        let mut want = self.yaw;
        if facing {
            want = atan2_xz(self.throw_heading);
        } else if speed > FACE_MOVE {
            want = atan2_xz(v);
        } else {
            let to = Vec3::new(inp.look.x - p.pos.x, 0.0, inp.look.z - p.pos.z);
            if to.length() > 0.5 {
                want = atan2_xz(to);
            } else if speed > 0.3 {
                want = atan2_xz(v);
            }
        }
        if self.move_left > 0.0 && !facing {
            if self.move_kind == "plant" && self.move_face != Vec3::ZERO {
                want = atan2_xz(self.move_face);
            } else if self.move_kind == "drive" && speed > 0.3 {
                want = atan2_xz(v);
            }
        }
        if shuffle {
            want = atan2_xz(to_thrower);
        }
        if inp.face_dir != Vec3::ZERO && !facing {
            want = atan2_xz(inp.face_dir);
        }
        let d = wrap_pi(want - self.yaw);
        if self.dive_lock <= 0.0 {
            self.yaw += d.clamp(-TURN_RATE * dt, TURN_RATE * dt);
            self.yaw = wrap_pi(self.yaw);
        }
        let (sy, cy) = self.yaw.sin_cos();
        let f = Vec3::new(sy, 0.0, cy);
        let r = Vec3::new(-cy, 0.0, sy);
        let mut b = Vec2::new(v.dot(r), v.dot(f));
        let mut s = 1.0;
        if b.length() > self.loco.run_speed {
            s = b.length() / self.loco.run_speed;
            b /= s;
        }
        if shuffle {
            let raw = Vec2::new(v.dot(r), v.dot(f));
            let cov = self.loco.covered(raw).length();
            if cov > 0.3 && raw.length() > cov {
                b = raw;
                s = (raw.length() / cov).min(SHUFFLE_RATE_MAX);
            }
        }
        self.loco_b = b;
        self.loco_s = s;
        let mut want_stance = 0.0;
        let cup = p.role == "zone" && p.zone_role == "cup";
        if p.role == "mark" || cup {
            want_stance = (1.0 - speed / STANCE_STILL).clamp(0.0, 1.0);
        }
        let mut mark_drop = MARK_DROP;
        if p.role == "mark" && inp.mark_pose == MarkPose::Tight {
            mark_drop = TIGHT_DROP;
        } else if p.role == "mark" && inp.mark_pose == MarkPose::DenyHigh {
            want_stance = want_stance.min(UPRIGHT);
            mark_drop = DENY_DROP;
        }
        let mut want_drop = 0.0;
        if p.role == "mark" {
            want_drop = mark_drop * want_stance;
        } else if cup {
            want_drop = CUP_DROP * want_stance;
        }
        want_drop = want_drop.max(LUNGE_DROP * crouch.clamp(0.0, 1.0));
        want_drop = want_drop.max(CUT_DROP * p.crouch.clamp(0.0, 1.0));
        if p.burst > 0.0 {
            want_drop = want_drop.max(DRIVE_DROP);
        }
        if !self.cheering && p.cheer.is_empty() && !p.benched && speed < READY_SPEED {
            want_drop = want_drop.max(READY_DROP * (1.0 - speed / READY_SPEED));
        }
        if self.is_throwing() || self.catching < 0.6 || self.dive_lock > 0.0 {
            want_drop = 0.0;
        }
        let guarding = shuffle && !self.cheering && p.cheer.is_empty() && self.catching >= 0.6 && self.dive_lock <= 0.0;
        self.guard = move_toward(self.guard, if guarding { 1.0 } else { 0.0 }, dt / GUARD_EASE);
        self.guard_t += dt;
        if inp.thrower_move && !self.thrust_seen && guarding {
            self.thrust_clock = 0.0;
        }
        self.thrust_seen = inp.thrower_move;
        let thrust = if self.thrust_clock >= 0.0 && self.thrust_clock < THRUST_TIME {
            self.thrust_clock += dt;
            (std::f32::consts::PI * (self.thrust_clock / THRUST_TIME).min(1.0)).sin().max(0.0)
        } else {
            self.thrust_clock = -1.0;
            0.0
        };
        let high = inp.mark_pose == MarkPose::DenyHigh;
        let stance_in = crate::mark_stance::StanceIn {
            w: self.guard,
            t: self.guard_t,
            right_high: self.number % 2 == 0,
            high,
            thrust: thrust * self.guard,
            thrust_at: inp.disc_at,
        };
        if self.guard > 0.0 && !self.is_throwing() && self.catching >= 0.6 && self.dive_lock <= 0.0 && !crate::adjust::off("stance") {
            let base = if high { DENY_DROP } else { GUARD_MOVE_DROP };
            want_drop = want_drop.max(base * self.guard) + crate::mark_stance::bob(&stance_in);
        }
        let ease = if p.crouch > 0.05 { CUT_DROP_EASE } else { DROP_EASE };
        self.drop = move_toward(self.drop, want_drop * self.body_k, ease * dt);
        want_stance = want_stance.max(crouch.clamp(0.0, 1.0));
        self.stance = move_toward(self.stance, want_stance, STANCE_EASE * dt);
        self.step_layers(db, dt);
        self.adj.drop = self.drop;
        self.adj.nerves = p.nerves;
        self.adj.slump = p.slump;
        self.adj.body_k = self.body_k;
        self.adj.throw_clock = self.throw_clock;
        let thr = self.is_throwing();
        self.adj.owf = thr && (self.throwing == "forehand_bounce" || self.throwing == "forehand_bounce_full");
        self.adj.left_throwing = thr && self.throwing == "lefty_forehand";
        self.adj.catch_w = self.catch.weight();
        self.adj.stance = stance_in;
    }

    fn step_layers(&mut self, db: &ClipDb, dt: f32) {
        for (ci, w) in self.loco.weights(self.loco_b) {
            if w > 1e-4 {
                let len = db.clips[ci].length.max(1e-3);
                self.loco_clock[ci] = (self.loco_clock[ci] + dt * self.loco_s).rem_euclid(len);
            }
        }
        if self.stance > 1e-4 {
            if let Some(m) = self.c_mark {
                self.stance_clock = (self.stance_clock + dt).rem_euclid(db.clips[m].length.max(1e-3));
            }
        }
        let tl = db.clips.get(self.throw.clip).map(|c| c.length).unwrap_or(0.0);
        self.throw.step(dt, tl);
        let ml = db.clips.get(self.mv.clip).map(|c| c.length).unwrap_or(0.0);
        self.mv.step(dt, ml);
        let cl = db.clips.get(self.catch.clip).map(|c| c.length).unwrap_or(0.0);
        self.catch.step(dt, cl);
    }

    pub fn pose(&self, db: &ClipDb, out: &mut Vec<PoseClip>) {
        out.clear();
        let c = self.catch.weight();
        let t = self.throw.weight();
        let s = self.stance;
        let m = self.mv.weight();
        let keep = |x: f32| x.max(1e-4);
        let w_catch = c;
        let w_throw = t * (1.0 - c);
        let w_stance = s * (1.0 - t) * keep(1.0 - c);
        let w_move = m * (1.0 - s) * (1.0 - t) * keep(1.0 - c);
        let w_loco = keep(1.0 - m) * (1.0 - s) * (1.0 - t) * keep(1.0 - c);
        for (ci, w) in self.loco.weights(self.loco_b) {
            if w * w_loco > 1e-4 {
                out.push(PoseClip { clip: ci, weight: w * w_loco, time: self.loco_clock[ci] });
            }
        }
        if let Some(mk) = self.c_mark {
            if w_stance > 1e-4 {
                out.push(PoseClip { clip: mk, weight: w_stance, time: self.stance_clock });
            }
        }
        let mut push = |o: &OneShot, w: f32| {
            if w > 1e-4 && o.clip < db.clips.len() {
                out.push(PoseClip { clip: o.clip, weight: w, time: o.time.clamp(0.0, db.clips[o.clip].length) });
            }
        };
        push(&self.mv, w_move);
        push(&self.throw, w_throw);
        push(&self.catch, w_catch);
        if out.is_empty() {
            if let Some(i) = db.id("idle") {
                out.push(PoseClip { clip: i, weight: 1.0, time: 0.0 });
            }
        }
    }

    fn move_cues(&mut self, db: &ClipDb, p: &PlayerView, dt: f32, shuffle: bool) {
        self.move_left -= dt;
        if db.id("plant").is_none() || db.id("drive").is_none() {
            return;
        }
        if shuffle && self.move_left > 0.0 {
            self.move_left = 0.0;
            self.mv.fade_out_now();
        }
        let busy = self.is_throwing() || !p.cheer.is_empty() || self.catching < 0.4 || shuffle;
        if p.plant != self.plant_seen {
            self.plant_seen = p.plant;
            if !busy {
                self.start_move(db, "plant", p.plant_way);
            }
        }
        if p.drive != self.drive_seen {
            self.drive_seen = p.drive;
            if !busy {
                let d_kind = if DEF_ROLES.contains(&p.role.as_str()) && db.has("def_drive") { "def_drive" } else { "drive" };
                self.start_move(db, d_kind, Vec3::ZERO);
            }
        }
    }

    fn start_move(&mut self, db: &ClipDb, kind: &str, face: Vec3) {
        let Some(id) = db.id(kind) else { return };
        self.mv.fire(id, 0.0, 1.0);
        if cue_log() {
            eprintln!("cue t={} {} #{} move {kind}", TICK.load(std::sync::atomic::Ordering::Relaxed), self.variant, self.number);
        }
        self.move_kind = kind.to_string();
        self.move_face = face;
        self.move_left = db.clips[id].length;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn start_throw(&mut self, db: &ClipDb, kind: &str, lead: f32, release_point: Option<Vec3>, heading: Vec3, pivot: Option<Vec3>,
        is_fake: bool, step_out: bool) {
        self.fake_stop = -1.0;
        let options = throw_clips(kind);
        let mut clip: &str = options[(self.rand() * options.len() as f32) as usize % options.len()];
        let full = full_clip(kind);
        if !full.is_empty() {
            if let Some(fid) = db.id(full) {
                if lead >= db.release(fid) - FULL_MARGIN {
                    clip = full;
                }
            }
        }
        if is_fake && kind == "forehand" {
            clip = "forehand_fake";
        }
        let hd = Vec3::new(heading.x, 0.0, heading.z);
        let mut step_part = 1.0;
        let step_full = release_forward(kind) * self.body_k;
        if step_full > 0.0 {
            if let Some(rp) = release_point {
                if heading.length() > 0.01 {
                    step_part = (rp - pivot.unwrap_or(self.pos)).dot(hd.normalize()) / step_full;
                }
            }
        }
        if clip == "backhand_keyed" && step_part < STEP_NEEDED {
            clip = ["backhand", "backhand2", "backhand_v"][(self.rand() * 3.0) as usize % 3];
        }
        if step_out && kind == "forehand" && !is_fake && step_part >= STEP_NEEDED && db.has(STEP_OUT_CLIP) {
            clip = STEP_OUT_CLIP;
        }
        self.throw_heading = if FACE_THROW.contains(&clip) && heading.length() > 0.01 { hd.normalize() } else { Vec3::ZERO };
        let Some(id) = db.id(clip) else { return };
        let rel = db.release(id);
        if cue_log() {
            eprintln!("cue t={} {} #{} throw {kind} -> clip {clip} lead {lead:.2} rel {rel:.2} fake {is_fake}", TICK.load(std::sync::atomic::Ordering::Relaxed), self.variant, self.number);
        }
        self.throw.clip = id;
        self.throw.looped = false;
        self.throwing = clip.to_string();
        self.throw_rate = 1.0;
        if lead > rel && !is_fake && rel > 0.05 {
            self.throw_rate = rel / lead;
            self.throw_wait = 0.0;
            self.throw_clock = 0.0;
            self.fire_throw(db, 0.0);
        } else {
            self.throw_wait = (lead - rel).max(0.0);
            self.throw_clock = rel - lead;
            if self.throw_wait <= 0.0 {
                self.fire_throw(db, (rel - lead).max(0.0));
            }
        }
        let r = &mut self.adj.reach;
        r.clock = self.throw_clock;
        r.own_windup = FACE_THROW.contains(&clip);
        r.clip_reaches = FACE_THROW.contains(&clip) && step_part >= STEP_NEEDED;
        r.flick = clip == "forehand" || clip == "forehand_full";
        let high_rel = release_point.is_some_and(|rp| rp.y - self.pos.y > FREE_ARM_TOP * self.body_k);
        r.free_arm = matches!(clip, "backhand_keyed" | "backhand_full" | "forehand" | "forehand_full") && step_part >= STEP_NEEDED && !high_rel;
        match release_point {
            Some(rp) if !crate::adjust::off("reach") => {
                let (trails, _, _) = crate::hand_reach::kind_flags(kind);
                let mut to_middle = crate::grip::GRIP_DIST * self.body_k + if trails { -crate::grip::DISC_R } else { crate::grip::DISC_R };
                if clip == "forehand_bounce" || clip == "forehand_bounce_full" {
                    to_middle = crate::grip::OWF_GRIP * self.body_k;
                }
                r.reach(rp, rel, clip == "lefty_forehand", kind, heading, to_middle, self.lefty);
            }
            _ => r.clear(),
        }
    }

    fn fire_throw(&mut self, db: &ClipDb, at: f32) {
        let _ = db;
        self.throw.fire(self.throw.clip, at, self.throw_rate);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn start_fake(&mut self, db: &ClipDb, kind: &str, lead: f32, release_point: Vec3, heading: Vec3, short: f32, pivot: Vec3) {
        self.start_throw(db, kind, lead, Some(release_point), heading, Some(pivot), true, false);
        self.fake_stop = (lead - short).max(0.05);
        if self.adj.reach.aim.is_some() {
            self.adj.reach.stop_at = self.adj.reach.rel_at - short;
        }
    }

    pub fn throw_now(&mut self, db: &ClipDb, kind: &str) {
        self.start_throw(db, kind, THROW_LEAD, None, Vec3::ZERO, None, false, false);
    }

    pub fn start_cheer(&mut self, db: &ClipDb, clip: &str, face: Vec3, at: Vec3) {
        if clip.is_empty() || !db.has(clip) {
            if self.cheering {
                self.cheering = false;
                self.cheer_hold = -1.0;
                self.dive_lock = 0.0;
                self.throw.rate = 1.0;
                self.throw.fade_out_now();
            }
            return;
        }
        if face.x.is_finite() {
            let to = Vec3::new(face.x - at.x, 0.0, face.z - at.z);
            if to.length() > 0.05 {
                self.yaw = atan2_xz(to);
            }
        }
        self.start_throw(db, clip, 0.0, None, Vec3::ZERO, None, false, false);
        self.throw_heading = Vec3::ZERO;
        self.cheering = true;
        self.dive_lock = 1e6;
        if CHEER_LOOPED.contains(&clip) {
            self.throw.looped = true;
            self.cheer_hold = -1.0;
            return;
        }
        let id = db.id(clip).unwrap();
        self.cheer_hold = (db.clips[id].length - CHEER_HOLD_BACK).max(0.0);
    }

    fn cheer_loop(&mut self, db: &ClipDb, lp: &str) -> bool {
        if lp.is_empty() || !db.has(lp) {
            return false;
        }
        let id = db.id(lp).unwrap();
        self.throw.clip = id;
        self.throw.looped = true;
        self.throwing = lp.to_string();
        self.throw.time = 0.0;
        self.throw.rate = 1.0;
        true
    }

    pub fn start_catch(&mut self, db: &ClipDb, lead: f32, height: f32, easy: bool) {
        let mut clip = "catch";
        if easy && height >= EASY_LOW * self.drawn_h && height <= EASY_HIGH * self.drawn_h {
            clip = "catch";
        } else if height >= CATCH_HIGH_FROM * self.drawn_h {
            clip = if height > self.drawn_h + 0.1 && self.rand() < 0.5 { "catch_high" } else { "catch_high2" };
        } else if height < CATCH_LOW_BELOW * self.drawn_h {
            clip = "catch_low";
        }
        if !db.has(clip) {
            clip = "catch";
        }
        let Some(id) = db.id(clip) else { return };
        if cue_log() {
            eprintln!("cue t={} {} #{} catch height {height:.2} lead {lead:.2} easy {easy} -> {clip}", TICK.load(std::sync::atomic::Ordering::Relaxed), self.variant, self.number);
        }
        self.catch_clip = clip.to_string();
        let rel = db.release(id);
        self.catch.looped = false;
        self.catch.fire(id, (rel - lead).max(0.0), 1.0);
        self.catching = 0.0;
    }

    pub fn dive_toward(&mut self, db: &ClipDb, target: Vec3, lead: f32) {
        let to = Vec3::new(target.x - self.pos.x, 0.0, target.z - self.pos.z);
        if to.length() > 0.1 {
            self.yaw = atan2_xz(to);
        }
        self.dive_lock = db.id("layout").map(|i| db.clips[i].length).unwrap_or(1.5);
        self.start_throw(db, "layout", lead, None, Vec3::ZERO, None, false, false);
    }
}

pub static TICK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn cue_log() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VU_CUE_LOG").is_ok())
}

pub fn wrap_pi(a: f32) -> f32 {
    let two = std::f32::consts::TAU;
    let mut x = (a + std::f32::consts::PI).rem_euclid(two) - std::f32::consts::PI;
    if x == -std::f32::consts::PI && a > 0.0 {
        x = std::f32::consts::PI;
    }
    x
}

fn move_toward(from: f32, to: f32, delta: f32) -> f32 {
    if (to - from).abs() <= delta { to } else { from + (to - from).signum() * delta }
}

pub fn assets_dir() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("VU_ASSETS") {
        return p.into();
    }
    let exe = std::env::current_exe().ok();
    if let Some(d) = exe.as_ref().and_then(|e| e.parent().map(|p| p.join("assets"))) {
        if d.join("players/clips.json").exists() {
            return d;
        }
    }
    if let Some(built) = exe.as_ref().and_then(|e| e.ancestors().nth(4).map(|c| c.join("assets"))) {
        if built.join("players/clips.json").exists() {
            return built.canonicalize().unwrap_or(built);
        }
    }
    "assets".into()
}

#[cfg(test)]
mod mark_shuffle_tests {
    use super::*;

    fn db() -> ClipDb {
        ClipDb::load(&assets_dir().join("players/clips.json"))
    }

    fn off_deg(a: &AthleteState, at: Vec3) -> f32 {
        let to = Vec3::new(at.x - a.pos.x, 0.0, at.z - a.pos.z).normalize();
        let f = Vec3::new(a.yaw.sin(), 0.0, a.yaw.cos());
        f.dot(to).clamp(-1.0, 1.0).acos().to_degrees()
    }

    fn drive(role: &str, legs: &[(Vec3, f32)], thrower: Vec3, mut each: impl FnMut(&AthleteState, Vec3)) {
        let db = db();
        let mut a = AthleteState::new(&db, "w1", 1, 7, 1.7, false, 3);
        let mut p = PlayerView { role: role.to_string(), height: 1.7, ..Default::default() };
        a.yaw = atan2_xz(thrower - p.pos);
        let dt = 1.0 / 120.0;
        for (k, &(vel, secs)) in legs.iter().enumerate() {
            if k > 0 {
                p.plant += 1;
                p.plant_way = legs[k - 1].0.normalize_or_zero();
            }
            p.vel = vel;
            for _ in 0..(secs / dt) as usize {
                p.pos += vel * dt;
                let inp = Inputs { look: thrower + Vec3::Y, thrower: if role == "mark" { Some(thrower) } else { None }, ..Default::default() };
                a.update(&db, &p, &inp, dt);
                each(&a, vel);
            }
        }
    }

    #[test]
    fn fast_mark_faces_the_thrower() {
        let thrower = Vec3::new(0.0, 0.0, 2.5);
        let legs = [
            (Vec3::new(5.0, 0.0, 0.0), 0.6),
            (Vec3::new(3.0, 0.0, -3.0), 0.3),
            (Vec3::new(-5.5, 0.0, 1.0), 0.7),
            (Vec3::ZERO, 1.0),
        ];
        let (mut worst, mut fast_n, mut side_n) = (0.0f32, 0, 0);
        drive("mark", &legs, thrower, |a, vel| {
            worst = worst.max(off_deg(a, thrower));
            let closing = vel.dot(thrower - a.pos) > 0.0;
            if vel.length() > FACE_MOVE && !closing {
                fast_n += 1;
                if a.loco_b.y <= a.loco_b.x.abs() {
                    side_n += 1;
                }
            }
        });
        eprintln!("mark: worst {worst:.1} deg off the thrower; shuffling {side_n}/{fast_n} fast ticks");
        assert!(worst <= 60.0, "the mark turned {worst:.1} deg from the thrower");
        assert!(fast_n > 80 && side_n == fast_n, "the mark ran forward: shuffling {side_n}/{fast_n}");
    }

    #[test]
    fn running_defender_unchanged() {
        let thrower = Vec3::new(0.0, 0.0, 2.5);
        let legs = [(Vec3::new(5.0, 0.0, 0.0), 0.6), (Vec3::ZERO, 0.15)];
        let mut yaws = vec![];
        drive("guard", &legs, thrower, |a, _| yaws.push(a.yaw));
        let run_end = yaws[(0.6 * 120.0) as usize - 2];
        let brake = *yaws.last().unwrap();
        eprintln!("guard: yaw {:.1} deg at the run's end, {:.1} deg braking", run_end.to_degrees(), brake.to_degrees());
        assert!((run_end - std::f32::consts::FRAC_PI_2).abs() < 0.1, "the guard's run yaw {run_end}");
        assert!((brake - std::f32::consts::FRAC_PI_2).abs() < 0.15, "the guard's braking yaw {brake}");
    }

    fn hold(role: &str, pos: Vec3, vel: Vec3, thrower: Vec3, secs: f32, mv: impl Fn(f32) -> bool) -> (AthleteState, f32, f32) {
        let db = db();
        let mut a = AthleteState::new(&db, "w1", 1, 7, 1.7, false, 3);
        let mut p = PlayerView { role: role.to_string(), height: 1.7, pos, vel, ..Default::default() };
        let dt = 1.0 / 120.0;
        let warm = PlayerView { role: "guard".into(), ..p.clone() };
        for _ in 0..84 {
            a.update(&db, &warm, &Inputs { look: thrower + Vec3::Y, ..Default::default() }, dt);
        }
        let (mut min_drop, mut max_thrust) = (f32::MAX, 0.0f32);
        let mut t = 0.0;
        while t < secs {
            p.pos += vel * dt;
            let th = if role == "mark" { Some(thrower) } else { None };
            let inp = Inputs { look: thrower + Vec3::Y, thrower: th, thrower_move: mv(t), disc_at: thrower + Vec3::new(0.3, 1.0, 0.0), ..Default::default() };
            a.update(&db, &p, &inp, dt);
            t += dt;
            if t > secs - 0.3 {
                min_drop = min_drop.min(a.drop);
            }
            max_thrust = max_thrust.max(a.adj.stance.thrust);
        }
        (a, min_drop, max_thrust)
    }

    #[test]
    fn the_guarding_mark_takes_her_stance_the_others_do_not() {
        let thr = Vec3::new(0.0, 0.0, 1.0);
        let (a, drop, _) = hold("mark", Vec3::ZERO, Vec3::ZERO, thr, 1.0, |_| false);
        assert!((a.adj.stance.w - 1.0).abs() < 1e-4, "standing mark: stance {}", a.adj.stance.w);
        assert!(drop >= MARK_DROP * 0.9, "standing mark: knees bent, hips {drop:.3} m down");
        let (a, drop, _) = hold("mark", Vec3::ZERO, Vec3::new(3.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), 0.8, |_| false);
        assert!((a.adj.stance.w - 1.0).abs() < 1e-4, "shuffling mark: stance {}", a.adj.stance.w);
        assert!(drop >= GUARD_MOVE_DROP * 0.9, "shuffling mark: hips {drop:.3} m down");
        let (a, _, _) = hold("guard", Vec3::ZERO, Vec3::ZERO, thr, 1.0, |_| false);
        assert_eq!(a.adj.stance.w, 0.0, "a guard has no mark stance");
        let far = Vec3::new(0.0, 0.0, MARK_FACE_RANGE + 1.0);
        let (a, _, _) = hold("mark", Vec3::ZERO, Vec3::ZERO, far, 1.0, |_| false);
        assert_eq!(a.adj.stance.w, 0.0, "a mark out of range has no stance");
        let (a, _, _) = hold("cut", Vec3::ZERO, Vec3::ZERO, thr, 1.0, |_| false);
        assert_eq!(a.adj.stance.w, 0.0);
    }

    #[test]
    fn the_stance_blends_in() {
        let thr = Vec3::new(0.0, 0.0, 1.0);
        let (a, _, _) = hold("mark", Vec3::ZERO, Vec3::ZERO, thr, GUARD_EASE * 0.5, |_| false);
        let w = a.adj.stance.w;
        assert!(w > 0.3 && w < 0.7, "half way in after half the ease: {w}");
    }

    #[test]
    fn a_fake_draws_the_hand() {
        let thr = Vec3::new(0.0, 0.0, 1.0);
        let (_, _, quiet) = hold("mark", Vec3::ZERO, Vec3::ZERO, thr, 1.5, |_| false);
        assert_eq!(quiet, 0.0);
        let (a, _, peak) = hold("mark", Vec3::ZERO, Vec3::ZERO, thr, 1.5, |t| (0.8..1.0).contains(&t));
        assert!(peak > 0.9, "the dart's peak {peak}");
        assert_eq!(a.adj.stance.thrust, 0.0, "over after THRUST_TIME");
    }
}
