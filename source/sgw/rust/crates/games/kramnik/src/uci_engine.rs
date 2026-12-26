// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::fen::{START_FEN, to_fen, uci_of};
use crate::kansas_core::{self as K};
use crate::personalities::{EngineKind, Personality, blunder_for};
use crate::pyrandom::PyRandom;
use crate::rules::*;
use indexmap::IndexMap;
use iq_engine::{UciClient, UciProc, lc0, parse_bestmove, parse_info, score_cp};
use std::path::PathBuf;

pub const SC_BONUS: i32 = 100;
pub const DEFAULT_MS: i64 = 1000;

#[derive(Clone, Debug)]
pub struct EngineEnv {
    pub root: PathBuf,
    pub binary: String,
    pub variants: String,
    pub extra_env: Vec<(String, String)>,
    pub lc0_override: Option<(String, String)>,
}

impl EngineEnv {
    pub fn new(root: PathBuf) -> EngineEnv {
        let binary = match std::env::var("KRAMNIK_ENGINE") {
            Ok(v) => v,
            Err(_) => root.join("engine").join(iq_common::platform::exe_name("fairy-stockfish-kramnik")).to_string_lossy().into_owned(),
        };
        let variants = root.join("engine").join("kramnik.ini").to_string_lossy().into_owned();
        EngineEnv { root, binary, variants, extra_env: vec![], lc0_override: None }
    }
    pub fn from_env() -> EngineEnv {
        EngineEnv::new(crate::personalities::Roots::default_root())
    }
    pub fn available(&self) -> bool {
        iq_common::platform::is_executable(std::path::Path::new(&self.binary))
            && std::path::Path::new(&self.variants).exists()
    }
    pub fn lc0_paths(&self) -> lc0::Paths {
        lc0::Paths::new(&self.root)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UciClock {
    pub wtime: i64,
    pub btime: i64,
    pub winc: i64,
    pub binc: i64,
}

fn position_cmd(moves: &[String]) -> String {
    if moves.is_empty() { "position startpos".into() } else { format!("position startpos moves {}", moves.join(" ")) }
}

pub fn cm_seed(seed: u64) -> u64 {
    const M: u64 = (1u64 << 61) - 1;
    1 + (seed % M) % 2147483646
}

pub struct PersonalityEngine {
    pub p: Personality,
    pub rand: PyRandom,
    env: EngineEnv,
    seed: Option<u64>,
    proc: UciProc,
    pub cm21: bool,
    rnd_level: i32,
    blunder: f64,
    nodes: i64,
    pub multipv: i64,
    kansas: i32,
    off: Option<UciProc>,
    pub last_kansas: Option<(String, String, i32)>,
    pub restarts: u32,
}

impl PersonalityEngine {
    pub fn new(p: &Personality, seed: Option<u64>, env: &EngineEnv) -> Result<PersonalityEngine, String> {
        let rand = PyRandom::new(seed.map(|s| s as u128).unwrap_or_else(|| {
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
        }));
        let proc = UciProc::spawn(&env.binary, &[], &env.extra_env).map_err(|e| format!("{}: {e}", env.binary))?;
        let mut e = PersonalityEngine {
            p: p.clone(),
            rand,
            env: env.clone(),
            seed,
            proc,
            cm21: false,
            rnd_level: 0,
            blunder: 0.0,
            nodes: 0,
            multipv: 1,
            kansas: 0,
            off: None,
            last_kansas: None,
            restarts: 0,
        };
        e.handshake()?;
        Ok(e)
    }

    fn send(&mut self, s: &str) -> Result<(), String> {
        self.proc.send(s).map_err(|e| e.to_string())
    }

    fn handshake(&mut self) -> Result<(), String> {
        let p = self.p.clone();
        self.send("uci")?;
        self.cm21 = self.proc.options_until_uciok()?.iter().any(|n| n == "CM Randomness");
        self.send(&format!("setoption name VariantPath value {}", self.env.variants))?;
        self.send("setoption name UCI_Variant value kramnik")?;
        for (k, v) in p.engine_options() {
            self.send(&format!("setoption name {k} value {v}"))?;
        }
        if self.cm21 {
            if let Some(s) = self.seed {
                self.send(&format!("setoption name CM Seed value {}", cm_seed(s)))?;
            }
        }
        self.rnd_level = p.total_randomness();
        self.blunder = p.blunder_rate();
        if !self.cm21 {
            self.blunder = self.blunder.max(blunder_for(p.effective_rating()));
        }
        self.nodes = p.search_nodes();
        self.multipv = if self.rnd_level > 0 && !self.cm21 { 4 } else { 1 };
        self.kansas = p.kansas;
        if self.kansas > 0 {
            self.multipv = self.multipv.max(6);
        }
        self.send(&format!("setoption name MultiPV value {}", self.multipv))?;
        self.send("isready")?;
        self.proc.wait("readyok")?;
        Ok(())
    }

    pub fn restart(&mut self) -> Result<(), String> {
        self.proc.kill();
        self.proc = UciProc::spawn(&self.env.binary, &[], &self.env.extra_env).map_err(|e| e.to_string())?;
        self.restarts += 1;
        self.handshake()
    }

    pub fn new_game(&mut self) -> Result<(), String> {
        self.send("ucinewgame")?;
        self.send("isready")?;
        self.proc.wait("readyok")?;
        Ok(())
    }

    pub fn stop(&mut self) {
        let _ = self.proc.send("stop");
    }

    pub fn choose(&mut self, moves: &[String], movetime_ms: Option<i64>, clock: Option<UciClock>) -> Option<String> {
        match self.choose_once(moves, movetime_ms, clock) {
            Err(_) => {
                if self.restart().is_err() {
                    return None;
                }
                self.choose_once(moves, movetime_ms, clock).ok().flatten()
            }
            Ok(r) => r,
        }
    }

    fn choose_once(&mut self, moves: &[String], movetime_ms: Option<i64>, clock: Option<UciClock>) -> Result<Option<String>, String> {
        self.send(&position_cmd(moves))?;
        let mut go = String::from("go");
        if self.p.max_depth != 0 && self.p.max_depth < 99 {
            go += &format!(" depth {}", self.p.max_depth);
        }
        if self.nodes != 0 {
            go += &format!(" nodes {}", self.nodes * self.multipv);
        } else if let Some(c) = clock {
            go += &format!(" wtime {} btime {} winc {} binc {}", c.wtime, c.btime, c.winc, c.binc);
        } else {
            go += &format!(" movetime {}", movetime_ms.filter(|&m| m != 0).unwrap_or(DEFAULT_MS));
        }
        self.send(&go)?;
        let mut lines: IndexMap<u32, (i32, String)> = IndexMap::new();
        let best;
        loop {
            let Some(line) = self.proc.read_line() else { return Err("engine ended".into()) };
            if let Some(info) = parse_info(&line) {
                if let (Some(k), Some(first)) = (info.multipv, info.pv.first()) {
                    lines.insert(k, (score_cp(info.score), first.clone()));
                }
            } else if let Some(b) = parse_bestmove(&line) {
                best = b;
                break;
            }
        }
        if best == "(none)" || best == "0000" {
            return Ok(None);
        }
        if self.blunder > 0.0 && self.rand.random() < self.blunder {
            let mut root = self.root_moves(moves)?;
            if !root.is_empty() {
                root.sort();
                return Ok(Some(self.rand.choice(&root).clone()));
            }
        }
        if self.kansas > 0 && lines.len() > 1 {
            if let Some(pick) = self.kansas_pick(moves, &lines, &best)? {
                if pick != best {
                    return Ok(Some(pick));
                }
            }
        }
        let r = if self.cm21 { 0 } else { self.rnd_level };
        if r > 0 && lines.len() > 1 && self.rand.random() < r as f64 / 200.0 {
            let top = lines.values().map(|(cp, _)| *cp).max().unwrap();
            let near: Vec<String> = lines
                .values()
                .filter(|(cp, mv)| top - cp <= 10 + 2 * r && *mv != best)
                .map(|(_, mv)| mv.clone())
                .collect();
            if !near.is_empty() {
                return Ok(Some(self.rand.choice(&near).clone()));
            }
        }
        Ok(Some(best))
    }

    fn kansas_pick(&mut self, moves: &[String], lines: &IndexMap<u32, (i32, String)>, best: &str) -> Result<Option<String>, String> {
        let top = lines.values().map(|(cp, _)| *cp).max().unwrap();
        let window = 10 + self.kansas / 2;
        let reach = self.p.reach;
        let pos = K::replay_start(moves)?;
        let (b, turn, ep) = (pos.board, pos.turn, pos.ep);
        let motif_s = self.p.motif.clone();
        let own: Vec<&str> = motif_s.split(',').filter(|s| !s.is_empty()).collect();
        let own_sc = |mv: &str| -> bool {
            !own.is_empty()
                && K::is_self_capture(&b, turn, mv)
                && K::find(&b, turn, ep, mv).is_some_and(|m| own.contains(&K::motif(&b, turn, ep, &m)))
        };
        let cands: Vec<(i32, String)> = lines
            .values()
            .filter(|(cp, mv)| top - cp <= window || (reach != 0 && top - cp <= window + reach && own_sc(mv)))
            .cloned()
            .collect();
        if cands.len() < 2 {
            return Ok(None);
        }
        let mut sc: Vec<&String> = Vec::new();
        for (_, mv) in &cands {
            if K::is_self_capture(&b, turn, mv) && !sc.contains(&mv) {
                sc.push(mv);
            }
        }
        let non_sc: Vec<String> = cands.iter().filter(|(_, mv)| !sc.contains(&mv)).map(|(_, mv)| mv.clone()).collect();
        let fen = to_fen(&b, turn, ep, pos.half, pos.full);
        let off = self.off_scores(&fen, &non_sc)?;
        let kansas = self.kansas;
        let bonus = |mv: &str| -> i32 {
            if own_sc(mv) {
                SC_BONUS + (reach * 100).div_euclid(kansas.max(1))
            } else if own.is_empty() {
                SC_BONUS
            } else {
                SC_BONUS / 4
            }
        };
        let gain = |cp: i32, mv: &String| -> i32 {
            if sc.contains(&mv) {
                bonus(mv)
            } else if let Some(o) = off.get(mv) {
                K::cap(cp) - K::cap(*o)
            } else {
                0
            }
        };
        let key = |c: &(i32, String)| c.0 as f64 + kansas as f64 / 100.0 * gain(c.0, &c.1) as f64;
        let mut bi = 0;
        for i in 1..cands.len() {
            if key(&cands[i]) > key(&cands[bi]) {
                bi = i;
            }
        }
        let (cp, mv) = cands[bi].clone();
        if mv != best {
            self.last_kansas = Some((mv.clone(), best.to_string(), gain(cp, &mv)));
        }
        Ok(Some(mv))
    }

    fn off_scores(&mut self, fen: &str, cands: &[String]) -> Result<IndexMap<String, i32>, String> {
        let mut out = IndexMap::new();
        if cands.is_empty() {
            return Ok(out);
        }
        if self.off.is_none() {
            let mut o = UciProc::spawn(&self.env.binary, &[], &self.env.extra_env).map_err(|e| e.to_string())?;
            let mut cmds = vec![
                "uci".to_string(),
                format!("setoption name VariantPath value {}", self.env.variants),
                "setoption name UCI_Variant value kramniknosc".to_string(),
            ];
            for (k, v) in self.p.engine_options() {
                cmds.push(format!("setoption name {k} value {v}"));
            }
            if let (true, Some(s), true) = (self.cm21, self.seed, crate::fixes::on(crate::fixes::Fix::SeededSecondEngine)) {
                cmds.push(format!("setoption name CM Seed value {}", cm_seed(s.wrapping_mul(0x9E37_79B9).wrapping_add(0x7F4A_7C15))));
            }
            for c in cmds {
                o.send(&c).map_err(|e| e.to_string())?;
            }
            self.off = Some(o);
        }
        let nodes = if self.nodes != 0 { self.nodes } else { 100000 };
        let o = self.off.as_mut().unwrap();
        let e = |x: std::io::Error| x.to_string();
        o.send(&format!("setoption name MultiPV value {}", cands.len())).map_err(e)?;
        o.send(&format!("position fen {fen}")).map_err(e)?;
        o.send(&format!("go nodes {} searchmoves {}", nodes * cands.len() as i64, cands.join(" "))).map_err(e)?;
        while let Some(line) = o.read_line() {
            if let Some(info) = parse_info(&line) {
                if let (Some(_), Some(first)) = (info.multipv, info.pv.first()) {
                    out.insert(first.clone(), score_cp(info.score));
                }
            } else if line.starts_with("bestmove") {
                break;
            }
        }
        Ok(out)
    }

    fn root_moves(&mut self, moves: &[String]) -> Result<Vec<String>, String> {
        self.send(&position_cmd(moves))?;
        self.send("go perft 1")?;
        let mut out = Vec::new();
        while let Some(line) = self.proc.read_line() {
            if line.starts_with("Nodes searched") {
                return Ok(out);
            }
            let tok = line.split(':').next().unwrap_or("").trim().to_string();
            if line.contains(':') && (4..=5).contains(&tok.chars().count()) {
                out.push(tok);
            }
        }
        Ok(out)
    }

    pub fn close(&mut self) {
        if let Some(mut o) = self.off.take() {
            o.quit(3);
        }
        self.proc.quit(3);
    }
}

pub fn cpu_only(p: &Personality) -> bool {
    (1..=CPU_ONLY_MAX_NODES).contains(&p.nodes)
}

pub const CPU_ONLY_MAX_NODES: i32 = 64;

pub fn leela_launch(p: &Personality, env: &EngineEnv) -> (String, String) {
    let cpu = env.lc0_paths().cpu;
    match &env.lc0_override {
        Some((b, k)) => (b.clone(), k.clone()),
        None if cpu_only(p) && cpu.exists() && std::env::var_os("KRAMNIK_LC0").is_none_or(|v| v.is_empty()) => {
            (cpu.to_string_lossy().into_owned(), "blas".to_string())
        }
        None => {
            let ch = lc0::choose(&env.lc0_paths());
            (ch.binary.to_string_lossy().into_owned(), ch.backend)
        }
    }
}

pub const START_CHECK_SECONDS: u64 = 20;

pub fn leela_starts(p: &Personality, env: &EngineEnv, timeout: u64) -> bool {
    if p.engine != EngineKind::Leela || p.net.is_empty() || !std::path::Path::new(&p.net).is_file() {
        return false;
    }
    let (binary, backend) = leela_launch(p, env);
    lc0::search_once(std::path::Path::new(&binary), &backend, std::path::Path::new(&p.net), timeout)
}

pub const FSF_CHECK_SECONDS: u64 = 10;

pub fn engine_starts(p: &Personality, env: &EngineEnv, timeout: u64) -> bool {
    if p.engine == EngineKind::Leela {
        return leela_starts(p, env, timeout);
    }
    let mut script = vec!["uci".to_string(), format!("setoption name VariantPath value {}", env.variants), "setoption name UCI_Variant value kramnik".into()];
    script.extend(p.engine_options().into_iter().map(|(k, v)| format!("setoption name {k} value {v}")));
    script.extend(["isready".to_string(), "position startpos".into(), "go depth 2".into()]);
    uci_answers(&env.binary, &[], &env.extra_env, &script, timeout)
}

fn uci_answers(binary: &str, args: &[String], env: &[(String, String)], script: &[String], timeout: u64) -> bool {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    let mut cmd = Command::new(binary);
    cmd.args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(iq_common::logs::engine_stderr());
    iq_common::platform::hide_console(&mut cmd);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let Ok(mut child) = cmd.spawn() else { return false };
    let mut stdin = child.stdin.take().unwrap();
    let out = child.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        for l in BufReader::new(out).lines().map_while(Result::ok) {
            if tx.send(l).is_err() {
                break;
            }
        }
    });
    let mut ok = false;
    if stdin.write_all((script.join("\n") + "\n").as_bytes()).and_then(|_| stdin.flush()).is_ok() {
        let end = Instant::now() + Duration::from_secs(timeout);
        while let Ok(l) = rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
            if let Some(b) = parse_bestmove(&l) {
                ok = b != "(none)" && b != "0000";
                break;
            }
        }
        let _ = stdin.write_all(b"quit\n");
        let _ = stdin.flush();
    }
    drop(stdin);
    let end = Instant::now() + Duration::from_secs(2);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            _ if Instant::now() >= end => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
            _ => std::thread::sleep(Duration::from_millis(5)),
        }
    }
    ok
}

