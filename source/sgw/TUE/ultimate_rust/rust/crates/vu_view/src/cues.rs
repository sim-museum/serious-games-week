// SPDX-License-Identifier: MPL-2.0

use crate::athlete::*;
use crate::adjust::GripKind;
use bevy::math::Vec3;
use vu_sim::match_::{Match, Phase, CATCH_TOP, FAKE_STOP, FAKE_TIME, PLAYERS, PULL_AT, PULL_CHEST, PULL_TAPS_T, REACH};
use vu_sim::player_state::PlayerState;
use vu_sim::var::Var;

#[derive(Default)]
pub struct Drawn {
    pub windups: i64,
    pub fakes: i64,
    pub bites: i64,
    pub layouts: i64,
    pub interceptions: i64,
    pub jumps: i64,
    pub leaps: i64,
    pub catch_key: i64,
    pub taps: i64,
    pub gripping: Option<usize>,
    pub casts: i64,
    pub cast: Vec<Option<String>>,
    pub subs_key: Option<(bool, i64, i64, i64)>,
    pub subs_n: usize,
    pub air: Vec<f64>,
}

pub const PIVOT_STEP: f32 = 0.55;
pub const PLANT_CROUCH: f32 = 0.8;
pub const HOLD_CROUCH: f32 = 0.45;
pub const LAYOUT_LEAD: f32 = 0.1;
pub const EASY_ALONE: f32 = 3.0;
pub const SIDE_ON_COS: f32 = -0.17;

fn g(v: vu_gd::Vec3) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

pub fn player_view(p: &PlayerState) -> PlayerView {
    PlayerView {
        pos: g(p.pos),
        vel: g(p.vel),
        role: p.role.clone(),
        zone_role: p.zone_role.clone(),
        cheer: p.cheer.clone(),
        cheer_n: p.cheer_n,
        cheer_face: g(p.cheer_face),
        plant: p.plant,
        drive: p.drive,
        plant_way: g(p.plant_way),
        lift: p.lift as f32,
        burst: p.burst as f32,
        benched: p.benched,
        height: p.height as f32,
        lefty: p.lefty,
        nerves: p.inner.as_ref().map_or(0.0, |i| i.borrow().nerves as f32),
        slump: p.inner.as_ref().map_or(0.0, |i| i.borrow().slump() as f32),
        crouch: p.crouch as f32,
    }
}

pub fn make_bodies(m: &Match, db: &ClipDb) -> Vec<AthleteState> {
    m.pl.iter().enumerate().map(|(id, p)| {
        let t = (p.team as usize).min(1);
        let v = roster_variant(t, p.idx as usize, line_on(m, t));
        let mut a = AthleteState::new(db, v, t, p.number, p.height as f32, p.lefty, id as u32 + 1);
        if let Some(dr) = pickup_dress(m, t, p.idx as usize) {
            a = AthleteState::new(db, &dr.0, t, 0, p.height as f32, p.lefty, id as u32 + 1);
            a.kit = dr.1;
        }
        a.pos = g(p.pos);
        a.prev_pos = a.pos;
        a.yaw = if m.dir.get(t).copied().unwrap_or(1) >= 0 { std::f32::consts::FRAC_PI_2 } else { -std::f32::consts::FRAC_PI_2 };
        a
    }).collect()
}

fn line_on(m: &Match, t: usize) -> i64 {
    if t < m.line_on.len() { m.line_on.at(t as i64).i() } else { 0 }
}

fn step_out_forehand(m: &Match) -> bool {
    if m.windup_kind != "forehand" || m.practice == "throw" {
        return false;
    }
    let Some(pend) = &m.pending else { return false };
    let r = pend.borrow();
    let Some(st) = &r.state else { return false };
    if r.bounce > 0.0 {
        return false;
    }
    let a = g(r.arrival) - g(st.borrow().pos);
    (a.x * a.x + a.z * a.z).sqrt() >= STEP_OUT_FROM
}

