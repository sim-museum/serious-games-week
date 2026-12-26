// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_sim::world::World;
use racer_view::input::{Key, Keys, PlayerInput};
use racer_view::live::{WorldSource, SIM_DT};
use std::path::Path;

#[derive(Clone)]
pub struct Jrt {
    pub track: String, pub names: Vec<String>, pub ncar: usize, pub refline: Vec<(f64, f64)>, pub line_total: f64, pub fps: f64, pub laplen: f64, pub race_laps: i64,
    pub t: Vec<f64>,
    pub pose: Vec<[f64; 4]>,
    tp: Vec<f32>, tp_names: Vec<String>,
    ta: Vec<f32>, ta_names: Vec<String>,
    pub cars: Vec<String>,
    pub helmets: Vec<String>,
    pub gearbox_auto: bool,
    pub net: Option<NetHeader>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NetHeader { pub me: u8, pub ids: Vec<u8>, pub humans: usize, pub set: usize, pub nai: usize }

pub const ABSENT_Y: f64 = -1000.0;

#[derive(Clone, Debug, PartialEq)]
pub struct NetLayout { pub nai: usize, pub set: usize, pub humans: usize,
    pub others: Vec<(u8, Option<usize>)> }

impl NetLayout {
    pub fn len(&self) -> usize { self.nai + racer_session::session::NET_SLOTS + self.humans * self.set }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn targets(&self, c: usize) -> Vec<usize> {
        if c == 0 { return vec![]; }
        if c <= self.nai { return vec![c - 1]; }
        match self.others.get(c - 1 - self.nai) {
            Some(&(id, v)) => std::iter::once(self.nai + id as usize - 1).chain(v.map(|v| racer_session::session::net_variant_pose(self.nai, self.set, id, v))).collect(),
            None => vec![],
        }
    }
    pub fn focus(&self, c: usize) -> usize { if c == 0 { 0 } else { self.targets(c).last().map_or(0, |p| p + 1) } }
}

pub fn gear_rpm(v: f64) -> (f64, i64) {
    const GEARS: [f64; 5] = [2.23, 1.72, 1.32, 1.09, 0.916];
    const FINAL: f64 = 4.11;
    const RW_R: f64 = 0.334;
    let rpm_in = |g: usize| v / RW_R * GEARS[g] * FINAL * 60.0 / (2.0 * std::f64::consts::PI);
    let g = (0..GEARS.len()).filter(|&g| rpm_in(g) >= 5000.0).last().unwrap_or(0);
    (rpm_in(g).clamp(2000.0, 9500.0), g as i64 + 1)
}

fn f32_at(b: &[u8], i: usize) -> f32 { f32::from_le_bytes(b[4 * i..4 * i + 4].try_into().unwrap()) }

impl Jrt {
    pub fn nframes(&self) -> usize { self.t.len() }

    pub fn body_car(&self) -> Option<String> {
        let c = self.names.first()?.split_once('(')?.1.trim_end_matches(')').trim().to_string();
        if let Some(k) = racer_build::field::car55_key(&c) { return Some(k.to_string()); }
        racer_build::field::ALL67.iter().find(|(k, _)| k.eq_ignore_ascii_case(&c)).map(|(k, _)| k.to_string())
    }
    pub fn is_set55(&self) -> bool { self.body_car().is_some_and(|k| k.starts_with("55")) }

    pub fn map_line(&self) -> Option<racer_sim::world::MapLine> {
        if self.refline.len() < 3 { return None; }
        let (mut s, mut acc) = (Vec::with_capacity(self.refline.len()), 0.0);
        for (i, p) in self.refline.iter().enumerate() { if i > 0 { acc += (p.0 - self.refline[i - 1].0).hypot(p.1 - self.refline[i - 1].1); } s.push(acc); }
        let total = if self.line_total > 0.0 { self.line_total } else { acc };
        Some(racer_sim::world::MapLine(std::sync::Arc::new((self.refline.iter().map(|p| p.0).collect(), self.refline.iter().map(|p| p.1).collect(), s, total))))
    }
    pub fn duration(&self) -> f64 { self.t.last().zip(self.t.first()).map_or(0.0, |(a, b)| a - b) }

