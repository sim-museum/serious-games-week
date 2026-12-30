// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::{HashMap, HashSet};

use go::sgf::{NodeId, Tree};
use slint::Color;

use crate::view::{eval_class, theme_colors};
use crate::{App, TLabel, TNode};

pub const MARGIN: f32 = 30.0;
const NEUTRAL: [f32; 3] = [0.72, 0.72, 0.72];

pub struct Layout {
    pub place: HashMap<NodeId, (i32, i32)>,
    pub faded: HashSet<NodeId>,
    pub active: HashSet<NodeId>,
}

fn shown_children(t: &Tree, n: NodeId) -> Vec<NodeId> {
    let node = t.node(n);
    t.ordered_children(n).into_iter().map(|c| node.shortcuts_to.iter().find(|&&(_, v)| v == c).map_or(c, |&(m, _)| m)).collect()
}

fn shown_parent(t: &Tree, n: NodeId) -> NodeId {
    t.node(n).shortcut_from.or(t.node(n).parent).unwrap_or(Tree::ROOT)
}

pub fn layout(t: &Tree, current: NodeId) -> Layout {
    let mut place: HashMap<NodeId, (i32, i32)> = HashMap::new();
    let mut faded = HashSet::new();
    let mut next_col: HashMap<i32, i32> = HashMap::new();
    place.insert(Tree::ROOT, (0, 0));
    let mut stack: Vec<NodeId> = shown_children(t, Tree::ROOT).into_iter().rev().collect();
    while let Some(n) = stack.pop() {
        let parent = shown_parent(t, n);
        let (pc, pr) = place[&parent];
        let row = pr + 1;
        let col = (*next_col.get(&row).unwrap_or(&0)).max(pc);
        next_col.insert(row, col + 1);
        let above = *next_col.get(&(row - 1)).unwrap_or(&0);
        next_col.insert(row - 1, above.max(col + 1));
        place.insert(n, (col, row));
        if t.node(n).taken_back || faded.contains(&parent) {
            faded.insert(n);
        }
        stack.extend(shown_children(t, n).into_iter().rev());
    }
    let mut active: HashSet<NodeId> = t.nodes_from_root(current).into_iter().collect();
    let mut n = current;
    while !t.node(n).children.is_empty() {
        let kids = t.ordered_children(n);
        let first = kids[0];
        let next = if !t.node(first).taken_back { Some(first) } else if faded.contains(&n) { Some(first) } else { None };
        match next {
            Some(c) => {
                active.insert(c);
                n = c;
            }
            None => break,
        }
    }
    Layout { place, faded, active }
}

pub fn reachable(t: &Tree) -> usize {
    let mut n = 0;
    let mut stack = vec![Tree::ROOT];
    while let Some(x) = stack.pop() {
        n += 1;
        stack.extend(t.node(x).children.iter().copied());
    }
    n
}

pub fn describe(a: &App, node: NodeId, lay: &Layout) -> String {
    let t = &a.game.tree;
    if node == Tree::ROOT {
        return "Start of the game".into();
    }
    let mut parts = vec![format!("Move {}", t.depth(node).unwrap_or(0))];
    if let Ok(Some(m)) = t.single_move(node) {
        let who = if m.player == Some(go::sgf::Colour::B) { "Black" } else { "White" };
        parts.push(format!("{who} {}", if m.is_pass() { "pass".to_string() } else { m.gtp() }));
        if !m.is_pass() {
            if let Some(shape) = t.shape_name(node) {
                parts.push(shape);
            }
        }
    }
    if let Ok(Some(l)) = t.points_lost(node) {
        parts.push(format!("lost {l:.1}"));
    }
    if lay.faded.contains(&node) {
        parts.push("taken back".into());
    }
    let mut text = parts.join(" · ");
    if let Some(line) = t.node(node).note.trim().lines().next() {
        text += "\n";
        text += &line.chars().take(80).collect::<String>();
    }
    text
}

pub struct TreeData {
    pub nodes: Vec<TNode>,
    pub labels: Vec<TLabel>,
    pub edges: [String; 4],
    pub width: f32,
    pub height: f32,
    pub grid: f32,
    pub cur_y: f32,
}

