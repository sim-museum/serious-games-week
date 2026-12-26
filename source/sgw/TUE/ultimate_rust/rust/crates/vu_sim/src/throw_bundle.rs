// SPDX-License-Identifier: MPL-2.0

use crate::throw_solver as ts;
use crate::var::{Arr, Dict, Key, Var};
use crate::{arr, dict};
use std::cell::{Cell, RefCell};
use vu_gd::*;

const FLOAT_Y: f64 = 0.6;
const TRIGGER_FEEL: f64 = 0.12;
const TOUCH_TOP: f64 = 0.4;
const CLOUD_RT: f64 = 0.9;

fn remap(value: f64, istart: f64, istop: f64, ostart: f64, ostop: f64) -> f64 {
    lerpf(ostart, ostop, (value - istart) / (istop - istart))
}

fn shape_of(l: f64, r: f64) -> Dict {
    if l >= TRIGGER_FEEL && r >= TRIGGER_FEEL {
        return dict! {"high" => clampf(minf(l, r), 0.0, 1.0)};
    }
    if l >= TRIGGER_FEEL {
        if l < TOUCH_TOP {
            return dict! {"touch" => true};
        }
        return dict! {"bounce" => remap(clampf(l, TOUCH_TOP, 1.0), TOUCH_TOP, 1.0, 0.3, 1.0)};
    }
    if r >= TRIGGER_FEEL {
        return dict! {"more" => clampf(r, 0.0, 1.0)};
    }
    dict! {}
}

fn bent_shape(l: f64, r: f64, low: bool) -> Dict {
    let o = dict! {};
    if low && l >= TRIGGER_FEEL {
        o.set("bounce", remap(clampf(l, TRIGGER_FEEL, 1.0), TRIGGER_FEEL, 1.0, 0.3, 1.0));
    } else if l >= TRIGGER_FEEL {
        o.set("hook", clampf(l, 0.0, 1.0));
    }
    if r >= TRIGGER_FEEL {
        o.set("more", clampf(r, 0.0, 1.0));
    }
    o
}

thread_local! {
    pub static UDBH_ON: Cell<bool> = const { Cell::new(false) };
    pub static OVERHEAD_EDGE_ON: Cell<bool> = const { Cell::new(true) };
    static ROWS: RefCell<Option<Arr>> = const { RefCell::new(None) };
}
pub fn udbh_on() -> bool {
    UDBH_ON.with(|c| c.get())
}
pub fn set_udbh_on(b: bool) {
    UDBH_ON.with(|c| c.set(b))
}
pub fn overhead_edge_on() -> bool {
    OVERHEAD_EDGE_ON.with(|c| c.get())
}
pub fn set_overhead_edge_on(b: bool) {
    OVERHEAD_EDGE_ON.with(|c| c.set(b))
}

pub const SLICES: i64 = 4;
pub const SAMPLES: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