pub struct LeelaEngine {
    pub p: Personality,
    pub rand: PyRandom,
    proc: UciProc,
    binary: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
    pub restarts: u32,
}

impl LeelaEngine {
    pub fn new(p: &Personality, seed: Option<u64>, env: &EngineEnv) -> Result<LeelaEngine, String> {
        let (binary, backend) = leela_launch(p, env);
        let args = lc0::leela_args(&p.net, &backend);
        let mut renv = lc0::run_env(&backend);
        renv.extend(env.extra_env.iter().cloned());
        let proc = UciProc::spawn_in(&binary, &args, &renv, lc0::work_dir().as_deref()).map_err(|e| format!("{binary}: {e}"))?;
        let rand = PyRandom::new(seed.map(|s| s as u128).unwrap_or_else(|| {
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
        }));
        let mut e = LeelaEngine { p: p.clone(), rand, proc, binary, args, env: renv, restarts: 0 };
        e.handshake()?;
        Ok(e)
    }

    fn send(&mut self, s: &str) -> Result<(), String> {
        self.proc.send(s).map_err(|e| e.to_string())
    }

    fn handshake(&mut self) -> Result<(), String> {
        self.send("uci")?;
        self.proc.wait("uciok")?;
        if self.p.look > 0 {
            self.send("setoption name VerboseMoveStats value true")?;
        } else if self.p.randomness != 0 {
            self.send(&format!("setoption name Temperature value {:.2}", self.p.randomness as f64 / 100.0))?;
            self.send("setoption name TempDecayMoves value 0")?;
        }
        self.send("isready")?;
        self.proc.wait("readyok")?;
        Ok(())
    }