fn catch_lead(m: &mut Match) -> f32 {
    if !(m.phase == Phase::FLIGHT || m.phase == Phase::PULL) || m.receiver.is_none() || m.disc.time < 0.1 {
        return -1.0;
    }
    let r = m.receiver.unwrap();
    if m.phase == Phase::PULL && m.pull_wait_(Some(r)) {
        let h = m.pl[r].height as f32;
        let t_fall = (m.disc.pos.y - h * PULL_CHEST as f32) / (-m.disc.vel.y).max(0.5);
        return if (0.0..0.25).contains(&t_fall) { t_fall } else { -1.0 };
    }
    let to = Vec3::new(m.pl[r].pos.x - m.disc.pos.x, 0.0, m.pl[r].pos.z - m.disc.pos.z);
    let v = Vec3::new(m.disc.vel.x, 0.0, m.disc.vel.z);
    let closing = if to.length() > 0.01 { v.dot(to.normalize()) } else { v.length() };
    if closing < 1.0 {
        return -1.0;
    }
    let t = (to.length() - REACH as f32).max(0.0) / closing;
    if t < 0.25 { t } else { -1.0 }
}

fn catch_height(m: &Match, lead: f32) -> f32 {
    (m.disc.pos.y + m.disc.vel.y * lead).clamp(0.0, CATCH_TOP as f32)
}

fn release_in(m: &Match) -> f32 {
    if m.phase == Phase::LINE_UP { (PULL_AT as f32 - m.phase_time as f32).max(0.0) } else { m.windup_left as f32 }
}

fn mark_pose(m: &Match, t: usize) -> MarkPose {
    if t < m.mark_pose.len() {
        if let Var::Str(s) = m.mark_pose.at(t as i64) {
            return match &*s {
                "tight" => MarkPose::Tight,
                "deny_high" => MarkPose::DenyHigh,
                _ => MarkPose::None,
            };
        }
    }
    MarkPose::None
}

pub fn clip_kind(kind: &str, r: &vu_sim::release::Release) -> String {
    let mut vk = kind.to_string();
    if vk == "forehand" && r.bounce > 0.0 && !r.huck {
        vk = "forehand_bounce".into();
    }
    if (vk == "backhand" || vk == "forehand") && r.high > 0.0 && r.bounce <= 0.0 && !r.huck {
        vk = format!("high_{vk}");
    }
    if r.kind == "hammer" && r.inside_out {
        vk = "scoober".into();
    }
    vk
}

