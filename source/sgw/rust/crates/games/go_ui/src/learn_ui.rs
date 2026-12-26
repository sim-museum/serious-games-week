// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::PathBuf;

use go::game::Game;
use go::learn::{self, LESSONS, PROBLEM_SETS};
use go::sgf::{Colour, Move, NodeId, Tree};

use crate::engine::sgw_root;
use crate::App;

pub const SOLUTION_VISITS: i64 = 4;
const SOLUTION_MOVES: usize = 12;
const SOLVED_POINTS: f64 = 1.5;

#[derive(Default)]
pub struct Learn {
    pub set: String,
    pub index: usize,
    pub start: Option<NodeId>,
    pub lesson: Option<String>,
    pub region: Option<[i32; 4]>,
    pub note_key: Option<(NodeId, i64)>,
}

pub fn learn_dir() -> Option<PathBuf> {
    learn::learn_dir(sgw_root().as_deref())
}

impl App {
    pub fn learn_start_node(&self) -> Option<NodeId> {
        self.learn.start
    }

    pub fn display_region(&self) -> Option<[i32; 4]> {
        if self.selecting_roi {
            return self.roi_sel;
        }
        self.roi.or(self.learn.region)
    }

    pub fn learn_region(&self) -> Option<[i32; 4]> {
        self.learn.region
    }

    pub fn learn_problem_count(&self, set: &str) -> usize {
        learn_dir().map_or(0, |d| learn::problem_files(&d, set).len())
    }

    fn learn_load(&mut self, tree: Tree, status: String) -> Result<(), String> {
        let mut g = Game::new(tree).map_err(|e| format!("Could not set up the game: {e}"))?;
        g.set_current_node(Tree::ROOT).map_err(|e| e.to_string())?;
        self.multiplayer_aids_back();
        self.replace_game(g);
        self.players = Default::default();
        self.say(status, false);
        Ok(())
    }

    pub fn learn_open_lesson(&mut self, index: usize) -> Result<(), String> {
        let dir = learn_dir().ok_or("The Learn files are not installed (set GO_LEARN_DIR)")?;
        let (title, _) = LESSONS[index];
        let bytes = std::fs::read(learn::lesson_path(&dir, index)).map_err(|e| e.to_string())?;
        let tree = learn::problem_tree(&bytes, true).map_err(|e| e.to_string())?;
        self.learn_load(tree, format!("Lesson {} of {}: {title}. Step through it with the arrow keys; KaTrain reads each step and says what it would play.", index + 1, LESSONS.len()))?;
        self.learn.lesson = Some(format!("Lesson {}, {title}", index + 1));
        self.aids.top = true;
        self.request_analysis();
        Ok(())
    }

    pub fn learn_open_problem(&mut self, set: &str, index: i64, with_solution: bool) -> Result<(), String> {
        let dir = learn_dir().ok_or("The Learn files are not installed (set GO_LEARN_DIR)")?;
        let files = learn::problem_files(&dir, set);
        if files.is_empty() {
            return Err("no problems in this set".into());
        }
        let index = index.clamp(0, files.len() as i64 - 1) as usize;
        let name = PROBLEM_SETS.iter().find(|(s, _)| *s == set).map_or(set, |p| p.1);
        let bytes = std::fs::read(&files[index]).map_err(|e| e.to_string())?;
        let tree = learn::problem_tree(&bytes, with_solution).map_err(|e| e.to_string())?;
        let what = if with_solution {
            "the book solution and variations".to_string()
        } else {
            format!("{}. Play your answer: KaTrain replies, and takes back a bad move. Hints show its candidates; Learn -> KaTrain's solution shows its line", learn::side_to_move_text(&tree))
        };
        self.learn_load(tree, format!("{name}, problem {} of {}: {what}.", index + 1, files.len()))?;
        self.learn.set = set.to_string();
        self.learn.index = index;
        if !with_solution {
            self.learn_frame_problem();
        }
        Ok(())
    }

