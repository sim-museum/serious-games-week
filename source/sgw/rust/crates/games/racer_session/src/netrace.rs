// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_net::{is_stale, Config, NetLink, RemotePose, AI_ID0, EXTRAP_MAX, KNOCK_TICK};
use racer_ai::{atan2, cos, sin, wrap_pi};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, Debug)]
pub struct Drawn { pub id: u8, pub x: f64, pub y: f64, pub z: f64, pub yaw: f64, pub v: f64, pub car: u8, pub pitch: f64, pub roll: f64,
    pub steer: f64 }

pub const GROUND_TRUST_M: f64 = 2.0;
const TILT_MAX: f64 = 0.35;

pub fn on_ground(ground: &mut dyn FnMut(f64, f64) -> f64, x: f64, z: f64, yaw: f64, sent_y: f64) -> (f64, f64, f64) {
    let g = ground(x, z);
    let near = |h: f64| h.is_finite() && (!sent_y.is_finite() || (h - sent_y).abs() <= GROUND_TRUST_M);
    if !near(g) { return (if sent_y.is_finite() { sent_y } else if g.is_finite() { g } else { 0.0 }, 0.0, 0.0); }
    let (fx, fz) = (cos(yaw), sin(yaw));
    let mut tilt = |ax: f64, az: f64, l: f64| { let (a, b) = (ground(x + ax * l, z + az * l), ground(x - ax * l, z - az * l));
        if (a - g).abs() <= GROUND_TRUST_M && (b - g).abs() <= GROUND_TRUST_M { (a - b).atan2(2.0 * l).clamp(-TILT_MAX, TILT_MAX) } else { 0.0 } };
    let pitch = tilt(fx, fz, 1.5);
    let roll = tilt(-fz, fx, 1.3);
    (g, pitch, roll)
}

#[derive(Clone, Debug)]
pub struct NetOpts {
    pub peer: Option<(String, u16)>,
    pub port: u16,
    pub name: String,
    pub password: String,
    pub build: String,
    pub hz: f64,
    pub seat_names: Vec<String>,
    pub car_type: u8,
    pub cfg: Option<Config>,
    pub settings: String,
    pub set_size: u8,
    pub book: Option<racer_net::settings::CarBook>,
    pub colour: String,
    pub palette: Vec<String>,
    pub watch: bool,
}

impl NetOpts {
    pub fn host(port: u16) -> NetOpts { NetOpts { peer: None, port, name: String::new(), password: String::new(), build: String::new(), hz: 20.0, seat_names: Vec::new(), car_type: 0, cfg: None, settings: String::new(), set_size: 0, book: None, colour: String::new(), palette: Vec::new(), watch: false } }
    pub fn join(host: &str, port: u16) -> NetOpts { NetOpts { peer: Some((host.to_string(), port)), ..NetOpts::host(port) } }
}

#[derive(Clone, Debug, Default)]
pub struct RTrack {
    pub s_prev: Option<f64>,
    pub v_prev: f64,
    pub prog: f64,
    pub laps: i64,
    pub lap_t: Vec<f64>,
    pub finish_t: Option<f64>,
    pub last_t: f64,
    pub last_rx: f64,
    pub dropped: bool,
}

pub struct NetRace {
    pub link: NetLink,
    pub opts: NetOpts,
    pub ishost: bool,
    pub(crate) last_send: f64,
    hist: HashMap<u8, Vec<[f64; 5]>>,
    pred_e: HashMap<u8, [f64; 4]>,
    pred_q: HashMap<u8, (RemotePose, f64)>,
    last_wall: f64,
    pub drawn: Vec<Drawn>,
    pub tracks: BTreeMap<u8, RTrack>,
    pub ai_tracks: BTreeMap<u8, RTrack>,
    pub s_pole: f64,
    pub hits: u64,
    pub dmin: f64,
    pub sent: u64,
    pub log: Vec<String>,
    pub placed_back: f64,
    pub held_since: Option<f64>,
    pub join_timeout: bool,
    pub round: u32,
    pub adopted: bool,
    pub started: bool,
    pub host_end_t: Option<f64>,
    pub idle_send: f64,
}

