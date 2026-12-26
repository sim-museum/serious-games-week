// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::fen::uci_of;
use kramnik::personalities::{by_name, Roots};
use kramnik::rules::*;
use kramnik::uci_engine::{EngineEnv, LeelaEngine, PersonalityEngine};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

struct Anchor {
    child: std::process::Child,
    out: BufReader<std::process::ChildStdout>,
    nodes: u32,
}

enum Player {
    Pers(PersonalityEngine),
    Leela(LeelaEngine),
    Anchor(Anchor),
}

impl Player {
    fn best(&mut self, moves: &[String]) -> String {
        match self {
            Player::Pers(p) => p.choose(moves, None, None).unwrap_or_default(),
            Player::Leela(p) => p.choose(moves, None, None).unwrap_or_default(),
            Player::Anchor(a) => a.best(moves),
        }
    }
    fn new_game(&mut self) {
        match self {
            Player::Pers(p) => p.new_game().unwrap(),
            Player::Leela(p) => p.new_game().unwrap(),
            Player::Anchor(a) => a.new_game(),
        }
    }
}

impl Anchor {
    fn new(env: &EngineEnv, nodes: u32, elo: Option<u32>) -> Anchor {
        let mut child = Command::new(&env.binary).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        let mut a = Anchor { child, out, nodes };
        a.send("uci");
        a.wait("uciok");
        for o in [format!("VariantPath value {}", env.variants), "UCI_Variant value kramnik".into(), "Threads value 1".into(), "Hash value 16".into()] {
            a.send(&format!("setoption name {o}"));
        }
        if let Some(e) = elo {
            a.send("setoption name UCI_LimitStrength value true");
            a.send(&format!("setoption name UCI_Elo value {e}"));
        }
        a.send("isready");
        a.wait("readyok");
        a
    }
    fn send(&mut self, s: &str) {
        writeln!(self.child.stdin.as_mut().unwrap(), "{s}").unwrap();
    }
    fn wait(&mut self, tok: &str) -> String {
        let mut l = String::new();
        loop {
            l.clear();
            assert!(self.out.read_line(&mut l).unwrap() > 0, "anchor ended");
            if l.starts_with(tok) {
                return l;
            }
        }
    }
    fn best(&mut self, moves: &[String]) -> String {
        self.send(&if moves.is_empty() { "position startpos".into() } else { format!("position startpos moves {}", moves.join(" ")) });
        self.send(&format!("go nodes {}", self.nodes));
        self.wait("bestmove").split_whitespace().nth(1).unwrap().to_string()
    }
    fn eval(&mut self, moves: &[String]) -> i32 {
        self.send(&if moves.is_empty() { "position startpos".into() } else { format!("position startpos moves {}", moves.join(" ")) });
        self.send(&format!("go nodes {}", self.nodes));
        let mut v = 0;
        loop {
            let mut l = String::new();
            assert!(self.out.read_line(&mut l).unwrap() > 0, "referee ended");
            if l.starts_with("bestmove") {
                return v;
            }
            let t: Vec<&str> = l.split_whitespace().collect();
            if let Some(i) = t.iter().position(|x| *x == "score") {
                let n: i32 = t[i + 2].parse().unwrap_or(0);
                v = if t[i + 1] == "mate" { if n > 0 { 1000 } else { -1000 } } else { n.clamp(-1000, 1000) };
            }
        }
    }
    fn new_game(&mut self) {
        self.send("ucinewgame");
        self.send("isready");
        self.wait("readyok");
    }
}

static CPL: [[std::sync::atomic::AtomicI64; 4]; 2] = [const { [const { std::sync::atomic::AtomicI64::new(0) }; 4] }; 2];
static SC: [std::sync::atomic::AtomicUsize; 7] = [const { std::sync::atomic::AtomicUsize::new(0) }; 7];

