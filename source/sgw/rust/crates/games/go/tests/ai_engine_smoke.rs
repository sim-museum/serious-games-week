// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::ai::*;
use go::ai_constants::*;
use go::game::Game;
use go::katago::*;
use go::query::{EngineConfig, QueryOptions};
use go::sgf::parse_sgf_bytes;
use iq_common::pyrandom::PyRandom;
use std::time::{Duration, Instant};

#[test]
fn real_katago_strategies_return_legal_moves() {
    let base = "/home/user/sgw/THU";
    let exe = format!("{base}/katago-cpu/katago");
    let model = format!("{base}/katago/main_model.bin.gz");
    let cfgsrc = format!("{base}/katago/analysis_example.cfg");
    let human = format!("{base}/katago/b18c384nbt-humanv0.bin.gz");
    if !std::path::Path::new(&exe).exists() || !std::path::Path::new(&model).exists() || !std::path::Path::new(&cfgsrc).exists() {
        eprintln!("SKIP: KataGo CPU build not found");
        return;
    }
    let dir = std::env::temp_dir().join(format!("go_ai_smoke_{}", std::process::id()));
    std::fs::create_dir_all(dir.join("home")).unwrap();
    let cfgtxt = std::fs::read_to_string(&cfgsrc).unwrap().replace("logDir = analysis_logs", &format!("logDir = {}/logs", dir.display()));
    std::fs::write(dir.join("analysis.cfg"), cfgtxt).unwrap();
    let human_model = std::path::Path::new(&human).exists().then_some(human.as_str());
    let command = KataGoCommand::local(&exe, &model, &dir.join("analysis.cfg").to_string_lossy(), human_model, &dir.join("home").to_string_lossy());
    let cfg = EngineConfig { max_visits: 8, fast_visits: Some(4), max_time: 8.0, wide_root_noise: 0.04, enable_ownership: true, base_priority: 0 };
    let engine = KataGoEngine::new(command, cfg).unwrap();

    let mut game = Game::new(parse_sgf_bytes(&common::corpus_bytes("repo/tests_data_ogs.sgf")).unwrap()).unwrap();
    let nodes: Vec<usize> = game.tree.nodes_in_tree().into_iter().take(30).collect();
    let cn = nodes[24];
    game.set_current_node(cn).unwrap();
    assert!(engine.request_analysis(&mut game.tree, cn, &QueryOptions::default()).unwrap());

    let mut rng = PyRandom::new(2026);
    let mut played = 0;
    let t0 = Instant::now();
    for strat in AI_STRATEGIES.iter().copied().chain([AI_SETTLE_STONES]) {
        if strat == AI_PRO && human_model.is_none() || strat == AI_HUMAN && human_model.is_none() {
            continue;
        }
        let mut settings = default_settings(strat).unwrap_or_default();
        if strat == AI_PRO {
            settings = default_settings(AI_PRO).unwrap();
        }
        if strat == AI_SETTLE_STONES {
            settings = default_settings(AI_SIMPLE_OWNERSHIP).unwrap();
        }
        game.set_current_node(cn).unwrap();
        let mut be = EngineBackend::new(&engine);
        let res = generate_ai_move(&mut game, strat, &settings, &mut rng, &mut be);
        let Some((d, node)) = res.unwrap_or_else(|e| panic!("{strat}: {e}")) else { panic!("{strat}: discarded") };
        let node = node.unwrap_or_else(|| panic!("{strat}: game moved on"));
        let mv = game.tree.single_move(node).unwrap().unwrap();
        assert_eq!(mv.coords, d.mv.coords, "{strat}");
        assert_eq!(game.tree.nodes[node].ai_thoughts, d.thoughts);
        assert!(!d.thoughts.is_empty(), "{strat}");
        eprintln!("{strat}: {} | {}", d.mv.gtp(), d.thoughts.lines().next().unwrap_or("").chars().take(110).collect::<String>());
        played += 1;
        assert!(t0.elapsed() < Duration::from_secs(600));
    }
    assert!(played >= 16, "played {played}");
    engine.shutdown();
}
