// SPDX-License-Identifier: MPL-2.0

use crate::disc_flight::{self as df, State};
use crate::field;
use crate::player_state::{self, PlayerState};
use crate::release::Release;
use crate::var::{shared, Shared};
use indexmap::IndexMap;
use std::cell::RefCell;
use vu_gd::*;

pub const MAX_SPEED: f64 = 27.0;
pub const PULL_MAX_SPEED: f64 = 29.0;
pub const MAX_REACH: f64 = 45.0;
pub const MIN_SPEED: f64 = 5.0;
pub const CATCH_HEIGHT: f64 = 1.3;
pub const SOLVE_DT: f64 = 1.0 / 60.0;

pub fn kinds(kind: &str) -> Option<[f64; 5]> {
    Some(match kind {
        "backhand" => [4.0, 3.0, -12.0, 1.0, -0.4],
        "forehand" => [4.0, 3.0, 12.0, 0.9, 0.61],
        "hammer" => [25.0, 4.0, 10.0, 2.0, 0.3],
        "pull" => [13.0, 2.0, -8.0, 1.0, -0.4],
        "pull_forehand" => [13.0, 2.0, 8.0, 0.9, 0.61],
        "high_backhand" => [2.0, 3.0, -12.0, 1.5, -0.3],
        "high_forehand" => [2.0, 3.0, 12.0, 1.5, 0.4],
        "cloud" => [15.0, 5.0, -4.0, 1.5, -0.3],
        "blade" => [18.0, 4.0, -60.0, 1.2, -0.3],
        "scoober" => [30.0, 4.0, -10.0, 1.9, 0.0],
        "upside_down_backhand" => [2.0, 6.0, -75.0, 1.1, 0.61],
        "push" => [8.0, 6.0, 0.0, 1.1, 0.4],
        "lefty_forehand" => [4.0, 3.0, -12.0, 0.9, -0.7],
        "low_backhand" => [4.0, 3.0, -12.0, 0.55, -0.8],
        "low_forehand" => [4.0, 3.0, 12.0, 0.55, 0.9],
        _ => return None,
    })
}
fn kinds_get(kind: &str) -> [f64; 5] {
    kinds(kind).unwrap_or_else(|| kinds("backhand").unwrap())
}
fn release_forward_k(kind: &str) -> f64 {
    match kind {
        "backhand" => 1.0,
        "pull" => 1.0,
        "forehand" => 0.475,
        "pull_forehand" => 0.475,
        "low_forehand" => 0.7,
        _ => 0.0,
    }
}
pub const RELEASE_STEP: [f64; 2] = [7.5, 17.0];
pub fn range_of(kind: &str) -> f64 {
    match kind {
        "cloud" => 20.0,
        "blade" => 15.0,
        "scoober" => 15.0,
        "push" => 12.0,
        "lefty_forehand" => 25.0,
        "upside_down_backhand" => 25.0,
        _ => 1e9,
    }
}
pub const RANGE_WIND_K: f64 = 0.06;
pub fn range_in_wind(kind: &str, dir: Vec3) -> f64 {
    let r = range_of(kind);
    if r >= 1e8 {
        return r;
    }
    let w = st().wind;
    let flat = Vec3::new(dir.x as f64, 0.0, dir.z as f64);
    if flat.length_squared() < 1e-9 {
        return r;
    }
    let along = Vec3::new(w.x as f64, 0.0, w.z as f64).dot(flat.normalized());
    r * clampf(1.0 + RANGE_WIND_K * along, 0.5, 1.4)
}
pub fn flat_like(kind: &str) -> Option<&'static str> {
    match kind {
        "high_backhand" => Some("backhand"),
        "high_forehand" => Some("forehand"),
        "lefty_forehand" => Some("backhand"),
        "low_backhand" => Some("backhand"),
        "low_forehand" => Some("forehand"),
        _ => None,
    }
}
pub fn spin_opt(kind: &str) -> Option<f64> {
    Some(match kind {
        "backhand" => -1.0,
        "forehand" => 1.0,
        "hammer" => 1.0,
        "pull" => -1.0,
        "pull_forehand" => 1.0,
        "high_backhand" => -1.0,
        "high_forehand" => 1.0,
        "cloud" => -1.0,
        "blade" => -1.0,
        "scoober" => -1.0,
        "push" => 0.4,
        "lefty_forehand" => -1.0,
        "upside_down_backhand" => -1.0,
        "low_backhand" => -1.0,
        "low_forehand" => 1.0,
        _ => return None,
    })
}
fn spin(kind: &str) -> f64 {
    spin_opt(kind).unwrap_or_else(|| panic!("SPIN[{kind}] missing"))
}