pub fn start_wait_s(first: bool) -> f64 {
    std::env::var("RACER_NET_START_WAIT").ok().and_then(|v| v.trim().parse::<f64>().ok()).unwrap_or(if first { 30.0 } else { 20.0 })
}
pub fn host_wait_text(ready: usize, want: usize) -> String { format!("Waiting for the other drivers ({ready} of {want} ready)...") }
pub const START_WAIT_TEXT: &str = "Waiting for the host to start the race...";
pub const HOST_PAUSED_TEXT: &str = "PAUSED by the host";
pub const HOST_RESTART_TEXT: &str = "The host restarts the race...";
pub const HOST_LEFT_TEXT: &str = "The host has ended the race";
pub const HOST_LEFT_CLOSE_S: f64 = 4.0;

impl Drop for NetRace {
    fn drop(&mut self) {
        if self.ishost && !self.link.peers.is_empty() {
            let mut s = self.link.state.clone();
            s.end = true;
            self.link.set_state(s);
            self.link.send_state_now(3);
        }
    }
}

pub const JOIN_WAIT_S: f64 = 30.0;
pub const WAIT_TEXT: &str = "Waiting for the host...";
pub const NO_HOST_TEXT: &str = "The host did not answer: check its address, port and password";

pub fn humans_of(seat_names: &[String]) -> usize { seat_names.len().clamp(2, 9) }

fn rp_x(q: &RemotePose, x: f64, z: f64, yaw: f64, v: f64) -> RemotePose { RemotePose { x, z, yaw, v, ..*q } }

impl NetRace {
    pub fn open(opts: NetOpts) -> Result<NetRace, String> {
        let mut cfg = opts.cfg.clone().unwrap_or_else(Config::from_env);
        if !opts.build.is_empty() { cfg.build = opts.build.clone(); }
        if !opts.password.is_empty() { cfg.password = opts.password.clone(); }
        if opts.peer.is_none() { cfg.host_token(); }
        let link = match &opts.peer {
            None => NetLink::open(opts.port, None, &cfg).map_err(|e| format!("net: cannot host on udp/{}: {e}", opts.port))?,
            Some((h, p)) => {
                let mut l = None;
                for k in 0..16u32 {
                    let port = (*p as u32 + 2 + k) as u16;
                    if let Ok(x) = NetLink::open(port, Some((h.as_str(), *p)), &cfg) { l = Some(x); break; }
                }
                l.ok_or_else(|| format!("net: no free listen port from {}", *p as u32 + 2))?
            }
        };
        let ishost = opts.peer.is_none();
        let mut link = link;
        link.car = opts.car_type;
        link.settings = opts.settings.clone();
        link.set_identity(&opts.name, &opts.colour, &opts.palette);
        if opts.watch && opts.peer.is_some() { link.watching = true; }
        if opts.peer.is_none() { link.book = opts.book.clone(); link.start_pump(); }
        if opts.peer.is_none() { link.max_id = humans_of(&opts.seat_names) as u8; }
        let t0 = link.now();
        let mut n = NetRace { link, opts, ishost, last_send: -1.0, hist: HashMap::new(), pred_e: HashMap::new(), pred_q: HashMap::new(), last_wall: t0, drawn: Vec::new(),
                              tracks: BTreeMap::new(), ai_tracks: BTreeMap::new(), s_pole: 0.0, hits: 0, dmin: f64::INFINITY, sent: 0, log: Vec::new(), placed_back: 0.0, held_since: None, join_timeout: false,
                              round: 0, adopted: false, started: false, host_end_t: None, idle_send: f64::NEG_INFINITY };
        let l = if n.ishost { format!("  net:     HOSTING on udp/{} as car 1", n.opts.port) } else { format!("  net:     JOINING {}:{}", n.opts.peer.as_ref().unwrap().0, n.opts.peer.as_ref().unwrap().1) };
        println!("{l}"); n.log.push(l);
        Ok(n)
    }

