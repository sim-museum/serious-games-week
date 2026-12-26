// SPDX-License-Identifier: MPL-2.0

use crate::input::{Human, NetPadOut, RemotePad};
use bevy::prelude::*;
use std::collections::VecDeque;
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;
use vu_gd::Vec3 as GV3;
use iq_sgwplay::browser::{Browser, FoundGame};
use vu_net::lan;
use vu_net::link::{LinkEvent, LostWhy, NetLink, PeerId, Refusal, UdpLink, HOST_ID};
use vu_net::proto::{self, HerePlayer, Msg, PadState, RosterEntry, StaticPlayer, U_PAD, U_SNAP};
use vu_net::snapshot::{PlayerSnap, Snapshot};
use vu_sim::match_::{Match, DT};
use vu_sim::release::Release;
use vu_sim::var::{shared, Arr, Dict, Var};

static JOINER: AtomicBool = AtomicBool::new(false);

pub fn not_joiner() -> bool {
    !JOINER.load(Ordering::Relaxed)
}

pub fn from_week_menu() -> bool {
    std::env::var("SGW_PLAN").is_ok_and(|v| !v.trim().is_empty())
}

static ARROWS: std::sync::Mutex<(u32, Vec<(u8, f32, f32)>)> = std::sync::Mutex::new((0, Vec::new()));

pub fn joiner_arrow(p: usize) -> Option<(f32, f32)> {
    let a = ARROWS.lock().ok()?;
    a.1.iter().find(|e| e.0 as usize == p).map(|e| (e.1, e.2))
}

static FEET: std::sync::Mutex<Vec<(u8, [u8; 3])>> = std::sync::Mutex::new(Vec::new());

static AIM_FREE: AtomicBool = AtomicBool::new(false);

pub fn joiner_aim_free() -> bool {
    !not_joiner() && AIM_FREE.load(Ordering::Relaxed)
}

pub fn joiner_feet() -> Vec<(usize, (u8, u8, u8))> {
    FEET.lock().map(|f| f.iter().map(|&(p, c)| (p as usize, (c[0], c[1], c[2]))).collect()).unwrap_or_default()
}

pub fn host_taken(cfg: &NetConfig, others: &[String]) -> Vec<String> {
    let mut v: Vec<String> = cfg.colours_here.clone();
    if !cfg.colour.is_empty() && !v.contains(&cfg.colour) {
        v.push(cfg.colour.clone());
    }
    v.extend(others.iter().filter(|c| !c.is_empty() && !v.contains(c)).cloned().collect::<Vec<_>>());
    v
}

pub fn give_colour(asked: &str, taken: &[String]) -> (String, bool) {
    if iq_sgwplay::seats::colour_rgb(asked).is_some() && !taken.iter().any(|t| t == asked) {
        return (asked.to_string(), false);
    }
    let got = iq_sgwplay::seats::free_colour(taken).unwrap_or("").to_string();
    let moved = iq_sgwplay::seats::colour_rgb(asked).is_some() && got != asked;
    (got, moved)
}

fn arrows_text(a: &[(u8, f32, f32)]) -> String {
    a.iter().map(|e| format!("{}:{:.3},{:.3}", e.0, e.1, e.2)).collect::<Vec<_>>().join(" ")
}

pub const TICKS_PER_SEC: f64 = 120.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NetRole {
    Off,
    Host,
    Join,
}

#[derive(Clone, Debug)]
pub struct NetConfig {
    pub role: NetRole,
    pub name: String,
    pub port: u16,
    pub address: String,
    pub build: String,
    pub game: String,
    pub hz: u32,
    pub open_seats: Vec<i8>,
    pub growing: bool,
    pub device: String,
    pub colour: String,
    pub colours_here: Vec<String>,
    pub password: String,
}

fn user_name() -> String {
    std::env::var("SGW_NAME").ok().filter(|n| !n.trim().is_empty()).or_else(|| std::env::var("USER").ok()).unwrap_or_else(|| "Player".into())
}

impl NetConfig {
    pub fn from_plan(plan: &iq_sgwplay::seats::Plan) -> Option<NetConfig> {
        let build = iq_common::release::version();
        let hz = std::env::var("VU_NET_HZ").ok().and_then(|v| v.parse().ok()).unwrap_or(60u32).clamp(10, 120);
        let mut c = NetConfig { game: vu_net::GAME.to_string(), role: NetRole::Off, name: String::new(), port: vu_net::DEFAULT_PORT, address: String::new(), build, hz, open_seats: vec![1], device: String::new(), colour: String::new(), colours_here: vec![], growing: false, password: String::new() };
        c.apply_plan(plan);
        if c.role == NetRole::Off {
            return None;
        }
        if c.name.trim().is_empty() {
            c.name = user_name();
        }
        c.name = c.name.chars().take(24).collect();
        Some(c)
    }

    pub fn basic(role: NetRole, name: &str, address: &str) -> NetConfig {
        let build = iq_common::release::version();
        let hz = std::env::var("VU_NET_HZ").ok().and_then(|v| v.parse().ok()).unwrap_or(60u32).clamp(10, 120);
        let mut c = NetConfig { game: vu_net::GAME.to_string(), role, name: name.to_string(), port: vu_net::DEFAULT_PORT, address: address.to_string(), build, hz, open_seats: vec![1], device: String::new(), colour: String::new(), colours_here: vec![], growing: false, password: String::new() };
        if role == NetRole::Host {
            c.open_seats = (1..=7).collect();
            c.growing = true;
        }
        if c.name.trim().is_empty() {
            c.name = user_name();
        }
        c.name = c.name.chars().take(24).collect();
        c
    }

    fn apply_plan(&mut self, plan: &iq_sgwplay::seats::Plan) {
        let c = self;
        {
            if !plan.game.is_empty() {
                c.game = plan.game.clone();
            }
            c.name = plan.name.clone();
            c.colour = plan.colour.clone();
            c.password = plan.password.clone();
            match plan.mode.as_str() {
                "host" => {
                    c.role = NetRole::Host;
                    let me = plan.here().into_iter().find(|s| !plan.name.trim().is_empty() && s.name.trim() == plan.name.trim() && s.colour == plan.colour);
                    if let Some(s) = me.or(plan.main_seat()) {
                        if !s.name.trim().is_empty() {
                            c.name = s.name.trim().to_string();
                        }
                        if !s.colour.is_empty() {
                            c.colour = s.colour.clone();
                        }
                    }
                    c.colours_here = plan.here().iter().map(|s| s.colour.clone()).filter(|k| !k.is_empty()).collect();
                    if plan.port > 0 && plan.port < 65536 {
                        c.port = plan.port as u16;
                    }
                    let here_more = plan.here().len().saturating_sub(1);
                    let net = (plan.seats.iter().filter(|s| s.kind == "net").count() + here_more).min(7);
                    if net > 0 {
                        c.open_seats = (1..=net as i8).collect();
                    }
                }
                "join" => {
                    c.role = NetRole::Join;
                    c.address = plan.address.clone();
                    let along = |d: &str| plan.extra.iter().any(|e| e.device == d);
                    if let Some(d) = plan.seats.iter().filter(|s| s.kind == "here" && !along(&s.device)).map(|s| s.device.trim()).find(|d| !d.is_empty()) {
                        c.device = d.to_string();
                    }
                }
                _ => {}
            }
        }
    }

    pub fn from_env() -> Option<NetConfig> {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let build = iq_common::release::version();
        let hz = std::env::var("VU_NET_HZ").ok().and_then(|v| v.parse().ok()).unwrap_or(60u32).clamp(10, 120);
        let mut c = NetConfig { game: vu_net::GAME.to_string(), role: NetRole::Off, name: String::new(), port: vu_net::DEFAULT_PORT, address: String::new(), build, hz, open_seats: vec![1], device: String::new(), colour: String::new(), colours_here: vec![], growing: false, password: String::new() };
        if let Some(plan) = iq_sgwplay::seats::plan_from_env() {
            c.apply_plan(&plan);
        }
        if std::env::var("ULT_HOST").map_or(false, |v| !v.is_empty()) {
            c.role = NetRole::Host;
        }
        if let Ok(a) = std::env::var("ULT_JOIN") {
            if !a.is_empty() {
                c.role = NetRole::Join;
                c.address = a;
            }
        }
        if let Some(v) = std::env::var("VU_NET_SEATS").ok().filter(|v| !v.is_empty()) {
            let s: Vec<i8> = v.split(',').filter_map(|x| x.trim().parse().ok()).filter(|s| (1..8).contains(s)).collect();
            if !s.is_empty() {
                c.open_seats = s;
            }
        }
        for a in &args {
            if a == "--host" {
                c.role = NetRole::Host;
            } else if let Some(p) = a.strip_prefix("--host=") {
                c.role = NetRole::Host;
                c.port = p.parse().unwrap_or(c.port);
            } else if let Some(v) = a.strip_prefix("--join=") {
                c.role = NetRole::Join;
                c.address = v.to_string();
            } else if let Some(v) = a.strip_prefix("--name=") {
                c.name = v.to_string();
            } else if let Some(v) = a.strip_prefix("--port=") {
                c.port = v.parse().unwrap_or(c.port);
            }
        }
        if c.role == NetRole::Off {
            return None;
        }
        if c.name.trim().is_empty() {
            c.name = user_name();
        }
        c.name = c.name.chars().take(24).collect();
        Some(c)
    }