    pub fn new_game(&mut self) -> Result<(), String> {
        self.send("ucinewgame")?;
        self.send("isready")?;
        self.proc.wait("readyok")?;
        Ok(())
    }

    pub fn stop(&mut self) {
        let _ = self.proc.send("stop");
    }

    pub fn restart(&mut self) -> Result<(), String> {
        self.proc.kill();
        self.proc = UciProc::spawn_in(&self.binary, &self.args, &self.env, lc0::work_dir().as_deref()).map_err(|e| e.to_string())?;
        self.restarts += 1;
        self.handshake()
    }

    pub fn choose(&mut self, moves: &[String], movetime_ms: Option<i64>, clock: Option<UciClock>) -> Option<String> {
        match self.choose_once(moves, movetime_ms, clock) {
            Err(_) => {
                if self.restart().is_err() {
                    return None;
                }
                self.choose_once(moves, movetime_ms, clock).ok().flatten()
            }
            Ok(r) => r,
        }
    }

    fn choose_once(&mut self, moves: &[String], movetime_ms: Option<i64>, clock: Option<UciClock>) -> Result<Option<String>, String> {
        if self.p.look > 0 && self.p.nodes != 0 {
            return self.guarded_pick(moves);
        }
        self.send(&position_cmd(moves))?;
        let mut go = String::from("go");
        if self.p.nodes != 0 {
            go += &format!(" nodes {}", self.p.nodes);
        } else if let Some(c) = clock {
            go += &format!(" wtime {} btime {} winc {} binc {}", c.wtime, c.btime, c.winc, c.binc);
        } else {
            go += &format!(" movetime {}", movetime_ms.filter(|&m| m != 0).unwrap_or(DEFAULT_MS));
        }
        self.send(&go)?;
        loop {
            let Some(line) = self.proc.read_line() else { return Err("engine ended".into()) };
            if let Some(b) = parse_bestmove(&line) {
                return Ok(if b == "(none)" || b == "0000" { None } else { Some(b) });
            }
        }
    }