    pub fn read(path: &Path) -> Result<Jrt, String> {
        let raw = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Jrt::parse(&raw).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn parse(raw: &[u8]) -> Result<Jrt, String> {
        let nl = raw.iter().position(|b| *b == b'\n').ok_or("no header line: not a replay")?;
        let h: serde_json::Value = serde_json::from_slice(&raw[..nl]).map_err(|e| format!("bad header: {e}"))?;
        if h["format"].as_str() != Some("jrt") { return Err("not a .jrt replay (format)".into()); }
        let strs = |k: &str| -> Vec<String> { h[k].as_array().map(|a| a.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect()).unwrap_or_default() };
        let ncar = h["ncar"].as_u64().ok_or("no ncar")? as usize;
        if ncar == 0 { return Err("ncar is 0".into()); }
        let (tp_names, ta_names) = (strs("tele_player"), strs("tele_ai"));
        let (np, nt) = (1 + 4 * ncar, tp_names.len() + ta_names.len() * (ncar - 1));
        let body = &raw[nl + 1..];
        let n = body.len() / (4 * (np + nt));
        let refline: Vec<(f64, f64)> = h["refline"].as_array().map(|a| a.iter().filter_map(|p| Some((p.get(0)?.as_f64()?, p.get(1)?.as_f64()?))).collect()).unwrap_or_default();
        let fictional = h["names_fictional"].as_bool().unwrap_or(false);
        let mut j = Jrt { track: h["track"].as_str().unwrap_or("monza").to_string(), names: strs("names").iter().enumerate().map(|(i, n)| racer_data::names::scrub_recorded_in(i, n, fictional)).collect(), ncar, refline, line_total: h["line_total"].as_f64().unwrap_or(0.0), fps: h["fps"].as_f64().unwrap_or(15.0), laplen: h["laplen"].as_f64().unwrap_or(0.0),
            race_laps: h["race_laps"].as_f64().unwrap_or(0.0) as i64, t: Vec::with_capacity(n), pose: Vec::with_capacity(n * ncar), tp: Vec::with_capacity(n * tp_names.len()),
            ta: Vec::with_capacity(n * ta_names.len() * (ncar - 1)), tp_names, ta_names, cars: strs("cars"), helmets: strs("helmets"),
            gearbox_auto: h["gearbox"].as_str() != Some("manual"), net: None };
        j.net = h.get("net").filter(|n| n.is_object()).map(|n| NetHeader { me: n["me"].as_u64().unwrap_or(1) as u8, ids: n["ids"].as_array().map(|a| a.iter().filter_map(|x| x.as_u64()).map(|x| x as u8).collect()).unwrap_or_default(),
            humans: n["humans"].as_u64().unwrap_or(2) as usize, set: n["set"].as_u64().unwrap_or(0) as usize, nai: n["nai"].as_u64().unwrap_or(0) as usize });
        for f in 0..n {
            let o = f * (np + nt);
            j.t.push(f32_at(body, o) as f64);
            for c in 0..ncar { let q = o + 1 + 4 * c; j.pose.push([0, 1, 2, 3].map(|k| f32_at(body, q + k) as f64)); }
            let q = o + np;
            j.tp.extend((0..j.tp_names.len()).map(|k| f32_at(body, q + k)));
            j.ta.extend((0..j.ta_names.len() * (ncar - 1)).map(|k| f32_at(body, q + j.tp_names.len() + k)));
        }
        if n == 0 { return Err("the replay holds no frames".into()); }
        if std::env::var_os("RACER_REPLAY_NOFILL").is_none() { j.fill_absent(); }
        Ok(j)
    }

    fn fill_absent(&mut self) {
        let (n, nc) = (self.t.len(), self.ncar);
        for c in 1..nc {
            let Some(first) = (0..n).find(|&f| self.pose[f * nc + c][1] > ABSENT_Y) else { continue };
            let mut last = self.pose[first * nc + c];
            for f in 0..n {
                let p = &mut self.pose[f * nc + c];
                if p[1] > ABSENT_Y { last = *p; } else { *p = last; }
            }
        }
    }

    pub fn present(&self, t: f64, c: usize) -> bool { c < self.ncar && self.pose_at(t, c)[1] > ABSENT_Y }

    pub fn net_layout(&self) -> Option<NetLayout> {
        let n = self.net.as_ref()?;
        if n.set == 0 || 1 + n.nai + n.ids.len() != self.ncar { return None; }
        let set55 = self.cars.first().is_some_and(|c| c.starts_with("55"));
        let others = n.ids.iter().enumerate().map(|(k, id)| (*id, self.cars.get(1 + n.nai + k).and_then(|c| racer_view::netcars::set_index(c, set55)).filter(|v| *v < n.set))).collect();
        Some(NetLayout { nai: n.nai, set: n.set, humans: n.humans, others })
    }

    pub fn tyre_state(&self, f: usize) -> Option<[i8; 4]> {
        let mut out = [0i8; 4];
        for (i, w) in ["FL", "FR", "RL", "RR"].iter().enumerate() {
            let v = self.player(f, &format!("{}_{w}", crate::files::TYRE_STATE_CH))?;
            if !(v == -1.0 || v == 0.0 || v == 1.0) { return None; }
            out[i] = v as i8;
        }
        Some(out)
    }
    pub fn patch_k(&self, f: usize) -> Option<[f64; 4]> {
        let mut out = [0.0; 4];
        for (i, w) in ["FL", "FR", "RL", "RR"].iter().enumerate() {
            let v = self.player(f, &format!("{}_{w}", crate::files::PATCH_K_CH))?;
            if !(v.is_finite() && v >= 0.0) { return None; }
            out[i] = v;
        }
        Some(out)
    }
    pub fn player(&self, f: usize, name: &str) -> Option<f64> {
        let k = self.tp_names.iter().position(|n| n == name)?;
        self.tp.get(f * self.tp_names.len() + k).map(|v| *v as f64)
    }
    pub fn other(&self, f: usize, car: usize, name: &str) -> Option<f64> {
        let k = self.ta_names.iter().position(|n| n == name)?;
        let per = self.ta_names.len();
        self.ta.get(f * per * (self.ncar - 1) + (car - 1) * per + k).map(|v| *v as f64)
    }

    pub fn auto_at(&self, f: usize) -> bool { self.player(f, crate::files::AUTOSHIFT_CH).map_or(self.gearbox_auto, |v| v > 0.5) }
    pub fn other_auto_at(&self, f: usize, car: usize) -> bool { self.other(f, car, crate::files::AUTOSHIFT_CH).map_or(true, |v| v != 0.0) }

    pub fn engine_c_at(&self, f: usize) -> Option<Option<(f64, f64)>> {
        let (w, o) = (self.player(f, crate::files::WATER_CH)?, self.player(f, crate::files::OIL_CH)?);
        Some((w >= 0.0 && o >= 0.0).then_some((w, o)))
    }
    pub fn other_engine_c_at(&self, f: usize, car: usize) -> Option<(f64, f64)> {
        let (w, o) = (self.other(f, car, crate::files::WATER_CH)?, self.other(f, car, crate::files::OIL_CH)?);
        (w >= 0.0 && o >= 0.0).then_some((w, o))
    }

    pub fn locate(&self, t: f64) -> (usize, f64) {
        let n = self.t.len();
        let i = self.t.partition_point(|x| *x <= t).saturating_sub(1).min(n - 1);
        if i + 1 >= n { return (n - 1, 0.0); }
        let dt = self.t[i + 1] - self.t[i];
        if dt <= 1e-9 || dt > 0.5 { return (i, 0.0); }
        (i, ((t - self.t[i]) / dt).clamp(0.0, 1.0))
    }

    pub fn pose_at(&self, t: f64, c: usize) -> [f64; 4] {
        let (i, a) = self.locate(t);
        let p = self.pose[i * self.ncar + c];
        if a == 0.0 { return p; }
        let q = self.pose[(i + 1) * self.ncar + c];
        if (q[0] - p[0]).hypot(q[2] - p[2]) > 60.0 { return p; }
        let dh = (q[3] - p[3] + std::f64::consts::PI).rem_euclid(2.0 * std::f64::consts::PI) - std::f64::consts::PI;
        [p[0] + a * (q[0] - p[0]), p[1] + a * (q[1] - p[1]), p[2] + a * (q[2] - p[2]), p[3] + a * dh]
    }

    pub fn ai_inputs(&self, t: f64, c: usize) -> (f64, f64, i64, f64) {
        let julia = std::env::var_os("RV_REPSTEER_JULIA").is_some();
        let h = if julia { 0.1 } else { 0.3 };
        let (t0, t1) = ((t - h).max(self.t[0]), (t + h).min(*self.t.last().unwrap()));
        let (a0, a1) = (self.pose_at(t0, c), self.pose_at(t1, c));
        let dth = (a1[3] - a0[3] + std::f64::consts::PI).rem_euclid(2.0 * std::f64::consts::PI) - std::f64::consts::PI;
        let dtt = (t1 - t0).max(1e-3);
        let mut v = (a1[0] - a0[0]).hypot(a1[2] - a0[2]) / dtt;
        if c >= 1 {
            let (f, a) = self.locate(t);
            if let (Some(s0), Some(s1)) = (self.other(f, c, "speed"), self.other((f + 1).min(self.nframes() - 1), c, "speed")) { v = s0 + a * (s1 - s0); }
        }
        let fade = if julia { 1.0 } else { ((v - 2.0) / 6.0).clamp(0.0, 1.0) };
        let delta = if v > 2.0 { fade * (2.41 * (dth / dtt) / v).atan() } else { 0.0 };
        let (rpm, gear) = gear_rpm(v);
        ((delta / 0.30).clamp(-1.0, 1.0), rpm, gear, v)
    }

    pub fn rank(&self, f: usize, c: usize) -> racer_sim::world::Rank {
        use racer_sim::world::Rank;
        let total = if self.line_total > 0.0 { self.line_total } else { self.laplen };
        if !(total > 0.0) || c >= self.ncar { return Rank::Hidden; }
        let mut prog = Vec::with_capacity(self.ncar);
        for k in 0..self.ncar {
            let lap_s = if k == 0 { self.player(f, "lap").zip(self.player(f, "lapdist")) } else { self.other(f, k, "lap").zip(self.other(f, k, "s")) };
            let Some((lap, s)) = lap_s else { return Rank::Hidden };
            prog.push((lap, lap + s / total));
        }
        let me = prog[c].1;
        Rank::Of { pos: prog.iter().filter(|p| p.1 > me).count() + 1, field: self.ncar, laps: prog[c].0.max(0.0) as i64 }
    }

    pub fn travel_heading(&self, t: f64, c: usize) -> f64 {
        let p1 = self.pose_at(t, c);
        let mut back = 0.4;
        while back <= 102.5 {
            if t - back < self.t[0] { break; }
            let p0 = self.pose_at(t - back, c);
            if (p1[0] - p0[0]).hypot(p1[2] - p0[2]) >= 1.5 { return (p1[2] - p0[2]).atan2(p1[0] - p0[0]); }
            back *= 2.0;
        }
        f64::NAN
    }
}

fn slide_of(code: f64) -> [f64; 4] { let c = code as i64; [0, 1, 2, 3].map(|w| ((c >> (4 * w)) & 15) as f64 / 15.0) }

const SPEEDS: [f64; 7] = [0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0];

pub struct JrtSource {
    pub jrt: Jrt,
    world: World,
    pub t: f64,
    pub paused: bool,
    speed_i: usize,
    prev: Keys,
    quit: bool,
    t_end: f64,
    held: Keys,
    pub focus: usize,
    map_line: Option<racer_sim::world::MapLine>,
    focus_at: Vec<(f64, usize)>,
    pub eng: Vec<Option<(f64, f64)>>,
    pub layout: Option<NetLayout>,
}

const REPLAY_AIR_C: f64 = 25.6;

fn focus_schedule(v: &str) -> Vec<(f64, usize)> {
    v.split(',').filter_map(|e| { let e = e.trim(); match e.split_once(':') { Some((t, k)) => Some((t.trim().parse().ok()?, k.trim().parse().ok()?)), None => Some((0.0, e.parse().ok()?)) } }).collect()
}

impl JrtSource {
    pub fn new(jrt: Jrt) -> JrtSource {
        let t = jrt.t[0]; let t_end = *jrt.t.last().unwrap();
        let map_line = jrt.map_line();
        let focus_at = std::env::var("RACER_REPLAY_FOCUS").map(|v| focus_schedule(&v)).unwrap_or_default();
        let eng = match (0..jrt.nframes()).map(|f| jrt.engine_c_at(f)).collect::<Option<Vec<_>>>() {
            Some(rec) => rec,
            None => {
                let frames: Vec<(f64, f64, f64, f64)> = (0..jrt.nframes()).map(|f| (jrt.t[f], jrt.player(f, "rpm").unwrap_or(0.0), jrt.player(f, "throttle").unwrap_or(0.0), jrt.player(f, "speed").unwrap_or(0.0))).collect();
                racer_build::carphys::engine_temps_replay(&jrt.body_car().unwrap_or_else(|| "Lotus".into()), REPLAY_AIR_C, &frames).into_iter().map(Some).collect()
            }
        };
        let mut s = JrtSource { world: World::empty(jrt.ncar - 1), map_line, focus: 0, jrt, t, paused: false, speed_i: 2, prev: Keys::default(), quit: false, t_end, held: Keys::default(), focus_at, eng, layout: None };
        s.place();
        s
    }