pub fn rows() -> Arr {
    ROWS.with(|c| {
        c.borrow_mut()
            .get_or_insert_with(|| {
                Arr::from_vec(vec![
                    Var::Dict(dict! {"id" => "bh", "name" => "Backhand", "pad" => "D-pad ◀", "keys" => "1, click", "button" => "backhand"}),
                    Var::Dict(dict! {"id" => "bh_more", "name" => "Backhand, more speed", "pad" => "RT (sweep) + D-pad ◀", "keys" => "", "button" => "backhand", "axis" => "rt"}),
                    Var::Dict(dict! {"id" => "bh_lt", "name" => "Backhand, touch to air bounce", "pad" => "LT (sweep) + D-pad ◀", "keys" => "", "button" => "backhand", "axis" => "lt"}),
                    Var::Dict(dict! {"id" => "bh_high", "name" => "Backhand, high release", "pad" => "LT + RT (sweep both) + D-pad ◀; Y held = full", "keys" => "", "button" => "backhand", "axis" => "both"}),
                    Var::Dict(dict! {"id" => "bh_low", "name" => "Backhand, low release", "pad" => "X held + D-pad ◀", "keys" => "1 (advanced: ◀ with 2)", "button" => "backhand", "x" => true}),
                    Var::Dict(dict! {"id" => "bh_hyzer", "name" => "Backhand inside-out (hyzer)", "pad" => "LB held + D-pad ◀, RT sweeps the bend", "keys" => "", "button" => "backhand", "lb" => true, "axis" => "rt"}),
                    Var::Dict(dict! {"id" => "bh_anhyzer", "name" => "Backhand outside-in (anhyzer)", "pad" => "RB held + D-pad ◀, RT sweeps the bend", "keys" => "", "button" => "backhand", "rb" => true, "axis" => "rt"}),
                    Var::Dict(dict! {"id" => "bh_hyzer_hook", "name" => "Backhand inside-out, hooked high", "pad" => "LB held + D-pad ◀, LT sweeps the hook", "keys" => "", "button" => "backhand", "lb" => true, "axis" => "lt"}),
                    Var::Dict(dict! {"id" => "bh_anhyzer_hook", "name" => "Backhand outside-in, hooked high", "pad" => "RB held + D-pad ◀, LT sweeps the hook", "keys" => "7 (advanced: ◀ with 6 and 7)", "button" => "backhand", "rb" => true, "axis" => "lt"}),
                    Var::Dict(dict! {"id" => "bh_hyzer_bounce", "name" => "Backhand inside-out air bounce", "pad" => "LB + X held + D-pad ◀, LT sweeps the bounce", "keys" => "", "button" => "backhand", "lb" => true, "x" => true, "axis" => "lt"}),
                    Var::Dict(dict! {"id" => "bh_anhyzer_bounce", "name" => "Backhand outside-in air bounce", "pad" => "RB + X held + D-pad ◀, LT sweeps the bounce", "keys" => "", "button" => "backhand", "rb" => true, "x" => true, "axis" => "lt"}),
                    Var::Dict(dict! {"id" => "fh", "name" => "Forehand", "pad" => "D-pad ▶", "keys" => "2, click", "button" => "forehand"}),
                    Var::Dict(dict! {"id" => "fh_more", "name" => "Forehand, more speed", "pad" => "RT (sweep) + D-pad ▶", "keys" => "", "button" => "forehand", "axis" => "rt"}),
                    Var::Dict(dict! {"id" => "fh_lt", "name" => "Forehand, touch to air bounce", "pad" => "LT (sweep) + D-pad ▶", "keys" => "", "button" => "forehand", "axis" => "lt"}),
                    Var::Dict(dict! {"id" => "fh_high", "name" => "Forehand, high release", "pad" => "LT + RT (sweep both) + D-pad ▶; Y held = full", "keys" => "", "button" => "forehand", "axis" => "both"}),
                    Var::Dict(dict! {"id" => "fh_low", "name" => "Forehand, low release", "pad" => "X held + D-pad ▶", "keys" => "3 (advanced: ▶ with 2)", "button" => "forehand", "x" => true}),
                    Var::Dict(dict! {"id" => "fh_hyzer", "name" => "Forehand inside-out (hyzer)", "pad" => "LB held + D-pad ▶, RT sweeps the bend", "keys" => "", "button" => "forehand", "lb" => true, "axis" => "rt"}),
                    Var::Dict(dict! {"id" => "fh_anhyzer", "name" => "Forehand outside-in (anhyzer)", "pad" => "RB held + D-pad ▶, RT sweeps the bend", "keys" => "", "button" => "forehand", "rb" => true, "axis" => "rt"}),
                    Var::Dict(dict! {"id" => "fh_hyzer_hook", "name" => "Forehand inside-out, hooked high", "pad" => "LB held + D-pad ▶, LT sweeps the hook", "keys" => "", "button" => "forehand", "lb" => true, "axis" => "lt"}),
                    Var::Dict(dict! {"id" => "fh_anhyzer_hook", "name" => "Forehand outside-in, hooked high", "pad" => "RB held + D-pad ▶, LT sweeps the hook", "keys" => "9 (advanced: ▶ with 6 and 7)", "button" => "forehand", "rb" => true, "axis" => "lt"}),
                    Var::Dict(dict! {"id" => "fh_hyzer_bounce", "name" => "Forehand inside-out air bounce", "pad" => "LB + X held + D-pad ▶, LT sweeps the bounce", "keys" => "", "button" => "forehand", "lb" => true, "x" => true, "axis" => "lt"}),
                    Var::Dict(dict! {"id" => "fh_anhyzer_bounce", "name" => "Forehand outside-in air bounce", "pad" => "RB + X held + D-pad ▶, LT sweeps the bounce", "keys" => "", "button" => "forehand", "rb" => true, "x" => true, "axis" => "lt"}),
                    Var::Dict(dict! {"id" => "hammer", "name" => "Hammer", "pad" => "D-pad ▲", "keys" => "3, click", "button" => "hammer"}),
                    Var::Dict(dict! {"id" => "hammer_lt", "name" => "Hammer, low to arced high", "pad" => "LT (sweep) + D-pad ▲", "keys" => "", "button" => "hammer", "axis" => "lt"}),
                    Var::Dict(dict! {"id" => "hammer_lb", "name" => "Hammer short of vertical (blade)", "pad" => "LB held + D-pad ▲, RT sweeps", "keys" => "", "button" => "hammer", "lb" => true, "axis" => "rt"}),
                    Var::Dict(dict! {"id" => "hammer_rb", "name" => "Upside-down forehand (scoober): past vertical", "pad" => "RB held + D-pad ▲, RT sweeps the angle off vertical", "keys" => "", "button" => "hammer", "rb" => true, "axis" => "rt"}),
                    Var::Dict(dict! {"id" => "udbh", "name" => "Upside-down backhand: its plane held to rolled over", "pad" => "Y held + D-pad ▲, RT sweeps the roll-over (LT its arc)", "keys" => "9, click (rolled over)", "button" => "hammer", "y" => true, "axis" => "rt"}),
                    Var::Dict(dict! {"id" => "floater", "name" => "Floater to cloud", "pad" => "Y held + D-pad ▼, RT sweeps the float (all the way: the cloud)", "y" => true, "keys" => "7, click (the cloud)", "button" => "floater", "axis" => "rt"}),
                    Var::Dict(dict! {"id" => "k_high_bh", "name" => "High backhand (shoulder)", "pad" => "", "keys" => "H, 1, click", "kind" => "high_backhand"}),
                    Var::Dict(dict! {"id" => "k_high_fh", "name" => "High forehand (shoulder)", "pad" => "", "keys" => "H, 2, click", "kind" => "high_forehand"}),
                    Var::Dict(dict! {"id" => "k_io_bh", "name" => "Backhand bent back (break)", "pad" => "", "keys" => "1, Shift + click", "kind" => "backhand", "io" => true}),
                    Var::Dict(dict! {"id" => "k_io_fh", "name" => "Forehand bent back (break)", "pad" => "", "keys" => "2, Shift + click", "kind" => "forehand", "io" => true}),
                    Var::Dict(dict! {"id" => "k_blade", "name" => "Blade", "pad" => "", "keys" => "4, click", "kind" => "blade"}),
                    Var::Dict(dict! {"id" => "k_scoober", "name" => "Upside-down forehand (scoober)", "pad" => "", "keys" => "5, click", "kind" => "scoober"}),
                    Var::Dict(dict! {"id" => "k_push", "name" => "Push pass", "pad" => "", "keys" => "6, click", "kind" => "push"}),
                    Var::Dict(dict! {"id" => "k_lefty", "name" => "Lefty forehand (off hand)", "pad" => "", "keys" => "8, click", "kind" => "lefty_forehand"}),
                ])
            })
            .clone()
    })
}

