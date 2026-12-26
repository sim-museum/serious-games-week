// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::sgf::{py_strip, Colour, Move, NodeId, SgfError, Tree};
use serde_json::{Map, Value};
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IllegalMove {
    Occupied,
    Ko,
    SingleStoneSuicide,
    Suicide,
    Outside(String),
}

impl IllegalMove {
    pub fn kind(&self) -> &'static str {
        match self {
            IllegalMove::Occupied => "Space occupied",
            IllegalMove::Ko => "Ko",
            IllegalMove::SingleStoneSuicide => "Single stone suicide",
            IllegalMove::Suicide => "Suicide",
            IllegalMove::Outside(_) => "outside",
        }
    }
}

impl fmt::Display for IllegalMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IllegalMove::Outside(m) => write!(f, "Move {m} outside of board coordinates"),
            o => write!(f, "{}", o.kind()),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum GameError {
    Illegal(IllegalMove),
    Sgf(SgfError),
    Replay(String),
}

impl From<SgfError> for GameError {
    fn from(e: SgfError) -> Self {
        GameError::Sgf(e)
    }
}
impl From<IllegalMove> for GameError {
    fn from(e: IllegalMove) -> Self {
        GameError::Illegal(e)
    }
}
impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GameError::Illegal(i) => write!(f, "{i}"),
            GameError::Sgf(s) => write!(f, "{s}"),
            GameError::Replay(s) => write!(f, "Unexpected illegal move ({s})"),
        }
    }
}
impl std::error::Error for GameError {}

#[derive(Debug, Clone, PartialEq)]
pub enum Rules {
    Name(String),
    Dict(Map<String, Value>),
}

const RULESETS: &[(&str, &str)] = &[
    ("jp", "japanese"),
    ("japanese", "japanese"),
    ("cn", "chinese"),
    ("chinese", "chinese"),
    ("ko", "korean"),
    ("korean", "korean"),
    ("aga", "aga"),
    ("tt", "tromp-taylor"),
    ("tromp-taylor", "tromp-taylor"),
    ("nz", "new zealand"),
    ("new zealand", "new zealand"),
    ("stone_scoring", "stone_scoring"),
];

impl Rules {
    pub fn from_ruleset(ruleset: &str) -> Rules {
        if py_strip(ruleset).starts_with('{') {
            if let Ok(Value::Object(m)) = serde_json::from_str::<Value>(ruleset) {
                return Rules::Dict(m);
            }
        }
        let lower = ruleset.to_lowercase();
        let name = RULESETS.iter().find(|(k, _)| *k == lower).map(|(_, v)| *v).unwrap_or("japanese");
        Rules::Name(name.to_string())
    }

    pub fn suicide_allowed(&self) -> bool {
        match self {
            Rules::Name(n) => n == "tromp-taylor" || n == "new zealand",
            Rules::Dict(m) => m.get("suicide").is_some_and(py_truthy),
        }
    }

    pub fn to_json(&self) -> Value {
        match self {
            Rules::Name(n) => Value::String(n.clone()),
            Rules::Dict(m) => Value::Object(m.clone()),
        }
    }
}

pub fn py_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

pub struct MistakeStop<'a> {
    pub thr: f64,
    pub is_ai: &'a dyn Fn(Colour) -> bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UndoSteps {
    N(usize),
    Branch,
    MainBranch,
}

#[derive(Clone)]
pub struct Game {
    pub tree: Tree,
    pub current: NodeId,
    pub board: Vec<Vec<i32>>,
    pub chains: Vec<Vec<Move>>,
    pub prisoners: Vec<Move>,
    pub last_capture: Vec<Move>,
    pub external_game: bool,
    pub end_states: std::collections::HashMap<NodeId, String>,
}