pub const PROFILE: [[f64; 5]; 12] = [
    [8.0, 17.0, 0.0, 3.0, 0.0],
    [12.0, 19.0, 0.0, 3.0, 0.0],
    [16.0, 20.0, 0.0, -2.0, -8.0],
    [20.0, 21.0, 0.0, -6.0, 0.0],
    [22.5, 22.0, 0.0, -6.0, 0.0],
    [25.0, 20.0, 9.0, -16.0, -48.0],
    [27.5, 20.0, 9.0, -16.0, -48.0],
    [30.0, 16.0, 5.0, -8.0, -8.0],
    [32.5, 17.0, 13.0, -16.0, -16.0],
    [35.0, 18.0, 11.0, -16.0, -16.0],
    [37.5, 19.0, 11.0, -16.0, -24.0],
    [40.0, 20.0, 9.0, -16.0, -32.0],
];
pub const PROFILE_IO: [[f64; 5]; 5] = [
    [8.0, 17.0, 0.0, 3.0, 4.0],
    [12.0, 18.0, 0.0, -2.0, 4.0],
    [16.0, 20.0, 0.0, 0.0, 4.0],
    [20.0, 21.0, 0.0, -4.0, 4.0],
    [25.0, 23.0, 0.0, -6.0, 4.0],
];
pub const PROFILE_PULL: [[f64; 5]; 3] = [
    [32.5, 17.0, 16.0, -13.0, -16.0],
    [33.5, 17.0, 12.0, -10.0, -16.0],
    [39.0, 19.0, 12.0, -16.0, -24.0],
];
pub const PROFILE_TOUCH: [[f64; 5]; 9] = [
    [8.0, 11.0, 0.0, 9.0, 0.0],
    [10.0, 13.0, 0.0, 6.0, -8.0],
    [12.0, 14.0, 0.0, 2.0, -4.0],
    [14.0, 15.0, 0.0, 0.0, 0.0],
    [16.0, 16.0, 4.0, -8.0, -4.0],
    [18.0, 17.0, 4.0, -8.0, -16.0],
    [20.0, 17.0, 2.0, -8.0, -12.0],
    [22.5, 18.0, 0.0, -6.0, 0.0],
    [25.0, 17.0, 2.0, -8.0, -4.0],
];
pub const ADVANCE_TOUCH: f64 = 0.7;
pub const PROFILE_CLOUD: [[f64; 5]; 6] = [
    [8.0, 9.8, 62.0, -39.0, 4.0],
    [10.0, 11.1, 62.0, -42.0, 4.0],
    [12.0, 12.3, 62.0, -45.0, 4.0],
    [14.0, 13.4, 62.0, -48.0, 4.0],
    [17.0, 15.2, 62.0, -54.0, -12.0],
    [20.0, 18.0, 65.0, -60.0, -4.0],
];
pub const PROFILE_CLOUD_HIGH: [[f64; 5]; 6] = [
    [10.0, 12.4, 68.0, -45.0, 4.0],
    [12.0, 13.5, 68.0, -51.0, -12.0],
    [14.0, 14.7, 68.0, -54.0, -12.0],
    [17.0, 16.3, 68.0, -57.0, -4.0],
    [20.0, 17.7, 65.0, -60.0, -12.0],
    [23.0, 18.4, 59.0, -54.0, -12.0],
];
pub const PROFILE_SHORT: [[f64; 5]; 5] = [
    [3.0, 12.0, 2.0, 3.0, 0.0],
    [4.0, 12.0, 2.0, 0.0, 0.0],
    [5.0, 12.0, 0.0, 3.0, 0.0],
    [6.0, 13.0, 2.0, 3.0, 0.0],
    [7.0, 13.0, -2.0, 3.0, 0.0],
];
pub const SHORT_AIM: f64 = 1.05;
const TOUCH_KINDS: [&str; 2] = ["backhand", "forehand"];
pub const TOUCH_RANGE: f64 = 25.0;
pub const SPEED_BAND: f64 = 0.15;
pub const OI_BANK: f64 = 30.0;
pub const IO_BANK: f64 = 15.0;
pub const MORE_BANK: f64 = 20.0;
pub const MORE_NOSE: f64 = 6.0;
pub const MORE_SPEED: [f64; 2] = [0.12, 0.35];
pub const WIND_TILT: f64 = 1.5;
pub const WIND_TILT_MAX: f64 = 12.0;
pub const WIND_HYZER: f64 = 1.0;
pub const WIND_HYZER_MAX: f64 = 8.0;
pub const MORE_BANK_OI: f64 = 20.0;
pub const MORE_BANK_IO: f64 = 30.0;
pub const BEND_LOFT: [f64; 2] = [10.0, 3.0];
pub const BEND_BAND: [f64; 2] = [0.35, 1.3];
pub const HOOK_LOFT: [f64; 2] = [26.0, -1.0];
pub const HOOK_BANK: f64 = 5.0;
pub const HAMMER_ROLL: f64 = 90.0;
pub const HAMMER_TILT: f64 = 20.0;
pub const BOUNCE_HEIGHT: f64 = 0.6;
pub const OVERHAND_HEIGHT: f64 = 0.7;
pub const OVERHAND_SIDE: f64 = 0.22;
pub const OVERHAND_REACH: f64 = 0.6;
pub const OVERHAND_STEP: f64 = 0.3;
pub const OVERHAND_BAND: [f64; 2] = [0.45, 2.2];
pub const OVERHAND_PUSH: f64 = 24.0;
pub const BOUNCE: [f64; 2] = [-6.0, 12.0];
pub const OVERHAND_BOUNCE: [f64; 2] = [-OVERHAND_PUSH, OVERHAND_PUSH + BOUNCE[0] + BOUNCE[1]];
pub const FLOAT_ELEV: [f64; 2] = [12.0, 4.0];
pub const FLOAT_HEIGHT: f64 = 1.4;
pub const HIGH_HEIGHT: f64 = 1.8;
pub const HIGH: [f64; 2] = [4.0, -5.0];
pub const SHAPED_BAND: [f64; 2] = [0.45, 1.3];
pub const ADVANCE: f64 = 0.5;
pub const HUCK_EXTRA: [f64; 2] = [3.0, 0.5];
pub const HUCK_OVER: f64 = 22.0;
pub const FORCE_ROLL: [f64; 3] = [24.0, 40.0, 10.0];
pub const FLAT_LONG_ROW: [f64; 4] = [22.0, 0.0, -6.0, 0.0];
pub const SHAPE_SCALES: [f64; 3] = [1.0, 0.5, 0.0];
pub const POWER_EL: f64 = -4.0;
pub const POWER_NOSE: [[f64; 2]; 4] = [[35.0, 1.0], [45.0, 1.0], [52.5, 0.0], [60.0, -0.5]];
pub const POWER_RT_HYZER: f64 = 45.0;
pub const POWER_FROM: f64 = field::GOAL_LINE;
pub const HALF_FIELD: f64 = field::GOAL_LINE;
pub const POWER_MIN_SPEED: f64 = 8.0;
pub const PULL_EL: f64 = 24.0;
pub const PULL_NOSE: f64 = 0.5;
pub const PULL_OI_ANHYZER: f64 = 15.0;
pub const PULL_OI_MORE: f64 = 15.0;
pub const PULL_OI_EL: f64 = 12.0;
pub const PULL_OI_NOSE: f64 = -1.0;
pub const PULL_ROLL_ANHYZER: f64 = 60.0;
pub const PULL_ROLL_EL: f64 = 14.0;
pub const PULL_ROLL_NOSE: f64 = -3.0;
pub const ROLL_GROUND: f64 = 0.15;
pub const POWER_REACH: f64 = 62.0;
pub const ARC_UP: f64 = 22.0;
pub const UDBH: &str = "upside_down_backhand";
pub const UDBH_SNAP: f64 = 0.4;
pub const UDBH_ROLL: f64 = 0.15;

