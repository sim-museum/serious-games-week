// SPDX-License-Identifier: MPL-2.0

use super::canvas::{Align, Canvas};
use super::menu::capitalize;
use super::*;
use bevy::prelude::Color;
use std::collections::VecDeque;
use std::io::{Read, Write};
use std::path::Path;
use vu_gd::Vec3 as GV3;
use vu_sim::match_::{Match, Phase, DT};
use vu_sim::var::{Arr, Dict, Key, PId, Shared, Var};

pub const RATE: f64 = 15.0;
pub const EVERY: u64 = 8;
pub const EXT: &str = "vugame";
pub const MIN_TIME: f64 = 30.0;
pub const WATCH_SKIP: f64 = 10.0;
pub const WATCH_SPEEDS: [f64; 6] = [0.25, 0.5, 1.0, 2.0, 4.0, 8.0];

#[derive(Clone)]
pub struct Frame {
    pub p: Vec<[f32; 8]>,
    pub gaze: Vec<[f32; 3]>,
    pub roles: Vec<(String, String)>,
    pub d: [f32; 10],
    pub ph: i64,
    pub h: Option<PId>,
    pub rc: Option<PId>,
    pub pv: [f32; 3],
    pub wb: Option<PId>,
    pub wk: String,
    pub wl: f64,
    pub c: [i64; 13],
    pub lb: Option<PId>,
    pub jb: Option<PId>,
    pub ab: Option<PId>,
    pub al: f64,
    pub st: f64,
    pub mp: [String; 2],
    pub clock: f64,
    pub leaps: i64,
    pub leap_y: f64,
    pub leap_lead: f64,
    pub human: Option<PId>,
    pub pending: Option<Shared<vu_sim::release::Release>>,
}

fn v3(a: [f32; 3]) -> GV3 {
    GV3::new(a[0] as f64, a[1] as f64, a[2] as f64)
}

pub fn capture(m: &Match) -> Frame {
    let mut p = Vec::with_capacity(14);
    let mut gaze = Vec::with_capacity(14);
    let mut roles = Vec::with_capacity(14);
    for t in 0..2 {
        for &q in &m.teams[t] {
            let s = &m.pl[q];
            p.push([s.pos.x, s.pos.y, s.pos.z, s.vel.x, s.vel.z, s.air as f32, if s.benched { 1.0 } else { 0.0 }, s.knew_at as f32]);
            gaze.push([s.gaze.x, s.gaze.y, s.gaze.z]);
            roles.push((s.role.clone(), s.zone_role.clone()));
        }
    }
    let d = &m.disc;
    let mp = |i: i64| match m.mark_pose.at(i) {
        Var::Str(s) => s.to_string(),
        _ => String::new(),
    };
    Frame {
        p, gaze, roles,
        d: [d.pos.x, d.pos.y, d.pos.z, d.vel.x, d.vel.y, d.vel.z, d.normal.x, d.normal.y, d.normal.z, d.time as f32],
        ph: m.phase, h: m.holder, rc: m.receiver, pv: [m.pivot.x, m.pivot.y, m.pivot.z], wb: m.windup_by, wk: m.windup_kind.clone(),
        wl: m.windup_left,
        c: [m.windups, m.fakes, m.layouts, m.jumps, m.interceptions, m.greatests, m.stats.get("throws", 0i64).i(), m.offence,
            m.is_pull as i64, m.score[0], m.score[1], m.dir[0], m.dir[1]],
        lb: m.layout_by, jb: m.jump_by, ab: m.air_by, al: m.air_left, st: m.stall, mp: [mp(0), mp(1)], clock: m.clock,
        leaps: m.leaps, leap_y: m.leap_catch_y, leap_lead: m.leap_lead, human: m.human, pending: m.pending.clone(),
    }
}

pub fn apply(m: &mut Match, f: &Frame, g: Option<&Frame>, u: f32) {
    let mut k = 0;
    for t in 0..2 {
        for q in m.teams[t].clone() {
            let a = f.p[k];
            let b = g.map_or(a, |g| g.p[k]);
            let s = &mut m.pl[q];
            s.pos = GV3::new(
                (a[0] + (b[0] - a[0]) * u) as f64, (a[1] + (b[1] - a[1]) * u) as f64, (a[2] + (b[2] - a[2]) * u) as f64,
            );
            s.vel = GV3::new(a[3] as f64, 0.0, a[4] as f64);
            s.air = a[5] as f64;
            s.benched = a[6] > 0.5;
            s.knew_at = a[7] as f64;
            s.role = f.roles[k].0.clone();
            s.zone_role = f.roles[k].1.clone();
            s.gaze = v3(f.gaze[k]);
            k += 1;
        }
    }
    let (d, d2) = (&f.d, g.map_or(&f.d, |g| &g.d));
    let l = |i: usize| d[i] + (d2[i] - d[i]) * u;
    m.disc.pos = GV3::new(l(0) as f64, l(1) as f64, l(2) as f64);
    m.disc.vel = GV3::new(d[3] as f64, d[4] as f64, d[5] as f64);
    let n = GV3::new(l(6) as f64, l(7) as f64, l(8) as f64);
    if n.length() > 1e-6 {
        m.disc.normal = n.normalized();
    }
    m.disc.time = d[9] as f64;
    m.phase = f.ph;
    m.holder = f.h;
    m.receiver = f.rc;
    m.pivot = v3(f.pv);
    m.windup_by = f.wb;
    m.windup_kind = f.wk.clone();
    m.windup_left = f.wl;
    m.pending = f.pending.clone();
    let c = &f.c;
    m.windups = c[0];
    m.fakes = c[1];
    m.layouts = c[2];
    m.jumps = c[3];
    m.interceptions = c[4];
    m.greatests = c[5];
    m.stats.set("throws", c[6]);
    m.offence = c[7];
    m.is_pull = c[8] == 1;
    m.score = vec![c[9], c[10]];
    m.dir = vec![c[11], c[12]];
    m.layout_by = f.lb;
    m.jump_by = f.jb;
    m.air_by = f.ab;
    m.air_left = f.al;
    m.stall = f.st;
    for i in 0..2 {
        m.mark_pose.set(i as i64, if f.mp[i].is_empty() { Var::Nil } else { Var::Str(f.mp[i].as_str().into()) });
    }
    m.clock = f.clock;
    m.leaps = f.leaps;
    m.leap_catch_y = f.leap_y;
    m.leap_lead = f.leap_lead;
    m.human = f.human;
}