impl Game {
    pub fn new(mut tree: Tree) -> Result<Game, GameError> {
        let external_game = !crate::sgf::written_by_us(tree.node(0).get("AP").unwrap_or(""));
        let handicap = tree.handicap();
        let mut num_black = 0;
        let mut node = Tree::ROOT;
        while let Some(&first) = tree.node(node).children.first() {
            node = first;
            if tree.player(node) == Colour::B {
                num_black += 1;
            } else {
                break;
            }
        }
        if handicap >= 2
            && tree.placements(0)?.is_empty()
            && num_black != handicap
            && !(tree.node(0).children.first().is_some_and(|&c| tree.placements(c).map(|p| !p.is_empty()).unwrap_or(false)))
        {
            tree.place_handicap_stones(0, handicap, false)?;
        }
        if tree.node(0).get("RU").is_none_or(|s| s.is_empty()) {
            tree.set_property(0, "RU", vec!["japanese".to_string()]);
        }
        let mut g = Game {
            tree,
            current: Tree::ROOT,
            board: vec![],
            chains: vec![],
            prisoners: vec![],
            last_capture: vec![],
            external_game,
            end_states: Default::default(),
        };
        g.set_current_node(Tree::ROOT)?;
        Ok(g)
    }

    pub fn new_game(props: &[(&str, &str)], handicap: i64) -> Result<Game, GameError> {
        let mut all: Vec<(&str, &str)> = vec![("GM", "1"), ("FF", "4"), ("SZ", "19"), ("KM", "6.5"), ("RU", "japanese")];
        for (k, v) in props {
            if let Some(e) = all.iter_mut().find(|(ek, _)| ek == k) {
                e.1 = v;
            } else {
                all.push((k, v));
            }
        }
        let mut tree = Tree::with_root_properties(&all);
        if handicap != 0 {
            tree.place_handicap_stones(0, handicap, false)?;
        }
        let mut g = Game {
            tree,
            current: Tree::ROOT,
            board: vec![],
            chains: vec![],
            prisoners: vec![],
            last_capture: vec![],
            external_game: false,
            end_states: Default::default(),
        };
        g.set_current_node(Tree::ROOT)?;
        Ok(g)
    }

    pub fn from_sgf_bytes(bytes: &[u8]) -> Result<Game, GameError> {
        let mut tree = crate::sgf::parse_sgf_bytes(bytes)?;
        for id in 0..tree.nodes.len() {
            if tree.nodes[id].analysis_from_sgf.is_some() {
                tree.load_analysis(id);
            }
        }
        let mut g = Game::new(tree)?;
        g.set_current_node(Tree::ROOT)?;
        Ok(g)
    }

    pub fn end_state(&self, node: NodeId) -> Option<&str> {
        self.end_states.get(&node).map(|s| s.as_str())
    }

    pub fn analyze_undo(&mut self, node: NodeId, thresholds: &[f64], prompts: &[f64]) -> Option<(bool, f64)> {
        let t = &self.tree;
        let parent = t.node(node).parent.unwrap_or(0);
        if t.node(node).auto_undo.is_some() || !t.node(node).children.is_empty() || !t.analysis_complete(node) || !t.analysis_complete(parent) {
            return None;
        }
        let lost = t.points_lost(node).ok().flatten()?;
        let mut i = 0;
        while i < thresholds.len() && lost < thresholds[i] {
            i += 1;
        }
        let n = prompts.get(i).copied().unwrap_or(0.0);
        let siblings = t.node(parent).children.len();
        let undo = if n == 0.0 {
            false
        } else if n < 1.0 {
            t.node(node).undo_threshold < n && siblings == 1
        } else {
            siblings as f64 <= n
        };
        self.tree.nodes[node].auto_undo = Some(undo);
        if undo {
            let _ = self.undo(UndoSteps::N(1));
        }
        Some((undo, lost))
    }

    pub fn board_size(&self) -> Result<(i32, i32), SgfError> {
        self.tree.board_size()
    }
    pub fn komi(&self) -> f64 {
        self.tree.komi()
    }
    pub fn rules(&self) -> Rules {
        Rules::from_ruleset(&self.tree.ruleset())
    }