pub fn row(id: &str) -> Dict {
    for r in rows().items() {
        let r = r.dict();
        if &*r.at("id").s() == id {
            return r;
        }
    }
    dict! {}
}

pub fn is_band(r: &Dict) -> bool {
    !r.get("axis", "").s().is_empty()
}

pub fn slices(r: &Dict) -> i64 {
    if is_band(r) { SLICES } else { 1 }
}

pub fn slice_of(r: &Dict, s: f64) -> i64 {
    if is_band(r) { clampi(int(s * SLICES as f64), 0, SLICES - 1) } else { 0 }
}

pub fn samples(r: &Dict) -> Vec<f64> {
    if is_band(r) { SAMPLES.to_vec() } else { vec![0.0] }
}

pub fn made_with(r: &Dict, device: &str) -> bool {
    if device == "kbd" {
        return made_with(r, "pad") || made_with(r, "keys");
    }
    !r.get(device, "").s().is_empty()
}

pub fn triggers(r: &Dict, s: f64) -> [f64; 2] {
    match &*r.get("axis", "").s() {
        "rt" => [0.0, s],
        "lt" => [s, 0.0],
        "both" => [s, s],
        _ => [0.0, 0.0],
    }
}

pub fn opts_for(r: &Dict, s: f64, side: &str, dist: f64) -> Arr {
    if !made_with(r, "pad") {
        return arr![r.at("kind").s(), dict! {"io" => r.get("io", false)}];
    }
    let tr = triggers(r, s);
    let (tr0, tr1) = (tr[0], tr[1]);
    let button = r.at("button").s();
    if &*button == "floater" {
        if tr1 >= CLOUD_RT && dist <= ts::range_of("cloud") {
            return arr!["cloud", dict! {}];
        }
        return arr![side, dict! {"floaty" => FLOAT_Y + (1.0 - FLOAT_Y) * clampf(tr1, 0.0, 1.0)}];
    }
    if &*button == "hammer" && r.get("y", false).truthy() {
        return arr![ts::UDBH, dict! {"roll" => clampf(tr1, 0.0, 1.0)}];
    }
    let bent = r.get("lb", false).truthy() || r.get("rb", false).truthy();
    let o = if bent && &*button != "hammer" {
        bent_shape(tr0, tr1, r.get("x", false).b())
    } else {
        shape_of(tr0, tr1)
    };
    let mut o = o;
    if &*button == "hammer" && tr0 >= TRIGGER_FEEL {
        o = dict! {"arc" => clampf(tr0, 0.0, 1.0)};
    }
    o.set("oi", r.get("lb", false));
    o.set("io", r.get("rb", false).truthy() && !r.get("lb", false).truthy());
    if r.get("x", false).truthy() && !o.has("bounce") {
        o.set("low", true);
    }
    if r.get("y", false).truthy() {
        o.set("high", 1.0);
        o.erase("touch");
        o.erase("bounce");
    }
    arr![button, o]
}

