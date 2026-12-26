// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod pgn_fixture;

use std::collections::HashMap;

use kramnik::personalities::{by_name, Roots, LOOK_PLIES};
use kramnik::pyrandom::PyRandom;
use kramnik::rules::*;
use kramnik::uci_engine::{guarded_choice, verbose_policy, EngineEnv, LeelaEngine};
use kramnik::{from_fen, uci_of};

fn pick(fen: &str, policy: &[(&str, f64)], randomness: i32, seed: u128) -> String {
    let (b, turn, ep, ..) = from_fen(fen).unwrap();
    let pol: HashMap<String, f64> = policy.iter().map(|(u, p)| (u.to_string(), *p)).collect();
    guarded_choice(&b, turn, ep, &pol, policy[0].0, LOOK_PLIES, randomness, 0, 0, &mut PyRandom::new(seed)).unwrap()
}

#[test]
fn the_pick_does_not_hang_what_the_network_likes_to_hang() {
    let fen = "rnbqkbnr/ppp2ppp/4p3/3p4/8/8/PPP1PPPP/RNBQKBNR w - - 0 3";
    for seed in 0..20 {
        let u = pick(fen, &[("d1d5", 0.95), ("b1c3", 0.03), ("g1f3", 0.02)], 65, seed);
        assert_ne!(u, "d1d5", "Qxd5 drops the queen to ...exd5");
    }
    let fen = "rnbqkbnr/pppp1ppp/8/4p3/8/5N2/PPPPPPPP/RNBQKB1R w - - 0 2";
    for seed in 0..20 {
        let u = pick(fen, &[("f3d4", 0.9), ("f3e5", 0.05), ("d2d4", 0.05)], 65, seed);
        assert_ne!(u, "f3d4", "Nd4 drops the knight to ...exd4");
    }
    let fen = "7k/8/6K1/8/8/8/8/R7 w - - 0 1";
    for seed in 0..10 {
        assert_eq!(pick(fen, &[("g6f6", 0.9), ("a1a8", 0.1)], 65, seed), "a1a8");
    }
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w - - 0 1";
    assert_eq!(pick(fen, &[("e2e4", 0.6), ("d2d4", 0.4)], 0, 1), "e2e4");
}

#[test]
fn the_self_capture_preference_stays_inside_the_guard() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w - - 0 1";
    let (b, turn, ep, ..) = from_fen(fen).unwrap();
    let pol: HashMap<String, f64> = [("e2e4", 0.6), ("d2d4", 0.4)].iter().map(|(u, p)| (u.to_string(), *p)).collect();
    let own_targets = |u: &str| {
        let m = legal_moves(&b, turn, ep).into_iter().find(|m| uci_of(m) == u).unwrap();
        (m.kind == MoveKind::SelfCap).then(|| b[m.to as usize].unwrap().kind)
    };
    let mut taken = 0;
    for seed in 0..40 {
        let u = guarded_choice(&b, turn, ep, &pol, "e2e4", LOOK_PLIES, 65, 100, 0, &mut PyRandom::new(seed)).unwrap();
        assert_eq!(own_targets(&u), Some(Kind::P), "{u}: a pawn self-capture every time, never a piece");
        let u = guarded_choice(&b, turn, ep, &pol, "e2e4", LOOK_PLIES, 65, 0, 0, &mut PyRandom::new(seed)).unwrap();
        assert!(own_targets(&u).is_none(), "{u}: no preference, the network's move");
        let u = guarded_choice(&b, turn, ep, &pol, "e2e4", LOOK_PLIES, 65, 50, 0, &mut PyRandom::new(seed)).unwrap();
        taken += own_targets(&u).is_some() as i32;
    }
    assert!((10..=30).contains(&taken), "about half at 50%: {taken} of 40");
}