    fn init_state(&mut self) -> Result<(), SgfError> {
        let (bx, by) = self.board_size()?;
        self.board = vec![vec![-1; bx.max(0) as usize]; by.max(0) as usize];
        self.chains.clear();
        self.prisoners.clear();
        self.last_capture.clear();
        Ok(())
    }

    fn calculate_groups(&mut self) -> Result<(), GameError> {
        self.init_state()?;
        for node in self.tree.nodes_from_root(self.current) {
            for m in self.tree.move_with_placements(node)? {
                self.validate_move_and_update_chains(&m, true)
                    .map_err(|e| GameError::Replay(e.to_string()))?;
            }
            let clear = self.tree.clear_placements(node)?;
            if !clear.is_empty() {
                let clear_coords: Vec<Option<(i32, i32)>> = clear.iter().map(|c| c.coords).collect();
                let stones: Vec<Move> = self
                    .chains
                    .iter()
                    .flatten()
                    .filter(|m| !clear_coords.contains(&m.coords))
                    .copied()
                    .collect();
                self.init_state()?;
                for m in stones {
                    self.validate_move_and_update_chains(&m, true)
                        .map_err(|e| GameError::Replay(e.to_string()))?;
                }
            }
        }
        Ok(())
    }

    fn neighbours(&self, moves: &[Move]) -> Vec<i32> {
        let (bx, by) = (self.board[0].len() as i32, self.board.len() as i32);
        let mut out = vec![];
        for m in moves {
            let (x, y) = m.coords.unwrap();
            for (dy, dx) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let (nx, ny) = (x + dx, y + dy);
                if 0 <= nx && nx < bx && 0 <= ny && ny < by {
                    out.push(self.board[ny as usize][nx as usize]);
                }
            }
        }
        out
    }

    fn validate_move_and_update_chains(&mut self, mv: &Move, ignore_ko: bool) -> Result<(), IllegalMove> {
        let ko_or_snapback = self.last_capture.len() == 1 && self.last_capture[0] == *mv;
        self.last_capture.clear();
        let Some((x, y)) = mv.coords else { return Ok(()) };
        let (bx, by) = (self.board.first().map_or(0, |r| r.len()) as i32, self.board.len() as i32);
        if x < 0 || x >= bx || y < 0 || y >= by {
            return Err(IllegalMove::Outside(mv.repr()));
        }
        if self.board[y as usize][x as usize] != -1 {
            return Err(IllegalMove::Occupied);
        }
        let player = mv.player;
        let nb_set: crate::pyset::PySet<i32> = crate::pyset::PySet::from_points(self.neighbours(&[*mv]));
        let nb_chains: Vec<i32> =
            crate::pyset::PySet::from_points(nb_set.iter().filter(|&c| c >= 0 && self.chains[c as usize][0].player == player)).iter().collect();
        let this_chain: i32;
        if !nb_chains.is_empty() {
            this_chain = nb_chains[0];
            for row in self.board.iter_mut() {
                for sq in row.iter_mut() {
                    if nb_chains.contains(sq) {
                        *sq = nb_chains[0];
                    }
                }
            }
            for &oc in &nb_chains[1..] {
                let moved = std::mem::take(&mut self.chains[oc as usize]);
                self.chains[nb_chains[0] as usize].extend(moved);
            }
            self.chains[nb_chains[0] as usize].push(*mv);
        } else {
            this_chain = self.chains.len() as i32;
            self.chains.push(vec![*mv]);
        }
        self.board[y as usize][x as usize] = this_chain;

        let opp_set: crate::pyset::PySet<i32> = crate::pyset::PySet::from_points(self.neighbours(&[*mv]));
        let opp: Vec<i32> =
            crate::pyset::PySet::from_points(opp_set.iter().filter(|&c| c >= 0 && self.chains[c as usize][0].player != player)).iter().collect();
        for c in opp {
            let chain = self.chains[c as usize].clone();
            if !self.neighbours(&chain).contains(&-1) {
                self.last_capture.extend(chain.iter().copied());
                for om in &chain {
                    let (ox, oy) = om.coords.unwrap();
                    self.board[oy as usize][ox as usize] = -1;
                }
                self.chains[c as usize] = vec![];
            }
        }
        if ko_or_snapback && self.last_capture.len() == 1 && !ignore_ko {
            return Err(IllegalMove::Ko);
        }
        let lc = self.last_capture.clone();
        self.prisoners.extend(lc);

        let this = self.chains[this_chain as usize].clone();
        if !self.neighbours(&this).contains(&-1) {
            if this.len() == 1 {
                return Err(IllegalMove::SingleStoneSuicide);
            } else if self.rules().suicide_allowed() {
                self.last_capture.extend(this.iter().copied());
                for om in &this {
                    let (ox, oy) = om.coords.unwrap();
                    self.board[oy as usize][ox as usize] = -1;
                }
                self.chains[this_chain as usize] = vec![];
                let lc = self.last_capture.clone();
                self.prisoners.extend(lc);
            } else {
                return Err(IllegalMove::Suicide);
            }
        }
        Ok(())
    }

    pub fn play(&mut self, mv: Move, ignore_ko: bool) -> Result<NodeId, GameError> {
        let (bx, by) = self.board_size()?;
        if let Some((x, y)) = mv.coords {
            if !(0 <= x && x < bx && 0 <= y && y < by) {
                return Err(IllegalMove::Outside(mv.repr()).into());
            }
        }
        if let Err(e) = self.validate_move_and_update_chains(&mv, ignore_ko) {
            self.calculate_groups()?;
            return Err(e.into());
        }
        let node = self.tree.play_child(self.current, mv)?;
        self.current = node;
        for n in self.tree.nodes_from_root(node) {
            self.tree.nodes[n].taken_back = false;
        }
        Ok(node)
    }

    pub fn sync_branch(&mut self, moves: &[Move]) -> Result<NodeId, GameError> {
        let mut node = Tree::ROOT;
        for m in moves {
            node = self.tree.play_child(node, *m)?;
        }
        Ok(node)
    }

    pub fn set_current_node(&mut self, node: NodeId) -> Result<(), GameError> {
        self.current = node;
        self.calculate_groups()
    }

    pub fn add_setup_node(&mut self, key: &str, points: Vec<String>) -> Result<NodeId, GameError> {
        let old = self.current;
        let node = self.tree.add_child(old, vec![(key.to_string(), points)]);
        match self.set_current_node(node) {
            Ok(()) => Ok(node),
            Err(e) => {
                self.tree.remove_child(old, node);
                self.set_current_node(old)?;
                Err(e)
            }
        }
    }

    pub fn undo(&mut self, steps: UndoSteps) -> Result<(), GameError> {
        self.undo_stop(steps, None)
    }

    pub fn undo_stop(&mut self, steps: UndoSteps, stop: Option<MistakeStop>) -> Result<(), GameError> {
        let mut cn = self.current;
        let (n_times, break_on_branch, break_on_main) = match steps {
            UndoSteps::N(n) => (n, false, false),
            UndoSteps::Branch => (9999, true, false),
            UndoSteps::MainBranch => (9999, false, true),
        };
        let mut last_branching = cn;
        for _ in 0..n_times {
            if let Some(s) = &stop {
                if self.is_mistake(cn, s) {
                    let p = self.tree.node(cn).parent.unwrap_or(cn);
                    return self.set_current_node(p);
                }
            }
            let previous = cn;
            if let Some(f) = self.tree.node(cn).shortcut_from {
                cn = f;
            } else {
                match self.tree.node(cn).parent {
                    Some(p) => cn = p,
                    None => break,
                }
            }
            if break_on_branch && self.tree.node(cn).children.len() > 1 {
                break;
            } else if break_on_main && self.tree.ordered_children(cn)[0] != previous {
                last_branching = cn;
            }
        }
        if break_on_main {
            cn = last_branching;
        }
        if cn != self.current {
            self.set_current_node(cn)?;
        }
        Ok(())
    }

    fn is_mistake(&self, n: NodeId, s: &MistakeStop) -> bool {
        self.tree.points_lost(n).ok().flatten().is_some_and(|l| l >= s.thr) && !(s.is_ai)(self.tree.player(n))
    }

    pub fn redo(&mut self, n_times: usize) -> Result<(), GameError> {
        self.redo_stop(n_times, None)
    }

    pub fn redo_stop(&mut self, n_times: usize, stop: Option<MistakeStop>) -> Result<(), GameError> {
        let mut cn = self.current;
        for step in 0..n_times {
            if !self.tree.node(cn).children.is_empty() {
                let child = self.tree.ordered_children(cn)[0];
                cn = self.tree.node(cn).shortcuts_to.iter().find(|&&(_, v)| v == child).map_or(child, |&(m, _)| m);
            }
            if let Some(s) = &stop {
                if step > 0 && self.is_mistake(cn, s) {
                    let p = self.tree.node(cn).parent.unwrap_or(cn);
                    return self.set_current_node(p);
                }
            }
        }
        if stop.is_none() {
            self.set_current_node(cn)?;
        }
        Ok(())
    }

    pub fn take_back(&mut self, n_times: usize) -> Result<(), GameError> {
        let cn = self.current;
        self.undo(UndoSteps::N(n_times))?;
        let path = self.tree.nodes_from_root(cn);
        let new = self.current;
        if new != cn {
            if let Some(i) = path.iter().position(|&n| n == new) {
                self.tree.nodes[path[i + 1]].taken_back = true;
            }
        }
        Ok(())
    }

    pub fn stones(&self) -> Vec<Move> {
        self.chains.iter().flatten().copied().collect()
    }

    pub fn prisoner_count(&self) -> (usize, usize) {
        let b = self.prisoners.iter().filter(|m| m.player == Some(Colour::B)).count();
        let w = self.prisoners.iter().filter(|m| m.player == Some(Colour::W)).count();
        (b, w)
    }

    pub fn canon_state(&self) -> String {
        let (sx, sy) = (self.board[0].len(), self.board.len());
        let mut rows = vec![];
        for y in 0..sy {
            let mut row = String::new();
            for x in 0..sx {
                let c = self.board[y][x];
                row.push(if c < 0 { '-' } else { self.chains[c as usize][0].player.unwrap().ch() });
            }
            rows.push(row);
        }
        let pt = |m: &Move| {
            let (x, y) = m.coords.unwrap();
            format!("{}:{},{}", m.player.unwrap().ch(), x, y)
        };
        let mut chains: Vec<String> = self
            .chains
            .iter()
            .filter(|c| !c.is_empty())
            .map(|c| {
                let mut stones: Vec<(i32, i32)> = c.iter().map(|m| m.coords.unwrap()).collect();
                stones.sort();
                format!(
                    "{}:{}",
                    c[0].player.unwrap().ch(),
                    stones.iter().map(|(x, y)| format!("{x},{y}")).collect::<Vec<_>>().join(";")
                )
            })
            .collect();
        chains.sort();
        let mut pr: Vec<String> = self.prisoners.iter().map(pt).collect();
        pr.sort();
        let mut lc: Vec<String> = self.last_capture.iter().map(pt).collect();
        lc.sort();
        format!("{}\n#{}\n#{}\n#{}", rows.join("\n"), chains.join("|"), pr.join("|"), lc.join("|"))
    }

    pub fn state_hash(&self) -> String {
        fnv1a(&self.canon_state())
    }
}