fn in_pulls(kind: &str) -> bool {
    kind == "pull" || kind == "pull_forehand"
}
fn is_arc_kind(kind: &str) -> bool {
    matches!(kind, "hammer" | "scoober" | "blade" | "upside_down_backhand")
}
fn arc_share(kind: &str) -> f64 {
    match kind {
        "hammer" => 1.0,
        "scoober" => 0.35,
        "blade" => 0.35,
        "upside_down_backhand" => 0.5,
        _ => panic!("ARC_SHARE[{kind}] missing"),
    }
}
fn touch_or_flat_like(kind: &str) -> bool {
    TOUCH_KINDS.contains(&kind) || flat_like(kind).is_some()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shape {
    pub set: bool,
    pub oi: bool,
    pub io: bool,
    pub bounce: f64,
    pub floaty: f64,
    pub high: f64,
    pub more: f64,
    pub hook: f64,
}
impl Shape {
    pub const EMPTY: Shape = Shape { set: false, oi: false, io: false, bounce: 0.0, floaty: 0.0, high: 0.0, more: 0.0, hook: 0.0 };
}

#[derive(Clone, Copy, Debug)]
pub struct St {
    pub body_k: f64,
    pub speed_k: f64,
    pub hand: f64,
    pub whole_step: bool,
    pub aim_height: f64,
    pub rounds: i64,
    pub iters: i64,
    pub cloud_high: bool,
    pub force_roll: f64,
    pub aim_fix: bool,
    pub wind: Vec3,
    pub wind_tilt: Vec3,
    pub row: Option<[f64; 4]>,
    pub touch: bool,
    pub hammer_roll: f64,
    pub shape: Shape,
    pub arc: f64,
    pub roll_over: f64,
    pub hammer_strict: bool,
}
pub const ST_DEFAULT: St = St {
    body_k: 1.0,
    speed_k: 1.0,
    hand: 1.0,
    whole_step: false,
    aim_height: CATCH_HEIGHT,
    rounds: 4,
    iters: 14,
    cloud_high: false,
    force_roll: 0.0,
    aim_fix: true,
    wind: Vec3::ZERO,
    wind_tilt: Vec3::ZERO,
    row: None,
    touch: false,
    hammer_roll: HAMMER_ROLL,
    shape: Shape::EMPTY,
    arc: 0.0,
    roll_over: 0.0,
    hammer_strict: false,
};

thread_local! {
    static ST: RefCell<St> = const { RefCell::new(ST_DEFAULT) };
    static SHAPE_MEMO: RefCell<IndexMap<String, i64>> = RefCell::new(IndexMap::new());
}
pub fn st() -> St {
    ST.with(|s| *s.borrow())
}
pub fn set(f: impl FnOnce(&mut St)) {
    ST.with(|s| f(&mut s.borrow_mut()))
}
pub fn clear_shape_memo() {
    SHAPE_MEMO.with(|m| m.borrow_mut().clear());
}
pub fn reset_statics() {
    ST.with(|s| *s.borrow_mut() = ST_DEFAULT);
    SHAPE_MEMO.with(|m| m.borrow_mut().clear());
}

pub fn for_thrower(p: Option<&PlayerState>, whole: bool) {
    set(|s| {
        s.whole_step = whole;
        s.body_k = if let Some(p) = p { p.height / player_state::HEIGHT } else { 1.0 };
        s.speed_k = if let Some(p) = p { p.throw_k } else { 1.0 };
        s.hand = if let Some(p) = p { p.hand() } else { 1.0 };
    });
}

pub fn release_forward(kind: &str, dist: f64) -> f64 {
    let c = st();
    let mut dist = dist;
    if dist <= 0.0 || c.whole_step {
        dist = RELEASE_STEP[1];
    }
    release_forward_k(kind) * smoothstep(RELEASE_STEP[0], RELEASE_STEP[1], dist) * c.body_k
}

pub fn cloud_range(high: bool) -> f64 {
    if high { PROFILE_CLOUD_HIGH[PROFILE_CLOUD_HIGH.len() - 1][0] } else { PROFILE_CLOUD[PROFILE_CLOUD.len() - 1][0] }
}

pub fn force_roll_for(dist: f64) -> f64 {
    FORCE_ROLL[2] * clampf((dist - FORCE_ROLL[0]) / (FORCE_ROLL[1] - FORCE_ROLL[0]), 0.0, 1.0)
}

fn vec2_xz(a: Vec3, b: Vec3) -> Vec2 {
    Vec2::new(a.x as f64 - b.x as f64, a.z as f64 - b.z as f64)
}

pub fn solve_flat_long(thrower_pos: Vec3, target: Vec3, kind: &str) -> Shared<Release> {
    let dist = vec2_xz(target, thrower_pos).length();
    set(|s| {
        s.force_roll = force_roll_for(dist);
        s.aim_fix = false;
    });
    let r = solve_(thrower_pos, target, kind, true, false, Some(FLAT_LONG_ROW));
    set(|s| {
        s.aim_fix = true;
        s.force_roll = 0.0;
    });
    r.borrow_mut().reachable = true;
    r
}

fn interp_row(a: [f64; 5], b: [f64; 5], f: f64) -> [f64; 4] {
    [lerpf(a[1], b[1], f), lerpf(a[2], b[2], f), lerpf(a[3], b[3], f), lerpf(a[4], b[4], f)]
}
fn tail(r: [f64; 5]) -> [f64; 4] {
    [r[1], r[2], r[3], r[4]]
}

pub fn profile(kind: &str, inside_out: bool, dist: f64) -> Option<[f64; 4]> {
    let c = st();
    if kind == "cloud" {
        let t: &[[f64; 5]] = if c.cloud_high && dist >= PROFILE_CLOUD_HIGH[0][0] { &PROFILE_CLOUD_HIGH } else { &PROFILE_CLOUD };
        return Some(interp(t, dist));
    }
    let mut table: &[[f64; 5]] =
        if in_pulls(kind) { &PROFILE_PULL } else if inside_out { &PROFILE_IO } else if c.touch { &PROFILE_TOUCH } else { &PROFILE };
    if !(kind == "backhand" || kind == "forehand" || in_pulls(kind) || flat_like(kind).is_some()) {
        return None;
    }
    if !in_pulls(kind) && dist < table[0][0] {
        let last = PROFILE_SHORT[PROFILE_SHORT.len() - 1];
        if dist <= last[0] {
            table = &PROFILE_SHORT;
        } else {
            let f = (dist - last[0]) / (table[0][0] - last[0]);
            let b = table[0];
            return Some(interp_row(last, b, f));
        }
    }
    if dist <= table[0][0] {
        return Some(tail(table[0]));
    }
    for i in 1..table.len() {
        if dist <= table[i][0] {
            let a = table[i - 1];
            let b = table[i];
            let f = (dist - a[0]) / (b[0] - a[0]);
            return Some(interp_row(a, b, f));
        }
    }
    Some(tail(table[table.len() - 1]))
}

pub fn interp(table: &[[f64; 5]], dist: f64) -> [f64; 4] {
    if dist <= table[0][0] {
        return tail(table[0]);
    }
    for i in 1..table.len() {
        if dist <= table[i][0] {
            let a = table[i - 1];
            let b = table[i];
            let f = (dist - a[0]) / (b[0] - a[0]);
            return interp_row(a, b, f);
        }
    }
    tail(table[table.len() - 1])
}

pub fn release_point(thrower_pos: Vec3, heading: Vec3, kind: &str, dist: f64) -> Vec3 {
    let c = st();
    let k = kinds_get(kind);
    let right = heading.cross(Vec3::UP).normalized();
    thrower_pos
        + Vec3::new(0.0, k[3] * c.body_k, 0.0)
        + right * k[4] * c.hand * c.body_k
        + heading.normalized() * release_forward(kind, dist)
}

pub fn overhand_point(thrower_pos: Vec3, heading: Vec3, dist: f64) -> Vec3 {
    let c = st();
    let right = heading.cross(Vec3::UP).normalized();
    let d = if dist <= 0.0 || c.whole_step { RELEASE_STEP[1] } else { dist };
    let ahead = OVERHAND_REACH + OVERHAND_STEP * smoothstep(RELEASE_STEP[0], RELEASE_STEP[1], d);
    thrower_pos
        + Vec3::new(0.0, OVERHAND_HEIGHT * c.body_k, 0.0)
        + right * OVERHAND_SIDE * c.hand * c.body_k
        + heading.normalized() * ahead * c.body_k
}

pub fn release_state(thrower_pos: Vec3, heading: Vec3, kind: &str, huck: bool, inside_out: bool, speed: f64, dist: f64) -> State {
    let c = st();
    let k = kinds(kind).unwrap_or_else(|| panic!("KINDS[{kind}] missing"));
    let mut el = deg_to_rad(k[0] + (if huck { HUCK_EXTRA[0] } else { 0.0 }));
    let mut aoa = deg_to_rad(k[1] + (if huck { HUCK_EXTRA[1] } else { 0.0 }));
    let mut bank = deg_to_rad(k[2] * (if inside_out && kind != "hammer" { -1.0 } else { 1.0 }));
    let mut pr: Option<[f64; 4]> = None;
    if df::rigid() && dist > 0.0 && profile(kind, inside_out, 10.0).is_some() {
        pr = if c.row.is_some() { c.row } else { profile(kind, inside_out, dist) };
    }
    if let Some(pr) = pr {
        el = deg_to_rad(pr[1]);
        aoa = deg_to_rad(pr[2]);
        bank = deg_to_rad(pr[3] * signf(spin(kind)) * -1.0);
    }
    let right = heading.cross(Vec3::UP).normalized();
    let mut height = k[3];
    let mut advance = if c.touch || kind == "cloud" { ADVANCE_TOUCH } else { ADVANCE };
    let mut overhand = false;
    if c.shape.set && touch_or_flat_like(kind) {
        let sh = c.shape;
        let sg = signf(spin(kind)) * -1.0;
        let more = sh.more;
        let hook = sh.hook;
        if sh.oi {
            bank = deg_to_rad(minf(rad_to_deg(bank) * sg, -(OI_BANK + MORE_BANK_OI * more + HOOK_BANK * hook)) * sg);
            el += deg_to_rad(BEND_LOFT[0] * more + HOOK_LOFT[0] * hook);
            aoa += deg_to_rad(BEND_LOFT[1] * more + HOOK_LOFT[1] * hook);
        } else if inside_out && sh.io {
            bank = deg_to_rad(maxf(rad_to_deg(bank) * sg, IO_BANK + MORE_BANK_IO * more + HOOK_BANK * hook) * sg);
            el += deg_to_rad(BEND_LOFT[0] * more + HOOK_LOFT[0] * hook);
            aoa += deg_to_rad(BEND_LOFT[1] * more + HOOK_LOFT[1] * hook);
        } else if more > 0.0 {
            aoa -= deg_to_rad(MORE_NOSE * more);
        }
        let a = sh.bounce;
        let f = sh.floaty;
        let h = sh.high;
        let bn = if kind == "forehand" && a > 0.0 { OVERHAND_BOUNCE } else { BOUNCE };
        el += deg_to_rad(bn[0] * a + FLOAT_ELEV[0] * f + HIGH[0] * h);
        aoa += deg_to_rad(bn[1] * a + FLOAT_ELEV[1] * f + HIGH[1] * h);
        bank *= (1.0 - 0.5 * a) * (1.0 - 0.7 * f);
        height = lerpf(lerpf(lerpf(height, BOUNCE_HEIGHT, a), FLOAT_HEIGHT, f), HIGH_HEIGHT, h);
        advance = lerpf(advance, ADVANCE_TOUCH, maxf(a, maxf(f, h)));
        overhand = kind == "forehand" && a > 0.0;
        if overhand {
            height = OVERHAND_HEIGHT;
        }
    }
    if c.force_roll != 0.0 && touch_or_flat_like(kind) {
        bank += deg_to_rad(c.force_roll) * signf(spin(kind)) * -1.0;
    }
    let mut pos = thrower_pos
        + Vec3::new(0.0, height * c.body_k, 0.0)
        + right * k[4] * c.hand * c.body_k
        + heading * release_forward(kind, dist);
    if overhand {
        pos = overhand_point(thrower_pos, heading, dist);
    }
    if is_arc_kind(kind) {
        el += deg_to_rad(ARC_UP * arc_share(kind) * c.arc);
    }
    let vel = (heading * el.cos() + Vec3::UP * el.sin()) * speed;
    if c.wind_tilt.length() > 0.5 && touch_or_flat_like(kind) {
        let head = maxf(0.0, -c.wind_tilt.dot(heading));
        let sgw = signf(spin(kind)) * -1.0;
        bank -= deg_to_rad(minf(WIND_HYZER * head, WIND_HYZER_MAX)) * sgw;
    }
    let mut n = df::attitude(heading, el + aoa, bank);
    if kind == "hammer" {
        n = df::attitude(heading, el + aoa, -deg_to_rad(c.hammer_roll));
    }
    if c.hand < 0.0 {
        n = (n - 2.0 * n.dot(right) * right).normalized();
    }
    if c.wind_tilt.length() > 0.5 && touch_or_flat_like(kind) {
        let upwind = Vec3::new(-(c.wind_tilt.x as f64), 0.0, -(c.wind_tilt.z as f64)).normalized();
        let axis = Vec3::UP.cross(upwind).normalized();
        n = n.rotated(axis, deg_to_rad(minf(WIND_TILT * c.wind_tilt.length(), WIND_TILT_MAX))).normalized();
    }
    if kind == "scoober" || kind == UDBH {
        n = -n;
    }
    if kind == UDBH {
        advance = lerpf(UDBH_SNAP, UDBH_ROLL, c.roll_over);
    }
    let mut stt = State::new(pos, vel, n);
    stt.set_spin(spin(kind) * c.hand * advance * 2.0 * speed / df::H_D);
    stt
}

pub type Path = Vec<(f64, Vec3)>;

fn fly(s: &State, to_ground: bool) -> Path {
    let c = st();
    df::simulate(s, SOLVE_DT, if to_ground { 0.0 } else { c.aim_height }, 12.0, c.wind)
}

fn fly_pass(s: &State, from: Vec3, heading: Vec3, dist: f64) -> Path {
    df::simulate_to(s, SOLVE_DT, from, heading, dist, 12.0, st().wind)
}

pub fn crossing(path: &Path, from: Vec3, heading: Vec3, dist: f64) -> Option<(f64, Vec3)> {
    let o = Vec3::new(from.x as f64, 0.0, from.z as f64);
    for i in 1..path.len() {
        let q = path[i].1;
        let along = (Vec3::new(q.x as f64, 0.0, q.z as f64) - o).dot(heading);
        if along >= dist {
            let q0 = path[i - 1].1;
            let a0 = (Vec3::new(q0.x as f64, 0.0, q0.z as f64) - o).dot(heading);
            let f = clampf((dist - a0) / maxf(along - a0, 1e-6), 0.0, 1.0);
            return Some((lerpf(path[i - 1].0, path[i].0, f), q0.lerp(q, f)));
        }
    }
    None
}

pub fn to_crossing(path: &Path, from: Vec3, heading: Vec3, dist: f64) -> Path {
    let c = match crossing(path, from, heading, dist) {
        None => return path.clone(),
        Some(c) => c,
    };
    let mut out: Path = Vec::new();
    for e in path {
        if e.0 >= c.0 {
            break;
        }
        out.push(*e);
    }
    out.push(c);
    out
}

pub fn solve(thrower_pos: Vec3, target: Vec3, kind: &str, huck: bool, inside_out: bool) -> Shared<Release> {
    let r = solve_(thrower_pos, target, kind, huck, inside_out, None);
    let c = st();
    if r.borrow().reachable || !df::rigid() || profile(kind, inside_out, 10.0).is_none() {
        return r;
    }
    let table: &[[f64; 5]] =
        if in_pulls(kind) { &PROFILE_PULL } else if inside_out { &PROFILE_IO } else if c.touch { &PROFILE_TOUCH } else { &PROFILE };
    let dist = vec2_xz(target, thrower_pos).length();
    let mut best = r.clone();
    let mut best_miss = {
        let b = r.borrow();
        Vec3::new(b.arrival.x as f64, 0.0, b.arrival.z as f64).distance_to(Vec3::new(target.x as f64, 0.0, target.z as f64))
    };
    for row in table {
        if absf(row[0] - dist) > 12.0 {
            continue;
        }
        let t = solve_(thrower_pos, target, kind, huck, inside_out, Some(tail(*row)));
        let (t_reach, miss) = {
            let tb = t.borrow();
            (
                tb.reachable,
                Vec3::new(tb.arrival.x as f64, 0.0, tb.arrival.z as f64).distance_to(Vec3::new(target.x as f64, 0.0, target.z as f64)),
            )
        };
        let best_reach = best.borrow().reachable;
        if (t_reach && !best_reach) || (t_reach == best_reach && miss < best_miss) {
            best = t;
            best_miss = miss;
            if t_reach {
                break;
            }
        }
    }
    best
}

pub fn dips(path: &Path, from: Vec3, heading: Vec3, dist: f64) -> bool {
    let mut top = -1e9;
    let mut low = 1e9;
    for e in path {
        let q = e.1;
        if Vec3::new(q.x as f64 - from.x as f64, 0.0, q.z as f64 - from.z as f64).dot(heading) >= dist {
            break;
        }
        top = maxf(top, q.y as f64);
        if top - q.y as f64 >= 0.3 {
            low = minf(low, q.y as f64);
        }
        if low < 1e8 && q.y as f64 - low >= 0.3 {
            return true;
        }
    }
    false
}

pub fn backs(path: &Path, from: Vec3, _heading: Vec3) -> bool {
    let mut most = -1e9;
    for e in path {
        let q = e.1;
        let a = Vec3::new(q.x as f64 - from.x as f64, 0.0, q.z as f64 - from.z as f64).length();
        most = maxf(most, a);
        if most - a >= 0.3 {
            return true;
        }
    }
    false
}

fn heading_of(yaw: f64) -> Vec3 {
    Vec3::new(yaw.cos(), 0.0, yaw.sin())
}

pub fn solve_(thrower_pos: Vec3, target: Vec3, kind: &str, huck: bool, inside_out: bool, fixed: Option<[f64; 4]>) -> Shared<Release> {
    set(|s| s.row = fixed);
    let flat_target = Vec3::new(target.x as f64, 0.0, target.z as f64);
    let to_target = flat_target - Vec3::new(thrower_pos.x as f64, 0.0, thrower_pos.z as f64);
    let dist = to_target.length();
    let mut yaw = (to_target.z as f64).atan2(to_target.x as f64);
    let c0 = st();
    let top = (if in_pulls(kind) { PULL_MAX_SPEED } else { MAX_SPEED }) * c0.speed_k;
    let mut speed = top;
    let hooks = kind == "hammer" || kind == UDBH || c0.shape.hook > 0.0;
    let aim = if c0.aim_height == CATCH_HEIGHT && !in_pulls(kind) && dist <= PROFILE_SHORT[PROFILE_SHORT.len() - 1][0] {
        SHORT_AIM
    } else {
        c0.aim_height
    };
    let nrounds = if hooks { maxi(c0.rounds, 8) } else { c0.rounds };
    for _round in 0..nrounds {
        let heading = heading_of(yaw);
        let mut lo = MIN_SPEED;
        let mut hi = top;
        let pr: Option<[f64; 4]> = if df::rigid() {
            if fixed.is_some() { fixed } else { profile(kind, inside_out, dist) }
        } else {
            None
        };
        if let Some(pr) = pr {
            let mut band: [f64; 2] = if shaped_() || kind == "cloud" { SHAPED_BAND } else { [1.0 - SPEED_BAND, 1.0 + SPEED_BAND] };
            let sh = st().shape;
            if bent_() && (sh.more > 0.0 || sh.hook > 0.0) {
                band = BEND_BAND;
            }
            if kind == "forehand" && sh.bounce > 0.0 {
                band = OVERHAND_BAND;
            }
            let zip = sh.more;
            if zip > 0.0 && !bent_() && sh.bounce <= 0.0 && sh.floaty <= 0.0 && sh.high <= 0.0 {
                band = [1.0 + MORE_SPEED[0] * zip, 1.0 + MORE_SPEED[1] * zip];
            }
            lo = maxf(MIN_SPEED, pr[0] * band[0]);
            hi = minf(top, pr[0] * band[1] * c0.speed_k);
        }
        let passing = (pr.is_some() || kind == UDBH) && !in_pulls(kind) && st().shape.hook <= 0.0;
        for _i in 0..c0.iters {
            let mid = 0.5 * (lo + hi);
            let stt = release_state(thrower_pos, heading, kind, huck, inside_out, mid, dist);
            let p = if passing { fly_pass(&stt, thrower_pos, across_(kind, heading, to_target), dist) } else { fly(&stt, false) };
            if passing {
                let c = crossing(&p, thrower_pos, across_(kind, heading, to_target), dist);
                if c.is_none()
                    || (c.unwrap().1.y as f64) < aim
                    || (dips(&p, thrower_pos, across_(kind, heading, to_target), dist) && !bouncing_() && kind != UDBH)
                {
                    lo = mid;
                } else {
                    hi = mid;
                }
                continue;
            }
            let end = p[p.len() - 1].1;
            let flat_end = Vec3::new(end.x as f64, 0.0, end.z as f64) - Vec3::new(thrower_pos.x as f64, 0.0, thrower_pos.z as f64);
            let along = if hooks { flat_end.length() } else { flat_end.dot(heading) };
            if along < dist && !backs(&p, thrower_pos, heading) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        speed = 0.5 * (lo + hi);
        let st2 = release_state(thrower_pos, heading, kind, huck, inside_out, speed, dist);
        let mut path = if passing { fly_pass(&st2, thrower_pos, across_(kind, heading, to_target), dist) } else { fly(&st2, false) };
        if passing {
            path = to_crossing(&path, thrower_pos, across_(kind, heading, to_target), dist);
        }
        let arrival = path[path.len() - 1].1;
        let got = Vec3::new(arrival.x as f64, 0.0, arrival.z as f64) - Vec3::new(thrower_pos.x as f64, 0.0, thrower_pos.z as f64);
        if st().aim_fix {
            yaw += wrapf((to_target.z as f64).atan2(to_target.x as f64) - (got.z as f64).atan2(got.x as f64), -PI, PI);
        }
    }
    let heading = heading_of(yaw);
    let mut r = Release::default();
    let sh = st().shape;
    r.kind = kind.to_string();
    r.huck = huck;
    r.touch = st().touch;
    r.inside_out = inside_out;
    r.outside_in = sh.oi;
    r.bounce = sh.bounce;
    r.floaty = sh.floaty;
    r.high = sh.high;
    r.speed = speed;
    let rs = release_state(thrower_pos, heading, kind, huck, inside_out, speed, dist);
    let pr_end: Option<[f64; 4]> = if df::rigid() {
        if fixed.is_some() { fixed } else { profile(kind, inside_out, dist) }
    } else {
        None
    };
    let passing_end = (pr_end.is_some() || kind == UDBH) && !in_pulls(kind) && sh.hook <= 0.0;
    r.path = if passing_end { fly_pass(&rs, thrower_pos, across_(kind, heading, to_target), dist) } else { fly(&rs, false) };
    if passing_end {
        r.path = to_crossing(&r.path, thrower_pos, across_(kind, heading, to_target), dist);
    }
    r.state = Some(shared(rs));
    r.arrival = r.path[r.path.len() - 1].1;
    r.flight_time = r.path[r.path.len() - 1].0;
    r.reachable = dist <= range_in_wind(kind, to_target)
        && Vec3::new(r.arrival.x as f64, 0.0, r.arrival.z as f64).distance_to(flat_target) < 1.5
        && (!passing_end || (r.arrival.y as f64 > 0.3 && (r.arrival.y as f64) < 2.6))
        && !(passing_end && !bouncing_() && kind != UDBH && dips(&r.path, thrower_pos, heading, dist - 0.5));
    set(|s| s.row = None);
    shared(r)
}

pub fn solve_auto(thrower_pos: Vec3, target: Vec3, kind: &str, inside_out: bool) -> Shared<Release> {
    if is_power(thrower_pos, target, kind, inside_out) {
        return solve_power(thrower_pos, target, kind, 0.0, true, 0.0, false);
    }
    let r = solve(thrower_pos, target, kind, false, inside_out);
    if kind == UDBH {
        return r;
    }
    let (reach, spd) = {
        let b = r.borrow();
        (b.reachable, b.speed)
    };
    if !reach || spd > HUCK_OVER {
        let h = solve(thrower_pos, target, kind, true, inside_out);
        if h.borrow().reachable || !reach {
            return h;
        }
    }
    r
}

pub fn solve_touch(thrower_pos: Vec3, target: Vec3, kind: &str) -> Shared<Release> {
    if !TOUCH_KINDS.contains(&kind) || !df::rigid() || vec2_xz(target, thrower_pos).length() > TOUCH_RANGE {
        let no = solve(thrower_pos, target, kind, false, false);
        no.borrow_mut().reachable = false;
        return no;
    }
    set(|s| s.touch = true);
    let r = solve(thrower_pos, target, kind, false, false);
    set(|s| s.touch = false);
    r
}

pub fn shaped_() -> bool {
    let c = st();
    let sh = c.shape;
    c.aim_height < CATCH_HEIGHT || sh.more > 0.0 || sh.oi || sh.io || sh.bounce > 0.0 || sh.floaty > 0.0 || sh.high > 0.0
}

pub fn bent_() -> bool {
    let sh = st().shape;
    sh.oi || sh.io
}

pub fn across_(kind: &str, heading: Vec3, to_target: Vec3) -> Vec3 {
    let bent_far = bent_() && st().shape.more > 0.0;
    if (kind == UDBH || bent_far) && to_target.length() > 0.1 { to_target.normalized() } else { heading }
}

pub fn bouncing_() -> bool {
    let sh = st().shape;
    sh.bounce > 0.05 || sh.high > 0.05
}

pub fn thrower_key_() -> String {
    let c = st();
    let v3 = |v: Vec3| format!("({}, {}, {})", v.x, v.y, v.z);
    format!(
        "{:.3} {:.3} {:.0} {:.2} {} {} {:.2} {} {} {:.1}",
        c.body_k,
        c.speed_k,
        c.hand,
        c.force_roll,
        v3(c.wind.snapped(Vec3::ONE * 0.1)),
        v3(c.wind_tilt.snapped(Vec3::ONE * 0.1)),
        c.aim_height,
        df::rigid(),
        c.touch,
        c.hammer_roll
    )
}

#[allow(clippy::too_many_arguments)]
pub fn solve_shaped(
    thrower_pos: Vec3,
    target: Vec3,
    kind: &str,
    inside_out: bool,
    oi: bool,
    bounce: f64,
    floaty: f64,
    high: f64,
    more: f64,
    hook: f64,
) -> Shared<Release> {
    let mut hook = hook;
    if !oi && !inside_out {
        hook = 0.0;
    }
    if kind == "hammer" {
        return solve_hammer(thrower_pos, target, inside_out, oi, more);
    }
    if !touch_or_flat_like(kind) || (!oi && !inside_out && bounce <= 0.0 && floaty <= 0.0 && high <= 0.0 && more <= 0.0 && hook <= 0.0) {
        return solve_auto(thrower_pos, target, kind, inside_out);
    }
    let key = format!(
        "{} {} {} {} {:.2} {:.2} {:.2} {:.2} {:.2} {}",
        kind,
        roundi(vec2_xz(target, thrower_pos).length()),
        oi,
        inside_out,
        bounce,
        floaty,
        high,
        more,
        hook,
        thrower_key_()
    );
    let start = SHAPE_MEMO.with(|m| *m.borrow().get(&key).unwrap_or(&0));
    let mk = |k: f64| Shape {
        set: true,
        oi: oi && !inside_out,
        io: inside_out,
        bounce: bounce * k,
        floaty: floaty * k,
        high: high * k,
        more: more * k,
        hook: hook * k,
    };
    for i in start..(SHAPE_SCALES.len() as i64) {
        let k = SHAPE_SCALES[i as usize];
        set(|s| s.shape = mk(k));
        let q = solve_(thrower_pos, target, kind, false, inside_out, None);
        if q.borrow().reachable {
            SHAPE_MEMO.with(|m| {
                m.borrow_mut().insert(key.clone(), i);
            });
            set(|s| s.shape = Shape::EMPTY);
            return q;
        }
    }
    set(|s| s.shape = Shape { set: true, oi: oi && !inside_out, io: inside_out, bounce, floaty, high, more, hook });
    let mut r = solve(thrower_pos, target, kind, false, inside_out);
    for scale in [0.5, 0.0] {
        if r.borrow().reachable || !shaped_() {
            break;
        }
        set(|s| {
            let (o, i) = (s.shape.oi, s.shape.io);
            s.shape = Shape {
                set: true,
                oi: o,
                io: i,
                bounce: bounce * scale,
                floaty: floaty * scale,
                high: high * scale,
                more: more * scale,
                hook: hook * scale,
            };
        });
        r = solve(thrower_pos, target, kind, false, inside_out);
    }
    if !r.borrow().reachable {
        r = solve(thrower_pos, target, kind, true, inside_out);
    }
    set(|s| s.shape = Shape::EMPTY);
    r
}

pub fn power_nose(dist: f64) -> f64 {
    if dist <= POWER_NOSE[0][0] {
        return POWER_NOSE[0][1];
    }
    for i in 1..POWER_NOSE.len() {
        if dist <= POWER_NOSE[i][0] {
            let a = POWER_NOSE[i - 1];
            let b = POWER_NOSE[i];
            return lerpf(a[1], b[1], (dist - a[0]) / (b[0] - a[0]));
        }
    }
    POWER_NOSE[POWER_NOSE.len() - 1][1]
}

pub fn power_twist(speed: f64) -> f64 {
    df::POWER_TWIST * speed / df::POWER_TWIST_V
}

pub fn power_hyzer(speed: f64, more: f64) -> f64 {
    let tw = power_twist(speed);
    lerpf(tw, maxf(tw, POWER_RT_HYZER), clampf(more, 0.0, 1.0))
}

#[allow(clippy::too_many_arguments)]
pub fn power_state(thrower_pos: Vec3, heading: Vec3, kind: &str, speed: f64, dist: f64, hyzer: f64, el: f64, nose: f64) -> State {
    let c = st();
    let e = deg_to_rad(el);
    let pos = release_point(thrower_pos, heading, kind, dist);
    let mut s = State::new(pos, (heading * e.cos() + Vec3::UP * e.sin()) * speed, Vec3::UP);
    s.power = true;
    let sg = -signf(spin(kind)) * c.hand;
    s.p_roll0 = -deg_to_rad(hyzer) * sg;
    s.p_twist = deg_to_rad(power_twist(speed)) * sg;
    s.p_alpha = deg_to_rad(if nose == f64::INFINITY { power_nose(dist) } else { nose });
    s.normal = df::power_normal(&s, s.vel - c.wind, 0.0, s.p_alpha);
    s.set_spin(spin(kind) * c.hand * ADVANCE * 2.0 * speed / df::H_D);
    s
}

pub fn power_state_d(thrower_pos: Vec3, heading: Vec3, kind: &str, speed: f64, dist: f64, hyzer: f64) -> State {
    power_state(thrower_pos, heading, kind, speed, dist, hyzer, POWER_EL, f64::INFINITY)
}

pub fn power_fly_(s0: &State, from: Vec3, dist: f64) -> Path {
    let wind = st().wind;
    let mut s = s0.copy();
    let o = Vec2::new(from.x as f64, from.z as f64);
    let mut path: Path = vec![(0.0, s.pos)];
    while s.time < 10.0 {
        let prev = s.pos;
        df::step(&mut s, SOLVE_DT, wind);
        let a0 = Vec2::new(prev.x as f64, prev.z as f64).distance_to(o);
        let a1 = Vec2::new(s.pos.x as f64, s.pos.z as f64).distance_to(o);
        if a1 >= dist {
            let f = clampf((dist - a0) / maxf(a1 - a0, 1e-6), 0.0, 1.0);
            path.push((s.time - SOLVE_DT * (1.0 - f), prev.lerp(s.pos, f)));
            break;
        }
        path.push((s.time, s.pos));
        if s.pos.y <= 0.0 {
            break;
        }
    }
    path
}

pub fn power_out_(path: &Path, from: Vec3, dist: f64) -> bool {
    let q = path[path.len() - 1].1;
    Vec2::new(q.x as f64 - from.x as f64, q.z as f64 - from.z as f64).length() >= dist - 0.01
}

pub fn solve_power(thrower_pos: Vec3, target: Vec3, kind: &str, more: f64, dialed: bool, anhyzer: f64, bend: bool) -> Shared<Release> {
    let hz = |v: f64| -> f64 { if bend { power_hyzer(v, 0.0) - anhyzer } else { power_hyzer(v, more) } };
    let c = st();
    let flat_target = Vec3::new(target.x as f64, 0.0, target.z as f64);
    let to_target = flat_target - Vec3::new(thrower_pos.x as f64, 0.0, thrower_pos.z as f64);
    let dist = to_target.length();
    let mut yaw = (to_target.z as f64).atan2(to_target.x as f64);
    let top = MAX_SPEED * c.speed_k;
    let mut speed = top;
    let aim = c.aim_height;
    for _round in 0..3 {
        let heading = heading_of(yaw);
        let mut lo = POWER_MIN_SPEED;
        let mut hi = top;
        for _i in 0..c.iters {
            let mid = 0.5 * (lo + hi);
            let p = power_fly_(&power_state_d(thrower_pos, heading, kind, mid, dist, hz(mid)), thrower_pos, dist);
            if !power_out_(&p, thrower_pos, dist) || (p[p.len() - 1].1.y as f64) < aim {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        speed = 0.5 * (lo + hi);
        let path = power_fly_(&power_state_d(thrower_pos, heading, kind, speed, dist, hz(speed)), thrower_pos, dist);
        let got = path[path.len() - 1].1 - Vec3::new(thrower_pos.x as f64, 0.0, thrower_pos.z as f64);
        yaw += wrapf((to_target.z as f64).atan2(to_target.x as f64) - (got.z as f64).atan2(got.x as f64), -PI, PI);
    }
    let mut hyzer = hz(speed);
    if !dialed && !bend {
        yaw = (to_target.z as f64).atan2(to_target.x as f64);
        hyzer = -anhyzer;
    }
    let heading = heading_of(yaw);
    let mut r = Release::default();
    r.kind = kind.to_string();
    r.huck = true;
    r.power = true;
    r.outside_in = dialed && !bend;
    r.inside_out = anhyzer > 0.0;
    r.speed = speed;
    let rs = power_state_d(thrower_pos, heading, kind, speed, dist, hyzer);
    r.path = power_fly_(&rs, thrower_pos, dist);
    r.state = Some(shared(rs));
    r.arrival = r.path[r.path.len() - 1].1;
    r.flight_time = r.path[r.path.len() - 1].0;
    r.reachable = (dialed || bend)
        && Vec3::new(r.arrival.x as f64, 0.0, r.arrival.z as f64).distance_to(flat_target) < 1.5
        && r.arrival.y as f64 > 0.3
        && (r.arrival.y as f64) < 2.6;
    shared(r)
}

pub fn solve_pull(thrower_pos: Vec3, target: Vec3, kind: &str, outside_in: bool, more: f64, roll: bool, lift: f64) -> Shared<Release> {
    let c = st();
    let flat_target = Vec3::new(target.x as f64, 0.0, target.z as f64);
    let to_target = flat_target - Vec3::new(thrower_pos.x as f64, 0.0, thrower_pos.z as f64);
    let dist = to_target.length();
    let mut yaw = (to_target.z as f64).atan2(to_target.x as f64);
    let top = PULL_MAX_SPEED * c.speed_k;
    let el = if roll { PULL_ROLL_EL } else { (if outside_in { PULL_OI_EL } else { PULL_EL }) + lift };
    let nose = if roll { PULL_ROLL_NOSE } else if outside_in { PULL_OI_NOSE } else { PULL_NOSE };
    let hz = |v: f64| -> f64 {
        if roll {
            return -PULL_ROLL_ANHYZER;
        }
        if outside_in { -(PULL_OI_ANHYZER + PULL_OI_MORE * more) } else { power_hyzer(v, more) }
    };
    let mut speed = top;
    for _round in 0..3 {
        let heading = heading_of(yaw);
        let mut lo = POWER_MIN_SPEED;
        let mut hi = top;
        for _i in 0..c.iters {
            let mid = 0.5 * (lo + hi);
            let p = power_fly_(&power_state(thrower_pos, heading, kind, mid, dist, hz(mid), el, nose), thrower_pos, dist);
            if !power_out_(&p, thrower_pos, dist) || (p[p.len() - 1].1.y as f64) < (if roll { ROLL_GROUND } else { c.aim_height }) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        speed = 0.5 * (lo + hi);
        let path = power_fly_(&power_state(thrower_pos, heading, kind, speed, dist, hz(speed), el, nose), thrower_pos, dist);
        let got = path[path.len() - 1].1 - Vec3::new(thrower_pos.x as f64, 0.0, thrower_pos.z as f64);
        yaw += wrapf((to_target.z as f64).atan2(to_target.x as f64) - (got.z as f64).atan2(got.x as f64), -PI, PI);
    }
    let mut r = Release::default();
    r.kind = kind.to_string();
    r.huck = true;
    r.power = true;
    r.outside_in = !outside_in;
    r.inside_out = outside_in;
    r.speed = speed;
    let rs = power_state(thrower_pos, heading_of(yaw), kind, speed, dist, hz(speed), el, nose);
    r.path = power_fly_(&rs, thrower_pos, dist);
    r.state = Some(shared(rs));
    r.arrival = r.path[r.path.len() - 1].1;
    r.flight_time = r.path[r.path.len() - 1].0;
    r.reachable = Vec3::new(r.arrival.x as f64, 0.0, r.arrival.z as f64).distance_to(flat_target) < 2.0;
    shared(r)
}

pub fn is_power(thrower_pos: Vec3, target: Vec3, kind: &str, inside_out: bool) -> bool {
    TOUCH_KINDS.contains(&kind) && !inside_out && df::rigid() && vec2_xz(target, thrower_pos).length() >= POWER_FROM
}

pub fn power_reach() -> f64 {
    POWER_REACH * st().speed_k
}

pub fn tilt_late(s0: &State, kind: &str) -> f64 {
    let c = st();
    let mut s = s0.copy();
    let heading = Vec3::new(s.vel.x as f64, 0.0, s.vel.z as f64).normalized();
    let hyzer_side = heading.cross(Vec3::UP).normalized() * (if let Some(sp) = spin_opt(kind) { signf(sp) } else { 1.0 }) * c.hand;
    let mut tilts: Vec<f64> = Vec::new();
    let mut t = 0.0;
    while s.pos.y > 0.0 && t < 10.0 {
        tilts.push(rad_to_deg(clampf(s.normal.dot(hyzer_side), -1.0, 1.0).asin()));
        df::step(&mut s, 1.0 / 60.0, Vec3::ZERO);
        t += 1.0 / 60.0;
    }
    if tilts.len() < 4 {
        return 0.0;
    }
    let mut sum = 0.0;
    let n = tilts.len();
    for i in (n / 2)..n {
        sum += tilts[i];
    }
    sum / ((n - n / 2) as f64)
}

pub fn solve_hammer(thrower_pos: Vec3, target: Vec3, inside_out: bool, oi: bool, more: f64) -> Shared<Release> {
    let tilt = (HAMMER_TILT + MORE_BANK * more) * (if inside_out { 1.0 } else if oi { -1.0 } else { 0.0 });
    let mut r: Option<Shared<Release>> = None;
    let scales: &[f64] = if st().hammer_strict && tilt != 0.0 { &[1.0, 0.5] } else { &[1.0, 0.5, 0.0] };
    for &scale in scales {
        set(|s| s.hammer_roll = HAMMER_ROLL + tilt * scale);
        let q = solve(thrower_pos, target, "hammer", false, false);
        let reach = q.borrow().reachable;
        r = Some(q);
        if reach {
            break;
        }
    }
    let r = r.unwrap();
    r.borrow_mut().outside_in = oi;
    r.borrow_mut().inside_out = inside_out;
    set(|s| s.hammer_roll = HAMMER_ROLL);
    r
}
