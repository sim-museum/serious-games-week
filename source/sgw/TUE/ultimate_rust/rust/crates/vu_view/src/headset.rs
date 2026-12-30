// SPDX-License-Identifier: MPL-2.0

use crate::camera::{CameraRig, Pose};
use crate::input::Human;
use crate::settings::Settings;
use crate::sim::Sim;
use bevy::camera::visibility::VisibilitySystems;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use vu_sim::match_::{Match, Phase};

pub const PITCH_UP: f32 = 60.0 * PI / 180.0;
pub const PITCH_DOWN: f32 = -70.0 * PI / 180.0;
pub const TRACK_YAW: f32 = 180.0;
pub const GAINS: [f32; 7] = [1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0];
pub const GAIN: f32 = 2.5;
pub const KNEE: f32 = 10.0;
pub const HEAD_LIMIT: f32 = 90.0 * PI / 180.0;
pub const EYE_ABOVE_BONE: f32 = 0.06;
pub const PITCH_SHARE: f32 = 1.0 / 3.0;
pub const YAW_RATE: f32 = crate::tracker::HEAD_RATE;
pub const PITCH_RATE: f32 = 1.6;
pub const DEAD: f32 = 0.15;
pub const REST_PITCH: f32 = -6.0 * PI / 180.0;
pub const EYE_FWD: f32 = 0.15;
pub const FOV: f32 = 65.0;
pub const AIM_HEIGHT: f32 = 1.2;
pub const TIE: f32 = 1.0 * PI / 180.0;
pub const ACK_ANGLE: f32 = 5.0 * PI / 180.0;
pub const ACK_DWELL: f32 = 0.3;
pub const ACK_EASE: f32 = 0.25;
pub const ACK_CUT_GAP: f64 = 4.0;
pub const ACK_STILL: f64 = 1.0;

pub const OVERLAYS: [&str; 12] = [
    "target ring", "receiver cone", "breakaway catch ring", "open/covered receiver rings", "ring under each player",
    "open-cut arrows", "throw practice glass walls", "stall-count ring", "pickup end-zone chalk", "flight ribbon",
    "flight landing ring", "throw-bundle bands",
];

pub const FREE_KEEP: [&str; 3] = ["target ring", "flight ribbon", "flight landing ring"];