    pub fn with_layout(mut self, layout: NetLayout) -> JrtSource {
        let hidden = racer_sim::world::Pose { x: 0.0, y: -5000.0, z: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        self.world.poses = vec![hidden; layout.len()];
        self.layout = Some(layout);
        self.place();
        self
    }
    pub fn speed(&self) -> f64 { SPEEDS[self.speed_i] }

    fn place(&mut self) {
        if let Some(&(_, k)) = self.focus_at.iter().filter(|(s, _)| self.t - self.jrt.t[0] >= *s).last() { self.focus = k.min(self.jrt.ncar - 1); }
        let (j, t) = (&self.jrt, self.t);
        let (f, a) = j.locate(t);
        let w = &mut self.world;
        w.session.t = t; w.session.go = true; w.session.phase = "race".into();
        w.view.engine_c = self.eng.get(f).copied().flatten().map(|e0| { let e1 = self.eng.get(f + 1).copied().flatten().unwrap_or(e0); (e0.0 + a * (e1.0 - e0.0), e0.1 + a * (e1.1 - e0.1)) });
        w.view.tyre = if self.focus != 0 { None } else { j.tyre_state(f) };
        w.view.patch = if self.focus != 0 { None } else { j.body_car().map(|k| racer_build::xply::patch(racer_build::xply::fig(&k))) };
        w.view.patch_k = if self.focus != 0 { None } else { j.patch_k(f).map(|k0| { let k1 = j.patch_k(f + 1).unwrap_or(k0); std::array::from_fn(|i| k0[i] + a * (k1[i] - k0[i])) }) };
        let p = j.pose_at(t, 0);
        let y = &mut w.you;
        y.x = p[0]; y.y = p[1]; y.z = p[2]; y.theta = p[3]; y.t = t;
        y.v = j.player(f, "speed").unwrap_or(0.0); y.gear = j.player(f, "gear").unwrap_or(0.0) as i64; y.rpm = j.player(f, "rpm").unwrap_or(0.0);
        y.laps = j.player(f, "lap").unwrap_or(0.0) as i64; y.lapdist = j.player(f, "lapdist").unwrap_or(0.0);
        y.pitch = j.player(f, "pitch").unwrap_or(0.0); y.roll = j.player(f, "roll").unwrap_or(0.0);
        w.wrecked = j.player(f, "body").is_some_and(|b| b > 0.5);
        w.input.autoshift = j.auto_at(f);
        w.input.throttle = j.player(f, "throttle").unwrap_or(0.0); w.input.brake = j.player(f, "brake").unwrap_or(0.0); w.input.steer = j.player(f, "steer").unwrap_or(0.0);
        w.view.slide.clear();
        w.view.slide.push(slide_of(j.player(f, "skid").unwrap_or(0.0)));
        for c in 1..j.ncar {
            let p = j.pose_at(t, c);
            let (pitch, roll) = (j.other(f, c, "pitch").unwrap_or(0.0), j.other(f, c, "roll").unwrap_or(0.0));
            let at = match &self.layout { Some(l) => l.targets(c), None => vec![c - 1] };
            for k in at {
                let Some(q) = w.poses.get_mut(k) else { continue };
                q.x = p[0]; q.y = p[1]; q.z = p[2]; q.yaw = p[3]; q.pitch = pitch; q.roll = roll;
            }
            w.view.slide.push(slide_of(j.other(f, c, "skid").unwrap_or(0.0)));
        }
        w.view.line = self.map_line.clone();
        w.view.focus = self.layout.as_ref().map_or(self.focus, |l| l.focus(self.focus));
        w.view.rank = self.jrt.rank(f, self.focus);
        let label = self.label();
        self.world.view.follow = Some(self.follow());
        self.world.view.net_wait = Some(label);
    }

    pub fn follow(&self) -> (String, Option<(u8, u8, u8)>) {
        let c = self.focus;
        let name = self.jrt.names.get(c).cloned().unwrap_or_else(|| format!("car {}", c + 1));
        let car = self.jrt.cars.get(c).cloned().filter(|k| !k.trim().is_empty())
            .unwrap_or_else(|| if c == 0 { self.jrt.body_car().unwrap_or_else(|| "Lotus".into()) } else { String::new() });
        (crate::follow_label(&name, &car), self.jrt.helmets.get(c).and_then(|k| iq_sgwplay::seats::colour_rgb(k)))
    }

    pub fn label(&self) -> String {
        let st = if self.paused { "PAUSED".to_string() } else { format!("{}x", self.speed()) };
        let car = if self.focus == 0 { String::new() } else { format!("  car {}", self.jrt.names.get(self.focus).map_or_else(|| format!("{}", self.focus + 1), |n| n.clone())) };
        format!("REPLAY {st} {:.0}s{car}", self.t - self.jrt.t[0])
    }
}

impl WorldSource for JrtSource {
    fn keys(&mut self, k: &Keys) {
        let edge = |key: Key| k.is(key) && !self.prev.is(key);
        if edge(Key::Enter) { self.paused = !self.paused; }
        if edge(Key::Comma) && self.speed_i > 0 { self.speed_i -= 1; }
        if edge(Key::Period) && self.speed_i + 1 < SPEEDS.len() { self.speed_i += 1; }
        if edge(Key::Q) { self.quit = true; }
        if edge(Key::C) { for _ in 0..self.jrt.ncar { self.focus = (self.focus + 1) % self.jrt.ncar; if self.focus == 0 || self.jrt.present(self.t, self.focus) { break; } } }
        self.held = k.clone();
        self.prev = k.clone();
    }
    fn quit(&self) -> bool { self.quit }
    fn replay_heading(&self) -> Option<f64> { Some(self.jrt.travel_heading(self.t, self.focus)) }
    fn focus_drive(&self) -> Option<racer_view::live::FocusDrive> {
        (self.focus >= 1).then(|| { let (steer, rpm, gear, v) = self.jrt.ai_inputs(self.t, self.focus); let f = self.jrt.locate(self.t).0; let auto = self.jrt.other_auto_at(f, self.focus);
            racer_view::live::FocusDrive { steer, rpm, gear, v, auto, engine_c: self.jrt.other_engine_c_at(f, self.focus) } })
    }
    fn step(&mut self, _input: &PlayerInput) -> &World {
        let seek = if self.held.is(Key::Right) { 4.0 } else if self.held.is(Key::Left) { -4.0 } else { 0.0 };
        let rate = if seek != 0.0 { seek } else if self.paused { 0.0 } else { self.speed() };
        self.t = (self.t + rate * SIM_DT).clamp(self.jrt.t[0], self.t_end);
        self.place();
        &self.world
    }
    fn finished(&self) -> bool { self.t >= self.t_end }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(frames: &[(f32, [f32; 4], [f32; 4])]) -> Vec<u8> {
        let hdr = r#"{"format":"jrt","version":1,"track":"monza","laplen":5750.0,"line_total":5750.0,"fps":15,"ncar":2,"nframes":2,"names":["You","D Gurnley"],"tele_player":["speed","skid"],"tele_ai":["s"],"race_laps":3}"#;
        let mut b = hdr.as_bytes().to_vec(); b.push(b'\n');
        for (t, a, c) in frames { for x in std::iter::once(t).chain(a).chain(c) { b.extend(x.to_le_bytes()); } for x in [30.0f32, 0.0, 12.0] { b.extend(x.to_le_bytes()); } }
        b
    }