    pub fn reset_race(&mut self) {
        self.tracks.clear(); self.ai_tracks.clear(); self.hist.clear(); self.pred_e.clear(); self.pred_q.clear(); self.drawn.clear();
        self.placed_back = 0.0; self.held_since = None; self.started = false; self.last_send = -1.0;
    }

    pub fn humans(&self) -> usize { humans_of(&self.opts.seat_names) }

    pub fn my_id(&self) -> u8 { if self.ishost { 1 } else { self.link.myid_or(2) } }

    pub fn name_of(&self, id: u8) -> String {
        if id >= AI_ID0 { return format!("AI {}", id - AI_ID0 + 1); }
        let me = self.my_id();
        if let Some((n, _)) = self.link.person(id).filter(|p| !p.0.trim().is_empty()) { return n.clone(); }
        if id == me && !self.opts.name.is_empty() { return self.opts.name.clone(); }
        self.opts.seat_names.get(id as usize - 1).filter(|n| !n.is_empty()).cloned().unwrap_or_else(|| format!("Driver {id}"))
    }

    pub fn colour_of(&self, id: u8) -> Option<String> {
        if id >= AI_ID0 { return None; }
        if let Some((_, c)) = self.link.person(id).filter(|p| !p.1.is_empty()) { return Some(c.clone()); }
        (id == self.my_id() && !self.opts.colour.is_empty()).then(|| self.opts.colour.clone())
    }

    pub fn poll(&mut self) { self.link.poll(256); }

    pub fn send_due(&mut self, t: f64) -> bool {
        let hz = self.opts.hz;
        if t - self.last_send >= 1.0 / hz - 1e-6 {
            self.last_send = if t - self.last_send < 2.0 / hz { self.last_send + 1.0 / hz } else { t };
            true
        } else { false }
    }

    pub fn send_own(&mut self, t: f64, car: [f64; 6]) {
        let id = self.my_id();
        self.link.send_pose(id, (t * 1000.0).round() as u32, car, self.opts.car_type);
        self.sent += 1;
    }

    pub fn send_ai(&mut self, t: f64, k: usize, pose: [f64; 6], car: u8) {
        self.link.send_pose(AI_ID0 + k as u8, (t * 1000.0).round() as u32, pose, car);
    }

