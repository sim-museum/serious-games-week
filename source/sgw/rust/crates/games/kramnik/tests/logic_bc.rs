// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use indexmap::IndexMap;
use kramnik::ai::{Book, book};
use kramnik::cmbook;
use kramnik::kansas_core as K;
use kramnik::openings;
use kramnik::rules::*;
use kramnik::tournament::{self, Format, Tournament};
use kramnik::{Game, Mode, uci_of};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn tools() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tools/kramnik")
}
fn records(name: &str) -> Vec<Value> {
    std::fs::read_to_string(tools().join(name)).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

fn veq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| veq(p, q)),
        (Value::Object(x), Value::Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| veq(v, w))),
        _ => a == b,
    }
}

struct Tally {
    n: usize,
    bad: usize,
    msgs: Vec<String>,
}
impl Tally {
    fn check(&mut self, what: &str, a: &Value, b: &Value) {
        self.n += 1;
        if !veq(a, b) {
            self.bad += 1;
            if self.msgs.len() < 12 {
                let (a, b) = (a.to_string(), b.to_string());
                self.msgs.push(format!("{what}: python {} rust {}", &a[..a.len().min(300)], &b[..b.len().min(300)]));
            }
        }
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xedb8_8320 } else { c >> 1 };
        }
    }
    !c
}

fn cc(s: &str) -> Color {
    if s == "w" { Color::W } else { Color::B }
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("kramnik_bc_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn book_from(v: &Value) -> Book {
    v.as_object()
        .unwrap()
        .iter()
        .map(|(k, d)| (k.clone(), d.as_object().unwrap().iter().map(|(m, n)| (m.clone(), n.as_i64().unwrap())).collect()))
        .collect()
}

fn book_json(b: &Option<Book>) -> Value {
    match b {
        None => Value::Null,
        Some(b) => Value::Object(b.iter().map(|(k, d)| (k.clone(), Value::Object(d.iter().map(|(m, n)| (m.clone(), json!(n))).collect()))).collect()),
    }
}

fn stats_json(s: &[(String, i64, f64)]) -> Value {
    json!(s.iter().map(|(m, n, p)| json!([m, n, p])).collect::<Vec<_>>())
}

#[test]
fn logic_b_identical() {
    kramnik::fixes::set_all(false);
    let mut t = Tally { n: 0, bad: 0, msgs: vec![] };
    let dir = tmp("b");
    for r in records("logic_b.jsonl") {
        match r["t"].as_str().unwrap() {
            "book" => {
                let sans: Vec<String> = r["sans"].as_array().unwrap().iter().map(|s| s.as_str().unwrap().into()).collect();
                let mem0: IndexMap<String, String> =
                    r["mem0"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().into())).collect();
                let mp = dir.join("kramnikChess").join("bookmem.json");
                let _ = std::fs::remove_file(&mp);
                let mut g = Game::with_seed(Mode::Ai, Color::W, r["seed"].as_u64().unwrap() as u128, mem0, Some(mp.clone()));
                for s in &sans {
                    let m = g.move_from_san(s).expect("replay san");
                    g.do_move(m);
                }
                if !r["opp_book"].is_null() {
                    g.ai.opp_book = Some(book_from(&r["opp_book"]));
                }
                t.check("stats", &r["stats"], &stats_json(&g.book_stats(None)));
                for sp in r["stats_ply"].as_array().unwrap() {
                    let ply = sp[0].as_u64().unwrap() as usize;
                    t.check(&format!("stats[{ply}]"), &sp[1], &stats_json(&g.book_stats(Some(ply))));
                }
                let hints: Vec<String> = g.book_hints().iter().map(uci_of).collect();
                t.check("hints", &r["hints"], &json!(hints));
                let mut calls = vec![];
                for _ in 0..3 {
                    let m = g.book_move();
                    let mem: serde_json::Map<String, Value> = g.ai.book_mem.iter().map(|(k, v)| (k.clone(), json!(v))).collect();
                    calls.push(json!([m.as_ref().map(uci_of), mem]));
                }
                t.check("book_move calls", &r["calls"], &Value::Array(calls));
                t.check("mem file", &r["mem_text"], &json!(std::fs::read_to_string(&mp).ok()));
                if !r["line"].is_null() {
                    let key = sans.join(" ");
                    let mut first: Vec<&String> = book()[&key].keys().collect();
                    first.sort();
                    let mv = openings::line(&g.board, g.turn, g.ep, &key, first[0], 5);
                    let lj = |mv: &Vec<(Move, String)>| json!(mv.iter().map(|(m, s)| json!([uci_of(m), s])).collect::<Vec<_>>());
                    let ranked: Vec<Value> = openings::ranked(&g.book_stats(None)).iter().map(|(a, b, c, d)| json!([a, b, c, d])).collect();
                    let mv2 = openings::line(&g.board, g.turn, g.ep, &key, first[0], 12);
                    t.check("line", &r["line"], &json!([lj(&mv), openings::line_text(&mv, sans.len()), ranked, lj(&mv2)]));
                }
            }
            "obk" => {
                let data = std::fs::read(tools().join("obk").join(r["file"].as_str().unwrap())).unwrap();
                let f = r["file"].as_str().unwrap();
                t.check(&format!("{f} book"), &r["book"], &book_json(&cmbook::read_obk(&data, 24)));
                t.check(&format!("{f} book12"), &r["book12"], &book_json(&cmbook::read_obk(&data, 12)));
                if r["comments"] != json!("error") {
                    let got = cmbook::read_comments(&data, 24).map(|m| {
                        Value::Object(m.into_iter().map(|(k, c)| (k, json!({"eco": c.eco, "name": c.name, "text": c.text,
                            "squares": c.squares, "arrows": c.arrows.iter().map(|a| json!([a.0, a.1])).collect::<Vec<_>>()}))).collect())
                    });
                    t.check(&format!("{f} comments"), &r["comments"], &got.unwrap_or(Value::Null));
                }
            }
            "find" => {
                let d = tmp("find");
                std::fs::create_dir_all(d.join("Data").join("Opening Books")).unwrap();
                std::fs::write(d.join("Data").join("Opening Books").join("AbC.OBK"), b"").unwrap();
                let got: Vec<String> = ["abc.obk", "ABC.OBK", "x.obk", ""]
                    .iter()
                    .map(|n| cmbook::find_book(&d, n).and_then(|p| p.file_name().map(|f| f.to_string_lossy().into_owned())).unwrap_or_default())
                    .collect();
                t.check("find_book", &r["found"], &json!(got));
            }
            o => panic!("{o}"),
        }
    }
    println!("logic_b: {} comparisons, {} mismatches", t.n, t.bad);
    assert_eq!(t.bad, 0, "{}", t.msgs.join("\n"));
}