fn var_json(v: &Var) -> serde_json::Value {
    use serde_json::Value as J;
    match v {
        Var::Bool(b) => J::Bool(*b),
        Var::Int(i) => J::from(*i),
        Var::Float(f) => J::from(*f),
        Var::Str(s) => J::String(s.to_string()),
        Var::Arr(a) => J::Array(a.0.borrow().iter().map(var_json).collect()),
        Var::Dict(d) => {
            let mut m = serde_json::Map::new();
            for (k, v) in d.items() {
                let k = match k {
                    Key::S(s) => s.to_string(),
                    Key::I(i) => i.to_string(),
                    _ => continue,
                };
                m.insert(k, var_json(&v));
            }
            J::Object(m)
        }
        _ => J::Null,
    }
}

fn json_var(j: &serde_json::Value) -> Var {
    use serde_json::Value as J;
    match j {
        J::Bool(b) => Var::Bool(*b),
        J::Number(n) => {
            if let Some(i) = n.as_i64() { Var::Int(i) } else { Var::Float(n.as_f64().unwrap_or(0.0)) }
        }
        J::String(s) => Var::Str(s.as_str().into()),
        J::Array(a) => Var::Arr(Arr::from_vec(a.iter().map(json_var).collect())),
        J::Object(o) => {
            let d = Dict::new();
            for (k, v) in o {
                d.set(k.as_str(), json_var(v));
            }
            Var::Dict(d)
        }
        J::Null => Var::Nil,
    }
}

pub fn cast(m: &Match, at: usize) -> serde_json::Value {
    let players: Vec<Vec<serde_json::Value>> = (0..2)
        .map(|t| m.teams[t].iter().map(|&q| serde_json::json!([m.pl[q].number, m.pl[q].height, m.pl[q].lefty, m.pl[q].quick, m.pl[q].endurance])).collect())
        .collect();
    serde_json::json!({"at": at, "pickup": m.pickup, "line_on": var_json(&Var::Arr(m.line_on.clone())),
        "squad_on": var_json(&Var::Arr(m.squad_on.clone())), "squads": var_json(&Var::Arr(m.squads.clone())), "players": players})
}

pub fn apply_cast(m: &mut Match, c: &serde_json::Value) {
    m.pickup = c["pickup"].as_bool().unwrap_or(false);
    if let Var::Arr(a) = json_var(&c["line_on"]) {
        m.line_on = a;
    }
    if let Var::Arr(a) = json_var(&c["squad_on"]) {
        m.squad_on = a;
    }
    if let Var::Arr(a) = json_var(&c["squads"]) {
        m.squads = a;
    }
    for t in 0..2 {
        for (i, q) in m.teams[t].clone().into_iter().enumerate() {
            let a = &c["players"][t][i];
            m.pl[q].number = a[0].as_i64().unwrap_or(0);
            m.pl[q].height = a[1].as_f64().unwrap_or(1.7) as f32 as f64;
            m.pl[q].lefty = a[2].as_bool().unwrap_or(false);
            m.pl[q].quick = a[3].as_f64().unwrap_or(vu_sim::qualities::AVERAGE);
            m.pl[q].endurance = a[4].as_f64().unwrap_or(vu_sim::qualities::AVERAGE);
        }
    }
    m.pickup_changes += 1;
    m.line_changes += 1;
}

#[derive(Default)]
pub struct GameRec {
    pub on: bool,
    pub frames: Vec<Frame>,
    pub casts: Vec<serde_json::Value>,
    pub header: serde_json::Map<String, serde_json::Value>,
    tick: u64,
    cast_key: String,
    pub stats0: Vec<(String, i64)>,
}

fn stats_of(m: &Match) -> Vec<(String, i64)> {
    m.stats.items().into_iter().filter_map(|(k, v)| match (k, v) {
        (Key::S(k), Var::Int(i)) => Some((k.to_string(), i)),
        _ => None,
    }).collect()
}

fn now_stamp() -> String {
    let out = std::process::Command::new("date").arg("+%Y-%m-%d %H:%M:%S").output().ok();
    out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "1970-01-01 00:00:00".into())
}

impl GameRec {
    pub fn begin(&mut self, m: &mut Match, mode: &str, who: &str) {
        self.frames.clear();
        self.casts.clear();
        self.tick = 0;
        self.cast_key.clear();
        self.stats0 = stats_of(m);
        m.pstats = Dict::new();
        m.point_log = Arr::new();
        let w = m.wind_base;
        let wind = if w.length() > 0.1 { format!("{:.0} m/s", w.length()) } else { "no wind".to_string() };
        let g = m.game_to();
        self.header = serde_json::json!({"version": 2, "date": now_stamp(), "mode": mode, "names": m.names, "who": who, "game_to": g,
            "rate": RATE, "wind": wind, "defence": m.defence}).as_object().cloned().unwrap();
        self.on = true;
    }

    pub fn tick(&mut self, m: &Match) {
        if !self.on {
            return;
        }
        let key = format!("{} {} {} {} {}", m.pickup, var_json(&Var::Arr(m.line_on.clone())), var_json(&Var::Arr(m.squad_on.clone())), m.pickup_changes, m.line_changes);
        if key != self.cast_key {
            self.cast_key = key;
            self.casts.push(cast(m, self.frames.len()));
        }
        self.tick += 1;
        if self.tick % EVERY == 0 {
            self.frames.push(capture(m));
        }
    }

    pub fn length(&self) -> f64 {
        self.frames.len() as f64 / RATE
    }

    pub fn save(&mut self, m: &mut Match, dir: &Path, finished: bool) -> String {
        if !self.on {
            return String::new();
        }
        self.on = false;
        if self.length() < MIN_TIME || dir.as_os_str().is_empty() {
            return String::new();
        }
        if std::fs::create_dir_all(dir).is_err() {
            return String::new();
        }
        self.header.insert("finished".into(), finished.into());
        self.header.insert("score".into(), serde_json::json!(m.score));
        self.header.insert("length".into(), self.length().into());
        let date = self.header["date"].as_str().unwrap_or("").to_string();
        let stamp: String = date.replace([':', '-'], "").replace(' ', "_").chars().take(13).collect();
        let base = format!("{}_{}_{}-{}_{}", stamp, self.header["mode"].as_str().unwrap_or(""), m.score[0], m.score[1], if finished { "final" } else { "unfinished" });
        let path = dir.join(format!("{base}.{EXT}"));
        if write_file(&path, &self.header, &self.casts, &self.frames).is_err() {
            return String::new();
        }
        let _ = std::fs::write(dir.join(format!("{base}.txt")), self.summary(m));
        path.to_string_lossy().into_owned()
    }

