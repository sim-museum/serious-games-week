// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![cfg(feature = "match")]
use vu_sim::match_::consts::DT;
use vu_sim::match_::{Match, Phase};

#[derive(Default, Debug, Clone, Copy)]
struct Tally {
    throws: usize,
    catches: usize,
    points: usize,
    holds: usize,
    deep: usize,
}

impl Tally {
    fn add(&mut self, o: Tally) {
        self.throws += o.throws;
        self.catches += o.catches;
        self.points += o.points;
        self.holds += o.holds;
        self.deep += o.deep;
    }
    fn comp(&self) -> f64 {
        100.0 * self.catches as f64 / self.throws.max(1) as f64
    }
    fn line(&self) -> String {
        let pp = self.points.max(1) as f64;
        format!(
            "throws {:5} | completion {:5.1}% | turnovers/point {:4.2} | holds {:5.1}% | deep cuts/point {:4.2} | points {}",
            self.throws,
            self.comp(),
            (self.throws - self.catches) as f64 / pp,
            100.0 * self.holds as f64 / pp,
            self.deep as f64 / pp,
            self.points
        )
    }
}

fn run(seed: i64, pickup: bool, secs: f64, on: bool) -> Tally {
    let mut m = Match::new(seed, -1);
    m.async_ai = false;
    m.cont_cuts = true;
    m.set_qualities(on);
    if pickup {
        m.start_pickup(false);
    }
    let mut t = Tally::default();
    let mut was = m.phase;
    let mut score = (m.score[0], m.score[1]);
    let mut recv: Option<i64> = None;
    let mut thrower_team = -1;
    let mut thrower = None;
    let mut cutting = vec![false; m.pl.len()];
    for _ in 0..(secs / DT) as usize {
        if m.phase == Phase::OVER {
            break;
        }
        let holder0 = m.holder;
        m.step(DT);
        let ph = m.phase;
        if recv.is_none() && ph == Phase::HOLD && !m.is_pull {
            recv = Some(m.offence);
        }
        if was == Phase::HOLD && ph == Phase::FLIGHT && !m.is_pull {
            t.throws += 1;
            thrower = holder0;
            thrower_team = m.offence;
        }
        if was == Phase::FLIGHT && ph != Phase::FLIGHT && thrower.is_some() {
            if let Some(h) = m.holder {
                if m.pl[h].team == thrower_team && Some(h) != thrower {
                    t.catches += 1;
                }
            }
            thrower = None;
        }
        for p in 0..m.pl.len() {
            let deep = m.pl[p].role == "cut"
                && m.pl[p].team == m.offence
                && (m.pl[p].goal.x - m.pl[p].pos.x) as f64 * m.dir[m.offence as usize] as f64 >= 15.0;
            if deep && !cutting[p] {
                t.deep += 1;
            }
            cutting[p] = deep;
        }
        let now = (m.score[0], m.score[1]);
        if now != score {
            t.points += 1;
            let scorer = if now.0 > score.0 { 0 } else { 1 };
            if recv == Some(scorer) {
                t.holds += 1;
            }
            score = now;
            recv = None;
        }
        was = ph;
    }
    t
}

fn compare(seeds: i64, secs: f64) -> Vec<(Tally, Tally)> {
    let mut out = vec![];
    for pickup in [false, true] {
        let (mut off, mut on) = (Tally::default(), Tally::default());
        for s in 0..seeds {
            off.add(run(1000 + s, pickup, secs, false));
            on.add(run(1000 + s, pickup, secs, true));
        }
        let mode = if pickup { "pickup" } else { "match " };
        println!("{mode} qualities off: {}", off.line());
        println!("{mode} qualities on : {}", on.line());
        out.push((off, on));
    }
    out
}

#[test]
fn qualities_keep_the_game_near_its_balance() {
    let r = compare(1, 120.0);
    for (off, on) in r {
        assert!(on.throws > 10, "{}", on.line());
        assert!(on.comp() > 60.0 && off.comp() > 60.0, "{} vs {}", on.line(), off.line());
    }
}

#[test]
#[ignore]
fn qualities_balance_long() {
    let seeds = std::env::var("QB_SEEDS").ok().and_then(|v| v.parse().ok()).unwrap_or(8);
    let secs = std::env::var("QB_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(600.0);
    compare(seeds, secs);
}
