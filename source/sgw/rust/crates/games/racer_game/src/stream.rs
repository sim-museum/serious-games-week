// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use racer_session::Session;
use racer_sim::world::Input;
use racer_telem::stream as wire;
use std::collections::HashMap;
use std::io::Write;
use std::net::{SocketAddr, UdpSocket};

pub struct Streamer {
    sock: UdpSocket,
    dest: SocketAddr,
    dt: f64,
    next: f64,
    schema_t: f64,
    seq: u64,
    idx: HashMap<String, usize>,
    buf: Vec<f32>,
    track: String,
    car: String,
    setup: String,
    log: Option<std::fs::File>,
    cmd: Option<UdpSocket>,
    map: Vec<u8>,
    pub cmds: Vec<String>,
    pub samples: u64,
    pub errors: u64,
}

fn envs(k: &str) -> Option<String> { std::env::var(k).ok().filter(|v| !v.is_empty()) }

impl Streamer {
    pub fn from_env(track: &str, car: &str) -> Option<Streamer> {
        if envs("JM_TELEMETRY").map_or(true, |v| v == "0") { return None; }
        let port = envs("JM_TELEMETRY_PORT").and_then(|v| v.parse::<u32>().ok()).unwrap_or(49650).clamp(1024, 65535) as u16;
        let hz = envs("JM_TELEMETRY_HZ").and_then(|v| v.parse::<f64>().ok()).unwrap_or(25.0).clamp(1.0, 120.0);
        let sock = UdpSocket::bind(("127.0.0.1", 0)).ok()?;
        let names = wire::names();
        let idx = names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect();
        let log = envs("JM_TELEMETRY_LOG").and_then(|p| std::fs::File::create(p).ok());
        let setup = envs("JM_CARSETUP").map(|p| p.rsplit('/').next().unwrap_or("").to_string()).unwrap_or_default();
        let cport = wire::cmd_port(port, envs("JM_TELEMETRY_CMD_PORT").as_deref());
        let cmd = match UdpSocket::bind(("127.0.0.1", cport)) {
            Ok(c) if c.set_nonblocking(true).is_ok() => Some(c),
            Ok(_) => None,
            Err(e) => { eprintln!("racer: telemetry: cannot listen for commands on {cport}: {e}"); None }
        };
        eprintln!("racer: telemetry stream on: 127.0.0.1:{port} at {hz:.0} Hz, {} fields; commands on {cport}; trainer: 1 start point (not in this game)", names.len());
        Some(Streamer { sock, dest: SocketAddr::from(([127, 0, 0, 1], port)), dt: 1.0 / hz, next: 0.0, schema_t: -1e9, seq: 0, idx, buf: vec![f32::NAN; names.len()], track: track.into(), car: car.to_lowercase(), setup, log, cmd, map: vec![], cmds: vec![], samples: 0, errors: 0 })
    }

    fn send(&mut self, b: &[u8]) { if self.sock.send_to(b, self.dest).is_err() { self.errors += 1; } }

    fn put(&mut self, k: &str, x: f64) { if let Some(i) = self.idx.get(k) { self.buf[*i] = if x.is_finite() { x as f32 } else { f32::NAN }; } }

    fn trainer_send(&mut self) {
        let p = wire::trainer_packet(false, 0, &[("Pit lane".to_string(), 0.0, String::new())]);
        self.send(&p);
    }

    fn poll_commands(&mut self) {
        let Some(sock) = self.cmd.as_ref() else { return };
        let mut buf = [0u8; 512];
        let mut got = vec![];
        while let Ok(n) = sock.recv(&mut buf) {
            if n > 4 && n <= 256 && &buf[..4] == b"JRMC" { got.push(String::from_utf8_lossy(&buf[4..n]).to_string()); }
        }
        for t in got {
            eprintln!("racer: telemetry: command from the window: {t} (refused: start points are not in this game)");
            self.cmds.push(t);
            self.trainer_send();
        }
    }

    pub fn key(&mut self, name: &str) { let p = wire::key_packet(name); self.send(&p); }