pub fn classify(button: &str, lb: bool, rb: bool, x: bool, y: bool, lt: f64, rt: f64) -> Arr {
    let feel = TRIGGER_FEEL;
    match button {
        "floater" => return arr!["floater", rt],
        "dump" => {
            if y {
                return arr!["floater", rt];
            }
        }
        "hammer" => {
            if lb {
                return arr!["hammer_lb", rt];
            }
            if rb {
                return arr!["hammer_rb", rt];
            }
            if y && udbh_on() {
                return arr!["udbh", rt];
            }
            if lt >= feel {
                return arr!["hammer_lt", lt];
            }
            return arr!["hammer", 0.0];
        }
        "backhand" | "forehand" => {
            let k = if button == "backhand" { "bh" } else { "fh" };
            if x && (lb || rb) && lt >= feel {
                return arr![format!("{}{}_bounce", k, if lb { "_hyzer" } else { "_anhyzer" }), lt];
            }
            if x {
                return arr![format!("{k}_low"), 0.0];
            }
            if lb || rb {
                let b = format!("{}{}", k, if lb { "_hyzer" } else { "_anhyzer" });
                return if lt >= feel { arr![format!("{b}_hook"), lt] } else { arr![b, rt] };
            }
            if y {
                return arr![format!("{k}_high"), 1.0];
            }
            if lt >= feel && rt >= feel {
                return arr![format!("{k}_high"), minf(lt, rt)];
            }
            if lt >= feel {
                return arr![format!("{k}_lt"), lt];
            }
            if rt >= feel {
                return arr![format!("{k}_more"), rt];
            }
            return arr![k, 0.0];
        }
        _ => {}
    }
    arr!["", 0.0]
}

pub fn classify_keys(kind: &str, high: bool, shift: bool) -> Arr {
    let bf = kind == "backhand" || kind == "forehand";
    if high && bf {
        return arr![format!("k_high_{}", if kind == "backhand" { "bh" } else { "fh" }), 0.0];
    }
    if shift && bf {
        return arr![format!("k_io_{}", if kind == "backhand" { "bh" } else { "fh" }), 0.0];
    }
    match kind {
        "backhand" => arr!["bh", 0.0],
        "forehand" => arr!["fh", 0.0],
        "hammer" => arr!["hammer", 0.0],
        "cloud" => arr!["floater", 1.0],
        "blade" => arr!["k_blade", 0.0],
        "scoober" => arr!["k_scoober", 0.0],
        "upside_down_backhand" => arr!["udbh", 1.0],
        "push" => arr!["k_push", 0.0],
        "lefty_forehand" => arr!["k_lefty", 0.0],
        _ => arr!["", 0.0],
    }
}

pub fn resample(path: &[Vec3], n: i64) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = Vec::new();
    if path.len() < 2 {
        return path.to_vec();
    }
    let mut cum: Vec<f32> = vec![0.0];
    for i in 1..path.len() {
        let v = cum[i - 1] as f64 + path[i].distance_to(path[i - 1]);
        cum.push(v as f32);
    }
    let total = cum[cum.len() - 1] as f64;
    let mut j = 1usize;
    for k in 0..n {
        let want = total * k as f64 / (n - 1) as f64;
        while j < path.len() - 1 && (cum[j] as f64) < want {
            j += 1;
        }
        let seg = maxf(cum[j] as f64 - cum[j - 1] as f64, 1e-6);
        out.push(path[j - 1].lerp(path[j], clampf((want - cum[j - 1] as f64) / seg, 0.0, 1.0)));
    }
    out
}

pub const AI_FAMILIES: [(&str, f64); 43] = [
    ("bh", 0.0), ("bh_more", 1.0), ("bh_lt", 0.25), ("bh_lt", 1.0), ("bh_high", 1.0), ("bh_low", 0.0),
    ("bh_hyzer", 0.0), ("bh_hyzer", 1.0), ("bh_anhyzer", 0.0), ("bh_anhyzer", 1.0), ("bh_hyzer_hook", 1.0),
    ("bh_anhyzer_hook", 1.0), ("bh_hyzer_bounce", 1.0), ("bh_anhyzer_bounce", 1.0),
    ("fh", 0.0), ("fh_more", 1.0), ("fh_lt", 0.25), ("fh_lt", 1.0), ("fh_high", 1.0), ("fh_low", 0.0),
    ("fh_hyzer", 0.0), ("fh_hyzer", 1.0), ("fh_anhyzer", 0.0), ("fh_anhyzer", 1.0), ("fh_hyzer_hook", 1.0),
    ("fh_anhyzer_hook", 1.0), ("fh_hyzer_bounce", 1.0), ("fh_anhyzer_bounce", 1.0),
    ("hammer", 0.0), ("hammer_lt", 1.0), ("hammer_lb", 0.0), ("hammer_rb", 0.0), ("udbh", 1.0), ("floater", 0.5), ("floater", 1.0),
    ("k_high_bh", 0.0), ("k_high_fh", 0.0), ("k_io_bh", 0.0), ("k_io_fh", 0.0), ("k_lefty", 0.0), ("k_blade", 0.0),
    ("k_scoober", 0.0), ("k_push", 0.0),
];
pub const AI_LONG: f64 = 24.0;
pub const AI_LONG_FAMILIES: [&str; 5] = ["bh", "fh", "bh_hyzer", "fh_hyzer", "hammer"];

