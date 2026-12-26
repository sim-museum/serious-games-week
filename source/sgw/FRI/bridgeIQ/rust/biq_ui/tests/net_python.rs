// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use biq_core::models::*;
use biq_net::bot::{self, BotConfig};
use biq_net::client::GuestConfig;
use common::*;
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

const VENV_PYTHON: &str = "/home/user/sgw/FRI/bridgeIQ/venv/bin/python";

struct Py {
    child: Child,
    lines: Receiver<String>,
    seen: Vec<String>,
}

fn spawn_py(args: &[&str]) -> Py {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../bridgeIQ");
    let tool = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/net_interop.py");
    let tmp = std::env::temp_dir().join(format!("biq_net_py_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let mut child = Command::new(VENV_PYTHON)
        .arg(tool)
        .args(args)
        .current_dir(root)
        .env("QT_QPA_PLATFORM", "offscreen")
        .env("IQ_LLM_BASE_URL", "http://127.0.0.1:9/v1")
        .env("IQ_LLM_KEEP_WARM", "0")
        .env("BIQ_LOG_DIR", tmp.join("log"))
        .env("HOME", &tmp)
        .env("XDG_CONFIG_HOME", tmp.join("config"))
        .env("XDG_CACHE_HOME", tmp.join("cache"))
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("the venv Python");
    let out = child.stdout.take().unwrap();
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for l in BufReader::new(out).lines().map_while(Result::ok) {
            if tx.send(l).is_err() {
                break;
            }
        }
    });
    Py { child, lines: rx, seen: vec![] }
}

impl Py {
    fn line(&mut self, prefix: &str, limit: Duration) -> Option<String> {
        let t0 = Instant::now();
        loop {
            if let Some(l) = self.seen.iter().find(|l| l.starts_with(prefix)) {
                return Some(l.clone());
            }
            match self.lines.recv_timeout(Duration::from_millis(200)) {
                Ok(l) => self.seen.push(l),
                Err(_) => {
                    if t0.elapsed() > limit {
                        return None;
                    }
                }
            }
        }
    }

