// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::time::Instant;

use go::sgf::{Colour, Move, NodeId};

use crate::view::from_display;
use crate::App;

#[derive(Clone, Debug)]
pub struct PvAnim {
    pub pv: Vec<String>,
    pub node: NodeId,
    pub start: Instant,
    pub pos: (f32, f32),
    pub index: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PvStone {
    pub coords: Option<(i32, i32)>,
    pub player: Colour,
    pub num: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PvPicture {
    pub hidden: Vec<(i32, i32)>,
    pub stones: Vec<PvStone>,
}

#[derive(Clone, Copy, Debug)]
pub struct SelfPlay {
    pub node: NodeId,
    pub requested: bool,
    pub setup: Option<SetupTarget>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SetupTarget {
    pub until: i32,
    pub advantage: f64,
    pub start: NodeId,
    pub start_depth: i32,
    pub start_score: f64,
}

pub fn setup_pick(rng: &mut iq_common::pyrandom::PyRandom, cands: &[(String, f64, f64)], node_score: f64, node_depth: i32, t: &SetupTarget) -> Option<String> {
    let first = cands.first()?;
    if node_depth >= t.until || first.0 == "pass" {
        return None;
    }
    let target = t.start_score + f64::from(node_depth - t.start_depth + 1) * (t.advantage - t.start_score) / f64::from(t.until - t.start_depth);
    let max_loss = 5.0;
    let stddev = (0.5 + f64::from(t.until - node_depth) * 0.15).min(3.0);
    if (node_score - target).abs() < 3.0 * stddev {
        let weighted: Vec<(usize, &(String, f64, f64))> = cands.iter().enumerate().filter(|(i, c)| c.2 < max_loss || *i == 0).collect();
        let w = |(_, c): &(usize, &(String, f64, f64))| (-0.5 * ((c.1 - target).abs() / stddev).powi(2)).exp() * (-0.5 * (c.2.min(0.0) / max_loss).powi(2)).exp();
        let pick = go::utils::weighted_selection_without_replacement(&weighted, w, 1, rng);
        pick.first().map(|(_, c)| c.0.clone())
    } else {
        cands.iter().min_by(|a, b| (a.1 - target).abs().partial_cmp(&(b.1 - target).abs()).unwrap_or(std::cmp::Ordering::Equal)).map(|c| c.0.clone())
    }
}

pub fn setup_until(until: i32, (bx, by): (i32, i32)) -> i32 {
    let area = (bx * by).max(1);
    if area >= 361 {
        return until;
    }
    ((f64::from(until) * f64::from(area) / 361.0).round() as i32).max(2)
}

fn strings(v: &serde_json::Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_default()
}

impl App {
    pub fn active_pv_moves(&self) -> Vec<((i32, i32), Vec<String>, NodeId)> {
        let t = &self.game.tree;
        let cur = self.game.current;
        let next = t.next_player(cur);
        let mut out = vec![];
        if self.aids.top && !self.aids.policy && self.end_result().is_none() {
            for d in t.candidate_moves(cur).unwrap_or_default() {
                let Some(name) = d.get("move").and_then(|v| v.as_str()) else { continue };
                let Some((x, y)) = Move::from_gtp(name, next).and_then(|m| m.coords) else { continue };
                if let Some(pv) = d.get("pv") {
                    out.push(((x, y), strings(pv), cur));
                }
            }
        }
        if self.aids.next {
            for &c in &t.node(cur).children {
                let Ok(Some(m)) = t.single_move(c) else { continue };
                let Some(xy) = m.coords else { continue };
                if t.analysis_exists(c) {
                    let mut pv = vec![m.gtp()];
                    if let Some(first) = t.candidate_moves(c).ok().and_then(|v| v.into_iter().next()) {
                        if let Some(p) = first.get("pv") {
                            pv.extend(strings(p));
                        }
                    }
                    out.push((xy, pv, cur));
                }
            }
        }
        out
    }

    pub fn set_pv(&mut self, what: Option<(Vec<String>, NodeId)>, mouse: (f32, f32)) {
        let max_moves = self.cfg.f("general/anim_pv_moves", 100.0);
        let what = if max_moves == 0.0 { None } else { what };
        match what {
            None => self.pv = None,
            Some((pv, node)) => {
                if let Some(p) = self.pv.as_mut().filter(|p| p.pv == pv && p.node == node) {
                    p.index = None;
                    return;
                }
                let pos = self.last_mouse.unwrap_or(mouse);
                self.pv = Some(PvAnim { pv, node, start: Instant::now(), pos, index: None });
            }
        }
    }

    pub fn pv_index(&self) -> f64 {
        let Some(p) = &self.pv else { return 0.0 };
        if let Some(i) = p.index {
            return i;
        }
        let delay = self.cfg.f("general/anim_pv_time", 0.5);
        let max_moves = self.cfg.f("general/anim_pv_moves", 100.0);
        (p.pv.len() as f64).min(max_moves - 1.0).min(p.start.elapsed().as_secs_f64() / delay.max(0.1))
    }

    pub fn board_hover(&mut self, col: i32, row: i32, px: f32, py: f32, stone: f32) {
        if self.selecting_roi {
            return;
        }
        let (bx, by) = self.game.board_size().unwrap_or((19, 19));
        let here = from_display(self.rotation % 4, (bx, by), col, row);
        let active = self.active_pv_moves();
        if !active.is_empty() {
            match active.into_iter().find(|(xy, _, _)| *xy == here) {
                Some((_, pv, node)) => self.set_pv(Some((pv, node)), (px, py)),
                None if self.pv.is_some() => self.set_pv(None, (px, py)),
                None => {}
            }
        }
        if let Some(p) = &self.pv {
            let (ax, ay) = p.pos;
            if (px - ax).powi(2) + (py - ay).powi(2) > 2.0 * stone * stone {
                self.pv = None;
            }
        }
        self.last_mouse = Some((px, py));
    }

    pub fn board_leave(&mut self) {
        self.pv = None;
        self.last_mouse = None;
    }

    pub fn show_pv_of_stone(&mut self, x: i32, y: i32) -> bool {
        let t = &self.game.tree;
        let path = t.nodes_from_root(self.game.current);
        let found = path.iter().rev().find(|&&n| t.single_move(n).ok().flatten().is_some_and(|m| m.coords == Some((x, y)))).copied();
        let Some(n) = found else { return false };
        let Some(parent) = t.node(n).parent else { return false };
        if t.analysis_exists(parent) {
            let pv = t.candidate_moves(parent).ok().and_then(|v| v.into_iter().next()).and_then(|d| d.get("pv").map(strings)).unwrap_or_default();
            let at = self.last_mouse.unwrap_or((0.0, 0.0));
            self.set_pv(Some((pv, parent)), at);
        }
        true
    }

    pub fn pv_wheel(&mut self, delta: f64) {
        let i = (self.pv_index() + delta).max(0.0);
        if let Some(p) = self.pv.as_mut() {
            p.index = Some(i);
        }
    }

    pub fn pv_play(&mut self) -> bool {
        let Some(p) = self.pv.clone() else { return false };
        let upto = p.index.unwrap_or(1e9);
        let mut node = p.node;
        let mut made = vec![];
        for (i, g) in p.pv.iter().enumerate() {
            if (i as f64) > upto {
                break;
            }
            let player = self.game.tree.next_player(node);
            let Some(m) = Move::from_gtp(g, player) else { break };
            match self.game.tree.play_child(node, m) {
                Ok(n) => {
                    node = n;
                    made.push(n);
                }
                Err(_) => break,
            }
        }
        if let Some(an) = self.analyzer.clone() {
            for n in &made {
                an.request(&mut self.game.tree, *n, true);
            }
        }
        !made.is_empty()
    }

    pub fn pv_animating(&self) -> bool {
        self.pv.as_ref().is_some_and(|p| p.index.is_none())
    }

    pub fn pv_picture(&self) -> Option<PvPicture> {
        let p = self.pv.as_ref()?;
        if self.selecting_roi {
            return None;
        }
        let t = &self.game.tree;
        let cn = self.game.current;
        if p.node >= t.nodes.len() {
            return None;
        }
        let mut pic = PvPicture::default();
        if p.node != cn && t.node(p.node).parent != Some(cn) {
            let mut h = Some(cn);
            while let Some(n) = h {
                if n == p.node {
                    break;
                }
                let Ok(Some(m)) = t.single_move(n) else { break };
                if let Some(c) = m.coords {
                    pic.hidden.push(c);
                }
                h = t.node(n).parent;
            }
        }
        let up_to = self.pv_index();
        let first = t.next_player(p.node);
        for (i, g) in p.pv.iter().enumerate() {
            if (i as f64) > up_to {
                break;
            }
            let player = if i % 2 == 0 { first } else { first.opponent() };
            let Some(m) = Move::from_gtp(g, player) else { continue };
            pic.stones.push(PvStone { coords: m.coords, player, num: i + 1 });
        }
        Some(pic)
    }

    pub fn insert_toggle(&mut self) {
        match self.insert_after.take() {
            None => {
                if let Some(after) = self.game.insert_start() {
                    self.insert_after = Some(after);
                    self.say(go::i18n::tr("starting insert mode"), false);
                }
            }
            Some(after) => {
                let parent = self.game.tree.node(after).parent;
                if parent.is_some_and(|p| p != self.game.current) {
                    let n = self.game.insert_finish(after);
                    self.say(go::i18n::trf("ending insert mode", &[("num_copied", go::i18n::Arg::I(n as i64))]), false);
                    self.analyze_line();
                } else {
                    self.status.clear();
                }
            }
        }
        self.set_play_mode(1);
        self.after_position_change_inner();
    }

    pub fn insert_navigation(&mut self, d: i32) -> bool {
        let Some(after) = self.insert_after else { return false };
        match d {
            -1 => {
                if self.game.insert_delete(after) {
                    self.after_position_change_inner();
                }
            }
            3 | -3 => self.say(go::i18n::tr("finish inserting before navigating"), true),
            _ => {}
        }
        true
    }

    pub fn selfplay_to_end(&mut self) {
        if self.net_in_game() {
            return;
        }
        self.selfplay = Some(SelfPlay { node: self.game.current, requested: false, setup: None });
        self.say(go::i18n::tr("analysis:playtoend"), false);
    }

    pub fn selfplay_setup(&mut self, until: i32, advantage: f64) {
        let until = setup_until(until, self.game.board_size().unwrap_or((19, 19)));
        self.selfplay = Some(SelfPlay { node: self.game.current, requested: false, setup: Some(SetupTarget { until, advantage, start: self.game.current, start_depth: 0, start_score: 0.0 }) });
    }

    pub fn selfplay_step(&mut self) -> bool {
        let Some(sp) = self.selfplay else { return false };
        if sp.node >= self.game.tree.nodes.len() {
            self.selfplay = None;
            return false;
        }
        if self.analyzer.is_none() && !self.start_engine() {
            self.selfplay = None;
            return false;
        }
        let Some(an) = self.analyzer.clone() else { return false };
        if !self.game.tree.analysis_complete(sp.node) {
            if !sp.requested {
                if sp.setup.is_some() {
                    let visits = self.cfg.f("engine/fast_visits", 25.0).max(25.0) as i64;
                    an.request_setup(&mut self.game.tree, sp.node, visits);
                } else {
                    an.request(&mut self.game.tree, sp.node, true);
                }
                if let Some(s) = self.selfplay.as_mut() {
                    s.requested = true;
                }
            }
            return false;
        }
        let mut sp = sp;
        if let Some(t) = sp.setup.as_mut() {
            if t.start == sp.node && t.start_depth == 0 && t.start_score == 0.0 {
                t.start_depth = self.game.tree.depth(sp.node).unwrap_or(0);
                t.start_score = self.game.tree.score(sp.node).unwrap_or(0.0);
                self.selfplay = Some(sp);
            }
        }
        if let Some(t) = sp.setup {
            let tree = &self.game.tree;
            let player = tree.next_player(sp.node);
            let cands: Vec<(String, f64, f64)> = tree.candidate_moves(sp.node).unwrap_or_default().iter()
                .filter_map(|d| Some((d.get("move")?.as_str()?.to_string(), d.get("scoreLead")?.as_f64()?, d.get("pointsLost").and_then(|v| v.as_f64()).unwrap_or(0.0)))).collect();
            let depth = tree.depth(sp.node).unwrap_or(0);
            let score = tree.score(sp.node).unwrap_or(0.0);
            let pick = setup_pick(&mut self.rng, &cands, score, depth, &t);
            let mv = pick.and_then(|g| Move::from_gtp(&g, player));
            let Some(mv) = mv.filter(|m| m.coords.is_some()) else {
                self.selfplay = None;
                let _ = self.game.set_current_node(sp.node);
                return true;
            };
            return match self.game.tree.play_child(sp.node, mv) {
                Ok(n) => {
                    self.game.tree.nodes[n].ai_thoughts = "Move generated by AI self-play\n".into();
                    let _ = self.game.set_current_node(n);
                    let d = self.game.tree.depth(n).unwrap_or(0);
                    let msg = go::i18n::trf("setup game status message", &[("move", go::i18n::Arg::I(i64::from(d))), ("until_move", go::i18n::Arg::I(i64::from(t.until)))]);
                    self.say(msg, false);
                    self.selfplay = Some(SelfPlay { node: n, requested: false, setup: Some(t) });
                    true
                }
                Err(_) => {
                    self.selfplay = None;
                    false
                }
            };
        }
        let t = &self.game.tree;
        let player = t.next_player(sp.node);
        let mv = match t.candidate_moves(sp.node).ok().and_then(|c| c.into_iter().next()).and_then(|d| d.get("move").and_then(|m| m.as_str().map(String::from))) {
            Some(g) => Move::from_gtp(&g, player),
            None => t.policy_ranking(sp.node).ok().flatten().and_then(|p| p.first().map(|(_, m)| *m)),
        }
        .unwrap_or(Move { coords: None, player: Some(player) });
        if mv.coords.is_none() {
            self.selfplay = None;
            self.say(go::i18n::tr("analysis:playtoend"), false);
            return true;
        }
        match self.game.tree.play_child(sp.node, mv) {
            Ok(n) => {
                self.game.tree.nodes[n].ai_thoughts = "Move generated by AI self-play\n".into();
                an.request(&mut self.game.tree, n, true);
                self.selfplay = Some(SelfPlay { node: n, requested: true, setup: sp.setup });
                true
            }
            Err(_) => {
                self.selfplay = None;
                false
            }
        }
    }
}