pub fn family_key(f: &Arr) -> String {
    format!("{}@{:.2}", f.at(0).s(), f.at(1).f())
}

pub const BLOCK_GROUND: f64 = 0.2;
pub const BLOCK_LOW: f64 = 0.45;
pub const BLOCK_SHOULDER: f64 = 0.82;
pub const BLOCK_OVER: f64 = 1.2;
pub const BLOCK_JUMP: f64 = 1.55;
pub const BLOCK_REACH: [f64; 4] = [0.55, 1.0, 0.75, 0.45];
pub const BLOCK_DELAY: [f64; 4] = [0.2, 0.0, 0.3, 0.45];

fn pose_reach(pose: &str) -> Option<[f64; 4]> {
    match pose {
        "" => Some([1.0, 1.0, 1.0, 1.0]),
        "tight" => Some([1.3, 1.3, 0.0, 0.0]),
        "deny_high" => Some([0.4, 0.7, 1.4, 1.4]),
        _ => None,
    }
}

pub const SHIELD_R: f64 = 0.35;
pub const SHIELD_TOP: f64 = 1.9;
pub const SHIELD_K: f64 = 0.25;

pub fn round_body(a: Vec3, b: Vec3, c: Vec3, r: f64) -> f64 {
    let a2 = Vec2::new(a.x as f64, a.z as f64);
    let b2 = Vec2::new(b.x as f64, b.z as f64);
    let c2 = Vec2::new(c.x as f64, c.z as f64);
    let ab = b2 - a2;
    let l2 = ab.length_squared();
    let direct = l2.sqrt();
    if l2 < 1e-6 {
        return direct;
    }
    let u = (c2 - a2).dot(ab) / l2;
    if u <= 0.0 || u >= 1.0 {
        return direct;
    }
    let near = a2 + ab * u;
    let off = near - c2;
    let perp = off.length();
    if perp >= r {
        return direct;
    }
    let n = if perp > 1e-4 { off / perp } else { Vec2::new(-(ab.y as f64), ab.x as f64).normalized() };
    let x = c2 + n * r;
    (x - a2).length() + (b2 - x).length()
}

pub fn block_reach(h: f64, tall: f64) -> (f64, f64, i64) {
    let a = block_reach_(h, tall);
    (a.at(0).f(), a.at(1).f(), if a.len() > 2 { a.at(2).i() } else { 0 })
}

pub fn block_reach_(h: f64, tall: f64) -> Arr {
    if h < BLOCK_GROUND || h > BLOCK_JUMP * tall {
        return arr![0.0, 1e9];
    }
    let mut band = 0usize;
    if h >= BLOCK_LOW * tall {
        band = 1;
    }
    if h >= BLOCK_SHOULDER * tall {
        band = 2;
    }
    if h >= BLOCK_OVER * tall {
        band = 3;
    }
    arr![BLOCK_REACH[band], BLOCK_DELAY[band], band as i64]
}

pub fn catch_reach(h: f64, top: f64, reach: f64) -> f64 {
    if h >= 0.3 && h <= top { reach } else { 0.0 }
}

pub const RECV_ADJUST: f64 = 1.5;
pub const PROX: f64 = 1.5;
pub const CONTEST: f64 = 0.05;
pub const NEAR_D_W: f64 = 2.0;
pub const NEAR_R_CAP: f64 = 1.5;
pub const AT_CATCH: f64 = 0.15;
pub const AT_CATCH_W: f64 = 0.3;

pub const LUNGE: f64 = 1.8;
pub const IN_STRIDE: f64 = 4.0;
pub const TRAIL_COS: f64 = -0.3;
pub const TRAIL_K: f64 = 0.2;

pub fn trailing(c: Vec3, rc: Vec3, v: Vec3, q: Vec3) -> bool {
    let vf = Vec2::new(v.x as f64, v.z as f64);
    if vf.length() < IN_STRIDE {
        return false;
    }
    let u = vf.normalized();
    let off = Vec2::new(c.x as f64 - rc.x as f64, c.z as f64 - rc.z as f64);
    if off.length() < 0.05 || off.normalized().dot(u) > TRAIL_COS {
        return false;
    }
    Vec2::new(q.x as f64 - rc.x as f64, q.z as f64 - rc.z as f64).dot(u) >= -0.3
}