pub fn fnv1a(text: &str) -> String {
    let mut h: u64 = 0xCBF29CE484222325;
    for b in text.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100000001B3);
    }
    format!("{h:016x}")
}

impl Game {
    pub fn insert_start(&self) -> Option<NodeId> {
        self.tree.ordered_children(self.current).first().copied()
    }

    pub fn insert_delete(&mut self, insert_after: NodeId) -> bool {
        let cn = self.current;
        if self.tree.nodes_from_root(insert_after).contains(&cn) {
            return false;
        }
        let Some(p) = self.tree.node(cn).parent else { return false };
        self.tree.remove_child(p, cn);
        self.current = p;
        let _ = self.calculate_groups();
        true
    }

    pub fn insert_finish(&mut self, insert_after: NodeId) -> usize {
        let Some(parent) = self.tree.node(insert_after).parent else { return 0 };
        let mut copy_to = self.current;
        if copy_to == parent {
            return 0;
        }
        let above = self.tree.nodes_from_root(parent);
        let already: Vec<Move> = self
            .tree
            .nodes_from_root(copy_to)
            .into_iter()
            .filter(|n| !above.contains(n))
            .filter_map(|n| self.tree.single_move(n).ok().flatten())
            .collect();
        let mut copy_from = insert_after;
        let mut made = 0;
        'copy: loop {
            for m in self.tree.move_with_placements(copy_from).unwrap_or_default() {
                if already.contains(&m) {
                    continue;
                }
                if self.validate_move_and_update_chains(&m, true).is_err() {
                    break 'copy;
                }
                let props: Vec<(String, Vec<String>)> = self.tree.node(copy_from).properties.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
                copy_to = self.tree.add_child(copy_to, props);
                made += 1;
            }
            match self.tree.ordered_children(copy_from).first() {
                Some(&k) => copy_from = k,
                None => break,
            }
        }
        let _ = self.calculate_groups();
        made
    }
}

