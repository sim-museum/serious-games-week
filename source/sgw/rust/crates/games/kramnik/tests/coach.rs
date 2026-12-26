// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use indexmap::IndexMap;
use kramnik::coach as C;
use kramnik::rules::*;
use kramnik::uci_engine::EngineEnv;
use kramnik::{from_fen, uci_of};
use serde_json::{Value, json};

fn pairs(m: &IndexMap<usize, &'static str>) -> Value {
    Value::Array(m.iter().map(|(k, v)| json!([k, v])).collect())
}

fn arrows(v: Vec<(usize, usize, &'static str, &'static str)>) -> Value {
    Value::Array(v.into_iter().map(|a| json!([a.0, a.1, a.2, a.3])).collect())
}

fn components(fen: &str) -> Vec<Value> {
    let (b, turn, ep, ..) = from_fen(fen).unwrap();
    let moves = legal_moves(&b, turn, ep);
    let z = C::zones(&b, turn, ep, &moves);
    let nz = C::naive_zones(&b, turn, &moves);
    let outc: Vec<i32> = moves.iter().map(|m| C::move_outcome(&b, turn, ep, m)).collect();
    let first = moves.first().map(|m| m.frm);
    let sel: Vec<Move> = moves.iter().filter(|m| Some(m.frm) == first).copied().collect();
    let zs = C::zones(&b, turn, ep, &sel);
    let cu = json!({
        "all": arrows(C::cues(&b, turn, ep, &C::CUES)),
        "capture": arrows(C::cues(&b, turn, ep, &["capture"])),
        "pin": arrows(C::cues(&b, turn, ep, &["pin"])),
        "check": arrows(C::cues(&b, turn, ep, &["check"])),
    });
    let other = arrows(C::cues(&b, turn.opp(), None, &C::CUES));
    vec![pairs(&z), pairs(&nz), json!(outc), pairs(&zs), cu, other, pairs(&C::pawn_hints(&b)), pairs(&C::coverage(&b, turn))]
}

fn fake_env(log: &std::path::Path) -> EngineEnv {
    let mut env = EngineEnv::new(std::path::PathBuf::from("/nonexistent"));
    env.binary = tools("fake_uci.py").to_string_lossy().into_owned();
    env.variants = "kramnik.ini".into();
    env.extra_env = vec![("FAKE_UCI_LOG".into(), log.to_string_lossy().into_owned())];
    env
}

