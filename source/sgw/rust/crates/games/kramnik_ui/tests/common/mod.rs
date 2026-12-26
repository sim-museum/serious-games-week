// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use kramnik::personalities::EngineKind;
use kramnik::uci_engine::EngineEnv;
use kramnik_ui::App;
use kramnik_ui::play::find_root;

pub fn temp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("kramnik_ui_test_{}_{}_{}", tag, std::process::id(), Instant::now().elapsed().as_nanos()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub fn app_with_engines(tag: &str) -> (App, PathBuf) {
    let dir = temp_dir(tag);
    let mut a = App::new();
    a.set_data_dir(&dir);
    a.configure_engines(EngineEnv::new(find_root()));
    (a, dir)
}

pub fn weakest_fsf(a: &App) -> usize {
    a.people
        .iter()
        .enumerate()
        .filter(|(_, p)| matches!(p.engine, EngineKind::Fsf))
        .min_by_key(|(_, p)| p.rating)
        .map(|(i, _)| i)
        .expect("a Fairy-Stockfish personality")
}

pub fn wait_for(a: &mut App, secs: u64, what: &str, mut cond: impl FnMut(&App) -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !cond(a) {
        assert!(Instant::now() < end, "timed out waiting for {what}");
        a.pump();
        std::thread::sleep(Duration::from_millis(15));
    }
}

pub fn assert_history_legal(a: &App) {
    for (i, h) in a.game.history.iter().enumerate() {
        let legal = kramnik::legal_moves(&h.board, h.turn, h.ep);
        assert!(legal.iter().any(|m| m.frm == h.m.frm && m.to == h.m.to && m.promo == h.m.promo), "ply {} ({}) is not legal", i + 1, h.san);
    }
}
