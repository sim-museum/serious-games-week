// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::concepts;
use crate::sgf::{parse_sgf_bytes, py_isspace, Colour, NodeId, SgfError, Tree};
use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const LESSONS: [(&str, &str); 10] = [
    ("The rules of Go", "rules.sgf"),
    ("Life and death", "lnd.sgf"),
    ("Basic tactics", "tactics.sgf"),
    ("Connections", "connections.sgf"),
    ("Captures", "captures.sgf"),
    ("Openings", "openings.sgf"),
    ("Endgame basics", "endgame.sgf"),
    ("Advanced life and death", "lnd2.sgf"),
    ("One more rule", "bentfour.sgf"),
    ("Terminology", "terminology.sgf"),
];

pub const PROBLEM_SETS: [(&str, &str); 4] = [
    ("easy", "Go Game Guru: easy"),
    ("intermediate", "Go Game Guru: intermediate"),
    ("hard", "Go Game Guru: hard"),
    ("xuanxuan", "Xuanxuan Qijing (1349)"),
];

pub fn lesson_path(learn_dir: &Path, index: usize) -> PathBuf {
    learn_dir.join("lessons").join(LESSONS[index].1)
}

fn number_key(name: &str) -> (u128, String) {
    let digits: String = name.chars().filter(|c| c.is_ascii_digit()).collect();
    (digits.parse::<u128>().unwrap_or(0), name.to_string())
}

pub fn problem_files(learn_dir: &Path, set_id: &str) -> Vec<PathBuf> {
    let d = learn_dir.join("problems").join(set_id);
    let Ok(rd) = std::fs::read_dir(&d) else { return vec![] };
    let mut names: Vec<String> = rd.filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().to_string())).filter(|f| f.to_lowercase().ends_with(".sgf")).collect();
    names.sort_by_key(|n| number_key(n));
    names.into_iter().map(|n| d.join(n)).collect()
}

fn py_rstrip(s: &str) -> &str {
    s.trim_end_matches(py_isspace)
}

fn web_page() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"(?:\(?\s*(?:See|see)\s*:?\s*)?https?://senseis\.xmp\.net/\?(\w+)\)?").unwrap())
}

fn gogameguru() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| Regex::new(r"https?://(?:www\.)?gogameguru\.com/?\S*").unwrap())
}

pub fn local_comment(text: &str) -> String {
    let swapped = web_page().replace_all(text, |m: &regex::Captures| {
        let key = concepts::page_concepts().get(&m[1]).map(|s| s.as_str()).unwrap_or("");
        match concepts::concept(key) {
            None => String::new(),
            Some(c) => format!("\n\n{} (KaTrain's note): {} {}", c[0], c[1], c[2]),
        }
    });
    let credited = gogameguru().replace_all(&swapped, regex::NoExpand("(Problem: Go Game Guru)"));
    py_rstrip(&credited).to_string()
}

fn local_comments(tree: &mut Tree) {
    let mut todo: Vec<NodeId> = vec![Tree::ROOT];
    while let Some(n) = todo.pop() {
        let c = tree.node(n).note.clone();
        if !c.is_empty() && c.contains("http") {
            tree.nodes[n].note = local_comment(&c);
        }
        todo.extend(tree.node(n).children.iter().copied());
    }
}

pub fn problem_tree(sgf_bytes: &[u8], with_solution: bool) -> Result<Tree, SgfError> {
    let mut tree = parse_sgf_bytes(sgf_bytes)?;
    local_comments(&mut tree);
    if !with_solution {
        let to_move = tree.initial_player(Tree::ROOT);
        tree.set_property(Tree::ROOT, "PL", vec![to_move.str().to_string()]);
        tree.nodes[Tree::ROOT].children.clear();
    }
    Ok(tree)
}