    fn hist_push(&mut self, id: u8, q: &RemotePose) {
        let h = self.hist.entry(id).or_default();
        if h.last().map_or(true, |e| e[0] != q.tick as f64) {
            h.push([q.tick as f64, q.yaw, q.v, q.x, q.z]);
            if h.len() > 4 { h.remove(0); }
        }
    }
    fn rates(&self, id: u8, q: &RemotePose) -> (f64, f64) {
        let Some(h) = self.hist.get(&id) else { return (0.0, 0.0) };
        let Some(k) = h.iter().rposition(|e| e[0] == q.tick as f64) else { return (0.0, 0.0) };
        if k == 0 { return (0.0, 0.0); }
        let dt = (h[k][0] - h[k - 1][0]) / 1000.0;
        if !(0.0 < dt && dt < 0.5) { return (0.0, 0.0); }
        ((wrap_pi(h[k][1] - h[k - 1][1]) / dt).clamp(-2.0, 2.0), ((h[k][2] - h[k - 1][2]) / dt).clamp(-15.0, 15.0))
    }
    fn course(&self, id: u8, q: &RemotePose) -> Option<(f64, f64)> {
        let h = self.hist.get(&id)?;
        let k = h.iter().rposition(|e| e[0] == q.tick as f64)?;
        if k < 2 { return None; }
        let d1 = (h[k - 1][0] - h[k - 2][0]) / 1000.0; let d2 = (h[k][0] - h[k - 1][0]) / 1000.0;
        if !(0.0 < d1 && d1 < 0.5 && 0.0 < d2 && d2 < 0.5) { return None; }
        let c1 = atan2(h[k - 1][4] - h[k - 2][4], h[k - 1][3] - h[k - 2][3]); let c2 = atan2(h[k][4] - h[k - 1][4], h[k][3] - h[k - 1][3]);
        if (h[k][4] - h[k - 1][4]).hypot(h[k][3] - h[k - 1][3]) < 0.3 { return None; }
        let w = (wrap_pi(c2 - c1) / ((d1 + d2) / 2.0)).clamp(-2.0, 2.0);
        Some((c2 + w * d2 / 2.0, w))
    }
    fn turn_predict(&self, q: &RemotePose, age: f64, id: u8, cap: f64) -> RemotePose {
        let age = age.clamp(0.0, cap);
        let (mut x, mut z, mut psi, mut v) = (q.x, q.z, q.yaw, q.v);
        let a = 0.0; let h = age / 4.0;
        let mut w = self.rates(id, q).0;
        match self.course(id, q) { Some((c, om)) => { psi = c; w = om; } None => { w = 0.0; } }
        let psi0 = psi;
        for _ in 0..4 {
            let vm = (v + 0.5 * a * h).max(0.0); let pm = psi + 0.5 * w * h;
            x += vm * cos(pm) * h; z += vm * sin(pm) * h;
            v = (v + a * h).max(0.0); psi += w * h;
        }
        rp_x(q, x, z, q.yaw + (psi - psi0), v)
    }
    fn render_pose(&mut self, id: u8, q: &RemotePose, now: f64, dt: f64) -> RemotePose {
        let arr = self.link.rxtime.get(&id).copied().unwrap_or(now);
        self.hist_push(id, q);
        let t = self.turn_predict(q, now - arr, id, EXTRAP_MAX);
        let mut e = self.pred_e.get(&id).copied().unwrap_or([0.0; 4]);
        if let Some((old, oarr)) = self.pred_q.get(&id).copied() {
            if old.tick != q.tick {
                let tb = self.turn_predict(&old, now - oarr, id, EXTRAP_MAX);
                e = [e[0] + tb.x - t.x, e[1] + tb.z - t.z, e[2], e[3]];
                if e[0].hypot(e[1]) > 5.0 { e = [0.0; 4]; }
            }
        }
        self.pred_q.insert(id, (*q, arr));
        let w = 8.0;
        let ax = -w * w * e[0] - 2.0 * w * e[2]; let az = -w * w * e[1] - 2.0 * w * e[3];
        let vx = e[2] + ax * dt; let vz = e[3] + az * dt;
        e = [e[0] + vx * dt, e[1] + vz * dt, vx, vz];
        self.pred_e.insert(id, e);
        RemotePose { x: t.x + e[0], z: t.z + e[1], ..t }
    }

    pub fn receive(&mut self, ground: &mut dyn FnMut(f64, f64) -> f64, project: &dyn Fn(f64, f64, Option<f64>) -> (f64, f64), total: f64, laps_r: i64) {
        self.poll();
        let now = self.link.now();
        let dt = (now - self.last_wall).clamp(0.0, 0.1); self.last_wall = now;
        self.drawn.clear();
        let ids: Vec<u8> = self.link.remote.keys().copied().collect();
        for id in ids {
            let q = self.link.remote[&id];
            let age = now - self.link.rxtime.get(&id).copied().unwrap_or(now);
            if q.tick == KNOCK_TICK { continue; }
            self.track(id, &q, project, total, laps_r, now);
            if is_stale(age) { continue; }
            let r = self.render_pose(id, &q, now, dt);
            let (y, pitch, roll) = on_ground(ground, r.x, r.z, r.yaw, q.y);
            self.drawn.push(Drawn { id, x: r.x, y, z: r.z, yaw: r.yaw, v: r.v, car: q.car, pitch, roll, steer: q.steer });
        }
        for (id, t) in self.tracks.iter_mut() {
            let age = now - self.link.rxtime.get(id).copied().unwrap_or(now);
            t.dropped = t.finish_t.is_none() && is_stale(age) && t.last_rx > 0.0;
        }
    }

