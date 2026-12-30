// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::pyrandom::PyRandom;
use crate::rules::*;

use indexmap::IndexMap;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

pub type Pair = (String, Option<String>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Rr,
    Swiss,
}

pub struct Tournament {
    pub players: Vec<(String, i64)>,
    pub human: Option<String>,
    pub rating: HashMap<String, i64>,
    pub kind: Format,
    pub double: bool,
    pub rated: bool,
    pub rnd: PyRandom,
    pub n_rounds: usize,
    pub rounds: Vec<Vec<Pair>>,
    pub results: IndexMap<(usize, String, Option<String>), f64>,
}

fn bit_length(x: usize) -> usize {
    (usize::BITS - x.leading_zeros()) as usize
}

impl Tournament {
    pub fn new(players: &[(String, i64)], kind: Format, rounds: Option<usize>, double: bool, rated: bool, seed: Option<u128>,
               human: Option<String>) -> Tournament {
        let n = players.len();
        let n_rounds = if kind == Format::Rr {
            (n - 1 + n % 2) * if double { 2 } else { 1 }
        } else {
            match rounds {
                Some(r) if r != 0 => r,
                _ => 3.max(bit_length(n - 1) + 1),
            }
        };
        let seed = seed.unwrap_or_else(|| {
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1)
        });
        Tournament {
            players: players.to_vec(),
            human,
            rating: players.iter().cloned().collect(),
            kind,
            double,
            rated,
            rnd: PyRandom::new(seed),
            n_rounds,
            rounds: vec![],
            results: IndexMap::new(),
        }
    }

    pub fn pair_next(&mut self) -> Option<Vec<Pair>> {
        let r = self.rounds.len();
        if r >= self.n_rounds {
            return None;
        }
        let pairs = if self.kind == Format::Rr { self.rr_round(r) } else { self.swiss_round() };
        self.rounds.push(pairs.clone());
        for (w, b) in &pairs {
            if b.is_none() {
                self.results.insert((r, w.clone(), None), 1.0);
            }
        }
        Some(pairs)
    }

    fn rr_round(&self, r: usize) -> Vec<Pair> {
        let mut names: Vec<Option<String>> = self.players.iter().map(|p| Some(p.0.clone())).collect();
        if names.len() % 2 == 1 {
            names.push(None);
        }
        let n = names.len();
        let single = n - 1;
        let k = r % single;
        let mut rot: Vec<Option<String>> = names[1..].to_vec();
        if k != 0 {
            rot.rotate_right(k);
        }
        let mut ring = vec![names[0].clone()];
        ring.extend(rot);
        let mut pairs = vec![];
        for i in 0..n / 2 {
            let (mut a, mut b) = (ring[i].clone(), ring[n - 1 - i].clone());
            if i == 0 && k % 2 == 1 {
                std::mem::swap(&mut a, &mut b);
            }
            if r >= single {
                std::mem::swap(&mut a, &mut b);
            }
            if a.is_none() {
                std::mem::swap(&mut a, &mut b);
            }
            pairs.push((a.expect("white is a player"), b));
        }
        pairs
    }

    fn swiss_round(&mut self) -> Vec<Pair> {
        let mut played: HashMap<String, HashSet<String>> = self.players.iter().map(|p| (p.0.clone(), HashSet::new())).collect();
        let mut byes: HashSet<String> = HashSet::new();
        for rp in &self.rounds {
            for (w, b) in rp {
                match b {
                    None => {
                        byes.insert(w.clone());
                    }
                    Some(b) => {
                        played.get_mut(w).unwrap().insert(b.clone());
                        played.get_mut(b).unwrap().insert(w.clone());
                    }
                }
            }
        }
        let mut order: Vec<String> = self.players.iter().map(|p| p.0.clone()).collect();
        let keyed: HashMap<String, (f64, i64)> =
            order.iter().map(|p| (p.clone(), (self.points(p), self.rating[p]))).collect();
        order.sort_by(|a, b| {
            let (ka, kb) = (keyed[a], keyed[b]);
            (-ka.0).partial_cmp(&-kb.0).unwrap().then((-ka.1).cmp(&-kb.1)).then(a.cmp(b))
        });
        let mut pairs: Vec<Pair> = vec![];
        if order.len() % 2 == 1 {
            let mut eligible: Vec<String> = order.iter().rev().filter(|p| !byes.contains(*p)).cloned().collect();
            if eligible.is_empty() && crate::fixes::on(crate::fixes::Fix::SwissByeExhausted) {
                eligible = order.iter().rev().cloned().collect();
            }
            let bye = eligible
                .iter()
                .find(|p| Some(*p) != self.human.as_ref())
                .unwrap_or_else(|| &eligible[0])
                .clone();
            order.retain(|p| *p != bye);
            pairs.push((bye, None));
        }
        let matched = self.match_(&order, &played).unwrap_or_else(|| {
            (0..order.len()).step_by(2).map(|i| (order[i].clone(), order[i + 1].clone())).collect()
        });
        let mut out: Vec<Pair> = matched.into_iter().map(|(a, b)| self.colours(&a, &b)).collect();
        out.extend(pairs);
        out
    }

    fn match_(&self, order: &[String], played: &HashMap<String, HashSet<String>>) -> Option<Vec<(String, String)>> {
        if order.is_empty() {
            return Some(vec![]);
        }
        let (first, rest) = (&order[0], &order[1..]);
        let pf = self.points(first);
        let same: Vec<&String> = rest.iter().filter(|p| self.points(p) == pf).collect();
        let half = if same.len() > 1 { same.len() / 2 } else { 0 };
        let mut prefer: Vec<&String> = same[half..].to_vec();
        prefer.extend(&same[..half]);
        prefer.extend(rest.iter().filter(|p| !same.contains(p)));
        for opp in prefer {
            if played[first].contains(opp) {
                continue;
            }
            let rest2: Vec<String> = rest.iter().filter(|p| *p != opp).cloned().collect();
            if let Some(mut tail) = self.match_(&rest2, played) {
                let mut v = vec![(first.clone(), opp.clone())];
                v.append(&mut tail);
                return Some(v);
            }
        }
        None
    }

    fn colours(&mut self, a: &str, b: &str) -> Pair {
        let whites = |p: &str| self.rounds.iter().flatten().filter(|(w, bl)| w == p && bl.is_some()).count() as i64;
        let blacks = |p: &str| self.rounds.iter().flatten().filter(|(_, bl)| bl.as_deref() == Some(p)).count() as i64;
        let (da, db) = (whites(a) - blacks(a), whites(b) - blacks(b));
        if da != db {
            return if da < db { (a.into(), Some(b.into())) } else { (b.into(), Some(a.into())) };
        }
        if self.rnd.random() < 0.5 { (a.into(), Some(b.into())) } else { (b.into(), Some(a.into())) }
    }

    pub fn record(&mut self, r: usize, white: &str, black: Option<&str>, score: f64) {
        self.results.insert((r, white.into(), black.map(String::from)), score);
    }

    pub fn pending(&self, r: Option<usize>) -> Vec<Pair> {
        let Some(r) = r.or_else(|| self.rounds.len().checked_sub(1)) else { return vec![] };
        self.rounds[r]
            .iter()
            .filter(|(w, b)| b.is_some() && !self.results.contains_key(&(r, w.clone(), b.clone())))
            .cloned()
            .collect()
    }

    pub fn games_of(&self, p: &str) -> Vec<(usize, Option<String>, f64)> {
        let mut all: Vec<(&(usize, String, Option<String>), &f64)> = self.results.iter().collect();
        all.sort_by_key(|kv| kv.0.0);
        let mut out = vec![];
        for ((r, w, b), s) in all {
            if w == p {
                out.push((*r, b.clone(), *s));
            } else if b.as_deref() == Some(p) {
                out.push((*r, Some(w.clone()), 1.0 - s));
            }
        }
        out
    }

    pub fn points(&self, p: &str) -> f64 {
        self.games_of(p).iter().map(|g| g.2).sum()
    }

    pub fn tiebreak(&self, p: &str) -> f64 {
        let games: Vec<(String, f64)> = self.games_of(p).into_iter().filter_map(|(_, o, s)| o.map(|o| (o, s))).collect();
        if self.kind == Format::Rr {
            games.iter().map(|(o, s)| s * self.points(o)).sum()
        } else {
            games.iter().map(|(o, _)| self.points(o)).sum()
        }
    }

    pub fn standings(&self) -> Vec<(String, f64, f64)> {
        let mut v: Vec<(String, f64, f64)> = self.players.iter().map(|(p, _)| (p.clone(), self.points(p), self.tiebreak(p))).collect();
        v.sort_by(|a, b| {
            (-a.1).partial_cmp(&-b.1).unwrap().then((-a.2).partial_cmp(&-b.2).unwrap()).then((-self.rating[&a.0]).cmp(&-self.rating[&b.0])).then(a.0.cmp(&b.0))
        });
        v
    }

    pub fn crosstable(&self) -> IndexMap<String, IndexMap<String, Vec<f64>>> {
        let mut t: IndexMap<String, IndexMap<String, Vec<f64>>> = self.players.iter().map(|p| (p.0.clone(), IndexMap::new())).collect();
        for (p, _) in &self.players {
            for (_, o, s) in self.games_of(p) {
                if let Some(o) = o {
                    t.get_mut(p).unwrap().entry(o).or_default().push(s);
                }
            }
        }
        t
    }

    pub fn finished(&self) -> bool {
        self.rounds.len() == self.n_rounds && self.pending(None).is_empty()
    }

    pub fn to_dict(&self, extra: Option<Value>) -> Value {
        json!({"players": self.players.iter().map(|(n, r)| json!([n, r])).collect::<Vec<_>>(),
            "kind": if self.kind == Format::Rr { "rr" } else { "swiss" }, "double": self.double, "rated": self.rated,
            "n_rounds": self.n_rounds, "human": self.human,
            "rounds": self.rounds.iter().map(|rp| rp.iter().map(|(w, b)| json!([w, b])).collect::<Vec<_>>()).collect::<Vec<_>>(),
            "results": self.results.iter().map(|((r, w, b), s)| json!([r, w, b, s])).collect::<Vec<_>>(),
            "extra": extra.unwrap_or_else(|| json!({}))})
    }

    pub fn from_dict(d: &Value) -> (Tournament, Value) {
        let players: Vec<(String, i64)> =
            d["players"].as_array().unwrap().iter().map(|p| (p[0].as_str().unwrap().into(), p[1].as_i64().unwrap())).collect();
        let kind = if d["kind"] == "rr" { Format::Rr } else { Format::Swiss };
        let mut t = Tournament::new(&players, kind, d["n_rounds"].as_u64().map(|x| x as usize), d["double"].as_bool().unwrap_or(false),
            d["rated"].as_bool().unwrap_or(false), None, d["human"].as_str().map(String::from));
        t.n_rounds = d["n_rounds"].as_u64().unwrap() as usize;
        let opt = |v: &Value| v.as_str().map(String::from);
        t.rounds = d["rounds"].as_array().unwrap().iter()
            .map(|rp| rp.as_array().unwrap().iter().map(|p| (p[0].as_str().unwrap().to_string(), opt(&p[1]))).collect())
            .collect();
        t.results = d["results"].as_array().unwrap().iter()
            .map(|x| ((x[0].as_u64().unwrap() as usize, x[1].as_str().unwrap().to_string(), opt(&x[2])), x[3].as_f64().unwrap()))
            .collect();
        (t, d.get("extra").cloned().unwrap_or_else(|| json!({})))
    }
}