#[cfg(test)]
mod insert_tests {
    use super::*;

    fn game(moves: &[(i32, i32)]) -> Game {
        let mut g = Game::new_game(&[("SZ", "9")], 0).unwrap();
        for &(x, y) in moves {
            let m = Move::new(Some((x, y)), g.tree.next_player(g.current));
            g.play(m, false).unwrap();
        }
        g
    }

    fn coords(g: &Game, n: NodeId) -> Option<(i32, i32)> {
        g.tree.single_move(n).unwrap().unwrap().coords
    }

    #[test]
    fn the_old_line_is_replayed_behind_the_inserted_moves() {
        let mut g = game(&[(0, 0), (1, 1), (2, 2), (3, 3)]);
        let first = g.tree.node(Tree::ROOT).children[0];
        g.set_current_node(first).unwrap();
        let after = g.insert_start().unwrap();
        assert_eq!(coords(&g, after), Some((1, 1)));
        for p in [(5, 5), (6, 6)] {
            let m = Move::new(Some(p), g.tree.next_player(g.current));
            g.play(m, false).unwrap();
        }
        let tip = g.current;
        let n = g.insert_finish(after);
        assert_eq!(n, 3, "the old moves after the first one (1,1) (2,2) (3,3) follow the inserted ones");
        let mut at = tip;
        let mut got = vec![];
        while let Some(&c) = g.tree.node(at).children.first() {
            got.push(coords(&g, c));
            at = c;
        }
        assert_eq!(got, vec![Some((1, 1)), Some((2, 2)), Some((3, 3))]);
        assert_eq!(g.current, tip, "the current node stays where the insertion ended");
    }

    #[test]
    fn deleting_and_the_empty_insertion() {
        let mut g = game(&[(0, 0), (1, 1), (2, 2)]);
        let first = g.tree.node(Tree::ROOT).children[0];
        g.set_current_node(first).unwrap();
        let after = g.insert_start().unwrap();
        let m = Move::new(Some((5, 5)), g.tree.next_player(g.current));
        let tip = g.play(m, false).unwrap();
        assert!(g.insert_delete(after), "an inserted node can be deleted");
        assert_eq!(g.current, first);
        assert!(!g.tree.node(first).children.contains(&tip));
        assert!(!g.insert_delete(after), "the position before the insertion is not deletable");
        assert_eq!(g.insert_finish(after), 0, "nothing inserted: nothing copied");
    }
}