pub fn recv_speed_(recv: &Dict, t: f64) -> f64 {
    if !recv.has("acc") {
        return recv.at("pace").f();
    }
    minf(recv.at("v0").f() + recv.at("acc").f() * t, recv.at("vmax").f())
}

pub fn recv_run_(recv: &Dict, t: f64) -> f64 {
    if !recv.has("acc") {
        return recv.at("pace").f() * t;
    }
    let v0 = recv.at("v0").f();
    let vmax = recv.at("vmax").f();
    let acc = recv.at("acc").f();
    let t1 = maxf(vmax - v0, 0.0) / acc;
    if t <= t1 {
        return v0 * t + 0.5 * acc * t * t;
    }
    v0 * t1 + 0.5 * acc * t1 * t1 + vmax * (t - t1)
}

fn clamp2(v: Vec2, lo: Vec2, hi: Vec2) -> Vec2 {
    let c = |v: f32, a: f32, b: f32| if v < a { a } else if v > b { b } else { v };
    Vec2::f32(c(v.x, lo.x, hi.x), c(v.y, lo.y, hi.y))
}

pub fn weigh(path: &Arr, w: f64, defs: &Arr, recv: &Dict, react: f64, react_wind: f64, mark_k: f64) -> Dict {
    let out = dict! {"ok" => false, "why" => "never in her reach", "catch" => -1.0, "near_d" => 0.0, "near_r" => 0.0, "score" => -1e9};
    if path.len() < 2 {
        return out;
    }
    let mut t_catch = -1.0;
    let mut near_d = 0.0;
    let mut near_r = 0.0;
    let mut first_def = 1e9;
    let mut contested = false;
    let mut lo = Vec2::new(f64::INFINITY, f64::INFINITY);
    let mut hi = Vec2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
    let pts: Vec<(f64, Vec3)> = path.items().iter().map(|e| {
        let e = e.arr();
        (e.at(0).f(), e.at(1).v3())
    }).collect();
    for &(_, pq) in &pts {
        lo = Vec2::new(minf(lo.x as f64, pq.x as f64), minf(lo.y as f64, pq.z as f64));
        hi = Vec2::new(maxf(hi.x as f64, pq.x as f64), maxf(hi.y as f64, pq.z as f64));
    }
    let t_end = pts[pts.len() - 1].0;
    let mut near_defs: Vec<Dict> = Vec::new();
    for d in defs.items() {
        let d = d.dict();
        let dpos = d.at("pos").v3();
        let dp = Vec2::new(dpos.x as f64, dpos.z as f64);
        let gap = (dp - clamp2(dp, lo, hi)).length();
        let vel = d.get("vel", Vec3::ZERO).v3();
        if gap
            <= BLOCK_REACH[1] + PROX + d.at("speed").f() * t_end + vel.length() * (w + maxf(react, react_wind)) + d.get("leap", 0.0).f()
        {
            near_defs.push(d);
        }
    }
    let lag = recv.get("lag", 0.0).f();
    let rstop = recv.at("stop").f();
    let mut prev_t = 0.0;
    for &(t, q) in &pts {
        let dt = t - prev_t;
        prev_t = t;
        let tau = w + t;
        let run = minf(recv_run_(recv, maxf(tau - lag, 0.0)), rstop);
        let rc: Vec3 = recv.at("pos").v3() + recv.at("dir").v3() * run;
        let rr = catch_reach(q.y as f64, recv.at("top").f(), recv.at("reach").f());
        let r_in = rr > 0.0
            && Vec2::new(q.x as f64 - rc.x as f64, q.z as f64 - rc.z as f64).length() <= rr + RECV_ADJUST * maxf(tau - lag, 0.0);
        if r_in {
            if t_catch < 0.0 {
                t_catch = t;
            }
            near_r += dt;
        }
        if t_catch >= 0.0 && t > t_catch + 0.6 {
            break;
        }
        if t_catch >= 0.0 && first_def < t_catch - CONTEST {
            break;
        }
        if t_catch >= 0.0 && (t > t_catch + AT_CATCH || contested) {
            continue;
        }
        if t_catch < 0.0 && first_def < 1e8 {
            continue;
        }
        for d in &near_defs {
            let br = block_reach_(q.y as f64 - d.get("leap", 0.0).f(), d.at("tall").f());
            if br.at(0).f() <= 0.0 {
                continue;
            }
            let c: Vec3;
            let r: f64;
            let dmark = d.at("mark").truthy();
            if dmark {
                let pose = d.get("pose", "").s();
                let pr = pose_reach(&pose).unwrap_or_else(|| pose_reach("").unwrap());
                br.set(0, br.at(0).f() * pr[br.at(2).i() as usize] * mark_k);
                if br.at(0).f() <= 0.0 {
                    continue;
                }
                c = d.at("pos").v3();
                r = if t >= br.at(1).f() {
                    br.at(0).f() + d.at("speed").f() * maxf(0.0, t - react)
                } else {
                    d.at("speed").f() * maxf(0.0, t - react)
                };
            } else {
                let of = d.get("of", Var::Nil);
                let re = if react_wind >= 0.0 && !of.is_nil() && of.eq_gd(&recv.get("who", Var::Nil)) { react_wind - w } else { react };
                c = d.at("pos").v3() + d.at("vel").v3() * (w + minf(t, re));
                r = br.at(0).f() * LUNGE + d.at("speed").f() * maxf(0.0, t - re - br.at(1).f());
            }
            let flat = Vec2::new(q.x as f64 - c.x as f64, q.z as f64 - c.z as f64).length();
            let mut way = flat;
            if !dmark && (q.y as f64) < SHIELD_TOP {
                way = round_body(c, q, rc, SHIELD_R);
            }
            let m = way - r;
            if t_catch >= 0.0 {
                if m <= 0.0 && way <= flat + 1e-3 {
                    contested = true;
                    let tr = maxf(tau - lag, 0.0);
                    let vr = recv.at("dir").v3() * (if run < rstop { recv_speed_(recv, tr) } else { 0.0 });
                    near_d += AT_CATCH_W * (if !dmark && trailing(c, rc, vr, q) { TRAIL_K } else { 1.0 });
                }
                continue;
            }
            if m <= 0.0 {
                first_def = minf(first_def, t);
            } else if m < PROX {
                near_d += dt * (1.0 - m / PROX);
            }
        }
    }
    if t_catch < 0.0 {
        return out;
    }
    out.set("catch", t_catch);
    out.set("contested", contested);
    out.set("near_d", near_d);
    out.set("near_r", near_r);
    if first_def < t_catch - CONTEST {
        out.set("why", "a defender gets to it first");
        return out;
    }
    out.set("ok", true);
    out.set("why", "");
    out.set("score", minf(near_r, NEAR_R_CAP) - NEAR_D_W * near_d);
    out
}

