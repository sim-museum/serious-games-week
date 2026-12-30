// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::Instant;

use go::ai::{self, AiBackend, AiError, Settings};
use go::ai_constants::{AI_DEFAULT, AI_HUMAN, AI_RANK};
use go::game::Game;
use go::i18n::{self, Arg};
use go::sgf::{Colour, Move, NodeId, Tree};
use iq_common::pyrandom::PyRandom;

use crate::engine::Analyzer;
use crate::App;

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerCfg {
    pub ai: bool,
    pub teaching: bool,
    pub strategy: String,
}

impl Default for PlayerCfg {
    fn default() -> Self {
        PlayerCfg { ai: false, teaching: false, strategy: AI_DEFAULT.to_string() }
    }
}

pub fn idx(c: Colour) -> usize {
    if c == Colour::B { 0 } else { 1 }
}

pub fn rank_label(rank: Option<f64>) -> String {
    match rank {
        None => "??k".into(),
        Some(r) if r >= 0.5 => format!("{r:.0}{}", i18n::tr("strength:dan")),
        Some(r) => format!("{:.0}{}", 1.0 - r, i18n::tr("strength:kyu")),
    }
}

pub struct AiJob {
    pub epoch: u64,
    pub node: NodeId,
    pub rx: Receiver<AiOutcome>,
    pub started: Instant,
}

pub enum AiOutcome {
    Move { mv: Move, thoughts: String, errors: Vec<String>, tree: Tree },
    Resign { tree: Tree },
    Discarded,
    Failed(String),
}

fn ai_worker(an: Arc<Analyzer>, mut g: Game, strategy: String, settings: Settings, seed: u128, short_time: bool, can_resign: bool, region: Option<[i32; 4]>) -> AiOutcome {
    let cn = g.current;
    an.request_in(&mut g.tree, cn, false, None, region);
    let mut be = ai::EngineBackend::new(&an.engine).with_region(region);
    let mut check = vec![];
    if can_resign {
        let area = g.tree.board_size().map(|(x, y)| (x * y) as f64).unwrap_or(361.0);
        if g.tree.depth(cn).unwrap_or(0) as f64 >= ai::RESIGN_MIN_MOVES_PER_AREA * area {
            let mut n = Some(cn);
            for k in 0..(2 * ai::RESIGN_TURNS) {
                let Some(x) = n else { break };
                if k % 2 == 0 {
                    an.request_in(&mut g.tree, x, true, None, region);
                    check.push(x);
                }
                n = g.tree.node(x).parent;
            }
        }
    }
    if let Err(e) = be.wait_for_analysis(&mut g.tree, cn) {
        return fail(e);
    }
    if !check.is_empty() {
        for &x in &check {
            if let Err(e) = be.wait_for_analysis(&mut g.tree, x) {
                return fail(e);
            }
        }
        if ai::ai_should_resign(&g, Some(cn), short_time).unwrap_or(false) {
            return AiOutcome::Resign { tree: g.tree };
        }
    }
    if let Some(r) = region {
        ai::mask_policy_to_region(&mut g.tree, cn, r);
    }
    let mut rng = PyRandom::new(seed);
    match ai::generate_move(&mut g, &strategy, &settings, &mut rng, &mut be) {
        Ok(d) => AiOutcome::Move { mv: d.mv, thoughts: d.thoughts, errors: d.errors, tree: g.tree },
        Err(e) => fail(e),
    }
}

fn fail(e: AiError) -> AiOutcome {
    match e {
        AiError::Discarded => AiOutcome::Discarded,
        e => AiOutcome::Failed(e.to_string()),
    }
}

fn merge_analysis(main: &mut Tree, from: &Tree) {
    for i in 0..main.nodes.len().min(from.nodes.len()) {
        if from.analysis_complete(i) && !main.analysis_complete(i) {
            main.nodes[i].analysis = from.nodes[i].analysis.clone();
            main.nodes[i].analysis_visits_requested = from.nodes[i].analysis_visits_requested;
        }
    }
}

