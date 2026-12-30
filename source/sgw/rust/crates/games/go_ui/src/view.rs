// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::collections::HashMap;

use go::analysis::CommentOpts;
use go::sgf::{Colour, Move, NodeId};
use slint::{Color, SharedString};

use crate::{App, Hint, Mark, Own, Row, Stone};

const COLS: &str = "ABCDEFGHJKLMNOPQRSTUVWXYZ";
const EVAL_COLORS: [[f32; 3]; 6] = [
    [0.447, 0.129, 0.42],
    [0.8, 0.0, 0.0],
    [0.9, 0.4, 0.1],
    [0.95, 0.95, 0.0],
    [0.67, 0.9, 0.18],
    [0.117, 0.588, 0.0],
];
const EVAL_COLORS_CB: [[f32; 3]; 6] = [[1.0, 0.0, 1.0], [1.0, 0.0, 0.0], [1.0, 0.5, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 1.0], [0.0, 0.0, 1.0]];

pub fn theme_colors(cfg: &crate::settings::Config) -> [[f32; 3]; 6] {
    if cfg.s("trainer/theme", "theme:normal") == "theme:red-green-colourblind" { EVAL_COLORS_CB } else { EVAL_COLORS }
}

pub const TOP_MOVE_OPTIONS: [(&str, &str); 6] = [
    ("top_move_delta_score", "Point loss"),
    ("top_move_score", "Score"),
    ("top_move_delta_winrate", "Winrate loss"),
    ("top_move_winrate", "Winrate"),
    ("top_move_visits", "Visits"),
    ("top_move_nothing", "Nothing"),
];

pub fn to_display(rot: u8, (bx, by): (i32, i32), x: i32, y: i32) -> (i32, i32) {
    match rot {
        1 => (y, bx - 1 - x),
        2 => (bx - 1 - x, by - 1 - y),
        3 => (by - 1 - y, x),
        _ => (x, y),
    }
}

pub fn from_display(rot: u8, (bx, by): (i32, i32), c: i32, r: i32) -> (i32, i32) {
    match rot {
        1 => (bx - 1 - r, c),
        2 => (bx - 1 - c, by - 1 - r),
        3 => (r, by - 1 - c),
        _ => (c, r),
    }
}

pub fn eval_colors() -> [[f32; 3]; 6] {
    EVAL_COLORS
}

pub fn rgba(c: [f32; 3], a: f32) -> Color {
    Color::from_argb_f32(a, c[0], c[1], c[2])
}

pub fn eval_class(thresholds: &[f64], points_lost: f64) -> usize {
    let mut i = 0;
    while i + 1 < thresholds.len() && points_lost < thresholds[i] {
        i += 1;
    }
    i
}

fn format_visits(n: i64) -> String {
    if n < 1000 {
        n.to_string()
    } else if n < 100_000 {
        format!("{:.1}k", n as f64 / 1000.0)
    } else if n < 1_000_000 {
        format!("{:.0}k", n as f64 / 1000.0)
    } else {
        format!("{:.0}M", n as f64 / 1e6)
    }
}

fn format_loss(x: f64, extra_precision: bool) -> String {
    if extra_precision {
        if x.abs() < 0.005 {
            return "0.0".into();
        }
        if 0.0 < x && x <= 0.995 {
            return format!("+{}", &format!("{x:.2}")[1..]);
        }
        if -0.995 <= x && x < 0.0 {
            return format!("-{}", &format!("{x:.2}")[2..]);
        }
    }
    format!("{x:+.1}")
}


pub struct View {
    pub region: Option<[i32; 4]>,
    pub bx: i32,
    pub by: i32,
    pub stones: Vec<Stone>,
    pub hints: Vec<Hint>,
    pub pvs: Vec<Stone>,
    pub marks: Vec<Mark>,
    pub owns: Vec<Own>,
    pub stars: Vec<i32>,
    pub colnames: Vec<String>,
    pub rownames: Vec<String>,
    pub occupied: Vec<bool>,
    pub pass_text: String,
    pub cap_b: String,
    pub cap_w: String,
    pub st_winrate: String,
    pub st_score: String,
    pub st_loss: String,
    pub graph_score: String,
    pub graph_wr: String,
    pub graph_loss: String,
    pub graph_cursor: f32,
    pub tree_rows: Vec<Row>,
    pub notes: String,
}

