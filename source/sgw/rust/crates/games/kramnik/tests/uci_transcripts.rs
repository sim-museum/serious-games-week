// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::personalities::{self, EngineKind, Personality, Roots};
use kramnik::uci_engine::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").canonicalize().unwrap()
}
fn fake() -> String {
    repo().join("tools/kramnik/fake_uci.py").to_string_lossy().into_owned()
}
fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("kramnik_uci_test_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

fn py(mode: &str, name: &str, seed: u64, plies: usize, cm21: bool, log: &Path) -> Value {
    let _ = std::fs::remove_file(log);
    let mut c = Command::new("python3");
    c.arg(repo().join("tools/kramnik/drive_uci.py"))
        .args([mode, name, &seed.to_string(), &plies.to_string()])
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("SGW_OFF", "1")
        .env("KRAMNIK_ENGINE", fake())
        .env("KRAMNIK_LC0", fake())
        .env("KRAMNIK_LC0_BACKEND", "opencl")
        .env("FAKE_UCI_LOG", log);
    if cm21 {
        c.env("FAKE_UCI_CM21", "1");
    }
    let o = c.output().unwrap();
    assert!(o.status.success(), "python driver failed: {}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}

fn python_names() -> serde_json::Map<String, Value> {
    let o = Command::new("python3")
        .arg(repo().join("tools/kramnik/drive_uci.py"))
        .arg("names")
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("SGW_OFF", "1")
        .env("KRAMNIK_ENGINE", fake())
        .env("KRAMNIK_LC0", fake())
        .env("KRAMNIK_LC0_BACKEND", "opencl")
        .output()
        .unwrap();
    assert!(o.status.success(), "python driver failed: {}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice::<Value>(&o.stdout).unwrap().as_object().unwrap().clone()
}

fn env_for(log: &Path, cm21: bool) -> EngineEnv {
    let mut e = EngineEnv::from_env();
    e.binary = fake();
    e.extra_env = vec![("FAKE_UCI_LOG".into(), log.to_string_lossy().into_owned())];
    if cm21 {
        e.extra_env.push(("FAKE_UCI_CM21".into(), "1".into()));
    }
    e.lc0_override = Some((fake(), "opencl".into()));
    e
}

trait Chooser {
    fn ch(&mut self, moves: &[String], mt: Option<i64>, clock: Option<UciClock>) -> Option<String>;
    fn new_game(&mut self);
}
impl Chooser for PersonalityEngine {
    fn ch(&mut self, m: &[String], mt: Option<i64>, c: Option<UciClock>) -> Option<String> {
        self.choose(m, mt, c)
    }
    fn new_game(&mut self) {
        PersonalityEngine::new_game(self).unwrap();
    }
}
impl Chooser for LeelaEngine {
    fn ch(&mut self, m: &[String], mt: Option<i64>, c: Option<UciClock>) -> Option<String> {
        self.choose(m, mt, c)
    }
    fn new_game(&mut self) {
        LeelaEngine::new_game(self).unwrap();
    }
}

fn play(e: &mut dyn Chooser, plies: usize) -> Vec<String> {
    let mut moves: Vec<String> = vec![];
    for i in 0..plies {
        if i == 5 {
            e.new_game();
        }
        let u = match i % 3 {
            0 => e.ch(&moves, Some(500), None),
            1 => e.ch(
                &moves,
                None,
                Some(UciClock { wtime: 60000 - i as i64 * 100, btime: 59000, winc: 1000, binc: 1000 }),
            ),
            _ => e.ch(&moves, None, None),
        };
        match u {
            Some(u) => moves.push(u),
            None => break,
        }
    }
    moves
}

fn rust_run(mode: &str, p: &Personality, seed: u64, plies: usize, cm21: bool, log: &Path) -> Value {
    let _ = std::fs::remove_file(log);
    let env = env_for(log, cm21);
    if mode == "leela" {
        let mut e = LeelaEngine::new(p, Some(seed), &env).unwrap();
        let moves = play(&mut e, plies);
        e.close();
        json!({"moves": moves, "last_kansas": null})
    } else {
        let mut e = PersonalityEngine::new(p, Some(seed), &env).unwrap();
        let moves = play(&mut e, plies);
        let lk = e.last_kansas.clone();
        e.close();
        json!({"moves": moves, "last_kansas": lk})
    }
}

fn compare(mode: &str, name: &str, p: &Personality, seed: u64, plies: usize, cm21: bool) -> Result<usize, String> {
    let tag = format!("{mode}_{}_{cm21}", name.replace(' ', "_"));
    let (la, lb) = (scratch(&format!("{tag}.py.log")), scratch(&format!("{tag}.rs.log")));
    let a = py(mode, name, seed, plies, cm21, &la);
    let b = rust_run(mode, p, seed, plies, cm21, &lb);
    let (ta, tb) = (std::fs::read(&la).unwrap(), std::fs::read(&lb).unwrap());
    if ta != tb {
        return Err(format!("{tag}: stdin transcripts differ ({} vs {} bytes)", ta.len(), tb.len()));
    }
    if a["moves"] != b["moves"] {
        return Err(format!("{tag}: moves differ {} vs {}", a["moves"], b["moves"]));
    }
    if mode == "fsf" && a["last_kansas"] != b["last_kansas"] {
        return Err(format!("{tag}: last_kansas differ {} vs {}", a["last_kansas"], b["last_kansas"]));
    }
    let _ = std::fs::remove_file(&la);
    let _ = std::fs::remove_file(&lb);
    Ok(std::str::from_utf8(&ta).unwrap().lines().count())
}

fn par<T: Sync, R: Send>(items: &[T], f: impl Fn(usize, &T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let out = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..12 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                if i >= items.len() {
                    break;
                }
                let r = f(i, &items[i]);
                out.lock().unwrap().push((i, r));
            });
        }
    });
    let mut v = out.into_inner().unwrap();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

#[test]
fn personality_transcripts_identical() {
    kramnik::fixes::set_all(false);
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home("kramnik_uci_transcripts");
    });
    let roots = Roots::from_env();
    let gpu = || iq_engine::lc0::choose(&iq_engine::lc0::Paths::new(&roots.root)).on_gpu;
    let all = personalities::by_name(&roots, &gpu);
    let py_names = python_names();
    let (ps, skipped): (Vec<Personality>, Vec<Personality>) = all
        .values()
        .filter(|p| p.engine == EngineKind::Fsf)
        .cloned()
        .partition(|p| py_names.get(&p.name).and_then(Value::as_i64) == Some(p.rating as i64));
    for p in &skipped {
        assert_eq!(p.style, "steady all-round play", "{} ({}) is missing on the Python side", p.name, p.rating);
    }
    println!("{} generated club players only here, not compared: {:?}", skipped.len(), skipped.iter().map(|p| &p.name).collect::<Vec<_>>());
    assert!(ps.len() >= 30, "{}", ps.len());
    let cases: Vec<(usize, bool)> = (0..ps.len()).flat_map(|i| [(i, false), (i, true)]).collect();
    let res = par(&cases, |n, &(i, cm21)| compare("fsf", &ps[i].name, &ps[i], 1000 + n as u64, 14, cm21));
    let mut lines = 0;
    let mut bad = vec![];
    for r in res {
        match r {
            Ok(n) => lines += n,
            Err(e) => bad.push(e),
        }
    }
    println!("compared {} personality games ({} stdin lines)", cases.len(), lines);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn leela_transcripts_identical() {
    kramnik::fixes::set_all(false);
    let cases = [("L800", 800, 0), ("L1", 1, 30), ("L0", 0, 0)];
    for (name, nodes, rnd) in cases {
        let mut p = Personality::new(name, 2850, "leela test");
        p.engine = EngineKind::Leela;
        p.net = "/nets/test.pb.gz".into();
        p.nodes = nodes;
        p.randomness = rnd;
        let n = compare("leela", name, &p, 7, 9, false).unwrap();
        println!("leela {name}: {n} lines identical");
    }
}

