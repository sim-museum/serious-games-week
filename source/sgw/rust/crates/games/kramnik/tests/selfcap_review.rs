// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_engine::UciProc;
use kramnik::kansas_core::find;
use kramnik::uci_engine::{AnalysisEngine, EngineEnv};
use kramnik::viewer::{Cursor, VMove, Viewer};
use kramnik::{from_fen, load_pgn, pgn_side_line, to_fen, uci_of, Color, Game, Mode, SideLine};

const START: &str = "N6k/6pp/8/6B1/4B3/5p2/7q/R3K3 w - - 0 1";
const MOVES: [&str; 2] = ["g5h6", "h2g2"];
const TEST: &str = "N6k/6pp/7B/8/4B3/5p2/6q1/R3K3 w - - 0 1";

fn game() -> Game {
    let (b, turn, ep, _, _) = from_fen(START).unwrap();
    let mut g = Game::from_position(Mode::Human, Color::W, b, turn, ep);
    for u in MOVES {
        let m = find(&g.board, g.turn, g.ep, u).unwrap();
        g.do_move(m);
    }
    assert_eq!(to_fen(&g.board, g.turn, g.ep, 0, 1), TEST);
    g
}

fn viewer(g: &Game) -> Viewer {
    let moves = g
        .history
        .iter()
        .enumerate()
        .map(|(i, h)| VMove {
            ply: i + 1,
            white: h.turn == Color::W,
            number: i / 2 + 1,
            san: h.san.clone(),
            mark: String::new(),
            class: String::new(),
            eval: String::new(),
            comment: String::new(),
            var: None,
            uci: uci_of(&h.m),
            fen_before: to_fen(&h.board, h.turn, h.ep, 0, 1),
            cp_before: 0,
            cp_after: 0,
            line: None,
        })
        .collect();
    Viewer { intro: String::new(), moves, own: None }
}

fn lines(env: &EngineEnv, variant: &str, fen: &str, nodes: u32) -> Vec<(String, String)> {
    let mut p = UciProc::spawn(&env.binary, &[], &env.extra_env).unwrap();
    for c in [
        "uci".to_string(),
        format!("setoption name VariantPath value {}", env.variants),
        format!("setoption name UCI_Variant value {variant}"),
        "setoption name Threads value 1".into(),
        "setoption name MultiPV value 2".into(),
        "ucinewgame".into(),
        "isready".into(),
    ] {
        p.send(&c).unwrap();
    }
    p.wait("readyok").unwrap();
    p.send(&format!("position fen {fen}")).unwrap();
    p.send(&format!("go nodes {nodes}")).unwrap();
    let mut best: Vec<(String, String)> = vec![(String::new(), String::new()); 2];
    while let Some(l) = p.read_line() {
        if l.starts_with("bestmove") {
            break;
        }
        let t: Vec<&str> = l.split_whitespace().collect();
        let (Some(k), Some(s), Some(pv)) = (t.iter().position(|x| *x == "multipv"), t.iter().position(|x| *x == "score"), t.iter().position(|x| *x == "pv")) else { continue };
        let i: usize = t[k + 1].parse().unwrap();
        best[i - 1] = (t[pv + 1].to_string(), format!("{} {}", t[s + 1], t[s + 2]));
    }
    p.quit(3);
    best
}

#[test]
fn the_review_engine_finds_the_only_good_self_capture() {
    let env = EngineEnv::from_env();
    if !env.available() {
        eprintln!("real engine not available; skipped");
        return;
    }
    let k = lines(&env, "kramnik", TEST, 200_000);
    assert_eq!(k[0], ("a1a8".to_string(), "mate 1".to_string()), "{k:?}");
    let cp: i32 = k[1].1.strip_prefix("cp ").expect("the next best is no mate").parse().unwrap();
    assert!(cp <= -250, "every other move loses: {k:?}");
    let c = lines(&env, "chess", TEST, 200_000);
    assert_ne!(c[0].0, "a1a8", "{c:?}");
    let mut e = AnalysisEngine::new(&env.binary, &env.variants, &env.extra_env).unwrap();
    let (res, _d, stopped) = e.search(TEST, 20_000, 1, &mut || false).unwrap();
    e.close();
    assert!(!stopped);
    assert_eq!(res[0].0.first().map(String::as_str), Some("a1a8"));
    assert_eq!(res[0].2, Some(1), "mate in one");
}

