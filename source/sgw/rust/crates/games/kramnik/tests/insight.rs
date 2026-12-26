// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use common::*;
use kramnik::insight as I;
use kramnik::kansas_core as K;
use kramnik::rules::*;
use kramnik::{Game, Mode, from_fen};
use serde_json::{Value, json};

fn move_json(m: &Option<Move>) -> Value {
    match m {
        None => Value::Null,
        Some(m) => json!([m.frm, m.to, m.kind.name(), m.promo.map(|k| k.ch().to_string())]),
    }
}

fn components(fen: &str) -> Vec<Value> {
    let (b, turn, ep, ..) = from_fen(fen).unwrap();
    let fs = I::features(&b, turn);
    let rows = I::rows(&fs);
    let rows_j: Vec<Value> = rows.iter().map(|r| json!([r.key, r.label, r.white, r.black, r.edge])).collect();
    let mut ov = serde_json::Map::new();
    for r in &rows {
        let (z, ar) = I::overlay(&fs, r.key);
        ov.insert(r.key.to_string(), json!([I::zones_json(&z), ar.iter().map(|a| json!([a.0, a.1, a.2, a.3])).collect::<Vec<_>>()]));
    }
    let th = legal_moves(&b, turn.opp(), None).into_iter().next();
    let mine = legal_moves(&b, turn, ep);
    let bm = mine.iter().find(|m| m.kind == MoveKind::SelfCap).or(mine.first()).copied();
    let mut ids = vec![];
    for best in [None, bm] {
        for thr in [None, th] {
            ids.push(Value::Array(I::ideas(&b, &fs, best.as_ref(), thr.as_ref()).iter().map(|i| i.to_json()).collect()));
        }
    }
    let mut ucis: Vec<String> = mine.iter().take(5).map(kramnik::uci_of).collect();
    ucis.push("e1e3".into());
    ucis.push("zz".into());
    let mo: Vec<Value> = ucis.iter().map(|u| move_json(&I::move_of(&b, turn, ep, u))).collect();
    vec![fs.to_json(), Value::Array(rows_j), Value::Object(ov), Value::Array(ids), json!(I::fen(&b, turn, ep)), Value::Array(mo)]
}

#[test]
fn insight_identical() {
    kramnik::fixes::set_all(false);
    let (mut n, mut bad) = (0, vec![]);
    for r in records("insight.jsonl") {
        let fen = r["fen"].as_str().unwrap();
        let c = components(fen);
        n += 1;
        let hs: Vec<Value> = c.iter().map(|v| json!(sha(v))).collect();
        if sha(&Value::Array(hs)) != r["h"].as_str().unwrap() {
            let names = ["features", "rows", "overlay", "ideas", "fen", "move_of"];
            let which = r.get("full").map(|f| names.iter().zip(&c).filter(|(nm, v)| !num_eq(&f[**nm], v)).map(|(nm, _)| *nm).collect::<Vec<_>>());
            bad.push(format!("{fen} {which:?}"));
        }
        if let Some(f) = r.get("full") {
            let names = ["features", "rows", "overlay", "ideas", "fen", "move_of"];
            for (nm, v) in names.iter().zip(&c) {
                n += 1;
                if !num_eq(&f[*nm], v) {
                    bad.push(format!("{fen} full {nm}"));
                }
            }
        }
    }
    println!("insight: {n} comparisons, {} mismatches", bad.len());
    assert!(bad.is_empty(), "{} mismatches, first: {:?}", bad.len(), &bad[..bad.len().min(5)]);
}

fn sq(s: &str) -> usize {
    (8 - (s.as_bytes()[1] - b'0') as usize) * 8 + (s.as_bytes()[0] - b'a') as usize
}

fn play(sans: &str) -> Game {
    let mut g = Game::new(Mode::Human, Color::W);
    for san in sans.split_whitespace() {
        let m = g.move_from_san(san).unwrap();
        g.do_move(m);
    }
    g
}

#[test]
fn python_test_fixtures() {
    kramnik::fixes::set_all(false);
    let fs = I::features(&init_board(), Color::W);
    assert_eq!(fs.w.material, fs.b.material);
    assert_eq!(fs.w.undeveloped.len(), 4);
    assert_eq!(fs.phase, "opening");
    assert!(I::rows(&fs).iter().all(|r| ["", "w", "b"].contains(&r.edge)));
    let mut b: Board = [None; 64];
    for (c, k, s) in [("w", Kind::K, "g1"), ("b", Kind::K, "g8"), ("w", Kind::P, "a2"), ("w", Kind::P, "c3"), ("w", Kind::P, "d4"), ("b", Kind::P, "d5"), ("b", Kind::P, "f6"), ("b", Kind::P, "f7"), ("w", Kind::P, "h2")] {
        b[sq(s)] = Some(Piece { color: if c == "w" { Color::W } else { Color::B }, kind: k });
    }
    let fs = I::features(&b, Color::W);
    assert!(fs.w.isolated.contains(&sq("a2")) && fs.w.passed.contains(&sq("a2")));
    let mut d = fs.b.doubled.clone();
    d.sort();
    assert_eq!(d, { let mut e = vec![sq("f6"), sq("f7")]; e.sort(); e });
    assert_eq!(fs.phase, "endgame");
    let titles: Vec<String> = I::ideas(&b, &fs, None, None).into_iter().map(|i| i.title).collect();
    assert!(titles.iter().any(|t| t.contains("passed")), "{titles:?}");
    assert!(titles.iter().any(|t| t.to_lowercase().contains("king")), "{titles:?}");
    let g = play("e4 e5 Nf3 Nc6 Bc4 Nd4");
    let fs = I::features(&g.board, g.turn);
    let ideas = I::ideas(&g.board, &fs, None, None);
    assert!(!ideas.is_empty());
    assert!(ideas.iter().all(|i| I::SOURCES.iter().any(|(k, _)| *k == i.source)));
    let g = play("e4 c5");
    assert_eq!(I::fen(&g.board, g.turn, g.ep), "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w - c6 0 1");
    let m = I::move_of(&g.board, g.turn, g.ep, "g1f3").unwrap();
    assert_eq!((sqname(m.frm as usize), sqname(m.to as usize)), ("g1".to_string(), "f3".to_string()));
    assert!(I::move_of(&g.board, g.turn, g.ep, "e1e3").is_none());
    let g = play("e4 e5 Nf3 d6 d4 Bg4 dxe5 Bxf3 Qxf3 dxe5 Bc4 Nf6");
    let fs = I::features(&g.board, g.turn);
    for r in I::rows(&fs) {
        let (z, _) = I::overlay(&fs, r.key);
        assert!(z.keys().all(|&s| s < 64), "{}", r.key);
    }
    let _ = K::CAP;
}
