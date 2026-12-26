// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use go::game::Game;
use go::score::NodeAnalysis;
use go::sgf::parse_sgf_bytes;

struct Lcg(i64);
impl Lcg {
    fn new(seed: i64) -> Lcg {
        Lcg(seed & 0x7FFF_FFFF)
    }
    fn next(&mut self) -> f64 {
        self.0 = (self.0 * 1103515245 + 12345) & 0x7FFF_FFFF;
        self.0 as f64 / 2147483648.0
    }
}

fn make_ownership(rng: &mut Lcg, n: usize) -> Vec<f64> {
    (0..n)
        .map(|_| {
            let r = rng.next();
            let v = rng.next() * 2.0 - 1.0;
            if r < 0.95 {
                if v >= 0.0 { 0.95 } else { -0.95 }
            } else if r < 0.985 {
                0.0
            } else {
                v
            }
        })
        .collect()
}

fn analysis(rng: &mut Lcg, n: usize, with_own: bool, with_score: bool) -> NodeAnalysis {
    let ownership = with_own.then(|| make_ownership(rng, n));
    let score_lead = with_score.then(|| ((rng.next() * 61.0) as i64 - 30) as f64 / 2.0);
    NodeAnalysis { ownership, score_lead }
}

#[test]
fn manual_score_matches_python() {
    let rows = common::golden("score.jsonl");
    let (mut compared, mut mism, mut own, mut fallback, mut none) = (0, 0, 0, 0, 0);
    let mut shown = 0;
    let mut cache: Option<(String, Game)> = None;
    for r in &rows {
        let f = r["f"].as_str().unwrap();
        if cache.as_ref().map(|c| c.0 != f).unwrap_or(true) {
            let g = Game::new(parse_sgf_bytes(&common::corpus_bytes(f)).unwrap()).unwrap();
            cache = Some((f.to_string(), g));
        }
        let g = &mut cache.as_mut().unwrap().1;
        let (fi, i) = (r["fi"].as_i64().unwrap(), r["i"].as_u64().unwrap() as usize);
        let (sx, sy) = g.board_size().unwrap();
        let n = (sx * sy) as usize;
        let mut rng = Lcg::new(fi * 100003 + i as i64);
        let mode = (rng.next() * 8.0) as i64;
        let cur = analysis(&mut rng, n, mode != 0, mode != 2 && mode != 3);
        let par = analysis(&mut rng, n, mode != 1, true);
        let id = g.tree.nodes_in_tree()[i];
        g.set_current_node(id).unwrap();
        let parent = g.tree.node(id).parent.map(|_| &par);
        let got = g.manual_score(&cur, parent);
        compared += 1;
        match &got {
            None => none += 1,
            Some(s) if s.ends_with('?') => fallback += 1,
            Some(_) => own += 1,
        }
        if got.as_deref() != r["s"].as_str() {
            mism += 1;
            if shown < 10 {
                eprintln!("MISMATCH {f} node {i} mode {mode}: rust {got:?} python {}", r["s"]);
                shown += 1;
            }
        }
    }
    eprintln!("score: {compared} compared ({own} territory, {fallback} lead fallback, {none} none), {mism} mismatches");
    assert_eq!(mism, 0);
    assert!(own > 100);
}