fn temp_log(tag: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("kr-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_file(&p);
    p
}

#[test]
fn coach_identical() {
    kramnik::fixes::set_all(false);
    let (mut n, mut bad) = (0, vec![]);
    let names = ["zones", "naive", "outcomes", "sel", "cues", "other", "hints", "cover"];
    let games: Vec<Value> = records("corpus.jsonl").into_iter().filter(|r| r["t"] == "game").collect();
    for r in records("coach.jsonl") {
        match r["t"].as_str().unwrap() {
            "pos" => {
                let fen = r["fen"].as_str().unwrap();
                let c = components(fen);
                n += 1;
                let hs: Vec<Value> = c.iter().map(|v| json!(sha(v))).collect();
                if sha(&Value::Array(hs)) != r["h"].as_str().unwrap() {
                    let which = r.get("full").map(|f| names.iter().zip(&c).filter(|(nm, v)| !num_eq(&f[**nm], v)).map(|(nm, _)| *nm).collect::<Vec<_>>());
                    bad.push(format!("{fen} {which:?}"));
                }
                if let Some(f) = r.get("full") {
                    for (nm, v) in names.iter().zip(&c) {
                        n += 1;
                        if !num_eq(&f[*nm], v) {
                            bad.push(format!("{fen} full {nm}"));
                        }
                    }
                }
            }
            "alert" => {
                for g in r["grid"].as_array().unwrap() {
                    n += 1;
                    let got = C::alert(g[0].as_str().unwrap(), g[1].as_str().unwrap(), g[2].as_i64().unwrap() as i32, g[3].as_i64().unwrap() as i32, g[4].as_i64().unwrap() as i32, g[5].as_bool().unwrap());
                    if json!(got) != g[6] {
                        bad.push(format!("alert {g}: rust {got}"));
                    }
                }
            }
            "prober" => {
                let log = temp_log("coach");
                let env = fake_env(&log);
                let mut p = C::Prober::new(&env.binary, &env.variants, 1234, &env.extra_env).unwrap();
                let mut res = vec![];
                for g in games.iter().take(6) {
                    let ucis: Vec<String> = g["ucis"].as_array().unwrap().iter().map(|u| u.as_str().unwrap().to_string()).collect();
                    for k in [0usize, 1, 2, 5, 9, 14, 20] {
                        if k <= ucis.len() {
                            let (m, s) = p.probe(&ucis[..k]).unwrap();
                            res.push(json!([m, s]));
                        }
                    }
                }
                p.close();
                n += 1;
                if r["results"] != Value::Array(res.clone()) {
                    bad.push("prober results".to_string());
                }
                n += 1;
                let got: Vec<String> = std::fs::read_to_string(&log).unwrap().lines().map(String::from).collect();
                let want: Vec<String> = r["log"].as_array().unwrap().iter().map(|l| l.as_str().unwrap().to_string()).collect();
                if got != want {
                    bad.push("prober engine log".to_string());
                }
                n += res.len();
            }
            t => panic!("{t}"),
        }
    }
    println!("coach: {n} comparisons, {} mismatches", bad.len());
    assert!(bad.is_empty(), "{} mismatches, first: {:?}", bad.len(), &bad[..bad.len().min(5)]);
}

fn sq(name: &str) -> usize {
    (8 - (name.as_bytes()[1] - b'0') as usize) * 8 + (name.as_bytes()[0] - b'a') as usize
}

fn board(pieces: &[(&str, &str)]) -> Board {
    let mut b: Board = [None; 64];
    for (name, p) in pieces {
        let color = if p.starts_with('w') { Color::W } else { Color::B };
        b[sq(name)] = Some(Piece { color, kind: Kind::from_ch(p.chars().nth(1).unwrap()).unwrap() });
    }
    b
}

fn moves_of(b: &Board, turn: Color, frm: &str) -> Vec<Move> {
    legal_moves(b, turn, None).into_iter().filter(|m| m.frm as usize == sq(frm)).collect()
}

fn arrow_set(b: &Board, turn: Color, kinds: &[&str]) -> Vec<(String, String, &'static str, &'static str)> {
    C::cues(b, turn, None, kinds).into_iter().map(|(f, t, k, w)| (sqname(f), sqname(t), k, w)).collect()
}

fn has(a: &[(String, String, &'static str, &'static str)], f: &str, t: &str, k: &'static str, w: &'static str) -> bool {
    a.iter().any(|x| x.0 == f && x.1 == t && x.2 == k && x.3 == w)
}

#[test]
fn python_test_fixtures() {
    kramnik::fixes::set_all(false);
    let w = Color::W;
    let b = board(&[("e1", "wk"), ("e8", "bk"), ("b1", "wn"), ("b2", "wp"), ("d2", "wp"), ("a5", "bb")]);
    let ms = moves_of(&b, w, "b1");
    let (z, naive) = (C::zones(&b, w, None, &ms), C::naive_zones(&b, w, &ms));
    assert_eq!(naive[&sq("c3")], "danger");
    assert_eq!(z[&sq("c3")], "safe");
    assert_eq!(z[&sq("a3")], "safe");
    let mut b = board(&[("e1", "wk"), ("e8", "bk"), ("b1", "wn"), ("d6", "bp")]);
    b[sq("d3")] = Some(Piece { color: w, kind: Kind::N });
    let z = C::zones(&b, w, None, &moves_of(&b, w, "d3"));
    assert_eq!((z[&sq("c5")], z[&sq("e5")], z[&sq("f4")]), ("danger", "danger", "safe"));
    let b = board(&[("e1", "wk"), ("e8", "bk"), ("c3", "wn"), ("d5", "bq"), ("e6", "bp")]);
    let z = C::zones(&b, w, None, &moves_of(&b, w, "c3"));
    assert_eq!(z[&sq("d5")], "safe");
    let m = *moves_of(&b, w, "c3").iter().find(|m| m.to as usize == sq("d5")).unwrap();
    assert_eq!(C::move_outcome(&b, w, None, &m), 6);
    let b = board(&[("e1", "wk"), ("e8", "bk"), ("d1", "wq"), ("d5", "bp"), ("e6", "bp")]);
    assert_eq!(C::zones(&b, w, None, &moves_of(&b, w, "d1"))[&sq("d5")], "danger");
    let b = board(&[("e1", "wk"), ("e8", "bk"), ("c3", "wn"), ("d5", "wp")]);
    let m = *moves_of(&b, w, "c3").iter().find(|m| m.to as usize == sq("d5")).unwrap();
    assert_eq!(m.kind, MoveKind::SelfCap);
    assert_eq!(C::zones(&b, w, None, &[m])[&sq("d5")], "safe");
    let a = |e, p, bf, af, th, fo| C::alert(e, p, bf, af, th, fo);
    assert_eq!(a("e2e4", "e2e4", 20, -400, 300, false), 0);
    assert_eq!(a("e2e4", "d2d4", 20, -400, 300, false), 420);
    assert_eq!(a("e2e4", "d2d4", 20, -200, 300, false), 0);
    assert_eq!(a("e2e4", "d2d4", 20, -200, 150, false), 220);
    assert_eq!(a("e2e4", "d2d4", 700, 100, 300, false), 0);
    assert_eq!(a("e2e4", "d2d4", 20, -400, 300, true), 0);
    let b = board(&[("e1", "wk"), ("h8", "bk"), ("d1", "wr"), ("d5", "bn"), ("c3", "wn"), ("b5", "bn"), ("a6", "bp")]);
    let ar = arrow_set(&b, w, &["capture"]);
    assert!(has(&ar, "d1", "d5", "capture", "fat") && has(&ar, "c3", "b5", "capture", "thin"));
    let mut b = board(&[("g1", "wk"), ("h8", "bk"), ("e4", "wn"), ("f3", "wp"), ("e8", "br")]);
    b[sq("f5")] = Some(Piece { color: w, kind: Kind::K });
    b[sq("g1")] = None;
    let ar = arrow_set(&b, w, &["capture"]);
    assert!(has(&ar, "f3", "e4", "defend", "thin") && has(&ar, "f5", "e4", "defend", "thin"));
    let b = board(&[("g1", "wk"), ("g8", "bk"), ("f7", "bp"), ("g7", "bp"), ("h7", "bp"), ("d1", "wr")]);
    assert!(has(&arrow_set(&b, w, &["check"]), "d1", "d8", "check", "thin"));
    let b = board(&[("f6", "wk"), ("h8", "bk"), ("g1", "wq")]);
    assert!(has(&arrow_set(&b, w, &["check"]), "g1", "g7", "check", "fat"));
    let mut b = board(&[("a1", "wk"), ("e8", "bk"), ("d7", "bn"), ("f1", "wb"), ("b1", "wr"), ("e4", "bq"), ("h4", "br"), ("a3", "wp")]);
    let ar = arrow_set(&b, w, &["pin"]);
    assert!(has(&ar, "f1", "b5", "pin", "thin") && has(&ar, "b1", "b4", "pin", "thin"));
    b[sq("a3")] = None;
    assert!(!has(&arrow_set(&b, w, &["pin"]), "b1", "b4", "pin", "thin"));
    let b = board(&[("g1", "wk"), ("e8", "bk"), ("a1", "wr"), ("a5", "bp"), ("a8", "br"), ("d1", "wr"), ("d5", "bn"), ("e6", "bq")]);
    let ar = arrow_set(&b, w, &["capture", "pin"]);
    assert!(!ar.iter().any(|x| x.0 == "a1" && x.2 == "pin"));
    assert!(!has(&ar, "d1", "d5", "capture", "thin"));
    let b = board(&[("e1", "wk"), ("e8", "bk"), ("a2", "wp"), ("d5", "wp"), ("c4", "wp"), ("h7", "bp"), ("c7", "bp")]);
    let h: std::collections::HashMap<String, &str> = C::pawn_hints(&b).into_iter().map(|(k, v)| (sqname(k), v)).collect();
    assert_eq!((h["a2"], h["c7"], h["h7"]), ("both", "isolated", "both"));
    assert!(!h.contains_key("c4") && !h.contains_key("d5"));
    let b = board(&[("e4", "wk"), ("e6", "bk"), ("a1", "wr"), ("h8", "br")]);
    let c: std::collections::HashMap<String, &str> = C::coverage(&b, w).into_iter().map(|(k, v)| (sqname(k), v)).collect();
    assert_eq!((c["a4"], c["h4"], c["a8"], c["h1"]), ("own", "opp", "contested", "contested"));
    let b = board(&[("h1", "wk"), ("h8", "bk"), ("d1", "wr"), ("d5", "bq")]);
    assert!(has(&arrow_set(&b, Color::B, &["capture"]), "d5", "d1", "capture", "fat"));
    let _ = uci_of;
}
