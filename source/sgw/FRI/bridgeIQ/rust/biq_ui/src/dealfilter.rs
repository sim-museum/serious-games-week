// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use serde_json::Value;

pub const SEATS: [&str; 6] = ["North", "East", "South", "West", "N+S", "E+W"];
pub const MAX_TRIES: usize = 5000;
const ACE: Rank = 0;
const KING: Rank = 1;
const QUEEN: Rank = 2;
const JACK: Rank = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    pub hcp: [(i32, i32); 6],
    pub south: [i32; 8],
    pub north: [i32; 8],
    pub features: [bool; 6],
}

pub const FEATURES: [&str; 6] = [
    "Balanced South",
    "South has 5+ card major",
    "South has stopper in every suit",
    "Strong 2C opening for South",
    "Slam zone (33+ combined)",
    "Game zone (25+ combined)",
];

impl Default for Filter {
    fn default() -> Self {
        Filter { hcp: [(0, 37), (0, 37), (0, 37), (0, 37), (0, 40), (0, 40)], south: [0, 0, 0, 0, 13, 13, 13, 13], north: [0, 0, 0, 0, 13, 13, 13, 13], features: [false; 6] }
    }
}

impl Filter {
    pub fn errors(&self) -> Vec<String> {
        let mut e = vec![];
        for (i, (lo, hi)) in self.hcp.iter().enumerate() {
            if lo > hi {
                e.push(format!("HCP {}: minimum ({lo}) > maximum ({hi})", SEATS[i]));
            }
        }
        for (name, v) in [("South", &self.south), ("North", &self.north)] {
            for (k, suit) in ["Spades", "Hearts", "Diamonds", "Clubs"].iter().enumerate() {
                if v[k] > v[4 + k] {
                    e.push(format!("{name} {suit}: min ({}) > max ({})", v[k], v[4 + k]));
                }
            }
        }
        e
    }

    pub fn passes(&self, hands: &[Hand; 4]) -> bool {
        let hcp = |s: usize| hands[s].hcp();
        let lengths = |s: usize| {
            let mut d = [0i32; 4];
            for c in &hands[s].cards {
                d[c.suit as usize] += 1;
            }
            d
        };
        for (i, (lo, hi)) in self.hcp.iter().enumerate() {
            let v = match i {
                0..=3 => hcp(i),
                4 => hcp(0) + hcp(2),
                _ => hcp(1) + hcp(3),
            };
            if !(*lo <= v && v <= *hi) {
                return false;
            }
        }
        for (seat, store) in [(2usize, &self.south), (0usize, &self.north)] {
            let l = lengths(seat);
            for k in 0..4 {
                if !(store[k] <= l[k] && l[k] <= store[4 + k]) {
                    return false;
                }
            }
        }
        let sl = lengths(2);
        let mut shape = sl;
        shape.sort_by(|a, b| b.cmp(a));
        let ns = hcp(0) + hcp(2);
        let f = &self.features;
        if f[0] && ![[4, 3, 3, 3], [4, 4, 3, 2], [5, 3, 3, 2]].contains(&shape) {
            return false;
        }
        if f[1] && !(sl[SPADES as usize] >= 5 || sl[HEARTS as usize] >= 5) {
            return false;
        }
        if f[3] && hcp(2) < 22 {
            return false;
        }
        if f[4] && ns < 33 {
            return false;
        }
        if f[5] && ns < 25 {
            return false;
        }
        if f[2] {
            for suit in 0..4u8 {
                let n = sl[suit as usize];
                let has = |r: Rank| hands[2].cards.iter().any(|c| c.suit == suit && c.rank == r);
                let ok = has(ACE) || (has(KING) && n >= 2) || (has(QUEEN) && n >= 3) || (has(JACK) && n >= 4);
                if !ok {
                    return false;
                }
            }
        }
        true
    }

    pub fn is_default(&self) -> bool {
        *self == Filter::default()
    }