#[test]
fn a_sacrifice_gives_up_one_man_for_a_gain() {
    use kramnik::personalities::{LOOK_MARGIN, SAC_SLACK, SAC_VICTIMS};
    use kramnik::search::{look_ahead, self_capture_gain, val};
    let pol: HashMap<String, f64> = HashMap::new();
    let (mut positions, mut sacs, mut gains) = (0, 0, [0; 3]);
    for f in [pgn_fixture::po_game(), pgn_fixture::po_game_1214()] {
        let ucis: Vec<String> = f.moves.iter().map(|m| m.uci.clone()).collect();
        for i in 0..ucis.len() {
            let pos = kramnik::kansas_core::replay_start(&ucis[..i]).unwrap();
            let (b, turn, ep) = (pos.board, pos.turn, pos.ep);
            positions += 1;
            for seed in 0..2u128 {
                let plain = guarded_choice(&b, turn, ep, &pol, "", LOOK_PLIES, 65, 0, 0, &mut PyRandom::new(seed)).unwrap();
                let u = guarded_choice(&b, turn, ep, &pol, "", LOOK_PLIES, 65, 0, 100, &mut PyRandom::new(seed)).unwrap();
                if u == plain {
                    continue;
                }
                let scored = look_ahead(&b, turn, ep, LOOK_PLIES);
                let best = scored.iter().map(|x| x.1).fold(f64::NEG_INFINITY, f64::max);
                let (m, v) = scored.iter().find(|(m, _)| uci_of(m) == u).unwrap();
                assert_eq!(m.kind, MoveKind::SelfCap, "{u}: only a self-capture");
                let victim = b[m.to as usize].unwrap().kind;
                assert!(SAC_VICTIMS.contains(&victim), "{u}: never the queen");
                let loss = best - v;
                assert!(loss > LOOK_MARGIN && loss <= val(victim) as f64 + SAC_SLACK, "{u}: loses {loss} with a {victim:?}");
                let g = self_capture_gain(&b, turn, ep, m).expect("a gain");
                gains[g as usize] += 1;
                sacs += 1;
            }
        }
    }
    eprintln!("{sacs} sacrifices in {positions} positions x 2 seeds; check, tempo, lines: {gains:?}");
    assert!(sacs > 0, "the PO's games offer some");
    let fen = "4k3/8/8/8/8/8/8/R1N1K3 w - - 0 1";
    let (b, turn, ep, ..) = from_fen(fen).unwrap();
    let rxc1 = legal_moves(&b, turn, ep).into_iter().find(|m| uci_of(m) == "a1c1").unwrap();
    assert_eq!(rxc1.kind, MoveKind::SelfCap);
    assert_eq!(self_capture_gain(&b, turn, ep, &rxc1), None, "Rxc1 takes the knight for nothing");
    let fen = "4k3/8/8/8/8/8/4N3/4R1K1 w - - 0 1";
    let (b, turn, ep, ..) = from_fen(fen).unwrap();
    let rxe2 = legal_moves(&b, turn, ep).into_iter().find(|m| uci_of(m) == "e1e2").unwrap();
    assert_eq!(self_capture_gain(&b, turn, ep, &rxe2), Some(kramnik::search::SacGain::Check));
}

#[test]
fn lc0_policy_lines_are_read() {
    let l = "info string e8f7  (107 ) N:       0 (+ 0) (P:  0.01%) (WL:  -.-----) (D: -.---) (M:  -.-) (Q: -0.14144)";
    assert_eq!(verbose_policy(l), Some(("e8f7".to_string(), 0.0001)));
    assert_eq!(verbose_policy("info string node  ( 0) N: 1 (P: 100.00%)"), None);
    assert_eq!(verbose_policy("info depth 1"), None);
}