pub const TIE: f64 = 0.1;
pub const OVERHEAD: [&str; 9] = ["hammer", "hammer_lt", "hammer_lb", "hammer_rb", "udbh", "floater", "k_blade", "k_scoober", "k_push"];
pub const OVERHEAD_EDGE: f64 = 1.0;
pub const HELD_BACK: [&str; 6] = ["hammer", "hammer_lt", "hammer_rb", "udbh", "k_scoober", "k_push"];

pub const MATCH_MIX: [(&str, f64); 9] = [
    ("backhand", 0.39), ("forehand", 0.57), ("blade", 0.01), ("floater", 0.02), ("push", 0.0), ("lefty", 0.01),
    ("hammer", 0.0), ("scoober", 0.0), ("udbh", 0.0),
];
fn match_mix(g: &str, default: f64) -> f64 {
    MATCH_MIX.iter().find(|(k, _)| *k == g).map_or(default, |&(_, v)| v)
}
pub const MIX_W: f64 = 0.4;
pub const SHOW_TIE: f64 = 2.0;
pub const MATCH_TIE: f64 = 0.5;

pub fn mix_group(row_id: &str) -> &'static str {
    if row_id == "hammer_lb" || row_id == "k_blade" {
        return "blade";
    }
    if row_id.starts_with("hammer") {
        return "hammer";
    }
    if row_id == "k_scoober" {
        return "scoober";
    }
    if row_id == "udbh" {
        return "udbh";
    }
    if row_id == "floater" {
        return "floater";
    }
    if row_id == "k_push" {
        return "push";
    }
    if row_id == "k_lefty" {
        return "lefty";
    }
    if row_id.starts_with("fh") || row_id == "k_high_fh" || row_id == "k_io_fh" {
        return "forehand";
    }
    "backhand"
}

fn key_str(k: &Key) -> String {
    match k {
        Key::S(s) => s.to_string(),
        Key::I(i) => i.to_string(),
        other => panic!("String of key {other:?}"),
    }
}

fn is_in(s: &str, set: &[&str]) -> bool {
    set.contains(&s)
}
fn x_ok(x: &Arr) -> bool {
    x.at(1).dict().at("ok").truthy()
}
fn x_score(x: &Arr) -> f64 {
    x.at(1).dict().at("score").f()
}
fn x_row(x: &Arr) -> String {
    x.at(0).arr().at(0).s().to_string()
}