impl App {
    pub fn player(&self, c: Colour) -> &PlayerCfg {
        &self.players[idx(c)]
    }

    pub fn any_ai(&self) -> bool {
        self.players.iter().any(|p| p.ai)
    }

    pub fn any_teaching(&self) -> bool {
        self.players.iter().any(|p| !p.ai && p.teaching)
    }

    pub fn ai_settings(&self, strategy: &str) -> Settings {
        self.cfg.ai(strategy)
    }

    pub fn ai_rank(&self, c: Colour) -> Option<f64> {
        let p = self.player(c);
        if !p.ai {
            return None;
        }
        ai::ai_rank_estimation(&p.strategy, &self.ai_settings(&p.strategy)).ok()
    }

    pub fn set_player(&mut self, c: Colour, ai: bool, teaching: bool, strategy: Option<&str>) {
        let p = &mut self.players[idx(c)];
        p.ai = ai;
        p.teaching = teaching && !ai;
        if let Some(s) = strategy {
            p.strategy = s.to_string();
        }
        self.after_player_change();
    }

    pub(crate) fn after_player_change(&mut self) {
        if (self.any_ai() || self.any_teaching()) && self.analyzer.is_none() && self.engine_allowed {
            self.start_engine();
        }
        self.request_analysis();
        self.maybe_start_ai();
    }

    pub fn end_result(&self) -> Option<String> {
        if let Some(s) = self.game.end_states.get(&self.game.current) {
            return Some(s.clone());
        }
        self.end_text()
    }

    pub fn resign_now(&mut self) {
        if self.watching() {
            self.net_status(crate::watch::NO_MOVE, false);
            return;
        }
        let next = self.next_player();
        let winner = if next == Colour::B { "W" } else { "B" };
        if self.net_in_game() {
            self.net_resign();
            return;
        }
        let cur = self.game.current;
        self.game.end_states.insert(cur, format!("{winner}+R"));
        self.cancel_ai();
        let who = if next == Colour::B { "Black" } else { "White" };
        self.say(format!("{who} resigns: {winner}+R"), false);
    }

    pub fn clock_counts(&self) -> bool {
        self.play_mode == 0 && self.selfplay.is_none() && self.end_result().is_none()
    }

    pub fn toggle_clock_pause(&mut self) {
        if self.watching() {
            return;
        }
        self.timer.paused = !self.timer.paused;
        if let Some(n) = self.net.as_ref().filter(|n| n.link.connected()) {
            n.link.send(&[("t", serde_json::json!("pause")), ("on", serde_json::json!(self.timer.paused))]);
        }
    }

    pub fn check_time_out(&mut self) -> bool {
        if self.watching() {
            return false;
        }
        let Some(c) = self.timer.flagged else { return false };
        if self.timer.flag_noted {
            return false;
        }
        let colour = if c == 0 { Colour::B } else { Colour::W };
        let result = format!("{}+T", colour.opponent().str());
        let who = if colour == Colour::B { "Black" } else { "White" };
        if let Some(me) = self.net.as_ref().and_then(|n| n.colour) {
            if me != colour {
                return false;
            }
            let tip = self.net.as_ref().map_or(0, |n| n.tip);
            if !self.game.end_states.contains_key(&tip) {
                self.game.end_states.insert(tip, result.clone());
                if let Some(n) = &self.net {
                    n.link.send(&[("t", serde_json::json!("timeout"))]);
                }
            }
            self.timer.flag_noted = true;
            self.timer.paused = true;
            self.net_status(format!("You ran out of time: {result}"), false);
            return true;
        }
        if self.end_result().is_some() {
            self.timer.flag_noted = true;
            return false;
        }
        let cur = self.game.current;
        self.game.end_states.insert(cur, result.clone());
        self.cancel_ai();
        self.timer.flag_noted = true;
        self.timer.paused = true;
        self.say(format!("{who} ran out of time: {result}"), false);
        true
    }