#[test]
fn analysis_transcripts_identical() {
    kramnik::fixes::set_all(false);
    let (la, lb) = (scratch("an.py.log"), scratch("an.rs.log"));
    let a = py("analysis", "x", 0, 9, false, &la);
    let _ = std::fs::remove_file(&lb);
    use kramnik::rules::*;
    let (mut b, mut turn, mut ep) = (init_board(), Color::W, None);
    let mut hist = vec![];
    for i in 0..9usize {
        let ms = legal_moves(&b, turn, ep);
        let m = ms[(i * 7) % ms.len()];
        hist.push((b, turn, ep));
        b = apply_move(&b, &m);
        ep = ep_after(&m);
        turn = turn.opp();
    }
    let env = env_for(&lb, false);
    let mut ae = AnalysisEngine::new(&env.binary, &env.variants, &env.extra_env).unwrap();
    let mut got: Vec<Value> = vec![];
    let (res, depth, threat) = ae.position_job(&b, turn, ep, &mut || false).unwrap().unwrap();
    got.push(json!(["lines", 1, res.iter().map(|(pv, cp, mate)| json!([pv, cp, mate])).collect::<Vec<_>>(), depth]));
    let (u, c) = threat.unwrap();
    got.push(json!(["threat", 1, u, c]));
    for (ply, (hb, ht, he)) in hist.iter().take(3).enumerate() {
        if let Some(c) = ae.graph_job(hb, *ht, *he, &mut || false).unwrap() {
            got.push(json!(["graph", ply, c]));
        }
    }
    ae.close();
    let (ta, tb) = (std::fs::read(&la).unwrap(), std::fs::read(&lb).unwrap());
    assert_eq!(String::from_utf8_lossy(&ta), String::from_utf8_lossy(&tb));
    assert_eq!(a["got"], Value::Array(got));
    println!("analysis: {} lines identical", ta.iter().filter(|&&c| c == b'\n').count());
}

#[test]
fn crashed_engine_is_restarted() {
    let marker = scratch("crash.marker");
    let log = scratch("crash.log");
    let _ = std::fs::remove_file(&marker);
    let _ = std::fs::remove_file(&log);
    let mut env = env_for(&log, false);
    env.extra_env.push(("FAKE_UCI_CRASH_ONCE".into(), marker.to_string_lossy().into_owned()));
    let p = Personality::new("Lucas Novak", 2850, "x");
    let mut e = PersonalityEngine::new(&p, Some(1), &env).unwrap();
    let u = e.choose(&[], Some(100), None);
    assert!(u.is_some(), "no move after the restart");
    assert_eq!(e.restarts, 1);
    e.close();
    let t = std::fs::read_to_string(&log).unwrap();
    assert_eq!(t.lines().filter(|l| *l == "isready").count(), 2, "{t}");
}