pub fn lesson_note(tree: &Tree, node: NodeId) -> String {
    let Ok(cands) = tree.candidate_moves(node) else { return String::new() };
    let Some(best) = cands.first() else { return String::new() };
    let next = tree.next_player(node);
    let who = if next == Colour::B { "Black" } else { "White" };
    let best_move = best.get("move").and_then(|m| m.as_str()).unwrap_or("").to_string();
    let pv: Vec<&str> = best.get("pv").and_then(|p| p.as_array()).map(|a| a.iter().filter_map(|v| v.as_str()).take(6).collect()).unwrap_or_default();
    let line = pv.join(" ");
    let mut shown = tree.node(node).children.iter().find_map(|&c| tree.single_move(c).ok().flatten());
    if let Some(s) = shown {
        if s.is_pass() || s.player != Some(next) {
            shown = None;
        }
    }
    if best_move == "pass" {
        return match shown {
            None => format!("KaTrain: nothing left to gain here; {who} would pass."),
            Some(s) => format!("KaTrain: nothing left to gain here; it would pass where the lesson shows {}.", s.gtp()),
        };
    }
    let Some(shown) = shown else { return format!("KaTrain: {who}'s best move here is {best_move} (its line: {line}).") };
    let sg = shown.gtp();
    if sg == best_move {
        return format!("KaTrain agrees with the lesson: {sg} is {who}'s best move (its line: {line}).");
    }
    let lost = cands.iter().find(|c| c.get("move").and_then(|m| m.as_str()) == Some(sg.as_str())).and_then(|c| c.get("pointsLost")).and_then(|v| v.as_f64());
    let Some(lost) = lost else {
        return format!("KaTrain: {who}'s best move is {best_move}; the lesson shows {sg}, which it has not read (its line: {line}).");
    };
    if lost < 0.5 {
        return format!("KaTrain: the lesson's {sg} is as good as its own choice, {best_move}.");
    }
    format!("KaTrain: {who}'s best move is {best_move}; the lesson's {sg} loses {lost:.1} points against it (its line: {line}).")
}

pub fn side_to_move_text(tree: &Tree) -> &'static str {
    if tree.initial_player(Tree::ROOT) == Colour::B { "Black to play" } else { "White to play" }
}

pub fn learn_dir(root: Option<&Path>) -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("GO_LEARN_DIR") {
        return Some(PathBuf::from(d));
    }
    let d = root?.join("THU/katrain-fork/katrain/learn");
    d.is_dir().then_some(d)
}

pub const FRAME_MARGIN: i32 = 4;
const CENTRE_EDGE: i32 = 2;
const CENTRE_MARGIN: i32 = 3;

pub fn problem_frame(game: &mut crate::game::Game) -> Option<(NodeId, Option<[i32; 4]>)> {
    let to_play = game.tree.initial_player(Tree::ROOT);
    let (sx, sy) = game.tree.board_size().ok()?;
    let stones: Vec<(i32, i32)> = game.tree.placements(0).unwrap_or_default().iter().filter_map(|m| m.coords).collect();
    if stones.is_empty() {
        return None;
    }
    let (xmin, xmax) = (stones.iter().map(|s| s.0).min()?, stones.iter().map(|s| s.0).max()?);
    let (ymin, ymax) = (stones.iter().map(|s| s.1).min()?, stones.iter().map(|s| s.1).max()?);
    if xmin.min(ymin) > CENTRE_EDGE && xmax < sx - 1 - CENTRE_EDGE && ymax < sy - 1 - CENTRE_EDGE {
        let r = [(xmin - CENTRE_MARGIN).max(0), (xmax + CENTRE_MARGIN).min(sx - 1), (ymin - CENTRE_MARGIN).max(0), (ymax + CENTRE_MARGIN).min(sy - 1)];
        return Some((Tree::ROOT, Some(r)));
    }
    let komi = game.komi();
    let (n, region) = crate::tsumego::tsumego_frame_from_game(game, komi, to_play == Colour::B, false, FRAME_MARGIN);
    let region = region.map(|((x1, x2), (y1, y2))| [x1.min(x2), x1.max(x2), y1.min(y2), y1.max(y2)]);
    let _ = game.set_current_node(n);
    Some((n, region))
}

pub fn solution_line(tree: &Tree, start: NodeId, region: Option<[i32; 4]>, max: usize) -> Vec<String> {
    let Ok(cands) = tree.candidate_moves(start) else { return vec![] };
    let Some(best) = cands.first() else { return vec![] };
    let [xmin, xmax, ymin, ymax] = region.unwrap_or([0, 99, 0, 99]);
    let mut line = vec![];
    for g in best.get("pv").and_then(|p| p.as_array()).map(|a| a.iter().filter_map(|v| v.as_str()).take(max)).into_iter().flatten() {
        match crate::sgf::Move::from_gtp(g, Colour::B).and_then(|m| m.coords) {
            Some((x, y)) if (xmin..=xmax).contains(&x) && (ymin..=ymax).contains(&y) => line.push(g.to_string()),
            _ => break,
        }
    }
    line
}