    pub fn target(&self) -> Result<(String, u16), Refusal> {
        let (h, p) = iq_sgwplay::discovery::parse_address(&self.address, self.port as i64);
        match (h, p) {
            (Some(h), Some(p)) if !h.is_empty() => Ok((h, p as u16)),
            _ => Err(Refusal::BadAddress(self.address.clone())),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum NetPhase {
    #[default]
    Off,
    Connecting,
    Joined,
    Playing,
    Reconnecting,
    Lost,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum JoinScreen {
    #[default]
    Play,
    Controls,
    Waiting,
    SoloNotice,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerRow {
    pub n: u8,
    pub name: String,
    pub seat: i8,
    pub you: bool,
    pub host: bool,
    pub rtt_ms: f32,
    pub controls: String,
    pub colour: String,
    pub ready: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub seat: i8,
    pub label: String,
    pub who: Option<String>,
    pub open: bool,
}

#[derive(Resource, Clone, Debug, Default)]
pub struct NetStatus {
    pub role: Option<NetRole>,
    pub phase: NetPhase,
    pub error: Option<String>,
    pub line: String,
    pub build: String,
    pub my_name: String,
    pub my_n: u8,
    pub my_seat: i8,
    pub my_colour: String,
    pub host_name: String,
    pub port: u16,
    pub addresses: Vec<String>,
    pub players: Vec<PlayerRow>,
    pub places: Vec<Place>,
    pub peer_addr: String,
    pub local_addr: String,
    pub games_found: Vec<FoundGame>,
    pub snapshots: u64,
    pub rtt_ms: f32,
    pub loss_pct: f64,
    pub retry_left: f32,
    pub join_screen: JoinScreen,
    pub controls: String,
    pub host_started: bool,
    pub host_solo: bool,
    pub host_choosing: bool,
    pub host_choice: String,
    pub host_settings: Vec<String>,
    pub host_hold: String,
    pub host_left: bool,
    pub here: Vec<HereRow>,
    pub chat: Vec<String>,
    pub chat_age: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HereRow {
    pub seat: i8,
    pub of: u8,
    pub name: String,
    pub colour: String,
    pub controls: String,
}

pub fn here_line(rows: &[HereRow]) -> String {
    let clean = |t: &str, n: usize| t.chars().filter(|c| !matches!(c, '|' | ';' | '=') && !c.is_control()).take(n).collect::<String>();
    let e: Vec<String> = rows.iter().map(|r| format!("{}|{}|{}|{}|{}", r.seat, r.of, clean(&r.name, 12), clean(&r.colour, 10), clean(&r.controls, 8))).collect();
    format!("here={}", e.join(";"))
}

pub fn here_rows(settings: &[String]) -> Vec<HereRow> {
    let Some(l) = settings.iter().find_map(|l| l.strip_prefix("here=")) else { return vec![] };
    l.split(';')
        .filter_map(|e| {
            let f: Vec<&str> = e.split('|').collect();
            if f.len() != 5 {
                return None;
            }
            Some(HereRow { seat: f[0].parse().ok()?, of: f[1].parse().ok()?, name: f[2].to_string(), colour: f[3].to_string(), controls: f[4].to_string() })
        })
        .collect()
}

pub const RECONNECT_SECS: f64 = 30.0;

pub fn quality_word(rtt_ms: f32) -> &'static str {
    if rtt_ms <= 0.0 {
        "connected"
    } else if rtt_ms < 70.0 {
        "good"
    } else if rtt_ms < 160.0 {
        "fair"
    } else {
        "poor"
    }
}

pub struct Trace {
    on: bool,
    file: Option<std::fs::File>,
    epoch: std::time::SystemTime,
}

impl Trace {
    pub fn from_env() -> Trace {
        let file = std::env::var("VU_NET_TRACE").ok().and_then(|p| std::fs::File::create(p).ok());
        Trace { on: file.is_some() || std::env::var("VU_NET_LOG").is_ok(), file, epoch: std::time::UNIX_EPOCH }
    }
    pub fn wall_ms(&self) -> f64 {
        std::time::SystemTime::now().duration_since(self.epoch).map_or(0.0, |d| d.as_secs_f64() * 1000.0)
    }
    pub fn line(&mut self, s: String) {
        if !self.on {
            return;
        }
        match &mut self.file {
            Some(f) => {
                let _ = writeln!(f, "{s}");
            }
            None => eprintln!("{s}"),
        }
    }
    pub fn on(&self) -> bool {
        self.on
    }
}

pub fn refusal_words(r: &Refusal, addr: &str, mine: &str) -> String {
    match r {
        Refusal::WrongBuild { host, .. } => format!("The game at {addr} could not be joined. {}", iq_common::release::mismatch(mine, host)),
        Refusal::NoHost => iq_lobby::unreachable(addr, "connection refused"),
        Refusal::TimedOut => iq_lobby::unreachable(addr, "timed out"),
        other => other.words(addr),
    }
}

pub fn unreachable_line(line: &str) -> bool {
    line.starts_with("Could not reach ") || line.starts_with("Could not find a computer called ")
}

pub fn debug_log() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VU_NET_LOG").is_ok())
}

pub fn net_log() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("VU_NET_LOG").is_ok() || std::env::var("VU_NET_TRACE").is_ok())
}

#[derive(Default)]
pub struct ChatLog(Vec<(Instant, String)>);

impl ChatLog {
    pub fn heard(&mut self, line: &str) {
        self.0.push((Instant::now(), line.to_string()));
        let n = self.0.len();
        if n > 50 {
            self.0.drain(..n - 50);
        }
        say(&format!("chat: {line}"));
    }

    pub fn recent(&self, n: usize) -> (Vec<String>, Option<f32>) {
        (self.0.iter().rev().take(n).rev().map(|l| l.1.clone()).collect(), self.0.last().map(|l| l.0.elapsed().as_secs_f32()))
    }

    pub fn lines(&self) -> Vec<String> {
        self.0.iter().map(|l| l.1.clone()).collect()
    }
}

fn say(s: &str) {
    if net_log() {
        eprintln!("vu_net: {s}");
    }
}

fn a3(v: GV3) -> [f32; 3] {
    [v.x, v.y, v.z]
}
fn v3(a: [f32; 3]) -> GV3 {
    GV3::f32(a[0], a[1], a[2])
}
fn oi(o: Option<usize>) -> Option<usize> {
    o
}

fn pose_code(s: &Var) -> i8 {
    match s {
        Var::Str(x) if &**x == "tight" => 1,
        Var::Str(x) if &**x == "deny_high" => 2,
        _ => 0,
    }
}

pub fn thin_path(path: &[GV3], max: usize) -> Vec<[f32; 3]> {
    let n = path.len();
    if n < 2 || max < 2 {
        return Vec::new();
    }
    let k = n.min(max);
    (0..k).map(|i| a3(path[if k == n { i } else { i * (n - 1) / (k - 1) }])).collect()
}

pub fn capture(m: &mut Match, tick: u32) -> Snapshot {
    let mut s = Snapshot { tick, clock: m.clock, phase: m.phase as i8, phase_time: m.phase_time, offence: m.offence as i8, ..Default::default() };
    s.score = [m.score.first().copied().unwrap_or(0) as i16, m.score.get(1).copied().unwrap_or(0) as i16];
    s.human_team = m.human_team as i8;
    s.human_team2 = m.human_team2 as i8;
    s.human = oi(m.human);
    let (t0, t1) = (m.human_team, m.human_team2);
    s.own = [m.own_of(t0), m.own_of(t1)];
    s.holder = m.holder;
    s.thrower = m.thrower;
    s.receiver = m.receiver;
    s.cutter_seat = m.cutter_seat;
    s.own_slot = m.own_slot as i8;
    s.point_pull = m.point_pull as i8;
    s.pivot = a3(m.pivot);
    s.wind = a3(m.wind);
    s.disc_pos = a3(m.disc.pos);
    s.disc_vel = a3(m.disc.vel);
    s.disc_normal = a3(m.disc.normal);
    s.disc_time = m.disc.time as f32;
    s.windups = m.windups as i32;
    s.fakes = m.fakes as i32;
    s.bites = m.bites as i32;
    s.layouts = m.layouts as i32;
    s.interceptions = m.interceptions as i32;
    s.jumps = m.jumps as i32;
    s.leaps = m.leaps as i32;
    s.throws = m.stats.get("throws", 0).i() as i32;
    s.pulls = m.stats.get("pulls", 0).i() as i32;
    s.windup_by = m.windup_by;
    s.windup_kind = m.windup_kind.clone();
    s.windup_left = m.windup_left as f32;
    s.fake_throw_kind = m.fake_throw_kind.clone();
    s.fake_release = a3(m.fake_release);
    s.fake_heading = a3(m.fake_heading);
    s.bite_by = m.bite_by;
    s.bitten = m.bitten.clone();
    s.layout_by = m.layout_by;
    s.layout_aim = a3(m.layout_aim);
    s.layout_aim_n = m.layout_aim_n as i32;
    s.jump_by = m.jump_by;
    s.air_by = m.air_by;
    s.air_left = m.air_left as f32;
    s.leap_lead = m.leap_lead as f32;
    s.leap_catch_y = m.leap_catch_y as f32;
    if let Some(p) = &m.pending {
        let r = p.borrow();
        s.pending = true;
        s.pend_huck = r.huck;
        s.pend_power = r.power;
        s.pend_bounce = r.bounce as f32;
        s.pend_arrival = a3(r.arrival);
        if let Some(st) = &r.state {
            s.pend_pos = a3(st.borrow().pos);
            s.pend_vel = a3(st.borrow().vel);
        }
    }
    s.is_pull = m.is_pull;
    s.pull_aiming = m.pull_aiming;
    s.pull_kind = m.pull_kind.clone();
    s.pull_spot = a3(m.pull_spot);
    if m.pull_job.has("target") {
        s.pull_target = Some(a3(m.pull_job.at("target").v3()));
    }
    s.huddle_open = m.huddle_open;
    s.huddle_in = [m.huddle_in.first().copied().unwrap_or(false), m.huddle_in.get(1).copied().unwrap_or(false)];
    let at = |v: &Vec<String>, t: usize| v.get(t).cloned().unwrap_or_default();
    s.calls = Some([0usize, 1].map(|t| [at(&m.defence, t), at(&m.defence_call, t), at(&m.force, t), at(&m.force_hold, t), at(&m.play, t)]));
    s.breaths_done = m.breaths_done.clamp(0, 255) as u8;
    s.breath_time = m.breath_time as f32;
    s.practice = m.practice.clone();
    s.pr_hits = m.pr_score.at("hits").i() as i32;
    if m.stop_shown().is_some() {
        (s.stop_what, s.stop_next, s.stop_at) = (m.stop_what.clone(), m.stop_next.clone(), m.stop_at);
    } else {
        s.stop_at = f64::NEG_INFINITY;
    }
    s.calls_made = m.calls_made as i32;
    s.call_caller = if m.call.has("caller") { m.call.at("caller").i() as i8 } else { -1 };
    s.half_done = m.half_done;
    s.stakes = m.stakes as f32;
    for t in 0..2 {
        s.line_on[t] = if m.line_on.len() > t { m.line_on.at(t as i64).i() as i8 } else { 0 };
        s.mark_pose[t] = if m.mark_pose.len() > t { pose_code(&m.mark_pose.at(t as i64)) } else { 0 };
    }
    if m.phase == vu_sim::match_::consts::Phase::HOLD && m.holder.is_some() && m.human_aiming && !m.ai_holds() {
        s.aim = Some(a3(m.human_aim));
        s.aim_limit = m.human_aim_limit;
        s.aim_size = m.human_aim_size;
        s.aim_path = thin_path(&m.preview_path, vu_net::snapshot::AIM_PATH_MAX);
    }
    if m.phase == vu_sim::match_::consts::Phase::HOLD && m.offence >= 0 && m.is_human(m.offence) {
        for p in m.teams[m.offence as usize].clone() {
            if let Var::V3(d) = m.open_cut_dest(Some(p)) {
                s.arrows.push((p as u8, d.x as f32, d.z as f32));
            }
        }
    }
    for id in 0..m.pl.len() {
        let planting = m.planting(Some(id));
        let p = &m.pl[id];
        s.players.push(PlayerSnap {
            pos: a3(p.pos),
            vel: a3(p.vel),
            role: p.role.clone(),
            zone_role: p.zone_role.clone(),
            cheer: p.cheer.clone(),
            cheer_n: p.cheer_n as i8,
            cheer_face: a3(p.cheer_face),
            plant: p.plant as i8,
            drive: p.drive as i8,
            plant_way: a3(p.plant_way),
            lift: p.lift as f32,
            burst: p.burst as f32,
            air: p.air as f32,
            jump_h: p.jump_h as f32,
            benched: p.benched,
            gaze: a3(p.gaze),
            knew: p.knew_at >= 0.0,
            number: p.number as u8,
            nerves: p.inner.as_ref().map_or(0.0, |i| i.borrow().nerves as f32),
            slump_left: p.inner.as_ref().map_or(0.0, |i| i.borrow().slump_left as f32),
            planting,
            crouch: p.crouch as f32,
            mark: p.mark.map(|k| k as u8),
        });
    }
    s
}

pub fn statics_of(m: &Match) -> Vec<StaticPlayer> {
    m.pl.iter().map(|p| StaticPlayer { height: p.height as f32, lefty: p.lefty, number: p.number as u8 }).collect()
}

fn copy_pad2(rp: &mut RemotePad, r: &mut Remote) {
    if let Some(p) = r.pad2 {
        rp.ls = (p.ls[0], p.ls[1]);
        rp.rs = (p.rs[0], p.rs[1]);
        rp.lt = p.lt;
        rp.rt = p.rt;
        rp.right = (r.pad.right[0], r.pad.right[1]);
        rp.up = (r.pad.up[0], r.pad.up[1]);
    }
    while let Some(e) = r.events2.pop_front() {
        rp.events.push_back(e);
    }
}

fn copy_pad(rp: &mut RemotePad, r: &mut Remote) {
    rp.ls = (r.pad.ls[0], r.pad.ls[1]);
    rp.rs = (r.pad.rs[0], r.pad.rs[1]);
    rp.lt = r.pad.lt;
    rp.rt = r.pad.rt;
    if r.pad_seen {
        rp.right = (r.pad.right[0], r.pad.right[1]);
        rp.up = (r.pad.up[0], r.pad.up[1]);
    }
    while let Some(e) = r.events.pop_front() {
        rp.events.push_back(e);
    }
}

pub fn apply(m: &mut Match, s: &Snapshot, my_seat: i8) {
    m.clock = s.clock;
    m.phase = s.phase as i64;
    m.phase_time = s.phase_time;
    m.offence = s.offence as i64;
    m.score = vec![s.score[0] as i64, s.score[1] as i64];
    let my_team = if my_seat >= 1 { s.human_team2 } else { s.human_team };
    m.human_team = my_team as i64;
    m.human_team2 = -1;
    m.own_want = true;
    m.own_slot = s.own_slot as i64;
    m.point_pull = s.point_pull as i64;
    m.holder = s.holder;
    m.thrower = s.thrower;
    m.receiver = s.receiver;
    m.cutter_seat = s.cutter_seat;
    m.pivot = v3(s.pivot);
    m.wind = v3(s.wind);
    m.disc.pos = v3(s.disc_pos);
    m.disc.vel = v3(s.disc_vel);
    m.disc.normal = v3(s.disc_normal);
    m.disc.time = s.disc_time as f64;
    m.windups = s.windups as i64;
    m.fakes = s.fakes as i64;
    m.bites = s.bites as i64;
    m.layouts = s.layouts as i64;
    m.interceptions = s.interceptions as i64;
    m.jumps = s.jumps as i64;
    m.leaps = s.leaps as i64;
    m.stats.set("throws", s.throws as i64);
    m.stats.set("pulls", s.pulls as i64);
    m.windup_by = s.windup_by;
    m.windup_kind = s.windup_kind.clone();
    m.windup_left = s.windup_left as f64;
    m.fake_throw_kind = s.fake_throw_kind.clone();
    m.fake_release = v3(s.fake_release);
    m.fake_heading = v3(s.fake_heading);
    m.bite_by = s.bite_by;
    m.bitten = s.bitten.clone();
    m.layout_by = s.layout_by;
    m.layout_aim = v3(s.layout_aim);
    m.layout_aim_n = s.layout_aim_n as i64;
    m.jump_by = s.jump_by;
    m.air_by = s.air_by;
    m.air_left = s.air_left as f64;
    m.leap_lead = s.leap_lead as f64;
    m.leap_catch_y = s.leap_catch_y as f64;
    m.pending = if s.pending {
        let st = vu_sim::disc_flight::State::new(v3(s.pend_pos), v3(s.pend_vel), GV3::UP);
        Some(shared(Release {
            huck: s.pend_huck,
            power: s.pend_power,
            bounce: s.pend_bounce as f64,
            arrival: v3(s.pend_arrival),
            state: Some(shared(st)),
            ..Default::default()
        }))
    } else {
        None
    };
    m.is_pull = s.is_pull;
    m.pull_aiming = s.pull_aiming;
    m.pull_kind = s.pull_kind.clone();
    m.pull_spot = v3(s.pull_spot);
    m.pull_job = Dict::new();
    if let Some(t) = s.pull_target {
        m.pull_job.set("target", Var::V3(v3(t)));
    }
    m.huddle_open = s.huddle_open;
    m.huddle_in = vec![s.huddle_in[0], s.huddle_in[1]];
    if let Some(c) = &s.calls {
        for (t, c) in c.iter().enumerate() {
            for (v, x) in [&mut m.defence, &mut m.defence_call, &mut m.force, &mut m.force_hold, &mut m.play].into_iter().zip(c.iter()) {
                if v.len() > t {
                    v[t] = x.clone();
                }
            }
        }
        m.breaths_done = s.breaths_done as i64;
        m.breath_time = s.breath_time as f64;
    }
    if m.practice != s.practice {
        m.practice = s.practice.clone();
    }
    m.pr_score.set("hits", s.pr_hits as i64);
    if s.stop_what.is_empty() {
        m.stop_what.clear();
        m.stop_next.clear();
    } else if m.stop_what != s.stop_what || m.stop_at != s.stop_at {
        m.stop_n += 1;
        (m.stop_what, m.stop_next, m.stop_at) = (s.stop_what.clone(), s.stop_next.clone(), s.stop_at);
    }
    m.calls_made = s.calls_made as i64;
    m.call = Dict::new();
    if s.call_caller >= 0 {
        m.call.set("caller", s.call_caller as i64);
    }
    m.half_done = s.half_done;
    m.stakes = s.stakes as f64;
    for t in 0..2usize {
        if m.line_on.len() > t {
            m.line_on.set(t as i64, s.line_on[t] as i64);
        }
        if m.mark_pose.len() > t {
            let v: Var = match s.mark_pose[t] {
                1 => Var::Str("tight".into()),
                2 => Var::Str("deny_high".into()),
                _ => Var::Str("".into()),
            };
            m.mark_pose.set(t as i64, v);
        }
    }
    let n = m.pl.len();
    for (id, q) in s.players.iter().enumerate() {
        let Some(p) = m.pl.get_mut(id) else { break };
        p.pos = v3(q.pos);
        p.vel = v3(q.vel);
        p.role = q.role.clone();
        p.zone_role = q.zone_role.clone();
        p.cheer = q.cheer.clone();
        p.cheer_n = q.cheer_n as i64;
        p.cheer_face = v3(q.cheer_face);
        p.plant = q.plant as i64;
        p.drive = q.drive as i64;
        p.plant_way = v3(q.plant_way);
        p.lift = q.lift as f64;
        p.burst = q.burst as f64;
        p.air = q.air as f64;
        p.jump_h = q.jump_h as f64;
        p.benched = q.benched;
        p.gaze = v3(q.gaze);
        p.crouch = q.crouch as f64;
        p.mark = q.mark.map(|k| k as usize).filter(|&k| k < n);
        p.knew_at = if q.knew { 1.0 } else { -1.0 };
        p.number = q.number as i64;
        if let Some(i) = &p.inner {
            let mut i = i.borrow_mut();
            i.nerves = q.nerves as f64;
            i.slump_left = q.slump_left as f64;
        }
        let legs = Arr::new();
        if q.planting {
            let d = Dict::new();
            d.set("plant", true);
            legs.push(Var::Dict(d));
        }
        p.legs = legs;
    }
    if let Ok(mut a) = ARROWS.lock() {
        *a = (s.tick, s.arrows.clone());
    }
    if let Ok(mut f) = FEET.lock() {
        *f = s.feet.clone();
    }
    AIM_FREE.store(s.aim.is_some() && s.aim_free, Ordering::Relaxed);
    m.human_aiming = s.aim.is_some();
    m.human_aim_limit = s.aim.is_some() && s.aim_limit;
    m.human_aim_size = if s.aim.is_some() { s.aim_size } else { 1.0 };
    if let Some(a) = s.aim {
        m.human_aim = v3(a);
    }
    let path: Vec<GV3> = s.aim_path.iter().map(|p| v3(*p)).collect();
    if path != m.preview_path {
        m.preview_path = path;
        m.previews += 1;
    }
    m.human = if m.offence != my_team as i64 { m.marker_() } else { None };
}

struct Remote {
    peer: PeerId,
    n: u8,
    name: String,
    colour: String,
    seat: i8,
    addr: std::net::SocketAddr,
    pad: PadState,
    pad_seen: bool,
    events: VecDeque<(i64, bool)>,
    pad2: Option<PadState>,
    events2: VecDeque<(i64, bool)>,
    joined: bool,
    ready: bool,
    controls: String,
    seat_home: i8,
    room_ready: bool,
    aids: Option<String>,
    here: Vec<HerePlayer>,
    auto_def: [bool; 2],
}

pub struct HostSession {
    link: UdpLink,
    pub chat: ChatLog,
    pub cfg: NetConfig,
    pub port: u16,
    remotes: Vec<Remote>,
    next_n: u8,
    turned: Vec<String>,
    beacon: Option<iq_sgwplay::beacon::Beacon>,
    joined_count: Arc<AtomicUsize>,
    taken: Arc<std::sync::Mutex<Vec<String>>>,
    pub feet: Vec<(u8, [u8; 3])>,
    pub aim_free: bool,
    seed: i64,
    names: [String; 2],
    statics: Vec<StaticPlayer>,
    pickup: bool,
    since_setup_check: u32,
    pub setups_sent: u32,
    since_send: u32,
    net_pick: std::collections::HashMap<i8, (i8, i8)>,
    net_in_seats: std::collections::HashSet<i8>,
    net_last_seat: std::collections::HashMap<i8, i64>,
    last_pick: Option<Vec<(PeerId, Vec<u8>)>>,
    last_turns: Option<(Vec<PeerId>, Vec<u8>)>,
    turns_moved: Vec<u8>,
    pub ticks: u32,
    sent_says: VecDeque<(u64, String)>,
    pub sent: u64,
    pub max_snapshot_bytes: usize,
    pub trace: Trace,
    notes: Vec<String>,
    pub error: Option<String>,
    pub addresses: Vec<String>,
    pub started: bool,
    pub solo: bool,
    pub choosing: bool,
    pub choice: String,
    pub host_controls: String,
    pub settings: Vec<String>,
    pub hold: String,
    pub menu_was_open: bool,
    pub task: String,
    last_lobby: Option<Vec<u8>>,
    pub my_aids: Option<String>,
    pub aid_rule_off: bool,
    aids_sent: Option<Vec<u8>>,
    here_local: Vec<HerePlayer>,
    pub here_seats: Vec<HereRow>,
}

impl HostSession {
    pub fn start(cfg: &NetConfig, m: &Match, seed: i64) -> HostSession {
        let mut link = UdpLink::new(vu_net::GAME, &cfg.build);
        link.set_password(&cfg.password);
        let joined_count = Arc::new(AtomicUsize::new(0));
        let taken = Arc::new(std::sync::Mutex::new(host_taken(cfg, &[])));
        let mut error = None;
        let mut port = cfg.port;
        match link.listen(cfg.port) {
            Ok(p) => port = p,
            Err(e) => {
                error = Some(format!("Could not host on port {}: {e}. Another copy of the game may already be hosting here.", cfg.port));
            }
        }
        link.set_max_peers(if cfg.growing { 7 } else { cfg.open_seats.len().clamp(1, 7) });
        let beacon = if error.is_none() {
            match lan::start_beacon(&cfg.game, &cfg.name, port, &cfg.build, cfg.open_seats.len(), joined_count.clone(), taken.clone(), link.locked()) {
                Ok(b) => Some(b),
                Err(e) => {
                    say(&format!("the LAN beacon did not start ({e}): joiners must type the address"));
                    None
                }
            }
        } else {
            None
        };
        let addresses = lan::local_addresses();
        if error.is_none() {
            say(&format!(
                "hosting \"{}\" on UDP port {} (socket {:?}), build \"{}\"; others join at {}; places open to joiners: {:?}; loss hook {}%",
                cfg.name,
                port,
                link.local_addr(),
                cfg.build,
                addresses.first().cloned().unwrap_or_else(|| "(no LAN address found)".into()),
                cfg.open_seats,
                link.loss_percent()
            ));
        }
        HostSession {
            link,
            cfg: cfg.clone(),
            port,
            remotes: vec![],
            next_n: 1,
            turned: vec![],
            beacon,
            joined_count,
            taken,
            feet: vec![],
            aim_free: false,
            seed,
            names: [m.names.first().cloned().unwrap_or_default(), m.names.get(1).cloned().unwrap_or_default()],
            statics: statics_of(m),
            pickup: m.pickup,
            since_setup_check: 0,
            setups_sent: 0,
            since_send: 0,
            net_pick: Default::default(),
            net_in_seats: Default::default(),
            net_last_seat: Default::default(),
            last_pick: None,
            last_turns: None,
            turns_moved: vec![],
            ticks: 0,
            sent_says: VecDeque::new(),
            sent: 0,
            max_snapshot_bytes: 0,
            trace: Trace::from_env(),
            notes: vec![],
            error,
            addresses,
            started: true,
            solo: false,
            choosing: false,
            choice: String::new(),
            host_controls: String::new(),
            settings: vec![],
            hold: String::new(),
            menu_was_open: false,
            task: String::new(),
            last_lobby: None, my_aids: None, aid_rule_off: false, aids_sent: None, here_local: vec![], here_seats: vec![],
            chat: ChatLog::default(),
        }
    }

    pub fn unready_all(&mut self) {
        for r in self.remotes.iter_mut() {
            r.room_ready = false;
        }
        self.last_lobby = None;
    }

    pub fn back_to_room(&mut self) {
        self.started = false;
        self.choosing = false;
        self.unready_all();
        self.send_rosters();
    }

    pub fn start_game(&mut self, solo: bool) {
        self.started = true;
        self.solo = solo;
        for r in self.remotes.iter_mut().filter(|r| r.joined) {
            if solo && r.seat >= 1 {
                r.seat_home = r.seat;
                r.seat = -1;
            } else if !solo && r.seat < 0 && r.seat_home >= 1 {
                r.seat = r.seat_home;
                r.seat_home = -1;
            }
        }
        self.last_lobby = None;
        self.send_rosters();
    }

    fn lobby_msg(&self) -> Msg {
        let mut people = vec![proto::LobbyPerson { name: self.cfg.name.clone(), controls: self.host_controls.clone(), seat: 0, host: true, ready: false }];
        for r in self.remotes.iter().filter(|r| r.joined) {
            people.push(proto::LobbyPerson { name: r.name.clone(), controls: r.controls.clone(), seat: r.seat, host: false, ready: r.room_ready });
        }
        Msg::Lobby { started: self.started, solo: self.solo, choosing: self.choosing, choice: self.choice.clone(), people, settings: self.settings.clone(), hold: self.hold.clone() }
    }

    fn send_lobby(&mut self) {
        let b = self.lobby_msg().encode();
        if self.last_lobby.as_ref() == Some(&b) {
            return;
        }
        let targets: Vec<PeerId> = self.remotes.iter().filter(|r| r.joined).map(|r| r.peer).collect();
        for p in targets {
            self.link.send_reliable(p, &b);
        }
        self.last_lobby = Some(b);
    }

    pub fn set_announce(&mut self, on: bool) {
        match (on, self.beacon.is_some()) {
            (false, true) => {
                if let Some(mut b) = self.beacon.take() {
                    b.stop();
                }
                say("the table is no longer listed in the lobbies");
            }
            (true, false) if self.error.is_none() => {
                match lan::start_beacon(&self.cfg.game, &self.cfg.name, self.port, &self.cfg.build, self.cfg.open_seats.len(), self.joined_count.clone(), self.taken.clone(), !iq_sgwplay::joinauth::clean(&self.cfg.password).is_empty()) {
                    Ok(b) => self.beacon = Some(b),
                    Err(e) => say(&format!("the beacon did not start ({e}): joiners must type the address")),
                }
            }
            _ => {}
        }
    }

    pub fn announcing(&self) -> bool {
        self.beacon.is_some()
    }

    pub fn ready_count(&self) -> usize {
        self.remotes.iter().filter(|r| r.joined && r.ready).count()
    }

    fn roster_entries(&self) -> Vec<RosterEntry> {
        self.remotes.iter().filter(|r| r.joined).map(|r| RosterEntry { n: r.n, name: r.name.clone(), seat: r.seat, colour: r.colour.clone() }).collect()
    }

    fn send_rosters(&mut self) {
        let entries = self.roster_entries();
        let me = self.cfg.name.clone();
        let seats = self.place_list().len().clamp(1, 255) as u8;
        let targets: Vec<(PeerId, u8)> = self.remotes.iter().filter(|r| r.joined).map(|r| (r.peer, r.n)).collect();
        for (peer, n) in targets {
            let b = Msg::Roster { you: n, host_name: me.clone(), entries: entries.clone(), seats }.encode();
            self.link.send_reliable(peer, &b);
        }
        self.joined_count.store(entries.len(), Ordering::Relaxed);
        let others: Vec<String> = entries.iter().map(|e| e.colour.clone()).collect();
        if let Ok(mut t) = self.taken.lock() {
            *t = host_taken(&self.cfg, &others);
        }
    }

    fn broadcast_say(&mut self, text: &str) {
        self.notes.push(text.to_string());
    }

    fn chat_out(&mut self, line: &str) {
        self.chat.heard(line);
        let b = Msg::Chat { text: line.to_string() }.encode();
        let targets: Vec<PeerId> = self.remotes.iter().filter(|r| r.joined).map(|r| r.peer).collect();
        for p in targets {
            self.link.send_reliable(p, &b);
        }
    }

    fn free_seat(&self) -> i8 {
        for &s in &self.cfg.open_seats {
            if s >= 1 && !self.remotes.iter().any(|r| r.joined && (r.seat == s || r.seat_home == s)) && !self.here_seats.iter().any(|h| h.seat == s) {
                return s;
            }
        }
        -1
    }

    pub fn set_here(&mut self, players: &[HerePlayer]) {
        if self.here_local != players {
            self.here_local = players.to_vec();
            self.reseat_here();
        }
    }

    fn reseat_here(&mut self) {
        let mut want: Vec<(u8, HerePlayer)> = self.here_local.iter().map(|p| (0u8, p.clone())).collect();
        let mut rs: Vec<&Remote> = self.remotes.iter().filter(|r| r.joined).collect();
        rs.sort_by_key(|r| r.n);
        for r in rs {
            want.extend(r.here.iter().map(|p| (r.n, p.clone())));
        }
        let old = std::mem::take(&mut self.here_seats);
        let busy = |s: i8, here: &[HereRow], remotes: &[Remote]| remotes.iter().any(|r| r.joined && (r.seat == s || r.seat_home == s)) || here.iter().any(|h| h.seat == s);
        let mut out: Vec<HereRow> = vec![];
        let joiners: Vec<String> = self.remotes.iter().filter(|r| r.joined).map(|r| r.colour.clone()).collect();
        for (of, p) in want {
            let kept = old.iter().find(|h| h.of == of && h.name == p.name).map(|h| h.seat).filter(|&s| !busy(s, &out, &self.remotes));
            let seat = kept.or_else(|| self.cfg.open_seats.iter().copied().find(|&s| s >= 1 && !busy(s, &out, &self.remotes)));
            if let Some(seat) = seat {
                let mut taken = host_taken(&self.cfg, &joiners);
                taken.extend(out.iter().map(|h| h.colour.clone()));
                let (colour, _) = give_colour(&p.colour, &taken);
                out.push(HereRow { seat, of, name: p.name.clone(), colour, controls: p.controls.clone() });
            }
        }
        out.sort_by_key(|h| h.seat);
        if out != old {
            say(&format!("added players: {}", out.iter().map(|h| format!("{}@{} (of #{})", h.name, h.seat + 1, h.of)).collect::<Vec<_>>().join(", ")));
            self.here_seats = out;
            self.last_lobby = None;
            self.send_rosters();
        } else {
            self.here_seats = old;
        }
    }

    fn place_list(&self) -> Vec<Place> {
        let mut v = vec![Place { seat: 0, label: "Place 1".into(), who: Some(self.cfg.name.clone()), open: false }];
        let joined = self.remotes.iter().filter(|r| r.joined).count() + self.here_seats.len();
        let mut free_shown = false;
        for &s in &self.cfg.open_seats {
            let who = self.remotes.iter().find(|r| r.joined && r.seat == s).map(|r| r.name.clone()).or_else(|| self.here_seats.iter().find(|h| h.seat == s).map(|h| h.name.clone()));
            if self.cfg.growing && who.is_none() && (free_shown || joined > 0) {
                continue;
            }
            free_shown |= who.is_none();
            v.push(Place { seat: s, label: format!("Place {}", s + 1), who, open: true });
        }
        v
    }

    pub fn poll(&mut self, m: &mut Match) -> Vec<String> {
        let mut shown = vec![];
        for ev in self.link.poll() {
            match ev {
                LinkEvent::Connected { peer, addr } => {
                    let n = self.next_n;
                    self.next_n += 1;
                    say(&format!("peer {peer} connected from {addr} (the address its packets really come from)"));
                    self.remotes.push(Remote { peer, n, name: format!("player {n}"), colour: String::new(), seat: -1, addr, pad: PadState::default(), pad_seen: false, events: VecDeque::new(), pad2: None, events2: VecDeque::new(), joined: false, ready: false, controls: String::new(), seat_home: -1, room_ready: false, aids: None, here: vec![], auto_def: [false; 2] });
                }
                LinkEvent::Disconnected { peer, why } => {
                    if let Some(i) = self.remotes.iter().position(|r| r.peer == peer) {
                        let r = self.remotes.remove(i);
                        say(&format!("{} left ({})", r.name, if why == LostWhy::Left { "said goodbye" } else { "no packets for 5 s" }));
                        if !r.here.is_empty() {
                            self.reseat_here();
                        }
                        if r.joined {
                            let t = if r.seat >= 0 { format!("; the computer plays {}", self.team_name(m, r.seat)) } else { String::new() };
                            let msg = format!("{} left{t}", r.name);
                            self.broadcast_say(&msg);
                            m.say(&msg);
                            shown.push(msg);
                            self.send_rosters();
                            self.last_lobby = None;
                        }
                    }
                }
                LinkEvent::Reliable { peer, data } => {
                    let Some(msg) = Msg::decode(&data) else { continue };
                    let Some(i) = self.remotes.iter().position(|r| r.peer == peer) else { continue };
                    match msg {
                        Msg::Join { name, colour } => {
                            let name: String = name.chars().take(24).collect();
                            let (ip, my_name) = (self.remotes[i].addr.ip(), if name.trim().is_empty() { format!("player {}", self.remotes[i].n) } else { name.clone() });
                            let stale: Vec<PeerId> = self.remotes.iter().filter(|r| r.peer != peer && r.joined && r.name == my_name && r.addr.ip() == ip).map(|r| r.peer).collect();
                            let back = !stale.is_empty();
                            for sp in stale {
                                self.link.disconnect(sp);
                                self.remotes.retain(|r| r.peer != sp);
                            }
                            let i = self.remotes.iter().position(|r| r.peer == peer).unwrap_or(i.min(self.remotes.len().saturating_sub(1)));
                            let seat = self.free_seat();
                            let mut others: Vec<String> = self.remotes.iter().filter(|r| r.joined && r.peer != peer).map(|r| r.colour.clone()).collect();
                            others.extend(self.here_seats.iter().map(|h| h.colour.clone()).filter(|c| !c.is_empty()));
                            let taken = host_taken(&self.cfg, &others);
                            let (got, moved) = give_colour(&colour, &taken);
                            if moved {
                                let t = format!("Your colour in this game: {}.", iq_sgwplay::seats::colour_words(&got).to_lowercase());
                                self.link.send_reliable(peer, &Msg::Say { text: t }.encode());
                            }
                            let r = &mut self.remotes[i];
                            r.colour = got;
                            r.name = if name.trim().is_empty() { format!("player {}", r.n) } else { name };
                            r.seat = seat;
                            r.joined = true;
                            r.ready = false;
                            r.room_ready = false;
                            r.controls.clear();
                            r.seat_home = -1;
                            if self.solo && seat >= 1 {
                                r.seat_home = seat;
                                r.seat = -1;
                            }
                            let seat = r.seat;
                            let (rn, addr, peer) = (r.name.clone(), r.addr, r.peer);
                            let setup = Msg::Setup { seed: self.seed, names: self.names.clone(), statics: self.statics.clone(), pickup: self.pickup }.encode();
                            self.link.send_reliable(peer, &setup);
                            let team = if seat >= 0 { format!("plays {}", self.team_name(m, seat)) } else { "watches".to_string() };
                            say(&format!("{rn} joined from {addr} and {team}"));
                            let msg = if back { format!("{rn} is back and {team}") } else { format!("{rn} joined and {team}") };
                            self.broadcast_say(&msg);
                            m.say(&msg);
                            shown.push(msg);
                            self.send_rosters();
                            self.last_lobby = None;
                        }
                        Msg::Controls { device, pad } => {
                            if self.remotes[i].joined {
                                let device: String = device.chars().filter(|c| !c.is_control()).take(40).collect();
                                let r = &mut self.remotes[i];
                                if !r.ready {
                                    say(&format!("{} chose {} ({})", r.name, device, if pad { "a pad" } else { "keyboard and mouse" }));
                                }
                                r.ready = true;
                                r.controls = device;
                                self.last_lobby = None;
                            }
                        }
                        Msg::Aids { ids } => {
                            let ids = iq_common::aids::encode(&iq_common::aids::decode(&ids));
                            if self.remotes[i].joined && self.remotes[i].aids.as_deref() != Some(ids.as_str()) {
                                let said = iq_common::aids::encode(crate::aids::shown(&iq_common::aids::decode(&ids)).iter());
                                say(&format!("{} has aids: {}", self.remotes[i].name, if said.is_empty() { "none" } else { &said }));
                                self.remotes[i].aids = Some(ids);
                            }
                        }
                        Msg::AutoDef { on } => {
                            let v = [on.first().copied().unwrap_or(false), on.get(1).copied().unwrap_or(false)];
                            if self.remotes[i].joined && self.remotes[i].auto_def != v {
                                say(&format!("{}: computer runs my defender {}", self.remotes[i].name, if v[0] { "ON" } else { "OFF" }));
                                self.remotes[i].auto_def = v;
                            }
                        }
                        Msg::Ready { on } => {
                            if self.remotes[i].joined && self.remotes[i].room_ready != on {
                                say(&format!("{} is {}", self.remotes[i].name, if on { "ready" } else { "not ready" }));
                                self.remotes[i].room_ready = on;
                                self.last_lobby = None;
                            }
                        }
                        Msg::Here { players } => {
                            let clean = |t: &str, n: usize| t.chars().filter(|c| !c.is_control()).take(n).collect::<String>();
                            let players: Vec<HerePlayer> = players.iter().take(7).map(|p| HerePlayer { name: clean(&p.name, 12), colour: clean(&p.colour, 10), controls: clean(&p.controls, 8) }).collect();
                            if self.remotes[i].joined && self.remotes[i].here != players {
                                say(&format!("{} added {} player(s) at their computer", self.remotes[i].name, players.len()));
                                self.remotes[i].here = players;
                                self.reseat_here();
                            }
                        }
                        Msg::PadButton { index, pressed } => {
                            if index & 0x80 != 0 {
                                self.remotes[i].events2.push_back(((index & 0x7f) as i64, pressed));
                            } else {
                                self.remotes[i].events.push_back((index as i64, pressed));
                            }
                        }
                        Msg::Chat { text } if self.remotes[i].joined => {
                            let text: String = text.chars().filter(|c| !c.is_control()).take(100).collect();
                            if !text.trim().is_empty() {
                                let msg = format!("{}: {}", self.remotes[i].name, text.trim());
                                if debug_log() {
                                    eprintln!("[chat] host says {msg:?}");
                                }
                                self.broadcast_say(&msg);
                                m.say(&msg);
                                self.chat_out(&msg);
                                shown.push(msg);
                            }
                        }
                        Msg::Leave => {
                            self.link.disconnect(peer);
                            let r = self.remotes.remove(i);
                            let msg = format!("{} left", r.name);
                            self.broadcast_say(&msg);
                            m.say(&msg);
                            shown.push(msg);
                            if !r.here.is_empty() {
                                self.reseat_here();
                            }
                            self.send_rosters();
                            self.last_lobby = None;
                        }
                        _ => {}
                    }
                }
                LinkEvent::Unreliable { peer, data } => {
                    if data.first() != Some(&U_PAD) {
                        continue;
                    }
                    let Some(pads) = PadState::decode_list(&data) else { continue };
                    let p = pads[0];
                    if let Some(r) = self.remotes.iter_mut().find(|r| r.peer == peer) {
                        if !r.pad_seen || p.seq.wrapping_sub(r.pad.seq) < 0x8000 {
                            r.pad = p;
                            r.pad_seen = true;
                            r.pad2 = pads.get(1).copied();
                        }
                    }
                }
                LinkEvent::Refused(_) => {}
                LinkEvent::Turned { words, .. } => {
                    say(&words);
                    if !self.turned.contains(&words) {
                        self.turned.push(words.clone());
                        shown.push(words);
                    }
                }
            }
        }
        shown
    }

    pub fn aid_people(&self) -> Vec<(u8, String, String, Option<String>)> {
        let mut v = vec![(0u8, self.cfg.name.clone(), self.cfg.colour.clone(), self.my_aids.clone())];
        v.extend(self.remotes.iter().filter(|r| r.joined).map(|r| (r.n, r.name.clone(), r.colour.clone(), r.aids.clone())));
        v
    }

    fn send_aid_table(&mut self) {
        if self.my_aids.is_none() {
            return;
        }
        let rows: Vec<(u8, Option<String>)> = self.aid_people().into_iter().map(|p| (p.0, p.3)).collect();
        let b = Msg::AidTable { off: self.aid_rule_off, rows }.encode();
        if self.aids_sent.as_ref() == Some(&b) {
            return;
        }
        for r in self.remotes.iter().filter(|r| r.joined) {
            self.link.send_reliable(r.peer, &b);
        }
        self.aids_sent = Some(b);
    }

    fn team_name(&self, m: &Match, seat: i8) -> String {
        let t = if seat >= 1 { if m.human_team2 >= 0 { m.human_team2 } else { 1 - m.human_team.max(0) } } else { m.human_team };
        if t >= 0 { m.names.get(t as usize).cloned().unwrap_or_else(|| "a team".into()) } else { "a team".into() }
    }

    pub fn apply_remote(&mut self, h: &mut Human, m: &mut Match) {
        h.turn_host_name = self.cfg.name.clone();
        let mut tn: Vec<(i8, String, String)> = self
            .remotes
            .iter()
            .filter(|r| r.joined && r.ready)
            .map(|r| (if r.seat >= 1 { r.seat } else { r.seat_home }, r.name.clone(), r.colour.clone()))
            .filter(|t| t.0 >= 1)
            .collect();
        tn.sort_by_key(|t| t.0);
        h.turn_net = tn;
        h.net_auto_def = self.remotes.iter().filter(|r| r.joined && r.seat >= 1).map(|r| (r.seat, r.auto_def)).collect();
        self.turns_watch(h.turns.active() && !h.turns.remote);
        self.aim_free = h.any_free_aim();
        self.feet = crate::pick::feet_marks(h, m).into_iter().filter(|f| f.0 < 256).map(|(p, c)| (p as u8, [c.0, c.1, c.2])).collect();
        self.net_pick.clear();
        self.net_in_seats.clear();
        for s in 1..8i8 {
            for d in 0..2usize {
                if let Some(si) = h.net_seat(s, d) {
                    self.net_last_seat.insert(s + 8 * d as i8, si);
                    if m.multi() && si < m.seats.len() as i64 && !self.net_pick.contains_key(&s) {
                        let dd = m.seats.at(si).dict();
                        self.net_pick.insert(s, (dd.at("team").i() as i8, dd.at("slot").i() as i8));
                    }
                }
            }
            if m.multi() && !h.pick.humans.is_empty() && h.pick.humans.iter().any(|x| crate::pick::net_seat_of(x.src) == Some(s)) {
                self.net_in_seats.insert(s);
            }
        }
        let ws: Vec<(PeerId, Vec<u8>)> =
            self.remotes.iter().filter(|r| r.joined).map(|r| (r.peer, h.pick_wire(crate::pick::net_src(r.seat)).encode())).collect();
        if self.last_pick.as_ref() != Some(&ws) {
            for (p, w) in &ws {
                self.link.send_reliable(*p, w);
            }
            self.last_pick = Some(ws);
        }
        for t in std::mem::take(&mut h.chat_out) {
            let who = if self.cfg.name.trim().is_empty() { "host".to_string() } else { self.cfg.name.clone() };
            let msg = format!("{who}: {t}");
            self.broadcast_say(&msg);
            m.say(&msg);
            self.chat_out(&msg);
        }
        let mut present: Vec<i8> = vec![];
        let mut present2: Vec<i8> = vec![];
        let mut remote_say: Vec<String> = vec![];
        let started = self.started;
        for r in self.remotes.iter_mut().filter(|r| r.joined && r.ready && started && r.seat >= 1) {
            if r.seat == 1 {
                h.remote2_name = r.name.clone();
                h.remote2_colour = r.colour.clone();
                if h.remote2.is_none() {
                    h.remote2 = Some(RemotePad::default());
                    if !m.two_players() && !m.multi() && !h.pick.on {
                        if h.pick.wanted() {
                            h.pick_open(m);
                        } else {
                            m.human_team2 = 1 - m.human_team.max(0);
                            if m.human_team < 0 {
                                m.human_team = 0;
                            }
                            m.switch_human();
                            h.pad2.scheme = h.pad.scheme.clone();
                        }
                    }
                    remote_say.push(format!("{} joins the play: choosing a player", r.name));
                }
                present.push(1);
                let rp = h.remote2.as_mut().unwrap();
                copy_pad(rp, r);
            } else if h.pick.on || m.multi() {
                if !h.extra.iter().any(|e| e.seat == r.seat) {
                    h.extra.push(crate::input::NetExtra { seat: r.seat, name: r.name.clone(), colour: r.colour.clone(), pad: RemotePad::default() });
                    remote_say.push(format!("{} joins the play in place {}", r.name, r.seat + 1));
                }
                present.push(r.seat);
                let e = h.extra.iter_mut().find(|e| e.seat == r.seat).unwrap();
                e.name = r.name.clone();
                e.colour = r.colour.clone();
                copy_pad(&mut e.pad, r);
            } else {
                r.events.clear();
            }
            if r.pad2.is_some() && (h.pick.on || m.multi()) {
                if !h.second.iter().any(|e| e.seat == r.seat) {
                    h.second.push(crate::input::NetExtra { seat: r.seat, name: r.name.clone(), colour: String::new(), pad: RemotePad::default() });
                    remote_say.push(format!("{} brings a second pad", r.name));
                }
                present2.push(r.seat);
                let e = h.second.iter_mut().find(|e| e.seat == r.seat).unwrap();
                match r.here.first().and_then(|p| self.here_seats.iter().find(|h| h.of == r.n && h.name == p.name)) {
                    Some(p) => {
                        e.name = p.name.clone();
                        e.colour = p.colour.clone();
                    }
                    None => e.name = r.name.clone(),
                }
                copy_pad2(&mut e.pad, r);
            } else {
                r.events2.clear();
            }
        }
        for t in remote_say {
            say(&t);
        }
        if !present.contains(&1) && h.remote2.take().is_some() {
            if !m.multi() && !h.pick.on {
                m.human_team2 = -1;
                m.switch_human();
            } else {
                self.free_left_seat(h, m, 1);
            }
            say("the second seat is the computer's again");
        }
        let gone2: Vec<i8> = h.second.iter().map(|e| e.seat).filter(|s| !present2.contains(s) || !present.contains(s)).collect();
        for s in gone2 {
            h.second.retain(|e| e.seat != s);
            self.free_left_seat(h, m, s + 8);
            say(&format!("the second pad of the joiner in place {} is gone", s + 1));
        }
        let gone: Vec<i8> = h.extra.iter().map(|e| e.seat).filter(|s| !present.contains(s)).collect();
        for s in gone {
            h.extra.retain(|e| e.seat != s);
            self.free_left_seat(h, m, s);
            say(&format!("the joiner in place {} left", s + 1));
        }
        self.turns_remote(h);
        for r in self.remotes.iter_mut().filter(|r| r.seat < 1 || !r.ready) {
            r.events.clear();
            r.events2.clear();
        }
        self.send_lobby();
    }

    fn turns_watch(&mut self, on: bool) {
        let mut changed = false;
        if on {
            for r in self.remotes.iter_mut().filter(|r| r.joined && r.seat >= 1) {
                r.seat_home = r.seat;
                r.seat = -1;
                self.turns_moved.push(r.n);
                changed = true;
            }
        } else if !self.turns_moved.is_empty() {
            let moved = std::mem::take(&mut self.turns_moved);
            for r in self.remotes.iter_mut().filter(|r| moved.contains(&r.n) && r.seat < 0 && r.seat_home >= 1) {
                r.seat = r.seat_home;
                r.seat_home = -1;
                changed = true;
            }
        }
        if changed {
            self.send_rosters();
            self.last_lobby = None;
        }
    }

    fn turns_remote(&mut self, h: &mut Human) {
        let turning = h.turns.active() && !h.turns.remote;
        let place = h.turn_src().and_then(crate::pick::net_seat_of).filter(|_| turning);
        let mut found = false;
        if let Some(pl) = place {
            if let Some(r) = self.remotes.iter_mut().find(|r| r.joined && r.ready && r.seat < 1 && r.seat_home == pl) {
                if h.turn_pad.as_ref().is_none_or(|(p, _)| *p != pl) {
                    h.turn_pad = Some((pl, RemotePad::default()));
                }
                copy_pad(&mut h.turn_pad.as_mut().unwrap().1, r);
                found = true;
            }
        }
        if !found {
            h.turn_pad = None;
        }
        let (cur, between, players) = if turning { h.turns.wire() } else { (0, false, vec![]) };
        let bytes = Msg::Turns { cur, between, players }.encode();
        let peers: Vec<PeerId> = self.remotes.iter().filter(|r| r.joined).map(|r| r.peer).collect();
        let now = (peers, bytes);
        if self.last_turns.as_ref() != Some(&now) {
            for p in &now.0 {
                self.link.send_reliable(*p, &now.1);
            }
            self.last_turns = Some(now);
        }
    }

    fn free_left_seat(&mut self, h: &mut Human, m: &mut Match, joiner: i8) {
        let last = self.net_last_seat.remove(&joiner);
        let Some(si) = last.filter(|&si| m.multi() && vu_sim::fixes::seat_left_free() && si < m.seats.len() as i64) else { return };
        m.seats.remove_at(si as usize);
        let src = crate::pick::net_src_d(joiner % 8, (joiner / 8) as usize);
        for x in h.pick.humans.iter_mut() {
            if x.src == src {
                x.seat = -1;
            } else if x.seat > si {
                x.seat -= 1;
            }
        }
        for v in self.net_last_seat.values_mut() {
            if *v > si {
                *v -= 1;
            }
        }
        if m.cur_seat >= 0 {
            m.seat_out();
        }
        m.refresh_seats();
        m.human = m.step_human_();
        say(&format!("seat {si} freed (joiner in place {}{}): {} seat(s) left, the joiner's player is the computer's", joiner % 8 + 1, if joiner >= 8 { ", second pad" } else { "" }, m.seats.len()));
    }

    pub fn after_tick(&mut self, m: &mut Match) {
        self.ticks += 1;
        self.send_aid_table();
        self.since_setup_check += 1;
        if self.since_setup_check >= 30 {
            self.since_setup_check = 0;
            let names = [m.names.first().cloned().unwrap_or_default(), m.names.get(1).cloned().unwrap_or_default()];
            let statics = statics_of(m);
            if names != self.names || statics != self.statics || m.pickup != self.pickup {
                self.names = names;
                self.statics = statics;
                self.pickup = m.pickup;
                let setup = Msg::Setup { seed: self.seed, names: self.names.clone(), statics: self.statics.clone(), pickup: self.pickup }.encode();
                let targets: Vec<PeerId> = self.remotes.iter().filter(|r| r.joined).map(|r| r.peer).collect();
                for p in targets {
                    self.link.send_reliable(p, &setup);
                }
                self.setups_sent += 1;
                say(&format!("a new game: setup sent again to the joiners (teams \"{}\" and \"{}\")", self.names[0], self.names[1]));
            }
        }
        let mut fresh: Vec<String> = vec![];
        for i in 0..m.events.len() {
            let e = m.events.at(i as i64).dict();
            let key = (e.at("t").f().to_bits(), e.at("text").s().to_string());
            if !self.sent_says.contains(&key) {
                fresh.push(key.1.clone());
                self.sent_says.push_back(key);
                if self.sent_says.len() > 120 {
                    self.sent_says.pop_front();
                }
            }
        }
        if !fresh.is_empty() {
            let targets: Vec<PeerId> = self.remotes.iter().filter(|r| r.joined).map(|r| r.peer).collect();
            for t in fresh {
                let b = Msg::Say { text: t }.encode();
                for &p in &targets {
                    self.link.send_reliable(p, &b);
                }
            }
        }
        self.since_send += 1;
        let every = (TICKS_PER_SEC as u32 / self.cfg.hz).max(1);
        if self.since_send < every {
            return;
        }
        self.since_send = 0;
        let targets: Vec<(PeerId, i8)> = self.remotes.iter().filter(|r| r.joined && r.ready && self.started).map(|r| (r.peer, r.seat)).collect();
        if targets.is_empty() {
            return;
        }
        let mut snap = capture(m, self.ticks);
        snap.feet = self.feet.clone();
        snap.aim_free = self.aim_free && snap.aim.is_some();
        let mut b = proto::encode_snapshot(&snap);
        for keep in [16usize, 0] {
            if b.len() <= vu_net::link::MAX_UNRELIABLE.saturating_sub(16) || snap.aim_path.is_empty() {
                break;
            }
            snap.aim_path = if keep == 0 { Vec::new() } else { thin_path(&snap.aim_path.iter().map(|p| v3(*p)).collect::<Vec<_>>(), keep) };
            b = proto::encode_snapshot(&snap);
        }
        self.max_snapshot_bytes = self.max_snapshot_bytes.max(b.len());
        let mut own: std::collections::HashMap<i8, Vec<u8>> = Default::default();
        for &s in &self.net_in_seats {
            let (t, sl) = self.net_pick.get(&s).copied().unwrap_or((-1, 0));
            let mut s1 = snap.clone();
            s1.human_team2 = t;
            s1.own_slot = sl;
            own.insert(s, proto::encode_snapshot(&s1));
        }
        for (p, seat) in targets {
            self.link.send_unreliable(p, own.get(&seat).unwrap_or(&b));
        }
        self.sent += 1;
        if self.trace.on() {
            let w = self.trace.wall_ms();
            self.trace.line(format!("[send] tick={} wall_ms={:.3} bytes={}", snap.tick, w, b.len()));
            if !snap.arrows.is_empty() {
                self.trace.line(format!("[sarr] tick={} {}", snap.tick, arrows_text(&snap.arrows)));
            }
        }
    }

    pub fn status(&self, m: &Match) -> NetStatus {
        let mut st = NetStatus {
            role: Some(NetRole::Host),
            phase: if self.error.is_some() { NetPhase::Failed } else { NetPhase::Playing },
            error: self.error.clone(),
            build: self.cfg.build.clone(),
            my_name: self.cfg.name.clone(),
            my_n: 0,
            my_seat: 0,
            host_name: self.cfg.name.clone(),
            port: self.port,
            addresses: self.addresses.clone(),
            peer_addr: String::new(),
            local_addr: self.link.local_addr().map(|a| a.to_string()).unwrap_or_default(),
            snapshots: self.sent,
            loss_pct: self.link.loss_percent(),
            ..Default::default()
        };
        (st.chat, st.chat_age) = self.chat.recent(5);
        st.host_started = self.started;
        st.host_solo = self.solo;
        st.host_choosing = self.choosing;
        st.host_choice = self.choice.clone();
        st.host_settings = self.settings.clone();
        st.host_hold = self.hold.clone();
        st.controls = self.host_controls.clone();
        st.my_colour = self.cfg.colour.clone();
        st.players.push(PlayerRow { n: 0, name: self.cfg.name.clone(), seat: 0, you: true, host: true, rtt_ms: 0.0, controls: self.host_controls.clone(), colour: self.cfg.colour.clone(), ready: false });
        let peers = self.link.peers();
        for r in self.remotes.iter().filter(|r| r.joined) {
            let rtt = peers.iter().find(|p| p.id == r.peer).map_or(0.0, |p| p.rtt_ms);
            st.players.push(PlayerRow { n: r.n, name: r.name.clone(), seat: r.seat, you: false, host: false, rtt_ms: rtt, controls: r.controls.clone(), colour: r.colour.clone(), ready: r.room_ready });
        }
        st.places = self.place_list();
        st.here = self.here_seats.clone();
        let joined = self.remotes.iter().filter(|r| r.joined).count();
        st.line = if let Some(e) = &self.error {
            e.clone()
        } else if joined == 0 {
            format!("Hosting: nobody has joined yet. Others join at {} (port {}).", self.addresses.first().cloned().unwrap_or_else(|| "this computer's address".into()), self.port)
        } else {
            format!("Hosting: {} joined ({} vs {}).", joined, m.names.first().cloned().unwrap_or_default(), m.names.get(1).cloned().unwrap_or_default())
        };
        st
    }

    pub fn stop(&mut self) {
        let peers: Vec<PeerId> = self.remotes.iter().map(|r| r.peer).collect();
        for p in peers {
            self.link.disconnect(p);
        }
        if let Some(b) = &mut self.beacon {
            b.stop();
        }
        let s = self.link.stats();
        say(&format!(
            "host stats: {} datagrams sent ({} bytes), {} received, {} dropped by the loss hook, {} reliable resends, {} snapshots (largest {} bytes)",
            s.sent, s.bytes_sent, s.received, s.dropped_by_hook, s.resent, self.sent, self.max_snapshot_bytes
        ));
    }

    pub fn take_notes(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notes)
    }
}

pub struct Mirrored {
    pub setup_seed: Option<i64>,
}

pub struct JoinSession {
    pub chat: ChatLog,
    pub host_left: bool,
    link: UdpLink,
    pub cfg: NetConfig,
    host_addr: String,
    pub phase: NetPhase,
    pub error: Option<String>,
    pub my_n: u8,
    pub my_seat: i8,
    pub host_name: String,
    roster: Vec<RosterEntry>,
    pub setup: Option<(i64, [String; 2], Vec<StaticPlayer>)>,
    pub setup_pickup: bool,
    setup_applied: bool,
    snaps: VecDeque<(Snapshot, f64)>,
    started: Instant,
    offset: Option<f64>,
    pub render_tick: f64,
    pad_seq: u16,
    tick_n: u32,
    pub received: u64,
    pub says: Vec<String>,
    peer_addr: String,
    pub trace: Trace,
    pub last_snap_tick: u32,
    delay_ticks: f64,
    lost_at: Option<Instant>,
    last_try: Instant,
    pub setups_seen: u32,
    seek: Option<Browser>,
    found: Vec<FoundGame>,
    last_blend: Option<Snapshot>,
    pick_in: Option<(bool, i8, String, Vec<proto::PickWire>)>,
    turns_in: Option<(u8, bool, Vec<proto::TurnWire>)>,
    turns_on: bool,
    controls: Option<(String, bool)>,
    controls_sent: bool,
    pub lobby: Option<LobbyIn>,
    watching_solo: bool,
    ready: bool,
    ready_sent: bool,
    pub my_aids: Option<String>,
    aids_sent: Option<String>,
    pub aid_table: Option<(bool, Vec<(u8, Option<String>)>)>,
    seats_total: u8,
    here_mine: Vec<HerePlayer>,
    here_sent: Option<Vec<HerePlayer>>,
    pub my_auto_def: [bool; 2],
    auto_def_sent: Option<[bool; 2]>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct LobbyIn {
    pub started: bool,
    pub solo: bool,
    pub choosing: bool,
    pub choice: String,
    pub people: Vec<proto::LobbyPerson>,
    pub settings: Vec<String>,
    pub hold: String,
}

impl JoinSession {
    pub fn take_pick(&mut self) -> Option<(bool, i8, String, Vec<proto::PickWire>)> {
        self.pick_in.take()
    }