fn play(pe: &mut Player, an: &mut Player, start: &[String], persona_white: bool, mut rf: Option<&mut Anchor>) -> f64 {
    let (mut b, mut turn, mut ep, mut half) = (init_board(), Color::W, None, 0);
    let mut seen: HashMap<String, u32> = HashMap::new();
    let mut moves: Vec<String> = vec![];
    for u in start {
        let m = legal_moves(&b, turn, ep).into_iter().find(|m| &uci_of(m) == u).expect("book move");
        b = apply_move(&b, &m);
        ep = ep_after(&m);
        turn = turn.opp();
        moves.push(u.clone());
    }
    loop {
        let legal = legal_moves(&b, turn, ep);
        if legal.is_empty() {
            return if in_check(&b, turn) { if turn == Color::W { 0.0 } else { 1.0 } } else { 0.5 };
        }
        let k = pos_key(&b, turn, ep);
        *seen.entry(k.clone()).or_default() += 1;
        if insufficient_material(&b) || seen[&k] >= 3 || half >= 100 || moves.len() >= 400 {
            return 0.5;
        }
        let persona_moves = (turn == Color::W) == persona_white;
        let u = if persona_moves { pe.best(&moves) } else { an.best(&moves) };
        if let Some(r) = rf.as_deref_mut() {
            if moves.len() >= start.len() {
                let before = r.eval(&moves);
                let mut after_moves = moves.clone();
                after_moves.push(u.clone());
                let after = r.eval(&after_moves);
                let loss = (before + after).clamp(0, 1000) as i64;
                let side = if persona_moves { 0 } else { 1 };
                CPL[side][0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                CPL[side][1].fetch_add(loss, std::sync::atomic::Ordering::Relaxed);
                CPL[side][2].fetch_add((loss >= 200) as i64, std::sync::atomic::Ordering::Relaxed);
                CPL[side][3].fetch_add((loss >= 100) as i64, std::sync::atomic::Ordering::Relaxed);
            }
        }
        let m = legal.iter().find(|m| uci_of(m) == u).unwrap_or_else(|| panic!("illegal move {u}")).clone();
        if persona_moves {
            SC[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if let Some(v) = b[m.to as usize].filter(|_| m.kind == MoveKind::SelfCap) {
                let i = match v.kind { Kind::P => 1, Kind::N => 2, Kind::B => 3, Kind::R => 4, Kind::Q => 5, _ => 6 };
                SC[i].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
        half = if b[m.frm as usize].is_some_and(|p| p.kind == Kind::P) || m.kind != MoveKind::Move { 0 } else { half + 1 };
        b = apply_move(&b, &m);
        ep = ep_after(&m);
        turn = turn.opp();
        moves.push(u);
    }
}

fn make_player(spec: &str, env: &EngineEnv, seed: u64) -> (Player, String) {
    if let Some(n) = spec.strip_prefix("nodes:") {
        let n: u32 = n.parse().unwrap();
        return (Player::Anchor(Anchor::new(env, n, None)), format!("nodes {n}"));
    }
    if let Some(n) = spec.strip_prefix("elo:") {
        let e: u32 = n.parse().unwrap();
        let cap: u32 = std::env::var("ANCHOR_CAP").ok().and_then(|v| v.parse().ok()).unwrap_or(50000);
        return (Player::Anchor(Anchor::new(env, cap, Some(e))), format!("UCI_Elo {e}, nodes cap {cap}"));
    }
    let (name, over) = match spec.split_once('{') {
        Some((n, o)) => (n.trim(), o.trim_end_matches('}')),
        None => (spec.trim(), ""),
    };
    let roots = Roots { root: env.root.clone() };
    let mut p = by_name(&roots, &|| false).get(name).cloned().unwrap_or_else(|| panic!("no personality {name}"));
    for kv in over.split(',').filter(|s| !s.is_empty()) {
        let (k, v) = kv.split_once('=').unwrap();
        let vf: f64 = v.parse().unwrap_or(0.0);
        let vi = vf as i32;
        match k {
            "adjust" => p.adjust = vi,
            "randomness" => p.randomness = vi,
            "kansas" => p.kansas = vi,
            "noise" => p.noise = vi,
            "blunder" => p.blunder = vf,
            "reach" => p.reach = vi,
            "nodes" => p.nodes = vi,
            "attack" => p.attack = vi,
            "contempt" => p.contempt = vi,
            "look" => p.look = vi,
            "selfcap" => p.self_capture = vi,
            "selfsac" => p.self_capture_sac = vi,
            _ => panic!("unknown override {k}"),
        }
    }
    let leela = p.engine == kramnik::personalities::EngineKind::Leela;
    let desc = format!(
        "rating {}, nodes {}, randomness {}, noise {}, blunder {:.3}, kansas {}",
        p.rating, if leela { p.nodes as i64 } else { p.search_nodes() }, p.total_randomness(), p.search_noise(), p.blunder_rate(), p.kansas
    );
    let pl = if leela {
        Player::Leela(LeelaEngine::new(&p, Some(seed), env).unwrap())
    } else {
        Player::Pers(PersonalityEngine::new(&p, Some(seed), env).unwrap())
    };
    (pl, desc)
}

#[test]
fn persona_against_the_anchor() {
    let Ok(path) = std::env::var("PERSONA_OPENINGS") else { eprintln!("PERSONA_OPENINGS not set: skipped"); return };
    let starts: Vec<Vec<String>> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let name = std::env::var("PERSONA").unwrap_or_else(|_| "Daniel Park".into());
    let games: usize = std::env::var("PERSONA_GAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(24);
    let nodes: u32 = std::env::var("ANCHOR_NODES").ok().and_then(|v| v.parse().ok()).unwrap_or(128);
    let spec_b = std::env::var("PLAYER_B").unwrap_or_else(|_| format!("nodes:{nodes}"));
    let offset: usize = std::env::var("OPENING_OFFSET").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let seed: u64 = std::env::var("SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(11);
    let out_path = std::env::var("GAMES_OUT").ok();
    let env = EngineEnv::from_env();
    assert!(env.available(), "the engine: {}", env.binary);
    let (mut pe, da) = make_player(&name, &env, seed);
    let (mut an, db) = make_player(&spec_b, &env, seed + 1000);
    eprintln!("A {name}: {da}; B {spec_b}: {db}");
    let mut rf = std::env::var("REF_NODES").ok().and_then(|v| v.parse::<u32>().ok()).map(|n| Anchor::new(&env, n, None));
    let mut score = 0.0;
    for g in 0..games {
        pe.new_game();
        an.new_game();
        let start = &starts[(offset + g / 2) % starts.len()];
        let rw = play(&mut pe, &mut an, start, g % 2 == 0, rf.as_mut());
        let sa = if g % 2 == 0 { rw } else { 1.0 - rw };
        score += sa;
        if let Some(p) = &out_path {
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap();
            writeln!(f, "{{\"a\":{:?},\"b\":{:?},\"g\":{},\"a_white\":{},\"score_a\":{}}}", name, spec_b, offset * 2 + g, g % 2 == 0, sa).unwrap();
        }
    }
    let s = (score / games as f64).clamp(0.5 / games as f64, 1.0 - 0.5 / games as f64);
    let d = -400.0 * (1.0 / s - 1.0).log10();
    let sc: Vec<usize> = SC.iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed)).collect();
    eprintln!("SELFCAP {name}: {} moves; own pawns {}, knights {}, bishops {}, rooks {}, queens {}", sc[0], sc[1], sc[2], sc[3], sc[4], sc[5]);
    if rf.is_some() {
        for (side, who) in [(0, name.as_str()), (1, spec_b.as_str())] {
            let c: Vec<i64> = CPL[side].iter().map(|x| x.load(std::sync::atomic::Ordering::Relaxed)).collect();
            let n = c[0].max(1) as f64;
            eprintln!("CPL {who}: {} moves, average loss {:.0} cp, {:.1}% lose 100+, {:.1}% lose 200+ (a blunder every {:.0} moves), {:.2} blunders per 40 moves",
                c[0], c[1] as f64 / n, 100.0 * c[3] as f64 / n, 100.0 * c[2] as f64 / n, n / c[2].max(1) as f64, 40.0 * c[2] as f64 / n);
        }
    }
    eprintln!("RUST {name} vs {spec_b}: {score:.1} / {games} ({:.0}%), Elo vs B {d:+.0}", 100.0 * score / games as f64);
}