    pub fn summary(&self, m: &mut Match) -> String {
        let st = stats_of(m);
        let d = |k: &str| -> i64 {
            st.iter().find(|(a, _)| a == k).map_or(0, |x| x.1) - self.stats0.iter().find(|(a, _)| a == k).map_or(0, |x| x.1)
        };
        let n = m.names.clone();
        let h = &self.header;
        let mut l: Vec<String> = Vec::new();
        l.push(format!("ULTIMATE: {} {} - {} {}{}", n[0], m.score[0], m.score[1], n[1], if h.get("finished").and_then(|v| v.as_bool()).unwrap_or(false) { "" } else { "  (left unfinished)" }));
        l.push(format!("{}, {}, game to {}, {}; {}", capitalize(h["mode"].as_str().unwrap_or("")), h["date"].as_str().unwrap_or(""), h["game_to"].as_i64().unwrap_or(0), h["wind"].as_str().unwrap_or(""), h["who"].as_str().unwrap_or("")));
        let secs = self.length() as i64;
        l.push(format!("Played: {}:{:02}", secs / 60, secs % 60));
        l.push(String::new());
        l.push("POINTS".into());
        for i in 0..m.point_log.len() as i64 {
            if let Var::Dict(e) = m.point_log.at(i) {
                let len_s = (e.at("end").f() - e.at("start").f()) as i64;
                let sc = e.at("score").arr();
                l.push(format!("  {:2}. {:<8} {:2}-{:<2}  #{} from #{}   {}:{:02}, {} throws, {} turnovers{}", i + 1, n[e.at("team").i() as usize],
                    sc.at(0).i(), sc.at(1).i(), e.at("by").i(), e.at("from").i(), len_s / 60, len_s % 60, e.at("throws").i(), e.at("turnovers").i(),
                    match e.get("play", "") { Var::Str(s) if !s.is_empty() => format!("   ({s})"), _ => String::new() }));
            }
        }
        l.push(String::new());
        l.push(format!("TEAMS{}{:<10}{:<10}", " ".repeat(25), n[0], n[1]));
        for (name, key) in [("Goals", "goals"), ("Throws", "throws"), ("Turnovers", "t_team"), ("Long throws (30 m+)", "len_long"), ("Distance pulls", "pull_distance"), ("Rolling pulls", "pull_roll")] {
            let k = |t: usize| if key == "len_long" { format!("len{t}_long") } else if key == "pull_distance" || key == "pull_roll" { format!("{key}{t}") } else { format!("{key}{t}") };
            l.push(format!("  {:<28}{:<10}{:<10}", name, d(&k(0)), d(&k(1))));
        }
        let (mut comp, mut blocks) = ([0i64; 2], [0i64; 2]);
        for (k, v) in m.pstats.items() {
            if let (Key::S(k), Var::Dict(e)) = (k, v) {
                let t: usize = k.split('#').next().and_then(|x| x.parse().ok()).unwrap_or(0);
                comp[t.min(1)] += e.get("completions", 0i64).i();
                blocks[t.min(1)] += e.get("blocks", 0i64).i();
            }
        }
        let thr = [d("throws0"), d("throws1")];
        l.push(format!("  {:<28}{:<10}{:<10}", "Completed", format!("{} ({}%)", comp[0], 100 * comp[0] / thr[0].max(1)), format!("{} ({}%)", comp[1], 100 * comp[1] / thr[1].max(1))));
        l.push(format!("  {:<28}{:<10}{:<10}", "Blocks (D)", blocks[0], blocks[1]));
        for t in 0..2usize {
            l.push(String::new());
            l.push(format!("{} PLAYERS        goals assists catches throws completed turnovers drops blocks big-plays", n[t].to_uppercase()));
            let mut keys: Vec<(i64, Dict)> = Vec::new();
            for (k, v) in m.pstats.items() {
                if let (Key::S(k), Var::Dict(e)) = (k, v) {
                    let mut it = k.split('#');
                    if it.next().and_then(|x| x.parse::<usize>().ok()) == Some(t) {
                        keys.push((it.next().and_then(|x| x.parse().ok()).unwrap_or(0), e));
                    }
                }
            }
            keys.sort_by_key(|k| k.0);
            for (num, e) in keys {
                let g = |s: &str| e.get(s, 0i64).i();
                l.push(format!("  #{:<14} {:5} {:7} {:7} {:6} {:9} {:9} {:5} {:6} {:9}", num, g("goals"), g("assists"), g("catches"), g("throws"), g("completions"), g("turnovers") + g("stalled"), g("drops"), g("blocks"), g("big plays")));
            }
        }
        l.join("\n") + "\n"
    }
}

fn w32(o: &mut Vec<u8>, v: f32) {
    o.extend_from_slice(&v.to_le_bytes());
}
fn wi(o: &mut Vec<u8>, v: i64) {
    o.extend_from_slice(&v.to_le_bytes());
}
fn wo(o: &mut Vec<u8>, v: Option<PId>) {
    wi(o, v.map_or(-1, |x| x as i64));
}
fn ws(o: &mut Vec<u8>, s: &str) {
    wi(o, s.len() as i64);
    o.extend_from_slice(s.as_bytes());
}

fn write_file(path: &Path, header: &serde_json::Map<String, serde_json::Value>, casts: &[serde_json::Value], frames: &[Frame]) -> std::io::Result<()> {
    let mut o: Vec<u8> = Vec::new();
    o.extend_from_slice(b"VUG2");
    ws(&mut o, &serde_json::Value::Object(header.clone()).to_string());
    ws(&mut o, &serde_json::Value::Array(casts.to_vec()).to_string());
    wi(&mut o, frames.len() as i64);
    for f in frames {
        for p in &f.p {
            for v in p {
                w32(&mut o, *v);
            }
        }
        for g in &f.gaze {
            for v in g {
                w32(&mut o, *v);
            }
        }
        for (a, b) in &f.roles {
            ws(&mut o, a);
            ws(&mut o, b);
        }
        for v in f.d.iter().chain(f.pv.iter()) {
            w32(&mut o, *v);
        }
        wi(&mut o, f.ph);
        for q in [f.h, f.rc, f.wb, f.lb, f.jb, f.ab, f.human] {
            wo(&mut o, q);
        }
        ws(&mut o, &f.wk);
        for v in [f.wl, f.al, f.st, f.clock, f.leap_y, f.leap_lead] {
            o.extend_from_slice(&v.to_le_bytes());
        }
        for v in f.c {
            wi(&mut o, v);
        }
        wi(&mut o, f.leaps);
        ws(&mut o, &f.mp[0]);
        ws(&mut o, &f.mp[1]);
    }
    std::fs::File::create(path)?.write_all(&o)
}

