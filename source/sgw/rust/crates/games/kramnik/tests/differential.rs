// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use kramnik::*;
use serde_json::Value;

fn corpus() -> Vec<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tools/kramnik/corpus.jsonl");
    std::fs::read_to_string(p)
        .expect("corpus.jsonl")
        .lines()
        .map(|l| serde_json::from_str(l).expect("json"))
        .collect()
}

fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}

#[derive(Default)]
struct Stats {
    positions: usize,
    moves: usize,
    games: usize,
    plies: usize,
    perft: usize,
    mismatches: usize,
}

impl Stats {
    fn bad(&mut self, what: String) {
        self.mismatches += 1;
        if self.mismatches <= 20 {
            eprintln!("MISMATCH {what}");
        }
    }
}

fn check_pos(r: &Value, st: &mut Stats) {
    let src = s(&r["src"]);
    let fen = s(&r["fen"]);
    let (b, turn, ep, half, full) = from_fen(fen).unwrap();
    st.positions += 1;
    if to_fen(&b, turn, ep, half, full) != fen {
        st.bad(format!("{src} fen roundtrip {fen}"));
    }
    let legal = legal_moves(&b, turn, ep);
    let order: Vec<String> = r["order"].as_array().unwrap().iter().map(|x| s(x).to_string()).collect();
    let mine: Vec<String> = legal.iter().map(uci_of).collect();
    if mine != order {
        st.bad(format!("{src} generation order {fen}\n  rust {mine:?}\n  py   {order:?}"));
        return;
    }
    let mut rows: Vec<(String, String, String, String)> = legal
        .iter()
        .map(|m| {
            let nb = apply_move(&b, m);
            let h2 = if b[m.frm as usize].unwrap().kind == Kind::P || m.kind != MoveKind::Move { 0 } else { half + 1 };
            let f2 = full + (turn == Color::B) as u32;
            (uci_of(m), san_of(&b, m, ep), m.kind.name().to_string(), to_fen(&nb, turn.opp(), m.dbl, h2, f2))
        })
        .collect();
    rows.sort();
    let want = r["moves"].as_array().unwrap();
    if rows.len() != want.len() {
        st.bad(format!("{src} move count"));
        return;
    }
    for (row, w) in rows.iter().zip(want) {
        st.moves += 1;
        let w = w.as_array().unwrap();
        if row.0 != s(&w[0]) || row.1 != s(&w[1]) || row.2 != s(&w[2]) || row.3 != s(&w[3]) {
            st.bad(format!("{src} {fen}\n  rust {row:?}\n  py   {w:?}"));
        }
    }
    if in_check(&b, turn) != r["check"].as_bool().unwrap() {
        st.bad(format!("{src} check flag"));
    }
    let g = Game::from_position(Mode::Human, Color::W, b, turn, ep);
    let status = g.over.as_ref().map(|o| o.status()).unwrap_or_else(|| "none".into());
    if status != s(&r["status"]) {
        st.bad(format!("{src} status {status} vs {}", s(&r["status"])));
    }
}

fn check_game(r: &Value, st: &mut Stats) {
    let id = r["id"].as_i64().unwrap();
    st.games += 1;
    let ucis = r["ucis"].as_array().unwrap();
    let sans = r["sans"].as_array().unwrap();
    let stats = r["stats"].as_array().unwrap();
    let fens = r["fens"].as_array().unwrap();
    let mut g = Game::new(Mode::Human, Color::W);
    let (mut half, mut full) = (0u32, 1u32);
    for (i, u) in ucis.iter().enumerate() {
        st.plies += 1;
        if current(&g, half, full) != s(&fens[i]) {
            st.bad(format!("game {id} ply {i} fen"));
            return;
        }
        let Some(m) = g.legal().into_iter().find(|m| uci_of(m) == s(u)) else {
            st.bad(format!("game {id} ply {i}: move {} not legal", s(u)));
            return;
        };
        half = if g.board[m.frm as usize].unwrap().kind == Kind::P || m.kind != MoveKind::Move { 0 } else { half + 1 };
        full += (g.turn == Color::B) as u32;
        let san = g.do_move(m);
        if san != s(&sans[i]) {
            st.bad(format!("game {id} ply {i} san {san} vs {}", s(&sans[i])));
        }
        let status = g.over.as_ref().map(|o| o.status()).unwrap_or_else(|| "none".into());
        if status != s(&stats[i]) {
            st.bad(format!("game {id} ply {i} status {status} vs {}", s(&stats[i])));
        }
    }
    if current(&g, half, full) != s(fens.last().unwrap()) {
        st.bad(format!("game {id} final fen"));
    }
    if g.result_str() != s(&r["result"]) {
        st.bad(format!("game {id} result"));
    }
    let pgn = g.pgn("W", "B", "site", "2000.01.01");
    let body = pgn.split_once("\n\n").unwrap().1;
    if body != s(&r["movetext"]) {
        st.bad(format!("game {id} movetext"));
    }
    let (g2, stop) = load_pgn(&pgn, None);
    let f2 = to_fen(&g2.board, g2.turn, g2.ep, 0, 1);
    let st2 = g2.over.as_ref().map(|o| o.status()).unwrap_or_else(|| "none".into());
    if f2 != s(&r["pgn_final_fen"])
        || stop != r["pgn_stop"].as_str().map(String::from)
        || st2 != s(&r["pgn_status"])
        || g2.history.len() as u64 != r["pgn_len"].as_u64().unwrap()
    {
        st.bad(format!("game {id} load_pgn"));
    }
    if let Some(bad) = r.get("bad_pgn") {
        let (g3, stop3) = load_pgn(s(bad), None);
        if stop3 != r["bad_stop"].as_str().map(String::from) || g3.history.len() as u64 != r["bad_len"].as_u64().unwrap() {
            st.bad(format!("game {id} bad load_pgn {stop3:?}"));
        }
    }
}

fn current(g: &Game, half: u32, full: u32) -> String {
    to_fen(&g.board, g.turn, g.ep, half, full)
}

fn check_perft(r: &Value, st: &mut Stats) {
    let (b, turn, ep, _, _) = from_fen(s(&r["fen"])).unwrap();
    for (i, c) in r["counts"].as_array().unwrap().iter().enumerate() {
        st.perft += 1;
        let n = perft(&b, turn, ep, i as u32 + 1);
        if n != c.as_u64().unwrap() {
            st.bad(format!("perft {} depth {} rust {n} py {c}", s(&r["src"]), i + 1));
        }
    }
}

#[test]
fn matches_python_corpus() {
    kramnik::fixes::set_all(false);
    let mut st = Stats::default();
    let recs = corpus();
    for r in &recs {
        match s(&r["t"]) {
            "pos" => check_pos(r, &mut st),
            "game" => check_game(r, &mut st),
            "perft" => check_perft(r, &mut st),
            t => panic!("unknown record {t}"),
        }
    }
    eprintln!(
        "RESULT positions={} moves={} games={} plies={} perft_counts={} mismatches={}",
        st.positions, st.moves, st.games, st.plies, st.perft, st.mismatches
    );
    assert_eq!(st.mismatches, 0);
}
