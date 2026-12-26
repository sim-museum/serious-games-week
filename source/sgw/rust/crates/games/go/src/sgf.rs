// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use indexmap::IndexMap;
use std::fmt;

pub const PROGRAM_NAME: &str = "KaTrain";
pub const APP_NAME: &str = "Serious Games Week Go";
pub const OLD_APP_NAME: &str = "Serious Games Week 2 Go";
pub const FILE_PREFIX: &str = "SGW-Go";

static PYTHON_HEADER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_python_header(on: bool) {
    PYTHON_HEADER.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn writer_id() -> (&'static str, &'static str) {
    if PYTHON_HEADER.load(std::sync::atomic::Ordering::Relaxed) { (PROGRAM_NAME, VERSION) } else { (APP_NAME, env!("CARGO_PKG_VERSION")) }
}

pub fn written_by_us(ap: &str) -> bool {
    ap.contains(PROGRAM_NAME) || ap.contains(APP_NAME) || ap.contains(OLD_APP_NAME)
}
pub const VERSION: &str = "1.20.0";
pub const ANALYSIS_FORMAT_VERSION: &str = "1.0";
pub const SGF_INTERNAL_COMMENTS_MARKER: &str = "\u{3164}\u{200b}";
pub const SGF_SEPARATOR_MARKER: &str = "\u{3164}\u{3164}";
pub const TAKEN_BACK: &str = "Taken back (Undo).";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SgfError {
    Parse(String),
    Value(String),
}

impl fmt::Display for SgfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SgfError::Parse(s) => write!(f, "parse error: {s}"),
            SgfError::Value(s) => write!(f, "value error: {s}"),
        }
    }
}
impl std::error::Error for SgfError {}

pub fn py_isspace(c: char) -> bool {
    matches!(c,
        '\t' | '\n' | '\u{0b}' | '\u{0c}' | '\r' | '\u{1c}'..='\u{1f}' | ' ' | '\u{85}' | '\u{a0}' | '\u{1680}'
        | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}

pub fn py_strip(s: &str) -> &str {
    s.trim_matches(py_isspace)
}

fn is_word(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

pub fn py_int(s: &str) -> Option<i64> {
    let t = py_strip(s);
    let (neg, digits) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    if digits.is_empty() || digits.starts_with('_') || digits.ends_with('_') || digits.contains("__") {
        return None;
    }
    let clean: String = digits.chars().filter(|c| *c != '_').collect();
    if !clean.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let v: i64 = clean.parse().ok()?;
    Some(if neg { -v } else { v })
}

pub fn py_float(s: &str) -> Option<f64> {
    let t = py_strip(s);
    if t.is_empty() {
        return None;
    }
    if t.contains('_') {
        let b: Vec<char> = t.chars().collect();
        for (i, c) in b.iter().enumerate() {
            if *c == '_' && !(i > 0 && i + 1 < b.len() && b[i - 1].is_ascii_digit() && b[i + 1].is_ascii_digit()) {
                return None;
            }
        }
    }
    let clean: String = t.chars().filter(|c| *c != '_').collect();
    let lower = clean.to_ascii_lowercase();
    let body = lower.trim_start_matches(['+', '-']);
    if lower.len() - body.len() > 1 {
        return None;
    }
    match body {
        "inf" | "infinity" | "nan" => {}
        _ => {
            if !body.chars().next().is_some_and(|c| c.is_ascii_digit() || c == '.') {
                return None;
            }
            if !body.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | '+' | '-')) {
                return None;
            }
        }
    }
    clean.parse::<f64>().ok()
}

const SGF_COORD: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
const GTP_LETTERS: &str = "ABCDEFGHJKLMNOPQRSTUVWXYZ";

fn sgf_index(c: char) -> Option<i32> {
    SGF_COORD.chars().position(|x| x == c).map(|p| p as i32)
}