    pub fn close(&mut self) {
        self.proc.quit(3);
    }

    fn guarded_pick(&mut self, moves: &[String]) -> Result<Option<String>, String> {
        let pos = K::replay_start(moves)?;
        self.send(&position_cmd(moves))?;
        self.send(&format!("go nodes {}", self.p.nodes))?;
        let mut policy: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
        let engine_best = loop {
            let Some(line) = self.proc.read_line() else { return Err("engine ended".into()) };
            if let Some(b) = parse_bestmove(&line) {
                break b;
            }
            if let Some((u, p)) = verbose_policy(&line) {
                policy.insert(u, p);
            }
        };
        Ok(guarded_choice(&pos.board, pos.turn, pos.ep, &policy, &engine_best, self.p.look, self.p.randomness, self.p.self_capture, self.p.self_capture_sac, &mut self.rand))
    }
}

pub fn verbose_policy(line: &str) -> Option<(String, f64)> {
    let rest = line.strip_prefix("info string ")?;
    let u = rest.split_whitespace().next()?;
    if !(4..=5).contains(&u.len()) || !u.as_bytes()[0].is_ascii_lowercase() || !u.as_bytes()[1].is_ascii_digit() {
        return None;
    }
    let p = rest.split("(P:").nth(1)?.split('%').next()?.trim().parse::<f64>().ok()?;
    Some((u.to_string(), p / 100.0))
}