    pub fn from_json(v: &Value) -> Filter {
        let mut f = Filter::default();
        if let Some(m) = v.get("hcp_ranges").and_then(|x| x.as_object()) {
            for (i, name) in SEATS.iter().enumerate() {
                if let Some(a) = m.get(*name).and_then(|x| x.as_array()) {
                    f.hcp[i] = (a[0].as_i64().unwrap_or(0) as i32, a[1].as_i64().unwrap_or(0) as i32);
                }
            }
        }
        for (who, dst) in [("south_lengths", &mut f.south), ("north_lengths", &mut f.north)] {
            if let Some(m) = v.get(who).and_then(|x| x.as_object()) {
                let prefix = if who.starts_with('s') { "South" } else { "North" };
                for (k, s) in ["S", "H", "D", "C"].iter().enumerate() {
                    if let Some(x) = m.get(&format!("{prefix}_{s}_Min")).and_then(|x| x.as_i64()) {
                        dst[k] = x as i32;
                    }
                    if let Some(x) = m.get(&format!("{prefix}_{s}_Max")).and_then(|x| x.as_i64()) {
                        dst[4 + k] = x as i32;
                    }
                }
            }
        }
        if let Some(m) = v.get("features").and_then(|x| x.as_object()) {
            for (i, key) in ["south_balanced", "south_5_major", "south_stoppers", "south_2c_opener", "slam_zone", "game_zone"].iter().enumerate() {
                f.features[i] = m.get(*key).and_then(|x| x.as_bool()).unwrap_or(false);
            }
        }
        f
    }

    pub fn to_toml(&self) -> String {
        let hcp: Vec<String> = self.hcp.iter().map(|(a, b)| format!("{a}-{b}")).collect();
        let nums = |v: &[i32; 8]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
        let feats: Vec<String> = self.features.iter().map(|b| (*b as u8).to_string()).collect();
        format!("enabled = true\nhcp = \"{}\"\nsouth = \"{}\"\nnorth = \"{}\"\nfeatures = \"{}\"\n", hcp.join(","), nums(&self.south), nums(&self.north), feats.join(","))
    }

    pub fn from_toml(block: &str) -> Option<Filter> {
        let mut f = Filter::default();
        let mut on = false;
        for line in block.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.trim().trim_matches('"');
            let nums = |s: &str| s.split(',').map(|x| x.trim().parse::<i32>().unwrap_or(0)).collect::<Vec<_>>();
            match k.trim() {
                "enabled" => on = v == "true",
                "hcp" => {
                    for (i, p) in v.split(',').take(6).enumerate() {
                        if let Some((a, b)) = p.split_once('-') {
                            f.hcp[i] = (a.parse().unwrap_or(0), b.parse().unwrap_or(40));
                        }
                    }
                }
                "south" => {
                    for (i, x) in nums(v).into_iter().take(8).enumerate() {
                        f.south[i] = x;
                    }
                }
                "north" => {
                    for (i, x) in nums(v).into_iter().take(8).enumerate() {
                        f.north[i] = x;
                    }
                }
                "features" => {
                    for (i, x) in nums(v).into_iter().take(6).enumerate() {
                        f.features[i] = x != 0;
                    }
                }
                _ => {}
            }
        }
        on.then_some(f)
    }
}

pub fn pick(env: &biq_core::game::Env, n: i64, flt: &Filter) -> Result<(biq_core::game::Game, bool), String> {
    let e = biq_core::play::engine::Engine::new(&env.sys_dir.to_string_lossy(), &env.data_dir.to_string_lossy(), None, false);
    let own = e.random_deal(Some(n))?;
    let mut last: Option<BoardState> = None;
    for t in 0..MAX_TRIES {
        let b = if t == 0 { own.clone() } else { e.random_deal(Some(n + 7919 * t as i64))? };
        let h = &b.hands;
        let ok = match (&h[0], &h[1], &h[2], &h[3]) {
            (Some(a), Some(b), Some(c), Some(d)) => flt.passes(&[a.clone(), b.clone(), c.clone(), d.clone()]),
            _ => true,
        };
        if ok {
            return Ok((rebrand(&own, b), true));
        }
        last = Some(b);
    }
    Ok((rebrand(&own, last.unwrap()), false))
}

fn rebrand(own: &BoardState, b: BoardState) -> biq_core::game::Game {
    let mut o = own.clone();
    o.hands = b.hands;
    biq_core::game::Game::from_board(o)
}

pub fn load() -> Option<Filter> {
    let text = crate::matchctl::settings_file().and_then(|f| std::fs::read_to_string(f).ok())?;
    Filter::from_toml(&crate::prefs::read_block(&text, "deal_filter")?)
}

pub fn save(f: Option<&Filter>) {
    crate::prefs::write_block("deal_filter", &f.map(|f| format!("[deal_filter]\n{}", f.to_toml())).unwrap_or_default());
}