fn row(text: impl Into<SharedString>, col: Color, bold: bool, indent: i32, id: i32, size: f32) -> Row {
    Row { text: text.into(), col, bold, indent, cur: false, id, size }
}

fn white() -> Color {
    Color::from_rgb_u8(0xf2, 0xf2, 0xf2)
}

fn grey() -> Color {
    Color::from_rgb_u8(0xb3, 0xb3, 0xb3)
}

pub fn build(a: &App) -> View {
    let g = &a.game;
    let t = &g.tree;
    let cur = g.current;
    let (bx, by) = g.board_size().unwrap_or((19, 19));
    let aids = &a.aids;
    let cfg = &a.cfg;
    let rot = a.rotation % 4;
    let colors = theme_colors(cfg);
    let thr = cfg.trainer_thresholds();
    let show_dots_class = cfg.list_b("trainer/show_dots");
    let show_last = cfg.f("trainer/eval_on_show_last", 3.0).max(0.0) as usize;
    let low_visits = cfg.f("trainer/low_visits", 25.0) as i64;
    let eval_show_ai = cfg.b("trainer/eval_show_ai", true);
    let extra_precision = cfg.b("trainer/extra_precision", false);

    let star = |size: i32| -> Vec<i32> {
        if size < 7 {
            return vec![];
        }
        let p = if size <= 11 { 3 } else { 4 };
        let mut v = vec![p - 1, size - p];
        if size % 2 == 1 && size > 7 {
            v.push(size / 2);
        }
        v
    };
    let mut stars = vec![];
    for x in star(bx) {
        for y in star(by) {
            stars.push(x * 100 + y);
        }
    }
    let (cols, rows) = if rot % 2 == 1 { (by, bx) } else { (bx, by) };
    let letter = |x: i32| COLS.chars().nth(x as usize).unwrap_or('?').to_string();
    let colnames: Vec<String> = (0..cols).map(|c| { let (x, y) = from_display(rot, (bx, by), c, 0); if rot % 2 == 1 { (y + 1).to_string() } else { letter(x) } }).collect();
    let rownames: Vec<String> = (0..rows).map(|r| { let (x, y) = from_display(rot, (bx, by), 0, r); if rot % 2 == 1 { letter(x) } else { (y + 1).to_string() } }).collect();
    let mut occupied = vec![false; (bx * by) as usize];

    let own_list = if aids.own {
        let own = |n: NodeId| t.node(n).analysis.ownership.clone().filter(|o| o.len() as i32 == bx * by);
        own(cur).or_else(|| t.node(cur).parent.and_then(own))
    } else {
        None
    };
    let own_at = |x: i32, y: i32| -> Option<f64> { own_list.as_ref().and_then(|l| l.get(((by - 1 - y) * bx + x) as usize)).and_then(|v| v.as_f64()) };
    let mut owns = vec![];
    if own_list.is_some() {
        for y in 0..by {
            for x in 0..bx {
                if let Some(v) = own_at(x, y) {
                    let alpha = v.abs().min(1.0).powf(1.0 / 1.33) as f32;
                    let (c, base) = if v > 0.0 { ([0.0, 0.0, 0.10], 0.75) } else { ([0.92, 0.92, 1.0], 0.8) };
                    if alpha > 0.02 {
                        owns.push(Own { x, y, col: rgba(c, base * alpha) });
                    }
                }
            }
        }
    }

    let has_stone: HashMap<(i32, i32), Colour> = g.stones().iter().filter_map(|m| Some((m.coords?, m.player?))).collect();
    let mut drawn: HashMap<(i32, i32), bool> = HashMap::new();
    let mut stones = vec![];
    let path = t.nodes_from_root(cur);
    let mut realized: Option<f64> = None;
    let last_coords = t.single_move(cur).ok().flatten().and_then(|m| m.coords);
    for (i, &n) in path.iter().rev().enumerate() {
        let pl = t.points_lost(n).ok().flatten();
        let mut evalscale = 1.0f32;
        if let (Some(p), Some(r)) = (pl.filter(|p| *p != 0.0), realized.filter(|r| *r != 0.0)) {
            evalscale = if p <= 0.5 && r <= 1.5 { 0.0 } else { (r / p).clamp(0.0, 1.0) as f32 };
        }
        let placements = t.placements(n).unwrap_or_default();
        let moves = t.moves(n).unwrap_or_default();
        for (k, m) in moves.iter().chain(placements.iter()).enumerate() {
            let Some(c) = m.coords else { continue };
            let Some(player) = m.player else { continue };
            if has_stone.contains_key(&c) && !drawn.contains_key(&c) {
                drawn.insert(c, true);
                let is_placement = k >= moves.len();
                let for_player = eval_show_ai || !a.player(player).ai;
                let dot_on = aids.dots && i < show_last && for_player;
                let dot = match (dot_on, pl) {
                    (true, Some(p)) => {
                        let cl = eval_class(&thr, p);
                        if show_dots_class.get(cl).copied().unwrap_or(true) { rgba(colors[cl], 1.0) } else { Color::from_argb_u8(0, 0, 0, 0) }
                    }
                    _ => Color::from_argb_u8(0, 0, 0, 0),
                };
                let inner = if i == 0 && !is_placement && Some(c) == last_coords {
                    if player == Colour::B { 1 } else { 2 }
                } else {
                    0
                };
                let mut alpha = 1.0f32;
                let mut mark = Color::from_argb_u8(0, 0, 0, 0);
                let mut mark_scale = 0.0f32;
                if let Some(v) = own_at(c.0, c.1) {
                    let owner = if v > 0.0 { Colour::B } else { Colour::W };
                    if owner == player {
                        alpha = (0.85 + 0.15 * v.abs()) as f32;
                    } else {
                        alpha = 0.85;
                        mark = if owner == Colour::B { Color::from_rgb_u8(13, 13, 13) } else { Color::from_rgb_u8(242, 242, 242) };
                        mark_scale = v.abs().min(1.0) as f32;
                    }
                }
                stones.push(Stone {
                    x: c.0,
                    y: c.1,
                    color: if player == Colour::B { 0 } else { 1 },
                    inner,
                    dot,
                    dot_scale: evalscale,
                    num: if aids.nums { t.depth(n).unwrap_or(0).to_string().into() } else { "".into() },
                    alpha,
                    mark,
                    mark_scale,
                });
                occupied[(c.1 * bx + c.0) as usize] = true;
            }
        }
        realized = t.parent_realized_points_lost(n).ok().flatten();
    }
    for (c, _) in has_stone.iter() {
        if c.0 >= 0 && c.0 < bx && c.1 >= 0 && c.1 < by {
            occupied[(c.1 * bx + c.0) as usize] = true;
        }
    }

    let mut hints = vec![];
    let ended = a.end_result();
    let next = t.next_player(cur);
    if aids.policy {
        let pol = t.node(cur).analysis.policy.clone().filter(|p| p.len() as i32 == bx * by + 1);
        if let Some(p) = pol {
            let best = p.iter().filter_map(|v| v.as_f64()).fold(0.0, f64::max);
            for y in 0..by {
                for x in 0..bx {
                    let mp = p[((by - 1 - y) * bx + x) as usize].as_f64().unwrap_or(-1.0);
                    if mp < 0.0 {
                        continue;
                    }
                    let order = (5 + (mp - 1e-9).max(1e-9).log10() as i32).max(0).min(5) as usize;
                    let text_on = mp > 0.0001;
                    let l1 = if text_on { format!("{:.2}", 100.0 * mp).chars().take(4).collect::<String>() + "%" } else { String::new() };
                    hints.push(Hint {
                        x,
                        y,
                        col: rgba(colors[order], 0.5),
                        alpha: 0.5,
                        scale: if text_on { 0.98 * 0.95 } else { 0.98 * 0.5 },
                        l1: l1.into(),
                        l2: "".into(),
                        best: (mp - best).abs() < 1e-12,
                    });
                }
            }
        }
    } else if aids.top && ended.is_none() {
        let child_moves: Vec<String> = t.node(cur).children.iter().filter_map(|&c| t.single_move(c).ok().flatten().map(|m| m.gtp())).collect();
        if let Ok(cands) = t.candidate_moves(cur) {
            for d in cands {
                let Some(mv) = d.get("move").and_then(|v| v.as_str()).and_then(|s| Move::from_gtp(s, next)) else { continue };
                let Some((x, y)) = mv.coords else { continue };
                let visits = d.get("visits").and_then(|v| v.as_i64()).unwrap_or(0);
                let best = d.get("order").and_then(|v| v.as_i64()).unwrap_or(99) == 0;
                let name = d.get("move").and_then(|v| v.as_str()).unwrap_or("");
                let (mut scale, mut text_on, mut alpha) = (0.98f32, true, 0.8f32);
                if visits < low_visits && !best && !child_moves.iter().any(|c| c == name) {
                    (scale, text_on, alpha) = (0.7, false, 0.6);
                }
                let pl = d.get("pointsLost").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let sign = if next == Colour::B { 1.0 } else { -1.0 };
                let fld = |k: &str| d.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0);
                let text_of = |opt: &str| -> String {
                    match opt {
                        "top_move_delta_score" => format_loss(-pl, extra_precision),
                        "top_move_score" => format!("{:.1}", sign * fld("scoreLead")),
                        "top_move_winrate" => format!("{:.1}", (if sign > 0.0 { fld("winrate") } else { 1.0 - fld("winrate") }) * 100.0),
                        "top_move_delta_winrate" => format!("{:+.1}%", -fld("winrateLost") * 100.0),
                        "top_move_visits" => format_visits(visits),
                        _ => String::new(),
                    }
                };
                let shown: Vec<String> = [cfg.s("trainer/top_moves_show", "top_move_delta_score"), cfg.s("trainer/top_moves_show_secondary", "top_move_visits")]
                    .iter()
                    .filter(|o| TOP_MOVE_OPTIONS.iter().any(|(k, _)| k == o) && o.as_str() != "top_move_nothing")
                    .map(|o| text_of(o))
                    .collect();
                let text_on = text_on && !shown.is_empty();
                hints.push(Hint {
                    x,
                    y,
                    col: rgba(colors[eval_class(&thr, pl)], alpha),
                    alpha,
                    scale,
                    l1: if text_on { shown[0].as_str().into() } else { "".into() },
                    l2: if text_on && shown.len() > 1 { shown[1].as_str().into() } else { "".into() },
                    best,
                });
            }
        }
    }

    let mut marks = vec![];
    let best_xy = hints.iter().find(|h| h.best).map(|h| (h.x, h.y));
    if aids.next && ended.is_none() {
        for &c in &t.node(cur).children {
            if let Ok(Some(m)) = t.single_move(c) {
                if let Some((x, y)) = m.coords {
                    let col = if m.player == Some(Colour::B) { Color::from_rgb_u8(13, 13, 13) } else { Color::from_rgb_u8(242, 242, 242) };
                    let contrast = if best_xy == Some((x, y)) { white() } else { grey() };
                    marks.push(Mark { x, y, kind: 0, col, contrast });
                }
            }
        }
    }
    if let Some(sel) = a.advice_sel {
        if a.analyzer.is_some() || true {
            let ins = a.advice();
            if let Some(idea) = ins.ideas.get(sel) {
                for (p, kind) in &idea.points {
                    let (k, col) = match kind.as_str() {
                        "own" => (1, Color::from_argb_f32(0.95, 0.25, 0.85, 0.35)),
                        "opp" => (1, Color::from_argb_f32(0.95, 0.95, 0.3, 0.3)),
                        "vital" => (2, Color::from_argb_f32(1.0, 1.0, 0.85, 0.1)),
                        "own_area" => (3, Color::from_argb_f32(0.45, 0.25, 0.85, 0.35)),
                        "opp_area" => (3, Color::from_argb_f32(0.45, 0.95, 0.3, 0.3)),
                        _ => (3, Color::from_argb_f32(0.45, 0.35, 0.65, 1.0)),
                    };
                    marks.push(Mark { x: p.0, y: p.1, kind: k, col, contrast: col });
                }
            }
        }
    }

    let mut pvs = vec![];
    if let Some(pic) = a.pv_picture() {
        for &(x, y) in &pic.hidden {
            marks.push(Mark { x, y, kind: 4, col: Color::from_argb_f32(0.8, 0.85, 0.68, 0.40), contrast: white() });
        }
        for st in &pic.stones {
            let (x, y) = st.coords.unwrap_or((-1, -1));
            let (player, num) = (st.player, st.num);
            pvs.push(Stone { x, y, color: if player == Colour::B { 0 } else { 1 }, inner: 0, dot: Color::from_argb_u8(0, 0, 0, 0), dot_scale: 0.0, num: num.to_string().into(), alpha: 1.0, mark: Color::from_argb_u8(0, 0, 0, 0), mark_scale: 0.0 });
        }
    }

    let pass_text = if let Some(e) = ended {
        e
    } else if t.is_pass(cur).unwrap_or(false) {
        "pass".to_string()
    } else {
        String::new()
    };

    let analysed = t.analysis_exists(cur) && !a.aids_ruled_off();
    let st_winrate = if analysed { t.format_winrate(cur, None).unwrap_or_else(|| "...".into()) } else { "...".into() };
    let st_score = if analysed { t.format_score(cur, None).unwrap_or_else(|| "...".into()) } else { "...".into() };
    let st_loss = match t.points_lost(cur).ok().flatten() {
        Some(p) => format!("{p:.1}"),
        None => "...".into(),
    };

    let mut line = path.clone();
    let mut n = cur;
    while let Some(&c) = t.ordered_children(n).first() {
        line.push(c);
        n = c;
    }
    let cursor_idx = path.len() - 1;
    let len = line.len().max(2);
    let xf = |i: usize| i as f64 / (len - 1) as f64 * 1000.0;
    let scores: Vec<Option<f64>> = line.iter().map(|&n| if t.analysis_exists(n) { t.score(n) } else { None }).collect();
    let r = scores.iter().flatten().fold(10.0f64, |m, s| m.max(s.abs() * 1.1));
    let wrs: Vec<Option<f64>> = line.iter().map(|&n| if t.analysis_exists(n) { t.winrate(n) } else { None }).collect();
    let losses: Vec<Option<f64>> = line.iter().map(|&n| t.points_lost(n).ok().flatten()).collect();
    let mk = |vals: &[Option<f64>], f: &dyn Fn(f64) -> f64| -> String {
        let mut s = String::new();
        let mut pen_up = true;
        for (i, v) in vals.iter().enumerate() {
            match v {
                Some(v) => {
                    s.push_str(&format!("{} {:.1} {:.1} ", if pen_up { "M" } else { "L" }, xf(i), f(*v).clamp(0.0, 100.0)));
                    pen_up = false;
                }
                None => pen_up = true,
            }
        }
        s
    };
    let graph_score = mk(&scores, &|s| 50.0 - s / r * 50.0);
    let graph_wr = mk(&wrs, &|w| 100.0 - w * 100.0);
    let graph_loss = mk(&losses, &|l| 100.0 - l.clamp(0.0, 10.0) * 10.0);
    let graph_cursor = cursor_idx as f32 / (len - 1) as f32;

    let cur_depth = t.depth(cur).unwrap_or(0);
    let mut tree_rows = vec![];
    let mut stack: Vec<(NodeId, i32)> = vec![(0, 0)];
    while let Some((n, ind)) = stack.pop() {
        let d = t.depth(n).unwrap_or(0);
        if (d - cur_depth).abs() <= 25 && tree_rows.len() < 600 {
            let label = if n == 0 {
                "Root".to_string()
            } else {
                let m = t.single_move(n).ok().flatten();
                let who = if m.and_then(|m| m.player) == Some(Colour::B) { "B" } else { "W" };
                let what = m.map_or("setup".to_string(), |m| if m.is_pass() { "pass".into() } else { m.gtp() });
                format!("{d}. {who} {what}{}", if t.node(n).taken_back { "  (undone)" } else { "" })
            };
            let lost = t.points_lost(n).ok().flatten().is_some_and(|l| l >= 3.0);
            let col = if lost { Color::from_rgb_u8(0xe0, 0x66, 0x66) } else if n == cur { white() } else { grey() };
            let mut r = row(label, col, n == cur, ind, n as i32, 17.0);
            r.cur = n == cur;
            tree_rows.push(r);
        }
        let kids = t.ordered_children(n);
        for (i, &c) in kids.iter().enumerate().rev() {
            stack.push((c, if i == 0 { ind } else { ind + 1 }));
        }
    }

    let region_rot = a.display_region().map(|[x1, x2, y1, y2]| {
        let (c1, r1) = to_display(rot, (bx, by), x1, y1);
        let (c2, r2) = to_display(rot, (bx, by), x2, y2);
        [c1.min(c2), c1.max(c2), r1.min(r2), r1.max(r2)]
    });
    if rot != 0 {
        let td = |x: i32, y: i32| to_display(rot, (bx, by), x, y);
        for s in &mut stones { (s.x, s.y) = td(s.x, s.y); }
        for h in &mut hints { (h.x, h.y) = td(h.x, h.y); }
        for m in &mut marks { (m.x, m.y) = td(m.x, m.y); }
        for s in &mut pvs { if s.x >= 0 { (s.x, s.y) = td(s.x, s.y); } }
        for o in &mut owns { (o.x, o.y) = td(o.x, o.y); }
        let mut st = vec![];
        for q in &stars {
            let (c, r) = td(q / 100, q % 100);
            st.push(c * 100 + r);
        }
        stars = st;
        let mut occ = vec![false; (bx * by) as usize];
        for y in 0..by {
            for x in 0..bx {
                let (c, r) = td(x, y);
                occ[(r * cols + c) as usize] = occupied[(y * bx + x) as usize];
            }
        }
        occupied = occ;
    }

    let (cb, cw) = g.prisoner_count();
    View {
        region: region_rot,
        bx: cols,
        by: rows,
        stones,
        hints,
        pvs,
        marks,
        owns,
        stars,
        colnames,
        rownames,
        occupied,
        pass_text,
        cap_b: cb.to_string(),
        cap_w: cw.to_string(),
        st_winrate,
        st_score,
        st_loss,
        graph_score,
        graph_wr,
        graph_loss,
        graph_cursor,
        tree_rows,
        notes: t.node(cur).note.clone(),
    }
}