pub fn gtp_col(i: usize) -> Option<String> {
    let l: Vec<char> = GTP_LETTERS.chars().collect();
    if i < 25 {
        Some(l[i].to_string())
    } else if i < 25 + 8 * 25 {
        let j = i - 25;
        Some(format!("{}{}", l[j / 25], l[j % 25]))
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Colour {
    B,
    W,
}

impl Colour {
    pub fn ch(self) -> char {
        match self {
            Colour::B => 'B',
            Colour::W => 'W',
        }
    }
    pub fn str(self) -> &'static str {
        match self {
            Colour::B => "B",
            Colour::W => "W",
        }
    }
    pub fn opponent(self) -> Colour {
        match self {
            Colour::B => Colour::W,
            Colour::W => Colour::B,
        }
    }
    pub fn sign(self) -> i32 {
        match self {
            Colour::B => 1,
            Colour::W => -1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move {
    pub coords: Option<(i32, i32)>,
    pub player: Option<Colour>,
}

impl Move {
    pub fn new(coords: Option<(i32, i32)>, player: Colour) -> Move {
        Move { coords, player: Some(player) }
    }
    pub fn pass(player: Colour) -> Move {
        Move { coords: None, player: Some(player) }
    }
    pub fn is_pass(&self) -> bool {
        self.coords.is_none()
    }
    pub fn opponent(&self) -> Option<Colour> {
        self.player.map(|p| p.opponent())
    }

    pub fn from_sgf(sgf: &str, board_size: (i32, i32), player: Option<Colour>) -> Result<Move, SgfError> {
        let cs: Vec<char> = sgf.chars().collect();
        if cs.is_empty() || (sgf == "tt" && board_size.0 <= 19 && board_size.1 <= 19) {
            return Ok(Move { coords: None, player });
        }
        let x = sgf_index(cs[0]).ok_or_else(|| SgfError::Value("bad sgf coord".into()))?;
        let c1 = *cs.get(1).ok_or_else(|| SgfError::Value("short sgf coord".into()))?;
        let y = sgf_index(c1).ok_or_else(|| SgfError::Value("bad sgf coord".into()))?;
        Ok(Move { coords: Some((x, board_size.1 - y - 1)), player })
    }

    pub fn from_gtp(gtp: &str, player: Colour) -> Option<Move> {
        if gtp.to_lowercase().contains("pass") {
            return Some(Move::pass(player));
        }
        let cs: Vec<char> = gtp.chars().collect();
        let mut i = 0;
        while i < cs.len() && cs[i].is_ascii_uppercase() {
            i += 1;
        }
        let letters: String = cs[..i].iter().collect();
        let mut j = i;
        while j < cs.len() && cs[j].is_ascii_digit() {
            j += 1;
        }
        if i == 0 || j == i {
            return None;
        }
        let num: i32 = cs[i..j].iter().collect::<String>().parse().ok()?;
        let col = (0..225).find(|&k| gtp_col(k).as_deref() == Some(letters.as_str()))?;
        Some(Move::new(Some((col as i32, num - 1)), player))
    }

    pub fn gtp(&self) -> String {
        match self.coords {
            None => "pass".to_string(),
            Some((x, y)) => format!("{}{}", gtp_col(x as usize).unwrap_or_default(), y + 1),
        }
    }

    pub fn sgf(&self, board_size: (i32, i32)) -> String {
        match self.coords {
            None => String::new(),
            Some((x, y)) => {
                let sc: Vec<char> = SGF_COORD.chars().collect();
                let a = sc.get(x as usize).copied().unwrap_or('?');
                let b = sc.get((board_size.1 - y - 1) as usize).copied().unwrap_or('?');
                format!("{a}{b}")
            }
        }
    }

    pub fn repr(&self) -> String {
        format!("Move({}{})", self.player.map(|p| p.str()).unwrap_or(""), self.gtp())
    }
}

pub type NodeId = usize;

#[derive(Debug, Clone, Default)]
pub struct SgfWriteOptions {
    pub save_comments_player: Option<[bool; 2]>,
    pub save_comments_class: Option<Vec<bool>>,
    pub eval_thresholds: Option<Vec<f64>>,
    pub save_analysis: bool,
    pub save_marks: bool,
    pub kt_mtime: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub properties: IndexMap<String, Vec<String>>,
    pub note: String,
    pub taken_back: bool,
    pub shortcut_from: Option<NodeId>,
    pub shortcuts_to: Vec<(NodeId, NodeId)>,
    pub analysis_from_sgf: Option<Vec<String>>,
    pub auto_undo: Option<bool>,
    pub analysis: crate::analysis::Analysis,
    pub analysis_visits_requested: i64,
    pub ai_thoughts: String,
    pub undo_threshold: f64,
}

impl Node {
    fn new(parent: Option<NodeId>) -> Node {
        Node {
            parent,
            children: vec![],
            properties: IndexMap::new(),
            note: String::new(),
            taken_back: false,
            shortcut_from: None,
            shortcuts_to: vec![],
            analysis_from_sgf: None,
            auto_undo: None,
            analysis: Default::default(),
            analysis_visits_requested: 0,
            ai_thoughts: String::new(),
            undo_threshold: 0.0,
        }
    }
    pub fn empty(&self) -> bool {
        self.children.is_empty() && self.properties.is_empty()
    }
    pub fn get_list(&self, p: &str) -> &[String] {
        self.properties.get(p).map(|v| v.as_slice()).unwrap_or(&[])
    }
    pub fn get(&self, p: &str) -> Option<&str> {
        self.properties.get(p).and_then(|v| v.first()).map(|s| s.as_str())
    }
}

#[derive(Debug, Clone)]
pub struct Tree {
    pub nodes: Vec<Node>,
}

impl Default for Tree {
    fn default() -> Self {
        Tree::new()
    }
}

impl Tree {
    pub const ROOT: NodeId = 0;

    pub fn new() -> Tree {
        Tree { nodes: vec![Node::new(None)] }
    }

    pub fn with_root_properties(props: &[(&str, &str)]) -> Tree {
        let mut t = Tree::new();
        for (k, v) in props {
            t.set_property(0, k, vec![v.to_string()]);
        }
        t
    }

    pub fn node(&self, id: NodeId) -> &Node {
        &self.nodes[id]
    }

    pub fn add_child(&mut self, parent: NodeId, props: Vec<(String, Vec<String>)>) -> NodeId {
        let id = self.nodes.len();
        let mut n = Node::new(Some(parent));
        for (k, v) in props {
            n.properties.insert(k, v);
        }
        self.nodes.push(n);
        self.nodes[parent].children.push(id);
        id
    }

    pub fn add_shortcut(&mut self, from: NodeId, to: NodeId) {
        let mut nodes = vec![to];
        while let Some(p) = self.nodes[*nodes.last().expect("non-empty")].parent {
            if *nodes.last().expect("non-empty") == from {
                break;
            }
            nodes.push(p);
        }
        if *nodes.last().expect("non-empty") == from && nodes.len() > 2 {
            let via = nodes[nodes.len() - 2];
            self.nodes[from].shortcuts_to.push((to, via));
            self.nodes[to].shortcut_from = Some(from);
        }
    }

    pub fn remove_shortcut(&mut self, node: NodeId) {
        if let Some(f) = self.nodes[node].shortcut_from.take() {
            self.nodes[f].shortcuts_to.retain(|&(m, _)| m != node);
        }
    }

    pub fn remove_child(&mut self, parent: NodeId, child: NodeId) {
        self.nodes[parent].children.retain(|c| *c != child);
    }

    pub fn set_property(&mut self, id: NodeId, p: &str, v: Vec<String>) {
        self.nodes[id].properties.insert(p.to_string(), v);
    }

    pub fn clear_property(&mut self, id: NodeId, p: &str) {
        self.nodes[id].properties.shift_remove(p);
    }

    pub fn add_list_property(&mut self, id: NodeId, property: &str, values: Vec<String>) {
        let n = &mut self.nodes[id];
        if property == "KT" {
            n.analysis_from_sgf = Some(values);
        } else if property == "C" {
            let pieces: Vec<&str> = values.iter().flat_map(|v| v.split(SGF_SEPARATOR_MARKER)).collect();
            if pieces.iter().any(|c| c.contains(TAKEN_BACK)) {
                n.taken_back = true;
            }
            let comments: Vec<&str> = pieces
                .into_iter()
                .filter(|c| !py_strip(c).is_empty() && !c.contains(SGF_INTERNAL_COMMENTS_MARKER) && !c.contains(TAKEN_BACK))
                .collect();
            n.note = py_strip(&comments.concat()).to_string();
        } else {
            let normalized: String = property.chars().filter(|c| !c.is_ascii_lowercase()).collect();
            n.properties.entry(normalized).or_default().extend(values);
        }
    }

    pub fn board_size(&self) -> Result<(i32, i32), SgfError> {
        let size = self.nodes[0].get("SZ").unwrap_or("19");
        if size.contains(':') {
            let parts: Vec<&str> = size.split(':').collect();
            if parts.len() != 2 {
                return Err(SgfError::Value("SZ".into()));
            }
            let x = py_int(parts[0]).ok_or_else(|| SgfError::Value("SZ".into()))?;
            let y = py_int(parts[1]).ok_or_else(|| SgfError::Value("SZ".into()))?;
            Ok((x as i32, y as i32))
        } else {
            let x = py_int(size).ok_or_else(|| SgfError::Value("SZ".into()))? as i32;
            Ok((x, x))
        }
    }

    pub fn komi(&self) -> f64 {
        match self.nodes[0].get("KM") {
            None => 6.5,
            Some(s) => py_float(s).unwrap_or(6.5),
        }
    }

    pub fn handicap(&self) -> i64 {
        match self.nodes[0].get("HA") {
            None => 0,
            Some(s) => py_int(s).unwrap_or(0),
        }
    }

    pub fn ruleset(&self) -> String {
        self.nodes[0].get("RU").unwrap_or("japanese").to_string()
    }

    pub fn moves(&self, id: NodeId) -> Result<Vec<Move>, SgfError> {
        let n = &self.nodes[id];
        let mut out = vec![];
        for (player, key) in [(Colour::B, "B"), (Colour::W, "W")] {
            for m in n.get_list(key) {
                out.push(Move::from_sgf(m, self.board_size()?, Some(player))?);
            }
        }
        Ok(out)
    }

    pub fn single_move(&self, id: NodeId) -> Result<Option<Move>, SgfError> {
        let m = self.moves(id)?;
        Ok(if m.len() == 1 { Some(m[0]) } else { None })
    }

    pub fn expanded_placements(&self, id: NodeId, player: Option<Colour>) -> Result<Vec<Move>, SgfError> {
        let key = match player {
            Some(Colour::B) => "AB",
            Some(Colour::W) => "AW",
            None => "AE",
        };
        let placements = self.nodes[id].get_list(key);
        if placements.is_empty() {
            return Ok(vec![]);
        }
        let bs = self.board_size()?;
        if placements.iter().any(|p| p.contains(':')) {
            let mut coords: Vec<Move> = vec![];
            let add = |m: Move, coords: &mut Vec<Move>| {
                if !coords.contains(&m) {
                    coords.push(m)
                }
            };
            for p in placements.iter().filter(|p| !p.contains(':')) {
                add(Move::from_sgf(p, bs, player)?, &mut coords);
            }
            for p in placements.iter().filter(|p| p.contains(':')) {
                let parts: Vec<&str> = p.split(':').collect();
                let from = Move::from_sgf(parts[0], bs, None)?;
                let to = Move::from_sgf(parts[1], bs, None)?;
                let (fc, tc) = match (from.coords, to.coords) {
                    (Some(a), Some(b)) => (a, b),
                    _ => return Err(SgfError::Value("pass in compressed placement".into())),
                };
                for x in fc.0..=tc.0 {
                    for y in tc.1..=fc.1 {
                        if 0 <= x && x < bs.0 && 0 <= y && y < bs.1 {
                            add(Move { coords: Some((x, y)), player }, &mut coords);
                        }
                    }
                }
            }
            coords.sort_by_key(|m| m.coords);
            return Ok(coords);
        }
        placements.iter().map(|p| Move::from_sgf(p, bs, player)).collect()
    }

    pub fn placements(&self, id: NodeId) -> Result<Vec<Move>, SgfError> {
        let mut v = self.expanded_placements(id, Some(Colour::B))?;
        v.extend(self.expanded_placements(id, Some(Colour::W))?);
        Ok(v)
    }

    pub fn clear_placements(&self, id: NodeId) -> Result<Vec<Move>, SgfError> {
        self.expanded_placements(id, None)
    }

    pub fn move_with_placements(&self, id: NodeId) -> Result<Vec<Move>, SgfError> {
        let mut v = self.placements(id)?;
        v.extend(self.moves(id)?);
        Ok(v)
    }

    pub fn is_root(&self, id: NodeId) -> bool {
        self.nodes[id].parent.is_none()
    }

    pub fn is_pass(&self, id: NodeId) -> Result<bool, SgfError> {
        Ok(self.placements(id)?.is_empty() && self.single_move(id)?.is_some_and(|m| m.is_pass()))
    }

    pub fn depth(&self, id: NodeId) -> Result<i32, SgfError> {
        let mut d = 0;
        let mut cur = id;
        while let Some(p) = self.nodes[cur].parent {
            d += self.moves(cur)?.len() as i32;
            cur = p;
        }
        Ok(d)
    }

    pub fn nodes_from_root(&self, id: NodeId) -> Vec<NodeId> {
        let mut v = vec![id];
        let mut cur = id;
        while let Some(p) = self.nodes[cur].parent {
            v.push(p);
            cur = p;
        }
        v.reverse();
        v
    }

    pub fn nodes_in_tree(&self) -> Vec<NodeId> {
        let mut queue = std::collections::VecDeque::from([Tree::ROOT]);
        let mut out = vec![];
        while let Some(n) = queue.pop_front() {
            out.push(n);
            queue.extend(self.nodes[n].children.iter().copied());
        }
        out
    }

    pub fn ordered_children(&self, id: NodeId) -> Vec<NodeId> {
        let mut c = self.nodes[id].children.clone();
        c.sort_by(|a, b| {
            let key = |n: &Node| (n.taken_back, if let Some(u) = n.auto_undo { if u { 1.0 } else { 0.0 } } else { 0.5 });
            let (ka, kb) = (key(&self.nodes[*a]), key(&self.nodes[*b]));
            ka.0.cmp(&kb.0).then(ka.1.partial_cmp(&kb.1).unwrap())
        });
        c
    }

    pub fn initial_player(&self, id: NodeId) -> Colour {
        let root = &self.nodes[0];
        if let Some(pl) = root.get("PL") {
            return if py_strip(pl).to_uppercase() == "B" { Colour::B } else { Colour::W };
        }
        for &child in &root.children {
            for (c, k) in [(Colour::B, "B"), (Colour::W, "W")] {
                if self.nodes[child].properties.contains_key(k) {
                    return c;
                }
            }
        }
        let n = &self.nodes[id];
        if n.properties.contains_key("AB") && !n.properties.contains_key("AW") {
            return Colour::W;
        }
        Colour::B
    }

    pub fn next_player(&self, id: NodeId) -> Colour {
        let mut cur = id;
        loop {
            if self.is_root(cur) {
                return self.initial_player(cur);
            }
            let n = &self.nodes[cur];
            if n.properties.contains_key("B") {
                return Colour::W;
            }
            if n.properties.contains_key("W") {
                return Colour::B;
            }
            cur = n.parent.unwrap();
        }
    }

    pub fn player(&self, id: NodeId) -> Colour {
        let n = &self.nodes[id];
        if n.properties.contains_key("B") || (n.properties.contains_key("AB") && !n.properties.contains_key("W")) {
            Colour::B
        } else {
            Colour::W
        }
    }

    pub fn play_child(&mut self, id: NodeId, mv: Move) -> Result<NodeId, SgfError> {
        for &c in &self.nodes[id].children.clone() {
            if let Some(m) = self.single_move(c)? {
                if m == mv {
                    return Ok(c);
                }
            }
        }
        let bs = self.board_size()?;
        let player = mv.player.map(|p| p.str().to_string()).unwrap_or_default();
        Ok(self.add_child(id, vec![(player, vec![mv.sgf(bs)])]))
    }

    pub fn node_properties_for_write(&self, id: NodeId, o: &SgfWriteOptions) -> Result<IndexMap<String, Vec<String>>, SgfError> {
        let n = &self.nodes[id];
        let mut properties = n.properties.clone();
        let note = py_strip(&n.note).to_string();
        if o.save_analysis && self.analysis_complete(id) {
            let mtime = o.kt_mtime.unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as u32).unwrap_or(0));
            if let Ok(kt) = self.analysis_dumps(id, mtime) {
                properties.insert("KT".into(), kt.to_vec());
            }
        }
        let pl = self.points_lost(id)?;
        let show_class = match (pl, &o.save_comments_class, &o.eval_thresholds) {
            (Some(p), Some(classes), Some(th)) if p != 0.0 => {
                let ix = crate::utils::evaluation_class(p, th);
                *classes.get(ix).ok_or_else(|| SgfError::Value("list index out of range".into()))?
            }
            _ => false,
        };
        let mut comments: Vec<String> = n
            .get_list("C")
            .iter()
            .filter(|c| !c.contains(TAKEN_BACK))
            .cloned()
            .collect();
        if n.taken_back {
            comments.push(format!("{TAKEN_BACK}{SGF_INTERNAL_COMMENTS_MARKER}"));
        }
        if let Some(parent) = n.parent {
            let player_shown = o.save_comments_player.map(|[b, w]| if self.player(id) == Colour::B { b } else { w }).unwrap_or(false);
            if self.analysis_exists(parent) && self.analysis_exists(id) && (!note.is_empty() || (player_shown && show_class)) {
                if o.save_marks {
                    let bs = self.board_size()?;
                    let cands = self.candidate_moves(parent).map_err(|e| SgfError::Value(e.to_string()))?;
                    let gtp_sgf = |d: &crate::analysis::Dict| -> Result<String, SgfError> {
                        let g = d.get("move").and_then(|m| m.as_str()).ok_or_else(|| SgfError::Value("move".into()))?;
                        Ok(Move::from_gtp(g, Colour::B).ok_or_else(|| SgfError::Value("gtp".into()))?.sgf(bs))
                    };
                    let first = cands.first().ok_or_else(|| SgfError::Value("list index out of range".into()))?;
                    let top_x = gtp_sgf(first)?;
                    let mut best_sq = vec![];
                    for d in &cands {
                        let pl = d.get("pointsLost").and_then(|v| v.as_f64()).ok_or_else(|| SgfError::Value("pointsLost".into()))?;
                        let mv = d.get("move").and_then(|m| m.as_str()).unwrap_or("");
                        let order = d.get("order").and_then(|v| v.as_f64()).ok_or_else(|| SgfError::Value("order".into()))?;
                        if pl <= 0.5 && mv != "pass" && order != 0.0 {
                            best_sq.push(gtp_sgf(d)?);
                        }
                    }
                    if !best_sq.is_empty() && !properties.contains_key("SQ") {
                        properties.insert("SQ".into(), best_sq);
                    }
                    if !top_x.is_empty() && !properties.contains_key("MA") {
                        properties.insert("MA".into(), vec![top_x]);
                    }
                }
                let text = self
                    .comment(id, &crate::analysis::CommentOpts { sgf: true, teach: false, details: false, interactive: false }, None)
                    .map_err(|e| SgfError::Value(e.to_string()))?;
                comments.push(format!("\n{text}{SGF_INTERNAL_COMMENTS_MARKER}"));
            }
        }
        if self.is_root(id) {
            let mut c: Vec<String> = if o.save_marks { vec![format!("{}{SGF_INTERNAL_COMMENTS_MARKER}\n", crate::i18n::tr("SGF start message"))] } else { vec![] };
            let again = c.clone();
            c.extend(again);
            let (app, ver) = writer_id();
            c.push(format!("\nSGF generated by {app} {ver}{SGF_INTERNAL_COMMENTS_MARKER}\n"));
            comments = c;
            properties.insert("CA".into(), vec!["UTF-8".into()]);
            properties.insert("AP".into(), vec![format!("{app}:{ver}")]);
            properties.insert("KTV".into(), vec![ANALYSIS_FORMAT_VERSION.into()]);
        }
        properties.shift_remove("KTSF");
        properties.shift_remove("KTSID");
        if !note.is_empty() {
            comments.insert(0, format!("{}\n", n.note));
        }
        if !comments.is_empty() {
            let joined = comments.join(SGF_SEPARATOR_MARKER);
            properties.insert("C".into(), vec![joined.trim_matches('\n').to_string()]);
        } else {
            properties.shift_remove("C");
        }
        Ok(properties)
    }

    pub fn escape_value(v: &str) -> String {
        let mut o = String::with_capacity(v.len());
        for c in v.chars() {
            if c == ']' || c == '\\' {
                o.push('\\');
            }
            o.push(c);
        }
        o
    }

    pub fn to_sgf(&self) -> Result<String, SgfError> {
        self.to_sgf_with(&SgfWriteOptions::default())
    }

    pub fn to_sgf_with(&self, o: &SgfWriteOptions) -> Result<String, SgfError> {
        enum Item {
            Text(&'static str),
            Node(NodeId),
        }
        let mut stack = vec![Item::Text(")"), Item::Node(Tree::ROOT), Item::Text("(")];
        let mut out = String::new();
        while let Some(item) = stack.pop() {
            match item {
                Item::Text(t) => out.push_str(t),
                Item::Node(id) => {
                    out.push(';');
                    for (prop, values) in self.node_properties_for_write(id, o)? {
                        if values.is_empty() {
                            continue;
                        }
                        out.push_str(&prop);
                        for v in values {
                            out.push('[');
                            out.push_str(&Tree::escape_value(&v));
                            out.push(']');
                        }
                    }
                    let n = &self.nodes[id];
                    if n.children.len() == 1 {
                        stack.push(Item::Node(n.children[0]));
                    } else if !n.children.is_empty() {
                        for c in self.ordered_children(id).into_iter().rev() {
                            stack.push(Item::Text(")"));
                            stack.push(Item::Node(c));
                            stack.push(Item::Text("("));
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn place_handicap_stones(&mut self, id: NodeId, n_handicaps: i64, tygem: bool) -> Result<(), SgfError> {
        let (bx, by) = self.board_size()?;
        if bx.min(by) < 3 {
            return Ok(());
        }
        let near_x_ = if bx >= 13 { 3 } else { 2.min(bx - 1) };
        let near_y = if by >= 13 { 3 } else { 2.min(by - 1) };
        let mut near_x = near_x_;
        let mut far_x = bx - 1 - near_x;
        let far_y = by - 1 - near_y;
        let middle_x = bx.div_euclid(2);
        let middle_y = by.div_euclid(2);
        let mut stones: Vec<(i32, i32)>;
        if n_handicaps > 9 && bx == by {
            let stones_per_row = (n_handicaps as f64).sqrt().ceil() as i32;
            let mut spacing = (far_x - near_x) as f64 / (stones_per_row - 1) as f64;
            if spacing < near_x as f64 {
                far_x += 1;
                near_x -= 1;
                spacing = (far_x - near_x) as f64 / (stones_per_row - 1) as f64;
            }
            let vals: Vec<i64> = (0..stones_per_row)
                .map(|i| (0.5 + near_x as f64 + i as f64 * spacing).floor() as i64)
                .collect();
            let coords = py_set_order(&vals);
            let mut v: Vec<(i32, i32)> = vec![];
            for &x in &coords {
                for &y in &coords {
                    v.push((x as i32, y as i32));
                }
            }
            let cx = (bx - 1) as f64 / 2.0;
            let cy = (by - 1) as f64 / 2.0;
            v.sort_by(|a, b| {
                let ka = -(((a.0 as f64) - cx).powi(2) + ((a.1 as f64) - cy).powi(2));
                let kb = -(((b.0 as f64) - cx).powi(2) + ((b.1 as f64) - cy).powi(2));
                ka.partial_cmp(&kb).unwrap()
            });
            stones = v;
        } else {
            stones = vec![(far_x, far_y), (near_x, near_y), (far_x, near_y), (near_x, far_y)];
            if n_handicaps % 2 == 1 {
                stones.push((middle_x, middle_y));
            }
            stones.extend([(near_x, middle_y), (far_x, middle_y), (middle_x, near_y), (middle_x, far_y)]);
        }
        if tygem {
            stones.swap(2, 3);
        }
        let take = (n_handicaps.max(0) as usize).min(stones.len());
        let mut vals: Vec<String> = vec![];
        for s in &stones[..take] {
            let v = Move { coords: Some(*s), player: None }.sgf((bx, by));
            if !vals.contains(&v) {
                vals.push(v);
            }
        }
        self.set_property(id, "AB", vals);
        Ok(())
    }
}

pub fn py_set_order(vals: &[i64]) -> Vec<i64> {
    const LINEAR_PROBES: usize = 9;
    fn insert_clean(table: &mut [Option<i64>], v: i64) {
        let mask = table.len() - 1;
        let mut perturb = v as usize;
        let mut i = (v as usize) & mask;
        loop {
            if i + LINEAR_PROBES <= mask {
                for j in 0..=LINEAR_PROBES {
                    if table[i + j].is_none() {
                        table[i + j] = Some(v);
                        return;
                    }
                }
            } else if table[i].is_none() {
                table[i] = Some(v);
                return;
            }
            perturb >>= 5;
            i = (i.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb)) & mask;
        }
    }
    let mut table: Vec<Option<i64>> = vec![None; 8];
    let mut fill = 0usize;
    for &v in vals {
        if table.iter().flatten().any(|&x| x == v) {
            continue;
        }
        insert_clean(&mut table, v);
        fill += 1;
        let mask = table.len() - 1;
        if fill * 5 >= mask * 3 {
            let minused = if fill > 50000 { fill * 2 } else { fill * 4 };
            let mut newsize = 8;
            while newsize <= minused {
                newsize <<= 1;
            }
            let mut nt: Vec<Option<i64>> = vec![None; newsize];
            for x in table.iter().flatten() {
                insert_clean(&mut nt, *x);
            }
            table = nt;
        }
    }
    table.into_iter().flatten().collect()
}

enum Token {
    Open,
    Close,
    Semi,
    Prop(String, Vec<char>),
}

fn match_token(c: &[char], ix: usize) -> Option<(Token, usize)> {
    let mut i = ix;
    while i < c.len() && py_isspace(c[i]) {
        i += 1;
    }
    let ch = *c.get(i)?;
    match ch {
        '(' => return Some((Token::Open, i + 1)),
        ')' => return Some((Token::Close, i + 1)),
        ';' => return Some((Token::Semi, i + 1)),
        _ => {}
    }
    if !is_word(ch) {
        return None;
    }
    let name_start = i;
    while i < c.len() && is_word(c[i]) {
        i += 1;
    }
    let name: String = c[name_start..i].iter().collect();
    let g2_start = i;
    let mut end = i;
    let mut reps = 0;
    loop {
        let mut j = end;
        while j < c.len() && py_isspace(c[j]) {
            j += 1;
        }
        if j >= c.len() || c[j] != '[' {
            break;
        }
        j += 1;
        let mut closed = false;
        while j < c.len() {
            match c[j] {
                ']' => {
                    closed = true;
                    j += 1;
                    break;
                }
                '\\' => {
                    if j + 1 >= c.len() {
                        break;
                    }
                    j += 2;
                }
                _ => j += 1,
            }
        }
        if !closed {
            break;
        }
        end = j;
        reps += 1;
    }
    if reps == 0 {
        return None;
    }
    Some((Token::Prop(name, c[g2_start..end].to_vec()), end))
}

fn unescape_value(v: &str) -> String {
    let cs: Vec<char> = v.chars().collect();
    let mut o = String::with_capacity(v.len());
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '\\' && i + 1 < cs.len() && (cs[i + 1] == ']' || cs[i + 1] == '\\') {
            o.push(cs[i + 1]);
            i += 2;
        } else {
            o.push(cs[i]);
            i += 1;
        }
    }
    o
}

fn split_values(value: &[char]) -> Vec<String> {
    let mut out = vec![];
    let mut start = 0;
    let mut i = 0;
    while i < value.len() {
        if value[i] == ']' {
            let mut j = i + 1;
            while j < value.len() && py_isspace(value[j]) {
                j += 1;
            }
            if j < value.len() && value[j] == '[' {
                out.push(value[start..i].iter().collect());
                start = j + 1;
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    out.push(value[start..].iter().collect());
    out
}

fn parse_branch(tree: &mut Tree, c: &[char], ix: &mut usize, mut current: NodeId) -> Result<(), SgfError> {
    while *ix < c.len() {
        let Some((tok, end)) = match_token(c, *ix) else { break };
        *ix = end;
        match tok {
            Token::Close => return Ok(()),
            Token::Open => {
                let child = tree.add_child(current, vec![]);
                parse_branch(tree, c, ix, child)?;
            }
            Token::Semi => {
                let mut k = *ix;
                while k < c.len() && py_isspace(c[k]) {
                    k += 1;
                }
                let useless = *ix < c.len() && k < c.len() && c[k] == ')' && c[k + 1..].iter().all(|&ch| py_isspace(ch));
                if !(tree.nodes[current].empty() || useless) {
                    current = tree.add_child(current, vec![]);
                }
            }
            Token::Prop(name, g2) => {
                let s: String = g2.iter().collect();
                let st: Vec<char> = py_strip(&s).chars().collect();
                let inner = &st[1..st.len() - 1];
                let values: Vec<String> = split_values(inner).iter().map(|v| unescape_value(v)).collect();
                tree.add_list_property(current, &name, values);
            }
        }
    }
    if *ix < c.len() {
        return Err(SgfError::Parse("unexpected character".into()));
    }
    Err(SgfError::Parse("expected ')' at end of input".into()))
}

pub fn parse_sgf(input: &str) -> Result<Tree, SgfError> {
    let chars: Vec<char> = input.chars().collect();
    let first = (0..chars.len().saturating_sub(1)).find(|&i| chars[i] == '(' && chars[i + 1] == ';');
    let last = chars.iter().rposition(|&c| c == ')');
    let clipped: Vec<char> = match (first, last) {
        (Some(p), Some(q)) if q >= p + 2 => chars[p..=q].to_vec(),
        _ => chars,
    };
    let mut ix = clipped
        .iter()
        .position(|&c| c == '(')
        .ok_or_else(|| SgfError::Parse("Expected '(' at start".into()))?
        + 1;
    let mut tree = Tree::new();
    parse_branch(&mut tree, &clipped, &mut ix, Tree::ROOT)?;
    if tree.nodes[0].get_list("AP").iter().any(|s| s == "foxwq") {
        let ha = match tree.nodes[0].get("HA") {
            None => 0,
            Some(s) => py_int(s).ok_or_else(|| SgfError::Value("HA".into()))?,
        };
        let km = if ha >= 1 {
            "0.5"
        } else if matches!(tree.nodes[0].get("RU").unwrap_or("japanese").to_lowercase().as_str(), "chinese" | "cn") {
            "7.5"
        } else {
            "6.5"
        };
        tree.set_property(0, "KM", vec![km.to_string()]);
    }
    Ok(tree)
}

pub fn decode_sgf_bytes(bytes: &[u8]) -> String {
    fn utf8_ignore(b: &[u8]) -> String {
        let mut out = String::new();
        let mut rest = b;
        loop {
            match std::str::from_utf8(rest) {
                Ok(s) => {
                    out.push_str(s);
                    return out;
                }
                Err(e) => {
                    let (good, bad) = rest.split_at(e.valid_up_to());
                    out.push_str(std::str::from_utf8(good).unwrap());
                    let skip = e.error_len().unwrap_or(bad.len());
                    rest = &bad[skip..];
                }
            }
        }
    }
    let find = |pat: &[u8]| bytes.windows(pat.len()).any(|w| w == pat);
    if find(b"AP[foxwq]") {
        return utf8_ignore(bytes);
    }
    if let Some(p) = bytes.windows(3).position(|w| w == b"CA[") {
        let rest = &bytes[p + 3..];
        if let Some(q) = rest.iter().position(|&b| b == b']') {
            let label: String = rest[..q].iter().filter(|b| b.is_ascii()).map(|&b| b as char).collect();
            let l = label.to_lowercase().replace(['_', ' '], "-");
            if matches!(l.as_str(), "iso-8859-1" | "latin-1" | "latin1" | "iso8859-1" | "l1") {
                return bytes.iter().map(|&b| b as char).collect();
            }
        }
    }
    utf8_ignore(bytes)
}

pub fn parse_sgf_bytes(bytes: &[u8]) -> Result<Tree, SgfError> {
    parse_sgf(&decode_sgf_bytes(bytes))
}