#[allow(clippy::too_many_arguments)]
pub fn guarded_choice(b: &Board, turn: Color, ep: Option<u8>, policy: &std::collections::HashMap<String, f64>, engine_best: &str, look: i32,
                      randomness: i32, self_capture: i32, sacrifice: i32, rand: &mut PyRandom) -> Option<String> {
    let scored = crate::search::look_ahead(b, turn, ep, look);
    if scored.is_empty() {
        return None;
    }
    let best = scored.iter().map(|x| x.1).fold(f64::NEG_INFINITY, f64::max);
    let kept: Vec<&(Move, f64)> = scored.iter().filter(|(_, v)| *v >= best - crate::personalities::LOOK_MARGIN).collect();
    let with_p = |m: &Move| {
        let u = uci_of(m);
        let p = policy.get(&u).copied().unwrap_or(0.0).max(1e-6);
        (u, p)
    };
    let cands: Vec<(String, f64)> = kept.iter().map(|(m, _)| with_p(m)).collect();
    if cands.is_empty() {
        return Some(engine_best.to_string());
    }
    if self_capture > 0 {
        let own: Vec<(String, f64)> = kept.iter().filter(|(m, _)| m.kind == MoveKind::SelfCap).map(|(m, _)| with_p(m)).collect();
        if !own.is_empty() && rand.random() * 100.0 < self_capture as f64 {
            let total: f64 = own.iter().map(|c| c.1).sum();
            let mut x = rand.random() * total;
            for c in &own {
                if x < c.1 {
                    return Some(c.0.clone());
                }
                x -= c.1;
            }
            return Some(own[own.len() - 1].0.clone());
        }
    }
    if sacrifice > 0 {
        let sacs: Vec<(String, f64)> = scored
            .iter()
            .filter(|(m, v)| {
                let loss = best - v;
                m.kind == MoveKind::SelfCap
                    && loss > crate::personalities::LOOK_MARGIN
                    && b[m.to as usize].is_some_and(|p| crate::personalities::SAC_VICTIMS.contains(&p.kind)
                        && loss <= crate::search::val(p.kind) as f64 + crate::personalities::SAC_SLACK)
                    && crate::search::self_capture_gain(b, turn, ep, m).is_some()
            })
            .map(|(m, _)| with_p(m))
            .collect();
        if !sacs.is_empty() && rand.random() * 100.0 < sacrifice as f64 {
            let total: f64 = sacs.iter().map(|c| c.1).sum();
            let mut x = rand.random() * total;
            for c in &sacs {
                if x < c.1 {
                    return Some(c.0.clone());
                }
                x -= c.1;
            }
            return Some(sacs[sacs.len() - 1].0.clone());
        }
    }
    let t = randomness as f64 / 100.0;
    if t <= 0.0 {
        let mut top = cands[0].clone();
        for c in &cands[1..] {
            if c.1 > top.1 {
                top = c.clone();
            }
        }
        return Some(top.0);
    }
    let w: Vec<f64> = cands.iter().map(|c| c.1.powf(1.0 / t)).collect();
    let total: f64 = w.iter().sum();
    let mut x = rand.random() * total;
    for (c, wi) in cands.iter().zip(&w) {
        if x < *wi {
            return Some(c.0.clone());
        }
        x -= wi;
    }
    Some(cands[cands.len() - 1].0.clone())
}