pub fn advance(m: &mut Match, bodies: &mut Vec<AthleteState>, d: &mut Drawn, db: &ClipDb, dt: f32) {
    TICK.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    recast(m, d);
    relines(m, bodies, db, d);
    pickup_subs(m, bodies, d, db, dt);
    if m.windups != d.windups {
        if let Some(wb) = m.windup_by {
            let (mut at, mut hd) = (None, Vec3::ZERO);
            let mut vk = m.windup_kind.clone();
            if let Some(pend) = &m.pending {
                let r = pend.borrow();
                vk = clip_kind(&m.windup_kind, &r);
                if let Some(st) = &r.state {
                    at = Some(g(st.borrow().pos));
                    hd = g(st.borrow().vel);
                }
            }
            let wpos = g(m.pl[wb].pos);
            if at.is_none() && m.phase == Phase::LINE_UP {
                hd = g(m.pull_heading());
                at = Some(g(vu_sim::throw_solver::release_point(m.pl[wb].pos, vu_gd::Vec3::new(hd.x as f64, hd.y as f64, hd.z as f64), &m.windup_kind, -1.0)));
            }
            let so = step_out_forehand(m);
            let lead = release_in(m);
            bodies[wb].start_throw(db, &vk, lead, at, hd, Some(wpos), false, so);
            let power = m.pending.as_ref().is_some_and(|p| p.borrow().power);
            bodies[wb].adj.grip = match (power, m.windup_kind.as_str()) {
                (false, _) => GripKind::None,
                (true, "backhand") => GripKind::Fist,
                (true, _) => GripKind::Fingers,
            };
            d.gripping = if power { Some(wb) } else { None };
        }
    }
    d.windups = m.windups;
    if let Some(gb) = d.gripping {
        if m.pending.is_none() && m.windup_left <= 0.0 && m.phase != Phase::HOLD {
            bodies[gb].adj.grip = GripKind::None;
            d.gripping = None;
        }
    }
    if m.phase == Phase::LINE_UP {
        if let Some(wb) = m.windup_by {
            if bodies[wb].adj.reach.aim.is_some() {
                let hd = m.pull_heading();
                bodies[wb].adj.reach.aim = Some(g(vu_sim::throw_solver::release_point(m.pl[wb].pos, hd, &m.windup_kind, -1.0)));
            }
        }
    }
    let pulls = m.stats.get("pulls", 0).i();
    if m.phase == Phase::LINE_UP && !m.pull_aiming && !m.pull_stands()
        && m.phase_time >= PULL_AT - m.pull_windup() - PULL_TAPS_T && d.taps != pulls && m.windup_by.is_none()
    {
        d.taps = pulls;
        let pp = m.pulling_team() as usize * PLAYERS as usize + 3;
        if db.has("pull_taps") && pp < bodies.len() {
            bodies[pp].start_throw(db, "pull_taps", 0.0, None, Vec3::ZERO, None, false, false);
        }
    }
    if m.fakes != d.fakes {
        if let Some(h) = m.holder {
            let kind = m.fake_throw_kind.clone();
            let hp = g(m.pl[h].pos);
            bodies[h].start_fake(db, &kind, FAKE_TIME as f32, g(m.fake_release), g(m.fake_heading), FAKE_STOP as f32, hp);
        }
    }
    d.fakes = m.fakes;
    if m.bites != d.bites {
        if let Some(b) = m.bite_by {
            if m.bitten == "lunge" {
                bodies[b].start_catch(db, 0.25, 0.8, false);
            }
        }
    }
    d.bites = m.bites;
    if m.layouts != d.layouts {
        if let Some(l) = m.layout_by {
            let to = if m.layout_aim_n == m.layouts { g(m.layout_aim) } else { g(m.disc.pos) };
            bodies[l].dive_toward(db, to, LAYOUT_LEAD);
        }
    }
    d.layouts = m.layouts;
    let cl = catch_lead(m);
    let throws = m.stats.get("throws", 0).i();
    let key = throws * 2 + if m.phase == Phase::PULL { 1 } else { 0 };
    if cl >= 0.0 && d.catch_key != key {
        d.catch_key = key;
        if let Some(rc) = m.receiver {
            let rteam = m.pl[rc].team;
            let rpos = m.pl[rc].pos;
            let near = m.nearest_(1 - rteam, rpos, None);
            let easy = m.phase == Phase::PULL || near.is_none() || m.pl[near.unwrap()].pos.distance_to(rpos) as f32 > EASY_ALONE;
            let h = catch_height(m, cl);
            bodies[rc].start_catch(db, cl, h, easy);
        }
    }
    if m.interceptions != d.interceptions {
        if let Some(h) = m.holder {
            bodies[h].start_catch(db, 0.0, m.disc.pos.y, false);
        }
    }
    d.interceptions = m.interceptions;
    if d.air.len() != m.pl.len() {
        d.air = vec![0.0; m.pl.len()];
    }
    for j in 0..m.pl.len().min(bodies.len()) {
        let a = m.pl[j].air;
        if a > d.air[j] + 1e-6 && m.air_by != Some(j) {
            bodies[j].start_catch(db, 0.0, m.disc.pos.y.max(2.0), false);
        }
        d.air[j] = a;
    }
    d.jumps = m.jumps;
    if m.leaps != d.leaps {
        if let Some(a) = m.air_by {
            bodies[a].start_catch(db, m.leap_lead as f32, m.leap_catch_y as f32, false);
        }
    }
    d.leaps = m.leaps;
    for id in 0..m.pl.len().min(bodies.len()) {
        let t = (m.pl[id].team as usize).min(1);
        let pv = player_view(&m.pl[id]);
        let mut look = g(m.disc.pos);
        let is_holder = m.holder == Some(id);
        if is_holder {
            look = pv.pos + Vec3::new(m.dir[t] as f32 * 10.0, 0.0, 0.0);
        }
        let mut inp = Inputs { look, ..Default::default() };
        if m.pl[id].role == "mark" {
            inp.mark_pose = mark_pose(m, t);
            if let Some(h) = m.holder.filter(|&h| h != id && m.pl[h].team != m.pl[id].team) {
                inp.thrower = Some(g(m.pl[h].pos));
                inp.thrower_move = m.phase == Phase::HOLD && (m.faking > 0.0 || m.windup_left > 0.0);
                inp.disc_at = g(m.disc.pos);
            }
        }
        if m.def_model && !is_holder && m.dm.get(id).map_or(false, |d| d.watch.is_some()) {
            let to_d = Vec3::new(look.x - pv.pos.x, 0.0, look.z - pv.pos.z).normalize_or_zero();
            let w = m.dm[id].watch.unwrap();
            let wp = g(m.pl[w].pos);
            let to_w = Vec3::new(wp.x - pv.pos.x, 0.0, wp.z - pv.pos.z).normalize_or_zero();
            if to_d != Vec3::ZERO && to_w != Vec3::ZERO && to_d.dot(to_w) < SIDE_ON_COS {
                let mut side = (to_d + to_w).normalize_or_zero();
                if side == Vec3::ZERO || to_d.dot(to_w) < -0.95 {
                    let cross = to_d.cross(to_w).y;
                    side = Vec3::new(-to_d.z, 0.0, to_d.x) * if cross >= 0.0 { 1.0 } else { -1.0 };
                }
                inp.look = pv.pos + side * 10.0;
            }
        }
        if is_holder && m.phase == Phase::HOLD {
            let pivot = g(m.pivot);
            if pivot.length() > 0.05 {
                inp.look = pv.pos + pivot.normalize() * 10.0;
            }
            inp.step = pivot * PIVOT_STEP;
            inp.crouch = HOLD_CROUCH.max(pivot.length());
        } else if m.planting(Some(id)) {
            inp.crouch = PLANT_CROUCH;
        }
        bodies[id].visible = !pv.benched;
        let looking_phase = matches!(m.phase, Phase::HOLD | Phase::FLIGHT | Phase::PULL | Phase::PICKUP);
        let not_holder = m.holder != Some(id);
        bodies[id].adj.look_target = g(m.disc.pos);
        bodies[id].adj.looking = not_holder && m.knows_up(Some(id)) && looking_phase;
        let gz = g(m.pl[id].gaze);
        if not_holder && gz.length() > 0.1 && looking_phase {
            bodies[id].adj.look_target = pv.pos + gz * 10.0 + Vec3::new(0.0, pv.height - 0.1, 0.0);
            bodies[id].adj.looking = true;
        }
        bodies[id].update(db, &pv, &inp, dt);
        if m.air_by == Some(id) {
            bodies[id].pos.y = Match::leap_lift(m.air_left) as f32;
        } else if m.pl[id].air > 0.0 {
            let fj = (m.pl[id].air / vu_sim::match_::JUMP_AIR).clamp(0.0, 1.0) as f32;
            bodies[id].pos.y = m.pl[id].jump_h as f32 * 4.0 * fj * (1.0 - fj);
        }
    }
}