    fn learn_frame_problem(&mut self) {
        let to_play = self.game.tree.initial_player(Tree::ROOT);
        let Some((node, region)) = learn::problem_frame(&mut self.game) else { return };
        self.learn.region = region;
        self.learn.start = Some(node);
        let other = to_play.opponent();
        self.set_player_quiet(to_play, false, true, None);
        self.set_player_quiet(other, true, false, Some("ai:default"));
        self.set_play_mode(0);
        if !self.engine_allowed {
            return;
        }
        if self.analyzer.is_none() {
            self.start_engine();
        }
        if let Some(an) = self.analyzer.clone() {
            let visits = SOLUTION_VISITS * self.visits;
            an.request_in(&mut self.game.tree, node, false, Some(visits), self.learn.region);
        }
    }

    fn set_player_quiet(&mut self, c: Colour, ai: bool, teaching: bool, strategy: Option<&str>) {
        let p = &mut self.players[crate::play::idx(c)];
        p.ai = ai;
        p.teaching = teaching;
        if let Some(s) = strategy {
            p.strategy = s.to_string();
        }
    }

    pub fn learn_reading_done(&self) -> bool {
        let Some(start) = self.learn.start else { return false };
        let t = &self.game.tree;
        t.analysis_complete(start) && t.root_visits(start) as f64 >= 0.9 * (SOLUTION_VISITS * self.visits) as f64
    }

    pub fn learn_solution_line(&self) -> Vec<String> {
        let Some(start) = self.learn.start else { return vec![] };
        learn::solution_line(&self.game.tree, start, self.learn.region, SOLUTION_MOVES)
    }

    pub fn learn_show_solution(&mut self) {
        let Some(start) = self.learn.start else {
            self.say("Open a problem first (Learn: lessons and problems).", false);
            return;
        };
        if !self.learn_reading_done() {
            self.say("KaTrain is still reading this problem; ask again in a moment.", false);
            return;
        }
        let line = self.learn_solution_line();
        if line.is_empty() {
            self.say("KaTrain sees nothing to play here: its best move is to pass.", false);
            return;
        }
        self.set_play_mode(1);
        let _ = self.game.set_current_node(start);
        let first_player = self.game.tree.next_player(start);
        let mut player = first_player;
        for g in &line {
            if let Some(m) = Move::from_gtp(g, player) {
                let _ = self.game.play(m, false);
            }
            player = player.opponent();
        }
        let first = self.game.tree.node(start).children.iter().copied().find(|&c| self.game.tree.single_move(c).ok().flatten().is_some_and(|m| m.gtp() == line[0]));
        if let Some(f) = first {
            let _ = self.game.set_current_node(f);
        }
        let text: Vec<String> = line.iter().enumerate().map(|(i, m)| format!("{} {m}", if (i + usize::from(first_player == Colour::W)) % 2 == 0 { "B" } else { "W" })).collect();
        self.say(format!("KaTrain's solution: {}. Step through it with the arrow keys.", text.join("  ")), false);
        self.after_position_change_inner();
    }

    pub fn learn_after_ai_move(&mut self) {
        let Some(start) = self.learn.start else { return };
        let cur = self.game.current;
        if !self.game.tree.is_pass(cur).unwrap_or(false) {
            return;
        }
        let solver = self.game.tree.next_player(start);
        let (mut lost, mut node) = (0.0, Some(cur));
        while let Some(n) = node {
            if n == start {
                break;
            }
            if self.game.tree.player(n) == solver {
                if let Ok(Some(l)) = self.game.tree.points_lost(n) {
                    lost += l.max(0.0);
                }
            }
            node = self.game.tree.node(n).parent;
        }
        if node.is_none() {
            return;
        }
        let msg = if lost <= SOLVED_POINTS {
            "Solved. KaTrain passes: the fight is settled, and your moves match its reading.".to_string()
        } else {
            format!("KaTrain passes: the fight is settled, but your moves lost {lost:.1} points against its solution (Learn -> KaTrain's solution).")
        };
        self.say(msg, false);
    }

    pub fn learn_step(&mut self) -> bool {
        let Some(title) = self.learn.lesson.clone() else { return false };
        let cur = self.game.current;
        if !self.game.tree.analysis_complete(cur) {
            return false;
        }
        let key = (cur, self.game.tree.root_visits(cur));
        if self.learn.note_key == Some(key) {
            return false;
        }
        self.learn.note_key = Some(key);
        let note = learn::lesson_note(&self.game.tree, cur);
        if note.is_empty() {
            return false;
        }
        self.say(format!("{title}. {note}"), false);
        true
    }
}
