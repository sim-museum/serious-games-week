// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::{BufRead, BufReader, Write};
#[cfg(not(unix))]
use crate::nounix::UnixStream;
#[cfg(unix)]
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use crate::proto::{self, ToBob};

pub struct FakeBob {
    w: UnixStream,
    r: BufReader<UnixStream>,
    next_id: u64,
}

impl FakeBob {
    pub fn connect(path: &Path, wait: Duration) -> std::io::Result<FakeBob> {
        let t0 = std::time::Instant::now();
        let s = loop {
            match UnixStream::connect(path) {
                Ok(s) => break s,
                Err(e) if t0.elapsed() < wait => {
                    let _ = e;
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(e) => return Err(e),
            }
        };
        let r = BufReader::new(s.try_clone()?);
        Ok(FakeBob { w: s, r, next_id: 1 })
    }

    pub fn timeout(&self, d: Duration) {
        let _ = self.r.get_ref().set_read_timeout(Some(d));
    }

    pub fn send_raw(&mut self, line: &str) -> std::io::Result<()> {
        self.w.write_all(line.as_bytes())
    }

    pub fn recv(&mut self) -> Option<ToBob> {
        let mut l = String::new();
        match self.r.read_line(&mut l) {
            Ok(0) | Err(_) => None,
            Ok(_) => proto::parse_from_screens(l.trim_end()).ok(),
        }
    }

    pub fn hello(&mut self, seat: i64, screen: Option<i64>) -> Option<ToBob> {
        self.send_raw(&proto::enc_bob_hello(std::process::id() as i64, seat, screen)).ok()?;
        self.recv()
    }

    pub fn open(&mut self, name: &str, timeout: u64, data: &Value) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let _ = self.send_raw(&proto::enc_screen(id, name, timeout, data));
        id
    }

    pub fn open_live(&mut self, name: &str, data: &Value) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let _ = self.send_raw(&proto::enc_screen_live(id, name, data));
        id
    }

    pub fn update(&mut self, id: u64, data: &Value) {
        let _ = self.send_raw(&proto::enc_update(id, data));
    }

    pub fn open_sample(&mut self, name: &str) -> (u64, Option<ToBob>) {
        self.open_sample_as(name, name)
    }

    pub fn open_sample_as(&mut self, name: &str, sample: &str) -> (u64, Option<ToBob>) {
        let id = self.open(name, 30, &proto::sample(sample).expect("a known sample"));
        (id, self.recv())
    }
}