    fn track(&mut self, id: u8, q: &RemotePose, project: &dyn Fn(f64, f64, Option<f64>) -> (f64, f64), total: f64, laps_r: i64, now: f64) {
        let slot = self.s_pole - 9.0 * (id.saturating_sub(1)) as f64;
        let human = id < AI_ID0;
        let t = if human { self.tracks.entry(id).or_default() } else { self.ai_tracks.entry(id).or_default() };
        let tk = q.tick as f64 / 1000.0;
        if t.last_rx > 0.0 && tk + 1.0 < t.last_t { *t = RTrack::default(); }
        if t.last_rx > 0.0 && tk <= t.last_t && t.last_t > 0.0 { return; }
        let (s, _lat) = project(q.x, q.z, t.s_prev);
        match t.s_prev {
            None => { t.prog = if human { let mut d = s - slot; if d < -total / 2.0 { d += total; } if d > total / 2.0 { d -= total; } d } else { s }; }
            Some(p) => {
                let dt = (tk - t.last_t).max(0.05);
                let ds = racer_race::session::prog_delta(s, p, total, false);
                let reach = (q.v.max(t.v_prev) + 6.0) * dt + 1.5;
                if ds.abs() <= reach { t.prog += ds; }
            }
        }
        t.s_prev = Some(s); t.v_prev = q.v;
        t.last_t = tk; t.last_rx = now;
        while t.laps < (t.prog / total).floor() as i64 {
            t.laps += 1; t.lap_t.push(tk);
            if human && t.laps >= laps_r && t.finish_t.is_none() { t.finish_t = Some(tk); }
        }
    }

    pub fn all_done(&self) -> bool { !self.tracks.is_empty() && self.tracks.values().all(|t| t.finish_t.is_some() || t.dropped) }

    pub fn progress(&self, total: f64) -> Vec<(u8, f64)> { self.tracks.iter().map(|(id, t)| (*id, t.prog / total)).collect() }

