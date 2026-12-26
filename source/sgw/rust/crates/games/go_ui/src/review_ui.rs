// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::App;
use go::sgf::{NodeId, Tree};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReviewView {
    pub on: bool,
    pub note_on: bool,
    pub note: String,
    pub keys: bool,
    pub var: i32,
    pub var_text: String,
    pub saved: String,
}

pub const VAR_ENGINE: &str = "Engine's line (V)";
pub const VAR_OTHER: &str = "Other line (V)";
pub const VAR_BACK: &str = "Back to the game (V)";
pub const NO_NOTE: &str = "No note on this move.";

fn home_short(p: &Path) -> String {
    let s = p.display().to_string();
    match std::env::var("HOME") {
        Ok(h) if !h.is_empty() && s.starts_with(&h) => format!("~{}", &s[h.len()..]),
        _ => s,
    }
}

impl App {
    pub fn main_line(&self) -> Vec<NodeId> {
        let t = &self.game.tree;
        let mut v = vec![Tree::ROOT];
        let mut n = Tree::ROOT;
        while let Some(&c) = t.ordered_children(n).first() {
            v.push(c);
            n = c;
        }
        v
    }

    pub fn has_notes(&self) -> bool {
        self.game.tree.nodes.iter().any(|n| !n.note.trim().is_empty())
    }

    pub fn game_finished(&self) -> bool {
        !self.game.end_states.is_empty() || self.game.tree.node(Tree::ROOT).get("RE").is_some_and(|r| !r.trim().is_empty()) || self.end_result().is_some()
    }

    pub fn review_on(&self) -> bool {
        (self.has_notes() || self.game_finished()) && !(self.net_in_game() && !self.net_game_over())
    }

    fn line_pos(&self, line: &[NodeId]) -> (usize, bool) {
        let t = &self.game.tree;
        let mut n = self.game.current;
        let mut on = true;
        loop {
            if let Some(i) = line.iter().position(|&x| x == n) {
                return (i, on);
            }
            on = false;
            match t.node(n).parent {
                Some(p) => n = p,
                None => return (0, false),
            }
        }
    }

    pub fn key_moments(&self) -> Vec<NodeId> {
        let t = &self.game.tree;
        let line = self.main_line();
        let marked = |n: NodeId| {
            let note = &t.node(n).note;
            note.contains("\nKey moment") || note.contains("\nTurning point") || t.node(n).parent.is_some_and(|p| t.node(p).children.len() > 1)
        };
        let v: Vec<NodeId> = line.iter().copied().skip(1).filter(|&n| marked(n)).collect();
        if !v.is_empty() {
            return v;
        }
        let th = self.cfg.trainer_thresholds();
        let thr = if th.len() >= 4 { th[th.len() - 4] } else { 3.0 };
        line.iter().copied().skip(1).filter(|&n| t.points_lost(n).ok().flatten().is_some_and(|l| l >= thr)).collect()
    }

    pub fn review_key(&mut self, dir: i32) {
        let keys = self.key_moments();
        if keys.is_empty() {
            self.say("This game has no key moments (no other lines and no large mistakes).", false);
            return;
        }
        let line = self.main_line();
        let (i, on) = self.line_pos(&line);
        let idx = |n: NodeId| line.iter().position(|&x| x == n).unwrap_or(0);
        let target = if dir > 0 { keys.iter().position(|&k| idx(k) > i) } else { keys.iter().rposition(|&k| idx(k) < i || (!on && idx(k) <= i)) };
        match target {
            Some(k) => {
                self.goto(keys[k]);
                let n = self.game.tree.depth(keys[k]).unwrap_or(0);
                let more = if self.var_state().0 == 1 { " V shows the other line." } else { "" };
                self.say(format!("Key moment {} of {}: move {n}.{more}", k + 1, keys.len()), false);
            }
            None => self.say(if dir > 0 { "No later key moment (Shift+J goes back)." } else { "No earlier key moment (J goes on)." }, false),
        }
    }

    pub fn var_state(&self) -> (i32, &'static str) {
        let t = &self.game.tree;
        let line = self.main_line();
        let (_, on) = self.line_pos(&line);
        if !on {
            return (2, VAR_BACK);
        }
        let cur = self.game.current;
        if let Some(p) = t.node(cur).parent {
            if let Some(&sib) = t.ordered_children(p).get(1) {
                let engine = t.node(sib).note.starts_with("The engine's line");
                return (1, if engine { VAR_ENGINE } else { VAR_OTHER });
            }
        }
        (0, VAR_ENGINE)
    }

    pub fn review_var(&mut self) {
        let t = &self.game.tree;
        match self.var_state().0 {
            1 => {
                let p = t.node(self.game.current).parent.unwrap_or(Tree::ROOT);
                let sib = t.ordered_children(p)[1];
                self.goto(sib);
                self.say("The other line: Right / Left step through it; V or \"Back to the game\" returns to the move played.", false);
            }
            2 => {
                let line = self.main_line();
                let (i, _) = self.line_pos(&line);
                let back = line.get(i + 1).copied().unwrap_or(line[i]);
                self.goto(back);
                self.say("Back on the game's moves.", false);
            }
            _ => self.say("There is no other line at this move.", false),
        }
    }

    pub fn review_view(&self) -> ReviewView {
        let on = self.review_on();
        if !on {
            return ReviewView::default();
        }
        let note_on = self.has_notes();
        let note = self.game.tree.node(self.game.current).note.trim().to_string();
        let (var, var_text) = self.var_state();
        let saved = match &self.annot.last {
            Some((sgf, _)) => format!(
                "Saved: {} + .pdf in {}",
                sgf.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
                sgf.parent().map(home_short).unwrap_or_default()
            ),
            None => String::new(),
        };
        ReviewView { on, note_on, note: if note.is_empty() { NO_NOTE.into() } else { note }, keys: !self.key_moments().is_empty(), var, var_text: var_text.into(), saved }
    }

    pub fn replay_saved(&mut self) -> bool {
        let Some(f) = self.annot.last.as_ref().map(|(s, _)| s.clone()).filter(|p| p.exists()) else { return false };
        if self.annot.replaying.as_ref() == Some(&f) {
            return false;
        }
        self.replay_file(&f)
    }

    pub fn replay_file(&mut self, f: &PathBuf) -> bool {
        let r = std::fs::read(f).map_err(|e| format!("Could not read {}: {e}", f.display())).and_then(|b| self.load_sgf_with(&b, false, true));
        match r {
            Ok(()) => {
                self.annot.replaying = Some(f.clone());
                let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                self.say(format!("Replaying {name}: Right / Left step through the moves, J / Shift+J the key moments, V the engine's line."), false);
                true
            }
            Err(e) => {
                self.say(e, true);
                false
            }
        }
    }
}
