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

