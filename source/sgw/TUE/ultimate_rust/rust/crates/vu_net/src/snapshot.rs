// SPDX-License-Identifier: MPL-2.0

use crate::wire::{R, W};

pub const PLAYERS: usize = 14;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct PlayerSnap {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub role: String,
    pub zone_role: String,
    pub cheer: String,
    pub cheer_n: i8,
    pub cheer_face: [f32; 3],
    pub plant: i8,
    pub drive: i8,
    pub plant_way: [f32; 3],
    pub lift: f32,
    pub burst: f32,
    pub air: f32,
    pub jump_h: f32,
    pub benched: bool,
    pub gaze: [f32; 3],
    pub knew: bool,
    pub number: u8,
    pub nerves: f32,
    pub slump_left: f32,
    pub planting: bool,
    pub crouch: f32,
    pub mark: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Snapshot {
    pub tick: u32,
    pub clock: f64,
    pub phase: i8,
    pub phase_time: f64,
    pub offence: i8,
    pub score: [i16; 2],
    pub human_team: i8,
    pub human_team2: i8,
    pub human: Option<usize>,
    pub own: [Option<usize>; 2],
    pub holder: Option<usize>,
    pub thrower: Option<usize>,
    pub receiver: Option<usize>,
    pub cutter_seat: Option<usize>,
    pub own_slot: i8,
    pub point_pull: i8,
    pub pivot: [f32; 3],
    pub wind: [f32; 3],
    pub disc_pos: [f32; 3],
    pub disc_vel: [f32; 3],
    pub disc_normal: [f32; 3],
    pub disc_time: f32,
    pub windups: i32,
    pub fakes: i32,
    pub bites: i32,
    pub layouts: i32,
    pub interceptions: i32,
    pub jumps: i32,
    pub leaps: i32,
    pub throws: i32,
    pub pulls: i32,
    pub windup_by: Option<usize>,
    pub windup_kind: String,
    pub windup_left: f32,
    pub fake_throw_kind: String,
    pub fake_release: [f32; 3],
    pub fake_heading: [f32; 3],
    pub bite_by: Option<usize>,
    pub bitten: String,
    pub layout_by: Option<usize>,
    pub layout_aim: [f32; 3],
    pub layout_aim_n: i32,
    pub jump_by: Option<usize>,
    pub air_by: Option<usize>,
    pub air_left: f32,
    pub leap_lead: f32,
    pub leap_catch_y: f32,
    pub pending: bool,
    pub pend_huck: bool,
    pub pend_power: bool,
    pub pend_bounce: f32,
    pub pend_arrival: [f32; 3],
    pub pend_pos: [f32; 3],
    pub pend_vel: [f32; 3],
    pub is_pull: bool,
    pub pull_aiming: bool,
    pub pull_kind: String,
    pub pull_spot: [f32; 3],
    pub pull_target: Option<[f32; 3]>,
    pub huddle_open: bool,
    pub huddle_in: [bool; 2],
    pub calls_made: i32,
    pub call_caller: i8,
    pub half_done: bool,
    pub stakes: f32,
    pub line_on: [i8; 2],
    pub mark_pose: [i8; 2],
    pub players: Vec<PlayerSnap>,
    pub arrows: Vec<(u8, f32, f32)>,
    pub feet: Vec<(u8, [u8; 3])>,
    pub aim: Option<[f32; 3]>,
    pub aim_path: Vec<[f32; 3]>,
    pub aim_free: bool,
    pub aim_limit: bool,
    pub aim_size: f32,
    pub calls: Option<[[String; 5]; 2]>,
    pub breaths_done: u8,
    pub breath_time: f32,
    pub practice: String,
    pub pr_hits: i32,
    pub stop_what: String,
    pub stop_next: String,
    pub stop_at: f64,
}

pub const AIM_PATH_MAX: usize = 32;

fn cm(v: f32) -> u16 {
    (v * 100.0).round().clamp(i16::MIN as f32, i16::MAX as f32) as i16 as u16
}

fn uv(w: &mut W, v: [f32; 3]) {
    for c in v {
        w.i8((c * 100.0).round().clamp(-127.0, 127.0) as i8);
    }
}
fn ruv(r: &mut R) -> Option<[f32; 3]> {
    Some([r.i8()? as f32 / 100.0, r.i8()? as f32 / 100.0, r.i8()? as f32 / 100.0])
}
fn q(v: f32) -> u8 {
    (v * 100.0).round().clamp(0.0, 255.0) as u8
}

impl PlayerSnap {
    fn write(&self, w: &mut W) {
        let has_cheer = !self.cheer.is_empty();
        let has_way = self.plant != 0 || self.drive != 0;
        let has_gaze = self.gaze != [0.0; 3];
        let has_air = self.lift != 0.0 || self.air != 0.0 || self.burst != 0.0 || self.jump_h != 0.0;
        let has_crouch = q(self.crouch) != 0;
        let mut f = 0u8;
        let more = (self.mark.is_some() as u8) | ((has_crouch as u8) << 1);
        for (i, b) in [self.benched, self.knew, self.planting, has_cheer, has_way, has_gaze, has_air, more != 0].into_iter().enumerate() {
            f |= (b as u8) << i;
        }
        w.u8(f).v3(self.pos).v3(self.vel).str(&self.role).str(&self.zone_role).u8(self.number).u8(q(self.nerves)).u8(q(self.slump_left));
        if has_cheer {
            w.str(&self.cheer).i8(self.cheer_n);
            uv(w, self.cheer_face);
        }
        if has_way {
            w.i8(self.plant).i8(self.drive);
            uv(w, self.plant_way);
        }
        if has_gaze {
            uv(w, self.gaze);
        }
        if has_air {
            w.f32(self.lift).f32(self.air).f32(self.burst).f32(self.jump_h);
        }
        if more != 0 {
            w.u8(more);
            if let Some(k) = self.mark {
                w.u8(k);
            }
            if has_crouch {
                w.u8(q(self.crouch));
            }
        }
    }

    fn read(r: &mut R) -> Option<PlayerSnap> {
        let f = r.u8()?;
        let bit = |i: u8| f & (1 << i) != 0;
        let mut p = PlayerSnap { benched: bit(0), knew: bit(1), planting: bit(2), ..Default::default() };
        p.pos = r.v3()?;
        p.vel = r.v3()?;
        p.role = r.str()?;
        p.zone_role = r.str()?;
        p.number = r.u8()?;
        p.nerves = r.u8()? as f32 / 100.0;
        p.slump_left = r.u8()? as f32 / 100.0;
        p.cheer_face = [f32::INFINITY; 3];
        if bit(3) {
            p.cheer = r.str()?;
            p.cheer_n = r.i8()?;
            p.cheer_face = ruv(r)?;
        }
        if bit(4) {
            p.plant = r.i8()?;
            p.drive = r.i8()?;
            p.plant_way = ruv(r)?;
        }
        if bit(5) {
            p.gaze = ruv(r)?;
        }
        if bit(6) {
            p.lift = r.f32()?;
            p.air = r.f32()?;
            p.burst = r.f32()?;
            p.jump_h = r.f32()?;
        }
        if bit(7) {
            let more = r.u8()?;
            if more & 1 != 0 {
                p.mark = Some(r.u8()?);
            }
            if more & 2 != 0 {
                p.crouch = r.u8()? as f32 / 100.0;
            }
        }
        Some(p)
    }
}

impl Snapshot {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = W::new();
        w.u32(self.tick).f64(self.clock).i8(self.phase).f64(self.phase_time).i8(self.offence);
        w.u16(self.score[0] as u16).u16(self.score[1] as u16).i8(self.human_team).i8(self.human_team2);
        w.opt(self.human).opt(self.own[0]).opt(self.own[1]).opt(self.holder).opt(self.thrower).opt(self.receiver).opt(self.cutter_seat);
        w.i8(self.own_slot).i8(self.point_pull).v3(self.pivot).v3(self.wind);
        w.v3(self.disc_pos).v3(self.disc_vel).v3(self.disc_normal).f32(self.disc_time);
        for c in [self.windups, self.fakes, self.bites, self.layouts, self.interceptions, self.jumps, self.leaps, self.throws, self.pulls] {
            w.i32(c);
        }
        w.opt(self.windup_by).str(&self.windup_kind).f32(self.windup_left).str(&self.fake_throw_kind).v3(self.fake_release).v3(self.fake_heading);
        w.opt(self.bite_by).str(&self.bitten).opt(self.layout_by).v3(self.layout_aim).i32(self.layout_aim_n).opt(self.jump_by).opt(self.air_by);
        w.f32(self.air_left).f32(self.leap_lead).f32(self.leap_catch_y);
        let mut flags = 0u16;
        for (i, b) in [self.pending, self.pend_huck, self.pend_power, self.is_pull, self.pull_aiming, self.pull_target.is_some(), self.huddle_open, self.half_done, self.huddle_in[0], self.huddle_in[1]].into_iter().enumerate() {
            flags |= (b as u16) << i;
        }
        flags |= ((!self.arrows.is_empty()) as u16) << 10;
        flags |= ((!self.feet.is_empty()) as u16) << 11;
        flags |= (self.aim.is_some() as u16) << 12;
        flags |= ((!self.aim_path.is_empty()) as u16) << 13;
        flags |= (self.aim_free as u16) << 14;
        flags |= (self.calls.is_some() as u16) << 15;
        w.u16(flags);
        if self.pending {
            w.f32(self.pend_bounce).v3(self.pend_arrival).v3(self.pend_pos).v3(self.pend_vel);
        }
        w.str(&self.pull_kind).v3(self.pull_spot);
        if let Some(t) = self.pull_target {
            w.v3(t);
        }
        w.i32(self.calls_made).i8(self.call_caller).f32(self.stakes).i8(self.line_on[0]).i8(self.line_on[1]).i8(self.mark_pose[0]).i8(self.mark_pose[1]);
        w.u8(self.players.len() as u8);
        for p in &self.players {
            p.write(&mut w);
        }
        if !self.arrows.is_empty() {
            w.u8(self.arrows.len().min(64) as u8);
            for &(id, x, z) in self.arrows.iter().take(64) {
                w.u8(id).u16((x * 100.0).round() as i16 as u16).u16((z * 100.0).round() as i16 as u16);
            }
        }
        if !self.feet.is_empty() {
            w.u8(self.feet.len().min(32) as u8);
            for &(id, c) in self.feet.iter().take(32) {
                w.u8(id).u8(c[0]).u8(c[1]).u8(c[2]);
            }
        }
        if let Some(a) = self.aim {
            w.v3(a);
        }
        if !self.aim_path.is_empty() {
            w.u8(self.aim_path.len().min(AIM_PATH_MAX) as u8);
            for p in self.aim_path.iter().take(AIM_PATH_MAX) {
                w.u16(cm(p[0])).u16(cm(p[1])).u16(cm(p[2]));
            }
        }
        if let Some(c) = &self.calls {
            for t in c {
                for v in t {
                    w.str(v);
                }
            }
            w.u8(self.breaths_done).f32(self.breath_time);
        }
        w.u8(3).str(&self.practice).i32(self.pr_hits).str(&self.stop_what).str(&self.stop_next).f64(self.stop_at);
        w.u8(self.aim_limit as u8);
        w.u8((self.aim_size.clamp(0.0, 1.0) * 255.0).round() as u8);
        w.buf
    }

    pub fn decode(b: &[u8]) -> Option<Snapshot> {
        let mut r = R::new(b);
        let mut s = Snapshot { tick: r.u32()?, clock: r.f64()?, phase: r.i8()?, phase_time: r.f64()?, offence: r.i8()?, ..Default::default() };
        s.score = [r.u16()? as i16, r.u16()? as i16];
        s.human_team = r.i8()?;
        s.human_team2 = r.i8()?;
        s.human = r.opt()?;
        s.own = [r.opt()?, r.opt()?];
        s.holder = r.opt()?;
        s.thrower = r.opt()?;
        s.receiver = r.opt()?;
        s.cutter_seat = r.opt()?;
        s.own_slot = r.i8()?;
        s.point_pull = r.i8()?;
        s.pivot = r.v3()?;
        s.wind = r.v3()?;
        s.disc_pos = r.v3()?;
        s.disc_vel = r.v3()?;
        s.disc_normal = r.v3()?;
        s.disc_time = r.f32()?;
        s.windups = r.i32()?;
        s.fakes = r.i32()?;
        s.bites = r.i32()?;
        s.layouts = r.i32()?;
        s.interceptions = r.i32()?;
        s.jumps = r.i32()?;
        s.leaps = r.i32()?;
        s.throws = r.i32()?;
        s.pulls = r.i32()?;
        s.windup_by = r.opt()?;
        s.windup_kind = r.str()?;
        s.windup_left = r.f32()?;
        s.fake_throw_kind = r.str()?;
        s.fake_release = r.v3()?;
        s.fake_heading = r.v3()?;
        s.bite_by = r.opt()?;
        s.bitten = r.str()?;
        s.layout_by = r.opt()?;
        s.layout_aim = r.v3()?;
        s.layout_aim_n = r.i32()?;
        s.jump_by = r.opt()?;
        s.air_by = r.opt()?;
        s.air_left = r.f32()?;
        s.leap_lead = r.f32()?;
        s.leap_catch_y = r.f32()?;
        let fl = r.u16()?;
        let bit = |i: u16| fl & (1 << i) != 0;
        s.pending = bit(0);
        s.pend_huck = bit(1);
        s.pend_power = bit(2);
        s.is_pull = bit(3);
        s.pull_aiming = bit(4);
        s.huddle_open = bit(6);
        s.half_done = bit(7);
        s.huddle_in = [bit(8), bit(9)];
        if s.pending {
            s.pend_bounce = r.f32()?;
            s.pend_arrival = r.v3()?;
            s.pend_pos = r.v3()?;
            s.pend_vel = r.v3()?;
        }
        s.pull_kind = r.str()?;
        s.pull_spot = r.v3()?;
        if bit(5) {
            s.pull_target = Some(r.v3()?);
        }
        s.calls_made = r.i32()?;
        s.call_caller = r.i8()?;
        s.stakes = r.f32()?;
        s.line_on = [r.i8()?, r.i8()?];
        s.mark_pose = [r.i8()?, r.i8()?];
        let n = r.u8()? as usize;
        if n > 64 {
            return None;
        }
        for _ in 0..n {
            s.players.push(PlayerSnap::read(&mut r)?);
        }
        if bit(10) {
            for _ in 0..r.u8()? {
                s.arrows.push((r.u8()?, r.u16()? as i16 as f32 / 100.0, r.u16()? as i16 as f32 / 100.0));
            }
        }
        if bit(11) {
            for _ in 0..r.u8()? {
                s.feet.push((r.u8()?, [r.u8()?, r.u8()?, r.u8()?]));
            }
        }
        s.aim_free = bit(14);
        if bit(12) {
            s.aim = Some(r.v3()?);
        }
        if bit(13) {
            let n = r.u8()? as usize;
            if n > AIM_PATH_MAX {
                return None;
            }
            for _ in 0..n {
                s.aim_path.push([r.u16()? as i16 as f32 / 100.0, r.u16()? as i16 as f32 / 100.0, r.u16()? as i16 as f32 / 100.0]);
            }
        }
        if bit(15) {
            let mut c: [[String; 5]; 2] = Default::default();
            for t in c.iter_mut() {
                for v in t.iter_mut() {
                    *v = r.str()?;
                }
            }
            s.calls = Some(c);
            s.breaths_done = r.u8()?;
            s.breath_time = r.f32()?;
        }
        s.stop_at = f64::NEG_INFINITY;
        let tail = if r.left() > 0 { r.u8()? } else { 0 };
        if tail >= 1 {
            s.practice = r.str()?;
            s.pr_hits = r.i32()?;
            s.stop_what = r.str()?;
            s.stop_next = r.str()?;
            s.stop_at = r.f64()?;
        }
        if tail >= 2 {
            s.aim_limit = r.u8()? != 0;
        }
        s.aim_size = if tail >= 3 { r.u8()? as f32 / 255.0 } else { 1.0 };
        Some(s)
    }

    pub fn blend(a: &Snapshot, b: &Snapshot, f: f32) -> Snapshot {
        let f = f.clamp(0.0, 1.0);
        let mut s = a.clone();
        let l3 = |x: [f32; 3], y: [f32; 3]| [x[0] + (y[0] - x[0]) * f, x[1] + (y[1] - x[1]) * f, x[2] + (y[2] - x[2]) * f];
        let l1 = |x: f32, y: f32| x + (y - x) * f;
        s.clock = a.clock + (b.clock - a.clock) * f as f64;
        s.phase_time = if a.phase == b.phase { a.phase_time + (b.phase_time - a.phase_time) * f as f64 } else { a.phase_time };
        s.tick = a.tick + ((b.tick.wrapping_sub(a.tick)) as f32 * f) as u32;
        s.disc_pos = l3(a.disc_pos, b.disc_pos);
        s.disc_vel = l3(a.disc_vel, b.disc_vel);
        s.disc_time = l1(a.disc_time, b.disc_time);
        for (i, p) in s.players.iter_mut().enumerate() {
            if let Some(q) = b.players.get(i) {
                let d = ((q.pos[0] - p.pos[0]).powi(2) + (q.pos[2] - p.pos[2]).powi(2)).sqrt();
                if d < 6.0 {
                    p.pos = l3(p.pos, q.pos);
                    p.vel = l3(p.vel, q.vel);
                    p.lift = l1(p.lift, q.lift);
                    p.air = l1(p.air, q.air);
                }
            }
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_practice_and_the_stop_round_trip() {
        let mut s = Snapshot { tick: 9, players: vec![PlayerSnap::default(); 2], ..Default::default() };
        s.practice = "breakaway".into();
        s.pr_hits = 3;
        s.stop_what = "Too close: a chaser was within 2 m of the receiver at the catch. Play stops (a chain of 2, best 3)".into();
        s.stop_next = "Next: a new breakaway from the start, White #7 has the disc".into();
        s.stop_at = 12.5;
        let b = s.encode();
        let d = Snapshot::decode(&b).expect("reads");
        assert_eq!((d.practice.as_str(), d.pr_hits, d.stop_what.as_str(), d.stop_next.as_str(), d.stop_at), (s.practice.as_str(), 3, s.stop_what.as_str(), s.stop_next.as_str(), 12.5));
        let tail = 1 + 1 + s.practice.len() + 4 + 1 + s.stop_what.len() + 1 + s.stop_next.len() + 8 + 1 + 1;
        let old = Snapshot::decode(&b[..b.len() - tail]).expect("an older host's snapshot");
        assert!(old.practice.is_empty() && old.stop_what.is_empty() && old.stop_at == f64::NEG_INFINITY);
        assert!(!d.aim_limit);
        s.aim_limit = true;
        let b2 = s.encode();
        assert!(Snapshot::decode(&b2).unwrap().aim_limit, "the limit goes across");
        let mut v1 = b2[..b2.len() - 2].to_vec();
        let at = v1.len() - (tail - 2);
        v1[at] = 1;
        let d1 = Snapshot::decode(&v1).expect("a version 1 tail");
        assert!(!d1.aim_limit && d1.practice == "breakaway" && d1.stop_at == 12.5);
        assert_eq!(d1.aim_size, 1.0, "a version 1 tail: full size");
        s.aim_size = 0.4;
        let d3 = Snapshot::decode(&s.encode()).unwrap();
        assert!((d3.aim_size - 0.4).abs() < 0.01 && d3.aim_limit);
    }

    #[test]
    fn the_marks_round_trip() {
        let mut s = Snapshot { tick: 3, players: vec![PlayerSnap::default(); 3], ..Default::default() };
        let plain = s.encode();
        s.players[1].mark = Some(9);
        s.players[2].mark = Some(0);
        let b = s.encode();
        assert_eq!(b.len(), plain.len() + 4);
        let d = Snapshot::decode(&b).unwrap();
        assert_eq!(d.players.iter().map(|p| p.mark).collect::<Vec<_>>(), [None, Some(9), Some(0)]);
    }

    #[test]
    fn the_aim_and_its_flight_round_trip() {
        let mut s = Snapshot { tick: 7, players: vec![PlayerSnap::default(); 2], ..Default::default() };
        let plain = s.encode();
        let base = Snapshot::decode(&plain).unwrap();
        assert_eq!((base.aim, base.aim_path.len(), base.aim_free), (None, 0, false));
        s.aim = Some([4.25, 0.0, -7.5]);
        s.aim_free = true;
        s.aim_path = (0..AIM_PATH_MAX).map(|i| [i as f32 * 0.37, 1.0 + i as f32 * 0.011, -3.333]).collect();
        let b = s.encode();
        assert_eq!(b.len(), plain.len() + 12 + 1 + AIM_PATH_MAX * 6, "12 bytes the target, 6 a point");
        let d = Snapshot::decode(&b).unwrap();
        assert_eq!((d.aim, d.aim_free, d.aim_path.len()), (s.aim, true, AIM_PATH_MAX));
        for (a, b) in d.aim_path.iter().zip(&s.aim_path) {
            assert!((0..3).all(|k| (a[k] - b[k]).abs() <= 0.005), "{a:?} {b:?}");
        }
    }
}
