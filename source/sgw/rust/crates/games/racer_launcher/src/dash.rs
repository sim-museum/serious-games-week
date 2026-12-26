// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::{HashMap, VecDeque};
use std::net::{SocketAddr, UdpSocket};

use racer_telem::stream::{self as wire, Packet};

use crate::dashlog::TelemetryLog;
use crate::dashmodel::{DashModel, LEFT_MODULES, REC_MODES, TECH_MODULES, DASH_PAGES};

pub const TRAINER_MODULE: usize = 2;

pub const HISTORY: usize = 750;

pub struct Dash {
    sock: UdpSocket,
    pub port: u16,
    pub names: Vec<String>,
    idx: HashMap<String, usize>,
    pub track: String,
    pub car: String,
    pub setup: String,
    pub last: Vec<f32>,
    pub history: VecDeque<Vec<f32>>,
    pub frames: u64,
    pub ended: bool,
    pub starts: u64,
    pub ends: u64,
    pub keep: Option<Vec<Vec<f32>>>,
    pub model: DashModel,
    pub last_rx: Option<std::time::Instant>,
    pub log: TelemetryLog,
    pub cmd_dest: SocketAddr,
    pub sent: Vec<Vec<u8>>,
    pub keys: Vec<String>,
    pub note: Option<(String, std::time::Instant)>,
}

impl Dash {
    pub fn listen(port: u16) -> Result<Dash, String> {
        let sock = UdpSocket::bind(("127.0.0.1", port)).map_err(|e| format!("port {port}: {e}"))?;
        sock.set_nonblocking(true).map_err(|e| e.to_string())?;
        let port = sock.local_addr().map_err(|e| e.to_string())?.port();
        Ok(Dash { sock, port, names: vec![], idx: HashMap::new(), track: String::new(), car: String::new(), setup: String::new(), last: vec![], history: VecDeque::new(), frames: 0, ended: false, starts: 0, ends: 0, keep: None, model: DashModel::new(), last_rx: None,
            log: TelemetryLog::new(&crate::paths::sim_racing_dir_proc()), cmd_dest: SocketAddr::from(([127, 0, 0, 1], wire::cmd_port(port, std::env::var("JM_TELEMETRY_CMD_PORT").ok().as_deref()))),
            sent: vec![], keys: vec![], note: None })
    }

    pub fn clear(&mut self) {
        let mut buf = vec![0u8; 65536];
        while self.sock.recv(&mut buf).is_ok() {}
        let m = &self.model;
        let keep = (m.avg_mode, m.rec_mode, m.dash_page, m.left, m.tech, m.logging);
        self.model = DashModel::new();
        let m = &mut self.model;
        (m.avg_mode, m.rec_mode, m.dash_page, m.left, m.tech, m.logging) = keep;
        self.names.clear();
        self.idx.clear();
        self.track.clear();
        self.car.clear();
        self.setup.clear();
        self.last.clear();
        self.history.clear();
        self.frames = 0;
        self.ended = false;
        self.last_rx = None;
        self.keys.clear();
        self.note = None;
    }

    pub fn poll(&mut self) -> usize {
        let mut buf = vec![0u8; 65536];
        let mut got = 0;
        while let Ok(n) = self.sock.recv(&mut buf) {
            match wire::parse(&buf[..n]) {
                Some(Packet::Schema { track, car, setup, names }) => {
                    if names != self.names {
                        self.idx = names.iter().enumerate().map(|(i, n)| (n.clone(), i)).collect();
                        self.names = names;
                    }
                    self.model.feed_schema(&track, &car, &setup, &self.names);
                    self.track = track;
                    self.car = car;
                    self.setup = setup;
                    self.ended = false;
                    self.starts += 1;
                }
                Some(Packet::Data(v)) if v.len() == self.names.len() && !v.is_empty() => {
                    self.frames += 1;
                    got += 1;
                    if let Some(k) = self.keep.as_mut() {
                        k.push(v.clone());
                    }
                    self.history.push_back(v.clone());
                    while self.history.len() > HISTORY {
                        self.history.pop_front();
                    }
                    self.model.feed_data(&v);
                    if self.model.logging {
                        if !self.log.active() {
                            self.start_log();
                        }
                        self.log.sample(&self.model);
                    }
                    self.last_rx = Some(std::time::Instant::now());
                    self.last = v;
                }
                Some(Packet::End) => {
                    self.ended = true;
                    self.ends += 1;
                    self.model.ended = true;
                    self.stop_log();
                }
                Some(Packet::Trainer(t)) => self.model.feed_trainer(&t),
                Some(Packet::Map(b)) => self.model.feed_map(&b),
                Some(Packet::Key(k)) => {
                    self.model.keys_rx += 1;
                    self.keys.push(k);
                }
                _ => {}
            }
        }
        got
    }