    pub fn take_turns(&mut self, h: &mut Human) -> bool {
        let Some((cur, between, players)) = self.turns_in.take() else { return false };
        let on = !players.is_empty();
        h.turns.from_wire(cur, between, players);
        self.turns_on = on;
        true
    }

    pub fn start(cfg: &NetConfig) -> JoinSession {
        let mut link = UdpLink::new(vu_net::GAME, &cfg.build);
        link.set_password(&cfg.password);
        let mut phase = NetPhase::Connecting;
        let mut error = None;
        match cfg.target() {
            Ok((h, p)) => match link.connect(&h, p) {
                Ok(()) => say(&format!(
                    "joining {h}:{p} from {:?}, build \"{}\", loss hook {}%",
                    link.local_addr(),
                    cfg.build,
                    link.loss_percent()
                )),
                Err(Refusal::BadAddress(_)) => {
                    phase = NetPhase::Failed;
                    error = Some(iq_lobby::unreachable(&cfg.address, "name or service not known"));
                }
                Err(e) => {
                    phase = NetPhase::Failed;
                    error = Some(e.words(&cfg.address));
                }
            },
            Err(e) => {
                phase = NetPhase::Failed;
                error = Some(e.words(&cfg.address));
            }
        }
        if let Some(e) = &error {
            say(e);
        }
        JoinSession {
            link,
            cfg: cfg.clone(),
            host_addr: cfg.address.clone(),
            phase,
            error,
            my_n: 0,
            my_seat: -1,
            host_name: String::new(),
            roster: vec![],
            setup: None,
            setup_pickup: false,
            setup_applied: false,
            snaps: VecDeque::new(),
            started: Instant::now(),
            offset: None,
            render_tick: 0.0,
            pad_seq: 0,
            tick_n: 0,
            received: 0,
            says: vec![],
            peer_addr: String::new(),
            trace: Trace::from_env(),
            last_snap_tick: 0,
            delay_ticks: (TICKS_PER_SEC / cfg.hz as f64) * 2.2,
            lost_at: None,
            host_left: false,
            chat: ChatLog::default(),
            last_try: Instant::now(),
            setups_seen: 0,
            seek: None,
            found: vec![],
            last_blend: None,
            pick_in: None,
            turns_in: None,
            turns_on: false,
            controls: None,
            controls_sent: false,
            lobby: None,
            watching_solo: false,
            ready: false,
            ready_sent: true,
            my_aids: None,
            aids_sent: None,
            aid_table: None,
            seats_total: 0,
            here_mine: vec![],
            here_sent: None,
            my_auto_def: [false; 2],
            auto_def_sent: None,
        }
    }

    pub fn set_here(&mut self, players: &[HerePlayer]) {
        if self.here_mine != players {
            self.here_mine = players.to_vec();
        }
    }

    pub fn set_ready(&mut self, on: bool) {
        if self.ready != on {
            self.ready = on;
            self.ready_sent = false;
        }
    }

    pub fn choose_controls(&mut self, device: &str, pad: bool) {
        if self.controls.as_ref().map(|c| (c.0.as_str(), c.1)) != Some((device, pad)) {
            self.controls = Some((device.to_string(), pad));
            self.controls_sent = false;
        }
    }

    pub fn controls_chosen(&self) -> bool {
        self.controls.is_some()
    }

    pub fn watch_solo(&mut self) {
        self.watching_solo = true;
    }

    pub fn screen(&self) -> JoinScreen {
        if !matches!(self.phase, NetPhase::Joined | NetPhase::Playing) {
            return JoinScreen::Play;
        }
        if self.controls.is_none() {
            return JoinScreen::Controls;
        }
        match &self.lobby {
            None if self.phase == NetPhase::Playing => JoinScreen::Play,
            None => JoinScreen::Waiting,
            Some(l) if !l.started => JoinScreen::Waiting,
            Some(l) if l.solo && !self.watching_solo && !self.turns_on => JoinScreen::SoloNotice,
            Some(_) => JoinScreen::Play,
        }
    }

    pub fn seek_lan(&mut self) {
        if self.seek.is_none() {
            self.seek = Some(Browser::new(Some(&self.cfg.game)));
        }
    }

    fn now_ticks(&self) -> f64 {
        self.started.elapsed().as_secs_f64() * TICKS_PER_SEC
    }

    fn pump(&mut self) {
        for ev in self.link.poll() {
            match ev {
                LinkEvent::Connected { addr, .. } => {
                    self.peer_addr = addr.to_string();
                    if self.lost_at.take().is_some() {
                        self.snaps.clear();
                        self.offset = None;
                        self.last_snap_tick = 0;
                        self.last_blend = None;
                        self.error = None;
                        self.says.push(format!("Back in {}'s game", if self.host_name.is_empty() { "the host" } else { self.host_name.as_str() }));
                    }
                    self.phase = NetPhase::Joined;
                    self.controls_sent = false;
                    self.ready_sent = !self.ready;
                    self.aids_sent = None;
                    self.here_sent = None;
                    self.auto_def_sent = None;
                    self.lobby = None;
                    say(&format!("connected to the host at {addr} (this computer's end: {:?})", self.link.local_addr()));
                    let b = Msg::Join { name: self.cfg.name.clone(), colour: self.cfg.colour.clone() }.encode();
                    self.link.send_reliable(HOST_ID, &b);
                }
                LinkEvent::Turned { .. } => {}
                LinkEvent::Refused(r) if self.lost_at.is_some() && !matches!(r, Refusal::WrongBuild { .. } | Refusal::Full | Refusal::WrongGame { .. } | Refusal::Password(_)) => {
                    say("the host is not there yet");
                }
                LinkEvent::Refused(r) => {
                    self.lost_at = None;
                    self.phase = NetPhase::Failed;
                    let w = refusal_words(&r, &self.host_addr, &self.cfg.build);
                    say(&format!("refused: {w}"));
                    self.error = Some(w);
                }
                LinkEvent::Disconnected { why, .. } => {
                    if self.phase == NetPhase::Failed || self.phase == NetPhase::Lost {
                        continue;
                    }
                    let w = format!("Lost {}'s game. Trying again...", if self.host_name.is_empty() { "the host" } else { self.host_name.as_str() });
                    say(&format!("{w} ({})", if why == LostWhy::Left { "the host left" } else { "no answer" }));
                    if why == LostWhy::Left {
                        let who = if self.host_name.is_empty() { "The host".to_string() } else { self.host_name.clone() };
                        say(&format!("{who} ended the game: leaving it now"));
                        self.says.push(format!("{who} left the game"));
                        self.phase = NetPhase::Lost;
                        self.host_left = true;
                        self.lost_at = None;
                        self.error = Some(format!("{who} ended the game."));
                        continue;
                    }
                    self.phase = NetPhase::Reconnecting;
                    self.lost_at = Some(Instant::now());
                    self.last_try = Instant::now();
                    self.error = None;
                }
                LinkEvent::Reliable { data, .. } => match Msg::decode(&data) {
                    Some(Msg::Roster { you, host_name, entries, seats }) => {
                        self.seats_total = seats;
                        self.my_n = you;
                        self.host_name = host_name;
                        self.my_seat = entries.iter().find(|e| e.n == you).map_or(-1, |e| e.seat);
                        self.roster = entries;
                    }
                    Some(Msg::Setup { seed, names, statics, pickup }) => {
                        self.setup_pickup = pickup;
                        say(&format!("setup: seed {seed}, teams \"{}\" and \"{}\"", names[0], names[1]));
                        self.setup = Some((seed, names, statics));
                        self.setup_applied = false;
                        self.setups_seen += 1;
                        self.snaps.clear();
                        self.offset = None;
                        self.last_blend = None;
                    }
                    Some(Msg::Pick { on, you, note, humans }) => {
                        self.pick_in = Some((on, you, note, humans));
                    }
                    Some(Msg::Turns { cur, between, players }) => {
                        self.turns_in = Some((cur, between, players));
                    }
                    Some(Msg::AidTable { off, rows }) if self.my_aids.is_some() => {
                        let rows = rows.into_iter().map(|(n, ids)| (n, ids.map(|t| iq_common::aids::encode(&iq_common::aids::decode(&t))))).collect();
                        self.aid_table = Some((off, rows));
                    }
                    Some(Msg::Lobby { started, solo, choosing, choice, people, settings, hold }) => {
                        if started && !self.lobby.as_ref().is_some_and(|l| l.started && l.solo == solo) {
                            self.watching_solo = false;
                        }
                        self.lobby = Some(LobbyIn { started, solo, choosing, choice, people, settings, hold });
                    }
                    Some(Msg::Say { text }) => {
                        if debug_log() {
                            eprintln!("[say] {text:?}");
                        }
                        self.says.push(text)
                    }
                    Some(Msg::Chat { text }) => {
                        let text: String = text.chars().filter(|c| !c.is_control()).take(140).collect();
                        self.chat.heard(&text);
                    }
                    _ => {}
                },
                LinkEvent::Unreliable { data, .. } => {
                    if data.first() == Some(&U_SNAP) {
                        if let Some(s) = proto::decode_snapshot(&data) {
                            self.on_snapshot(s);
                        }
                    }
                }
            }
        }
        if let Some(sk) = &mut self.seek {
            if sk.poll(Instant::now()) {
                self.found = sk.games();
            }
        }
    }

    fn on_snapshot(&mut self, s: Snapshot) {
        let now = self.now_ticks();
        if let Some((n, _)) = self.snaps.back() {
            if s.tick.wrapping_sub(n.tick) >= 0x8000_0000 || s.tick == n.tick {
                return;
            }
        }
        let lat = now - s.tick as f64;
        self.offset = Some(match self.offset {
            None => lat,
            Some(o) if lat < o => lat,
            Some(o) => o + 0.02 * (lat - o),
        });
        self.received += 1;
        self.last_snap_tick = s.tick;
        if self.trace.on() {
            let w = self.trace.wall_ms();
            self.trace.line(format!("[recv] tick={} wall_ms={:.3} from={}", s.tick, w, self.peer_addr));
        }
        self.snaps.push_back((s, now));
        while self.snaps.len() > 32 {
            self.snaps.pop_front();
        }
        self.phase = NetPhase::Playing;
    }

    pub fn step(&mut self, m: &mut Match, pad: &NetPadOut) -> Mirrored {
        self.pump();
        if let Some(t) = self.lost_at {
            if t.elapsed().as_secs_f64() >= RECONNECT_SECS {
                self.lost_at = None;
                self.phase = NetPhase::Lost;
                let w = format!("Lost {}'s game.", if self.host_name.is_empty() { "the host" } else { self.host_name.as_str() });
                say(&format!("{w} Back to the lobby."));
                self.error = Some(w);
            } else if self.last_try.elapsed().as_secs_f64() >= 2.0 {
                self.last_try = Instant::now();
                let mut link = UdpLink::new(vu_net::GAME, &self.cfg.build);
                link.set_password(&self.cfg.password);
                if let Ok((h, p)) = self.cfg.target() {
                    if link.connect(&h, p).is_ok() {
                        self.link = link;
                    }
                }
            }
        }
        let mut out = Mirrored { setup_seed: None };
        if let Some((seed, _, _)) = &self.setup {
            if !self.setup_applied {
                self.setup_applied = true;
                out.setup_seed = Some(*seed);
            }
        }
        if self.phase == NetPhase::Joined || self.phase == NetPhase::Playing {
            if !self.controls_sent {
                if let Some((d, p)) = self.controls.clone() {
                    self.link.send_reliable(HOST_ID, &Msg::Controls { device: d, pad: p }.encode());
                    self.controls_sent = true;
                }
            }
            if !self.ready_sent {
                self.link.send_reliable(HOST_ID, &Msg::Ready { on: self.ready }.encode());
                self.ready_sent = true;
            }
            if let Some(a) = self.my_aids.clone().filter(|a| self.aids_sent.as_ref() != Some(a)) {
                self.link.send_reliable(HOST_ID, &Msg::Aids { ids: a.clone() }.encode());
                self.aids_sent = Some(a);
            }
            if self.auto_def_sent != Some(self.my_auto_def) {
                self.link.send_reliable(HOST_ID, &Msg::AutoDef { on: self.my_auto_def.to_vec() }.encode());
                self.auto_def_sent = Some(self.my_auto_def);
            }
            if self.here_sent.as_ref() != Some(&self.here_mine) && !(self.here_sent.is_none() && self.here_mine.is_empty()) {
                self.link.send_reliable(HOST_ID, &Msg::Here { players: self.here_mine.clone() }.encode());
                self.here_sent = Some(self.here_mine.clone());
            }
            for &(index, pressed) in &pad.buttons {
                let b = Msg::PadButton { index: index as u8, pressed }.encode();
                self.link.send_reliable(HOST_ID, &b);
            }
            for &(index, pressed) in &pad.buttons2 {
                let b = Msg::PadButton { index: (index as u8 & 0x7f) | 0x80, pressed }.encode();
                self.link.send_reliable(HOST_ID, &b);
            }
            for t in &pad.chat {
                self.link.send_reliable(HOST_ID, &Msg::Chat { text: t.clone() }.encode());
            }
            self.tick_n += 1;
            if self.tick_n % 2 == 0 {
                self.pad_seq = self.pad_seq.wrapping_add(1);
                let p = PadState { seq: self.pad_seq, ls: [pad.ls.0, pad.ls.1], rs: [pad.rs.0, pad.rs.1], lt: pad.lt, rt: pad.rt, right: [pad.right.0, pad.right.1], up: [pad.up.0, pad.up.1] };
                let mut pads = vec![p];
                if let Some(q) = &pad.pad2 {
                    pads.push(PadState { ls: [q.ls.0, q.ls.1], rs: [q.rs.0, q.rs.1], lt: q.lt, rt: q.rt, ..p });
                }
                self.link.send_unreliable(HOST_ID, &PadState::encode_list(&pads));
            }
        }
        for t in std::mem::take(&mut self.says) {
            m.say(&t);
        }
        if let (Some(off), true) = (self.offset, self.snaps.len() >= 1) {
            let newest = self.snaps.back().unwrap().0.tick as f64;
            let target = (self.now_ticks() - off - self.delay_ticks).min(newest);
            self.render_tick = target;
            let oldest = self.snaps.front().unwrap().0.tick as f64;
            let target = target.max(oldest);
            let mut pair = None;
            for w in 0..self.snaps.len().saturating_sub(1) {
                let (a, b) = (&self.snaps[w].0, &self.snaps[w + 1].0);
                if (a.tick as f64) <= target && target < b.tick as f64 {
                    pair = Some((a, b, ((target - a.tick as f64) / (b.tick - a.tick) as f64) as f32));
                    break;
                }
            }
            let snap = match pair {
                Some((a, b, f)) => Snapshot::blend(a, b, f),
                None => self.snaps.back().unwrap().0.clone(),
            };
            apply(m, &snap, self.my_seat);
            self.last_blend = Some(snap);
        }
        out
    }