#[derive(Component, Clone, Copy, Debug)]
pub struct Overlay(pub &'static str);

static ON: AtomicBool = AtomicBool::new(false);
#[cfg(not(test))]
static REPLAYING: AtomicBool = AtomicBool::new(false);
#[cfg(test)]
thread_local! { static REPLAYING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }

pub fn set_replaying(v: bool) {
    #[cfg(not(test))]
    REPLAYING.store(v, Ordering::Relaxed);
    #[cfg(test)]
    REPLAYING.with(|r| r.set(v));
}

pub fn replaying() -> bool {
    #[cfg(not(test))]
    return REPLAYING.load(Ordering::Relaxed);
    #[cfg(test)]
    REPLAYING.with(|r| r.get())
}
static TRACKER_FOUND: AtomicBool = AtomicBool::new(false);

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

pub fn tracker_found() -> bool {
    TRACKER_FOUND.load(Ordering::Relaxed)
}

pub fn wanted(s: &Settings) -> bool {
    s.headset
}

static WHO: AtomicUsize = AtomicUsize::new(usize::MAX);

static MINE: AtomicUsize = AtomicUsize::new(usize::MAX);

pub fn mine() -> Option<usize> {
    let w = MINE.load(Ordering::Relaxed);
    (w != usize::MAX).then_some(w)
}

pub fn who() -> Option<usize> {
    let w = WHO.load(Ordering::Relaxed);
    (w != usize::MAX).then_some(w)
}

pub fn view_player(m: &mut Match, h: &Human) -> Option<usize> {
    if !crate::netplay::not_joiner() {
        return joiner_eyes(m);
    }
    if m.multi() {
        let seat = (0..h.pick.humans.len()).find(|&i| h.pick.gp_index(i) == Some(0)).map(|i| h.pick.humans[i].seat).filter(|&s| s >= 0);
        if let Some(s) = seat.filter(|&s| s < m.seats.len() as i64) {
            if let Some(p) = m.seat_player(s) {
                return Some(p);
            }
            let t = m.seats.at(s).dict().at("team").i();
            return CameraRig::head_player(m, t);
        }
    }
    eyes_of(m)
}

pub fn joiner_eyes(m: &mut Match) -> Option<usize> {
    let t = m.human_team;
    if !(0..=1).contains(&t) || m.teams.len() < 2 {
        return None;
    }
    let own = m.teams[t as usize].get(m.own_slot.clamp(0, 6) as usize).copied().filter(|&p| p < m.pl.len() && !m.pl[p].benched);
    own.or_else(|| CameraRig::head_player(m, t))
}

pub fn cycle_view(mode: usize, first_person: bool, modes: &[&str]) -> (usize, bool) {
    use crate::camera::CAMERAS;
    let at = |name: &str| CAMERAS.iter().position(|c| *c == name).unwrap_or(0);
    if first_person {
        return (at(modes[0]), false);
    }
    match modes.iter().position(|c| *c == CAMERAS[mode.min(CAMERAS.len() - 1)]) {
        Some(i) if i + 1 == modes.len() => (mode, true),
        Some(i) => (at(modes[i + 1]), false),
        None => (at(modes[0]), false),
    }
}

pub fn view_words(mode: &str, first_person: bool, kind: iq_pad::InputKind) -> String {
    let next = iq_pad::hints::hint(&crate::ui::menu::VIEW, kind);
    if first_person {
        let look = iq_pad::hints::pick(kind, "the mouse", "the right stick");
        return format!("View: your own eyes (first person; {look} looks round). {next}: the next view");
    }
    let w = match mode {
        "end" => "the whole field, from behind your end",
        "upfield" => "up the field, behind the play",
        "thrower" => "behind the thrower",
        "turn" => "over your shoulder (turn your head)",
        "head" => "over your player's head",
        "player" => "following your player",
        "above" => "from above",
        "field" | "tower" => "the whole field, from high up",
        "sideline" => "from the sideline",
        "behind" => "behind the disc",
        _ => "the game's camera",
    };
    format!("View: {w}. {next}: the next view")
}

pub fn wants_tracker(s: &Settings) -> bool {
    s.headset && crate::tracker::source(s) != crate::tracker::Source::Off
}

pub fn look_text(look: &str, found: bool) -> String {
    match (look, found) {
        ("tracker", true) => "head tracker (Home recentres)".into(),
        ("tracker", false) => "head tracker: none found (the right stick turns your head)".into(),
        _ => "right stick (the left stick runs; with the disc it aims)".into(),
    }
}

fn wrap(a: f32) -> f32 {
    if a > -PI && a <= PI {
        return a;
    }
    let mut a = (a + PI).rem_euclid(2.0 * PI) - PI;
    if a <= -PI {
        a += 2.0 * PI;
    }
    a
}

fn dead(v: f32) -> f32 {
    if v.abs() <= DEAD { 0.0 } else { v.signum() * (v.abs() - DEAD) / (1.0 - DEAD) }
}

pub fn stick_step(yaw: f32, pitch: f32, x: f32, y: f32, dt: f32) -> (f32, f32) {
    let yaw = wrap(yaw + dead(x) * YAW_RATE * dt);
    let pitch = (pitch - dead(y) * PITCH_RATE * dt).clamp(PITCH_DOWN, PITCH_UP);
    (yaw, pitch)
}

pub fn tracker_curve(deg: f32, gain: f32) -> f32 {
    let g = gain.max(1.0);
    let a = deg.abs();
    let out = if a <= KNEE { a + (g - 1.0) * a * a / (2.0 * KNEE) } else { g * a - (g - 1.0) * KNEE / 2.0 };
    out.copysign(deg)
}

pub fn pitch_gain(gain: f32) -> f32 {
    1.0 + (gain.max(1.0) - 1.0) * PITCH_SHARE
}

pub fn tracker_view(base_yaw: f32, track_yaw: f32, track_pitch: f32, gain: f32) -> (f32, f32) {
    let yaw = wrap(base_yaw + tracker_curve(track_yaw, gain).clamp(-TRACK_YAW, TRACK_YAW).to_radians());
    let pitch = tracker_curve(track_pitch, pitch_gain(gain)).to_radians().clamp(PITCH_DOWN, PITCH_UP);
    (yaw, pitch)
}

pub const LOCK_REACH: f32 = 4.5;
pub const LOCK_RATE: f32 = 12.0;

pub fn tunnel_lock(thrown_to_her: bool, flat_dist: f32) -> bool {
    thrown_to_her && flat_dist <= LOCK_REACH
}

pub fn limit_yaw(yaw: f32, body: f32, limit: f32) -> f32 {
    let d = wrap(yaw - body).clamp(-limit, limit);
    wrap(body + d)
}

pub fn body_field_yaw(athlete_yaw: f32) -> f32 {
    wrap(PI / 2.0 - athlete_yaw)
}

pub fn eye_from_bone(head: Vec3, feet: [Vec3; 2], facing: Vec3) -> (Vec3, f32) {
    let mid = (feet[0] + feet[1]) * 0.5;
    let up = head - mid;
    let fwd = Vec3::new(facing.x, 0.0, facing.z).normalize_or_zero();
    let lean = up.dot(fwd).atan2(up.y.max(0.05));
    (head + Vec3::Y * EYE_ABOVE_BONE, lean)
}

pub const LEAN_KNEE: f32 = 0.5;

pub fn dive_tip(lean: f32) -> f32 {
    (lean - LEAN_KNEE).max(0.0)
}

pub fn gain_text(gain: f32) -> String {
    let n = GAINS.iter().position(|g| (g - gain).abs() < 1e-3).unwrap_or(3);
    format!(
        "{gain:.1}x  {}{}  (a 70 degree head turn looks {:.0} degrees round; Home recentres; on top of the tracker program's own sensitivity)",
        "■".repeat(n + 1), "□".repeat(GAINS.len() - n - 1), tracker_curve(70.0, gain).min(TRACK_YAW)
    )
}

pub fn next_gain(gain: f32) -> f32 {
    GAINS.iter().copied().find(|g| *g > gain + 1e-3).unwrap_or(GAINS[0])
}

pub fn lean_and_tilt(pos: Vec3, rot: Quat, p: &crate::tracker::Pose6) -> (Vec3, Quat) {
    let lean = rot * Vec3::new(p.x as f32, p.y as f32, -p.z as f32) / 100.0;
    (pos + lean, rot * Quat::from_rotation_z(-(p.roll as f32).to_radians()))
}

pub fn view_dir(yaw: f32, pitch: f32) -> Vec3 {
    Vec3::new(yaw.cos() * pitch.cos(), pitch.sin(), yaw.sin() * pitch.cos())
}

pub fn eye_pose(eye: Vec3, yaw: f32, pitch: f32) -> Pose {
    let pos = eye + Vec3::new(yaw.cos(), 0.0, yaw.sin()) * EYE_FWD;
    Pose { pos, target: pos + view_dir(yaw, pitch), fov: FOV }
}

pub fn look_at(eye: Vec3, at: Vec3) -> (f32, f32) {
    let d = at - eye;
    (d.z.atan2(d.x), d.y.atan2(Vec2::new(d.x, d.z).length()))
}

pub fn pick_in_view(eye: Vec3, dir: Vec3, spots: &[Vec3]) -> Option<usize> {
    let d = dir.normalize_or_zero();
    let mut best: Option<(usize, f32, f32)> = None;
    for (i, &s) in spots.iter().enumerate() {
        let off = s - eye;
        let dist = off.length();
        if dist < 0.3 {
            continue;
        }
        let ang = d.dot(off / dist).clamp(-1.0, 1.0).acos();
        let better = match best {
            None => true,
            Some((_, a, r)) => ang < a - TIE || (ang <= a + TIE && dist < r),
        };
        if better {
            best = Some((i, ang, dist));
        }
    }
    best.map(|b| b.0)
}

pub fn eyes_of(m: &mut Match) -> Option<usize> {
    let t = m.human_team;
    if t < 0 {
        return None;
    }
    m.own_of(t).or_else(|| CameraRig::head_player(m, t))
}

pub fn gazed_mate(m: &Match, holder: usize, eye: Vec3, dir: Vec3) -> Option<usize> {
    let t = m.pl[holder].team.clamp(0, 1) as usize;
    let mates: Vec<usize> = m.teams[t].iter().copied().filter(|&q| q != holder && !m.pl[q].benched).collect();
    let spots: Vec<Vec3> = mates.iter().map(|&q| crate::sim::gd(m.pl[q].pos) + Vec3::Y * AIM_HEIGHT).collect();
    let i = pick_in_view(eye, dir, &spots)?;
    let ang = dir.normalize_or_zero().dot((spots[i] - eye).normalize_or_zero()).clamp(-1.0, 1.0).acos();
    (ang <= ACK_ANGLE).then_some(mates[i])
}

#[derive(Resource, Default, Debug)]
pub struct Ack {
    pub at: Option<usize>,
    pub dwell: f32,
    pub w: Vec<f32>,
    pub cut_at: HashMap<usize, f64>,
}

impl Ack {
    pub fn step(&mut self, m: &mut Match, holder: Option<usize>, eye: Vec3, dir: Vec3, dt: f32, may_cut: bool) -> Option<usize> {
        self.w.resize(m.pl.len(), 0.0);
        let on = holder.and_then(|h| gazed_mate(m, h, eye, dir));
        if on != self.at {
            self.at = on;
            self.dwell = 0.0;
        } else if on.is_some() {
            self.dwell += dt;
        }
        let acked = self.at.filter(|_| self.dwell >= ACK_DWELL);
        let step = dt / ACK_EASE;
        for (q, w) in self.w.iter_mut().enumerate() {
            let goal = if Some(q) == acked { 1.0 } else { 0.0 };
            *w += (goal - *w).clamp(-step, step);
        }
        let q = acked.filter(|_| may_cut)?;
        let v = m.pl[q].vel;
        let still = ((v.x * v.x + v.z * v.z) as f64).sqrt() < ACK_STILL;
        let due = self.cut_at.get(&q).is_none_or(|&t| m.clock - t >= ACK_CUT_GAP || m.clock < t);
        if still && due && !m.is_cutting(Some(q)) && m.call_cut(Some(q)) {
            self.cut_at.insert(q, m.clock);
            return Some(q);
        }
        None
    }
}

pub fn ack_target(base: Vec3, looking: bool, eye: Vec3, w: f32) -> Vec3 {
    if looking { base.lerp(eye, w.clamp(0.0, 1.0)) } else { eye }
}

pub fn ack_heads(ack: Res<Ack>, hs: Res<Headset>, mut q: Query<(&crate::bodies::Body, &mut crate::bodies::AthletePose)>) {
    if ack.w.iter().all(|w| *w <= 0.0) {
        return;
    }
    for (b, mut pose) in &mut q {
        let w = ack.w.get(b.0).copied().unwrap_or(0.0);
        if w > 0.0 {
            pose.adj.look_target = ack_target(pose.adj.look_target, pose.adj.looking, hs.eye, w);
            pose.adj.looking = true;
        }
    }
}

#[derive(Resource)]
pub struct Headset {
    pub on: bool,
    pub yaw: f32,
    pub pitch: f32,
    pub who: Option<usize>,
    seen_phase: i64,
    pub eye: Vec3,
    pub dir: Vec3,
}

impl Default for Headset {
    fn default() -> Self {
        Headset { on: false, yaw: 0.0, pitch: REST_PITCH, who: None, seen_phase: -1, eye: Vec3::ZERO, dir: Vec3::X }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn drive_headset(
    mut hs: ResMut<Headset>,
    human: Option<ResMut<Human>>,
    mut sim: NonSendMut<Sim>,
    rd: Option<Res<crate::tracker::TrackerReader>>,
    mouse: Option<Res<AccumulatedMouseMotion>>,
    time: Res<Time>,
    clocks: (Res<Time<Real>>, Res<Time<Virtual>>),
    mut ack: ResMut<Ack>,
    mut cam: Query<(&mut Transform, &mut Projection), With<crate::MainCam>>,
    bodies: Query<(&crate::bodies::Body, &crate::bodies::AthletePose, &crate::skel::BoneRig)>,
    mut logged: Local<bool>,
    mut eye_y: Local<Option<f32>>,
) {
    let Some(mut h) = human else { return };
    let live = !replaying() && !h.pick.on;
    if live {
        MINE.store(view_player(&mut sim.m, &h).unwrap_or(usize::MAX), Ordering::Relaxed);
    }
    let eyes = if wanted(&h.s) && live { mine() } else { None };
    let on = eyes.is_some();
    hs.on = on;
    ON.store(on, Ordering::Relaxed);
    WHO.store(eyes.unwrap_or(usize::MAX), Ordering::Relaxed);
    let paused = clocks.1.is_paused();
    let real_dt = if paused { clocks.0.delta_secs() } else { time.delta_secs() }.min(0.1);
    let may_cut = !paused && crate::netplay::not_joiner();
    let Some(p) = eyes else {
        TRACKER_FOUND.store(false, Ordering::Relaxed);
        hs.who = None;
        h.pad.look = None;
        ack.step(&mut sim.m, None, Vec3::ZERO, Vec3::X, real_dt, false);
        return;
    };
    let m = &mut sim.m;
    let t = m.pl[p].team.clamp(0, 1) as usize;
    let attack = if m.dir[t] > 0 { 0.0 } else { PI };
    if hs.who.is_none() || (m.phase == Phase::LINE_UP && hs.seen_phase != Phase::LINE_UP) {
        hs.yaw = attack;
        hs.pitch = REST_PITCH;
    }
    hs.seen_phase = m.phase;
    hs.who = Some(p);
    let dt = time.delta_secs();
    let (sx, sy) = h.look_stick;
    (hs.yaw, hs.pitch) = stick_step(hs.yaw, hs.pitch, sx, sy, dt);
    if let Some(mm) = mouse {
        if h.keyboard && !h.menu_up && mm.delta != Vec2::ZERO {
            hs.yaw = wrap(hs.yaw + mm.delta.x * crate::tracker::MOUSE_YAW);
            hs.pitch = (hs.pitch - mm.delta.y * crate::tracker::MOUSE_YAW).clamp(PITCH_DOWN, PITCH_UP);
        }
    }
    let body = bodies.iter().find(|(b, _, r)| b.0 == p && r.placed).map(|(_, pose, rig)| (pose.yaw, rig.head_pos, rig.feet));
    let body_yaw = body.map(|(y, _, _)| body_field_yaw(y));
    if let Some(by) = body_yaw {
        if vu_sim::fixes::head_turn_limit() {
            hs.yaw = limit_yaw(hs.yaw, by, HEAD_LIMIT);
        }
    }
    let (eye, lean) = match body {
        Some((y, head, feet)) if vu_sim::fixes::eye_follows_body() => {
            let (e, lean) = eye_from_bone(head, feet, Vec3::new(y.sin(), 0.0, y.cos()));
            let k = 1.0 - (-30.0 * real_dt).exp();
            let ey = eye_y.map_or(e.y, |old| old + (e.y - old) * k);
            *eye_y = Some(ey);
            (Vec3::new(e.x, ey, e.z), lean)
        }
        _ => {
            *eye_y = None;
            (CameraRig::eye(m, p), 0.0)
        }
    };
    if let Some(q) = std::env::var("VU_HEADSET_AT").ok().and_then(|v| v.parse::<usize>().ok()).filter(|&q| q < m.pl.len()) {
        (hs.yaw, hs.pitch) = look_at(eye, crate::sim::gd(m.pl[q].pos) + Vec3::Y * AIM_HEIGHT);
    } else if let Some(deg) = std::env::var("VU_HEADSET_TURN").ok().and_then(|v| v.parse::<f32>().ok()) {
        hs.yaw = wrap(attack + deg.to_radians());
    }
    let head = if wants_tracker(&h.s) { rd.as_ref().and_then(|r| r.head) } else { None };
    TRACKER_FOUND.store(head.is_some(), Ordering::Relaxed);
    let (mut yaw, mut pitch) = match head {
        Some(p) => tracker_view(hs.yaw, p.yaw as f32, p.pitch as f32, h.s.head_gain),
        None => (hs.yaw, hs.pitch),
    };
    if let Some(by) = body_yaw {
        if vu_sim::fixes::head_turn_limit() {
            yaw = limit_yaw(yaw, by, HEAD_LIMIT);
        }
        pitch = (pitch - dive_tip(lean) * wrap(yaw - by).cos().max(0.0)).clamp(PITCH_DOWN, PITCH_UP);
    }
    let disc_at = crate::sim::gd(m.disc.pos);
    let flat = Vec2::new(disc_at.x - eye.x, disc_at.z - eye.z).length();
    if vu_sim::fixes::own_player_stays() && tunnel_lock(m.phase == Phase::FLIGHT && !m.is_pull && m.receiver == Some(p), flat) {
        let (ty, tp) = look_at(eye, disc_at);
        let k = 1.0 - (-LOCK_RATE * real_dt).exp();
        let (y0, p0) = (yaw, pitch);
        yaw = wrap(yaw + wrap(ty - yaw) * k);
        pitch = (pitch + (tp - pitch) * k).clamp(PITCH_DOWN, PITCH_UP);
        hs.yaw = wrap(hs.yaw + wrap(yaw - y0));
        hs.pitch = (hs.pitch + (pitch - p0)).clamp(PITCH_DOWN, PITCH_UP);
    }
    let pose = eye_pose(eye, yaw, pitch);
    hs.eye = pose.pos;
    hs.dir = (pose.target - pose.pos).normalize_or_zero();
    h.pad.look = Some((hs.eye, hs.dir));
    let holds = (m.phase == Phase::HOLD && m.holder == Some(p)).then_some(p);
    ack.step(m, holds, hs.eye, hs.dir, real_dt, may_cut);
    if let Ok((mut tf, mut proj)) = cam.single_mut() {
        *tf = pose.transform();
        if let Some(p) = head {
            (tf.translation, tf.rotation) = lean_and_tilt(tf.translation, tf.rotation, &p);
        }
        if let Projection::Perspective(pp) = &mut *proj {
            pp.fov = pose.fov.to_radians();
        }
    }
    if std::env::var("VU_HEADSET_LOG").is_ok_and(|v| v == "all") {
        eprintln!("vu_view: headset frame eyes player {p} eye y {:.3} yaw {:.1} pitch {:.1} lean {:.2} air {:.2} dive {}", hs.eye.y, yaw.to_degrees(), pitch.to_degrees(), lean, sim.m.pl[p].air, sim.m.dive_by == Some(p));
    }
    if std::env::var("VU_HEADSET_LOG").is_ok() && !*logged && sim.ticks > 0 {
        *logged = true;
        let m = &mut sim.m;
        let mut g = h.pad.clone();
        let holds = m.holder == Some(p) && m.phase == Phase::HOLD;
        if holds {
            if !g.aiming || g.holder_seen != m.holder {
                g.reset_aim(m);
            }
            g.look_lock(m, hs.eye, hs.dir);
        }
        eprintln!(
            "vu_view: headset eyes #{} (player {p}) at ({:.2}, {:.2}, {:.2}) yaw {:.1} pitch {:.1}; holds {holds}; view-centre lock {:?}{}",
            m.pl[p].number, hs.eye.x, hs.eye.y, hs.eye.z, yaw.to_degrees(), pitch.to_degrees(),
            g.snapped.map(|q| format!("player {q} #{}", m.pl[q].number)),
            if g.snapped.is_some() { format!(" aim ({:.2}, {:.2})", g.aim.x, g.aim.z) } else { String::new() }
        );
    }
}

#[allow(clippy::type_complexity)]
pub fn hide_overlays(
    hs: Res<Headset>,
    human: Option<Res<crate::input::Human>>,
    mut q: Query<(Entity, &mut Visibility, Option<&crate::bodies::Body>, Option<&Overlay>), Or<(With<Overlay>, With<crate::bodies::Body>)>>,
    mut held: Local<HashMap<Entity, Visibility>>,
) {
    let free = human.as_deref().is_some_and(|h| h.pad.free_aim) || crate::netplay::joiner_aim_free();
    if hs.on {
        for (e, mut v, body, ov) in &mut q {
            if body.is_some_and(|b| Some(b.0) != hs.who) {
                continue;
            }
            if free && ov.is_some_and(|o| FREE_KEEP.contains(&o.0)) {
                if let Some(prev) = held.remove(&e) {
                    if *v == Visibility::Hidden {
                        *v = prev;
                    }
                }
                continue;
            }
            if *v != Visibility::Hidden {
                held.insert(e, *v);
                *v = Visibility::Hidden;
            }
        }
    } else if !held.is_empty() {
        for (e, prev) in held.drain() {
            if let Ok((_, mut v, _, _)) = q.get_mut(e) {
                if *v == Visibility::Hidden {
                    *v = prev;
                }
            }
        }
    }
}

pub struct HeadsetPlugin;

impl Plugin for HeadsetPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Headset>()
            .init_resource::<Ack>()
            .add_systems(Update, drive_headset.after(crate::camera::drive_camera))
            .add_systems(PostUpdate, hide_overlays.before(VisibilitySystems::VisibilityPropagate))
            .add_systems(PostUpdate, ack_heads.before(crate::bodies::BoneAdjust));
    }
}