pub fn recast(m: &Match, d: &mut Drawn) {
    if m.casts == d.casts {
        return;
    }
    d.casts = m.casts;
    d.cast = cast_variants(m);
}

pub fn cast_variants(m: &Match) -> Vec<Option<String>> {
    let mut rng = vu_gd::GdRng::with_seed((m.casts.wrapping_mul(7919).wrapping_add(17)) as u64);
    let mut out = vec![None; m.pl.len()];
    for t in 0..2usize {
        for i in 0..PLAYERS as usize {
            let q = m.teams[t][i];
            if m.pl[q].ethnicity.is_empty() {
                continue;
            }
            out[q] = Some(vu_sim::rosters::variant_for(&m.pl[q].ethnicity, &mut rng));
        }
    }
    out
}

pub fn pickup_dress(m: &Match, t: usize, i: usize) -> Option<(String, Kit)> {
    if !m.pickup || t > 1 || m.squad_on.len() <= t || m.squads.len() <= t {
        return None;
    }
    let on = m.squad_on.at(t as i64).arr();
    if i >= on.len() {
        return None;
    }
    let k = on.at(i as i64).i();
    if k < 0 {
        return None;
    }
    let e = m.squads.at(t as i64).arr().at(k).dict();
    let look = e.at("look").s().to_string();
    let style = e.at("style").i();
    Some((look, pickup_kit(t, style)))
}

fn dress(m: &Match, id: usize, d: &Drawn) -> Option<(String, Kit, i64)> {
    let p = &m.pl[id];
    let t = (p.team as usize).min(1);
    if m.pickup {
        return pickup_dress(m, t, p.idx as usize).map(|(v, k)| (v, k, 0));
    }
    let v = match d.cast.get(id).and_then(|c| c.clone()) {
        Some(c) => c,
        None => roster_variant(t, p.idx as usize, line_on(m, t)).to_string(),
    };
    Some((v, KITS[t], p.number))
}