    pub fn apply_setup(&self, m: &mut Match) {
        if let Some((_, names, statics)) = &self.setup {
            m.pickup = self.setup_pickup;
            m.names = names.to_vec();
            for (id, s) in statics.iter().enumerate() {
                if let Some(p) = m.pl.get_mut(id) {
                    p.height = s.height as f64;
                    p.lefty = s.lefty;
                    p.number = s.number as i64;
                }
            }
        }
    }

    pub fn last_mirror(&self) -> Option<&Snapshot> {
        self.last_blend.as_ref()
    }

    pub fn status(&self, m: &Match) -> NetStatus {
        let peers = self.link.peers();
        let mut st = NetStatus {
            role: Some(NetRole::Join),
            phase: self.phase,
            error: self.error.clone(),
            build: self.cfg.build.clone(),
            my_name: self.cfg.name.clone(),
            my_n: self.my_n,
            my_seat: self.my_seat,
            host_name: self.host_name.clone(),
            port: self.cfg.port,
            peer_addr: self.peer_addr.clone(),
            local_addr: self.link.local_addr().map(|a| a.to_string()).unwrap_or_default(),
            games_found: self.found.clone(),
            snapshots: self.received,
            rtt_ms: peers.first().map_or(0.0, |p| p.rtt_ms),
            loss_pct: self.link.loss_percent(),
            retry_left: self.lost_at.map_or(0.0, |t| (RECONNECT_SECS - t.elapsed().as_secs_f64()).max(0.0) as f32),
            ..Default::default()
        };
        (st.chat, st.chat_age) = self.chat.recent(5);
        let mine = self.controls.as_ref().map(|c| c.0.clone()).unwrap_or_default();
        st.join_screen = self.screen();
        st.host_left = self.host_left;
        st.controls = mine.clone();
        if let Some(l) = &self.lobby {
            st.host_started = l.started;
            st.host_solo = l.solo;
            st.host_choosing = l.choosing;
            st.host_choice = l.choice.clone();
            st.host_settings = l.settings.clone();
            st.host_hold = l.hold.clone();
        } else {
            st.host_started = self.phase == NetPhase::Playing;
        }
        let ctl_of = |name: &str, host: bool| -> String {
            self.lobby.as_ref().and_then(|l| l.people.iter().find(|p| p.host == host && p.name == name)).map(|p| p.controls.clone()).unwrap_or_default()
        };
        st.my_colour = self.roster.iter().find(|e| e.n == self.my_n).map(|e| e.colour.clone()).filter(|c| !c.is_empty()).unwrap_or_else(|| self.cfg.colour.clone());
        st.players.push(PlayerRow { n: 0, name: self.host_name.clone(), seat: 0, you: false, host: true, rtt_ms: st.rtt_ms, controls: ctl_of(&self.host_name, true), colour: String::new(), ready: false });
        let ready_of = |name: &str| self.lobby.as_ref().and_then(|l| l.people.iter().find(|p| !p.host && p.name == name)).is_some_and(|p| p.ready);
        for e in &self.roster {
            let you = e.n == self.my_n;
            let controls = if you { mine.clone() } else { ctl_of(&e.name, false) };
            let ready = if you { self.ready } else { ready_of(&e.name) };
            st.players.push(PlayerRow { n: e.n, name: e.name.clone(), seat: e.seat, you, host: false, rtt_ms: 0.0, controls, colour: e.colour.clone(), ready });
        }
        st.places.push(Place { seat: 0, label: "Place 1".into(), who: Some(self.host_name.clone()), open: false });
        st.here = self.lobby.as_ref().map(|l| here_rows(&l.settings)).unwrap_or_default();
        let seats = 2.max(self.roster.iter().map(|e| e.seat as i32 + 1).max().unwrap_or(0)).max(self.seats_total as i32).max(st.here.iter().map(|h| h.seat as i32 + 1).max().unwrap_or(0));
        for s in 1..seats {
            let who = self.roster.iter().find(|e| e.seat as i32 == s).map(|e| e.name.clone()).or_else(|| st.here.iter().find(|h| h.seat as i32 == s).map(|h| h.name.clone()));
            st.places.push(Place { seat: s as i8, label: format!("Place {}", s + 1), who, open: true });
        }
        st.line = match self.phase {
            NetPhase::Connecting => format!("Joining {} ...", self.host_addr),
            NetPhase::Joined => format!("Joined {}'s game: waiting for the game to start.", if self.host_name.is_empty() { "the host" } else { self.host_name.as_str() }),
            NetPhase::Playing => {
                if self.my_seat >= 0 {
                    format!("You are playing {} in {}'s game.", m.names.get(m.human_team.max(0) as usize).cloned().unwrap_or_default(), self.host_name)
                } else {
                    format!("You are watching {}'s game.", self.host_name)
                }
            }
            NetPhase::Reconnecting => format!("Lost {}'s game. Trying again...", if self.host_name.is_empty() { "the host" } else { self.host_name.as_str() }),
            NetPhase::Lost => self.error.clone().unwrap_or_default(),
            NetPhase::Failed => self.error.clone().unwrap_or_default(),
            NetPhase::Off => String::new(),
        };
        st
    }

    pub fn stop(&mut self) {
        let b = Msg::Leave.encode();
        self.link.send_reliable(HOST_ID, &b);
        self.link.poll();
        self.link.disconnect(HOST_ID);
        let s = self.link.stats();
        say(&format!(
            "joiner stats: {} datagrams sent, {} received, {} dropped by the loss hook, {} reliable resends, {} snapshots received",
            s.sent, s.received, s.dropped_by_hook, s.resent, self.received
        ));
    }
}

fn stk_log(h: &Human, tick: u32, ts: &mut Trace) {
    if ts.on() && !(h.extra.is_empty() && h.second.is_empty()) {
        let mut parts: Vec<String> = h.extra.iter().map(|e| format!("s{}={:.2},{:.2}", e.seat, e.pad.ls.0, e.pad.ls.1)).collect();
        parts.extend(h.second.iter().map(|e| format!("b{}={:.2},{:.2}", e.seat, e.pad.ls.0, e.pad.ls.1)));
        ts.line(format!("[stk] tick={tick} {}", parts.join(" ")));
    }
}

fn sim_seed_log(m: &mut Match, tick: u32, ts: &mut Trace, stick: (f32, f32)) {
    if !ts.on() {
        return;
    }
    let mut l = format!("[host] tick={tick} h={} off={} ph={} stick={:.2},{:.2} w={:.3}", m.human.map_or(-1, |h| h as i64), m.offence, m.phase, stick.0, stick.1, ts.wall_ms());
    for p in m.pl.iter() {
        l.push_str(&format!(" {:.3},{:.3}", p.pos.x, p.pos.z));
    }
    l.push_str(&format!(" d={:.3},{:.3},{:.3}", m.disc.pos.x, m.disc.pos.y, m.disc.pos.z));
    ts.line(l);
}

pub fn run_headless_host(cfg: &NetConfig, frames: u64, seed: i64) {
    let c = crate::args::init(false);
    let mut m = Match::new(seed, c.human_side());
    m.async_ai = false;
    crate::input::setup_match(&mut m);
    let mut h = Human::new(c);
    let mut host = HostSession::start(cfg, &m, seed);
    if host.error.is_some() {
        eprintln!("vu_net: {}", host.error.clone().unwrap());
        std::process::exit(3);
    }
    let wait: f64 = std::env::var("VU_NET_WAIT").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let t0 = Instant::now();
    let want: usize = std::env::var("VU_NET_JOINERS").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    while t0.elapsed().as_secs_f64() < wait && host.remotes.iter().filter(|r| r.joined && r.seat >= 1).count() < want {
        host.poll(&mut m);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let start = Instant::now();
    for f in 0..frames {
        host.poll(&mut m);
        host.apply_remote(&mut h, &mut m);
        let hold = h.drive(&mut m);
        if h.quit {
            break;
        }
        if !hold {
            m.step(DT);
            host.after_tick(&mut m);
            let tick = host.ticks;
            let stick = h.remote2.as_ref().map_or((0.0, 0.0), |r| r.ls);
            sim_seed_log(&mut m, tick, &mut host.trace, stick);
            stk_log(&h, tick, &mut host.trace);
        } else if h.pick.on {
            host.after_tick(&mut m);
        }
        let due = start + std::time::Duration::from_secs_f64((f + 1) as f64 / TICKS_PER_SEC);
        let now = Instant::now();
        if due > now {
            std::thread::sleep(due - now);
        }
    }
    let t = Instant::now();
    while t.elapsed().as_millis() < 300 {
        host.poll(&mut m);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    h.log_state(&mut m, "end");
    let st = host.status(&m);
    eprintln!("vu_net: host status at the end: {:?}", st.players);
    host.stop();
}

pub fn run_headless_join(cfg: &NetConfig, frames: u64, seed: i64) {
    let c = crate::args::init(false);
    JOINER.store(true, Ordering::Relaxed);
    let mut m = Match::new(seed, c.human_side());
    m.async_ai = false;
    crate::input::setup_match(&mut m);
    let mut h = Human::new(c);
    let mut join = JoinSession::start(cfg);
    join.choose_controls("scripted pad", true);
    if join.phase == NetPhase::Failed {
        eprintln!("vu_net: could not join: {}", join.error.clone().unwrap_or_default());
        std::process::exit(4);
    }
    let start = Instant::now();
    let mut f = 0u64;
    let mut last_seed = seed;
    let mut mirrored_frames = 0u64;
    while f < frames {
        let pad = h.net_collect(&mut m);
        if h.quit {
            break;
        }
        let o = join.step(&mut m, &pad);
        if let Some((on, you, note, hs)) = join.take_pick() {
            h.pick_from_net(on, you, note, hs);
        }
        if let Some(sd) = o.setup_seed {
            if sd != last_seed {
                last_seed = sd;
                m = Match::new(sd, c.human_side());
                m.async_ai = false;
                crate::input::setup_match(&mut m);
            }
            join.apply_setup(&mut m);
        }
        match join.phase {
            NetPhase::Failed | NetPhase::Lost => {
                eprintln!("vu_net: {}", join.error.clone().unwrap_or_default());
                join.stop();
                std::process::exit(5);
            }
            NetPhase::Playing => {
                if join.trace.on() {
                    let mut l = format!("[mirror] f={f} rtick={:.3} w={:.3}", join.render_tick, join.trace.wall_ms());
                    for p in m.pl.iter() {
                        l.push_str(&format!(" {:.3},{:.3}", p.pos.x, p.pos.z));
                    }
                    l.push_str(&format!(" d={:.3},{:.3},{:.3}", m.disc.pos.x, m.disc.pos.y, m.disc.pos.z));
                    join.trace.line(l);
                    mirror_arrows_log(&mut join.trace);
                }
                mirrored_frames += 1;
                f += 1;
            }
            _ => {
                if start.elapsed().as_secs() > 30 {
                    eprintln!("vu_net: gave up waiting for the game");
                    std::process::exit(6);
                }
            }
        }
        let due = Instant::now() + std::time::Duration::from_secs_f64(1.0 / TICKS_PER_SEC);
        let now = Instant::now();
        if due > now {
            std::thread::sleep(due - now);
        }
    }
    let st = join.status(&m);
    eprintln!(
        "vu_net: joiner end: seat {} players {:?}; {} snapshots, {} mirrored frames, peer {}; score {:?}",
        st.my_seat,
        st.players.iter().map(|p| (&p.name[..], p.seat)).collect::<Vec<_>>(),
        join.received,
        mirrored_frames,
        st.peer_addr,
        m.score
    );
    join.stop();
}

pub enum NetSession {
    Host(HostSession),
    Join(JoinSession),
}

pub struct NetPlugin {
    pub cfg: Option<NetConfig>,
    pub seed: i64,
}

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        let seed = self.seed;
        if let Some(cfg) = &self.cfg {
            if cfg.role == NetRole::Join {
                JOINER.store(true, Ordering::Relaxed);
            }
        }
        app.insert_resource(NetStatus { role: self.cfg.as_ref().map(|c| c.role), ..Default::default() }).insert_resource(NetCfg(self.cfg.clone(), seed));
        app.add_systems(Startup, net_start);
        app.add_systems(FixedPreUpdate, net_host_pre.before(crate::input::drive_human).run_if(not_joiner_run));
        app.add_systems(FixedUpdate, net_host_post.after(crate::sim::step_sim).run_if(not_joiner_run));
        app.add_systems(FixedUpdate, net_join_tick.run_if(joiner_run));
        app.add_systems(Update, (net_asks, net_host_menu, net_publish, chat_gate, net_lost, net_to_ui).chain());
        app.add_systems(Last, net_exit);
    }
}

#[derive(Resource)]
struct NetCfg(Option<NetConfig>, i64);

fn not_joiner_run() -> bool {
    not_joiner()
}
fn joiner_run() -> bool {
    !not_joiner()
}

fn start_session(cfg: &NetConfig, sim: &crate::sim::Sim, seed: i64) -> NetSession {
    match cfg.role {
        NetRole::Host => {
            let mut h = HostSession::start(cfg, &sim.m, seed);
            h.started = std::env::var("VU_NET_AUTOSTART").is_ok_and(|v| v == "1");
            NetSession::Host(h)
        }
        _ => {
            let mut j = JoinSession::start(cfg);
            j.seek_lan();
            NetSession::Join(j)
        }
    }
}

fn net_start(world: &mut World) {
    let Some(cfg) = world.resource::<NetCfg>().0.clone() else { return };
    let seed = world.resource::<NetCfg>().1;
    let sess = start_session(&cfg, &world.non_send::<crate::sim::Sim>(), seed);
    world.insert_non_send(sess);
}

fn net_asks(world: &mut World) {
    let (asks, plan, found) = {
        let mut ui = world.non_send_mut::<crate::ui::Ui>();
        if ui.net_asks.is_empty() {
            return;
        }
        (std::mem::take(&mut ui.net_asks), ui.plan.clone(), ui.lobby.model.as_ref().map(|m| m.plan.address.clone()))
    };
    let _ = found;
    let seed = world.resource::<NetCfg>().1;
    for ask in asks {
        use crate::ui::NetAsk;
        let (name, addr) = {
            let h = world.resource::<Human>();
            (h.s.net_name.clone(), h.s.net_address.clone())
        };
        let by_plan = |mode: &str| plan.as_ref().filter(|p| p.mode == mode).and_then(NetConfig::from_plan);
        let cfg = match &ask {
            NetAsk::Single | NetAsk::Leave => None,
            NetAsk::Host => Some(by_plan("host").unwrap_or_else(|| NetConfig::basic(NetRole::Host, &name, ""))),
            NetAsk::Join => Some(by_plan("join").unwrap_or_else(|| NetConfig::basic(NetRole::Join, &name, &addr))),
            NetAsk::JoinLan(a) => Some(NetConfig::basic(NetRole::Join, &name, a)),
            NetAsk::Retry(pw) => match world.get_non_send::<NetSession>() {
                Some(NetSession::Join(j)) => {
                    let mut c = j.cfg.clone();
                    c.password = pw.clone();
                    Some(c)
                }
                _ => by_plan("join").map(|mut c| {
                    c.password = pw.clone();
                    c
                }),
            },
        };
        let host = world.get_resource::<NetStatus>().map(|s| s.host_name.clone()).unwrap_or_default();
        stop_session(world, seed);
        if ask == NetAsk::Leave {
            left_game(&mut world.non_send_mut::<crate::ui::Ui>(), &host);
        }
        if let Some(cfg) = cfg {
            say(&format!("lobby/menu: {:?} -> {:?} \"{}\" {}", ask, cfg.role, cfg.name, if cfg.role == NetRole::Join { cfg.address.clone() } else { format!("port {}, places {:?}", cfg.port, cfg.open_seats) }));
            if cfg.role == NetRole::Join {
                JOINER.store(true, Ordering::Relaxed);
            }
            let sess = start_session(&cfg, &world.non_send::<crate::sim::Sim>(), seed);
            world.insert_non_send(sess);
            world.insert_resource(NetStatus { role: Some(cfg.role), ..Default::default() });
        }
    }
}

fn left_game(ui: &mut crate::ui::Ui, host: &str) {
    ui.menu.guest = false;
    ui.menu.show_main();
    ui.menu.visible = true;
    let s = format!("You left {}'s game: this computer plays on its own again", if host.is_empty() { "the host" } else { host });
    ui.menu.note = s.clone();
    ui.say(&s);
}

fn stop_session(world: &mut World, seed: i64) {
    let Some(mut sess) = world.remove_non_send::<NetSession>() else { return };
    match &mut sess {
        NetSession::Host(h) => h.stop(),
        NetSession::Join(j) => j.stop(),
    }
    let was_joiner = matches!(sess, NetSession::Join(_));
    JOINER.store(false, Ordering::Relaxed);
    world.insert_resource(NetStatus::default());
    if let Some(mut h) = world.get_resource_mut::<Human>() {
        h.remote2 = None;
        crate::aids::leave(Some(&mut h));
    }
    let own = world.get_resource::<Human>().map(|h| h.s.clone());
    let mut sim = world.non_send_mut::<crate::sim::Sim>();
    if was_joiner {
        sim.reseed(seed);
        if let Some(s) = &own {
            crate::input::restore_own_settings(&mut sim.m, s);
        }
    } else if sim.m.human_team2 >= 0 && sim.m.human_team >= 0 {
        sim.m.human_team2 = -1;
        sim.m.switch_human();
    }
}

fn net_host_menu(net: Option<NonSendMut<NetSession>>, mut ui: NonSendMut<crate::ui::Ui>, h: Option<Res<Human>>, sim: NonSend<crate::sim::Sim>) {
    let Some(mut net) = net else { return };
    let NetSession::Host(host) = &mut *net else { return };
    let Some(h) = h else { return };
    host.host_controls = crate::ui::lobby::wire_controls(&ui, h.pad_device(), h.controls_name());
    let open = ui.menu.visible;
    if host.menu_was_open && !open && !host.started && ui.net_start.is_none() {
        host.start_game(false);
    }
    host.menu_was_open = open;
    host.choosing = ui.menu.visible && !ui.lobby.open;
    host.choice = crate::ui::menu::choice_words(&ui.menu);
    host.settings = crate::ui::menu::host_setting_lines(&sim.m);
    host_task(host, &h.s.net_game);
    host_here(host, &crate::ui::lobby::here_wire(&ui));
    if std::mem::take(&mut ui.net_back_to_room) {
        host.back_to_room();
    }
    host.hold = hold_words(&ui, &h, &host.cfg.name);
    if let Some(solo) = ui.net_start.take() {
        host.start_game(solo);
    }
    if let Some(r) = ui.lobby.room.as_ref().filter(|r| r.is_host) {
        host.set_announce(r.announcing());
    }
}

pub fn host_here(host: &mut HostSession, added: &[HerePlayer]) {
    host.set_here(added);
    let line = here_line(&host.here_seats);
    host.settings.retain(|l| !l.starts_with("here="));
    host.settings.push(line);
}

pub fn host_task(host: &mut HostSession, net_game: &str) {
    let task = crate::settings::net_game_or_default(net_game);
    if host.task != task {
        host.task = task.clone();
        host.unready_all();
    }
    host.settings.retain(|l| !l.starts_with("task="));
    host.settings.push(format!("task={task}"));
}

pub fn hold_words(ui: &crate::ui::Ui, h: &Human, name: &str) -> String {
    let who = if name.trim().is_empty() { "The host" } else { name.trim() };
    if !ui.lobby.open && ui.menu.visible {
        return format!("{who} is in the menu: the game waits");
    }
    if ui.replay.playing {
        return format!("{who} is watching a replay: the game waits");
    }
    if ui.watch.is_some() {
        return format!("{who} is watching a saved game: the game waits");
    }
    if ui.intro.is_some() {
        return format!("{who} is watching the intro: the game waits");
    }
    if ui.analysis.is_some() || ui.help_open || ui.pad_test.is_some() || ui.calib.is_some() || ui.last_game_open {
        return format!("{who} has a screen open: the game waits");
    }
    if h.pad.paused {
        return format!("{who} paused the game");
    }
    if h.throw_paused {
        return format!("{who} is aiming (Pause while throwing): the game waits");
    }
    if ui.dialog_up {
        return format!("Waiting for {who} to start the next play");
    }
    String::new()
}

fn net_host_pre(net: Option<NonSendMut<NetSession>>, mut sim: NonSendMut<crate::sim::Sim>, mut h: ResMut<Human>) {
    if let Some(mut net) = net {
        if let NetSession::Host(host) = &mut *net {
            host.poll(&mut sim.m);
            host.apply_remote(&mut h, &mut sim.m);
            crate::aids::host_frame(host, &mut h, &sim.m);
        }
    }
}

fn net_host_post(net: Option<NonSendMut<NetSession>>, mut sim: NonSendMut<crate::sim::Sim>, h_stick: Option<Res<Human>>) {
    if h_stick.as_ref().is_some_and(|h| h.hold && !h.pick.on) {
        return;
    }
    if let Some(mut net) = net {
        if let NetSession::Host(host) = &mut *net {
            host.after_tick(&mut sim.m);
            if std::env::var("VU_NET_TEST_AGAIN").ok().and_then(|v| v.parse::<u32>().ok()) == Some(host.ticks) {
                sim.m.start_pickup(false);
            }
            let stick = h_stick.as_ref().and_then(|h| h.remote2.as_ref()).map_or((0.0, 0.0), |r| r.ls);
            let tick = host.ticks;
            sim_seed_log(&mut sim.m, tick, &mut host.trace, stick);
            if let Some(h) = h_stick.as_ref() {
                stk_log(h, tick, &mut host.trace);
            }
        }
    }
}

fn net_join_tick(
    net: Option<NonSendMut<NetSession>>,
    mut sim: NonSendMut<crate::sim::Sim>,
    mut h: ResMut<Human>,
    mut exit: MessageWriter<AppExit>,
    mut ui: Option<NonSendMut<crate::ui::Ui>>,
    mut cam: ResMut<crate::camera::CameraRig>,
) {
    let Some(mut net) = net else { return };
    if let NetSession::Join(j) = &mut *net {
        join_controls_step(j, &mut h, ui.as_deref_mut(), &mut sim, &mut cam);
        let pad = h.net_collect(&mut sim.m);
        if h.quit {
            exit.write(AppExit::Success);
        }
        if let Some(ui) = ui.as_mut() {
            let mut c = crate::ui::Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
            ui.pump(&mut c);
            if ui.quit {
                exit.write(AppExit::Success);
            }
            if let Some(r) = ui.lobby.room.as_ref().filter(|r| !r.is_host) {
                j.set_ready(r.me_ready());
            }
            j.set_here(&crate::ui::lobby::here_wire(&ui));
        }
        let players = j.status(&sim.m).players;
        crate::aids::join_frame(j, &mut h, &sim.m, &players);
        j.my_auto_def = [h.s.auto_def, h.s.auto_def2];
        let o = j.step(&mut sim.m, &pad);
        if let Some((on, you, note, hs)) = j.take_pick() {
            h.pick_from_net(on, you, note, hs);
        }
        j.take_turns(&mut h);
        if let Some(seed) = o.setup_seed {
            sim.reseed(seed);
            j.apply_setup(&mut sim.m);
            crate::input::restore_own_settings(&mut sim.m, &h.s);
        }
        if let Some(ui) = ui.as_mut() {
            if j.setup.is_some() && ui.scene_pickup != j.setup_pickup {
                ui.want_scene = Some(j.setup_pickup);
            }
        }
        sim.mirror_tick();
        if j.trace.on() && j.phase == NetPhase::Playing {
            let mut l = format!("[mirror] f={} rtick={:.3} w={:.3}", sim.ticks, j.render_tick, j.trace.wall_ms());
            for p in sim.m.pl.iter() {
                l.push_str(&format!(" {:.3},{:.3}", p.pos.x, p.pos.z));
            }
            l.push_str(&format!(" d={:.3},{:.3},{:.3}", sim.m.disc.pos.x, sim.m.disc.pos.y, sim.m.disc.pos.z));
            j.trace.line(l);
            mirror_arrows_log(&mut j.trace);
        }
    }
}

fn join_controls_step(j: &mut JoinSession, h: &mut Human, ui: Option<&mut crate::ui::Ui>, sim: &mut crate::sim::Sim, cam: &mut crate::camera::CameraRig) {
    use crate::input::StepEv;
    match j.screen() {
        JoinScreen::Controls => {
            let planned = if j.cfg.device.is_empty() { None } else { h.plan_controls_key(&j.cfg.device) };
            if let Some(key) = planned.or_else(|| {
                h.take_step_event().map(|ev| match ev {
                    StepEv::Keys => "keys".to_string(),
                    StepEv::Pad(k) => k,
                })
            }) {
                if h.set_controls(&key) {
                    j.choose_controls(&h.controls_name(), h.controls_now() != "keys");
                    if let Some(ui) = ui {
                        let mut c = crate::ui::Ctx { h, sim, cam };
                        ui.save_settings(&mut c);
                    }
                }
            }
        }
        JoinScreen::SoloNotice => {
            if h.take_step_event().is_some() {
                j.watch_solo();
            }
        }
        _ => {
            if j.controls_chosen() {
                let name = match ui.as_deref() {
                    Some(ui) => crate::ui::lobby::wire_controls(ui, h.pad_device(), h.controls_name()),
                    None => h.controls_name(),
                };
                j.choose_controls(&name, h.controls_now() != "keys");
            }
        }
    }
}

fn mirror_arrows_log(ts: &mut Trace) {
    let a = ARROWS.lock().map(|a| a.clone()).unwrap_or_default();
    if !a.1.is_empty() {
        ts.line(format!("[marr] tick={} {}", a.0, arrows_text(&a.1)));
    }
}

fn net_lost(world: &mut World) {
    let lost = world.resource::<NetStatus>().phase == NetPhase::Lost && world.resource::<NetStatus>().role == Some(NetRole::Join);
    if !lost {
        return;
    }
    let who = world.resource::<NetStatus>().host_name.clone();
    let ended = world.resource::<NetStatus>().host_left;
    let seed = world.resource::<NetCfg>().1;
    stop_session(world, seed);
    let mut ui = world.non_send_mut::<crate::ui::Ui>();
    ui.want_lobby = true;
    let who = if who.is_empty() { "the host" } else { who.as_str() };
    ui.say(&if ended { format!("The game is over: {who} ended it. You are back in the lobby.") } else { format!("Lost {who}'s game. You are back in the lobby.") });
    ui.toast_left = 10.0;
}

fn net_publish(net: Option<NonSend<NetSession>>, sim: NonSend<crate::sim::Sim>, mut st: ResMut<NetStatus>) {
    match net.as_deref() {
        Some(NetSession::Host(h)) => *st = h.status(&sim.m),
        Some(NetSession::Join(j)) => *st = j.status(&sim.m),
        None => {}
    }
}

fn chat_gate(st: Res<NetStatus>, h: Option<ResMut<Human>>) {
    let Some(mut h) = h else { return };
    let ok = (st.role.is_some() && st.phase == NetPhase::Playing) || h.chat_test;
    if h.chat_ok != ok {
        h.chat_ok = ok;
        if !ok {
            h.chat = None;
        }
    }
}

fn net_to_ui(st: Res<NetStatus>, mut ui: NonSendMut<crate::ui::Ui>, mut said: Local<String>, mut said_key: Local<String>) {
    ui.net = if st.role.is_some() { Some(st.clone()) } else { None };
    let key = format!("{:?}/{}/{}", st.phase, st.my_seat, st.players.len());
    if st.role.is_some() && key != *said_key {
        *said_key = key;
        let names: Vec<String> = st.players.iter().map(|p| format!("{}{}@{}", p.name, if p.you { "(you)" } else { "" }, p.seat)).collect();
        let places: Vec<String> = st.places.iter().map(|p| format!("{}={}", p.label, p.who.clone().unwrap_or_else(|| if p.open { "open".into() } else { "-".into() }))).collect();
        say(&format!("status: {:?}, this computer is #{} in place {}, players [{}], places [{}]; {}", st.phase, st.my_n, st.my_seat + 1, names.join(", "), places.join(", "), st.line));
    }
    let err = st.error.clone().unwrap_or_default();
    if err != *said {
        if !err.is_empty() {
            ui.say(&err);
            ui.toast_left = 10.0;
        }
        *said = err;
    }
    if ui.lobby.open && ui.lobby.browser.is_none() && st.games_found.len() != ui.lobby.found_n {
        ui.lobby.found_n = st.games_found.len();
        let g = st.games_found.clone();
        if let Some(m) = ui.lobby.model.as_mut() {
            m.set_found(g);
        }
    }
}

fn net_exit(mut exit: MessageReader<AppExit>, net: Option<NonSendMut<NetSession>>) {
    if exit.read().next().is_some() {
        if let Some(mut net) = net {
            match &mut *net {
                NetSession::Host(h) => h.stop(),
                NetSession::Join(j) => j.stop(),
            }
        }
    }
}

#[cfg(test)]
mod lobby_tests {
    use super::*;
    use crate::bindings::PadEvent;
    use crate::input::{Dev, RawEv};