    #[test]
    fn the_names_are_as_written_only_in_a_replay_marked_fictional() {
        let _turn = racer_data::names::test_switch();
        racer_data::names::force_mode(Some(racer_data::names::Names::Fictional));
        let f = [(1.0f32, [0.0f32; 4], [0.0f32; 4]), (1.1, [0.0; 4], [0.0; 4])];
        let old = sample(&f);
        let new = String::from_utf8_lossy(&old).replacen(r#""names":["You","D Gurnley"]"#, r#""names":["You","D Gurnley"],"names_fictional":true"#, 1);
        let new: Vec<u8> = { let nl = old.iter().position(|b| *b == b'\n').unwrap(); let h = new.split('\n').next().unwrap().as_bytes().to_vec(); [h, old[nl..].to_vec()].concat() };
        assert_eq!(Jrt::parse(&new).unwrap().names, ["You", "D Gurnley"]);
        assert_eq!(Jrt::parse(&old).unwrap().names, ["You", "Driver 1"]);
        racer_data::names::force_mode(Some(racer_data::names::Names::Off));
        assert_eq!(Jrt::parse(&new).unwrap().names, ["You", "Driver 1"]);
        racer_data::names::force_mode(None);
    }

    #[test]
    fn another_cars_controls_come_from_its_path_and_the_focus_hook_follows_the_clock() {
        let (r, v) = (50.0f32, 30.0f32);
        let frames: Vec<(f32, [f32; 4], [f32; 4])> = (0..45).map(|i| {
            let t = i as f32 / 15.0; let a = v * t / r;
            (1.0 + t, [0.0, 1.0, 0.0, 0.0], [r * a.sin(), 1.0, r * (1.0 - a.cos()), a])
        }).collect();
        let mut raw = sample(&[]);
        raw.truncate(raw.iter().position(|b| *b == b'\n').unwrap() + 1);
        let raw = String::from_utf8(raw).unwrap().replace(r#""tele_ai":["s"]"#, r#""tele_ai":["speed"]"#).into_bytes();
        let mut b = raw;
        for (t, a, c) in &frames { for x in std::iter::once(t).chain(a).chain(c) { b.extend(x.to_le_bytes()); } for x in [0.0f32, 0.0, v] { b.extend(x.to_le_bytes()); } }
        let j = Jrt::parse(&b).unwrap();
        let (steer, rpm, gear, speed) = j.ai_inputs(2.0, 1);
        assert!((steer - (2.41f64 / 50.0).atan() / 0.30).abs() < 0.01, "steer {steer}");
        assert!((speed - 30.0).abs() < 1e-3 && (2000.0..=9500.0).contains(&rpm) && (1..=5).contains(&gear), "{speed} {rpm} {gear}");
        assert_eq!(focus_schedule("2"), [(0.0, 2)]);
        assert_eq!(focus_schedule("0:1, 20:2,bad"), [(0.0, 1), (20.0, 2)]);
    }

    #[test]
    fn the_followed_cars_place_comes_from_the_recorded_laps_and_distances() {
        use racer_sim::world::Rank;
        let hdr = r#"{"format":"jrt","version":1,"track":"monza","laplen":5750.0,"line_total":5750.0,"fps":15,"ncar":3,"nframes":1,"names":["You","B","C"],"tele_player":["speed","lap","lapdist"],"tele_ai":["s","lap"],"race_laps":3}"#;
        let mut b = hdr.as_bytes().to_vec(); b.push(b'\n');
        let vals: Vec<f32> = [vec![0.0f32], vec![0.0; 12], vec![30.0, 1.0, 100.0], vec![2000.0, 1.0, 5000.0, 0.0]].concat();
        for x in vals { b.extend(x.to_le_bytes()); }
        let j = Jrt::parse(&b).unwrap();
        assert_eq!(j.rank(0, 0), Rank::Of { pos: 2, field: 3, laps: 1 });
        assert_eq!(j.rank(0, 1), Rank::Of { pos: 1, field: 3, laps: 1 });
        assert_eq!(j.rank(0, 2), Rank::Of { pos: 3, field: 3, laps: 0 });
        let old = Jrt::parse(&sample(&[(1.0, [0.0, 1.0, 0.0, 0.0], [10.0, 1.0, 0.0, 3.0])])).unwrap();
        assert_eq!(old.rank(0, 1), Rank::Hidden);
        assert_eq!(old.rank(0, 0), Rank::Hidden);
        let mut src = JrtSource::new(j);
        assert_eq!(src.world.view.rank, Rank::Of { pos: 2, field: 3, laps: 1 });
        src.focus_at = vec![(0.0, 2)]; src.place();
        assert_eq!(src.world.view.rank, Rank::Of { pos: 3, field: 3, laps: 0 });
        let (rpm, gear) = gear_rpm(30.0);
        assert!(gear >= 1 && (5000.0..=9500.0).contains(&rpm), "{rpm} {gear}");
        assert_eq!(gear_rpm(0.0), (2000.0, 1));
    }

    #[test]
    fn a_jrt_reads_back_and_interpolates() {
        let j = Jrt::parse(&sample(&[(1.0, [0.0, 1.0, 0.0, 0.0], [10.0, 1.0, 0.0, 3.0]), (1.0 + 1.0 / 15.0, [2.0, 1.0, 0.0, 0.0], [10.0, 1.0, 4.0, 3.0])])).unwrap();
        assert_eq!(j.nframes(), 2);
        assert_eq!(j.pose_at(1.0, 0), [0.0, 1.0, 0.0, 0.0]);
        let m = j.pose_at(1.0 + 0.5 / 15.0, 1);
        assert!((m[2] - 2.0).abs() < 1e-5 && (m[0] - 10.0).abs() < 1e-9, "{m:?}");
        assert_eq!(j.player(0, "speed"), Some(30.0));
        assert_eq!(j.other(1, 1, "s"), Some(12.0));
    }

    #[test]
    fn the_heading_blends_the_short_way_round() {
        let j = Jrt::parse(&sample(&[(0.0, [0.0, 0.0, 0.0, 3.0], [0.0; 4]), (0.06, [0.0, 0.0, 0.0, -3.0], [0.0; 4])])).unwrap();
        let h = j.pose_at(0.03, 0)[3];
        assert!(h.abs() > 3.0, "{h}");
    }

    #[test]
    fn the_source_plays_pauses_and_ends() {
        let j = Jrt::parse(&sample(&[(0.0, [0.0; 4], [0.0; 4]), (0.5, [5.0, 0.0, 0.0, 0.0], [0.0; 4]), (1.0, [10.0, 0.0, 0.0, 0.0], [0.0; 4])])).unwrap();
        let mut s = JrtSource::new(j);
        let inp = PlayerInput::default();
        for _ in 0..30 { s.step(&inp); }
        assert!((s.step(&inp).you.x - 5.2).abs() < 0.1);
        s.keys(&Keys::default().with(&[Key::Enter]));
        let x = s.step(&inp).you.x; assert_eq!(s.step(&inp).you.x, x);
        s.keys(&Keys::default());
        s.keys(&Keys::default().with(&[Key::Enter]));
        assert!(s.step(&inp).you.x > x);
        for _ in 0..120 { s.step(&inp); }
        assert!(s.finished()); assert_eq!(s.step(&inp).you.x, 10.0);
    }

    fn sample_with(names: &str, frames: &[(f32, [f32; 4], [f32; 4])]) -> Vec<u8> {
        let b = sample(frames);
        let nl = b.iter().position(|c| *c == b'\n').unwrap();
        let h = String::from_utf8(b[..nl].to_vec()).unwrap().replace("[\"You\",\"D Gurnley\"]", names).replace("\"race_laps\":3}", "\"race_laps\":3,\"refline\":[[0.0,0.0],[100.0,0.0],[100.0,100.0],[0.0,100.0]]}");
        let mut o = h.into_bytes(); o.extend_from_slice(&b[nl..]); o
    }

    #[test]
    fn a_1955_file_names_its_own_car_body() {
        let f = [(0.0, [0.0; 4], [0.0; 4]), (0.5, [1.0; 4], [1.0; 4])];
        let j = Jrt::parse(&sample_with("[\"You (55s6)\",\"A\"]", &f)).unwrap();
        assert_eq!(j.body_car().as_deref(), Some("55s6")); assert!(j.is_set55());
        let chassis = racer_build::field::ALL55[2].1;
        let j = Jrt::parse(&sample_with(&format!("[\"You ({chassis})\",\"A\"]"), &f)).unwrap();
        assert_eq!(j.body_car().as_deref(), Some(racer_build::field::ALL55[2].0), "{chassis}"); assert!(j.is_set55());
        let j = Jrt::parse(&sample_with("[\"You (Brabham)\",\"A\"]", &f)).unwrap();
        assert_eq!(j.body_car().as_deref(), Some("Brabham")); assert!(!j.is_set55());
        let j = Jrt::parse(&sample_with("[\"You\",\"A\"]", &f)).unwrap();
        assert_eq!(j.body_car(), None); assert!(!j.is_set55());
    }

    #[test]
    fn the_replay_hud_map_has_the_line_and_the_car_dots() {
        let j = Jrt::parse(&sample_with("[\"You\",\"D Gurnley\"]", &[(0.0, [10.0, 0.0, 5.0, 0.0], [50.0, 0.0, 20.0, 0.0]), (0.5, [20.0, 0.0, 5.0, 0.0], [60.0, 0.0, 20.0, 0.0])])).unwrap();
        let mut s = JrtSource::new(j);
        let w = s.step(&PlayerInput::default());
        let l = w.view.line.as_ref().expect("the map line comes from the header");
        assert_eq!(l.0 .0.len(), 4); assert!((l.0 .3 - 5750.0).abs() < 1e-9 && (l.0 .2[2] - 200.0).abs() < 1e-9);
        let h = racer_view::hud::Hud::from_world(w, None);
        assert!(h.line.is_some());
        assert_eq!(h.cars.len(), 2, "you and the other car: {:?}", h.cars);
        assert!((h.cars[1].1 - 50.0).abs() < 1.0 && (h.cars[1].2 - 20.0).abs() < 1e-6, "{:?}", h.cars);
    }

    #[test]
    fn c_moves_the_camera_to_the_next_car_and_round() {
        let j = Jrt::parse(&sample(&[(0.0, [0.0; 4], [30.0, 0.0, 40.0, 0.0]), (0.5, [0.0; 4], [30.0, 0.0, 40.0, 0.0])])).unwrap();
        let mut s = JrtSource::new(j);
        let (none, c) = (Keys::default(), Keys::default().with(&[Key::C]));
        assert_eq!(s.step(&PlayerInput::default()).view.focus, 0);
        s.keys(&c); let w = s.step(&PlayerInput::default());
        assert_eq!(w.view.focus, 1); assert!(w.view.net_wait.as_deref().unwrap().contains("Driver 1"), "{:?}", w.view.net_wait);
        assert!(!w.view.net_wait.as_deref().unwrap().contains("Gurnley"), "R-5: an old file's driver name shows as a label");
        assert_eq!(w.you.x, 0.0, "your body stays in its slot");
        s.keys(&c); assert_eq!(s.focus, 1, "a held key cycles once");
        s.keys(&none); s.keys(&c); assert_eq!(s.focus, 0, "round to you");
    }

    #[test]
    fn the_replay_cameras_face_along_the_cars_path() {
        let j = Jrt::parse(&sample(&[(0.0, [0.0, 0.0, 0.0, 0.0], [30.0, 0.0, 40.0, 0.0]), (0.5, [0.0, 0.0, 5.0, 0.0], [30.0, 0.0, 40.0, 0.0]), (1.0, [0.0, 0.0, 10.0, 0.0], [30.0, 0.0, 40.0, 0.0])])).unwrap();
        assert!((j.travel_heading(1.0, 0) - std::f64::consts::FRAC_PI_2).abs() < 1e-6);
        assert!(j.travel_heading(1.0, 1).is_nan(), "a car that never moved keeps its own heading");
        assert!(j.travel_heading(0.0, 0).is_nan(), "no look back before the start");
        let s = JrtSource::new(j);
        assert!(s.replay_heading().is_some(), "a replay source says it is one (V cycles the replay cameras)");
    }

    fn sample_gearbox(header_extra: &str, frames: &[(f32, f32, f32)]) -> Vec<u8> {
        let hdr = format!(r#"{{"format":"jrt","version":1,"track":"monza","laplen":5750.0,"line_total":5750.0,"fps":15,"ncar":2,"nframes":{},"names":["You","B"],"tele_player":["speed","autoshift"],"tele_ai":["speed","autoshift"],"race_laps":3{header_extra}}}"#, frames.len());
        let mut b = hdr.into_bytes(); b.push(b'\n');
        for (t, me, other) in frames {
            for x in [*t, 0.0, 0.0, 0.0, 0.0, 30.0, 0.0, 0.0, 0.0, 30.0, *me, 30.0, *other] { b.extend(x.to_le_bytes()); }
        }
        b
    }

    #[test]
    fn the_replay_shows_the_gearbox_mode_as_recorded_at_each_moment() {
        let frames: Vec<(f32, f32, f32)> = (0..=20).map(|k| (k as f32, if k < 10 { 1.0 } else { 0.0 }, if k < 5 { 1.0 } else if k < 15 { 0.0 } else { -1.0 })).collect();
        let j = Jrt::parse(&sample_gearbox(r#","gearbox":"auto""#, &frames)).unwrap();
        assert!(j.gearbox_auto && j.auto_at(9) && !j.auto_at(10));
        let mut s = JrtSource::new(j);
        let inp = PlayerInput::default();
        let mut seen = vec![];
        while !s.finished() {
            let w = s.step(&inp);
            let (t, manual) = (w.session.t, racer_view::hud::Hud::from_world(w, None).manual);
            assert_eq!(manual, t >= 10.0, "you at {t:.2} s");
            seen.push(manual);
        }
        assert!(seen.contains(&true) && seen.contains(&false));
        s.focus = 1;
        for (t, auto) in [(2.0, true), (7.0, false), (17.0, true)] {
            s.t = t;
            assert_eq!(s.focus_drive().unwrap().auto, auto, "car 1 at {t} s");
        }
    }

    #[test]
    fn an_older_recording_shows_its_start_gearbox_all_through() {
        let f = [(0.0, [0.0; 4], [0.0; 4]), (0.5, [5.0, 0.0, 0.0, 0.0], [0.0; 4]), (1.0, [10.0, 0.0, 0.0, 0.0], [0.0; 4])];
        let old = sample(&f);
        let nl = old.iter().position(|b| *b == b'\n').unwrap();
        let manual = [String::from_utf8(old[..nl].to_vec()).unwrap().replacen(r#""race_laps":3}"#, r#""race_laps":3,"gearbox":"manual"}"#, 1).into_bytes(), old[nl..].to_vec()].concat();
        for (raw, want_manual) in [(old, false), (manual, true)] {
            let j = Jrt::parse(&raw).unwrap();
            assert_eq!(j.player(0, crate::files::AUTOSHIFT_CH), None, "no channel");
            let mut s = JrtSource::new(j);
            for _ in 0..70 { let w = s.step(&PlayerInput::default()); assert_eq!(racer_view::hud::Hud::from_world(w, None).manual, want_manual); }
            s.focus = 1;
            assert!(s.focus_drive().unwrap().auto, "a computer driver in an older recording: automatic");
        }
    }

    fn sample_temps(frames: &[(f32, f32, f32, f32)]) -> Vec<u8> {
        let hdr = format!(r#"{{"format":"jrt","version":1,"track":"monza","laplen":5750.0,"line_total":5750.0,"fps":15,"ncar":2,"nframes":{},"names":["You","B"],"tele_player":["speed","rpm","water_c","oil_c"],"tele_ai":["speed","water_c","oil_c"],"race_laps":3}}"#, frames.len());
        let mut b = hdr.into_bytes(); b.push(b'\n');
        for (t, wc, oc, other) in frames {
            for x in [*t, 0.0, 0.0, 0.0, 0.0, 30.0, 0.0, 0.0, 0.0, 30.0, 8000.0, *wc, *oc, 30.0, *other, 90.0] { b.extend(x.to_le_bytes()); }
        }
        b
    }

    #[test]
    fn the_replay_shows_the_engine_temperatures_as_recorded() {
        let frames: Vec<(f32, f32, f32, f32)> = (0..=10).map(|k| (k as f32, 60.0 + 3.0 * k as f32, 50.0 + 2.0 * k as f32, if k < 5 { 95.0 } else { -1.0 })).collect();
        let mut frames2 = frames.clone();
        frames2[6] = (6.0, 123.4, 111.1, -1.0);
        frames2[9] = (9.0, -1.0, -1.0, -1.0);
        let j = Jrt::parse(&sample_temps(&frames2)).unwrap();
        assert_eq!(j.engine_c_at(6), Some(Some((123.4f32 as f64, 111.1f32 as f64))));
        assert_eq!(j.engine_c_at(9), Some(None));
        let mut s = JrtSource::new(j);
        let inp = PlayerInput::default();
        let mut at_frame = 0;
        while !s.finished() {
            let w = s.step(&inp);
            let (t, e) = (w.session.t, racer_view::hud::Hud::from_world(w, None).engine_c);
            let (f, a) = s.jrt.locate(t);
            if a == 0.0 {
                at_frame += 1;
                let want = if f == 9 { None } else { Some((frames2[f].1 as f64, frames2[f].2 as f64)) };
                assert_eq!(e, want, "frame {f}");
            } else if f != 9 && f != 8 {
                let (e0, e1) = (frames2[f], frames2[f + 1]);
                let want = (e0.1 as f64 + a * (e1.1 - e0.1) as f64, e0.2 as f64 + a * (e1.2 - e0.2) as f64);
                let got = e.unwrap();
                assert!((got.0 - want.0).abs() < 1e-9 && (got.1 - want.1).abs() < 1e-9, "{t:.3} s: {got:?} {want:?}");
            }
        }
        assert!(at_frame >= 5, "the play clock landed on {at_frame} frames");
        s.focus = 1;
        for (t, want) in [(2.0, Some((95.0, 90.0))), (7.0, None)] { s.t = t; assert_eq!(s.focus_drive().unwrap().engine_c, want, "car 1 at {t} s"); }
    }

    #[test]
    fn a_recording_without_temperatures_recomputes_them() {
        let f = [(0.0, [0.0; 4], [0.0; 4]), (0.5, [5.0, 0.0, 0.0, 0.0], [0.0; 4]), (1.0, [10.0, 0.0, 0.0, 0.0], [0.0; 4])];
        let j = Jrt::parse(&sample(&f)).unwrap();
        assert_eq!(j.engine_c_at(0), None, "no channels");
        let frames: Vec<(f64, f64, f64, f64)> = (0..j.nframes()).map(|k| (j.t[k], 0.0, 0.0, 30.0)).collect();
        let want = racer_build::carphys::engine_temps_replay(&j.body_car().unwrap_or_else(|| "Lotus".into()), REPLAY_AIR_C, &frames);
        let s = JrtSource::new(j);
        assert_eq!(s.eng, want.into_iter().map(Some).collect::<Vec<_>>());
        assert!(s.world.view.engine_c.is_some());
    }

    fn sample_net(net: bool) -> Vec<u8> {
        let net = if net { r#","net":{"me":1,"ids":[2],"humans":2,"set":9,"nai":2}"# } else { "" };
        let hdr = format!(r#"{{"format":"jrt","version":1,"track":"watglen","laplen":3700.0,"line_total":3700.0,"fps":15,"ncar":4,"nframes":21,"names":["You (55s0)","A","B","Side"],"tele_player":["speed"],"tele_ai":["speed"],"race_laps":3,"cars":["55s0","55s1","55s2","55s5"]{net}}}"#);
        let mut b = hdr.into_bytes(); b.push(b'\n');
        for k in 0..=20 {
            let (t, x) = (0.4 * k as f32, 30.0 * k as f32);
            let away = k < 2 || (8..12).contains(&k);
            let side = if away { [0.0, -5000.0, 0.0, 0.0] } else { [x, 2.0, 40.0, 0.1] };
            for x in [t, x, 2.0, 0.0, 0.0, x, 2.0, 10.0, 0.0, x, 2.0, 20.0, 0.0].into_iter().chain(side).chain([30.0, 30.0, 30.0, 30.0]) { b.extend(x.to_le_bytes()); }
        }
        b
    }

    #[test]
    fn the_band_label_is_the_followed_cars() {
        let mut raw = sample_net(true);
        let hdr = String::from_utf8_lossy(&raw[..raw.iter().position(|b| *b == b'\n').unwrap()]).to_string();
        let new = hdr.replacen(r#""cars":"#, r#""helmets":["orange","","","sky"],"cars":"#, 1);
        raw.splice(..hdr.len(), new.into_bytes());
        let mut s = JrtSource::new(Jrt::parse(&raw).unwrap());
        s.place();
        assert_eq!(s.world.view.follow, Some(("You: Vanwall VW55".to_string(), iq_sgwplay::seats::colour_rgb("orange"))));
        s.focus = 3; s.place();
        assert_eq!(s.world.view.follow, Some((format!("{}: Lancia D50", s.jrt.names[3]), iq_sgwplay::seats::colour_rgb("sky"))));
        s.focus = 1; s.place();
        assert_eq!(s.world.view.follow, Some((format!("{}: Gordini T16", s.jrt.names[1]), None)), "a computer driver: white");
    }

    #[test]
    fn a_network_race_replay_places_every_car_where_the_live_view_draws_it() {
        let j = Jrt::parse(&sample_net(true)).unwrap();
        assert_eq!(j.net, Some(NetHeader { me: 1, ids: vec![2], humans: 2, set: 9, nai: 2 }));
        let l = j.net_layout().expect("a layout");
        assert_eq!(l.others, [(2, Some(5))], "the other human: car id 2 in the 55s5");
        let (slot, body) = (2 + 2 - 1, racer_session::session::net_variant_pose(2, 9, 2, 5));
        assert_eq!(l.targets(3), [slot, body]);
        assert_eq!((l.targets(1), l.targets(2)), (vec![0], vec![1]));
        assert_eq!(l.len(), 2 + racer_session::session::NET_SLOTS + 2 * 9);
        let mut s = JrtSource::new(j).with_layout(l);
        let inp = PlayerInput::default();
        for (kf, want_x) in [(0.5, 60.0), (3.0, 90.0), (5.5, 165.0), (9.0, 210.0), (11.9, 210.0), (15.0, 450.0)] {
            let t = 0.4 * kf;
            s.t = t - SIM_DT;
            let w = s.step(&inp);
            assert_eq!(w.poses.len(), 29);
            for (k, z) in [(0usize, 10.0), (1, 20.0)] { assert!((w.poses[k].x - 30.0 * kf).abs() < 1e-2 && w.poses[k].z == z, "field car {k} at {t} s: {:?}", w.poses[k]); }
            for k in [slot, body] { assert!((w.poses[k].x - want_x).abs() < 1e-2 && w.poses[k].y > ABSENT_Y && w.poses[k].z == 40.0, "the other human (pose {k}) at {t} s: {:?}", w.poses[k]); }
            let hidden = (0..w.poses.len()).filter(|&k| k > 1 && k != slot && k != body).all(|k| w.poses[k].y < ABSENT_Y);
            assert!(hidden, "every other body is hidden at {t} s");
        }
        let (none, c) = (Keys::default(), Keys::default().with(&[Key::C]));
        for want in [1, 2, 3] { s.keys(&none); s.keys(&c); assert_eq!(s.focus, want); }
        s.t = 4.0;
        let w = s.step(&inp);
        assert_eq!(w.view.focus, body + 1);
        assert!(w.poses[w.view.focus - 1].y > ABSENT_Y, "the camera's car stands on the track while away");
        let name = s.jrt.names[3].clone();
        assert!(s.world.view.net_wait.as_deref().unwrap().ends_with(&format!("car {name}")), "{:?}", s.world.view.net_wait);
        s.keys(&none); s.keys(&c); assert_eq!(s.focus, 0);
        s.t = 5.2; s.paused = true;
        s.keys(&Keys::default().with(&[Key::Left]));
        for _ in 0..30 { s.step(&inp); }
        assert!((s.t - 3.2).abs() < 0.05, "{}", s.t);
        assert!(s.world.poses[body].y > ABSENT_Y && s.world.poses[slot].x == s.world.poses[body].x);
    }

    #[test]
    fn an_older_network_replay_plays_by_its_own_order_and_c_skips_a_car_never_seen() {
        let j = Jrt::parse(&sample_net(false)).unwrap();
        assert!(j.net.is_none() && j.net_layout().is_none());
        let mut s = JrtSource::new(j);
        s.t = 3.6;
        let w = s.step(&PlayerInput::default());
        assert_eq!(w.poses.len(), 3);
        assert!(w.poses[2].y > ABSENT_Y && (w.poses[2].x - 210.0).abs() < 1e-3, "{:?}", w.poses[2]);
        let raw = sample_net(false);
        let nl = raw.iter().position(|b| *b == b'\n').unwrap();
        let mut body = raw[nl + 1..].to_vec();
        let per = 13 + 4 + 4;
        for f in 0..21 { let o = 4 * (f * per + 13 + 1); body[o..o + 4].copy_from_slice(&(-5000.0f32).to_le_bytes()); }
        let j = Jrt::parse(&[&raw[..=nl], &body[..]].concat()).unwrap();
        assert!(!j.present(2.0, 3) && j.present(2.0, 2));
        let mut s = JrtSource::new(j);
        let (none, c) = (Keys::default(), Keys::default().with(&[Key::C]));
        for want in [1, 2, 0] { s.keys(&none); s.keys(&c); assert_eq!(s.focus, want); }
    }

    #[test]
    fn a_garbage_file_is_refused() {
        assert!(Jrt::parse(b"hello").is_err());
        assert!(Jrt::parse(b"{\"format\":\"x\"}\n").is_err());
    }
    #[test]
    fn the_replay_keys_are_what_the_help_lists() {
        use racer_launcher::help::{drive_lookup, DriveAct, REPLAY_KEYS};
        let all = [(Key::Left, "Left"), (Key::Right, "Right"), (Key::Up, "Up"), (Key::Down, "Down"), (Key::W, "W"), (Key::S, "S"), (Key::A, "A"), (Key::D, "D"),
            (Key::C, "C"), (Key::E, "E"), (Key::Q, "Q"), (Key::V, "V"), (Key::G, "G"), (Key::R, "R"), (Key::Comma, ","), (Key::Period, "."), (Key::T, "T"),
            (Key::Enter, "Enter"), (Key::Tab, "Tab"), (Key::N, "N"), (Key::L, "L"), (Key::I, "I"), (Key::Esc, "Esc"), (Key::B, "B"), (Key::Z, "Z"), (Key::P, "P"),
            (Key::Pause, "Pause"), (Key::Space, "Space")];
        let frames = [(0.0, [0.0; 4], [0.0; 4]), (5.0, [50.0, 0.0, 0.0, 0.0], [0.0; 4]), (10.0, [100.0, 0.0, 0.0, 0.0], [0.0; 4])];
        let inp = PlayerInput::default();
        let acts = |keys: &Keys| -> Vec<DriveAct> {
            let mut base = JrtSource::new(Jrt::parse(&sample(&frames)).unwrap());
            let mut s = JrtSource::new(Jrt::parse(&sample(&frames)).unwrap());
            for _ in 0..60 { base.step(&inp); s.step(&inp); }
            let (p0, v0, f0) = (s.paused, s.speed_i, s.focus);
            base.keys(&Keys::default());
            s.keys(keys);
            let (tb0, t0) = (base.t, s.t);
            base.step(&inp);
            s.step(&inp);
            let (db, ds) = (base.t - tb0, s.t - t0);
            let mut v = vec![];
            if s.paused != p0 { v.push(DriveAct::PlayPause); }
            if s.speed_i < v0 { v.push(DriveAct::Slower); }
            if s.speed_i > v0 { v.push(DriveAct::Faster); }
            if s.focus != f0 { v.push(DriveAct::NextCar); }
            if s.quit() { v.push(DriveAct::EndReplay); }
            if ds < 0.0 { v.push(DriveAct::WindBack); }
            if s.speed_i == v0 && !s.paused && ds > db * 1.5 { v.push(DriveAct::WindOn); }
            v
        };
        let mut checked = 0;
        for (k, name) in all {
            for shift in [false, true] {
                let mut keys = Keys::default().with(&[k]);
                if shift { keys.set(Key::Shift, true); }
                let chord = if shift { format!("Shift+{name}") } else { name.to_string() };
                let want: Vec<DriveAct> = drive_lookup(REPLAY_KEYS, &chord).into_iter().collect();
                assert_eq!(acts(&keys), want, "replay key {chord}: the replay and the help's table differ");
                checked += 1;
            }
        }
        assert_eq!(checked, 56);
    }
}