fn col(c: [f32; 3], alpha: f32) -> Color {
    Color::from_argb_f32(alpha, c[0], c[1], c[2])
}

pub fn build(a: &App, grid: f32) -> TreeData {
    build_dir(a, grid, false)
}

pub fn build_dir(a: &App, grid: f32, across: bool) -> TreeData {
    let t = &a.game.tree;
    let cur = a.game.current;
    let lay = layout(t, cur);
    let g = grid;
    let r = g * 0.27;
    let colors = theme_colors(&a.cfg);
    let thr = a.cfg.trainer_thresholds();
    let out = |x: f32, y: f32| -> (f32, f32) { if across { (y - g / 2.0 + 4.0, x - MARGIN + 2.0) } else { (x, y) } };
    let xy = |n: NodeId| -> (f32, f32) {
        let (c, row) = lay.place[&n];
        (MARGIN + (c as f32 + 0.5) * g, (row as f32 + 0.5) * g + g / 2.0)
    };
    let cols = lay.place.values().map(|p| p.0).max().unwrap_or(0) + 1;
    let rows = lay.place.values().map(|p| p.1).max().unwrap_or(0) + 1;
    let mut edges: [String; 4] = Default::default();
    let mut ids: Vec<NodeId> = lay.place.keys().copied().collect();
    ids.sort_unstable();
    for &n in &ids {
        if n == Tree::ROOT {
            continue;
        }
        let par = shown_parent(t, n);
        let Some(_) = lay.place.get(&par) else { continue };
        let on = lay.active.contains(&n) && lay.active.contains(&par);
        let fd = lay.faded.contains(&n);
        let k = usize::from(on) * 2 + usize::from(fd);
        let ((x, y), (px, py)) = (xy(n), xy(par));
        let s = &mut edges[k];
        let (p0, p2) = (out(px, py), out(x, y));
        if (x - px).abs() < 1.0 || x - px <= g + 1.0 {
            s.push_str(&format!("M {:.1} {:.1} L {:.1} {:.1} ", p0.0, p0.1, p2.0, p2.1));
        } else {
            let p1 = out(x - g, py);
            s.push_str(&format!("M {:.1} {:.1} L {:.1} {:.1} L {:.1} {:.1} ", p0.0, p0.1, p1.0, p1.1, p2.0, p2.1));
        }
    }
    let mut nodes = vec![];
    for &n in &ids {
        let (x, y) = { let (x, y) = xy(n); out(x, y) };
        let is_root = n == Tree::ROOT;
        let fill = if is_root {
            [0.0; 3]
        } else {
            match t.points_lost(n).ok().flatten() {
                Some(l) => colors[eval_class(&thr, l)],
                None => NEUTRAL,
            }
        };
        let alpha = (if lay.active.contains(&n) { 1.0 } else { 0.6 }) * (if lay.faded.contains(&n) { 0.45 } else { 1.0 });
        nodes.push(TNode {
            id: n as i32,
            x,
            y,
            r,
            fill: if is_root { Color::from_argb_u8(0, 0, 0, 0) } else { col(fill, alpha) },
            edge: if is_root { Color::from_argb_f32(0.8, 0.95, 0.95, 0.95) } else { Color::from_argb_f32(alpha, 0.1, 0.1, 0.1) },
            square: !is_root && !t.node(n).note.is_empty(),
            ring: n == cur,
            root: is_root,
        });
    }
    let mut labels = vec![];
    let mut row = 10;
    while row < rows {
        labels.push(TLabel { y: (row as f32 + 0.5) * g + g / 2.0, text: row.to_string().into() });
        row += 10;
    }
    let (cx, cy) = { let (x, y) = xy(cur); out(x, y) };
    if across {
        return TreeData { nodes, labels: vec![], edges, width: rows as f32 * g + 8.0, height: cols as f32 * g + 4.0, grid: g, cur_y: cx };
    }
    TreeData { nodes, labels, edges, width: MARGIN + cols as f32 * g + 8.0, height: rows as f32 * g + g, grid: g, cur_y: cy }
}

pub fn grid_for(height: f32) -> f32 {
    (height / 40.0).floor().clamp(18.0, 30.0)
}