    struct Pair {
        host: HostSession,
        mh: Match,
        hh: Human,
        join: JoinSession,
        mj: Match,
        jh: Human,
        sim: crate::sim::Sim,
        cam: crate::camera::CameraRig,
        windowed: bool,
        stepping: bool,
        more: Vec<(JoinSession, Match, Human)>,
    }

    fn pads(h: &mut Human, names: &[&str]) {
        h.devices.clear();
        for (i, n) in names.iter().enumerate() {
            h.devices.push(Dev { id: i as i64, name: n.to_string(), raw: Default::default(), entity: None });
        }
    }

    fn pair() -> Pair {
        let c = crate::args::init(true);
        let mut mh = Match::new(7, c.human_side());
        mh.async_ai = false;
        crate::input::setup_match(&mut mh);
        let mut mj = Match::new(7, c.human_side());
        mj.async_ai = false;
        crate::input::setup_match(&mut mj);
        let mut hcfg = NetConfig::basic(NetRole::Host, "Hosta", "");
        hcfg.port = 0;
        let mut host = HostSession::start(&hcfg, &mh, 7);
        assert!(host.error.is_none(), "{:?}", host.error);
        host.started = false;
        let jcfg = NetConfig::basic(NetRole::Join, "Joanna", &format!("127.0.0.1:{}", host.port));
        let join = JoinSession::start(&jcfg);
        assert_ne!(join.phase, NetPhase::Failed, "{:?}", join.error);
        let mut jh = Human::new(c);
        pads(&mut jh, &["Pad Alpha", "Pad Beta"]);
        jh.s.device.clear();
        jh.s.keyboard = false;
        jh.keyboard = false;
        let mut hh = Human::new(c);
        pads(&mut hh, &["Host Pad"]);
        Pair { host, mh, hh, join, mj, jh, sim: crate::sim::build_sim(1), cam: crate::camera::CameraRig::default(), windowed: false, stepping: false, more: vec![] }
    }