#[test]
fn the_engines_self_capture_goes_into_the_own_line_the_pgn_and_back() {
    let g = game();
    let mut v = viewer(&g);
    let to = v.play_engine(Cursor::Main(2), "a1a8", "+M1").expect("a legal self-capture");
    assert_eq!(to, Cursor::Own(1));
    let o = v.own.clone().unwrap();
    assert_eq!(o.texts, vec!["2. Rxa8#"]);
    assert_eq!(o.selfcaps, vec![true]);
    assert_eq!(o.engine, vec!["+M1"]);
    assert!(v.line_over(to), "mate: the line ends");
    let line = v.side_line().unwrap();
    assert_eq!(line, SideLine { ply: 2, ucis: vec!["a1a8".into()], engine: vec!["+M1".into()] });
    let pgn = g.pgn_with_line("W", "B", "local", "2026.12.14", Some(&line));
    assert!(pgn.contains(&format!("[FEN \"{START}\"]")) && pgn.contains("[SetUp \"1\"]"), "{pgn}");
    assert!(pgn.contains("1. Bh6 Qg2 ( {Own line} 1... Qg2 2. Rxa8# {engine +M1} ) *"), "{pgn}");
    let (g2, bad) = load_pgn(&pgn, None);
    assert_eq!(bad, None);
    assert_eq!(g2.history.iter().map(|h| uci_of(&h.m)).collect::<Vec<_>>(), MOVES);
    assert_eq!(g2.start_fen().as_deref(), Some(START));
    let back = pgn_side_line(&pgn, &g2).expect("the own line");
    assert_eq!(back, SideLine { ply: 1, ucis: vec!["h2g2".into(), "a1a8".into()], engine: vec![String::new(), "+M1".into()] });
    let mut v2 = viewer(&g2);
    assert_eq!(v2.restore_line(&back), Some(Cursor::Own(1)));
    assert_eq!(v2.own, v.own, "the viewer shows the same own line again");
    let mid = SideLine { ply: 1, ucis: vec!["h2h1".into()], engine: vec![String::new()] };
    let p2 = g.pgn_with_line("W", "B", "local", "2026.12.14", Some(&mid));
    assert!(p2.contains("1. Bh6 Qg2 ( {Own line} 1... Qh1+ ) *"), "{p2}");
    assert_eq!(pgn_side_line(&p2, &load_pgn(&p2, None).0), Some(mid));
    assert!(!g.pgn("W", "B", "local", "2026.12.14").contains('('));
    assert_eq!(pgn_side_line(&g.pgn("W", "B", "local", "2026.12.14"), &g2), None);
}

#[test]
fn a_self_capture_in_the_game_itself_is_saved_and_reloaded() {
    let mut g = game();
    let m = find(&g.board, g.turn, g.ep, "a1a8").unwrap();
    g.do_move(m);
    assert!(g.history.last().unwrap().self_cap);
    assert!(g.over.is_some(), "mate");
    let pgn = g.pgn("W", "B", "local", "2026.12.14");
    assert!(pgn.contains("2. Rxa8# 1-0"), "{pgn}");
    let (g2, bad) = load_pgn(&pgn, None);
    assert_eq!(bad, None);
    assert_eq!(g2.history.len(), 3);
    assert!(g2.history[2].self_cap && g2.history[2].san == "Rxa8#");
    assert_eq!(g2.board, g.board);
}

#[test]
fn a_set_up_position_with_black_to_move_is_numbered_from_black() {
    let (b, turn, ep, _, _) = from_fen("N6k/6pp/8/6B1/4B3/5p2/7q/R3K3 b - - 0 1").unwrap();
    let mut g = Game::from_position(Mode::Human, Color::W, b, turn, ep);
    for u in ["h2g2", "g5h6"] {
        let m = find(&g.board, g.turn, g.ep, u).unwrap();
        g.do_move(m);
    }
    let mut v = viewer(&g);
    v.moves[0].white = false;
    v.moves[1].white = true;
    v.moves[1].number = 2;
    assert_eq!(v.play(Cursor::Main(1), "a1a8"), Some(Cursor::Own(1)));
    assert_eq!(v.own.as_ref().unwrap().texts, vec!["2. Rxa8+"], "a self-capture with check (Kxg7 is open)");
    assert_eq!(v.play(Cursor::Main(0), "h2h1"), Some(Cursor::Own(1)));
    assert_eq!(v.own.as_ref().unwrap().texts, vec!["1... Qh1+"]);
    assert_eq!(v.play(Cursor::Own(1), "e1d2"), Some(Cursor::Own(2)));
    assert_eq!(v.own.as_ref().unwrap().texts, vec!["1... Qh1+", "2. Kd2"]);
    let l = v.side_line().unwrap();
    let pgn = g.pgn_with_line("W", "B", "local", "2026.12.14", Some(&l));
    assert!(pgn.contains("1... Qg2 ( {Own line} 1... Qh1+ 2. Kd2 ) 2. Bh6 *"), "{pgn}");
    let (g2, bad) = load_pgn(&pgn, None);
    assert_eq!(bad, None);
    assert_eq!(g2.history.len(), 2);
    assert_eq!(pgn_side_line(&pgn, &g2), Some(l));
}