#[test]
fn hanging_pieces_on_real_positions() {
    if std::env::var_os("LOOK_CHECK").is_none() {
        eprintln!("LOOK_CHECK not set: skipped");
        return;
    }
    let env = EngineEnv::from_env();
    let roots = Roots { root: env.root.clone() };
    let people = by_name(&roots, &|| false);
    let mut lines: Vec<Vec<String>> = vec![];
    for f in [pgn_fixture::po_game(), pgn_fixture::po_game_1214()] {
        let ucis: Vec<String> = f.moves.iter().map(|m| m.uci.clone()).collect();
        for i in 0..ucis.len() {
            lines.push(ucis[..i].to_vec());
        }
    }
    let tries: usize = std::env::var("LOOK_TRIES").ok().and_then(|v| v.parse().ok()).unwrap_or(4);
    let k7 = |name: &str| match name {
        "Leela 1150" => 70,
        "Leela 1370" => 65,
        "Leela 1650" => 12,
        "Leela 1910" => 8,
        _ => 0,
    };
    let raised = |name: &str| match name {
        "Leela 1150" => 400,
        "Leela 1370" => 140,
        "Leela 1650" => 75,
        "Leela 1910" => 50,
        "Maia 1100" => 250,
        _ => 140,
    };
    for name in ["Leela 1150", "Leela 1370", "Leela 1650", "Leela 1910", "Maia 1100", "Maia 1300"] {
        let Some(p) = people.get(name).cloned() else { continue };
        let ways = std::env::var("LOOK_WAYS").unwrap_or_else(|_| "lc0 alone,56ec257,now".into());
        for way in ["lc0 alone", "56ec257", "now"].into_iter().filter(|w| ways.split(',').any(|x| x.trim() == *w)) {
            let mut q = p.clone();
            match way {
                "lc0 alone" => (q.look, q.randomness, q.self_capture) = (0, k7(name), 0),
                "56ec257" => (q.look, q.randomness, q.self_capture) = (LOOK_PLIES, raised(name), 0),
                _ => {}
            }
            let mut e = LeelaEngine::new(&q, Some(7), &env).unwrap();
            let (mut n, mut drops, mut own) = (0, 0, 0);
            for moves in &lines {
                let pos = kramnik::kansas_core::replay_start(moves).unwrap();
                let deep = kramnik::search::look_ahead(&pos.board, pos.turn, pos.ep, 3);
                let best = deep.iter().map(|x| x.1).fold(f64::NEG_INFINITY, f64::max);
                for _ in 0..tries {
                    let Some(u) = e.choose(moves, None, None) else { continue };
                    let hit = deep.iter().find(|(m, _)| uci_of(m) == u);
                    let v = hit.map_or(best, |x| x.1);
                    n += 1;
                    if v < best - 200.0 {
                        drops += 1;
                    }
                    if hit.is_some_and(|(m, _)| m.kind == MoveKind::SelfCap) {
                        own += 1;
                    }
                }
            }
            e.close();
            println!(
                "{name:<12} {way:<9} (look {}, temperature {:.2}, self-capture {}%): {drops} of {n} moves drop 2 pawns or more ({:.1}%), {own} self-captures ({:.1}%)",
                q.look, q.randomness as f64 / 100.0, q.self_capture,
                100.0 * drops as f64 / n.max(1) as f64, 100.0 * own as f64 / n.max(1) as f64
            );
        }
    }
    let _ = Color::W;
}

#[test]
fn every_one_node_network_opponent_looks_ahead() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../WED/kramnikChess");
    if !root.join("engine/nets").exists() {
        eprintln!("no networks: skipped");
        return;
    }
    let roots = Roots { root };
    let people = kramnik::personalities::roster(&roots, &|| false);
    let mut looked: Vec<(String, i32, i32)> = vec![];
    for p in &people {
        if p.engine == kramnik::personalities::EngineKind::Leela && p.nodes == 1 {
            assert_eq!(p.look, LOOK_PLIES, "{}", p.name);
            looked.push((p.name.clone(), p.rating, p.randomness));
        } else {
            assert_eq!(p.look, 0, "{}", p.name);
        }
        if p.look == 0 && p.engine == kramnik::personalities::EngineKind::Leela {
            assert!(p.nodes >= 16, "{} searches", p.name);
        }
    }
    looked.sort_by_key(|x| x.1);
    println!("{looked:?}");
    assert!(looked.iter().any(|x| x.0 == "Cindy Lam" && x.2 == 65), "{looked:?}");
}