pub fn play_out(white: &mut dyn FnMut(&[String]) -> Option<String>, black: &mut dyn FnMut(&[String]) -> Option<String>,
                max_plies: usize) -> f64 {
    let (mut b, mut turn, mut ep, mut half) = (init_board(), Color::W, None, 0u32);
    let mut moves: Vec<String> = vec![];
    let mut seen: HashMap<String, u32> = HashMap::new();
    loop {
        let legal = legal_moves(&b, turn, ep);
        if legal.is_empty() {
            return if in_check(&b, turn) { if turn == Color::W { 0.0 } else { 1.0 } } else { 0.5 };
        }
        let key = pos_key(&b, turn, ep);
        let c = seen.entry(key).or_insert(0);
        *c += 1;
        if insufficient_material(&b) || *c >= 3 || half >= 100 || moves.len() >= max_plies {
            return 0.5;
        }
        let u = if turn == Color::W { white(&moves) } else { black(&moves) };
        let uci = |m: &Move| crate::fen::uci_of(m);
        let Some(m) = legal.iter().find(|m| Some(uci(m)) == u) else { return 0.5 };
        let pawn = b[m.frm as usize].map(|p| p.kind == crate::rules::Kind::P).unwrap_or(false);
        half = if pawn || m.kind != MoveKind::Move { 0 } else { half + 1 };
        b = apply_move(&b, m);
        ep = ep_after(m);
        turn = turn.opp();
        moves.push(uci(m));
    }
}