pub const MULTIPV: u32 = 5;
pub const NODES: u32 = 400000;
pub const THREAT_NODES: u32 = 120000;
pub const GRAPH_NODES: u32 = 30000;

pub type AnalysisLine = (Vec<String>, i32, Option<i32>);

pub struct AnalysisEngine {
    client: UciClient,
}

impl AnalysisEngine {
    pub fn new(binary: &str, variants: &str, env: &[(String, String)]) -> Result<AnalysisEngine, String> {
        let hs = vec![
            "uci".to_string(),
            format!("setoption name VariantPath value {variants}"),
            "setoption name UCI_Variant value kramnik".to_string(),
        ];
        Ok(AnalysisEngine { client: UciClient::start(binary, &[], env, &hs)? })
    }

    pub fn search(&mut self, fen: &str, nodes: u32, multipv: u32, cancelled: &mut dyn FnMut() -> bool)
        -> Result<(Vec<AnalysisLine>, u32, bool), String> {
        let p = &mut self.client.proc;
        let e = |x: std::io::Error| x.to_string();
        p.send(&format!("setoption name MultiPV value {multipv}")).map_err(e)?;
        p.send(&format!("position fen {fen}")).map_err(e)?;
        p.send(&format!("go nodes {nodes}")).map_err(e)?;
        let mut best: IndexMap<u32, AnalysisLine> = IndexMap::new();
        let (mut depth, mut stopped) = (0, false);
        while let Some(line) = p.read_line() {
            if line.starts_with("bestmove") {
                break;
            }
            if !stopped && cancelled() {
                let _ = p.send("stop");
                stopped = true;
            }
            if let Some(info) = parse_info(&line) {
                let k = info.multipv.unwrap_or(1);
                let (cp, mate) = match info.score {
                    iq_engine::Score::Cp(c) => (c, None),
                    iq_engine::Score::Mate(m) => (if m > 0 { 10000 - m.abs() } else { -10000 + m.abs() }, Some(m)),
                };
                if let Some(d) = info.depth {
                    depth = d;
                }
                best.insert(k, (info.pv, cp, mate));
            }
        }
        let mut v: Vec<AnalysisLine> = best.into_values().collect();
        v.sort_by_key(|x| -x.1);
        Ok((v, depth, stopped))
    }