    impl Pair {
        fn run(&mut self, ms: u64) {
            let t = Instant::now();
            while t.elapsed().as_millis() < ms as u128 {
                self.host.poll(&mut self.mh);
                self.host.apply_remote(&mut self.hh, &mut self.mh);
                if self.windowed {
                    let hold = self.hh.drive(&mut self.mh);
                    if self.stepping && !hold {
                        self.mh.step(vu_sim::match_::consts::DT);
                    }
                }
                join_controls_step(&mut self.join, &mut self.jh, None, &mut self.sim, &mut self.cam);
                if self.windowed {
                    let pad = self.jh.net_collect(&mut self.mj);
                    let _ = self.join.step(&mut self.mj, &pad);
                    if let Some((on, you, note, hs)) = self.join.take_pick() {
                        self.jh.pick_from_net(on, you, note, hs);
                    }
                } else {
                    let _ = self.join.step(&mut self.mj, &NetPadOut::default());
                }
                self.join.take_turns(&mut self.jh);
                for (j, m, h) in self.more.iter_mut() {
                    join_controls_step(j, h, None, &mut self.sim, &mut self.cam);
                    let pad = h.net_collect(m);
                    let _ = j.step(m, &pad);
                    if let Some((on, you, note, hs)) = j.take_pick() {
                        h.pick_from_net(on, you, note, hs);
                    }
                }
                self.host.after_tick(&mut self.mh);
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
        }

        fn until(&mut self, what: &str, f: impl Fn(&Pair) -> bool) {
            let t = Instant::now();
            while !f(self) {
                assert!(t.elapsed().as_secs() < 10, "gave up waiting for: {what}");
                self.run(20);
            }
        }

        fn press_pad(&mut self, device: i64) {
            self.jh.queue.push_back(RawEv::Pad(PadEvent::Button { device, index: 0, pressed: true }));
        }

        fn tap(&mut self, joiner: bool, index: i64) {
            let (q, device) = if joiner { (&mut self.jh.queue, 1) } else { (&mut self.hh.queue, 0) };
            q.push_back(RawEv::Pad(PadEvent::Button { device, index, pressed: true }));
            q.push_back(RawEv::Pad(PadEvent::Button { device, index, pressed: false }));
            self.run(60);
        }

        fn host_menu(&mut self, what: &str) -> Option<bool> {
            crate::args::init(true);
            let dir = std::env::temp_dir().join(format!("vu_pick_{}_{what}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let mut ui = crate::ui::Ui::new(dir);
            ui.lobby.done = true;
            ui.net = Some(NetStatus { role: Some(NetRole::Host), ..Default::default() });
            ui.menu.visible = true;
            let mut sim = crate::sim::build_sim(1);
            std::mem::swap(&mut sim.m, &mut self.mh);
            {
                let mut c = crate::ui::Ctx { h: &mut self.hh, sim: &mut sim, cam: &mut self.cam };
                crate::ui::menu::choose(&mut ui, &mut c, what);
            }
            std::mem::swap(&mut sim.m, &mut self.mh);
            let solo = ui.net_start.take();
            if let Some(s) = solo {
                self.host.start_game(s);
            }
            solo
        }

        fn lead(&self, src: &str) -> crate::pick::PickHuman {
            self.hh.pick.humans.iter().find(|x| x.src == src && x.lead == src).cloned().unwrap_or_else(|| panic!("no {src} in the pick"))
        }

        fn all_choosing(&mut self, what: &str) {
            self.until(&format!("{what}: the host's pick open with the joiner"), |p| p.hh.pick.on && p.hh.pick.humans.iter().any(|x| x.src == "net1"));
            self.until(&format!("{what}: the joiner's pick screen"), |p| p.jh.pick.on && p.jh.pick.humans.len() == 2);
            for (side, legend) in [("host", crate::pick::pick_legend(&self.hh, &mut self.mh)), ("joiner", crate::pick::pick_legend(&self.jh, &mut self.mj))] {
                assert_eq!(legend.len(), 2, "{what}, {side}: {legend:?}");
                assert!(legend.iter().all(|l| l.ends_with(": still choosing")), "{what}, {side}: everyone chooses again: {legend:?}");
            }
            assert!(crate::pick::pick_status(&self.jh).starts_with("Still choosing: "), "{}", crate::pick::pick_status(&self.jh));
        }

        fn begin_both_on(&mut self, what: &str, team: i64) {
            self.tap(false, crate::bindings::jb::START);
            self.until(&format!("{what}: begun"), |p| !p.hh.pick.on);
            for src in ["pad1", "net1"] {
                let x = self.lead(src);
                assert!(x.seat >= 0, "{what}: {src} watches");
                assert_eq!(x.pick.as_ref().map(|e| e.team), Some(team), "{what}: {src} on the chosen team");
                assert!(self.mh.seat_plays(x.seat), "{what}: {src}'s seat plays");
            }
            self.until(&format!("{what}: the joiner closes its pick"), |p| !p.jh.pick.on);
        }
    }

    #[test]
    fn a_practice_for_one_is_taken_in_turns_and_the_joiner_follows_the_host() {
        let mut p = pair();
        p.until("joined", |p| p.join.phase == NetPhase::Joined);
        p.press_pad(1);
        p.until("controls told", |p| p.host.ready_count() == 1);
        p.windowed = true;
        assert_eq!(p.host_menu("p_throw"), Some(true), "throw practice is for one player");
        p.until("the host's pick", |p| p.hh.pick.on);
        p.tap(false, crate::bindings::jb::START);
        p.until("begun", |p| !p.hh.pick.on);
        p.until("turns on both", |p| p.hh.turns.active() && p.jh.turns.active());
        assert_eq!(p.hh.turn_src(), Some("pad1"), "the host's player first, in seat order");
        assert_eq!(p.jh.turn_src(), None, "the joiner only shows the turns");
        let host_name = p.hh.turns.players[0].name.clone();
        assert_eq!(p.jh.turns.banner(), format!("{host_name} is playing. Next: Joanna"));
        p.until("no notice to watch", |p| p.join.screen() == JoinScreen::Play);
        assert!(!p.mh.multi(), "one human at a time plays the practice's own player");
        let x = p.mh.pr_score.at("misses").i();
        p.mh.pr_score.set("misses", x + 1);
        p.until("the joiner's turn", |p| p.jh.turns.banner() == format!("Joanna is playing. Next: {host_name}"));
        assert_eq!(p.hh.turn_src(), Some("net1"));
        assert!(p.hh.turn_pad.as_ref().is_some_and(|(pl, _)| *pl == 1), "the joiner's pad plays");
        assert_eq!(p.jh.turns.board()[0].0, format!("{host_name}:  0 made of 1 try"));
        assert!(!p.jh.turns.pass_hint(p.jh.hint_kind()).is_empty(), "the joiner is told how to pass");
        let held = p.hh.turns.holding();
        assert!(held, "the scoreboard holds the game");
        p.tap(false, crate::bindings::jb::Y);
        assert_eq!(p.hh.turn_src(), Some("net1"), "the host's Y does not pass the joiner's turn");
        p.tap(true, crate::bindings::jb::Y);
        p.until("the joiner passed", |p| p.hh.turn_src() == Some("pad1") && p.jh.turns.cur == 0);
        assert!(p.hh.turn_pad.is_none());
        assert_eq!(p.hh.turns.players[1].tries, 0, "a pass is no try");
        p.join.stop();
        p.until("the joiner gone", |p| !p.hh.turns.active());
        assert!(p.hh.turns.banner().is_empty());
        p.host.stop();
    }

    #[test]
    fn joiner_chooses_controls_then_host_chooses_and_both_start_together() {
        let mut p = pair();
        p.until("joined", |p| p.join.phase == NetPhase::Joined);
        assert_eq!(p.join.screen(), JoinScreen::Controls, "nobody is dropped straight into a match");
        p.run(150);
        assert_eq!(p.host.ready_count(), 0);
        assert_eq!(p.join.received, 0, "no snapshot before the host has chosen");
        p.press_pad(1);
        p.until("controls told", |p| p.host.ready_count() == 1);
        assert_eq!(p.jh.controls_name(), "Pad Beta");
        assert_eq!(p.jh.pad_device(), 1);
        assert!(!p.jh.keyboard);
        let st = p.host.status(&p.mh);
        assert_eq!(st.players[1].name, "Joanna");
        assert_eq!(st.players[1].controls, "Pad Beta", "the host's screen names the joiner's controls");
        p.host.host_controls = "Host Pad".into();
        p.host.choosing = true;
        p.host.choice = "Play a match".into();
        p.until("waiting", |p| p.join.screen() == JoinScreen::Waiting && p.join.lobby.as_ref().is_some_and(|l| l.choice == "Play a match"));
        p.host.choice = "Practice: Cuts".into();
        p.until("choice changes", |p| p.join.lobby.as_ref().is_some_and(|l| l.choice == "Practice: Cuts"));
        let js = p.join.status(&p.mj);
        assert_eq!(js.join_screen, JoinScreen::Waiting);
        assert_eq!(js.host_choice, "Practice: Cuts");
        assert_eq!(js.controls, "Pad Beta");
        assert!(js.players.iter().any(|r| r.host && r.controls == "Host Pad"), "the joiner's screen names the host's controls: {:?}", js.players);
        assert!(js.players.iter().any(|r| r.you && r.controls == "Pad Beta"));
        p.run(200);
        assert_eq!(p.join.received, 0, "still nothing while the host chooses");
        assert_eq!(p.join.screen(), JoinScreen::Waiting);
        p.host.start_game(true);
        p.until("solo notice", |p| p.join.screen() == JoinScreen::SoloNotice);
        assert_eq!(p.host.status(&p.mh).players[1].seat, -1, "a practice for one player: the joiner watches");
        p.press_pad(0);
        p.until("watching", |p| p.join.screen() == JoinScreen::Play);
        p.until("snapshots", |p| p.join.received > 0);
        p.host.start_game(false);
        p.until("place back", |p| p.host.status(&p.mh).players[1].seat == 1);
        assert_eq!(p.join.screen(), JoinScreen::Play);
        assert_eq!(p.jh.pad_device(), 1);
        p.join.stop();
        p.host.stop();
    }

    #[test]
    fn the_waiting_rooms_ready_crosses_the_network_and_the_host_starts_both() {
        use crate::ui::room::{new_room, sync};
        let mut p = pair();
        p.until("joined", |p| p.join.phase == NetPhase::Joined);
        p.press_pad(1);
        p.until("controls told", |p| p.host.ready_count() == 1);
        p.until("the joiner waits", |p| p.join.screen() == JoinScreen::Waiting && p.join.lobby.is_some());
        let mut hr = new_room(&p.host.status(&p.mh));
        let mut jr = new_room(&p.join.status(&p.mj));
        let who = |r: &iq_lobby::Room| r.view().rows.iter().map(|x| format!("{}|{}|{}", x.seat, x.who, x.badge)).collect::<Vec<_>>();
        assert_eq!(who(&hr), vec!["Player 1|Hosta (you, the host)|", "Player 2|Joanna|Not ready"]);
        assert_eq!(who(&jr), vec!["Player 1|Hosta (host)|", "Player 2|Joanna (you)|Not ready"]);
        assert!(jr.view().title.starts_with("Ultimate: joining 127.0.0.1:"), "{}", jr.view().title);
        assert!(hr.start().is_err(), "Start Game waits for Joanna's Ready");
        assert_eq!(jr.toggle_ready(), Some(true));
        p.join.set_ready(jr.me_ready());
        p.until("Ready told", |p| p.host.status(&p.mh).players.get(1).is_some_and(|r| r.ready));
        sync(&mut hr, &p.host.status(&p.mh));
        assert_eq!(who(&hr)[1], "Player 2|Joanna|Ready");
        assert!(hr.view().can_start);
        p.until("the host's lobby says she is ready", |p| p.join.lobby.as_ref().is_some_and(|l| l.people.iter().any(|x| x.name == "Joanna" && x.ready)));
        sync(&mut jr, &p.join.status(&p.mj));
        assert_eq!(who(&jr)[1], "Player 2|Joanna (you)|Ready");
        assert!(hr.start().is_ok());
        p.host.set_announce(hr.announcing());
        assert!(!p.host.announcing());
        p.host.start_game(false);
        p.until("the joiner's game", |p| p.join.screen() == JoinScreen::Play);
        p.join.stop();
        p.host.stop();
    }

    #[test]
    fn plan_hosted_game_seats_the_joiner_and_nobody_watches() {
        use iq_sgwplay::seats::{Plan, Seat};
        let mut p = pair();
        let mut plan = Plan::new("ultimate", "host", vec![Seat::with(0, "net", "", 0), Seat::with(1, "here", "pad0", 0)]);
        plan.name = "Hosta".into();
        plan.port = 47070;
        let cfg = NetConfig::from_plan(&plan).unwrap();
        assert_eq!(cfg.open_seats, vec![1], "one network seat: place 1 (place 0 is the host's own)");
        p.host.stop();
        let mut hcfg = cfg.clone();
        hcfg.port = 0;
        p.host = HostSession::start(&hcfg, &p.mh, 7);
        p.host.started = false;
        p.join.stop();
        p.join = JoinSession::start(&NetConfig::basic(NetRole::Join, "Joanna", &format!("127.0.0.1:{}", p.host.port)));
        p.until("joined", |p| p.join.phase == NetPhase::Joined);
        p.press_pad(1);
        p.until("ready", |p| p.host.ready_count() == 1);
        assert_eq!(p.host.status(&p.mh).players[1].seat, 1, "the joiner has place 1");
        p.mh.start_pickup(false);
        p.host.start_game(false);
        p.hh.pick.hosting = true;
        p.hh.pick_open(&mut p.mh);
        p.until("the joiner in the pick", |p| p.hh.remote2.is_some());
        p.hh.pick_tick(&mut p.mh);
        let srcs: Vec<&str> = p.hh.pick.humans.iter().filter(|x| x.lead == x.src).map(|x| x.src).collect();
        assert!(srcs.contains(&"net1"), "the joiner is a human of the pick: {srcs:?}");
        let t = Instant::now();
        let mut seen = None;
        while seen.is_none() {
            assert!(t.elapsed().as_secs() < 10, "the joiner never got the pick");
            p.run(20);
            seen = p.join.take_pick().filter(|(on, you, _, _)| *on && *you >= 0);
        }
        p.hh.pick_start(&mut p.mh);
        for x in p.hh.pick.humans.iter().filter(|x| x.lead == x.src) {
            assert!(x.seat >= 0, "{} watches: {:?}", x.name, x.pick);
            assert!(p.mh.seat_plays(x.seat), "{} has a seat that does not play", x.name);
        }
        let team = |src: &str| p.hh.pick.humans.iter().find(|x| x.src == src).and_then(|x| x.pick.clone()).map(|e| e.team);
        assert!(team("net1").is_some() && team("net1") != team("pad1").or(team("keys")), "the joiner plays the other team");
        assert!(p.mh.human_team >= 0 && p.mh.human_team2 >= 0, "two human teams: {} {}", p.mh.human_team, p.mh.human_team2);
        p.run(60);
        assert!(p.host.net_pick.contains_key(&1), "the joiner's seat goes into its snapshots");
        assert_eq!(p.join.my_seat, 1);
        p.join.stop();
        p.host.stop();
    }

    #[test]
    fn both_choose_the_same_team_and_every_next_session_asks_again() {
        use crate::bindings::jb;
        let mut p = pair();
        p.windowed = true;
        p.until("joined", |p| p.join.phase == NetPhase::Joined);
        p.press_pad(1);
        p.until("ready", |p| p.host.ready_count() == 1);
        p.hh.pick.hosting = true;
        assert_eq!(p.host_menu("pickup"), Some(false), "the joiner plays the host's pickup");
        assert!(p.hh.pick.on, "the pick opens as the menu closes");
        p.all_choosing("game 1");
        p.tap(true, jb::DPAD_UP);
        p.until("the joiner's ring", |p| p.lead("net1").ring.is_some());
        let jr = p.lead("net1").ring.unwrap();
        let mine = crate::pick::pickables(&p.mh).into_iter().find(|e| e.team == jr.team && *e != jr).expect("a second player on that team");
        let at = crate::pick::pos(&p.mh, &mine);
        p.hh.queue.push_back(RawEv::MouseButton { right: false, pressed: true, ground: Some(at) });
        p.until("the host's pick", |p| p.lead("pad1").pick.is_some());
        assert_eq!(p.lead("pad1").pick.as_ref(), Some(&mine));
        p.until("the joiner sees the host's choice", |p| p.jh.pick.humans.iter().filter(|x| x.pick.is_some()).count() == 1);
        for (side, legend) in [("host", crate::pick::pick_legend(&p.hh, &mut p.mh)), ("joiner", crate::pick::pick_legend(&p.jh, &mut p.mj))] {
            assert!(legend.iter().any(|l| l.starts_with("Joanna: still choosing")), "{side}: {legend:?}");
            assert_eq!(legend.iter().filter(|l| l.ends_with("still choosing")).count(), 1, "{side}: {legend:?}");
        }
        assert!(crate::pick::pick_status(&p.hh).starts_with("Still choosing: Joanna"), "{}", crate::pick::pick_status(&p.hh));
        p.tap(true, jb::A);
        p.until("the joiner's pick", |p| p.lead("net1").pick.is_some());
        assert_eq!(p.lead("net1").pick.as_ref(), Some(&jr));
        assert_eq!(crate::pick::pick_status(&p.hh), format!("Everyone has chosen: {} to play", iq_pad::hints::hint(&crate::pick::BEGIN, p.hh.hint_kind())));
        p.until("the joiner sees everyone chosen", |p| crate::pick::pick_status(&p.jh) == "Everyone has chosen: the host begins");
        p.begin_both_on("game 1", jr.team);
        assert_eq!((p.mh.human_team, p.mh.human_team2), (jr.team, -1), "one human team");
        p.until("the joiner's screen follows its own team", |p| p.host.net_pick.get(&1).map(|t| t.0 as i64) == Some(jr.team) && p.mj.human_team == jr.team);
        let (host_was, join_was) = (mine.clone(), jr.clone());
        p.mh.spirit_open = true;
        p.tap(true, jb::A);
        p.run(150);
        assert!(!p.hh.pick.on && p.mh.spirit_open, "the joiner does not choose the next game");
        p.tap(false, jb::A);
        p.until("another game's pick", |p| p.hh.pick.on);
        p.all_choosing("game 2");
        assert_eq!(p.lead("pad1").ring.as_ref(), Some(&host_was), "the ring starts on her last player");
        p.tap(true, jb::A);
        p.until("the joiner's pick, game 2", |p| p.lead("net1").pick.is_some());
        assert_eq!(p.lead("net1").pick.as_ref(), Some(&join_was));
        assert!(p.lead("pad1").pick.is_none(), "the host has not chosen");
        p.begin_both_on("game 2", jr.team);
        assert_eq!(p.lead("pad1").pick.as_ref(), Some(&host_was));
        assert_eq!(p.host_menu("p_offence"), Some(false), "a practice for two is the joiner's too");
        assert!(p.hh.pick.on, "the practice opens with the pick");
        p.all_choosing("practice");
        p.tap(false, jb::START);
        assert!(p.hh.pick.on && p.hh.pick.note.starts_with("Waiting for: Joanna"), "{}", p.hh.pick.note);
        p.tap(true, jb::A);
        p.until("the joiner's pick, practice", |p| p.lead("net1").pick.is_some());
        p.begin_both_on("practice", jr.team);
        let other = p.mh.pr_pair();
        assert!(!other.is_empty());
        p.mh.start_practice(&other, 1);
        p.until("the other side's pick", |p| p.hh.pick.on);
        p.all_choosing("other side");
        p.tap(true, jb::A);
        p.until("the joiner's pick, other side", |p| p.lead("net1").pick.is_some());
        p.begin_both_on("other side", jr.team);
        p.join.stop();
        p.host.stop();
    }

    #[test]
    fn keyboard_and_mouse_is_a_choice_too_and_a_change_in_settings_reaches_the_host() {
        let mut p = pair();
        p.until("joined", |p| p.join.phase == NetPhase::Joined);
        p.jh.queue.push_back(RawEv::Key { code: crate::input::kc::ENTER, pressed: true, echo: false, ctrl: false, shift: false, alt: false });
        p.until("ready", |p| p.host.ready_count() == 1);
        assert!(p.jh.keyboard);
        assert_eq!(p.host.status(&p.mh).players[1].controls, "Keyboard and mouse");
        p.jh.set_controls("Pad Alpha");
        p.until("change heard", |p| p.host.status(&p.mh).players[1].controls == "Pad Alpha");
        p.join.stop();
        p.host.stop();
    }

    fn seat_menu(tag: &str) -> crate::ui::Ui {
        crate::args::init(true);
        let dir = std::env::temp_dir().join(format!("vu_leave_{}_{tag}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = crate::ui::Ui::new(dir);
        ui.size = bevy::prelude::Vec2::new(1600.0, 900.0);
        ui.menu.guest = true;
        ui.menu.visible = true;
        ui.menu.items = crate::ui::menu::SEAT_JOINED.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        ui.menu.page = "main".into();
        ui.menu.selected = ui.menu.items.iter().position(|(id, _)| id == "leave_net").unwrap();
        ui
    }

    #[test]
    fn a_joiner_leaving_closes_the_connection_and_opens_the_main_menu() {
        use crate::ui::NetAsk;
        for by_pad in [false, true] {
            let mut p = pair();
            p.until("joined", |p| p.join.phase == NetPhase::Joined);
            p.press_pad(1);
            p.until("controls told", |p| p.host.ready_count() == 1);
            let mut ui = seat_menu(if by_pad { "pad" } else { "enter" });
            {
                let mut c = crate::ui::Ctx { h: &mut p.jh, sim: &mut p.sim, cam: &mut p.cam };
                if by_pad {
                    assert!(crate::padlayer::press(&mut ui, &mut c, 1, crate::bindings::jb::A, Instant::now()), "the pad's A is the menu's");
                } else {
                    ui.route_screen(&mut c, crate::input::MenuEv::Key { code: crate::input::kc::ENTER, ctrl: false, shift: false, alt: false });
                }
            }
            assert_eq!(ui.net_asks, vec![NetAsk::Leave], "the choice asks the network side to leave");
            assert_eq!(ui.quit, from_week_menu(), "from the week menu the program ends");
            let Pair { mut host, mut mh, join, jh, sim, .. } = p;
            let mut world = World::new();
            world.insert_resource(NetCfg(None, 7));
            world.insert_resource(NetStatus { role: Some(NetRole::Join), host_name: "Hosta".into(), ..Default::default() });
            world.insert_resource(jh);
            world.insert_non_send(sim);
            world.insert_non_send(NetSession::Join(join));
            world.insert_non_send(ui);
            net_asks(&mut world);
            assert!(world.get_non_send::<NetSession>().is_none(), "the session is closed");
            assert!(world.resource::<NetStatus>().role.is_none());
            {
                let ui = world.non_send::<crate::ui::Ui>();
                assert!(ui.net_asks.is_empty());
                assert!(ui.menu.visible && !ui.menu.guest && ui.menu.page == "main");
                let ids: Vec<&str> = ui.menu.items.iter().map(|i| i.0.as_str()).collect();
                assert!(ids.contains(&"multiplayer") && ids.contains(&"quit") && !ids.contains(&"leave_net"), "Ultimate's main menu: {ids:?}");
                assert!(ui.menu.note.contains("You left Hosta's game"), "{}", ui.menu.note);
            }
            let t = Instant::now();
            while host.ready_count() > 0 {
                assert!(t.elapsed().as_secs() < 10, "the host never heard the joiner leave");
                host.poll(&mut mh);
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            host.stop();
        }
    }

    #[test]
    fn leaving_from_the_week_menu_ends_the_program() {
        let mut ui = seat_menu("week");
        crate::ui::menu::leave_network(&mut ui, true);
        assert!(ui.quit);
        assert_eq!(ui.net_asks, vec![crate::ui::NetAsk::Leave], "the connection is closed too");
        let mut ui = seat_menu("own");
        crate::ui::menu::leave_network(&mut ui, false);
        assert!(!ui.quit, "started on its own: back to Ultimate's main menu");
    }

    #[test]
    fn the_suite_plans_device_fills_in_the_joiners_controls() {
        use iq_sgwplay::seats::{Plan, Seat};
        let mut net = Seat::new(0);
        net.kind = "net".into();
        let mut here = Seat::new(1);
        here.kind = "here".into();
        here.device = "gilrs:1".into();
        let mut plan = Plan::new("ultimate", "join", vec![net, here]);
        plan.address = "127.0.0.1:1".into();
        assert_eq!(NetConfig::from_plan(&plan).unwrap().device, "gilrs:1");
        plan.seats[1].device = "keyboard".into();
        assert_eq!(NetConfig::from_plan(&plan).unwrap().device, "keyboard");
        plan.seats.truncate(1);
        assert_eq!(NetConfig::from_plan(&plan).unwrap().device, "", "no seat here: no device");
        let mut p = pair();
        p.join.cfg.device = "gilrs:1".into();
        p.until("controls told", |p| p.host.ready_count() == 1);
        assert_eq!(p.jh.controls_name(), "Pad Beta");
        assert_eq!(p.jh.pad_device(), 1);
        assert_ne!(p.join.screen(), JoinScreen::Controls);
        p.join.stop();
        p.host.stop();
        let mut p = pair();
        p.join.cfg.device = "keyboard".into();
        p.until("controls told", |p| p.host.ready_count() == 1);
        assert!(p.jh.keyboard);
        assert_eq!(p.host.status(&p.mh).players[1].controls, "Keyboard and mouse");
        p.join.stop();
        p.host.stop();
        let mut p = pair();
        p.until("joined", |p| p.join.phase == NetPhase::Joined);
        p.run(150);
        assert_eq!(p.join.screen(), JoinScreen::Controls);
        assert_eq!(p.host.ready_count(), 0);
        p.join.stop();
        p.host.stop();
    }

    #[test]
    fn a_flight_stick_press_chooses_nothing() {
        let mut p = pair();
        pads(&mut p.jh, &["Flight Stick Throttle", "Pad Alpha"]);
        p.until("joined", |p| p.join.phase == NetPhase::Joined);
        p.press_pad(0);
        p.run(200);
        assert_eq!(p.join.screen(), JoinScreen::Controls, "a stick is no pad");
        p.press_pad(1);
        p.until("ready", |p| p.host.ready_count() == 1);
        p.join.stop();
        p.host.stop();
    }

    use crate::e2e_pads::BevyPads;
    use bevy::input::gamepad::{GamepadAxis, GamepadButton as GB};

    fn joined_pair() -> (Pair, BevyPads, BevyPads) {
        let mut p = pair();
        p.windowed = true;
        p.until("joined", |p| p.join.phase == NetPhase::Joined);
        p.press_pad(1);
        p.until("ready", |p| p.host.ready_count() == 1);
        p.hh.pick.hosting = true;
        let hb = BevyPads::new(&mut p.hh, &["Host Pad"]);
        let jb_ = BevyPads::new(&mut p.jh, &["Pad Alpha", "Pad Beta"]);
        (p, hb, jb_)
    }

    impl Pair {
        fn joiner_takes(&mut self, jb_: &mut BevyPads, team: i64) -> crate::pick::Entry {
            let dirs = [GB::DPadUp, GB::DPadRight, GB::DPadDown, GB::DPadLeft];
            for k in 0..40 {
                let free = |p: &Pair, r: &crate::pick::Entry| !p.hh.pick.humans.iter().any(|x| x.src != "net1" && x.pick.as_ref() == Some(r));
                if self.lead("net1").ring.as_ref().is_some_and(|r| r.team == team && r.line != "d" && free(self, r)) {
                    break;
                }
                let d = if k % 7 == 6 { dirs[(k / 7) % 4] } else { dirs[(k / 3) % 2 * 2 + 1] };
                jb_.button(&mut self.jh, 1, d, true);
                self.run(30);
                jb_.button(&mut self.jh, 1, d, false);
                self.run(30);
            }
            let r = self.lead("net1").ring.clone().expect("the joiner's ring");
            assert_eq!(r.team, team, "the joiner's D-pad reached team {team}");
            jb_.button(&mut self.jh, 1, GB::South, true);
            self.run(30);
            jb_.button(&mut self.jh, 1, GB::South, false);
            self.until("the joiner's pick", |p| p.lead("net1").pick.is_some());
            self.lead("net1").pick.unwrap()
        }

        fn host_takes(&mut self, team: i64, but: Option<&crate::pick::Entry>) -> crate::pick::Entry {
            let taken: Vec<crate::pick::Entry> = self.hh.pick.humans.iter().filter_map(|x| x.pick.clone()).collect();
            let e = crate::pick::pickables(&self.mh).into_iter().find(|e| e.team == team && e.line != "d" && Some(e) != but && !taken.contains(e)).expect("a free player");
            let at = crate::pick::pos(&self.mh, &e);
            self.hh.queue.push_back(RawEv::MouseButton { right: false, pressed: true, ground: Some(at) });
            self.until("the host's pick", |p| p.lead("pad1").pick.is_some());
            assert_eq!(self.lead("pad1").pick.as_ref(), Some(&e));
            e
        }

        fn host_start(&mut self, hb: &mut BevyPads) {
            hb.button(&mut self.hh, 0, GB::Start, true);
            self.run(30);
            hb.button(&mut self.hh, 0, GB::Start, false);
            self.run(30);
        }

        fn player_of(&mut self, src: &str) -> usize {
            let s = self.lead(src).seat;
            self.mh.seat_player(s).unwrap_or_else(|| panic!("{src} plays"))
        }
    }

    #[test]
    fn the_lobby_seats_no_team_and_host_and_joiner_choose_any_players() {
        let names = crate::ui::lobby::rules().seat_names;
        assert_eq!(names.len(), 8, "the host and up to 7 others");
        assert!(names.iter().enumerate().all(|(i, n)| *n == format!("Player {}", i + 1)), "the lobby's seats are players: {names:?}");
        for (host_team, join_team) in [(0i64, 0i64), (1, 1), (0, 1)] {
            let what = format!("host {host_team}, joiner {join_team}");
            let (mut p, mut hb, mut jb_) = joined_pair();
            assert_eq!(p.mh.human_team2, -1, "{what}: joining gave the joiner no team");
            assert_eq!(p.host_menu("pickup"), Some(false));
            p.all_choosing(&what);
            assert!(p.hh.pick.humans.iter().all(|x| x.team.is_none()), "{what}: nobody has a team from the lobby");
            let mine = p.host_takes(host_team, None);
            if host_team == join_team {
                let i = p.hh.pick.humans.iter().position(|x| x.src == "net1").unwrap();
                p.hh.pick.humans[i].ring = Some(mine.clone());
                p.tap(true, crate::bindings::jb::A);
                assert!(p.lead("net1").pick.is_none(), "{what}: a taken player is not given to the joiner");
                assert!(p.hh.pick.note.ends_with("is taken: pick another"), "{what}: {}", p.hh.pick.note);
                p.until("the joiner is told", |p| p.jh.pick.note.ends_with("is taken: pick another"));
            }
            p.host_start(&mut hb);
            assert!(p.hh.pick.on, "{what}: Start waits while the joiner chooses");
            assert!(p.hh.pick.note.starts_with("Waiting for: Joanna"), "{what}: {}", p.hh.pick.note);
            assert!(crate::pick::pick_status(&p.hh).starts_with("Still choosing: Joanna. Ready: "), "{}", crate::pick::pick_status(&p.hh));
            let theirs = p.joiner_takes(&mut jb_, join_team);
            assert_ne!(theirs, mine, "{what}");
            p.until("everyone chose, on the joiner's screen", |p| crate::pick::pick_status(&p.jh) == "Everyone has chosen: the host begins");
            p.host_start(&mut hb);
            assert!(!p.hh.pick.on, "{what}: begun");
            assert_eq!(p.lead("pad1").pick.as_ref(), Some(&mine));
            assert_eq!(p.lead("net1").pick.as_ref(), Some(&theirs));
            let (hp, jp) = (p.player_of("pad1"), p.player_of("net1"));
            assert_eq!((p.mh.pl[hp].team, p.mh.pl[jp].team), (host_team, join_team), "{what}: each plays the team chosen");
            assert!(p.mh.is_h_(Some(hp)) && p.mh.is_h_(Some(jp)), "{what}: both players are the humans'");
            p.until(&format!("{what}: the joiner's screen follows its own team"), |p| p.mj.human_team == join_team);
            p.join.stop();
            p.host.stop();
        }
    }

    #[test]
    fn the_joiners_settings_follow_the_hosts() {
        let (mut p, _hb, _jb) = joined_pair();
        p.mh.game_speed = 0.7;
        p.mh.wind_mode = "gusty".into();
        p.host.settings = crate::ui::menu::host_setting_lines(&p.mh);
        assert_eq!(p.host_menu("p_breakaway"), Some(false));
        p.until("the joiner has the host's settings", |p| p.join.status(&p.mj).host_settings.contains(&"speed=70%".to_string()));
        let st = p.join.status(&p.mj);
        assert!(st.host_settings.contains(&"wind=gusty".to_string()), "{:?}", st.host_settings);
        let dir = std::env::temp_dir().join(format!("vu_slaved_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = crate::ui::Ui::new(dir);
        ui.net = Some(st);
        assert_eq!(crate::ui::menu::host_value(&ui, "speed").as_deref(), Some("70%"), "the joiner's menu shows the host's speed");
        p.join.stop();
        p.host.stop();
    }

    #[test]
    fn breakaway_host_and_joiner_play_at_once_and_each_dpad_throws() {
        for (scheme, host_rel, join_rel) in [("simple", false, false), ("full", false, false), ("full", true, false), ("simple", false, true), ("full", true, true)] {
            let (mut p, mut hb, mut jb_) = joined_pair();
            p.hh.pad.scheme = scheme.into();
            p.hh.pause_throw = false;
            p.hh.throw_on_press = !host_rel;
            p.jh.throw_on_press = !join_rel;
            p.hh.pad.show_path = true;
            assert_eq!(p.host_menu("p_breakaway"), Some(false), "{scheme}: the breakaway is the joiner's too");
            p.mh.pr_wait_start = false;
            p.all_choosing(scheme);
            let mine = p.host_takes(0, None);
            let theirs = p.joiner_takes(&mut jb_, 0);
            p.host_start(&mut hb);
            assert!(!p.hh.pick.on, "{scheme}: begun");
            p.mh.pr_wait_start = false;
            p.stepping = true;
            p.run(100);
            assert!(!p.hh.turns.active() && !p.jh.turns.active(), "{scheme}: no turns");
            assert!(p.mh.multi(), "{scheme}: seats in use");
            let (hp, jp) = (p.player_of("pad1"), p.player_of("net1"));
            assert_ne!(hp, jp);
            assert_eq!((p.mh.pl[hp].team, p.mh.pl[jp].team), (0, 0), "{scheme}: both on the breakaway's side ({mine:?} {theirs:?})");
            assert!(p.mh.is_h_(Some(hp)) && p.mh.is_h_(Some(jp)), "{scheme}: both players are the humans'");
            p.until(&format!("{scheme}: a still hold"), |p| p.mh.phase == vu_sim::match_::Phase::HOLD && p.mh.holder.is_some() && p.mh.windup_left <= 0.0 && p.mh.pending.is_none());
            p.stepping = false;
            let third = p.mh.teams[0].iter().copied().find(|&q| !p.mh.pl[q].benched && q != hp && q != jp).unwrap();
            p.mh.take_(Some(third));
            hb.axis(&mut p.hh, 0, GamepadAxis::LeftStickX, 1.0);
            jb_.axis(&mut p.jh, 1, GamepadAxis::LeftStickX, 1.0);
            p.run(120);
            let (sh, sj) = (p.mh.pl[hp].steer.length(), p.mh.pl[jp].steer.length());
            assert!(sh > 0.5 && sj > 0.5, "{scheme}: both steered in the same moment ({sh:.2}, {sj:.2})");
            hb.axis(&mut p.hh, 0, GamepadAxis::LeftStickX, 0.0);
            jb_.axis(&mut p.jh, 1, GamepadAxis::LeftStickX, 0.0);
            p.run(120);
            for (src, d, kind) in [("net1", GB::DPadRight, "forehand"), ("pad1", GB::DPadLeft, "backhand")] {
                p.stepping = true;
                p.until(&format!("{scheme}: a still hold"), |p| p.mh.phase == vu_sim::match_::Phase::HOLD && p.mh.holder.is_some() && p.mh.windup_left <= 0.0 && p.mh.pending.is_none());
                p.stepping = false;
                let who = p.player_of(src);
                p.mh.offence = 0;
                p.mh.take_(Some(who));
                p.run(60);
                let g = if src == "pad1" { 0 } else { 1 };
                assert!(p.hh.pad_ref(g).aiming, "{scheme}: {src} aims");
                let before = p.mh.windups;
                let rel = if src == "pad1" { host_rel } else { join_rel };
                if src == "pad1" {
                    hb.button(&mut p.hh, 0, d, true);
                } else {
                    jb_.button(&mut p.jh, 1, d, true);
                }
                p.run(40);
                if rel {
                    assert_eq!((p.mh.windups, p.hh.pad_ref(g).path_throw.as_str()), (before, kind), "{scheme}: {src}'s D-pad held: the {kind}'s path, nothing thrown");
                } else {
                    assert_eq!(p.mh.windups, before + 1, "{scheme}: {src}'s one press threw (action {:?})", p.hh.pad_ref(g).last_action);
                }
                if src == "pad1" {
                    hb.button(&mut p.hh, 0, d, false);
                } else {
                    jb_.button(&mut p.jh, 1, d, false);
                }
                p.run(40);
                assert_eq!(p.mh.windups, before + 1, "{scheme}: {src}'s D-pad threw once (action {:?})", p.hh.pad_ref(g).last_action);
                assert!(p.mh.windup_kind.contains(kind), "{scheme}: {src} threw a {}", p.mh.windup_kind);
                assert_eq!(p.mh.windup_by, Some(who), "{scheme}: {src}'s own player threw");
                p.stepping = true;
                p.run(200);
            }
            p.join.stop();
            p.host.stop();
        }
    }

    #[test]
    fn joiner_left_stick_aims_freely_shows_it_and_dumps_behind() {
        let flat = |a: GV3, b: GV3| vu_gd::Vec2::new(a.x as f64 - b.x as f64, a.z as f64 - b.z as f64).length();
        for scheme in ["simple", "full"] {
            let (mut p, mut hb, mut jb_) = joined_pair();
            p.hh.pad.show_path = true;
            p.jh.pad.show_path = true;
            p.hh.pad.scheme = scheme.into();
            p.hh.pause_throw = false;
            p.hh.throw_on_press = true;
            p.jh.throw_on_press = true;
            assert_eq!(p.host_menu("p_breakaway"), Some(false), "{scheme}: the breakaway is the joiner's too");
            p.mh.pr_wait_start = false;
            p.all_choosing(scheme);
            let mine = p.host_takes(0, None);
            let _ = p.joiner_takes(&mut jb_, 0);
            let _ = mine;
            p.host_start(&mut hb);
            p.mh.pr_wait_start = false;
            p.stepping = true;
            p.run(100);
            let jp = p.player_of("net1");
            for round in 0..2 {
                p.stepping = true;
                p.until(&format!("{scheme}: a still hold"), |p| p.mh.phase == vu_sim::match_::Phase::HOLD && p.mh.holder.is_some() && p.mh.windup_left <= 0.0 && p.mh.pending.is_none());
                p.stepping = false;
                p.mh.offence = 0;
                p.mh.take_(Some(jp));
                let d = p.mh.dir[0] as f32;
                let back = -vu_sim::field::pitch_l() as f32 + 10.0;
                if p.mh.pl[jp].pos.x * d < back {
                    p.mh.pl[jp].pos.x = back * d;
                }
                p.run(60);
                assert!(p.hh.pad_ref(1).aiming, "{scheme}: the joiner's player aims");
                let hp = p.mh.pl[jp].pos;
                let a0 = p.hh.pad_ref(1).aim;
                if round == 0 {
                    let toward = if hp.z > 0.0 { 1.0 } else { -1.0 };
                    jb_.axis(&mut p.jh, 1, GamepadAxis::LeftStickY, toward);
                    p.run(150);
                    jb_.axis(&mut p.jh, 1, GamepadAxis::LeftStickY, 0.0);
                } else {
                    jb_.axis(&mut p.jh, 1, GamepadAxis::LeftStickX, -d);
                    for _ in 0..100 {
                        if (p.hh.pad_ref(1).aim.x - hp.x) * d < -3.0 {
                            break;
                        }
                        p.run(20);
                    }
                    jb_.axis(&mut p.jh, 1, GamepadAxis::LeftStickX, 0.0);
                }
                p.run(250);
                let g = p.hh.pad_ref(1);
                let aim = g.aim;
                assert!(g.free_aim && g.snapped.is_none() && flat(aim, a0) > 2.0, "{scheme}: the joiner's left stick moved the target freely ({a0:?} -> {aim:?})");
                assert!(p.mj.human_aiming && flat(p.mj.human_aim, aim) < 0.05, "{scheme}: the joiner's field shows the target ({:?} vs {aim:?})", p.mj.human_aim);
                assert_eq!(p.mj.holder.map(|q| p.mj.pl[q].team), Some(p.mj.human_team), "{scheme}: her own team's thrower");
                let near = p.mj.preview_path.iter().map(|q| flat(*q, aim)).fold(f64::MAX, f64::min);
                assert!(p.mj.preview_path.len() >= 2 && near < 2.5, "{scheme}: the joiner's field shows the flight to it ({} points, {near:.2} m)", p.mj.preview_path.len());
                let before = p.mh.windups;
                let b = if round == 1 {
                    GB::DPadDown
                } else if (aim.z - hp.z) as f64 * p.mh.pl[jp].hand() * d as f64 > 0.0 {
                    GB::DPadRight
                } else {
                    GB::DPadLeft
                };
                jb_.button(&mut p.jh, 1, b, true);
                p.run(40);
                jb_.button(&mut p.jh, 1, b, false);
                p.run(40);
                assert_eq!(p.mh.windups, before + 1, "{scheme} round {round}: the joiner's one press threw (action {:?})", p.hh.pad_ref(1).last_action);
                assert_eq!(p.mh.windup_by, Some(jp));
                assert!(p.mh.windup_kind.contains("hand"), "{scheme}: {}", p.mh.windup_kind);
                let arr = p.mh.pending.as_ref().map(|r| r.borrow().arrival);
                assert!(arr.is_some_and(|a| flat(a, aim) < 4.0), "{scheme} round {round}: thrown to the target ({arr:?} vs {aim:?})");
                p.stepping = true;
                p.run(300);
            }
            eprintln!("[net] {scheme}: the largest snapshot {} bytes (one datagram: {})", p.host.max_snapshot_bytes, vu_net::link::MAX_UNRELIABLE);
            assert!(p.host.max_snapshot_bytes <= vu_net::link::MAX_UNRELIABLE, "{scheme}: every snapshot one datagram");
            p.join.stop();
            p.host.stop();
        }
    }

    #[test]
    fn throw_practice_rotates_and_the_joiners_dpad_throws_on_its_turn() {
        let (mut p, mut hb, mut jb_) = joined_pair();
        p.hh.pause_throw = false;
        assert_eq!(p.host_menu("p_throw"), Some(true), "the throw practice is for one player");
        p.until("the host's pick", |p| p.hh.pick.on);
        p.host_start(&mut hb);
        p.until("turns", |p| p.hh.turns.active());
        assert_eq!(p.hh.turn_src(), Some("pad1"));
        p.mh.pr_wait_start = false;
        let x = p.mh.pr_score.at("misses").i();
        p.mh.pr_score.set("misses", x + 1);
        p.until("the joiner's turn", |p| p.hh.turn_src() == Some("net1"));
        p.hh.turns.between = 0.0;
        p.stepping = true;
        p.until("the practice's thrower aims", |p| p.hh.pad.aiming);
        p.stepping = false;
        let before = p.mh.windups;
        jb_.button(&mut p.jh, 1, GB::DPadLeft, true);
        p.run(40);
        assert_eq!(p.mh.windups, before + 1, "the joiner's one press threw on its turn (action {:?})", p.hh.pad.last_action);
        jb_.button(&mut p.jh, 1, GB::DPadLeft, false);
        p.run(40);
        assert_eq!(p.mh.windups, before + 1, "the joiner's D-pad threw on its turn, once (action {:?})", p.hh.pad.last_action);
        assert!(p.mh.windup_kind.contains("backhand"), "{}", p.mh.windup_kind);
        p.join.stop();
        p.host.stop();
    }

    #[test]
    fn the_hosts_pause_menu_and_end_reach_the_joiner_at_once() {
        let (mut p, _hb, _jb) = joined_pair();
        assert_eq!(p.host_menu("pickup"), Some(false));
        p.until("the joiner in the host's started game", |p| p.join.status(&p.mj).host_started);
        let dir = std::env::temp_dir().join(format!("vu_hold_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = crate::ui::Ui::new(dir);
        ui.menu.visible = false;
        let name = p.host.cfg.name.clone();
        let mut hold = |p: &mut Pair, ui: &crate::ui::Ui| p.host.hold = hold_words(ui, &p.hh, &name);
        hold(&mut p, &ui);
        p.until("nothing holds", |p| p.join.status(&p.mj).host_hold.is_empty());
        p.hh.pad.paused = true;
        hold(&mut p, &ui);
        p.until("the pause on the joiner's screen", |p| p.join.status(&p.mj).host_hold.ends_with("paused the game"));
        p.hh.pad.paused = false;
        hold(&mut p, &ui);
        p.until("the pause over", |p| p.join.status(&p.mj).host_hold.is_empty());
        ui.menu.visible = true;
        hold(&mut p, &ui);
        p.until("the host's menu on the joiner's screen", |p| p.join.status(&p.mj).host_hold.contains("is in the menu"));
        ui.menu.visible = false;
        ui.replay.playing = true;
        hold(&mut p, &ui);
        p.until("the host's replay on the joiner's screen", |p| p.join.status(&p.mj).host_hold.contains("replay"));
        ui.replay.playing = false;
        hold(&mut p, &ui);
        p.until("going on", |p| p.join.status(&p.mj).host_hold.is_empty());
        p.host.stop();
        let t = Instant::now();
        while p.join.phase != NetPhase::Lost {
            assert!(t.elapsed().as_secs_f64() < 2.0, "the joiner left at once (phase {:?})", p.join.phase);
            let _ = p.join.step(&mut p.mj, &NetPadOut::default());
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let st = p.join.status(&p.mj);
        assert!(st.host_left, "the host ended it (not a lost connection)");
        p.join.stop();
    }

    #[test]
    fn three_computers_choose_any_players_of_either_team() {
        for (what, teams) in [("pickup", [0i64, 1, 0]), ("match", [1, 1, 0]), ("p_breakaway", [0, 1, 1]), ("pickup", [1, 1, 1])] {
            let label = format!("{what} {teams:?}");
            let (mut p, mut hb, _jb) = joined_pair();
            let c = crate::args::init(true);
            let mut m2 = Match::new(7, c.human_side());
            m2.async_ai = false;
            crate::input::setup_match(&mut m2);
            let j2 = JoinSession::start(&NetConfig::basic(NetRole::Join, "Jules", &format!("127.0.0.1:{}", p.host.port)));
            let mut h2 = Human::new(c);
            pads(&mut h2, &["Pad Gamma"]);
            h2.s.device.clear();
            h2.s.keyboard = false;
            h2.keyboard = false;
            p.more.push((j2, m2, h2));
            p.until(&format!("{label}: the second joiner in"), |p| p.more[0].0.phase == NetPhase::Joined);
            p.more[0].2.queue.push_back(RawEv::Pad(PadEvent::Button { device: 0, index: 0, pressed: true }));
            p.until(&format!("{label}: both joiners ready"), |p| p.host.ready_count() == 2);
            assert!(p.host_menu(what).is_some(), "{label}: started");
            p.until(&format!("{label}: the pick with all three"), |p| p.hh.pick.on && ["net1", "net2"].iter().all(|s| p.hh.pick.humans.iter().any(|x| x.src == *s)));
            let mine = p.host_takes(teams[0], None);
            let mut got = vec![mine.clone()];
            for (k, src) in ["net1", "net2"].into_iter().enumerate() {
                let i = p.hh.pick.humans.iter().position(|x| x.src == src).unwrap();
                if k == 1 {
                    p.hh.pick.humans[i].ring = Some(mine.clone());
                    p.more[0].2.queue.push_back(RawEv::Pad(PadEvent::Button { device: 0, index: crate::bindings::jb::A, pressed: true }));
                    p.more[0].2.queue.push_back(RawEv::Pad(PadEvent::Button { device: 0, index: crate::bindings::jb::A, pressed: false }));
                    p.run(150);
                    assert!(p.lead(src).pick.is_none(), "{label}: the host's player is not given to {src}");
                }
                let free = crate::pick::pickables(&p.mh).into_iter().find(|e| e.team == teams[k + 1] && e.line != "d" && !got.contains(e)).expect("a free player");
                p.hh.pick.humans[i].ring = Some(free.clone());
                if k == 0 {
                    p.tap(true, crate::bindings::jb::A);
                } else {
                    p.more[0].2.queue.push_back(RawEv::Pad(PadEvent::Button { device: 0, index: crate::bindings::jb::A, pressed: true }));
                    p.more[0].2.queue.push_back(RawEv::Pad(PadEvent::Button { device: 0, index: crate::bindings::jb::A, pressed: false }));
                }
                p.until(&format!("{label}: {src} chose"), |p| p.lead(src).pick.is_some());
                assert_eq!(p.lead(src).pick.as_ref(), Some(&free), "{label}: {src} has the player it chose");
                got.push(free);
            }
            p.host_start(&mut hb);
            p.until(&format!("{label}: begun"), |p| !p.hh.pick.on);
            let mut playing = vec![];
            for (k, src) in ["pad1", "net1", "net2"].into_iter().enumerate() {
                let seat = p.lead(src).seat;
                assert!(seat >= 0, "{label}: {src} has a seat");
                let e = p.mh.seats.at(seat).dict();
                assert_eq!(e.at("team").i(), teams[k], "{label}: {src} plays the team it chose");
                assert_eq!(e.at("slot").i(), got[k].slot, "{label}: {src} plays the player it chose");
                if let Some(q) = p.mh.seat_player(seat) {
                    assert!(p.mh.is_h_(Some(q)), "{label}: {src}'s player is a human's");
                    playing.push(q);
                }
            }
            assert!(!playing.is_empty(), "{label}: someone plays this point");
            let mut uniq = playing.clone();
            uniq.dedup();
            uniq.sort();
            uniq.dedup();
            assert_eq!(uniq.len(), playing.len(), "{label}: never two people on one player {playing:?}");
            p.until(&format!("{label}: the joiners' screens"), |p| p.mj.human_team == teams[1] && p.more[0].1.human_team == teams[2]);
            p.more[0].0.stop();
            p.join.stop();
            p.host.stop();
        }
    }

    #[test]
    fn three_humans_breakaway_roles_keys_lock_and_chat() {
        use crate::input::{kc, NET_NEXT_CUT};
        use vu_sim::key_throw::keys as gk;
        let key = |h: &mut Human, code: i64, down: bool| h.queue.push_back(RawEv::Key { code, pressed: down, echo: false, ctrl: false, shift: false, alt: false });
        let mut p = pair();
        p.windowed = true;
        p.until("joined", |p| p.join.phase == NetPhase::Joined);
        key(&mut p.jh, kc::SPACE, true);
        p.until("the first joiner ready", |p| p.host.ready_count() == 1);
        assert!(p.jh.keyboard, "the first joiner plays on its keyboard");
        p.hh.pick.hosting = true;
        let mut hb = BevyPads::new(&mut p.hh, &["Host Pad"]);
        let c = crate::args::init(true);
        let mut m2 = Match::new(7, c.human_side());
        m2.async_ai = false;
        crate::input::setup_match(&mut m2);
        let j2 = JoinSession::start(&NetConfig::basic(NetRole::Join, "Win", &format!("127.0.0.1:{}", p.host.port)));
        let mut h2 = Human::new(c);
        pads(&mut h2, &[]);
        h2.s.device.clear();
        p.more.push((j2, m2, h2));
        p.until("the second joiner in", |p| p.more[0].0.phase == NetPhase::Joined);
        key(&mut p.more[0].2, kc::SPACE, true);
        p.until("both joiners ready", |p| p.host.ready_count() == 2);
        assert!(p.more[0].2.keyboard);
        assert_eq!(p.host_menu("p_breakaway"), Some(false));
        p.mh.pr_wait_start = false;
        p.until("the pick on all three", |p| p.hh.pick.on && ["net1", "net2"].iter().all(|s| p.hh.pick.humans.iter().any(|x| x.src == *s)) && p.jh.pick.on && p.more[0].2.pick.on);
        let kb = crate::pick::pick_hint(iq_pad::InputKind::KeyboardMouse, false);
        assert!(kb.contains("Space") && kb.contains("arrows or Tab") && kb.contains("click"), "{kb}");
        let mine = p.host_takes(0, None);
        let tap = |p: &mut Pair, code: i64| {
            key(&mut p.jh, code, true);
            key(&mut p.jh, code, false);
            p.run(80);
        };
        tap(&mut p, kc::TAB);
        let r1 = p.lead("net1").ring.clone().expect("Tab put the first joiner's ring on a player");
        tap(&mut p, kc::SPACE);
        p.until("the first joiner's pick", |p| p.lead("net1").pick.is_some());
        assert_eq!(p.lead("net1").pick, Some(r1.clone()));
        assert_ne!(r1, mine, "a taken player is never the ring's");
        tap(&mut p, kc::TAB);
        tap(&mut p, kc::SPACE);
        let first = p.lead("net1").pick.clone().unwrap();
        assert_ne!(first, r1, "the first joiner changed its player before the host began");
        let click = |p: &mut Pair, e: &crate::pick::Entry| {
            let at = crate::pick::pos(&p.more[0].1, e);
            p.more[0].2.queue.push_back(RawEv::MouseButton { right: false, pressed: true, ground: Some(at) });
            p.more[0].2.queue.push_back(RawEv::MouseButton { right: false, pressed: false, ground: Some(at) });
            p.run(150);
        };
        click(&mut p, &mine);
        assert!(p.lead("net2").pick.is_none(), "the host's player is not given to the second joiner");
        let free = crate::pick::pickables(&p.mh).into_iter().find(|e| e.team == 0 && e.line != "d" && *e != mine && *e != first).expect("a free player");
        click(&mut p, &free);
        p.until("the second joiner's click took her", |p| p.lead("net2").pick.as_ref() == Some(&free));
        p.host_start(&mut hb);
        p.until("begun", |p| !p.hh.pick.on);
        p.mh.pr_wait_start = false;
        p.stepping = true;
        p.until("a still hold", |p| p.mh.phase == vu_sim::match_::Phase::HOLD && p.mh.holder.is_some() && p.mh.windup_left <= 0.0 && p.mh.pending.is_none());
        p.stepping = false;
        let (hp, j1, j2) = (p.player_of("pad1"), p.player_of("net1"), p.player_of("net2"));
        p.mh.offence = 0;
        p.mh.take_(Some(hp));
        p.run(120);
        assert!(p.hh.pad_ref(0).aiming, "the pad's player holds and aims");
        let second_cuts = |p: &mut Pair| {
            let (_, m, h) = &mut p.more[0];
            h.keys_cutter(m)
        };
        assert!(p.jh.keys_cutter(&mut p.mj) && second_cuts(&mut p), "both keyboard players are cutters");
        let mut hud = crate::play_hud::PlayHud::default();
        crate::play_hud::feed_pads(&mut hud, &p.jh, &mut p.mj, &bevy::prelude::ButtonInput::default());
        assert!(hud.keys_cutter, "the first joiner's chart is a cutter's");
        let kv = hud.keys.clone().expect("the keyboard chart is up");
        let cells = hud.key_cells(&mut p.mj, &kv, None, 0);
        assert!(cells.iter().filter(|c| ["up", "left", "down", "right"].contains(&c.id)).all(|c| c.what == "run"), "the arrows run a cutter: {cells:?}");
        assert!(!cells.iter().any(|c| c.id == "Ent" && !c.what.is_empty()), "no thrower's next cut on a cutter's chart");
        for (k, arrow) in [(0usize, gk::RIGHT), (1, gk::LEFT)] {
            let h = if k == 0 { &mut p.jh } else { &mut p.more[0].2 };
            key(h, arrow, true);
        }
        p.stepping = true;
        p.run(150);
        let (s1, s2) = (p.mh.pl[j1].steer.length(), p.mh.pl[j2].steer.length());
        assert!(s1 > 0.5 && s2 > 0.5, "each keyboard cutter's arrow runs her ({s1:.2}, {s2:.2})");
        key(&mut p.jh, gk::RIGHT, false);
        key(&mut p.more[0].2, gk::LEFT, false);
        p.run(60);
        p.until("a still hold", |p| p.mh.phase == vu_sim::match_::Phase::HOLD && p.mh.holder.is_some() && p.mh.windup_left <= 0.0 && p.mh.pending.is_none());
        p.stepping = false;
        p.mh.offence = 0;
        p.mh.take_(Some(j1));
        p.run(150);
        assert!(!p.jh.keys_cutter(&mut p.mj), "the first joiner holds: her keys are the thrower's");
        let g1 = p.hh.pick.humans.iter().position(|x| x.src == "net1").and_then(|i| p.hh.pick.gp_index(i)).expect("net1's pad state");
        assert!(p.hh.pad_ref(g1).aiming, "the first joiner's seat aims on the host");
        let before = p.hh.pad_ref(g1).snapped;
        key(&mut p.jh, gk::KP_ENTER, true);
        key(&mut p.jh, gk::KP_ENTER, false);
        p.run(150);
        let g = p.hh.pad_ref(g1);
        let (snapped, aim) = (g.snapped, g.aim);
        assert!(snapped.is_some() && snapped != before || p.hh.pad_ref(g1).last_action.contains("huck"), "the joiner's Enter locked on (was {before:?}, now {snapped:?}, {})", p.hh.pad_ref(g1).last_action);
        assert!(p.mj.human_aiming, "the first joiner's screen shows the green target");
        let d = ((p.mj.human_aim.x - aim.x).powi(2) + (p.mj.human_aim.z - aim.z).powi(2)).sqrt();
        assert!(d < 1.0, "her green target is the lock's ({:?} vs {aim:?})", p.mj.human_aim);
        assert!(second_cuts(&mut p), "the second joiner is still a cutter");
        let _ = NET_NEXT_CUT;
        p.mh.take_(Some(hp));
        p.run(150);
        assert!(p.hh.pad_ref(0).aiming, "the pad seat aims after the disc came to her");
        let wu = p.mh.windups;
        hb.button(&mut p.hh, 0, GB::DPadRight, true);
        p.run(40);
        hb.button(&mut p.hh, 0, GB::DPadRight, false);
        p.run(40);
        assert_eq!(p.mh.windups, wu + 1, "the pad seat threw");
        assert_eq!(p.mh.windup_by, Some(hp));
        p.more[0].2.chat_ok = true;
        key(&mut p.more[0].2, kc::ENTER, true);
        key(&mut p.more[0].2, kc::ENTER, false);
        p.run(30);
        assert!(p.more[0].2.chat.is_some(), "Enter opened the chat line");
        p.more[0].2.push_text("well thrown");
        key(&mut p.more[0].2, kc::ENTER, true);
        key(&mut p.more[0].2, kc::ENTER, false);
        p.until("the chat line everywhere", |p| {
            let want = "Win: well thrown".to_string();
            p.host.chat.lines().contains(&want) && p.join.chat.lines().contains(&want) && p.more[0].0.chat.lines().contains(&want)
        });
        let st = p.join.status(&p.mj);
        assert_eq!(st.chat.last().map(String::as_str), Some("Win: well thrown"), "the first joiner's chat box shows it");
        p.more[0].0.stop();
        p.join.stop();
        p.host.stop();
    }

    #[test]
    fn breakaway_host_keyboard_joined_keyboard_and_joined_pad() {
        use crate::input::kc;
        use vu_sim::key_throw::keys as gk;
        let key = |h: &mut Human, code: i64, down: bool| h.queue.push_back(RawEv::Key { code, pressed: down, echo: false, ctrl: false, shift: false, alt: false });
        let mut p = pair();
        p.windowed = true;
        pads(&mut p.hh, &[]);
        p.hh.keyboard = true;
        p.hh.s.keyboard = true;
        p.hh.pause_throw = false;
        p.until("joined", |p| p.join.phase == NetPhase::Joined);
        key(&mut p.jh, kc::SPACE, true);
        p.until("the keyboard joiner ready", |p| p.host.ready_count() == 1);
        p.hh.pick.hosting = true;
        let c = crate::args::init(true);
        let mut m2 = Match::new(7, c.human_side());
        m2.async_ai = false;
        crate::input::setup_match(&mut m2);
        let j2 = JoinSession::start(&NetConfig::basic(NetRole::Join, "Desk", &format!("127.0.0.1:{}", p.host.port)));
        let mut h2 = Human::new(c);
        pads(&mut h2, &["Pad Gamma"]);
        h2.s.device.clear();
        h2.s.keyboard = false;
        h2.keyboard = false;
        let mut gb = BevyPads::new(&mut h2, &["Pad Gamma"]);
        p.more.push((j2, m2, h2));
        p.until("the pad joiner in", |p| p.more[0].0.phase == NetPhase::Joined);
        gb.button(&mut p.more[0].2, 0, GB::South, true);
        p.run(30);
        gb.button(&mut p.more[0].2, 0, GB::South, false);
        p.until("both joiners ready", |p| p.host.ready_count() == 2);
        assert_eq!(p.host_menu("p_breakaway"), Some(false));
        p.mh.pr_wait_start = false;
        p.until("the pick on all three", |p| p.hh.pick.on && ["net1", "net2"].iter().all(|s| p.hh.pick.humans.iter().any(|x| x.src == *s)));
        let all = crate::pick::pickables(&p.mh);
        let side0: Vec<crate::pick::Entry> = all.into_iter().filter(|e| e.team == 0 && e.line != "d").collect();
        let at = crate::pick::pos(&p.mh, &side0[0]);
        p.hh.queue.push_back(RawEv::MouseButton { right: false, pressed: true, ground: Some(at) });
        p.until("the host's pick", |p| p.lead("keys").pick.is_some());
        for code in [kc::TAB, kc::SPACE] {
            key(&mut p.jh, code, true);
            key(&mut p.jh, code, false);
            p.run(80);
        }
        p.until("the keyboard joiner's pick", |p| p.lead("net1").pick.is_some());
        let taken: Vec<crate::pick::Entry> = p.hh.pick.humans.iter().filter_map(|x| x.pick.clone()).collect();
        let free = side0.iter().find(|e| !taken.contains(e)).cloned().expect("a free player");
        let i = p.hh.pick.humans.iter().position(|x| x.src == "net2").unwrap();
        p.hh.pick.humans[i].ring = Some(free.clone());
        gb.button(&mut p.more[0].2, 0, GB::South, true);
        p.run(30);
        gb.button(&mut p.more[0].2, 0, GB::South, false);
        p.until("the pad joiner's pick", |p| p.lead("net2").pick.is_some());
        p.hh.queue.push_back(RawEv::Key { code: 71, pressed: true, echo: false, ctrl: false, shift: false, alt: false });
        p.until("begun", |p| !p.hh.pick.on);
        p.mh.pr_wait_start = false;
        p.stepping = true;
        let still = |p: &Pair| p.mh.phase == vu_sim::match_::Phase::HOLD && p.mh.holder.is_some() && p.mh.windup_left <= 0.0 && p.mh.pending.is_none();
        p.until("a still hold", still);
        p.stepping = false;
        let (hk, j1, jp) = (p.player_of("keys"), p.player_of("net1"), p.player_of("net2"));
        p.mh.offence = 0;
        p.mh.take_(Some(jp));
        p.run(150);
        let gp = p.hh.pick.humans.iter().position(|x| x.src == "net2").and_then(|i| p.hh.pick.gp_index(i)).unwrap();
        assert!(p.hh.pad_ref(gp).aiming, "the pad joiner's seat aims once the disc is hers");
        assert!(p.more[0].1.human_aiming, "the pad joiner's screen shows her green target");
        assert!(p.hh.keys_cutter(&mut p.mh) && p.jh.keys_cutter(&mut p.mj), "both keyboards cut");
        key(&mut p.hh, gk::UP, true);
        key(&mut p.jh, gk::DOWN, true);
        p.stepping = true;
        p.run(150);
        let (s1, s2) = (p.mh.pl[hk].steer.length(), p.mh.pl[j1].steer.length());
        assert!(s1 > 0.5 && s2 > 0.5, "the host's and the joiner's keyboard cutters run ({s1:.2}, {s2:.2})");
        key(&mut p.hh, gk::UP, false);
        key(&mut p.jh, gk::DOWN, false);
        p.run(40);
        p.until("a still hold", still);
        p.stepping = false;
        p.mh.offence = 0;
        p.mh.take_(Some(jp));
        p.run(150);
        let wu = p.mh.windups;
        gb.button(&mut p.more[0].2, 0, GB::DPadRight, true);
        p.run(40);
        gb.button(&mut p.more[0].2, 0, GB::DPadRight, false);
        p.run(40);
        assert_eq!((p.mh.windups, p.mh.windup_by), (wu + 1, Some(jp)), "the pad joiner threw");
        p.stepping = true;
        p.run(200);
        p.until("a still hold", still);
        p.stepping = false;
        p.mh.offence = 0;
        p.mh.take_(Some(hk));
        let d = p.mh.dir[0] as f32;
        let hp = p.mh.pl[hk].pos;
        for (k, q) in [j1, jp].into_iter().enumerate() {
            p.mh.pl[q].pos = vu_gd::Vec3::f32(hp.x + d * 9.0, 0.0, hp.z + if k == 0 { 7.0 } else { -7.0 });
        }
        let mk = p.mh.marker_();
        for q in p.mh.teams[1].clone() {
            if Some(q) != mk {
                p.mh.pl[q].pos.x -= d * 40.0;
            }
        }
        p.run(60);
        assert!(!p.hh.keys_cutter(&mut p.mh), "the host's keyboard holds: the thrower's keys");
        assert!(p.hh.pad.aiming, "the host's keyboard seat aims");
        key(&mut p.hh, gk::KP_ENTER, true);
        key(&mut p.hh, gk::KP_ENTER, false);
        p.run(60);
        assert!(p.hh.pad.snapped.is_some(), "the host's Enter locked on ({})", p.hh.key_note);
        assert!(p.mj.human_aiming, "the joiners see the thrower's target");
        p.more[0].0.stop();
        p.join.stop();
        p.host.stop();
    }

    #[test]
    fn a_match_has_a_light_steady_wind_and_the_joiner_has_the_hosts() {
        const MPH: f64 = 0.44704;
        let (mut light, mut n) = (0, 0);
        for seed in 1..=60 {
            let c = crate::args::init(true);
            let mut m = Match::new(seed, c.human_side());
            m.async_ai = false;
            crate::input::setup_match(&mut m);
            m.wind_mode = "none".into();
            m.realism = 0.0;
            m.start_practice("", 1);
            m.apply_wind_setting();
            let mph = m.wind_base.length() / MPH;
            assert!((1.0..=7.0).contains(&mph), "seed {seed}: some wind, never strong ({mph:.2} mph)");
            assert!(m.wind_still && m.gust == 0.0, "seed {seed}: steady");
            n += 1;
            if mph <= 3.0 {
                light += 1;
            }
            if seed <= 3 {
                let w0 = m.wind;
                for _ in 0..600 {
                    m.step(DT);
                }
                assert_eq!(m.wind, w0, "seed {seed}: the wind holds, no gusts and no turning");
                let mut m2 = Match::new(seed, c.human_side());
                m2.async_ai = false;
                crate::input::setup_match(&mut m2);
                m2.wind_mode = "none".into();
                m2.realism = 0.0;
                m2.start_practice("", 1);
                m2.apply_wind_setting();
                assert_eq!(m2.wind_base, m.wind_base, "seed {seed}: deterministic");
                m.start_pickup(false);
                m.apply_wind_setting();
                assert_eq!(m.wind_base.length(), 0.0, "seed {seed}: a pickup with Wind none has none");
            }
        }
        assert!(light * 10 >= n * 6, "usually 3 mph or less: {light} of {n}");
        assert!(light < n, "but not always");
        let (mut p, _hb, _jb) = joined_pair();
        p.mh.wind_mode = "none".into();
        p.mh.realism = 0.0;
        assert_eq!(p.host_menu("match"), Some(false));
        let w = p.mh.wind;
        assert!(w.length() > 0.3, "the host's match has wind");
        p.until("the joiner's screen has the host's wind", |p| (p.mj.wind - w).length() < 0.01);
        p.join.stop();
        p.host.stop();
    }

    #[test]
    fn a_guests_huddle_panel_works_and_both_screens_show_it() {
        use bevy::input::gamepad::GamepadButton as GB;
        use vu_sim::key_throw::keys as gk;
        for (host_team, join_team) in [(0i64, 1i64), (1, 1)] {
            let what = format!("host {host_team}, guest {join_team}");
            let (mut p, mut hb, mut jb_) = joined_pair();
            assert_eq!(p.host_menu("match"), Some(false));
            p.all_choosing(&what);
            let mine = p.host_takes(host_team, None);
            let _ = p.joiner_takes(&mut jb_, join_team);
            assert_ne!(p.lead("net1").pick, Some(mine));
            p.until("everyone chose", |p| crate::pick::pick_status(&p.jh) == "Everyone has chosen: the host begins");
            p.host_start(&mut hb);
            assert!(!p.hh.pick.on, "{what}: begun");
            p.until(&format!("{what}: the guest plays her team"), |p| p.mj.human_team == join_team);
            let t = join_team as usize;
            let both = |p: &Pair, f: &dyn Fn(&Match) -> String| (f(&p.mh), f(&p.mj));
            let press = |p: &mut Pair, jb_: &mut BevyPads, b: GB, hold_ms: u64| {
                jb_.button(&mut p.jh, 1, b, true);
                p.run(hold_ms);
                jb_.button(&mut p.jh, 1, b, false);
                p.run(60);
            };
            p.mh.huddle_open = true;
            p.mh.phase = vu_sim::match_::Phase::LINE_UP;
            p.mh.offence = 1 - join_team;
            p.until(&format!("{what}: the guest's huddle"), |p| p.mj.huddle_open && p.mj.offence == 1 - join_team);
            for (b, want) in [(GB::East, "person"), (GB::North, "zone"), (GB::East, "person")] {
                press(&mut p, &mut jb_, b, 60);
                p.until(&format!("{what}: {want} on both screens"), |p| both(p, &|m| m.defence[t].clone()) == (want.to_string(), want.to_string()));
            }
            for (b, want) in [(GB::DPadRight, "backhand"), (GB::DPadUp, "straight"), (GB::DPadDown, "trap"), (GB::DPadLeft, "forehand")] {
                press(&mut p, &mut jb_, b, 60);
                p.until(&format!("{what}: force {want} on both screens"), |p| both(p, &|m| m.force[t].clone()) == (want.to_string(), want.to_string()));
            }
            let line = p.mh.line_on.at(join_team).i();
            press(&mut p, &mut jb_, GB::RightTrigger, 60);
            press(&mut p, &mut jb_, GB::LeftTrigger, 60);
            assert_eq!((p.mh.line_on.at(join_team).i(), p.mj.line_on.at(join_team).i()), (line, line), "{what}");
            p.stepping = true;
            jb_.button(&mut p.jh, 1, GB::West, true);
            p.until(&format!("{what}: a breath on both screens"), |p| p.mh.breaths_done >= 1 && p.mj.breaths_done >= 1);
            jb_.button(&mut p.jh, 1, GB::West, false);
            p.stepping = false;
            p.run(60);
            p.jh.keyboard = true;
            p.jh.pad_live = false;
            for (k, want) in [(gk::KP_3, "person"), (gk::KP_8, "zone")] {
                p.jh.queue.push_back(RawEv::Key { code: k, pressed: true, echo: false, ctrl: false, shift: false, alt: false });
                p.jh.queue.push_back(RawEv::Key { code: k, pressed: false, echo: false, ctrl: false, shift: false, alt: false });
                p.until(&format!("{what}: the keyboard's {want} on both screens"), |p| both(p, &|m| m.defence[t].clone()) == (want.to_string(), want.to_string()));
            }
            p.jh.keyboard = false;
            p.mh.offence = join_team;
            p.until(&format!("{what}: the guest's team receives"), |p| p.mj.offence == join_team);
            for (b, want) in [(GB::North, "horizontal"), (GB::East, "vertical"), (GB::North, "horizontal")] {
                press(&mut p, &mut jb_, b, 60);
                p.until(&format!("{what}: {want} on both screens"), |p| both(p, &|m| m.play[t].clone()) == (want.to_string(), want.to_string()));
            }
            if host_team == join_team {
                hb.button(&mut p.hh, 0, GB::East, true);
                p.run(60);
                hb.button(&mut p.hh, 0, GB::East, false);
                p.until(&format!("{what}: the host's vertical on both screens"), |p| both(p, &|m| m.play[t].clone()) == ("vertical".to_string(), "vertical".to_string()));
            }
            press(&mut p, &mut jb_, GB::South, 60);
            if host_team == join_team {
                p.until(&format!("{what}: the guest's A begins the point"), |p| !p.mh.huddle_open && !p.mj.huddle_open);
            } else {
                p.until(&format!("{what}: the guest's team ready on both screens"), |p| p.mh.huddle_in[t] && p.mj.huddle_in[t]);
                assert!(p.mh.huddle_open, "{what}: the host's team is not ready yet");
                hb.button(&mut p.hh, 0, GB::South, true);
                p.run(60);
                hb.button(&mut p.hh, 0, GB::South, false);
                p.until(&format!("{what}: the host's A begins the point"), |p| !p.mh.huddle_open && !p.mj.huddle_open);
            }
            p.join.stop();
            p.host.stop();
        }
    }

    #[test]
    fn a_new_mode_from_the_menu_opens_its_own_pick_on_both_screens() {
        let (mut p, mut hb, mut jb_) = joined_pair();
        p.mh.pr_hold = true;
        let dialog_up = |p: &mut Pair| {
            let dir = std::env::temp_dir().join(format!("vu_dlg_{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let mut ui = crate::ui::Ui::new(dir);
            let mut sim = crate::sim::build_sim(1);
            std::mem::swap(&mut sim.m, &mut p.mh);
            {
                let mut c = crate::ui::Ctx { h: &mut p.hh, sim: &mut sim, cam: &mut p.cam };
                ui.dialog_tick(&mut c);
            }
            std::mem::swap(&mut sim.m, &mut p.mh);
            p.hh.dialog_up
        };
        let play = |p: &mut Pair, hb: &mut BevyPads, jb_: &mut BevyPads, what: &str, team: i64, n: usize| {
            assert_eq!(p.host_menu(what), Some(false), "{what}: the guest's too");
            assert!(p.hh.pick.on, "{what}: the pick opens");
            let can = crate::pick::pickables(&p.mh);
            assert_eq!(can.len(), n, "{what}: the pick offers {n} players: {can:?}");
            assert!(can.iter().all(|e| e.line == "d" || !p.mh.pl[p.mh.teams[e.team as usize][e.slot as usize]].benched), "{what}: nobody benched offered");
            assert!(!dialog_up(p), "{what}: no practice dialog over the pick");
            p.all_choosing(what);
            let team = if team < 0 { p.mh.offence } else { team };
            let mine = p.host_takes(team, None);
            let theirs = p.joiner_takes(jb_, team);
            assert_ne!(mine, theirs);
            p.host_start(hb);
            assert!(!p.hh.pick.on, "{what}: begun");
            assert!(p.lead("pad1").seat >= 0 && p.lead("net1").seat >= 0, "{what}: both have seats");
            if what != "match" {
                let (hp, jp) = (p.player_of("pad1"), p.player_of("net1"));
                assert!(p.mh.is_h_(Some(hp)) && p.mh.is_h_(Some(jp)), "{what}: both play the players they chose");
                assert!(!p.mh.pl[hp].benched && !p.mh.pl[jp].benched, "{what}: neither is benched");
            }
            p.until(&format!("{what}: the guest's pick closes"), |p| !p.jh.pick.on);
            p.mh.pr_wait_start = false;
            p.stepping = true;
            p.run(400);
            p.stepping = false;
        };
        play(&mut p, &mut hb, &mut jb_, "match", 1, 28);
        play(&mut p, &mut hb, &mut jb_, "p_breakaway", -1, 6);
        let on: Vec<usize> = (0..14).filter(|&q| !p.mh.pl[q].benched).collect();
        assert_eq!(on.len(), 6, "the breakaway: three on three");
        play(&mut p, &mut hb, &mut jb_, "match", 1, 28);
        play(&mut p, &mut hb, &mut jb_, "p_breakaway", -1, 6);
        play(&mut p, &mut hb, &mut jb_, "p_offence", -1, 14);
        p.join.stop();
        p.host.stop();
    }

    #[test]
    fn each_screen_shows_the_chooser_and_greys_the_others_choice() {
        let (mut p, mut hb, mut jb_) = joined_pair();
        assert_eq!(p.host_menu("match"), Some(false), "the guest's too");
        p.all_choosing("match");
        for (side, h, m) in [("host", &p.hh, &p.mh), ("guest", &p.jh, &p.mj)] {
            assert!(h.pick.on, "{side}: the chooser is up");
            let lines = crate::pick::roster_lines(h, m);
            assert_eq!(lines.len(), 28, "{side}: every player of both lines offered");
            assert!(lines.iter().all(|l| l.by.is_none() && !l.greyed), "{side}: nobody taken yet");
        }
        let mine = p.host_takes(1, None);
        let theirs = p.joiner_takes(&mut jb_, 1);
        assert_ne!(mine, theirs, "both on one team, two players");
        p.until("the guest's screen has both choices", |p| p.jh.pick.humans.iter().filter(|x| x.pick.is_some()).count() == 2);
        let (hn, jn) = (p.lead("pad1").name.clone(), p.lead("net1").name.clone());
        for (side, h, m, own, other, other_name) in [("host", &p.hh, &p.mh, &mine, &theirs, &jn), ("guest", &p.jh, &p.mj, &theirs, &mine, &hn)] {
            let lines = crate::pick::roster_lines(h, m);
            let at = |e: &crate::pick::Entry| lines.iter().find(|l| &l.row.entry == e).cloned().unwrap();
            let (o, t) = (at(own), at(other));
            assert!(o.mine && !o.greyed, "{side}: its own choice marked, not greyed");
            assert!(t.greyed && !t.mine && t.by.as_ref().map(|b| &b.0) == Some(other_name), "{side}: the other's choice greyed with her name ({:?})", t.by);
            assert_eq!(lines.iter().filter(|l| l.greyed).count(), 1, "{side}: only the other's choice greyed");
        }
        p.host_start(&mut hb);
        assert!(!p.hh.pick.on);
        assert!(p.lead("pad1").seat >= 0 && p.lead("net1").seat >= 0 && p.lead("pad1").seat != p.lead("net1").seat, "both have their seats");
        p.join.stop();
        p.host.stop();
    }

    #[test]
    fn each_computer_sees_the_others_aids_and_the_hosts_rule() {
        use crate::aids::{host_frame_with, join_frame_with, AidState};
        let (mut p, _hb, _jb) = joined_pair();
        let c = crate::args::init(true);
        let mut m2 = Match::new(7, c.human_side());
        m2.async_ai = false;
        crate::input::setup_match(&mut m2);
        let j2 = JoinSession::start(&NetConfig::basic(NetRole::Join, "Jules", &format!("127.0.0.1:{}", p.host.port)));
        let mut h2 = Human::new(c);
        pads(&mut h2, &["Pad Gamma"]);
        h2.s.device.clear();
        h2.s.keyboard = false;
        h2.keyboard = false;
        p.more.push((j2, m2, h2));
        p.until("Jules in", |p| p.more[0].0.phase == NetPhase::Joined);
        p.more[0].2.queue.push_back(RawEv::Pad(PadEvent::Button { device: 0, index: 0, pressed: true }));
        p.until("both have their controls", |p| p.host.ready_count() == 2);
        let mut ha = AidState::new(true, 0);
        let mut ja = AidState::new(false, 1);
        let mut old = AidState::new(false, 2);
        (ha.silent, ja.silent, old.silent) = (false, false, true);
        p.hh.pad.show_path = true;
        p.hh.pad2.show_path = true;
        p.hh.s.cam_fixed = true;
        p.hh.pause_throw = false;
        p.jh.pad.show_path = true;
        p.jh.pad2.show_path = true;
        p.jh.s.cam_fixed = true;
        p.more[0].2.s.cam_fixed = true;
        let frame = |p: &mut Pair, ha: &mut AidState, ja: &mut AidState, old: &mut AidState, rule: bool| {
            host_frame_with(ha, rule, &mut p.host, &mut p.hh, &p.mh);
            let pl = p.join.status(&p.mj).players;
            join_frame_with(ja, &mut p.join, &mut p.jh, &p.mj, &pl);
            let (j2, m2, h2) = &mut p.more[0];
            let pl2 = j2.status(m2).players;
            join_frame_with(old, j2, h2, m2, &pl2);
            p.run(20);
        };
        let until = |p: &mut Pair, ha: &mut AidState, ja: &mut AidState, old: &mut AidState, rule: bool, what: &str, f: &dyn Fn(&Pair, &AidState, &AidState) -> bool| {
            let t = Instant::now();
            while !f(p, ha, ja) {
                assert!(t.elapsed().as_secs() < 10, "gave up waiting for: {what}\nhost: {:?}\njoiner: {:?}", ha.strip_lines(), ja.strip_lines());
                frame(p, ha, ja, old, rule);
            }
        };
        p.mh.clock = 12.0;
        p.mj.clock = 12.0;
        until(&mut p, &mut ha, &mut ja, &mut old, false, "each sees the others' aids", &|_, ha, ja| {
            ha.strip_lines() == ["Joanna: camera up and down the field", "Jules: not told (an older version)"] && ja.strip_lines().first().map(String::as_str) == Some("Hosta: camera up and down the field")
        });
        assert!(ha.tags().iter().any(|t| t.0 == 1 && t.1 == ["cam"]), "the dot after Joanna's name: {:?}", ha.tags());
        assert!(ja.strip_lines().iter().any(|l| l == "Jules: not told (an older version)"), "{:?}", ja.strip_lines());
        p.mh.clock = 30.0;
        p.mj.clock = 30.0;
        p.jh.s.cam_fixed = false;
        p.jh.out.cam_fixed = false;
        until(&mut p, &mut ha, &mut ja, &mut old, false, "Joanna's aid goes off", &|_, ha, _| ha.strip_lines().first().map(String::as_str) == Some("Joanna: none"));
        p.mh.clock = 45.0;
        p.mj.clock = 45.0;
        until(&mut p, &mut ha, &mut ja, &mut old, true, "the rule reaches Joanna", &|p, _, ja| ja.rule_off && !p.hh.s.cam_fixed);
        assert_eq!(ja.strip_lines()[0], "Host: aids off for everyone");
        p.jh.s.cam_fixed = true;
        frame(&mut p, &mut ha, &mut ja, &mut old, true);
        assert!(!p.jh.s.cam_fixed, "an aid stays off under the rule");
        assert!(p.jh.pad.show_path && p.hh.pad.show_path, "Show throw path: not an aid, the rule leaves it");
        until(&mut p, &mut ha, &mut ja, &mut old, true, "the host's list under the rule", &|_, ha, _| {
            ha.strip_lines() == ["Host: aids off for everyone", "Joanna: none", "Jules: against the host's rule: not told (an older version)"]
        });
        p.mh.clock = 70.0;
        p.mj.clock = 70.0;
        until(&mut p, &mut ha, &mut ja, &mut old, false, "allowed again", &|p, _, ja| !ja.rule_off && p.hh.s.cam_fixed);
        let r = ha.report_lines().join("\n");
        assert!(r.contains("Joanna had camera up and down the field on from point 1 (0-0), 0:12 to point 1 (0-0), 0:30"), "{r}");
        assert!(!r.contains("path") && ha.strip_lines().iter().chain(ja.strip_lines().iter()).all(|l| !l.contains("path")), "no throw path anywhere: {r}");
        assert!(r.contains("The host turned aids off for everyone at point 1 (0-0), 0:45") && r.contains("The host allowed aids again at point 1 (0-0), 1:10"), "{r}");
        assert!(r.contains("Hosta had camera up and down the field on from"), "{r}");
        eprintln!("host's report:\n{r}");
    }

    #[test]
    fn the_host_switches_everyone_to_another_task_through_the_waiting_room() {
        use crate::ui::room;
        let (mut p, _hb, _jb) = joined_pair();
        let c = crate::args::init(true);
        let mut m2 = Match::new(7, c.human_side());
        m2.async_ai = false;
        crate::input::setup_match(&mut m2);
        let j2 = JoinSession::start(&NetConfig::basic(NetRole::Join, "Jules", &format!("127.0.0.1:{}", p.host.port)));
        let mut h2 = Human::new(c);
        pads(&mut h2, &["Pad Gamma"]);
        h2.s.device.clear();
        h2.s.keyboard = false;
        h2.keyboard = false;
        p.more.push((j2, m2, h2));
        p.until("the second joiner in", |p| p.more[0].0.phase == NetPhase::Joined);
        p.more[0].2.queue.push_back(RawEv::Pad(PadEvent::Button { device: 0, index: 0, pressed: true }));
        p.until("both joiners have their controls", |p| p.host.ready_count() == 2);
        p.hh.s.net_game = "p_breakaway".into();
        host_task(&mut p.host, &p.hh.s.net_game.clone());
        let mut rooms = [room::new_room(&p.join.status(&p.mj)), room::new_room(&p.more[0].0.status(&p.more[0].1))];
        let sync = |p: &mut Pair, rooms: &mut [iq_lobby::Room; 2]| {
            room::sync(&mut rooms[0], &p.join.status(&p.mj));
            room::sync(&mut rooms[1], &p.more[0].0.status(&p.more[0].1));
            p.join.set_ready(rooms[0].me_ready());
            p.more[0].0.set_ready(rooms[1].me_ready());
        };
        p.until("both joiners hear the task", |p| [p.join.status(&p.mj), p.more[0].0.status(&p.more[0].1)].iter().all(|s| s.host_settings.contains(&"task=p_breakaway".to_string())));
        sync(&mut p, &mut rooms);
        for r in &rooms {
            let v = r.view();
            assert_eq!((v.task.as_str(), v.task_detail.as_str(), v.task_choose), ("Task: Breakaway practice", "The breakaway practice (three on three)", false));
        }
        let host_ready = |p: &Pair| p.host.status(&p.mh).players.iter().filter(|x| !x.host && x.ready).count();
        for r in rooms.iter_mut() {
            assert_eq!(r.toggle_ready(), Some(true));
        }
        sync(&mut p, &mut rooms);
        p.until("both ready at the host", |p| host_ready(p) == 2);
        p.hh.s.net_game = crate::settings::net_game_next(&p.hh.s.net_game);
        host_task(&mut p.host, &p.hh.s.net_game.clone());
        assert_eq!(host_ready(&p), 0, "the host's room: nobody ready for the new task");
        p.until("both joiners hear the match", |p| [p.join.status(&p.mj), p.more[0].0.status(&p.more[0].1)].iter().all(|s| s.host_settings.contains(&"task=match".to_string())));
        sync(&mut p, &mut rooms);
        for r in &rooms {
            let v = r.view();
            assert!(v.task == "Task: Full match" && !r.me_ready(), "{:?}", v.task);
            assert_eq!(v.error, "The host chose another task: Full match. Press Ready again when you are.");
        }
        p.run(200);
        assert_eq!(host_ready(&p), 0);
        for r in rooms.iter_mut() {
            r.toggle_ready();
        }
        sync(&mut p, &mut rooms);
        p.until("both ready for the match", |p| host_ready(p) == 2);
        assert_eq!(p.host_menu("match"), Some(false), "Start Game: the match for all");
        p.until("both joiners play", |p| p.join.screen() != JoinScreen::Waiting && p.more[0].0.screen() != JoinScreen::Waiting);
        for r in rooms.iter_mut() {
            r.started_by_host();
        }
        let dir = std::env::temp_dir().join(format!("vu_task_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = crate::ui::Ui::new(dir);
        ui.net = Some(NetStatus { role: Some(NetRole::Host), host_started: true, ..Default::default() });
        let mut sim = crate::sim::build_sim(1);
        std::mem::swap(&mut sim.m, &mut p.mh);
        {
            let mut c = crate::ui::Ctx { h: &mut p.hh, sim: &mut sim, cam: &mut p.cam };
            crate::ui::menu::choose(&mut ui, &mut c, "p_offence");
        }
        std::mem::swap(&mut sim.m, &mut p.mh);
        assert!(ui.net_back_to_room && ui.lobby.open && ui.lobby.waiting, "the host's room opens");
        assert_eq!(p.hh.s.net_game, "p_offence");
        assert!(ui.net_start.is_none(), "nothing starts until Start Game");
        host_task(&mut p.host, &p.hh.s.net_game.clone());
        p.host.back_to_room();
        p.until("both joiners' screens are the waiting room again", |p| p.join.screen() == JoinScreen::Waiting && p.more[0].0.screen() == JoinScreen::Waiting);
        for r in rooms.iter_mut() {
            r.back_to_room(None);
        }
        p.until("both hear the drill", |p| [p.join.status(&p.mj), p.more[0].0.status(&p.more[0].1)].iter().all(|s| s.host_settings.contains(&"task=p_offence".to_string())));
        sync(&mut p, &mut rooms);
        let seats: Vec<i8> = vec![p.join.status(&p.mj).my_seat, p.more[0].0.status(&p.more[0].1).my_seat];
        assert_eq!(seats, vec![1, 2], "each keeps its place");
        for r in &rooms {
            assert!(r.view().task == "Task: Offence drill" && !r.me_ready() && !r.started());
        }
        assert_eq!(host_ready(&p), 0);
        let mut hroom = room::new_room(&p.host.status(&p.mh));
        hroom.choose_task(room::task_of_key(&p.hh.s.net_game));
        assert_eq!(hroom.view().task, "Task: Offence drill");
        assert!(hroom.start().is_err(), "Start Game waits for both");
        for r in rooms.iter_mut() {
            r.toggle_ready();
        }
        sync(&mut p, &mut rooms);
        p.until("both ready for the drill", |p| host_ready(p) == 2);
        room::sync(&mut hroom, &p.host.status(&p.mh));
        assert!(hroom.start().is_ok());
        assert_eq!(p.host_menu("p_offence"), Some(false), "Start Game: the drill for all");
        p.until("both joiners play the drill", |p| p.join.screen() != JoinScreen::Waiting && p.more[0].0.screen() != JoinScreen::Waiting);
        p.join.stop();
        p.more[0].0.stop();
        p.host.stop();
    }

    #[test]
    fn a_stop_is_said_on_the_host_and_the_guest() {
        let (mut p, mut hb, mut jb_) = joined_pair();
        assert_eq!(p.host_menu("p_breakaway"), Some(false));
        p.mh.pr_wait_start = false;
        p.all_choosing("breakaway");
        let t = p.mh.offence;
        p.host_takes(t, None);
        p.joiner_takes(&mut jb_, t);
        p.host_start(&mut hb);
        p.mh.pr_wait_start = false;
        p.until("the guest's mirror names the practice", |p| p.mj.practice == "breakaway");
        for (result, want) in [("CAUGHT UP WITH: a chaser within 2 m at the catch. A chain of 1 (best 1)", "Too close: a chaser was within 2 m of the receiver"), ("STOPPED: #7 drops it", "Turnover: #7 drops it. Play stops")] {
            p.mh.pr_result = result.into();
            p.mh.set_phase(vu_sim::match_::Phase::GOAL);
            let (what, next) = p.mh.stop_shown().expect("the host's words");
            assert!(what.starts_with(want), "{what}");
            assert!(next.starts_with("Next: a new breakaway from the start"), "{next}");
            p.until(&format!("the guest shows: {want}"), |p| p.mj.stop_shown().is_some_and(|s| s.0 == what));
            assert_eq!(p.mj.stop_shown().unwrap().1, next, "the guest: what comes next");
            p.stepping = true;
            p.until("the reset on both", |p| p.mh.stop_what.starts_with("Reset") && p.mj.stop_shown().is_some_and(|s| s.0.starts_with("Reset")));
            p.stepping = false;
            assert_eq!(p.mj.stop_shown().unwrap().1, p.mh.stop_next);
        }
        p.join.stop();
        p.host.stop();
    }
}

#[cfg(test)]
mod hostjoin_tests {
    use super::*;
    use crate::input::{Dev, MenuEv};
    use crate::ui::{lobby, room, Ctx, Ui, KEY_ENTER};
    use iq_sgwplay::seats::{Plan, Seat};

    fn pads(h: &mut Human, names: &[&str]) {
        h.devices.clear();
        for (i, n) in names.iter().enumerate() {
            h.devices.push(Dev { id: i as i64, name: n.to_string(), raw: Default::default(), entity: None });
        }
    }

    fn new_match() -> Match {
        let c = crate::args::init(true);
        let mut m = Match::new(7, c.human_side());
        m.async_ai = false;
        crate::input::setup_match(&mut m);
        m
    }

    struct Pc {
        ui: Ui,
        h: Human,
        sim: crate::sim::Sim,
        cam: crate::camera::CameraRig,
    }

    fn pc(tag: &str, pad_names: &[&str]) -> Pc {
        let c = crate::args::init(true);
        let dir = std::env::temp_dir().join(format!("vu_hostjoin_{}_{tag}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = Ui::new(dir);
        ui.size = bevy::prelude::Vec2::new(1600.0, 900.0);
        ui.lobby.monitors = vec!["Monitor 1".into(), "Monitor 2".into()];
        let mut h = Human::new(c);
        h.persist = false;
        pads(&mut h, pad_names);
        Pc { ui, h, sim: crate::sim::build_sim(1), cam: crate::camera::CameraRig::default() }
    }

    impl Pc {
        fn input(&mut self, ev: MenuEv) {
            let mut c = Ctx { h: &mut self.h, sim: &mut self.sim, cam: &mut self.cam };
            lobby::input(&mut self.ui, &mut c, ev);
        }
        fn tick(&mut self) {
            let mut c = Ctx { h: &mut self.h, sim: &mut self.sim, cam: &mut self.cam };
            lobby::room_tick(&mut self.ui, &mut c);
        }
        fn view(&self) -> iq_lobby::RoomView {
            lobby::room_view(&self.ui)
        }
        fn click(&mut self, which: room::Button) {
            let l = room::layout(&self.view());
            let b = l.buttons.iter().find(|b| b.0 == which).unwrap_or_else(|| panic!("{which:?} in {:?}", l.buttons.iter().map(|b| b.0).collect::<Vec<_>>())).1;
            let k = self.ui.size / crate::canvas::ui_scale(self.ui.size).max(0.1);
            let w = room::to_window(k, b);
            self.input(MenuEv::Click { x: w.0 + 3.0, y: w.1 + 3.0, right: false });
        }
        fn names(&self) -> Vec<String> {
            self.view().rows.iter().map(|r| r.who.clone()).collect()
        }
    }

    fn enter() -> MenuEv {
        MenuEv::Key { code: KEY_ENTER, ctrl: false, shift: false, alt: false }
    }

    fn frame(host: &mut HostSession, mh: &mut Match, hpc: &mut Pc, guests: &mut [(&mut JoinSession, &mut Match, &mut Pc)]) {
        host.poll(mh);
        host.apply_remote(&mut hpc.h, mh);
        host_here(host, &hpc.ui.lobby.added);
        hpc.ui.net = Some(host.status(mh));
        hpc.tick();
        for (j, m, g) in guests.iter_mut() {
            join_controls_step(j, &mut g.h, None, &mut g.sim, &mut g.cam);
            let pad = g.h.net_collect(m);
            let _ = j.step(m, &pad);
            j.set_here(&g.ui.lobby.added);
            if let Some(r) = g.ui.lobby.room.as_ref().filter(|r| !r.is_host) {
                j.set_ready(r.me_ready());
            }
            g.ui.net = Some(j.status(m));
            g.tick();
        }
        host.after_tick(mh);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }

    #[test]
    fn host_adds_one_here_a_local_and_a_typed_guest_and_a_guest_pc_with_two_all_in_one_list() {
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
        let _home_lock = crate::ui::lobby::TEST_HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let home = unsafe { iq_common::test_support::scratch_home("vu_hostjoin") };
        let _ = std::fs::remove_file(home.join(".config/sgw/hosts.json"));
        let mut seats = vec![Seat::with(0, "here", "keyboard", 0)];
        seats[0].name = "Ann".into();
        seats[0].colour = "sky".into();
        seats.extend((1..6).map(|i| Seat::with(i, "net", "", 0)));
        let mut hp = Plan::new("ultimate", "host", seats);
        hp.name = "Ann".into();
        hp.password = "fish".into();
        let mut hcfg = NetConfig::from_plan(&hp).unwrap();
        hcfg.port = 0;
        assert_eq!(hcfg.open_seats, vec![1, 2, 3, 4, 5]);
        let mut mh = new_match();
        let mut host = HostSession::start(&hcfg, &mh, 7);
        assert!(host.error.is_none(), "{:?}", host.error);
        host.started = false;
        let port = host.port;
        let mut ann = pc("ann", &["Pad Bo"]);
        ann.h.apply_here_plan(&hp);
        ann.ui.plan = Some(hp.clone());
        {
            let mut c = Ctx { h: &mut ann.h, sim: &mut ann.sim, cam: &mut ann.cam };
            lobby::open_waiting(&mut ann.ui, &mut c);
        }
        frame(&mut host, &mut mh, &mut ann, &mut []);
        let v = ann.view();
        assert!(v.host && v.add_text == iq_lobby::addhere::LINK && !v.add_open, "the quiet link, collapsed: {v:?}");
        ann.click(room::Button::AddToggle);
        let v = ann.view();
        assert!(v.add_open && v.add_device.contains("Pad Bo") && v.add_screen == "Monitor 2", "{v:?}");
        ann.input(MenuEv::Text("Bo".into()));
        ann.input(enter());
        assert_eq!(ann.ui.lobby.added.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Bo"]);
        let plan = ann.ui.plan.clone().unwrap();
        let here: Vec<(&str, &str, i64)> = plan.seats.iter().filter(|s| s.kind == "here").map(|s| (s.name.as_str(), s.device.as_str(), s.screen)).collect();
        assert_eq!(here, [("Ann", "keyboard", 0), ("Bo", "pad0", 1)], "Bo is a seat of the host's plan here");
        assert!(!plan.share_screen && crate::padlayer::plan_windows(Some(&plan)) == Some(2), "a second view on monitor 2");
        assert!(ann.h.plan_several_here() && ann.h.kb_own_seat(), "the keyboard Ann's, the pad Bo's");
        ann.h.pick_sync();
        let hs: Vec<(&str, String, String)> = ann.h.pick.humans.iter().map(|x| (x.src, x.name.clone(), x.colour.clone())).collect();
        assert!(hs.iter().any(|h| h.0 == "keys" && h.1 == "Ann") && hs.iter().any(|h| h.0 == "pad1" && h.1 == "Bo"), "two players of the pick at Ann's PC: {hs:?}");
        assert!(!ann.view().add_open);
        let mut ccfg = NetConfig::basic(NetRole::Join, "Cy", &format!("127.0.0.1:{port}"));
        ccfg.password = "fish".into();
        ccfg.device = "keyboard".into();
        ccfg.colour = "green".into();
        let mut cyj = JoinSession::start(&ccfg);
        let mut mc = new_match();
        let mut cy = pc("cy", &[]);
        let typed = format!("127.0.0.1:{port}");
        let mut di = pc("di", &["Di Pad", "Ed Pad"]);
        di.h.s.keyboard = false;
        di.h.keyboard = false;
        {
            let mut c = Ctx { h: &mut di.h, sim: &mut di.sim, cam: &mut di.cam };
            lobby::open(&mut di.ui, &mut c, "");
        }
        {
            let m = di.ui.lobby.model.as_mut().unwrap();
            m.without_setup();
            assert_eq!(m.mode_key(), "join", "Join first");
            m.set_join_name("Di");
            m.set_join_colour(5);
            m.set_join_password("trout");
        }
        let k = di.ui.size / crate::canvas::ui_scale(di.ui.size).max(0.1);
        let kk = (k.x / 1600.0).min(k.y / 900.0);
        let ofs = (k - bevy::prelude::Vec2::new(1600.0, 900.0) * kk) * 0.5;
        di.input(MenuEv::Click { x: ofs.x + (350.0 + 300.0) * kk, y: ofs.y + 399.0 * kk, right: false });
        di.input(MenuEv::Text(typed.clone()));
        di.input(enter());
        di.input(enter());
        let dplan = di.ui.plan.clone().expect("the join plan");
        assert_eq!((dplan.mode.as_str(), dplan.address.as_str()), ("join", typed.as_str()));
        assert_eq!(di.ui.net_asks, vec![crate::ui::NetAsk::Join]);
        di.ui.net_asks.clear();
        assert_eq!(iq_sgwplay::hosts::load().first(), Some(&typed), "the typed address is kept for next time");
        let mut dcfg = NetConfig::from_plan(&dplan).unwrap();
        dcfg.device = "gilrs:0".into();
        assert_eq!((dcfg.password.as_str(), dcfg.colour.as_str()), ("trout", "orange"));
        let mut dij = JoinSession::start(&dcfg);
        let mut md = new_match();
        let t0 = Instant::now();
        loop {
            frame(&mut host, &mut mh, &mut ann, &mut [(&mut cyj, &mut mc, &mut cy), (&mut dij, &mut md, &mut di)]);
            if di.view().ask_password && cy.names().iter().any(|n| n == "Cy (you)") {
                break;
            }
            assert!(t0.elapsed().as_secs() < 20, "Cy seated, Di asked for the password: {:?} / {:?} {:?}", cy.names(), di.view(), dij.error);
        }
        assert_eq!(di.view().password_why, iq_sgwplay::joinauth::WRONG);
        assert_eq!(di.view().add_text, "", "no link while the password is asked");
        let mut retries = 0;
        let t0 = Instant::now();
        while dij.my_seat < 1 || dij.screen() != JoinScreen::Waiting {
            if di.view().ask_password {
                std::thread::sleep(std::time::Duration::from_millis(1100));
                di.input(MenuEv::Text("fish".into()));
                di.input(enter());
                let ask = di.ui.net_asks.pop();
                assert_eq!(ask, Some(crate::ui::NetAsk::Retry("fish".into())));
                dij.stop();
                let mut c = dij.cfg.clone();
                c.password = "fish".into();
                dij = JoinSession::start(&c);
                retries += 1;
                assert!(retries < 5);
            }
            frame(&mut host, &mut mh, &mut ann, &mut [(&mut cyj, &mut mc, &mut cy), (&mut dij, &mut md, &mut di)]);
            assert!(t0.elapsed().as_secs() < 20, "Di seated: {:?} {:?}", di.view(), dij.error);
        }
        let t0 = Instant::now();
        while di.view().add_text.is_empty() {
            frame(&mut host, &mut mh, &mut ann, &mut [(&mut cyj, &mut mc, &mut cy), (&mut dij, &mut md, &mut di)]);
            assert!(t0.elapsed().as_secs() < 10, "a guest's room has the link: {:?}", di.view());
        }
        di.click(room::Button::AddToggle);
        assert!(di.view().add_device.contains("Ed Pad"), "{:?}", di.view());
        di.input(MenuEv::Text("Ed".into()));
        di.click(room::Button::AddConfirm);
        assert_eq!(di.ui.lobby.added.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Ed"]);
        assert_eq!(di.h.plan_pads, vec![0, 1], "Di's pad first, Ed's second (the joined computer's second pad)");
        assert_eq!(di.h.pad2_device(), 1);
        let t0 = Instant::now();
        loop {
            frame(&mut host, &mut mh, &mut ann, &mut [(&mut cyj, &mut mc, &mut cy), (&mut dij, &mut md, &mut di)]);
            let n = ann.names();
            if n.iter().any(|w| w == "Ed") {
                assert_eq!(&n[..5], ["Ann (you, the host)", "Bo (on this PC)", "Cy", "Di", "Ed"]);
                assert_eq!(ann.view().rows.iter().filter(|r| r.state == iq_lobby::RowState::Free).count(), 1, "{n:?}");
                break;
            }
            assert!(t0.elapsed().as_secs() < 10, "everyone in the host's list: {n:?}");
        }
        let t0 = Instant::now();
        loop {
            frame(&mut host, &mut mh, &mut ann, &mut [(&mut cyj, &mut mc, &mut cy), (&mut dij, &mut md, &mut di)]);
            let (c, d) = (cy.names(), di.names());
            if c.iter().any(|w| w == "Ed") && d.iter().any(|w| w == "Bo") {
                assert_eq!(&c[..5], ["Ann (host)", "Bo", "Cy (you)", "Di", "Ed"]);
                assert_eq!(&d[..5], ["Ann (host)", "Bo", "Cy", "Di (you)", "Ed (on this PC)"]);
                assert_eq!(c.len(), 6, "the host's places, the open one too: {c:?}");
                break;
            }
            assert!(t0.elapsed().as_secs() < 10, "the guests' lists: {c:?} / {d:?}");
        }
        let colours: Vec<String> = host.here_seats.iter().map(|h| h.colour.clone()).chain(["sky".to_string(), "green".into(), "pink".into()]).collect();
        let mut uniq = colours.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(uniq.len(), colours.len(), "{colours:?}");
        dij.stop();
        let t0 = Instant::now();
        while host.here_seats.len() != 1 {
            frame(&mut host, &mut mh, &mut ann, &mut [(&mut cyj, &mut mc, &mut cy)]);
            assert!(t0.elapsed().as_secs() < 10, "Ed leaves with Di: {:?}", host.here_seats);
        }
        cyj.stop();
        host.stop();
    }

    #[test]
    fn a_host_that_does_not_answer_is_said_in_the_room() {
        std::env::set_var("SGW_TAILSCALE_STATUS", "none");
        let _home_lock = crate::ui::lobby::TEST_HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _ = unsafe { iq_common::test_support::scratch_home("vu_unreach") };
        iq_sgwplay::me::remember("Cy", "green");
        let port = std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let addr = format!("127.0.0.1:{port}");
        let mut j = JoinSession::start(&NetConfig::basic(NetRole::Join, "Cy", &addr));
        let mut m = new_match();
        let t0 = Instant::now();
        while j.phase != NetPhase::Failed {
            let _ = j.step(&mut m, &NetPadOut::default());
            std::thread::sleep(std::time::Duration::from_millis(5));
            assert!(t0.elapsed().as_secs() < 20, "nobody answers: {:?}", j.phase);
        }
        let words = format!("Could not reach {addr} on this computer: is the host game open and waiting?");
        assert_eq!(j.error.as_deref(), Some(words.as_str()));
        let mut cy = pc("unreach", &[]);
        cy.ui.net = Some(j.status(&m));
        cy.tick();
        assert!(cy.ui.lobby.open && cy.ui.lobby.waiting);
        let v = cy.view();
        assert_eq!(v.error, words, "{v:?}");
        assert!(v.add_text.is_empty());
        cy.h.s.net_address = addr.clone();
        cy.click(room::Button::Leave);
        assert!(cy.ui.lobby.open && !cy.ui.lobby.waiting, "the Join screen again");
        let mv = cy.ui.lobby.model.as_ref().unwrap().view();
        assert!(mv.join && mv.address == addr && mv.setup.back, "{:?}", mv.address);
        assert_eq!(cy.ui.net_asks.last(), Some(&crate::ui::NetAsk::Single));
        j.stop();
        let j = JoinSession::start(&NetConfig::basic(NetRole::Join, "Cy", "no-such-desk.invalid"));
        assert_eq!(j.phase, NetPhase::Failed);
        assert!(j.error.as_deref().is_some_and(|e| e.starts_with("Could not find a computer called no-such-desk.invalid")), "{:?}", j.error);
        assert!(unreachable_line(j.error.as_deref().unwrap()));
    }
}
