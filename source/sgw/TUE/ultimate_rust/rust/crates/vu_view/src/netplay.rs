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

