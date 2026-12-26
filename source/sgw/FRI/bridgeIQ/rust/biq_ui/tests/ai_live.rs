// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Game, Settings};
use biq_core::models::*;
use biq_ui::ai::{self, Ai, FinishedBoard, Outcome};
use biq_ui::paths;
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn main() {
    biq_ui::testenv::isolate();
    if std::env::var("BIQ_AI_LIVE").as_deref() != Ok("1") {
        println!("ai_live: skipped (set BIQ_AI_LIVE=1 to ask the real local model)");
        return;
    }
    unsafe {
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("BIQ_LOG_DIR", std::env::temp_dir().join(format!("biq_ai_live_{}", std::process::id())));
    }
    let env = paths::find_env().expect("engine environment (data folder and libdds)");
    let settings = Settings::default();
    settings.apply_process();
    let mut board = BoardState { board_number: 1, dealer: NORTH, vulnerability: Some(Vulnerability::None), ..Default::default() };
    for (i, h) in "Q953.85.J532.T42 2.Q7642.A8.AK763 AKJ4.KT9.K76.J98 T876.AJ3.QT94.Q5".split_whitespace().enumerate() {
        board.hands[i] = Hand::from_pbn(h);
    }
    let mut g = Game::from_board(board);
    g.play_all_computer(&env, &settings).expect("the deal was played");
    let fin = FinishedBoard::from_game(&g);
    println!("ai_live: contract {:?}, declarer tricks {}, N-S score {}", fin.contract.map(|c| c.to_str()), fin.declarer_tricks, fin.ns_score);
    let a = Ai::new(iq_llm::Config::load().with_backend(iq_llm::Backend::Local));
    let (tx, rx) = mpsc::channel();
    let t0 = Instant::now();
    let _h = a.run(ai::analysis_job(env.clone(), settings.clone(), fin, None, None), |_| {}, move |o| {
        let _ = tx.send(o);
    });
    let code = match rx.recv_timeout(Duration::from_secs(900)) {
        Ok(Outcome::Answer { text, attempts }) => {
            println!("ai_live: ANSWER after {attempts} ask(s) in {:.0} s\n{text}", t0.elapsed().as_secs_f64());
            0
        }
        Ok(Outcome::NoModel(w)) => {
            println!("ai_live: NO MODEL in {:.1} s: {w}", t0.elapsed().as_secs_f64());
            2
        }
        Ok(Outcome::Failed(w)) => {
            println!("ai_live: FAILED in {:.0} s: {w}", t0.elapsed().as_secs_f64());
            1
        }
        Ok(Outcome::Cancelled) => 1,
        Err(_) => {
            println!("ai_live: no outcome in 900 s");
            1
        }
    };
    biq_core::game::exit_clean(code);
}