    pub fn get(&self, name: &str) -> Option<f32> {
        self.idx.get(name).and_then(|i| self.last.get(*i)).copied().filter(|v| v.is_finite())
    }
    pub fn series(&self, name: &str) -> Vec<f32> {
        match self.idx.get(name) {
            Some(i) => self.history.iter().map(|r| r[*i]).collect(),
            None => vec![],
        }
    }

    fn say(&mut self, s: String) {
        self.note = Some((s, std::time::Instant::now()));
    }

    fn start_log(&mut self) {
        match self.log.start(&self.model) {
            Ok(()) => {
                let n = self.log.path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                self.say(format!("logging to {n}"));
            }
            Err(e) => {
                self.model.logging = false;
                self.say(format!("Telemetry CSV File: {e}"));
            }
        }
    }

    pub fn stop_log(&mut self) {
        if let Some(p) = self.log.stop(&self.model) {
            let n = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            self.say(format!("log saved: {n}"));
        }
    }

    pub fn set_logging(&mut self, on: bool) {
        if on && !self.model.names.is_empty() {
            self.model.logging = true;
            if !self.log.active() {
                self.start_log();
            }
        } else if on {
            self.model.logging = true;
        } else {
            self.stop_log();
            self.model.logging = false;
        }
    }

    pub fn send_cmd(&mut self, text: &str) {
        let b = wire::cmd_packet(text);
        let _ = self.sock.send_to(&b, self.cmd_dest);
        self.sent.push(b);
    }

    pub fn trainer_go(&mut self, k: usize) {
        let Some(tr) = self.model.trainer.as_mut() else { return };
        if k < 1 || k > tr.pts.len() { return }
        tr.armed = k as i64;
        let note = if tr.allowed { format!("trainer: {}{}", tr.pts[k - 1].0, if k > 1 { "" } else { " (off)" }) } else { "trainer: practice sessions only".to_string() };
        self.send_cmd(&format!("v1|go|{k}"));
        self.say(note);
    }

    pub fn trainer_next(&mut self) {
        if let Some(k) = self.model.trainer_next() {
            self.model.left = TRAINER_MODULE;
            self.trainer_go(k as usize);
        }
    }

    pub fn trainer_again(&mut self) {
        if self.model.trainer.as_ref().is_some_and(|t| t.armed >= 2) {
            self.send_cmd("v1|again");
        }
    }

    pub fn key(&mut self, k: &str) -> bool {
        let m = &mut self.model;
        match k {
            "left" => m.left = (m.left + 1) % LEFT_MODULES.len(),
            "tech" => m.tech = (m.tech + 1) % TECH_MODULES.len(),
            "avg" => m.avg_mode = !m.avg_mode,
            "mode" => m.rec_mode = (m.rec_mode + 1) % REC_MODES.len(),
            "page" => m.dash_page = (m.dash_page + 1) % DASH_PAGES.len(),
            "reset" => m.reset_session(),
            "log" => {
                let on = !self.model.logging;
                self.set_logging(on);
            }
            "next" => self.trainer_next(),
            "again" => self.trainer_again(),
            _ => return false,
        }
        true
    }

    pub fn take_game_keys(&mut self) -> bool {
        let keys = std::mem::take(&mut self.keys);
        let mut any = false;
        for k in keys {
            let name = match k.as_str() {
                "shifttab" => "left",
                "ctrltab" => "tech",
                "ctrln" => "next",
                "ctrla" => "avg",
                "ctrll" => "log",
                _ => continue,
            };
            any |= self.key(name);
        }
        any
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cleared_dash_shows_nothing_of_the_last_drive_and_keeps_the_display_choices() {
        let mut d = Dash::listen(0).unwrap();
        let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
        let names = wire::names();
        let port = d.port;
        let send = |p: &[u8]| { tx.send_to(p, ("127.0.0.1", port)).unwrap(); };
        send(&wire::schema_packet("monza", "lotus", "x.setup"));
        for k in 0..20 {
            let mut v = vec![0.0f32; names.len()];
            v[names.iter().position(|a| a == "speed").unwrap()] = 40.0 + k as f32;
            send(&wire::data_packet(&v));
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        d.poll();
        assert!(d.frames == 20 && d.track == "monza" && d.model.n == 20, "{} {} {}", d.frames, d.track, d.model.n);
        d.model.left = 2;
        d.model.dash_page = 1;
        send(&wire::data_packet(&vec![1.0f32; names.len()]));
        std::thread::sleep(std::time::Duration::from_millis(20));
        d.clear();
        assert_eq!((d.frames, d.track.as_str(), d.car.as_str(), d.history.len(), d.model.n), (0, "", "", 0, 0));
        assert!(d.model.g("speed").is_nan() || d.model.g("speed") == 0.0, "{}", d.model.g("speed"));
        assert_eq!((d.model.left, d.model.dash_page), (2, 1), "the display choices stay");
        assert_eq!(d.poll(), 0, "nothing of the last drive arrives after the clear");
    }
}