    pub fn position_job(&mut self, b: &Board, turn: Color, ep: Option<u8>, cancelled: &mut dyn FnMut() -> bool)
        -> Result<Option<(Vec<AnalysisLine>, u32, Option<(Option<String>, i32)>)>, String> {
        let (res, depth, stopped) = self.search(&insight_fen(b, turn, ep), NODES, MULTIPV, cancelled)?;
        if stopped || cancelled() {
            return Ok(None);
        }
        let (tres, _d, stopped) = self.search(&insight_fen(b, turn.opp(), None), THREAT_NODES, 1, cancelled)?;
        let threat = if !stopped && !cancelled() && !tres.is_empty() {
            Some((tres[0].0.first().cloned(), tres[0].1))
        } else {
            None
        };
        Ok(Some((res, depth, threat)))
    }

    pub fn graph_job(&mut self, b: &Board, turn: Color, ep: Option<u8>, cancelled: &mut dyn FnMut() -> bool)
        -> Result<Option<i32>, String> {
        if cancelled() {
            return Ok(None);
        }
        let (res, _d, stopped) = self.search(&insight_fen(b, turn, ep), GRAPH_NODES, 1, cancelled)?;
        Ok(match res.first() {
            Some(r) if !stopped => Some(if turn == Color::W { r.1 } else { -r.1 }),
            _ => None,
        })
    }

    pub fn close(&mut self) {
        let _ = self.client.proc.send("stop");
        self.client.proc.quit(3);
    }
}

pub fn insight_fen(b: &Board, turn: Color, ep: Option<u8>) -> String {
    to_fen(b, turn, ep, 0, 1)
}

pub fn start_fen() -> &'static str {
    START_FEN
}

pub fn uci(m: &Move) -> String {
    uci_of(m)
}

#[cfg(test)]
mod cpu_only_tests {
    use super::cpu_only;
    use crate::personalities::{leela_roster, Roots};

    #[test]
    fn one_node_opponents_run_on_the_cpu() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../WED/kramnikChess");
        if !root.join("engine/nets").exists() {
            eprintln!("no networks under {}: skipped", root.display());
            return;
        }
        let roster = leela_roster(&Roots { root }, &|| true);
        for p in &roster {
            let one = p.name.starts_with("Leela 1") || p.name.starts_with("Maia ");
            assert_eq!(cpu_only(p), one, "{} ({} nodes)", p.name, p.nodes);
        }
        assert!(roster.iter().any(|p| p.name == "Leela 1650" && cpu_only(p)));
        let p = |n: i32| crate::personalities::Personality { nodes: n, ..crate::personalities::Personality::new("x", 1500, "") };
        assert!(cpu_only(&p(1)) && cpu_only(&p(16)), "one node and 16 nodes stay on the CPU");
        assert!(!cpu_only(&p(0)) && !cpu_only(&p(800)) && !cpu_only(&p(3000)), "time-limited and searching networks may use the GPU");
    }
}
