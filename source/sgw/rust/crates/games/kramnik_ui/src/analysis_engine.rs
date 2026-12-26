// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;

use iq_engine::UciProc;
use kramnik::uci_engine::EngineEnv;

use crate::play::{Msg, Wake};

pub const MULTIPV: usize = 5;

#[derive(Clone, Copy, Debug)]
pub struct Nodes {
    pub lines: u32,
    pub threat: u32,
    pub graph: u32,
}

impl Default for Nodes {
    fn default() -> Nodes {
        Nodes { lines: 400_000, threat: 120_000, graph: 30_000 }
    }
}

pub type PvLine = (Vec<String>, i32, Option<i32>);

#[derive(Debug)]
pub enum AnaMsg {
    Lines { tok: u64, res: Vec<PvLine>, depth: i32 },
    Threat { tok: u64, uci: Option<String>, cp: i32 },
    Graph { ply: usize, fen: String, cp: i32 },
}

enum Job {
    Position { tok: u64, fen: String, threat_fen: String },
    Graph { tok: u64, ply: usize, fen: String, white: bool },
    Quit,
}

type Queue = Arc<(Mutex<VecDeque<Job>>, Condvar)>;

pub struct AnalysisEngine {
    token: Arc<AtomicU64>,
    jobs: Queue,
    alive: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl AnalysisEngine {
    pub fn new(env: &EngineEnv, tx: Sender<Msg>, wake: Option<Wake>, nodes: Nodes) -> Result<AnalysisEngine, String> {
        if !env.available() {
            return Err(if cfg!(windows) { "engine analysis is not available in the Windows version yet" } else { "the analysis engine is not built" }.into());
        }
        let mut p = UciProc::spawn(&env.binary, &[], &env.extra_env).map_err(|e| e.to_string())?;
        for c in [
            "uci".to_string(),
            format!("setoption name VariantPath value {}", env.variants),
            "setoption name UCI_Variant value kramnik".to_string(),
            "isready".to_string(),
        ] {
            p.send(&c).map_err(|e| e.to_string())?;
        }
        p.wait("readyok").map_err(|_| "analysis engine ended".to_string())?;
        let token = Arc::new(AtomicU64::new(0));
        let jobs: Queue = Arc::new((Mutex::new(VecDeque::new()), Condvar::new()));
        let alive = Arc::new(AtomicBool::new(true));
        let (t, q, a) = (token.clone(), jobs.clone(), alive.clone());
        let thread = std::thread::spawn(move || run(p, t, q, a, tx, wake, nodes));
        Ok(AnalysisEngine { token, jobs, alive, thread: Some(thread) })
    }

    pub fn token(&self) -> u64 {
        self.token.load(Ordering::SeqCst)
    }

    pub fn alive(&self) -> bool {
        self.alive.load(Ordering::SeqCst)
    }

    pub fn analyse(&self, fen: &str, threat_fen: &str, history: Vec<(usize, String, bool)>) -> u64 {
        let tok = self.token.fetch_add(1, Ordering::SeqCst) + 1;
        let (m, cv) = &*self.jobs;
        let mut q = m.lock().unwrap();
        q.clear();
        q.push_back(Job::Position { tok, fen: fen.into(), threat_fen: threat_fen.into() });
        for (ply, fen, white) in history {
            q.push_back(Job::Graph { tok, ply, fen, white });
        }
        cv.notify_all();
        tok
    }

    pub fn close(&mut self) {
        self.token.fetch_add(1, Ordering::SeqCst);
        {
            let (m, cv) = &*self.jobs;
            let mut q = m.lock().unwrap();
            q.clear();
            q.push_back(Job::Quit);
            cv.notify_all();
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

impl Drop for AnalysisEngine {
    fn drop(&mut self) {
        self.close();
    }
}

fn search(p: &mut UciProc, token: &AtomicU64, tok: u64, fen: &str, nodes: u32, multipv: usize) -> Option<(Vec<PvLine>, i32, bool)> {
    p.send(&format!("setoption name MultiPV value {multipv}")).ok()?;
    p.send(&format!("position fen {fen}")).ok()?;
    p.send(&format!("go nodes {nodes}")).ok()?;
    let mut best: BTreeMap<usize, PvLine> = BTreeMap::new();
    let mut order: Vec<usize> = vec![];
    let (mut depth, mut stopped) = (0, false);
    loop {
        let line = p.read_line()?;
        if line.starts_with("bestmove") {
            break;
        }
        if !stopped && token.load(Ordering::SeqCst) != tok {
            let _ = p.send("stop");
            stopped = true;
        }
        if line.starts_with("info") && line.contains(" pv ") && line.contains(" score ") {
            let t: Vec<&str> = line.split_whitespace().collect();
            let pos = |w: &str| t.iter().position(|x| *x == w);
            let k = pos("multipv").and_then(|i| t.get(i + 1)?.parse().ok()).unwrap_or(1usize);
            let Some(s) = pos("score") else { continue };
            let (cp, mate) = match (t.get(s + 1), t.get(s + 2).and_then(|x| x.parse::<i32>().ok())) {
                (Some(&"cp"), Some(v)) => (v, None),
                (Some(_), Some(m)) => (if m > 0 { 10000 - m.abs() } else { -10000 + m.abs() }, Some(m)),
                _ => continue,
            };
            if let Some(d) = pos("depth").and_then(|i| t.get(i + 1)?.parse().ok()) {
                depth = d;
            }
            let Some(pv) = pos("pv") else { continue };
            if !best.contains_key(&k) {
                order.push(k);
            }
            best.insert(k, (t[pv + 1..].iter().map(|s| s.to_string()).collect(), cp, mate));
        }
    }
    let mut v: Vec<PvLine> = order.into_iter().filter_map(|k| best.remove(&k)).collect();
    v.sort_by_key(|x| -x.1);
    Some((v, depth, stopped))
}

fn run(mut p: UciProc, token: Arc<AtomicU64>, jobs: Queue, alive: Arc<AtomicBool>, tx: Sender<Msg>, wake: Option<Wake>, nodes: Nodes) {
    let send = |m: AnaMsg| {
        let _ = tx.send(Msg::Ana(m));
        if let Some(w) = &wake {
            w();
        }
    };
    'outer: loop {
        let job = {
            let (m, cv) = &*jobs;
            let mut q = m.lock().unwrap();
            loop {
                if let Some(j) = q.pop_front() {
                    break j;
                }
                q = cv.wait(q).unwrap();
            }
        };
        match job {
            Job::Quit => break,
            Job::Position { tok, fen, threat_fen } => {
                let Some((res, depth, stopped)) = search(&mut p, &token, tok, &fen, nodes.lines, MULTIPV) else { break 'outer };
                if !stopped && token.load(Ordering::SeqCst) == tok {
                    send(AnaMsg::Lines { tok, res, depth });
                    let Some((tres, _d, stopped)) = search(&mut p, &token, tok, &threat_fen, nodes.threat, 1) else { break 'outer };
                    if !stopped && token.load(Ordering::SeqCst) == tok {
                        if let Some((pv, cp, _m)) = tres.into_iter().next() {
                            send(AnaMsg::Threat { tok, uci: pv.into_iter().next(), cp });
                        }
                    }
                }
            }
            Job::Graph { tok, ply, fen, white } => {
                if token.load(Ordering::SeqCst) != tok {
                    continue;
                }
                let Some((res, _d, stopped)) = search(&mut p, &token, tok, &fen, nodes.graph, 1) else { break 'outer };
                if let (Some((_, cp, _)), false) = (res.first(), stopped) {
                    send(AnaMsg::Graph { ply, fen, cp: if white { *cp } else { -*cp } });
                }
            }
        }
    }
    alive.store(false, Ordering::SeqCst);
    p.quit(3);
}