fn relines(m: &Match, bodies: &mut [AthleteState], db: &ClipDb, d: &Drawn) {
    for id in 0..m.pl.len().min(bodies.len()) {
        let p = &m.pl[id];
        let t = (p.team as usize).min(1);
        let Some((v, kit, number)) = dress(m, id, d) else { continue };
        let h = p.height as f32;
        let b = &bodies[id];
        if b.variant != v || (b.drawn_h - h).abs() > 1e-4 || b.lefty != p.lefty || b.number != number || b.kit.jersey != kit.jersey || b.kit.shorts != kit.shorts {
            let old = &bodies[id];
            let mut a = AthleteState::new(db, &v, t, number, h, p.lefty, id as u32 + 1);
            a.kit = kit;
            a.pos = old.pos;
            a.prev_pos = old.pos;
            a.yaw = old.yaw;
            bodies[id] = a;
        }
    }
}

fn jitter(k: usize, salt: u32, r: f32) -> f32 {
    let mut x = (k as u32 + 1).wrapping_mul(2654435761).wrapping_add(salt.wrapping_mul(40503));
    x ^= x >> 13;
    x = x.wrapping_mul(1274126177);
    x ^= x >> 16;
    ((x & 0xffff) as f32 / 65535.0 * 2.0 - 1.0) * r
}

pub fn bench_spot(t: i64, i: usize) -> Vec3 {
    let seed = t.max(0) as usize * vu_sim::match_::consts::PLAYERS as usize + i;
    let side = crate::stadium::SIDE;
    let x = (if t == 0 { -24.0 } else { 8.0 }) + i as f32 * 2.4 + jitter(seed, 1, 0.4);
    let z = side * (vu_sim::field::HALF_W as f32 + crate::stadium::TEAM_AREA + 0.15 + jitter(seed, 2, 0.75));
    Vec3::new(x, 0.0, z)
}

fn pickup_subs(m: &mut Match, bodies: &mut Vec<AthleteState>, d: &mut Drawn, db: &ClipDb, dt: f32) {
    let n = m.pl.len();
    let key = Some((m.pickup, m.pickup_changes, m.line_on.at(0).i(), m.line_on.at(1).i()));
    if d.subs_key != key || bodies.len() != n + d.subs_n {
        bodies.truncate(n);
        d.subs_key = key;
        d.subs_n = 0;
        let side = crate::stadium::SIDE;
        let mut seed = 0u32;
        for t in 0..2i64 {
            if !m.pickup {
                let numbers = m.bench_numbers(t);
                let on_k = m.line_on.at(t).i();
                for i in 0..numbers.len() {
                    let variant = crate::athlete::roster_variant(t as usize, i, 1 - on_k);
                    let h = vu_sim::match_::consts::MATCH_HEIGHTS[1 - t as usize][i % 7] as f32;
                    let mut a = AthleteState::new(db, variant, t as usize, numbers.at(i as i64).i(), h, false, 700 + seed);
                    a.kit = crate::athlete::KITS[t as usize].clone();
                    a.pos = bench_spot(t, i);
                    a.prev_pos = a.pos;
                    a.yaw = if side < 0.0 { 0.0 } else { std::f32::consts::PI };
                    bodies.push(a);
                    d.subs_n += 1;
                    seed += 1;
                }
                continue;
            }
            let bench = m.pickup_bench(t);
            for j in 0..bench.len() {
                let e = bench.at(j as i64).dict();
                let look = e.at("look").s().to_string();
                let (style, height, lefty) = (e.at("style").i(), e.at("height").f() as f32, e.at("lefty").b());
                let mut a = AthleteState::new(db, &look, t as usize, 0, height, lefty, 700 + seed);
                a.kit = pickup_kit(t as usize, style);
                let x = (if t == 0 { -16.0 } else { 9.0 }) + j as f32 * 1.6 + jitter(seed as usize, 1, 0.3);
                let z = side * (vu_sim::field::HALF_W as f32 + 3.2 + jitter(seed as usize, 2, 0.4));
                a.pos = Vec3::new(x, 0.0, z);
                a.prev_pos = a.pos;
                a.yaw = (if side < 0.0 { 0.0 } else { std::f32::consts::PI }) + jitter(seed as usize, 3, 0.4);
                bodies.push(a);
                d.subs_n += 1;
                seed += 1;
            }
        }
    }
    let look = g(m.disc.pos);
    for a in bodies[n..].iter_mut() {
        let pv = PlayerView { pos: a.pos, height: a.drawn_h, lefty: a.lefty, ..Default::default() };
        let yaw = a.yaw;
        a.visible = true;
        a.update(db, &pv, &Inputs { look, ..Default::default() }, dt);
        a.yaw = yaw;
    }
}