impl View {
    pub fn info_rows(&self, a: &App, details: bool) -> Vec<Row> {
        let t = &a.game.tree;
        let cur = a.game.current;
        let o = CommentOpts { details, interactive: false, ..Default::default() };
        let shape = t.shape_name(cur);
        let text = if t.analysis_exists(cur) || a.analyzer.is_none() { String::new() } else { String::new() };
        let text = if t.analysis_exists(cur) { t.comment(cur, &o, shape.as_deref()).unwrap_or(text) } else { text };
        let mut rows: Vec<Row> = text.lines().map(|l| row(l, white(), false, 0, -1, 18.0)).collect();
        if rows.is_empty() && a.aids.wants_engine() && a.analyzer.is_some() {
            rows.push(row("Waiting for KataGo...", grey(), false, 0, -1, 17.0));
        }
        rows
    }

    pub fn advice_rows(&self, a: &App) -> Vec<Row> {
        let ins = a.advice();
        let title = Color::from_rgb_u8(0xff, 0xd8, 0x60);
        let link = Color::from_rgb_u8(0x8f, 0xc3, 0xff);
        let mut rows = vec![];
        if let Some(first) = ins.summary.first() {
            rows.push(row(first.as_str(), white(), true, 0, -1, 20.0));
        }
        for s in ins.summary.iter().skip(1) {
            rows.push(row(s.as_str(), white(), false, 0, -1, 20.0));
        }
        rows.push(row(" ", white(), false, 0, -1, 10.0));
        if ins.ideas.is_empty() {
            rows.push(row("Nothing to add in this position.", grey(), false, 0, -1, 19.0));
        }
        for (i, idea) in ins.ideas.iter().enumerate() {
            let mark = if a.advice_sel == Some(i) { ">> " } else { "" };
            rows.push(row(format!("{mark}{}", idea.title), title, true, 0, i as i32, 20.0));
            if !idea.text.is_empty() {
                rows.push(row(idea.text.as_str(), white(), false, 0, -1, 19.0));
            }
            let names: Vec<String> = idea.concepts.iter().filter_map(|k| go::concepts::concept(k).map(|c| c[0].clone())).collect();
            if !names.is_empty() {
                rows.push(row(format!("Read: {}", names.join(" - ")), link, false, 0, -1, 17.0));
            }
            rows.push(row(" ", white(), false, 0, -1, 8.0));
        }
        rows.push(row("Click a title to see it on the board; click it again to clear.", grey(), false, 0, -1, 16.0));
        rows
    }
}