    pub fn result_block(&self, green_t: f64, mine: (i64, Option<f64>, f64, bool)) -> String {
        let green_t = if green_t.is_finite() { green_t } else { 0.0 };
        struct Row { name: String, laps: i64, total: Option<f64>, prog: f64, dnf: bool }
        let mut rows = vec![Row { name: self.name_of(self.my_id()), laps: mine.0, total: mine.1.map(|t| t - green_t), prog: mine.2, dnf: mine.3 }];
        for (id, t) in &self.tracks {
            rows.push(Row { name: self.name_of(*id), laps: t.laps, total: t.finish_t.map(|f| f - green_t), prog: t.prog / 1.0, dnf: t.dropped });
        }
        rows.sort_by(|a, b| match (a.total, b.total) {
            (Some(x), Some(y)) => x.total_cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => b.prog.total_cmp(&a.prog),
        });
        let mut o = format!("net_drivers\t{}\n", rows.len());
        for (i, r) in rows.iter().enumerate() {
            let st = if r.total.is_some() { "finished" } else if r.dnf { "dropped" } else { "racing" };
            o += &format!("net_P{}\t{}\t{}\t{}\t{}\n", i + 1, r.name, r.laps, r.total.map_or("-".to_string(), |t| format!("{t:.2}")), st);
        }
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seat_names_and_ids() {
        let mut o = NetOpts::host(0); o.seat_names = vec!["Ann".into(), "".into()]; o.name = "Ann".into();
        let n = NetRace::open(o).unwrap();
        assert_eq!(n.my_id(), 1);
        assert_eq!(n.name_of(1), "Ann");
        assert_eq!(n.name_of(2), "Driver 2");
        assert_eq!(n.name_of(11), "AI 2");
    }

    #[test]
    fn a_remote_car_stands_on_this_machines_ground_but_never_on_a_bridge_above_it() {
        let mut slope = |x: f64, _z: f64| 0.1 * x;
        let (y, pitch, roll) = on_ground(&mut slope, 10.0, 0.0, 0.0, 1.2);
        assert!((y - 1.0).abs() < 1e-9 && (pitch - 0.1f64.atan()).abs() < 1e-6 && roll.abs() < 1e-9, "{y} {pitch} {roll}");
        let mut deck = |_x: f64, _z: f64| 106.0;
        assert_eq!(on_ground(&mut deck, 0.0, 0.0, 0.0, 100.0), (100.0, 0.0, 0.0));
        let mut none = |_x: f64, _z: f64| f64::NAN;
        assert_eq!(on_ground(&mut none, 0.0, 0.0, 0.0, 3.5), (3.5, 0.0, 0.0));
    }

    #[test]
    fn send_clock_keeps_the_schedule() {
        let mut n = NetRace::open(NetOpts::host(0)).unwrap();
        let mut sent = 0;
        for k in 0..600 { if n.send_due(k as f64 / 60.0) { sent += 1; } }
        assert_eq!(sent, 200);
    }

    fn free_port() -> u16 { std::net::UdpSocket::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port() }

    #[test]
    fn a_host_and_a_joiner_see_each_other_over_loopback() {
        let port = free_port();
        let mut o = NetOpts::host(port); o.name = "Ann".into(); o.seat_names = vec!["Ann".into(), "Bo".into()];
        let mut host = NetRace::open(o).unwrap();
        let mut o = NetOpts::join("127.0.0.1", port); o.name = "Bo".into(); o.seat_names = vec!["Ann".into(), "Bo".into()]; o.car_type = 3;
        let mut join = NetRace::open(o).unwrap();
        let mut got = false;
        for k in 0..200 {
            join.send_own(k as f64 * 0.05, [10.0 + k as f64, 0.0, 5.0, 0.5, 20.0, 0.1]);
            host.send_own(k as f64 * 0.05, [100.0, 0.0, -7.0, 1.0, 30.0, 0.0]);
            host.receive(&mut |_, _| 0.0, &|x, _, _| (x, 0.0), 1000.0, 2);
            join.receive(&mut |_, _| 0.0, &|x, _, _| (x, 0.0), 1000.0, 2);
            if join.my_id() == 2 && host.drawn.iter().any(|d| d.id == 2) && join.drawn.iter().any(|d| d.id == 1) { got = true; break; }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(got, "host drawn {:?}, joiner id {} drawn {:?}", host.drawn, join.my_id(), join.drawn);
        let d = host.drawn.iter().find(|d| d.id == 2).unwrap();
        assert_eq!(d.car, 3);
        assert!((d.z - 5.0).abs() < 3.0 && d.x >= 10.0, "{d:?}");
        let h = join.drawn.iter().find(|d| d.id == 1).unwrap();
        assert!((h.x - 100.0).abs() < 12.0 && (h.z + 7.0).abs() < 12.0, "{h:?}");
        assert_eq!(host.name_of(2), "Bo");
        assert_eq!(join.name_of(1), "Ann");
    }

    #[test]
    fn laps_come_from_the_poses_and_the_order_is_the_senders_clock() {
        let mut n = NetRace::open(NetOpts::host(0)).unwrap();
        n.opts.seat_names = vec!["Ann".into(), "Bo".into(), "Cy".into()];
        n.opts.name = "Ann".into();
        n.s_pole = 0.0;
        let line = |x: f64, _z: f64, _h: Option<f64>| (x.rem_euclid(1000.0), 0.0);
        for (id, v) in [(2u8, 50.0), (3u8, 40.0)] {
            for k in 0..=500 {
                let tick = (k as f64 * 100.0) as u32 + 1;
                let q = RemotePose { tick, x: v * (k as f64 * 0.1) - 9.0 * (id as f64 - 1.0), y: 0.0, z: 0.0, yaw: 0.0, v, steer: 0.0, car: 0 };
                n.track(id, &q, &line, 1000.0, 2, 0.0);
            }
        }
        assert_eq!(n.tracks[&2].laps, 2);
        assert!((n.tracks[&2].finish_t.unwrap() - 40.0).abs() < 0.11);
        assert_eq!(n.tracks[&3].laps, 2);
        assert!((n.tracks[&3].finish_t.unwrap() - 50.0).abs() < 0.11);
        let r = n.result_block(0.0, (2, Some(45.0), 2.0, false));
        let names: Vec<&str> = r.lines().filter(|l| l.starts_with("net_P")).map(|l| l.split('\t').nth(1).unwrap()).collect();
        assert_eq!(names, ["Bo", "Ann", "Cy"]);
        assert!(r.starts_with("net_drivers\t3\n"));
    }
}