    pub fn step(&mut self, s: &Session, inp: &Input) {
        let c = &s.world.you; let t = c.t;
        self.poll_commands();
        if t < self.next - 1.0 { self.next = t; }
        if t < self.next { return; }
        let nx = self.next + self.dt; self.next = if nx <= t { t + self.dt } else { nx };
        if t - self.schema_t >= 2.0 { self.schema_t = t; let p = wire::schema_packet(&self.track, &self.car, &self.setup); self.send(&p); self.trainer_send(); if self.map.is_empty() { self.map = map_of(s); } if !self.map.is_empty() { let m = self.map.clone(); self.send(&m); } }
        self.buf.iter_mut().for_each(|v| *v = f32::NAN);
        self.seq += 1;
        let (tu, tv, r, wf, wrl, wrr) = s.player.telemetry();
        let _ = (tu, tv);
        let laplen = s.race.cfg.cl_total;
        let laptime = t - s.race.lap_t0;
        let pos = |x: f64| if x > 0.0 { x } else { f64::NAN };
        let vals: Vec<(&str, f64)> = vec![
            ("t", t), ("seq", self.seq as f64), ("phase", if s.race.phase == "race" { 1.0 } else { 0.0 }), ("speed", c.v), ("rpm", c.rpm), ("gear", c.gear as f64),
            ("throttle", inp.throttle), ("brake", inp.brake), ("clutch", inp.clutch), ("steer", inp.steer), ("laps", c.laps as f64),
            ("lapdist", c.lapdist), ("laplen", laplen), ("laptime", laptime), ("lastlap", pos(s.race.last_lap)), ("bestlap", pos(s.race.best_lap)),
            ("ax", c.vacc), ("ay", c.v * r), ("ontrack", if c.ontrack { 1.0 } else { 0.0 }), ("ngears", s.ngears() as f64),
            ("wrecked", if s.wreck.active { 1.0 } else { 0.0 }), ("x", c.x), ("z", c.z), ("session", if s.race.phase == "race" { 2.0 } else { 0.0 }),
            ("FL_spd", wf * 0.30), ("FR_spd", wf * 0.30), ("RL_spd", wrl), ("RR_spd", wrr),
        ];
        for (k, x) in vals { self.put(k, x); }
        let drums = s.x55.as_ref().and_then(|x| x.drums());
        self.put("braket", drums.unwrap_or(f64::NAN));
        self.put("brakefade", drums.map_or(1.0, |t| { let f = racer_session::x55::X55::fade_factor(t); f * f }));
        self.put("carset", if s.x55.is_some() { 55.0 } else { 67.0 });
        for (i, w) in ["FL", "FR", "RL", "RR"].iter().enumerate() {
            for (z, (a, b)) in [("si", "ci"), ("sm", "cm"), ("so", "co")].iter().enumerate() {
                self.put(&format!("{w}_{a}"), s.tt.surf[i][z]); self.put(&format!("{w}_{b}"), s.tt.carc[i][z]);
            }
        }
        if let Some((kap, alp)) = s.wheel_slips(0) {
            for (i, w) in ["FL", "FR", "RL", "RR"].iter().enumerate() { self.put(&format!("{w}_kap"), kap[i]); self.put(&format!("{w}_alp"), alp[i]); }
        }
        let p = wire::data_packet(&self.buf);
        self.send(&p);
        self.samples += 1;
        if let Some(f) = self.log.as_mut() { let line: Vec<String> = self.buf.iter().map(|v| format!("{:08x}", v.to_bits())).collect(); let _ = writeln!(f, "{}", line.join(",")); }
    }

    pub fn end(&mut self) {
        self.send(wire::END_PACKET);
        eprintln!("racer: telemetry: {} samples sent, {} send errors", self.samples, self.errors);
    }
}

fn map_of(s: &Session) -> Vec<u8> {
    if s.pad.is_some() { return vec![]; }
    let l = &s.cline;
    let n = l.x.len().min(l.z.len());
    if n < 3 || !(l.total > 0.0) { return vec![]; }
    let st = ((n as f64 * 20.0 / l.total).round() as usize).max(1);
    let xz: Vec<(f64, f64)> = (0..n).step_by(st).map(|i| (l.x[i], l.z[i])).collect();
    wire::map_packet(l.total, &[], &xz)
}