struct Rd<'a>(&'a [u8], usize);
impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let s = self.0.get(self.1..self.1 + n)?;
        self.1 += n;
        Some(s)
    }
    fn f32(&mut self) -> Option<f32> {
        Some(f32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn f64(&mut self) -> Option<f64> {
        Some(f64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn i(&mut self) -> Option<i64> {
        Some(i64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn o(&mut self) -> Option<Option<PId>> {
        let v = self.i()?;
        Some(if v < 0 { None } else { Some(v as usize) })
    }
    fn s(&mut self) -> Option<String> {
        let n = self.i()? as usize;
        Some(String::from_utf8_lossy(self.take(n)?).into_owned())
    }
}

pub struct Game {
    pub header: serde_json::Value,
    pub casts: Vec<serde_json::Value>,
    pub frames: Vec<Frame>,
}

pub fn load_file(path: &Path) -> Option<Game> {
    let mut b = Vec::new();
    std::fs::File::open(path).ok()?.read_to_end(&mut b).ok()?;
    if b.get(..4)? != b"VUG2" {
        return None;
    }
    let mut r = Rd(&b, 4);
    let header: serde_json::Value = serde_json::from_str(&r.s()?).ok()?;
    let casts: Vec<serde_json::Value> = serde_json::from_str(&r.s()?).ok()?;
    let n = r.i()? as usize;
    let mut frames = Vec::with_capacity(n);
    for _ in 0..n {
        let mut p = Vec::new();
        for _ in 0..14 {
            let mut a = [0f32; 8];
            for v in a.iter_mut() {
                *v = r.f32()?;
            }
            p.push(a);
        }
        let mut gaze = Vec::new();
        for _ in 0..14 {
            gaze.push([r.f32()?, r.f32()?, r.f32()?]);
        }
        let mut roles = Vec::new();
        for _ in 0..14 {
            roles.push((r.s()?, r.s()?));
        }
        let mut d = [0f32; 10];
        for v in d.iter_mut() {
            *v = r.f32()?;
        }
        let pv = [r.f32()?, r.f32()?, r.f32()?];
        let ph = r.i()?;
        let (h, rc, wb, lb, jb, ab, human) = (r.o()?, r.o()?, r.o()?, r.o()?, r.o()?, r.o()?, r.o()?);
        let wk = r.s()?;
        let (wl, al, st, clock, leap_y, leap_lead) = (r.f64()?, r.f64()?, r.f64()?, r.f64()?, r.f64()?, r.f64()?);
        let mut c = [0i64; 13];
        for v in c.iter_mut() {
            *v = r.i()?;
        }
        let leaps = r.i()?;
        let mp = [r.s()?, r.s()?];
        frames.push(Frame { p, gaze, roles, d, ph, h, rc, pv, wb, wk, wl, c, lb, jb, ab, al, st, mp, clock, leaps, leap_y, leap_lead, human, pending: None });
    }
    (frames.len() >= 2).then_some(Game { header, casts, frames })
}

pub fn list(dir: &Path) -> Vec<(String, String)> {
    let Ok(rd) = std::fs::read_dir(dir) else { return vec![] };
    let mut names: Vec<String> = rd.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(&format!(".{EXT}"))).collect();
    names.sort();
    names.reverse();
    names.into_iter().map(|n| {
        let base = n.trim_end_matches(&format!(".{EXT}")).to_string();
        let bits: Vec<&str> = base.split('_').collect();
        let line = if bits.len() >= 5 && bits[0].len() >= 8 && bits[1].len() >= 4 {
            let d = bits[0];
            format!("{}-{}-{} {}:{}   {}   {}{}", &d[..4], &d[4..6], &d[6..8], &bits[1][..2], &bits[1][2..4], bits[2], bits[3], if bits[4] == "final" { "" } else { "  (unfinished)" })
        } else {
            base.clone()
        };
        (dir.join(&n).to_string_lossy().into_owned(), line)
    }).collect()
}

pub struct Watch {
    pub game: Game,
    pub t: f64,
    pub speed: f64,
    pub paused: bool,
    cast_i: i64,
    keep: Keep,
    pub note: String,
}

struct Keep {
    human_team: i64,
    human_team2: i64,
    cast: serde_json::Value,
    names: Vec<String>,
    cam: usize,
}

impl Ui {
    pub fn rec_begin(&mut self, c: &mut Ctx, mode: &str) {
        let who = who_line(&c.sim.m);
        self.rec.begin(&mut c.sim.m, mode, &who);
    }

    pub fn rec_end(&mut self, c: &mut Ctx, finished: bool) {
        if !self.rec.on {
            return;
        }
        self.rec.header.insert("who".into(), who_line(&c.sim.m).into());
        let dir = std::path::PathBuf::from(menu::save_dir(c));
        let save = c.h.s.save_games;
        let path = if save { self.rec.save(&mut c.sim.m, &dir, finished) } else { String::new() };
        self.rec.on = false;
        if !path.is_empty() {
            self.say(&format!("Game saved: {} (.{EXT}, .txt)", path.trim_end_matches(&format!(".{EXT}"))));
        }
    }

    pub fn start_watch(&mut self, c: &mut Ctx, path: &str) {
        let Some(g) = load_file(Path::new(path)) else {
            self.menu.note = format!("Could not read {}", Path::new(path).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default());
            return;
        };
        let m = &mut c.sim.m;
        m.finish_tasks();
        let keep = Keep { human_team: m.human_team, human_team2: m.human_team2, cast: cast(m, 0), names: m.names.clone(), cam: c.cam.mode };
        m.human_team = -1;
        m.human_team2 = -1;
        m.huddle_open = false;
        m.pull_aiming = false;
        if let Some(n) = g.header["names"].as_array() {
            m.names = n.iter().map(|x| x.as_str().unwrap_or("").to_string()).collect();
        }
        self.want_scene = Some(g.header["mode"].as_str() == Some("pickup"));
        menu::set_cam(c, "above");
        self.menu.show_main();
        self.close_menu(c);
        self.watch = Some(Watch { game: g, t: 0.0, speed: 1.0, paused: false, cast_i: -1, keep, note: String::new() });
        self.watch_step(c, 0.0);
    }

    pub fn stop_watch(&mut self, c: &mut Ctx) {
        let Some(w) = self.watch.take() else { return };
        let m = &mut c.sim.m;
        apply_cast(m, &w.keep.cast);
        m.names = w.keep.names;
        m.human_team = w.keep.human_team;
        m.human_team2 = w.keep.human_team2;
        m.pickup = false;
        self.want_scene = Some(false);
        m.start_practice("", 1);
        m.score = vec![0, 0];
        m.start_point(1);
        c.cam.mode = w.keep.cam;
    }

    pub fn watch_step(&mut self, c: &mut Ctx, real_dt: f64) {
        let Some(w) = self.watch.as_mut() else { return };
        if c.h.pad.paused {
            return;
        }
        let n = w.game.frames.len();
        let end = (n - 1) as f64 / RATE;
        if !w.paused {
            w.t += real_dt * w.speed;
        }
        if w.t >= end {
            w.t = end;
            w.paused = true;
        }
        w.t = w.t.max(0.0);
        let x = (w.t * RATE).min(n as f64 - 1.001);
        let i = x as usize;
        let mut ci = -1i64;
        for (k, cs) in w.game.casts.iter().enumerate() {
            if cs["at"].as_u64().unwrap_or(0) as usize <= i {
                ci = k as i64;
            }
        }
        if ci != w.cast_i && ci >= 0 {
            w.cast_i = ci;
            apply_cast(&mut c.sim.m, &w.game.casts[ci as usize]);
        }
        apply(&mut c.sim.m, &w.game.frames[i], Some(&w.game.frames[i + 1]), (x - i as f64) as f32);
        let (t, e) = (w.t as i64, end as i64);
        w.note = format!("WATCHING  {}   {}:{:02} / {}:{:02}   x{}{}      A pause  ·  ◀ ▶ 10 s  ·  ▲ ▼ speed  ·  B back",
            w.game.header["date"].as_str().unwrap_or("").chars().take(16).collect::<String>(), t / 60, t % 60, e / 60, e % 60, w.speed,
            if w.paused { "   PAUSED" } else { "" });
        c.sim.pose_only();
    }
}

fn who_line(m: &Match) -> String {
    if m.two_players() {
        format!("two players: {} and {}", m.names[m.human_team.max(0) as usize], m.names[m.human_team2.max(0) as usize])
    } else if m.human_team >= 0 {
        format!("you played {}", m.names[m.human_team as usize])
    } else {
        "the computer on both sides".into()
    }
}

pub fn watch_input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    let (b, k) = match ev {
        MenuEv::Btn { index, .. } => (index, -1),
        MenuEv::Key { code, .. } => (-1, code),
        _ => return,
    };
    let Some(w) = ui.watch.as_mut() else { return };
    let end = (w.game.frames.len() - 1) as f64 / RATE;
    if b == jb::A || k == KEY_SPACE {
        w.paused = !w.paused;
        if !w.paused && w.t >= end {
            w.t = 0.0;
        }
    } else if b == jb::DPAD_LEFT || k == KEY_LEFT {
        w.t -= WATCH_SKIP;
    } else if b == jb::DPAD_RIGHT || k == KEY_RIGHT {
        w.t += WATCH_SKIP;
    } else if b == jb::DPAD_UP || k == KEY_UP {
        let i = WATCH_SPEEDS.iter().position(|s| *s == w.speed).unwrap_or(2);
        w.speed = WATCH_SPEEDS[(i + 1).min(WATCH_SPEEDS.len() - 1)];
    } else if b == jb::DPAD_DOWN || k == KEY_DOWN {
        let i = WATCH_SPEEDS.iter().position(|s| *s == w.speed).unwrap_or(2);
        w.speed = WATCH_SPEEDS[i.saturating_sub(1)];
    } else if b == jb::B || k == KEY_BACKSPACE {
        ui.stop_watch(c);
        ui.open_menu(c);
    } else if b == jb::START || k == KEY_ESCAPE {
        ui.open_menu(c);
    } else if b == jb::BACK || k == KEY_C {
        c.cam.mode = (c.cam.mode + 1) % crate::camera::CAMERAS.len();
    }
}

pub const KEEP: f64 = 12.0;
pub const BEFORE: f64 = 0.8;
pub const AFTER: f64 = 1.2;
pub const LONGEST: f64 = 6.0;
pub const SHORTEST: f64 = 2.0;
pub const ANGLES: [(&str, f64); 3] = [("END ZONE CAMERA", 0.8), ("SIDELINE", 0.55), ("REVERSE ANGLE", 0.45)];
pub const RATES: [f64; 3] = [1.0, 0.5, 0.25];
pub const SEEK: f64 = 1.0;
pub const HOLD: f64 = 0.3;
pub const DISSOLVE: f64 = 0.27;
pub const GOAL_AT: f64 = 1.3;
const RP_WIDE: f32 = 2.2;

#[derive(Clone)]
pub struct Clip {
    pub frames: Vec<Frame>,
    pub end: usize,
    pub by: Option<PId>,
    pub spot: GV3,
    pub dir: i64,
    pub kind: String,
    pub score: f64,
    pub st: i64,
}

#[derive(Default)]
pub struct Replay {
    pub frames: VecDeque<Frame>,
    pub playing: bool,
    pub angle: usize,
    pub n_angles: usize,
    pub cursor: f64,
    pub clip_from: usize,
    pub clip_to: usize,
    pub end_at: usize,
    pub hold_left: f64,
    pub trans: bool,
    pub trans_t: f64,
    pub due: String,
    pub key_spot: GV3,
    pub key_player: Option<PId>,
    pub throw_from: GV3,
    pub dir: i64,
    pub paused: bool,
    pub rate_i: usize,
    pub manual: Option<usize>,
    live: Option<Frame>,
    last_phase: i64,
    last_practice: String,
    after_n: u64,
    pub label: String,
    pub best_clip: Option<Clip>,
    pending: Vec<(u64, Dict)>,
    total: u64,
    hl_seen: i64,
    goal_shown: bool,
    live_frames: Option<VecDeque<Frame>>,
    look: Vec3,
    half: f32,
    pub wait: bool,
    pub need_change: bool,
    pub rewound: bool,
    pub finished: bool,
}

impl Replay {
    pub fn record(&mut self, m: &mut Match) {
        if m.practice != self.last_practice {
            self.frames.clear();
        }
        self.last_practice = m.practice.clone();
        if m.practice.is_empty() {
            self.record_match(m);
            return;
        }
        if self.last_phase == Phase::GOAL && m.phase != Phase::GOAL {
            self.frames.clear();
        }
        self.last_phase = m.phase;
        self.after_n = if m.phase == Phase::GOAL { self.after_n + 1 } else { 0 };
        if self.after_n > ((AFTER + 0.5) / DT) as u64 {
            return;
        }
        self.frames.push_back(capture(m));
        if self.frames.len() > (KEEP / DT) as usize {
            self.frames.pop_front();
        }
    }

    fn record_match(&mut self, m: &mut Match) {
        if m.phase == Phase::LINE_UP && self.last_phase != Phase::LINE_UP {
            self.frames.clear();
            self.best_clip = None;
            self.pending.clear();
            self.goal_shown = false;
        }
        self.last_phase = m.phase;
        self.frames.push_back(capture(m));
        self.total += 1;
        if self.frames.len() > (KEEP / DT) as usize {
            self.frames.pop_front();
        }
        if m.highlight_n > self.hl_seen {
            for i in 0..m.highlights.len() as i64 {
                if let Var::Dict(h) = m.highlights.at(i) {
                    if h.at("n").i() > self.hl_seen {
                        self.pending.push((self.total - 1, h));
                    }
                }
            }
            self.hl_seen = m.highlight_n;
        }
        let after = (AFTER / DT) as u64;
        while !self.pending.is_empty() && self.total - 1 - self.pending[0].0 >= after {
            let pe = self.pending.remove(0);
            self.cut(pe);
        }
    }

    fn cut(&mut self, pe: (u64, Dict)) {
        let h = pe.1;
        if let Some(b) = &self.best_clip {
            if h.at("score").f() < b.score {
                return;
            }
        }
        let e = pe.0 as i64 - (self.total as i64 - self.frames.len() as i64);
        if e < 1 || e >= self.frames.len() as i64 {
            return;
        }
        let e = e as usize;
        let mut st: i64 = -1;
        for i in (1..=e).rev() {
            if self.frames[i].c[0] != self.frames[i - 1].c[0] {
                st = i as i64;
                break;
            }
        }
        let from = if st >= 0 { st - (BEFORE / DT) as i64 } else { e as i64 - (SHORTEST / DT) as i64 };
        let from = from.clamp((e as i64 - (LONGEST / DT) as i64).max(0), e as i64) as usize;
        let to = (self.frames.len() - 1).min(e + (AFTER / DT) as usize);
        let spot = match h.at("spot") {
            Var::V3(v) => v,
            _ => GV3::ZERO,
        };
        self.best_clip = Some(Clip {
            frames: self.frames.iter().skip(from).take(to + 1 - from).cloned().collect(), end: e - from, by: h.at("by").p(), spot,
            dir: h.at("dir").i(), kind: h.at("kind").s().to_string(), score: h.at("score").f(), st: if st >= from as i64 { st - from as i64 } else { -1 },
        });
    }

    pub fn can_start_goal(&self, m: &Match) -> bool {
        !self.playing && m.practice.is_empty() && m.phase == Phase::GOAL && !self.goal_shown && self.pending.is_empty()
            && self.best_clip.as_ref().is_some_and(|b| b.score >= vu_sim::match_::consts::OUTSTANDING)
    }

    pub fn start_goal(&mut self, m: &mut Match, angles: usize) -> bool {
        if !self.can_start_goal(m) {
            return false;
        }
        let b = self.best_clip.clone().unwrap();
        self.n_angles = angles;
        self.goal_shown = true;
        self.live_frames = Some(std::mem::take(&mut self.frames));
        self.frames = b.frames.iter().cloned().collect();
        self.clip_from = 0;
        self.clip_to = self.frames.len() - 1;
        self.end_at = b.end;
        self.key_spot = b.spot;
        self.key_player = b.by;
        self.dir = b.dir;
        self.throw_from = b.spot;
        if b.st >= 0 {
            let f = &self.frames[b.st as usize];
            if let Some(w) = f.wb {
                let k = wk_index(m, w);
                self.throw_from = GV3::new(f.p[k][0] as f64, f.p[k][1] as f64, f.p[k][2] as f64);
            }
        }
        self.label = match b.by {
            Some(p) => format!("{}  #{}", b.kind, m.pl[p].number),
            None => b.kind.clone(),
        };
        self.begin(m);
        true
    }

    fn begin(&mut self, m: &Match) {
        self.live = Some(capture(m));
        self.playing = true;
        self.paused = false;
        self.rate_i = 0;
        self.manual = None;
        self.angle = 0;
        self.cursor = 0.0;
        self.hold_left = HOLD;
        self.trans = false;
        self.due = "in".into();
        self.change(m);
    }

    pub fn can_start(&self, m: &Match, asked: bool) -> bool {
        if asked && m.practice.is_empty() {
            return !self.playing && self.frames.len() > 30;
        }
        !self.playing && !m.practice.is_empty() && m.phase == Phase::GOAL && self.frames.len() > 30
    }

    pub fn start(&mut self, m: &mut Match, asked: bool, angles: usize) -> bool {
        if !self.can_start(m, asked) {
            return false;
        }
        self.n_angles = angles;
        let mut e = self.frames.len() - 1;
        while e > 0 && self.frames[e].ph == Phase::GOAL {
            e -= 1;
        }
        if self.frames[e].ph == Phase::GOAL {
            return false;
        }
        self.end_at = e;
        let mut s: i64 = -1;
        for i in (1..=e).rev() {
            if self.frames[i].c[0] != self.frames[i - 1].c[0] {
                s = i as i64;
                break;
            }
        }
        let from = if s >= 0 { s - (BEFORE / DT) as i64 } else { e as i64 - (SHORTEST / DT) as i64 };
        self.clip_from = from.clamp((e as i64 - (LONGEST / DT) as i64).max(0), e as i64) as usize;
        self.clip_to = (self.frames.len() - 1).min(e + (AFTER / DT) as usize);
        let at_end = self.frames[e].clone();
        self.key_spot = GV3::new(at_end.d[0] as f64, at_end.d[1] as f64, at_end.d[2] as f64);
        self.dir = m.dir[at_end.c[7].clamp(0, 1) as usize];
        self.throw_from = self.key_spot;
        if s >= 0 {
            if let Some(w) = self.frames[s as usize].wb {
                let k = wk_index(m, w);
                let f = &self.frames[s as usize];
                self.throw_from = GV3::new(f.p[k][0] as f64, f.p[k][1] as f64, f.p[k][2] as f64);
            }
        }
        self.key_player = self.frames[self.clip_to].h;
        if self.key_player.is_none() {
            let mut best = 1e9f32;
            let last = &self.frames[self.clip_to];
            let mut k = 0;
            for t in 0..2 {
                for &p in &m.teams[t] {
                    let q = last.p[k];
                    let d = ((q[0] - self.key_spot.x).powi(2) + (q[2] - self.key_spot.z).powi(2)).sqrt();
                    if q[6] < 0.5 && d < best {
                        best = d;
                        self.key_player = Some(p);
                    }
                    k += 1;
                }
            }
        }
        self.label.clear();
        self.begin(m);
        true
    }

    pub fn stop(&mut self, m: &Match) {
        if self.playing && self.due != "out" {
            self.due = "out".into();
            self.change(m);
        }
    }

    fn change(&mut self, m: &Match) {
        let _ = m;
        self.need_change = true;
    }

    pub fn speed(&self) -> f64 {
        ANGLES[self.angle.min(2)].1 * RATES[self.rate_i.min(RATES.len() - 1)]
    }
    pub fn view(&self) -> usize {
        self.manual.unwrap_or(self.angle.min(2))
    }
    pub fn angle_name(&self) -> &'static str {
        if self.view() >= 3 { "YOUR EYES" } else { ANGLES[self.view()].0 }
    }
    pub fn next_view(&mut self, eyes: bool) {
        let n = if eyes { 4 } else { 3 };
        self.manual = Some((self.view() + 1) % n);
    }
    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }
    pub fn slower(&mut self, by: i64) {
        self.rate_i = (self.rate_i as i64 + by).clamp(0, RATES.len() as i64 - 1) as usize;
    }
    pub fn seek(&mut self, secs: f64) {
        let end = (self.clip_to.saturating_sub(self.clip_from)) as f64 * DT;
        self.cursor = (self.cursor + secs).clamp(0.0, end);
        self.hold_left = HOLD;
    }
    pub fn progress(&self) -> f32 {
        (self.cursor / (((self.clip_to - self.clip_from) as f64 * DT).max(0.01))).clamp(0.0, 1.0) as f32
    }

    pub fn update(&mut self, m: &mut Match, real_dt: f64) {
        if self.trans {
            self.trans_t += real_dt;
            if self.trans_t >= DISSOLVE {
                self.trans = false;
            }
        }
        if self.need_change {
            self.need_change = false;
            match self.due.as_str() {
                "in" | "next" => {
                    if self.due == "next" {
                        self.angle += 1;
                    }
                    self.cursor = 0.0;
                    self.hold_left = HOLD;
                    let f = self.frames[self.clip_from].clone();
                    apply(m, &f, None, 0.0);
                    self.rewound = true;
                }
                _ => {
                    if let Some(l) = self.live.take() {
                        apply(m, &l, None, 0.0);
                    }
                    self.finished = true;
                    self.playing = false;
                    if let Some(f) = self.live_frames.take() {
                        self.frames = f;
                    }
                }
            }
            self.due.clear();
            self.trans = true;
            self.trans_t = 0.0;
            return;
        }
        if !self.playing {
            return;
        }
        let n = self.clip_to - self.clip_from;
        let i = ((self.cursor / DT) as usize).min(n);
        let f = self.frames[self.clip_from + i].clone();
        apply(m, &f, None, 0.0);
        if self.paused {
        } else if self.cursor < n as f64 * DT {
            self.cursor += real_dt * self.speed();
        } else {
            self.hold_left -= real_dt;
            if self.hold_left <= 0.0 {
                self.due = if self.angle + 1 < self.n_angles.min(3) { "next".into() } else { "out".into() };
                self.need_change = true;
            }
        }
    }

    fn target(m: &Match) -> Vec3 {
        if let Some(h) = m.holder {
            return crate::sim::gd(m.pl[h].pos) + Vec3::new(0.0, 1.1, 0.0);
        }
        let d = m.disc.pos;
        Vec3::new(d.x, d.y.clamp(0.6, 3.5), d.z)
    }

    pub fn camera(&mut self, m: &mut Match, dt: f32) -> ([f32; 3], [f32; 3], f32) {
        let mut look = Self::target(m);
        let mut sep = 0.0f32;
        let kp = self.key_player.map(|p| crate::sim::gd(m.pl[p].pos) + Vec3::new(0.0, 1.0, 0.0));
        if let Some(kp) = kp {
            sep = Vec2::new(kp.x - look.x, kp.z - look.z).length();
            look = look.lerp(kp, 0.5);
        }
        let ease = 1.0 - (-5.0 * dt).exp();
        self.look = if self.look == Vec3::ZERO { look } else { self.look.lerp(look, ease) };
        let mut aim = self.look;
        let d = self.dir as f32;
        let (hl, hw) = (vu_sim::field::HALF_L as f32, vu_sim::field::HALF_W as f32);
        let ks = Vec3::new(self.key_spot.x, self.key_spot.y, self.key_spot.z);
        let tf = Vec3::new(self.throw_from.x, self.throw_from.y, self.throw_from.z);
        let (pos, least);
        if self.view() >= 3 {
            if let Some(p) = crate::headset::mine().filter(|&p| p < m.pl.len()).or_else(|| crate::headset::eyes_of(m)) {
                let eye = crate::camera::CameraRig::eye(m, p);
                let (yaw, pitch) = crate::headset::look_at(eye, look);
                let pose = crate::headset::eye_pose(eye, yaw, pitch);
                let (a, b) = (pose.pos, pose.target);
                return ([a.x, a.y, a.z], [b.x, b.y, b.z], pose.fov);
            }
        }
        match self.view().min(2) {
            0 => {
                pos = Vec3::new(d * (hl + 10.0), 14.0, (ks.z * 0.4).clamp(-8.0, 8.0));
                least = 6.0;
            }
            1 => {
                pos = Vec3::new((tf.x + ks.x) * 0.5, 1.8, hw + 1.0);
                least = 2.8;
                if let Some(k) = kp {
                    aim = self.look.lerp(k, 0.8);
                }
                sep *= 0.15;
            }
            _ => {
                pos = Vec3::new(ks.x - d * 14.0, 4.0, -(hw + 4.0));
                let w = smoothstep(0.6, 0.95, self.progress());
                if let Some(k) = kp {
                    aim = aim.lerp(k, w);
                }
                least = 3.0 + (1.5 - 3.0) * w;
                sep *= 0.25 * (1.0 - w);
            }
        }
        let want = (sep * 0.32 + 1.2).clamp(least, 12.0) * RP_WIDE;
        self.half = if self.half <= 0.0 { want } else { self.half + (want - self.half) * ease };
        let dist = pos.distance(aim).max(1.0);
        let fov = (2.0 * (self.half / dist).atan()).to_degrees().clamp(6.0, 50.0);
        ([pos.x, pos.y, pos.z], [aim.x, aim.y, aim.z], fov)
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn wk_index(m: &Match, p: PId) -> usize {
    let mut k = 0;
    for t in 0..2 {
        for &q in &m.teams[t] {
            if q == p {
                return k;
            }
            k += 1;
        }
    }
    0
}

pub fn replay_input(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    let (b, k) = match ev {
        MenuEv::Btn { index, .. } => (index, -1),
        MenuEv::Key { code, .. } => (-1, code),
        _ => return,
    };
    if k == KEY_R || k == KEY_ESCAPE || b == jb::B || b == jb::RIGHT_STICK {
        ui.replay.stop(&c.sim.m);
    } else if k == KEY_SPACE || b == jb::A {
        ui.replay.toggle_pause();
    } else if k == KEY_LEFT || b == jb::DPAD_LEFT {
        ui.replay.seek(-SEEK);
    } else if k == KEY_RIGHT || b == jb::DPAD_RIGHT {
        ui.replay.seek(SEEK);
    } else if k == KEY_UP || b == jb::DPAD_UP {
        ui.replay.slower(1);
    } else if k == KEY_DOWN || b == jb::DPAD_DOWN {
        ui.replay.slower(-1);
    } else if b == jb::BACK || k == KEY_C {
        let eyes = crate::headset::mine().is_some() || crate::headset::eyes_of(&mut c.sim.m).is_some();
        ui.replay.next_view(eyes);
    }
}

pub fn replay_keys(kind: iq_pad::InputKind) -> String {
    use iq_pad::hints::{self, Ctl};
    let rows = [
        (Ctl::new("Space", "A"), "pause"),
        (Ctl::new("\u{25c0} \u{25b6}", "\u{25c0} \u{25b6}"), "back, forward"),
        (Ctl::new("\u{25b2} \u{25bc}", "\u{25b2} \u{25bc}"), "slower, faster"),
        (Ctl::new("C", "Back"), "view"),
        (Ctl::new("Esc", "B"), "back to the game"),
    ];
    hints::legend_sep(kind, &rows, ": ", "   ")
}

pub fn draw_replay(ui: &Ui, cv: &mut Canvas, kind: iq_pad::InputKind) {
    let r = &ui.replay;
    let (w, h) = (cv.size.x, cv.size.y);
    if r.playing {
        let label = if r.label.is_empty() { String::new() } else { format!("   {}", r.label) };
        cv.rect(14.0, 14.0, (w - 28.0).min(880.0), 30.0, Color::srgba(0.1, 0.1, 0.12, 0.8));
        cv.fit(24.0, 35.0, &format!("REPLAY  {}{}   ({})", r.angle_name(), label, replay_keys(kind)), Align::Left, (w - 48.0).min(850.0), 14.0, Color::srgb(0.85, 0.85, 0.88));
        let bw = w * 0.4;
        cv.rect((w - bw) * 0.5, h - 30.0, bw, 6.0, Color::srgba(1.0, 1.0, 1.0, 0.2));
        cv.rect((w - bw) * 0.5, h - 30.0, bw * r.progress(), 6.0, Color::srgb(1.0, 0.85, 0.3));
    }
    if r.trans {
        let a = (1.0 - (r.trans_t / DISSOLVE) as f32).clamp(0.0, 1.0) * 0.55;
        cv.rect(0.0, 0.0, w, h, Color::srgba(0.02, 0.02, 0.03, a));
    }
}

#[cfg(test)]
mod replay_control_tests {
    use super::*;

    #[test]
    fn a_replay_pauses_slows_seeks_and_changes_view() {
        let mut r = Replay { clip_from: 0, clip_to: 300, ..Default::default() };
        let s0 = r.speed();
        r.slower(1);
        assert!((r.speed() - s0 * 0.5).abs() < 1e-9);
        r.slower(5);
        assert!((r.speed() - s0 * 0.25).abs() < 1e-9, "no slower than a quarter");
        r.slower(-9);
        assert!((r.speed() - s0).abs() < 1e-9, "no faster than the clip's own");
        r.seek(-1.0);
        assert_eq!(r.cursor, 0.0, "back stops at the start");
        r.seek(1.0);
        assert!((r.cursor - 1.0).abs() < 1e-9);
        r.seek(100.0);
        assert!((r.cursor - 300.0 * DT).abs() < 1e-9, "forward stops at the end");
        assert!(!r.paused);
        r.toggle_pause();
        assert!(r.paused);
        r.toggle_pause();
        assert!(!r.paused);
        assert_eq!(r.view(), 0);
        for want in [1, 2, 3, 0] {
            r.next_view(true);
            assert_eq!(r.view(), want);
        }
        r.next_view(false);
        r.next_view(false);
        r.next_view(false);
        assert!(r.view() < 3, "without a player of her own there is no eyes view");
        assert_eq!(r.angle_name().is_empty(), false);
    }
}

#[cfg(test)]
mod qualities_cast_tests {
    use super::*;

    #[test]
    fn old_recordings_load_with_average_qualities() {
        let mut m = Match::new(5, -1);
        crate::input::setup_match(&mut m);
        let c = cast(&m, 0);
        let q0 = m.teams[0][0];
        assert_eq!(c["players"][0][0].as_array().map(|a| a.len()), Some(5), "{}", c["players"][0][0]);
        let mut back = Match::new(5, -1);
        apply_cast(&mut back, &c);
        assert_eq!((back.pl[q0].quick, back.pl[q0].endurance), (m.pl[q0].quick, m.pl[q0].endurance));
        assert!(m.teams[0].iter().chain(m.teams[1].iter()).any(|&q| (m.pl[q].quick - 0.5).abs() > 0.02), "the view's game rates its players");
        let old: serde_json::Value = serde_json::from_str(
            r#"{"at": 0, "pickup": false, "line_on": [0, 0], "squad_on": [[], []], "squads": [[], []],
                "players": [[[4, 1.66, false], [7, 1.7, true], [10, 1.64, false], [12, 1.72, false], [21, 1.6, false], [23, 1.69, false], [88, 1.75, false]],
                            [[2, 1.66, false], [5, 1.7, false], [9, 1.64, false], [14, 1.72, true], [17, 1.6, false], [31, 1.69, false], [44, 1.75, false]]]}"#,
        )
        .unwrap();
        apply_cast(&mut m, &old);
        for t in 0..2 {
            for &q in &m.teams[t] {
                assert_eq!((m.pl[q].quick, m.pl[q].endurance), (0.5, 0.5), "team {t} #{}", m.pl[q].number);
            }
        }
        assert_eq!(m.pl[m.teams[0][1]].number, 7);
        assert!(m.pl[m.teams[0][1]].lefty);
    }
}