struct Scripted(String);
impl Scripted {
    fn choose(&self, moves: &[String]) -> Option<String> {
        let p = K::replay_start(moves).unwrap();
        let legal = legal_moves(&p.board, p.turn, p.ep);
        let h = crc32(format!("{}{}", self.0, moves.join(" ")).as_bytes());
        if h % 97 == 0 {
            return None;
        }
        if h % 89 == 0 {
            return Some("a1a1".into());
        }
        Some(uci_of(&legal[h as usize % legal.len()]))
    }
}

#[test]
fn logic_c_identical() {
    kramnik::fixes::set_all(false);
    let mut t = Tally { n: 0, bad: 0, msgs: vec![] };
    for r in records("logic_c.jsonl") {
        match r["t"].as_str().unwrap() {
            "tourney" => {
                let players: Vec<(String, i64)> =
                    r["players"].as_array().unwrap().iter().map(|p| (p[0].as_str().unwrap().into(), p[1].as_i64().unwrap())).collect();
                let kind = if r["kind"] == "rr" { Format::Rr } else { Format::Swiss };
                let seed = r["seed"].as_u64().unwrap();
                let mut tr = Tournament::new(&players, kind, r["rounds"].as_u64().map(|x| x as usize), r["double"].as_bool().unwrap(),
                    r["rated"].as_bool().unwrap(), Some(seed as u128), r["human"].as_str().map(String::from));
                t.check("n_rounds", &r["n_rounds"], &json!(tr.n_rounds));
                let mut log = vec![];
                while let Some(pairs) = tr.pair_next() {
                    let rd = tr.rounds.len() - 1;
                    for (w, b) in tr.pending(None) {
                        let h = crc32(format!("{rd}|{w}|{}", b.as_deref().unwrap_or("None")).as_bytes());
                        tr.record(rd, &w, b.as_deref(), [1.0, 0.5, 0.0][h as usize % 3]);
                    }
                    let ct: serde_json::Map<String, Value> = tr.crosstable().into_iter().map(|(p, d)| (p, Value::Object(d.into_iter().map(|(o, v)| (o, json!(v))).collect()))).collect();
                    log.push(json!([pairs.iter().map(|(w, b)| json!([w, b])).collect::<Vec<_>>(),
                        tr.standings().iter().map(|(p, a, b)| json!([p, a, b])).collect::<Vec<_>>(), tr.finished(), ct]));
                }
                t.check("tourney log", &r["log"], &Value::Array(log));
                let text = kramnik::pyjson::dumps(&tr.to_dict(Some(json!({"seed": seed, "note": "é"}))), None);
                t.check("tourney text", &r["text"], &json!(text));
                let (t2, _) = Tournament::from_dict(&serde_json::from_str(&text).unwrap());
                t.check("after_load", &r["after_load"], &json!(t2.standings().iter().map(|(p, a, b)| json!([p, a, b])).collect::<Vec<_>>()));
                t.check("finished", &r["finished"], &json!(tr.finished()));
                let go: Vec<Value> = players.iter().map(|(p, _)| json!(tr.games_of(p).iter().map(|(a, b, c)| json!([a, b, c])).collect::<Vec<_>>())).collect();
                t.check("games_of", &r["games_of"], &Value::Array(go));
            }
            "playout" => {
                let (w, b) = (Scripted(r["ws"].as_str().unwrap().into()), Scripted(r["bs"].as_str().unwrap().into()));
                let s = tournament::play_out(&mut |m| w.choose(m), &mut |m| b.choose(m), r["max_plies"].as_u64().unwrap() as usize);
                t.check("playout", &r["score"], &json!(s));
            }
            "decide" => {
                let mode = match r["mode"].as_str().unwrap() {
                    "ai" => Mode::Ai,
                    "self" => Mode::SelfPlay,
                    _ => Mode::Human,
                };
                let mut g = Game::with_seed(mode, Color::W, 1, IndexMap::new(), None);
                for u in r["ucis"].as_array().unwrap() {
                    let m = K::find(&g.board, g.turn, g.ep, u.as_str().unwrap()).expect("replay");
                    g.do_move(m);
                }
                g.ai.offers_count = r["offers"]["count"].as_i64().unwrap();
                g.ai.offers_last_ply = r["offers"]["last_ply"].as_i64().unwrap();
                g.half = r["half"].as_u64().unwrap() as u32;
                for c in r["calls"].as_array().unwrap() {
                    let m = K::find(&g.board, g.turn, g.ep, c[0].as_str().unwrap()).unwrap();
                    let v = c[1].as_i64().map(|x| x as i32);
                    t.check("offers_draw", &c[2], &json!(g.ai_offers_draw(&m, v)));
                    t.check("accepts_draw", &c[3], &json!(g.ai_accepts_draw(v)));
                }
                g.ai.hopeless = [r["hopeless0"][0].as_i64().unwrap() as i32, r["hopeless0"][1].as_i64().unwrap() as i32];
                for c in r["resign"].as_array().unwrap() {
                    let res = g.ai_resigns(c[0].as_i64().map(|x| x as i32), c[1].as_bool().unwrap());
                    t.check("resigns", &json!([c[2], c[3], c[4]]), &json!([res, g.ai.hopeless[0], g.ai.hopeless[1]]));
                }
                t.check("material", &r["material"], &json!([g.material_balance(Some(Color::W)), g.material_balance(Some(Color::B)), g.material_balance(None)]));
                t.check("can_mate", &r["can_mate"], &json!([g.can_mate(Color::W), g.can_mate(Color::B)]));
                let _ = cc("w");
            }
            o => panic!("{o}"),
        }
    }
    println!("logic_c: {} comparisons, {} mismatches", t.n, t.bad);
    assert_eq!(t.bad, 0, "{}", t.msgs.join("\n"));
}
