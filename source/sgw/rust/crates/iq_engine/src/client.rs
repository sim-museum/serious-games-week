// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

pub struct UciProc {
    child: Child,
    stdin: Option<ChildStdin>,
    out: BufReader<ChildStdout>,
}

impl UciProc {
    pub fn spawn(binary: &str, args: &[String], env: &[(String, String)]) -> std::io::Result<UciProc> {
        UciProc::spawn_in(binary, args, env, None)
    }

    pub fn spawn_in(binary: &str, args: &[String], env: &[(String, String)], dir: Option<&std::path::Path>) -> std::io::Result<UciProc> {
        let mut cmd = Command::new(binary);
        if let Some(d) = dir {
            cmd.current_dir(d);
        }
        cmd.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(iq_common::logs::engine_stderr());
        iq_common::platform::hide_console(&mut cmd);
        for (k, v) in env {
            cmd.env(k, v);
        }
        let mut child = cmd.spawn()?;
        let stdin = child.stdin.take();
        let out = BufReader::new(child.stdout.take().expect("piped stdout"));
        Ok(UciProc { child, stdin, out })
    }

    pub fn send(&mut self, s: &str) -> std::io::Result<()> {
        let w = self.stdin.as_mut().ok_or_else(|| std::io::Error::other("stdin closed"))?;
        w.write_all(s.as_bytes())?;
        w.write_all(b"\n")?;
        w.flush()
    }

    pub fn read_line(&mut self) -> Option<String> {
        let mut buf = Vec::new();
        match self.out.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => None,
            Ok(_) => {
                while matches!(buf.last(), Some(b'\n') | Some(b'\r')) {
                    buf.pop();
                }
                Some(String::from_utf8_lossy(&buf).into_owned())
            }
        }
    }

    pub fn wait(&mut self, tok: &str) -> Result<String, String> {
        while let Some(l) = self.read_line() {
            if l.starts_with(tok) {
                return Ok(l);
            }
        }
        Err("engine ended".into())
    }

    pub fn options_until_uciok(&mut self) -> Result<Vec<String>, String> {
        let mut names = Vec::new();
        while let Some(l) = self.read_line() {
            if l.starts_with("uciok") {
                return Ok(names);
            }
            if let Some(rest) = l.strip_prefix("option name ") {
                names.push(rest.split(" type ").next().unwrap_or("").trim().to_string());
            }
        }
        Err("engine ended".into())
    }

    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    pub fn quit(&mut self, secs: u64) {
        let _ = self.send("quit");
        self.stdin = None;
        let end = Instant::now() + Duration::from_secs(secs);
        loop {
            match self.child.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(5)),
                _ => break,
            }
        }
        self.kill();
    }
}

impl Drop for UciProc {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            self.stdin = None;
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

pub struct UciClient {
    binary: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
    handshake: Vec<String>,
    pub proc: UciProc,
    pub restarts: u32,
}

impl UciClient {
    pub fn start(binary: &str, args: &[String], env: &[(String, String)], handshake: &[String]) -> Result<UciClient, String> {
        let proc = UciProc::spawn(binary, args, env).map_err(|e| format!("{binary}: {e}"))?;
        let mut c = UciClient {
            binary: binary.into(),
            args: args.to_vec(),
            env: env.to_vec(),
            handshake: handshake.to_vec(),
            proc,
            restarts: 0,
        };
        c.run_handshake()?;
        Ok(c)
    }

    fn run_handshake(&mut self) -> Result<(), String> {
        let hs = self.handshake.clone();
        for l in &hs {
            self.proc.send(l).map_err(|e| e.to_string())?;
        }
        if !hs.is_empty() {
            self.proc.send("isready").map_err(|e| e.to_string())?;
            self.proc.wait("readyok")?;
        }
        Ok(())
    }

    pub fn restart(&mut self) -> Result<(), String> {
        self.proc.kill();
        self.proc = UciProc::spawn(&self.binary, &self.args, &self.env).map_err(|e| e.to_string())?;
        self.restarts += 1;
        self.run_handshake()
    }

    pub fn ensure_alive(&mut self) -> Result<bool, String> {
        if self.proc.alive() {
            return Ok(false);
        }
        self.restart()?;
        Ok(true)
    }
}