    fn finish(mut self) {
        let t0 = Instant::now();
        loop {
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                return;
            }
            if t0.elapsed() > Duration::from_secs(15) {
                let _ = self.child.kill();
                let _ = self.child.wait();
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

fn summary_of_json(v: &Value) -> Summary {
    Summary {
        auction: v["auction"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect(),
        contract: Some(v["contract"].as_str().unwrap().to_string()),
        declarer_tricks: v["declarer_tricks"].as_i64().unwrap(),
        ns_score: v["ns_score"].as_i64().unwrap(),
        ew_score: v["ew_score"].as_i64().unwrap(),
        plays: v["plays"].as_array().unwrap().iter().map(|p| (seat_from_char(p[0].as_str().unwrap().chars().next().unwrap()).unwrap(), Card::from_str(p[1].as_str().unwrap()).unwrap())).collect(),
    }
}

fn main() {
    biq_ui::testenv::isolate();
    let mut fails = vec![];
    let limit = Duration::from_secs(300);

    {
        let mut h = start_host(SOUTH, vec![], "");
        let mut py = spawn_py(&["guest", "127.0.0.1", &h.port.to_string(), "E", "Pia", "0"]);
        check(h.wait_seated(1, Duration::from_secs(60)), "(b) the Python guest sat down at East", &mut fails);
        check(h.table.who(EAST) == biq_net::host::Who::Guest, "(b) the host has a guest at East", &mut fails);
        h.deal(11);
        let r = h.drive(limit);
        check(r.is_ok(), &format!("(b) the board finished on the Rust host ({r:?})"), &mut fails);
        let host = h.summary();
        println!("(b) host: auction {:?} contract {:?} tricks {} NS {}", host.auction, host.contract, host.declarer_tricks, host.ns_score);
        let res = py.line("RESULT ", Duration::from_secs(60));
        check(res.is_some(), "(b) the Python guest reached the end of the board", &mut fails);
        if let Some(line) = res {
            let v: Value = serde_json::from_str(&line["RESULT ".len()..]).unwrap();
            let theirs = summary_of_json(&v);
            check(theirs.auction == host.auction, &format!("(b) same auction (py {:?})", theirs.auction), &mut fails);
            check(theirs.plays == host.plays, "(b) the same 52 cards in the same order", &mut fails);
            check(theirs.contract == host.contract, &format!("(b) same contract (py {:?}, rust {:?})", theirs.contract, host.contract), &mut fails);
            check((theirs.declarer_tricks, theirs.ns_score, theirs.ew_score) == (host.declarer_tricks, host.ns_score, host.ew_score), &format!("(b) same tricks and score (py {} / {}, rust {} / {})", theirs.declarer_tricks, theirs.ns_score, host.declarer_tricks, host.ns_score), &mut fails);
        }
        check(py.seen.iter().all(|l| !l.contains("Traceback") && !l.starts_with("FAILED")), "(b) the Python guest had no error", &mut fails);
        h.table.server.stop();
        py.finish();
    }

    {
        let mut py = spawn_py(&["host", "E"]);
        let port: u16 = py.line("PORT ", Duration::from_secs(60)).and_then(|l| l["PORT ".len()..].trim().parse().ok()).expect("the Python host's port");
        let cfg = BotConfig { guest: GuestConfig::new("127.0.0.1", port, "Rex", Some(EAST)), first_bid: false, limit };
        let rep = bot::run_bot(cfg);
        let res = py.line("RESULT ", Duration::from_secs(60));
        check(res.is_some(), "(c) the Python host reached the end of the board", &mut fails);
        check(rep.errors.is_empty(), &format!("(c) the Rust guest had no error ({:?})", rep.errors), &mut fails);
        check(rep.seat == Some(EAST), "(c) the Rust guest sat at East", &mut fails);
        let ours = {
            let o = rep.outcome.clone();
            check(o.is_some(), "(c) the Rust guest reached the end of the board", &mut fails);
            o.map(|o| Summary {
                auction: rep.auction.clone(),
                contract: o.contract.map(|c| format!("{}{}{}{}", c.level, suit_to_char(c.suit), if c.redoubled { "XX" } else if c.doubled { "X" } else { "" }, seat_to_char(c.declarer))),
                declarer_tricks: o.declarer_tricks,
                ns_score: o.ns_score,
                ew_score: o.ew_score,
                plays: rep.tricks.iter().flat_map(|t| t.cards.iter().enumerate().map(move |(i, c)| (((t.leader as usize + i) % 4) as Seat, *c))).collect(),
            })
        };
        if let (Some(line), Some(ours)) = (res, ours) {
            let v: Value = serde_json::from_str(&line["RESULT ".len()..]).unwrap();
            let theirs = summary_of_json(&v);
            println!("(c) python host: auction {:?} contract {:?} tricks {} NS {}", theirs.auction, theirs.contract, theirs.declarer_tricks, theirs.ns_score);
            check(theirs.auction == ours.auction, &format!("(c) same auction (rust {:?})", ours.auction), &mut fails);
            check(theirs.plays == ours.plays, "(c) the same 52 cards in the same order", &mut fails);
            check(theirs.contract == ours.contract, &format!("(c) same contract (py {:?}, rust {:?})", theirs.contract, ours.contract), &mut fails);
            check((theirs.declarer_tricks, theirs.ns_score, theirs.ew_score) == (ours.declarer_tricks, ours.ns_score, ours.ew_score), "(c) same tricks and score", &mut fails);
        }
        let seen = rep.seats_seen_face_up();
        let own_only = seen.iter().filter(|(s, _, reveal)| *s != EAST && !*reveal).count() == 0;
        check(own_only, "(c) the Python host's deal (masked by its server) showed the Rust guest only its own hand", &mut fails);
        py.finish();
    }

    println!("{}", if fails.is_empty() { "NET PYTHON TEST PASSED" } else { "NET PYTHON TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