    pub(crate) fn note_game_end(&mut self) {
        if let Some(r) = self.end_result() {
            self.timer.paused = true;
            self.say(format!("Game ended: {}", r.replace('\n', " ")), false);
        }
    }

    pub fn cancel_ai(&mut self) {
        self.ai_job = None;
        self.epoch += 1;
    }

    pub fn ai_thinking(&self) -> bool {
        self.ai_job.is_some()
    }

    pub fn maybe_start_ai(&mut self) {
        self.start_ai(false);
    }

    pub fn ai_move_now(&mut self) {
        self.start_ai(true);
    }

    fn start_ai(&mut self, forced: bool) {
        if self.ai_job.is_some() || (!forced && self.play_mode != 0) || !self.engine_allowed || self.net_in_game() {
            return;
        }
        if !forced && self.selfplay.is_some() {
            return;
        }
        let next = self.next_player();
        let p = self.player(next).clone();
        if (!forced && !p.ai) || self.dialog != 0 {
            return;
        }
        let cur = self.game.current;
        if !forced && (!self.game.tree.node(cur).children.is_empty() || self.end_result().is_some()) {
            return;
        }
        if !forced && self.taught_mover(cur) && self.game.tree.node(cur).auto_undo.is_none() {
            return;
        }
        if self.analyzer.is_none() && !self.start_engine() {
            return;
        }
        let Some(an) = self.analyzer.clone() else { return };
        let settings = self.ai_settings(&p.strategy);
        let g = self.game.clone();
        let mover = idx(self.game.tree.player(cur));
        let short = self.game.tree.node(cur).parent.is_some() && self.timer.short_of_time(self.clock_cfg(), mover);
        let can_resign = self.learn.start.is_none();
        let region = self.learn.region.or(self.roi);
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos());
        let (tx, rx) = channel();
        let strategy = p.strategy.clone();
        std::thread::spawn(move || {
            let _ = tx.send(ai_worker(an, g, strategy, settings, seed, short, can_resign, region));
        });
        self.ai_job = Some(AiJob { epoch: self.epoch, node: cur, rx, started: Instant::now() });
        self.say(format!("{} is thinking...", if next == Colour::B { "Black" } else { "White" }), false);
    }

    pub fn poll_ai(&mut self) -> bool {
        let Some(job) = &self.ai_job else { return false };
        let out = match job.rx.try_recv() {
            Ok(o) => o,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => AiOutcome::Failed("the AI worker stopped".into()),
        };
        let job = self.ai_job.take().expect("job");
        if job.epoch != self.epoch || self.game.current != job.node {
            return true;
        }
        self.status.clear();
        match out {
            AiOutcome::Discarded => {}
            AiOutcome::Failed(e) => self.say(format!("AI move failed: {e}"), true),
            AiOutcome::Resign { tree } => {
                merge_analysis(&mut self.game.tree, &tree);
                let cur = self.game.current;
                let mover = self.game.tree.player(cur);
                let loser = if mover == Colour::B { "White" } else { "Black" };
                self.game.end_states.insert(cur, format!("{}+R", mover.str()));
                let t = &self.game.tree;
                let score = t.format_score(cur, t.score(cur)).unwrap_or_default();
                let wr = t.format_winrate(cur, t.winrate(cur)).unwrap_or_default();
                self.say(format!("{loser} resigns: KataGo sees no way back for it ({score}, {wr})."), false);
                self.timer.paused = true;
            }
            AiOutcome::Move { mv, thoughts, errors, tree } => {
                merge_analysis(&mut self.game.tree, &tree);
                let before = self.game.tree.nodes.len();
                let prisoners = self.prisoners_now();
                match self.game.play(mv, false) {
                    Ok(node) => {
                        if self.game.tree.nodes.len() > before {
                            self.game.tree.nodes[node].undo_threshold = self.rng.random();
                        }
                        self.sound_after_move(prisoners);
                        self.game.tree.nodes[node].ai_thoughts = thoughts;
                        self.timer.new_move();
                        let (bx, by) = self.game.board_size().unwrap_or((19, 19));
                        let fine = format!("[HumanStyleStrategy] WARNING: Human policy length {} != 362", bx * by + 1);
                        if let Some(e) = errors.iter().find(|e| **e != fine) {
                            self.say(e.clone(), true);
                        }
                        self.after_position_change_inner();
                        self.learn_after_ai_move();
                        self.note_game_end();
                    }
                    Err(e) => self.say(format!("AI move failed: {e}"), true),
                }
            }
        }
        true
    }

    pub(crate) fn taught_mover(&self, node: NodeId) -> bool {
        node != Tree::ROOT && self.game.tree.node(node).parent.is_some() && {
            let p = self.player(self.game.tree.player(node));
            !p.ai && p.teaching
        }
    }

    pub fn step_teaching(&mut self) -> bool {
        let cur = self.game.current;
        if self.play_mode != 0 || !self.taught_mover(cur) || self.end_result().is_some() {
            return false;
        }
        let mv = self.game.tree.single_move(cur).ok().flatten().map(|m| m.gtp()).unwrap_or_default();
        let thr = self.cfg.trainer_thresholds();
        let prompts = self.cfg.list_f("trainer/num_undo_prompts");
        let Some((undo, lost)) = self.game.analyze_undo(cur, &thr, &prompts) else { return false };
        if undo {
            let msg = i18n::trf("teaching undo message", &[("move", Arg::S(mv)), ("points_lost", Arg::F(lost))]);
            self.say(msg, false);
            self.timer.new_move();
            self.after_position_change_inner();
        }
        true
    }

    pub fn step(&mut self) -> bool {
        let mut changed = self.pump_pads(Instant::now());
        changed |= self.poll_net();
        self.sync_beacon();
        changed |= self.poll_ai();
        changed |= self.poll_engine();
        changed |= self.step_teaching();
        changed |= self.selfplay_step();
        changed |= self.card_step();
        changed |= self.learn_step();
        changed |= self.engine_recovery_check();
        #[cfg(windows)]
        {
            changed |= self.gpu_step();
        }
        changed |= self.poll_commentary();
        changed |= self.annotated_step();
        changed |= self.pump_analog();
        let cur = self.game.current;
        let leaf = self.game.tree.node(cur).children.is_empty();
        let next = self.next_player();
        let play = self.clock_counts();
        let clock_cfg = self.net.as_ref().filter(|n| n.colour.is_some()).and_then(|n| n.clock_cfg.as_ref()).unwrap_or(&self.cfg);
        changed |= self.timer.tick(clock_cfg, cur, leaf, idx(next), play);
        self.play_timer_events();
        changed |= self.check_time_out();
        self.send_aids_if_changed();
        let before = self.ai_job.is_some();
        self.maybe_start_ai();
        changed || (self.ai_job.is_some() != before)
    }

    pub fn strategy_label(s: &str) -> String {
        i18n::tr(s)
    }

    pub fn player_texts(&self, c: Colour) -> (String, String) {
        let p = self.player(c);
        let name = self.game.tree.node(0).get(if c == Colour::B { "PB" } else { "PW" }).unwrap_or("").to_string();
        let typ = i18n::tr(if p.ai { "player:ai" } else { "player:human" });
        let sub_key = if p.ai { p.strategy.clone() } else if p.teaching { "game:teach".into() } else { "game:normal".into() };
        let show_name = !name.is_empty() && !p.ai && !p.teaching && !name.contains(go::sgf::SGF_INTERNAL_COMMENTS_MARKER);
        let mut text = if show_name { name } else { i18n::tr(&sub_key) };
        if p.ai {
            text += &format!(" ({})", rank_label(self.ai_rank(c)));
        }
        (typ, text)
    }
}

pub fn strategies() -> Vec<&'static str> {
    go::ai_constants::AI_STRATEGIES_RECOMMENDED_ORDER.to_vec()
}

#[allow(dead_code)]
pub const _KEEP: [&str; 2] = [AI_HUMAN, AI_RANK];