pub fn pick(weighed: &Arr, history: &Arr, over_alone: bool, style: &str, rows: &Dict) -> Arr {
    if style == "show" {
        return pick_show_(weighed, history, rows);
    }
    let mut weighed = weighed.clone();
    if style == "match" && !rows.is_empty() {
        weighed = mix_cost_(&weighed, rows);
    }
    let mut best = -1e9;
    let mut best_flat = -1e9;
    for x in weighed.items() {
        let x = x.arr();
        if x_ok(&x) {
            best = maxf(best, x_score(&x));
            if !is_in(&x_row(&x), &HELD_BACK) {
                best_flat = maxf(best_flat, x_score(&x));
            }
        }
    }
    if best <= -1e8 {
        return arr![];
    }
    if overhead_edge_on() && best_flat <= -1e8 && !over_alone {
        return arr![];
    }
    if overhead_edge_on() && best_flat > -1e8 && best < best_flat + OVERHEAD_EDGE {
        let flat_only = Arr::new();
        for x in weighed.items() {
            if !is_in(&x_row(&x.arr()), &HELD_BACK) {
                flat_only.push(x);
            }
        }
        weighed = flat_only;
        best = best_flat;
    }
    let under = dict! {};
    let mut n: i64 = 0;
    if style == "match" {
        for (_, v) in rows.items() {
            n += v.i();
        }
        if n >= 5 {
            for (g, v) in MATCH_MIX {
                under.set(g, v);
            }
            for (k, v) in rows.items() {
                let g = mix_group(&key_str(&k));
                under.set(g, under.get(g, 0.0).f() - v.f() / n as f64);
            }
        }
    }
    let tie = if !under.is_empty() { MATCH_TIE } else { TIE };
    let mut choice = Arr::new();
    let mut choice_rank = -1.0;
    for x in weighed.items() {
        let x = x.arr();
        if !x_ok(&x) || x_score(&x) < best - tie {
            continue;
        }
        let k = family_key(&x.at(0).arr());
        let at = history.items().iter().rposition(|h| h.eq_gd(&Var::from(k.as_str()))).map_or(-1, |i| i as i64);
        let age = if at < 0 { history.len() as i64 + 1 } else { history.len() as i64 - at };
        let mut rank = (age + if is_in(&x_row(&x), &OVERHEAD) { 0 } else { 1000 }) as f64;
        if !under.is_empty() {
            if match_mix(mix_group(&x_row(&x)), 0.0) <= 0.0 {
                continue;
            }
            rank += 1.0e6 * under.get(mix_group(&x_row(&x)), 0.0).f();
        }
        if rank > choice_rank || (rank == choice_rank && x_score(&x) > x_score(&choice)) {
            choice = x;
            choice_rank = rank;
        }
    }
    if choice.is_empty() && !under.is_empty() {
        return pick(&weighed, history, over_alone, "", &dict! {});
    }
    choice
}

pub fn pick_show_(weighed: &Arr, history: &Arr, rows: &Dict) -> Arr {
    let mut best = -1e9;
    for x in weighed.items() {
        let x = x.arr();
        if x_ok(&x) {
            best = maxf(best, x_score(&x));
        }
    }
    if best <= -1e8 {
        return arr![];
    }
    let mut least: i64 = 1 << 30;
    for x in weighed.items() {
        let x = x.arr();
        if x_ok(&x) && x_score(&x) >= best - SHOW_TIE {
            least = mini(least, rows.get(x_row(&x), 0).i());
        }
    }
    let pool = Arr::new();
    for x in weighed.items() {
        let a = x.arr();
        if x_ok(&a) && x_score(&a) >= best - SHOW_TIE && rows.get(x_row(&a), 0).i() == least {
            pool.push(x);
        }
    }
    let keep = overhead_edge_on();
    set_overhead_edge_on(false);
    let r = pick(&pool, history, true, "", &dict! {});
    set_overhead_edge_on(keep);
    r
}

pub fn mix_cost_(weighed: &Arr, rows: &Dict) -> Arr {
    let by = dict! {};
    let mut n: i64 = 0;
    for (k, v) in rows.items() {
        let g = mix_group(&key_str(&k));
        by.set(g, by.get(g, 0).i() + v.i());
        n += v.i();
    }
    if n < 5 {
        return weighed.clone();
    }
    let out = Arr::new();
    for xv in weighed.items() {
        let x = xv.arr();
        if !x_ok(&x) {
            out.push(xv);
            continue;
        }
        let g = mix_group(&x_row(&x));
        let over = by.get(g, 0).f() / n as f64 - match_mix(g, 0.0);
        if over > 0.0 {
            let res = x.at(1).dict().duplicate(false);
            res.set("score", res.at("score").f() - MIX_W * over * 10.0);
            let o = arr![x.at(0), res];
            for e in x.slice(2, i64::MAX).items() {
                o.push(e);
            }
            out.push(o);
        } else {
            out.push(xv);
        }
    }
    out
}