pub fn make_main_branch(g: &mut go::game::Game, node: NodeId) {
    if g.tree.node(node).parent.is_none() {
        return;
    }
    let mut n = node;
    while let Some(p) = g.tree.node(n).parent {
        let kids = &mut g.tree.nodes[p].children;
        kids.retain(|&c| c != n);
        kids.insert(0, n);
        n = p;
    }
    let _ = g.set_current_node(node);
}

pub fn delete_node(g: &mut go::game::Game, node: NodeId) {
    let Some(p) = g.tree.node(node).parent else { return };
    if let Some(from) = g.tree.node(node).shortcut_from {
        let via: Vec<NodeId> = g.tree.node(from).shortcuts_to.iter().filter(|&&(m, _)| m == node).map(|&(_, v)| v).collect();
        g.tree.remove_shortcut(node);
        if let Some(&v) = via.first() {
            g.tree.nodes[from].children.retain(|&c| c != v);
        }
        let _ = g.set_current_node(from);
        return;
    }
    g.tree.nodes[p].children.retain(|&c| c != node);
    let _ = g.set_current_node(p);
}

pub fn toggle_collapse(g: &mut go::game::Game, node: NodeId) {
    if g.tree.node(node).parent.is_none() {
        return;
    }
    if g.tree.node(node).shortcut_from.is_some() {
        g.tree.remove_shortcut(node);
    } else {
        let mut n = g.tree.node(node).parent.expect("parent");
        while g.tree.node(n).children.len() == 1 && n != Tree::ROOT && g.tree.node(n).shortcut_from.is_none() {
            n = g.tree.node(n).parent.expect("parent");
        }
        g.tree.add_shortcut(n, node);
    }
}

pub fn prune_branch(g: &mut go::game::Game, node: NodeId) {
    if g.tree.node(node).parent.is_none() {
        return;
    }
    let mut n = node;
    while let Some(p) = g.tree.node(n).parent {
        g.tree.nodes[p].children = vec![n];
        n = p;
    }
    let _ = g.set_current_node(node);
}

impl App {
    pub fn tree_wanted(&self) -> bool {
        self.cfg.b("ui_state/sabaki_tree", false) && self.play_mode == 1 && self.zen < 2 && self.analysis_shown()
    }

    pub fn toggle_tree_view(&mut self) {
        let on = !self.cfg.b("ui_state/sabaki_tree", false);
        self.cfg.set("ui_state/sabaki_tree", serde_json::json!(on));
        let _ = self.cfg.save();
        if on && self.play_mode != 1 {
            self.set_play_mode(1);
        }
        self.say(format!("Tree view {}.", if on { "on (Analysis mode)" } else { "off" }), false);
    }

    pub fn tree_branch_action(&mut self, action: &str, node: NodeId) {
        if node == Tree::ROOT || node >= self.game.tree.nodes.len() {
            return;
        }
        if self.net_in_game() && action != "collapse" {
            self.say("In a network game the moves stay as both players played them.", false);
            return;
        }
        match action {
            "main" => make_main_branch(&mut self.game, node),
            "delete" => delete_node(&mut self.game, node),
            "prune" => prune_branch(&mut self.game, node),
            "collapse" => toggle_collapse(&mut self.game, node),
            _ => return,
        }
        self.after_position_change();
    }

    pub fn switch_branch(&mut self, dir: i32) {
        if self.insert_navigation(3) {
            return;
        }
        let lay = layout(&self.game.tree, self.game.current);
        let Some(&(col, row)) = lay.place.get(&self.game.current) else { return };
        let mut same: Vec<(i32, NodeId)> = lay.place.iter().filter(|(_, p)| p.1 == row).map(|(&n, p)| (p.0, n)).collect();
        same.sort_unstable();
        let idx = same.iter().position(|&(c, _)| c == col).unwrap_or(0) as i32 + dir;
        if idx >= 0 && (idx as usize) < same.len() {
            self.goto(same[idx as usize].1);
        }
    }

    pub fn tree_key_action(&mut self, action: &str) {
        let cur = self.game.current;
        self.tree_branch_action(action, cur);
    }
}
