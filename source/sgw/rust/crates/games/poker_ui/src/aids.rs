// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use poker::advisor::{action_title, verdict, StatRow};
use poker::cards::Card;
use poker::grids::{history_paint_ops, RangeGrid};
use poker::hero_outs::{cell_keys, OutsView, Role};
use poker::logic::{hand_strength_percentile, nash_push_pct};
use poker::tom::{Dashboard, TabUpdate};
use poker::window::{PanelRow, Window};
use slint::{Color, ModelRc, VecModel};

use crate::hands::{made_name, start_name};
use crate::{AdvLine, Band, CardV2, GapStep, GridCell, MetricRow, EqSeg, MoneyV, StatRowV, SumRow, SumStreet};

fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

fn rgb(r: i64, g: i64, b: i64) -> Color {
    Color::from_rgb_u8(r as u8, g as u8, b as u8)
}

pub fn decode_entities(s: &str) -> String {
    s.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#x27;", "'")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

pub fn html_to_text(h: &str) -> String {
    let h = h.replace("<br>", "\n").replace("<br/>", "\n").replace("</p>", "\n");
    let mut out = String::new();
    let mut in_tag = false;
    for c in h.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    decode_entities(&out).trim().to_string()
}

fn first_color(line: &str) -> Option<Color> {
    let i = line.find("color:#")? + 7;
    let hex: String = line[i..].chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    let v = |s: &str| u8::from_str_radix(s, 16).ok();
    match hex.len() {
        3 => Some(Color::from_rgb_u8(v(&hex[0..1])? * 17, v(&hex[1..2])? * 17, v(&hex[2..3])? * 17)),
        6 => Some(Color::from_rgb_u8(v(&hex[0..2])?, v(&hex[2..4])?, v(&hex[4..6])?)),
        _ => None,
    }
}

pub fn html_to_lines(h: &str) -> Vec<AdvLine> {
    let h = h.replace("<br/>", "<br>").replace("</p>", "<br>").replace("</div>", "<br>");
    h.split("<br>")
        .map(|l| {
            let text = html_to_text(l);
            let st = iq_ui::cardtext::styled(&text, true);
            AdvLine { text: text.into(), color: first_color(l).unwrap_or(Color::from_rgb_u8(0xdd, 0xdd, 0xdd)), st }
        })
        .collect()
}

pub fn cells_from_ops(ops: &[String]) -> Vec<GridCell> {
    let mut cells: Vec<GridCell> = vec![];
    let mut pen = rgb(255, 255, 255);
    for op in ops {
        let t: Vec<&str> = op.split(' ').collect();
        let n = |i: usize| t.get(i).and_then(|x| x.parse::<f64>().ok()).unwrap_or(0.0) as i64;
        match t[0] {
            "F" => cells.push(GridCell {
                text: "".into(),
                badge: "".into(),
                bg: rgb(n(5), n(6), n(7)),
                fg: pen,
                ring: rgb(60, 60, 60),
                ringw: 1.0,
            }),
            "P" => {
                if let Some(c) = cells.last_mut() {
                    c.ring = rgb(n(1), n(2), n(3));
                    c.ringw = n(4) as f32;
                }
            }
            "p" => pen = rgb(n(1), n(2), n(3)),
            "T" => {
                if let Some(c) = cells.last_mut() {
                    let text = t[5..].join(" ");
                    if c.text.is_empty() {
                        c.text = text.into();
                        c.fg = pen;
                    } else {
                        c.badge = text.into();
                    }
                }
            }
            _ => {}
        }
    }
    cells
}

pub fn range_cells(t: &TabUpdate) -> Vec<GridCell> {
    let mut g = RangeGrid::new();
    g.set_range(&t.range, if t.board_hits.is_empty() { None } else { Some(&t.board_hits) });
    let cells = cells_from_ops(&g.paint_ops(208, 208));
    if t.notation.starts_with("[FOLDED]") { cells.into_iter().map(grey_cell).collect() } else { cells }
}

pub fn grey(col: Color) -> Color {
    let l = (0.3 * col.red() as f32 + 0.59 * col.green() as f32 + 0.11 * col.blue() as f32) * 0.55;
    let v = l as u8;
    Color::from_rgb_u8(v, v, v)
}

fn grey_cell(mut c: GridCell) -> GridCell {
    c.bg = grey(c.bg);
    c.fg = grey(c.fg);
    c.ring = grey(c.ring);
    c
}

pub fn history_cells(w: &Window, name: &str) -> Vec<GridCell> {
    let empty = vec![];
    let h = w.ctx.history.history_of(name).unwrap_or(&empty);
    cells_from_ops(&history_paint_ops(h, 208, 208))
}

pub fn outs_cells(v: &OutsView) -> Vec<GridCell> {
    let keys = cell_keys();
    keys.iter()
        .enumerate()
        .map(|(i, k)| {
            let role = v.roles.get(i).map(|r| r.1).unwrap_or(Role::Unknown);
            let (bg, fg, ring) = match role {
                Role::Hole => (rgb(200, 160, 30), rgb(0, 0, 0), rgb(255, 220, 60)),
                Role::Board => (rgb(40, 90, 170), rgb(255, 255, 255), rgb(90, 140, 220)),
                Role::Out => (rgb(20, 130, 40), rgb(255, 255, 255), rgb(60, 200, 80)),
                Role::Dead => (rgb(60, 30, 30), rgb(150, 110, 110), rgb(80, 40, 40)),
                Role::Unknown => (rgb(34, 34, 34), rgb(190, 190, 190), rgb(60, 60, 60)),
            };
            GridCell { text: k.as_str().into(), badge: "".into(), bg, fg, ring, ringw: 1.0 }
        })
        .collect()
}

pub fn cards_v2(cards: &[Card], total: usize) -> Vec<CardV2> {
    (0..total)
        .map(|i| {
            let c = crate::card_v(cards.get(i).copied());
            CardV2 { rank: c.rank, suit: c.suit, color: c.color, back: c.back }
        })
        .collect()
}

pub fn style_label(style: &str) -> String {
    match style {
        "tom" => "Adaptive (reads you)".into(),
        s => {
            let mut c = s.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        }
    }
}

fn with_price(words: String, price: &str) -> String {
    if price.is_empty() { words } else { format!("{words}: {price}") }
}

pub fn stat_rows(rows: &[PanelRow]) -> (String, Vec<StatRowV>) {
    let god = rows.iter().any(|r| r.active && r.true_eq.is_some());
    let tells = !god && rows.iter().any(|r| !r.tells.is_empty());
    let srows: Vec<StatRow> = rows
        .iter()
        .map(|r| StatRow { god_equity: r.true_eq, equity: r.perceived_eq, pot_odds: r.pot_odds, is_active: r.active, is_hero: r.hero })
        .collect();
    let out_of_hand = !srows.iter().any(|r| r.is_hero && r.is_active);
    let mut title = if out_of_hand { String::new() } else { action_title(&srows, god, tells) };
    if let Some(h) = rows.iter().find(|r| r.hero && r.active && !r.price.is_empty()) {
        title = format!("{title} ({})", h.price);
    }
    let out = rows
        .iter()
        .map(|r| {
            let mut v = StatRowV {
                name: r.name.as_str().into(),
                tell: if tells { r.tells.as_str() } else { "" }.into(),
                active: r.active,
                hero: r.hero,
                has_pc: false,
                pc: Default::default(),
                verdict: "".into(),
                kind: 0,
                frac: 0.0,
                tick: r.pot_odds as f32,
                bar: "".into(),
                think: -1.0,
                truth: -1.0,
                gap: 0,
                nums: "".into(),
                ..Default::default()
            };
            if !r.active {
                v.tell = if tells { "folded".into() } else { v.tell };
                return v;
            }
            if tells {
                v.bar = "x".into();
                v.verdict = if r.pot_odds > 0.0 { with_price(format!("needs {:.0}%", r.pot_odds * 100.0), &r.price) } else { "nothing to call: check is free".into() }.into();
                if let Some(th) = r.thinks.filter(|_| r.hero) {
                    v.think = th.clamp(0.0, 1.0) as f32;
                    v.nums = format!("thinks {:.0}%", th * 100.0).into();
                }
                return v;
            }
            let eq = if god { r.true_eq.or(r.perceived_eq) } else { r.perceived_eq };
            if let Some(eq) = eq {
                let (icon, words, kind) = verdict(eq, r.pot_odds);
                v.bar = "x".into();
                v.frac = eq.clamp(0.0, 1.0) as f32;
                v.verdict = with_price(format!("{icon} {words}"), &r.price).into();
                if let Some(th) = r.thinks {
                    v.think = th.clamp(0.0, 1.0) as f32;
                    v.nums = format!("thinks {:.0}%", th * 100.0).into();
                    if let Some(tr) = r.true_eq.filter(|_| god) {
                        v.truth = tr.clamp(0.0, 1.0) as f32;
                        v.nums = format!("thinks {:.0}% \u{b7} truth {:.0}%", th * 100.0, tr * 100.0).into();
                        v.gap = if (tr - th).abs() < 0.005 { 0 } else if tr > th { 1 } else { 2 };
                    }
                }
                v.kind = match kind {
                    "good" => 1,
                    "thin" => 2,
                    _ => 3,
                };
            }
            v
        })
        .collect();
    (title, out)
}

const NONE: f32 = -1.0e6;

struct Row {
    group: &'static str,
    label: String,
    source: String,
    text: String,
    words: String,
    kind: i32,
    value: Option<f64>,
    lo: f64,
    hi: f64,
    origin: Option<f64>,
    target: Option<f64>,
    mark: Option<f64>,
    bands: Vec<(f64, f64, i32)>,
}

fn row(group: &'static str, label: &str, source: &str, lo: f64, hi: f64) -> Row {
    Row { group, label: label.into(), source: source.into(), text: "\u{2014}".into(), words: "".into(), kind: 0, value: None, lo, hi, origin: None, target: None, mark: None, bands: vec![] }
}

fn zone(v: f64, cuts: &[(f64, i32, &str)]) -> (i32, String) {
    for (upper, kind, words) in cuts {
        if v < *upper {
            return (*kind, words.to_string());
        }
    }
    let l = cuts.last().unwrap();
    (l.1, l.2.to_string())
}

const GOOD: i32 = 1;
const WARN: i32 = 2;
const BAD: i32 = 3;

pub fn metric_rows(d: &Dashboard, hero_hand: &[String]) -> (String, Vec<MetricRow>) {
    let mut rows: Vec<Row> = vec![];
    let mut r = row("Facing a bet", "Defend at least", "minimum defence frequency", 0.0, 100.0);
    match d.mdf_pct {
        None => r.words = "no bet to face".into(),
        Some(v) => {
            r.value = Some(v);
            r.text = format!("{v:.0}%");
            r.words = "of your range must continue".into();
        }
    }
    rows.push(r);
    let mut r = row("Facing a bet", "Stack depth M", "stack zones", 0.0, 30.0);
    match d.m_ratio {
        None => {
            if d.stack_bb == Some(0.0) {
                r.words = "all-in or no stack".into();
            }
        }
        Some(m) => {
            let (k, w) = zone(m, &[(1.0, BAD, "dead: move in now"), (6.0, BAD, "red zone: push or fold"), (10.0, WARN, "orange: raise or shove"), (20.0, WARN, "yellow: tighten up"), (1e9, GOOD, "green zone: full game")]);
            r.value = Some(m.min(30.0));
            r.bands = vec![(0.0, 6.0, 0), (6.0, 20.0, 1), (20.0, 30.0, 2)];
            r.target = Some(20.0);
            r.text = if m >= 10.0 { format!("{m:.0}") } else { format!("{m:.1}") };
            r.kind = k;
            r.words = w;
        }
    }
    rows.push(r);
    let mut r = row("Facing a bet", "Range advantage", "who holds more strong hands", -30.0, 30.0);
    r.origin = Some(0.0);
    match d.range_adv_pct {
        None => r.words = "before the flop".into(),
        Some(p) => {
            let v = p.clamp(-30.0, 30.0);
            let (k, w) = if v >= 3.0 { (GOOD, "your range fits the board") } else if v <= -3.0 { (BAD, "their range fits better") } else { (0, "even") };
            r.value = Some(v);
            r.bands = vec![(-30.0, -3.0, 0), (-3.0, 3.0, 1), (3.0, 30.0, 2)];
            r.target = Some(0.0);
            r.text = format!("{p:+.0}%");
            r.kind = k;
            r.words = w.into();
        }
    }
    rows.push(r);
    let mut r = row("This hand", "Reverse implied risk", "domination", 0.0, 30.0);
    if let Some(v) = d.reverse_implied_pct {
        let (k, w) = zone(v, &[(10.0, GOOD, "low"), (20.0, WARN, "moderate: pot control"), (1e9, BAD, "high: likely second-best")]);
        r.value = Some(v.min(30.0));
        r.bands = vec![(0.0, 10.0, 2), (10.0, 20.0, 1), (20.0, 30.0, 0)];
        r.text = format!("{v:.0}%");
        r.kind = k;
        r.words = w;
    }
    rows.push(r);
    match d.stack_bb {
        Some(sb) if sb > 0.0 && sb <= 15.0 && hero_hand.len() >= 2 => {
            let push = nash_push_pct(sb) * 100.0;
            let pct = hand_strength_percentile(hero_hand) * 100.0;
            let shove = pct >= 100.0 - push;
            let mut r = row("This hand", "Nash push", &format!("{sb:.0} BB, push-or-fold table"), 0.0, 100.0);
            r.value = Some(pct);
            r.bands = vec![(0.0, 100.0 - push, 0), (100.0 - push, 100.0, 2)];
            r.target = Some(100.0 - push);
            r.text = format!("top {:.0}%", 100.0 - pct);
            r.kind = if shove { GOOD } else { BAD };
            r.words = if shove { format!("SHOVE (range: top {push:.0}%)") } else { format!("FOLD (range: top {push:.0}%)") };
            rows.push(r);
        }
        sb => {
            let mut r = row("This hand", "Nash push", "only at 15 BB or less", 0.0, 100.0);
            r.words = if sb == Some(0.0) { "all-in or no stack" } else { "stack too deep to need it" }.into();
            rows.push(r);
        }
    }
    let mut r = row("This hand", "Realized equity", "won \u{f7} raw equity", 0.0, 130.0);
    match d.realized_ratio_pct {
        None => r.words = "after 3 hands".into(),
        Some(v) => {
            let (k, w) = zone(v, &[(75.0, BAD, "giving equity away"), (95.0, WARN, "slightly under"), (1e9, GOOD, "realising your equity")]);
            r.value = Some(v.min(130.0));
            r.bands = vec![(0.0, 75.0, 0), (75.0, 95.0, 1), (95.0, 130.0, 2)];
            r.target = Some(100.0);
            r.text = format!("{v:.0}%");
            r.kind = k;
            r.words = w;
        }
    }
    rows.push(r);
    let mut r = row("You", "VPIP / PFR", "tight-aggressive play", 0.0, 60.0);
    match d.hero_vpip_pct {
        None => r.words = "after 3 hands".into(),
        Some(v) => {
            let k = if (16.0..=30.0).contains(&v) { GOOD } else if (12.0..=40.0).contains(&v) { WARN } else { BAD };
            let style = if k == GOOD { "tight-aggressive" } else if v < 16.0 { "too tight" } else { "too loose" };
            let agf = d.hero_agf.map(|a| format!(", AGF {a:.1}")).unwrap_or_default();
            let pfr = d.hero_pfr_pct.map(|p| format!(" / {p:.0}%")).unwrap_or_default();
            r.value = Some(v.min(60.0));
            r.bands = vec![(0.0, 12.0, 0), (12.0, 16.0, 1), (16.0, 30.0, 2), (30.0, 40.0, 1), (40.0, 60.0, 0)];
            r.mark = d.hero_pfr_pct;
            r.text = format!("{v:.0}%{pfr}");
            r.kind = k;
            r.words = format!("{style}{agf}");
        }
    }
    rows.push(r);
    let mut r = row("You", "Tilt", "recent losses and mistakes", 0.0, 100.0);
    if let Some(t) = d.tilt_score {
        let (k, w) = zone(t as f64, &[(25.0, GOOD, "calm"), (40.0, WARN, "watch yourself"), (1e9, BAD, "TILT: take a break")]);
        r.value = Some(t as f64);
        r.bands = vec![(0.0, 25.0, 2), (25.0, 40.0, 1), (40.0, 100.0, 0)];
        r.text = format!("{t}");
        r.kind = k;
        r.words = w;
    }
    rows.push(r);
    if let Some(ror) = d.ror_pct {
        let (k, w) = zone(ror, &[(1.0, GOOD, "safe"), (5.0, WARN, "consider moving down"), (1e9, BAD, "bankroll too thin")]);
        let mut r = row("You", "Risk of ruin", "bankroll maths", 0.0, 10.0);
        r.value = Some(ror.min(10.0));
        r.bands = vec![(0.0, 1.0, 2), (1.0, 5.0, 1), (5.0, 10.0, 0)];
        r.text = format!("{ror:.1}%");
        r.kind = k;
        r.words = w;
        rows.push(r);
    } else if let Some(b) = d.bankroll_buyins {
        let n = d.lifetime_hands.unwrap_or(0);
        let (k, w) = zone(b, &[(10.0, BAD, "thin"), (20.0, WARN, "workable"), (1e9, GOOD, "deep enough")]);
        let mut r = row("You", "Bankroll depth", &format!("risk of ruin from hand 100 ({n} so far)"), 0.0, 40.0);
        r.value = Some(b.min(40.0));
        r.bands = vec![(0.0, 10.0, 0), (10.0, 20.0, 1), (20.0, 40.0, 2)];
        r.target = Some(20.0);
        r.text = format!("{b:.0} buy-ins");
        r.kind = k;
        r.words = w;
        rows.push(r);
    } else {
        rows.push(row("You", "Bankroll depth", d.ror_note.as_deref().unwrap_or("buy-ins"), 0.0, 40.0));
    }
    let mut title = None;
    'o: for want in [BAD, WARN] {
        for r in &rows {
            if r.kind == want && r.value.is_some() {
                title = Some(format!("{} {}: {}", r.label, r.text, r.words));
                break 'o;
            }
        }
    }
    let title = title.unwrap_or_else(|| {
        if rows.iter().any(|r| r.value.is_some()) {
            "No warnings: every measured stat is in its good range".into()
        } else {
            "Waiting for the first decision".into()
        }
    });
    let out = rows
        .into_iter()
        .map(|r| MetricRow {
            group: r.group.into(),
            label: r.label.as_str().into(),
            source: r.source.as_str().into(),
            text: r.text.as_str().into(),
            words: r.words.as_str().into(),
            kind: r.kind,
            has_value: r.value.is_some(),
            lo: r.lo as f32,
            hi: r.hi as f32,
            value: r.value.unwrap_or(r.lo) as f32,
            origin: r.origin.unwrap_or(r.lo) as f32,
            target: r.target.map(|x| x as f32).unwrap_or(NONE),
            mark: r.mark.map(|x| x as f32).unwrap_or(NONE),
            bands: model(r.bands.iter().map(|&(a, b, k)| Band { from: a as f32, to: b as f32, kind: k }).collect()),
        })
        .collect();
    (title, out)
}

fn cards_text(cs: &[Card]) -> String {
    cs.iter()
        .map(|c| {
            let v = crate::card_v(Some(*c));
            format!("{}{}", v.rank, v.suit)
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn summary(w: &Window) -> (String, Vec<SumStreet>) {
    let g = &w.g;
    let head = g
        .players
        .iter()
        .enumerate()
        .filter(|(i, p)| g.starting_stacks.get(*i).copied().unwrap_or(p.stack) > 0 || p.stack > 0)
        .map(|(i, p)| {
            let start = g.starting_stacks.get(i).copied().unwrap_or(p.stack);
            format!("{}: ${} \u{2192} ${} ({:+})", p.name, start, p.stack, p.stack - start)
        })
        .collect::<Vec<_>>()
        .join("   ");
    let streets = w
        .street_stats
        .iter()
        .map(|(street, rows)| {
            let board = w.board_by_street.iter().find(|(k, _)| k == street).map(|(_, b)| b.clone()).unwrap_or_default();
            let pot = w.pot_by_street.iter().find(|(k, _)| k == street).map(|(_, p)| *p).unwrap_or(0);
            let actions = w.street_actions.iter().find(|(k, _)| k == street).map(|(_, a)| a.join("\n")).unwrap_or_default();
            let srows = rows
                .iter()
                .map(|r| {
                    let p = g.players.iter().find(|p| p.name == r.name);
                    let hand = match p {
                        Some(p) if p.hand.len() >= 2 => {
                            let made = if board.is_empty() { start_name(&p.hand) } else { made_name(&p.hand, &board) };
                            format!("{}  {}", cards_text(&p.hand), made)
                        }
                        _ => String::new(),
                    };
                    SumRow {
                        name: r.name.as_str().into(),
                        hand: hand.into(),
                        eq: r.true_eq.map(|e| format!("{:.0}%", e * 100.0)).unwrap_or_default().into(),
                        result: "".into(),
                        hero: r.hero,
                        active: r.active,
                        bar: r.true_eq.unwrap_or(0.0).clamp(0.0, 1.0) as f32,
                        perceived: r.perceived_eq.clamp(0.0, 1.0) as f32,
                        ranges: r.range_eq.map_or(-1.0, |e| e.clamp(0.0, 1.0) as f32),
                        kind: if r.active { bar_kind(r.true_eq, r.perceived_eq, r.range_eq) } else { 0 },
                        eq_random: pct_text(r.true_eq.map(|_| r.perceived_eq)).into(),
                        eq_ranges: pct_text(r.range_eq).into(),
                        tick: r.pot_odds.clamp(0.0, 1.0) as f32,
                        ..Default::default()
                    }
                })
                .collect::<Vec<_>>();
            SumStreet {
                title: street.as_str().into(),
                board: if board.is_empty() { "".into() } else { cards_text(&board).into() },
                pot: format!("Pot after {street}: ${pot}").into(),
                actions: actions.into(),
                analysis: "".into(),
                rows: model(srows),
                ..Default::default()
            }
        })
        .collect();
    (head, streets)
}

pub fn summary_from_value(v: &serde_json::Value) -> (String, Vec<SumStreet>) {
    let obj = |k: &str| v.get(k).and_then(|x| x.as_object());
    let head = obj("player_results")
        .map(|m| {
            m.iter()
                .map(|(name, r)| {
                    let n = |i: usize| r.get(i).and_then(|x| x.as_i64()).unwrap_or(0);
                    format!("{name}: ${} \u{2192} ${} ({:+})", n(0), n(1), n(2))
                })
                .collect::<Vec<_>>()
                .join("   ")
        })
        .unwrap_or_default();
    let cards = |val: Option<&serde_json::Value>| -> Vec<Card> {
        val.and_then(|x| x.as_array()).map(|a| a.iter().filter_map(|c| c.as_str().and_then(Card::parse)).collect()).unwrap_or_default()
    };
    let mut streets = vec![];
    for street in ["Preflop", "Flop", "Turn", "River"] {
        let Some(rows) = obj("street_stats").and_then(|m| m.get(street)).and_then(|x| x.as_array()) else { continue };
        let board = cards(obj("board_by_street").and_then(|m| m.get(street)));
        let pot = obj("pot_by_street").and_then(|m| m.get(street)).and_then(|x| x.as_i64()).unwrap_or(0);
        let actions = obj("street_actions")
            .and_then(|m| m.get(street))
            .and_then(|x| x.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("\n"))
            .unwrap_or_default();
        let srows = rows
            .iter()
            .filter_map(|r| {
                let r = r.as_array()?;
                let name = r.first()?.as_str()?.to_string();
                let true_eq = r.get(1).and_then(|x| x.as_f64());
                let perceived = r.get(2).and_then(|x| x.as_f64()).unwrap_or(0.0);
                let range_eq = r.get(6).and_then(|x| x.as_f64());
                let hand_cards = cards(obj("player_hands").and_then(|m| m.get(&name)));
                let made = obj("made_hands_by_street").and_then(|m| m.get(street)).and_then(|m| m.get(&name)).and_then(|x| x.as_str()).unwrap_or("");
                let hand = if hand_cards.len() >= 2 { format!("{}  {}", cards_text(&hand_cards), made) } else { String::new() };
                Some(SumRow {
                    name: name.as_str().into(),
                    hand: hand.into(),
                    eq: true_eq.map(|e| format!("{:.0}%", e * 100.0)).unwrap_or_default().into(),
                    result: "".into(),
                    hero: r.get(5).and_then(|x| x.as_bool()).unwrap_or(false),
                    active: r.get(4).and_then(|x| x.as_bool()).unwrap_or(false),
                    bar: true_eq.unwrap_or(0.0).clamp(0.0, 1.0) as f32,
                    perceived: perceived.clamp(0.0, 1.0) as f32,
                    ranges: range_eq.map_or(-1.0, |e| e.clamp(0.0, 1.0) as f32),
                    kind: if r.get(4).and_then(|x| x.as_bool()).unwrap_or(false) { bar_kind(true_eq, perceived, range_eq) } else { 0 },
                    eq_random: pct_text(true_eq.map(|_| perceived)).into(),
                    eq_ranges: pct_text(range_eq).into(),
                    tick: r.get(3).and_then(|x| x.as_f64()).unwrap_or(0.0).clamp(0.0, 1.0) as f32,
                    ..Default::default()
                })
            })
            .collect::<Vec<_>>();
        streets.push(SumStreet {
            title: street.into(),
            board: if board.is_empty() { "".into() } else { cards_text(&board).into() },
            pot: format!("Pot after {street}: ${pot}").into(),
            actions: actions.into(),
            analysis: "".into(),
            rows: model(srows),
            ..Default::default()
        });
    }
    (head, streets)
}

pub fn switch_on(name: &str) -> bool {
    !std::env::var(name).is_ok_and(|v| v.trim() == "0")
}

pub fn results_of(w: &Window) -> Vec<(String, i64, i64)> {
    w.g.players.iter().enumerate().map(|(i, p)| (p.name.clone(), w.g.starting_stacks.get(i).copied().unwrap_or(p.stack), p.stack)).collect()
}

pub fn results_from_value(v: &serde_json::Value) -> Vec<(String, i64, i64)> {
    v.get("player_results")
        .and_then(|x| x.as_object())
        .map(|m| {
            m.iter()
                .map(|(name, r)| {
                    let n = |i: usize| r.get(i).and_then(|x| x.as_i64()).unwrap_or(0);
                    (name.clone(), n(0), n(1))
                })
                .collect()
        })
        .unwrap_or_default()
}

pub const MONEY_GAIN: Color = Color::from_rgb_u8(0x44, 0xff, 0x44);
pub const MONEY_LOSS: Color = Color::from_rgb_u8(0xff, 0x44, 0x44);
pub const MONEY_EVEN: Color = Color::from_rgb_u8(0x88, 0x88, 0x88);
pub const MONEY_BAR_GAIN: Color = Color::from_rgb_u8(0x2e, 0xcc, 0x40);
pub const MONEY_BAR_LOSS: Color = Color::from_rgb_u8(0xe0, 0x44, 0x33);

pub fn money_rows(res: &[(String, i64, i64)]) -> Vec<MoneyV> {
    let res: Vec<(String, i64, i64)> = res.iter().filter(|(_, a, b)| *a > 0 || *b > 0).cloned().collect();
    let res = res.as_slice();
    let top = res.iter().map(|(_, a, b)| (*a).max(*b)).max().unwrap_or(1).max(1) as f32;
    res.iter()
        .map(|(name, start, end)| {
            let change = end - start;
            let (text, color, bar) = match change.signum() {
                1 => (format!("+${change}"), MONEY_GAIN, MONEY_BAR_GAIN),
                -1 => (format!("-${}", -change), MONEY_LOSS, MONEY_BAR_LOSS),
                _ => ("$0".to_string(), MONEY_EVEN, MONEY_EVEN),
            };
            MoneyV {
                name: name.as_str().into(),
                change: change as i32,
                change_text: text.into(),
                stack_text: format!("${start} \u{2192} ${end}").into(),
                color,
                bar_color: bar,
                base: ((*start).min(*end).max(0) as f32 / top).clamp(0.0, 1.0),
                delta: ((change.abs()) as f32 / top).clamp(0.0, 1.0),
            }
        })
        .collect()
}

pub const BAR_ACTUAL: Color = Color::from_rgb_u8(0x2a, 0x8a, 0x2a);
pub const BAR_ACTUAL_LOW: Color = Color::from_rgb_u8(0xd0, 0x3b, 0x3b);
pub const BAR_ACTUAL_HIGH: Color = Color::from_rgb_u8(0x22, 0xd0, 0x22);
pub const BAR_RANDOM: Color = Color::from_rgb_u8(0x42, 0x96, 0xf0);
pub const BAR_RANGES: Color = Color::from_rgb_u8(0xe0, 0xb0, 0x20);

const STREET_ORDER: [&str; 4] = ["Preflop", "Flop", "Turn", "River"];

pub fn own_colours(streets: &mut [SumStreet], colour_of: &dyn Fn(&str) -> Option<(u8, u8, u8)>) {
    use slint::Model;
    for s in streets.iter_mut() {
        let mut rows: Vec<SumRow> = s.rows.iter().collect();
        let mut any = false;
        for r in rows.iter_mut() {
            if let Some((cr, cg, cb)) = colour_of(r.name.as_str()) {
                r.has_pc = true;
                r.pc = Color::from_rgb_u8(cr, cg, cb);
                any = true;
            }
        }
        if any {
            s.rows = model(rows);
        }
    }
}

pub fn folds_from_value(v: &serde_json::Value) -> Vec<(String, String, Option<f64>)> {
    v.get("folds")
        .and_then(|x| x.as_array())
        .map(|a| a.iter().filter_map(|f| Some((f.get(0)?.as_str()?.to_string(), f.get(1)?.as_str()?.to_string(), f.get(2).and_then(|e| e.as_f64())))).collect())
        .unwrap_or_default()
}

pub fn folds_of(w: &Window) -> Vec<(String, String, Option<f64>)> {
    w.fold_equity.iter().map(|(s, n, e)| (s.clone(), n.clone(), Some(*e))).collect()
}

pub const CARDS_NOT_SHOWN: &str = "still in: cards not shown";

pub fn finish_rows(streets: &mut [SumStreet], folds: &[(String, String, Option<f64>)]) {
    use slint::Model;
    let on = switch_on("POKER_FOLD_STATS");
    let order = |t: &str| STREET_ORDER.iter().position(|s| *s == t).unwrap_or(STREET_ORDER.len());
    let mut frozen: Vec<(String, f32, f32, f32)> = vec![];
    for s in streets.iter_mut() {
        let so = order(s.title.as_str());
        let mut rows: Vec<SumRow> = s.rows.iter().collect();
        for r in rows.iter_mut() {
            r.folded = 0;
            let fold = if on { folds.iter().find(|(_, n, _)| n.as_str() == r.name.as_str()) } else { None };
            match fold {
                Some((fs, _, None)) if order(fs) <= so => {
                    r.folded = if order(fs) == so { 1 } else { 2 };
                    r.eq = "".into();
                    r.result = format!("folded on the {fs}").into();
                }
                Some((fs, _, Some(eq))) if order(fs) == so => {
                    r.folded = 1;
                    r.bar = eq.clamp(0.0, 1.0) as f32;
                    r.eq = format!("{:.0}%", eq * 100.0).into();
                    r.kind = 0;
                    frozen.push((r.name.to_string(), r.bar, r.perceived, r.ranges));
                    r.result = format!("folded on the {fs}").into();
                }
                Some((fs, _, Some(eq))) if order(fs) < so => {
                    r.folded = 2;
                    if let Some((_, b, p, g)) = frozen.iter().find(|(n, ..)| n.as_str() == r.name.as_str()) {
                        r.bar = *b;
                        r.perceived = *p;
                        r.ranges = *g;
                    }
                    r.eq = format!("{:.0}%", eq * 100.0).into();
                    r.result = format!("folded on the {fs}").into();
                }
                _ => {}
            }
            let actual = match r.kind {
                1 => BAR_ACTUAL_LOW,
                2 => BAR_ACTUAL_HIGH,
                _ => BAR_ACTUAL,
            };
            let (a, p, g) = (actual, BAR_RANDOM, BAR_RANGES);
            (r.bar_col, r.perc_col, r.rng_col) = if r.folded == 2 { (grey(a), grey(p), grey(g)) } else { (a, p, g) };
            (r.think, r.truth, r.gap) = eq_marks(r.bar, r.ranges, r.folded);
            let (a, p, g) = (BAR_ACTUAL, BAR_RANDOM, BAR_RANGES);
            let (a, p, g) = if r.folded == 2 { (grey(a), grey(p), grey(g)) } else { (a, p, g) };
            let mut vals: Vec<(f32, Color)> = vec![];
            if !r.eq.is_empty() {
                vals.push((r.bar, a));
            }
            if !r.eq_random.is_empty() {
                vals.push((r.perceived, p));
            }
            if r.ranges >= 0.0 {
                vals.push((r.ranges, g));
            }
            r.segs = model(eq_segments(&vals));
            r.warn = match r.kind {
                1 => "\u{25bc} lower than both".into(),
                2 => "\u{25b2} higher than both".into(),
                _ => "".into(),
            };
        }
        s.rows = model(rows);
    }
}

fn gap_step(street: &str, real: f64, thinks: f64) -> GapStep {
    GapStep { label: poker::confidence::street_letter(street).into(), gap: (thinks - real) as f32, lean: poker::confidence::lean(real, thinks).code() }
}

pub fn confidence_rows(streets: &mut [SumStreet]) {
    use poker::confidence as cf;
    use slint::Model;
    let on = switch_on("POKER_GAP");
    let mut hist: Vec<(String, Vec<GapStep>)> = vec![];
    for s in streets.iter_mut() {
        let title = s.title.to_string();
        let mut rows: Vec<SumRow> = s.rows.iter().collect();
        let live = |r: &SumRow| r.active && r.folded == 0 && !r.eq.is_empty();
        let k = rows.iter().filter(|r| live(r) || (r.active && r.folded == 0 && r.eq.is_empty() && !r.name.is_empty())).count();
        let share = if k > 0 { cf::random_share(k) } else { -1.0 };
        let mut out: Vec<String> = vec![];
        let mut ins: Vec<String> = vec![];
        for r in rows.iter_mut() {
            r.shown = !on || live(r);
            if r.active && r.folded == 0 && r.eq.is_empty() && !r.name.is_empty() {
                ins.push(r.name.to_string());
                r.shown = true;
                r.lean = 0;
                r.lean_text = CARDS_NOT_SHOWN.into();
                r.nums = "".into();
                r.ring = -1.0;
                r.trend = Default::default();
                continue;
            }
            if live(r) {
                ins.push(r.name.to_string());
            }
            if !live(r) {
                if !r.eq.is_empty() || !r.result.is_empty() {
                    out.push(if r.result.is_empty() { r.name.to_string() } else { format!("{} ({})", r.name, r.result) });
                }
                continue;
            }
            let real = r.bar as f64;
            let thinks = if r.ranges >= 0.0 { Some(r.ranges as f64) } else if !r.eq_random.is_empty() { Some(r.perceived as f64) } else { None };
            r.ring = thinks.map_or(-1.0, |t| t as f32);
            r.share = share as f32;
            match thinks {
                Some(t) => {
                    r.lean = cf::lean(real, t).code();
                    r.lean_text = cf::words(real, t).into();
                }
                None => {
                    r.lean = 0;
                    r.lean_text = "".into();
                }
            }
            r.nums = cf::figures(Some(real), thinks, (share >= 0.0).then_some(share)).into();
            let name = r.name.to_string();
            let i = match hist.iter().position(|(n, _)| *n == name) {
                Some(i) => i,
                None => {
                    hist.push((name, vec![]));
                    hist.len() - 1
                }
            };
            if let (Some(t), true) = (thinks, matches!(title.as_str(), "Flop" | "Turn" | "River")) {
                hist[i].1.push(gap_step(&title, real, t));
            }
            r.trend = model(hist[i].1.clone());
        }
        let mut line = vec![];
        if on && !ins.is_empty() {
            line.push(format!("In the hand: {}.", ins.join(", ")));
        }
        if on && !out.is_empty() {
            line.push(format!("Out of the hand: {}.", out.join(", ")));
        }
        s.out = line.join(" ").into();
        s.rows = model(rows);
    }
}

#[derive(Clone, Debug, Default)]
pub struct WatchGaps {
    pub hand: i64,
    pub steps: Vec<(usize, String, GapStep)>,
}

fn watch_pair(p: &PanelRow) -> Option<(f64, Option<f64>)> {
    let real = p.true_eq?;
    Some((real, p.thinks.or(p.perceived_eq)))
}

impl WatchGaps {
    pub fn note(&mut self, hand: i64, street: usize, panel: &[PanelRow]) {
        if hand != self.hand {
            self.hand = hand;
            self.steps.clear();
        }
        let name = ["Preflop", "Flop", "Turn", "River"].get(street).copied().unwrap_or("River");
        for p in panel.iter().filter(|p| p.active) {
            if let Some((real, Some(t))) = watch_pair(p) {
                self.steps.retain(|(s, n, _)| !(*s == street && *n == p.name));
                if street >= 1 {
                    self.steps.push((street, p.name.clone(), gap_step(name, real, t)));
                }
            }
        }
    }
}

pub fn watch_rows(rows: Vec<StatRowV>, panel: &[PanelRow], gaps: &WatchGaps) -> Vec<StatRowV> {
    use poker::confidence as cf;
    let k = panel.iter().filter(|p| p.active && p.true_eq.is_some()).count();
    let share = if k > 0 { cf::random_share(k) } else { -1.0 };
    rows.into_iter()
        .zip(panel.iter())
        .filter(|(_, p)| p.active)
        .map(|(mut r, p)| {
            r.cg = true;
            r.share = share as f32;
            match watch_pair(p) {
                Some((real, thinks)) => {
                    r.truth = real.clamp(0.0, 1.0) as f32;
                    r.think = thinks.map_or(-1.0, |t| t.clamp(0.0, 1.0) as f32);
                    r.lean = thinks.map_or(0, |t| cf::lean(real, t).code());
                    r.lean_text = thinks.map(|t| cf::words(real, t)).unwrap_or_default().into();
                    r.nums = cf::figures(Some(real), thinks, (share >= 0.0).then_some(share)).into();
                }
                None => {
                    r.truth = -1.0;
                    r.think = -1.0;
                    r.lean = 0;
                    r.lean_text = "".into();
                    r.nums = "".into();
                }
            }
            let mut steps: Vec<(usize, GapStep)> = gaps.steps.iter().filter(|(_, n, _)| *n == p.name).map(|(s, _, g)| (*s, g.clone())).collect();
            steps.sort_by_key(|(s, _)| *s);
            r.trend = model(steps.into_iter().map(|(_, g)| g).collect());
            r
        })
        .collect()
}

pub fn tells_rows(rows: Vec<StatRowV>, panel: &[PanelRow]) -> Vec<StatRowV> {
    use poker::confidence as cf;
    let k = panel.iter().filter(|p| p.active && p.thinks.is_some()).count();
    let share = if k > 0 { cf::random_share(k) } else { -1.0 };
    rows.into_iter()
        .zip(panel.iter())
        .map(|(mut r, p)| {
            r.cg = true;
            r.ring_only = true;
            r.truth = -1.0;
            r.lean = 0;
            r.lean_text = "".into();
            r.trend = Default::default();
            match p.thinks.filter(|_| p.active) {
                Some(t) => {
                    r.share = share as f32;
                    r.think = t.clamp(0.0, 1.0) as f32;
                    r.lean_text = if share >= 0.0 && t > share + 0.05 {
                        "thinks it is better than a random hand"
                    } else if share >= 0.0 && t < share - 0.05 {
                        "thinks it is worse than a random hand"
                    } else {
                        "thinks it is about a random hand"
                    }
                    .into();
                    r.nums = cf::figures(None, Some(t), (share >= 0.0).then_some(share)).into();
                }
                None => {
                    r.share = -1.0;
                    r.think = -1.0;
                    r.nums = "".into();
                }
            }
            r
        })
        .collect()
}

pub fn eq_segments(vals: &[(f32, Color)]) -> Vec<EqSeg> {
    let mut v: Vec<(f32, Color)> = vals.iter().map(|(l, c)| (l.clamp(0.0, 1.0), *c)).collect();
    v.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut out: Vec<EqSeg> = vec![];
    for (len, col) in v {
        let h = match out.last() {
            Some(prev) if (prev.len - len).abs() < 0.005 => prev.h * 0.5,
            _ => 1.0,
        };
        out.push(EqSeg { len, col, h });
    }
    out
}

pub fn eq_marks(actual: f32, ranges: f32, folded: i32) -> (f32, f32, i32) {
    if ranges < 0.0 || folded == 2 {
        return (-1.0, -1.0, 0);
    }
    let gap = if (actual - ranges).abs() < 0.005 { 0 } else if actual > ranges { 1 } else { 2 };
    (ranges, actual, gap)
}

pub fn style_streets(streets: &mut [SumStreet]) {
    use slint::Model;
    let st = |t: &str| iq_ui::cardtext::styled(t, true);
    for s in streets.iter_mut() {
        s.board_st = st(&s.board);
        s.actions_st = st(&if s.actions.is_empty() { String::new() } else { format!("What was done:\n{}", s.actions) });
        s.analysis_st = st(&s.analysis);
        let rows: Vec<SumRow> = s
            .rows
            .iter()
            .map(|mut r| {
                r.hand_st = st(&r.hand);
                r
            })
            .collect();
        s.rows = model(rows);
    }
}

fn pct_text(e: Option<f64>) -> String {
    e.map(|e| format!("{:.0}%", e * 100.0)).unwrap_or_default()
}

pub fn bar_kind(actual: Option<f64>, random: f64, ranges: Option<f64>) -> i32 {
    match (actual, ranges) {
        (Some(a), Some(r)) => {
            let (a, random, r) = ((a * 100.0).round(), (random * 100.0).round(), (r * 100.0).round());
            if a < random && a < r {
                1
            } else if a > random && a > r {
                2
            } else {
                0
            }
        }
        _ => 0,
    }
}

pub fn split_analysis(text: &str) -> (String, Vec<(String, String)>) {
    const STREETS: [&str; 4] = ["Preflop", "Flop", "Turn", "River"];
    let mut general: Vec<&str> = vec![];
    let mut per: Vec<(String, Vec<&str>)> = vec![];
    let mut cur: Option<usize> = None;
    for line in text.lines() {
        let head = STREETS.iter().find(|s| line.strip_prefix(**s).is_some_and(|r| r.starts_with(" - ")));
        if let Some(st) = head {
            let i = per.iter().position(|(n, _)| n == st).unwrap_or_else(|| {
                per.push((st.to_string(), vec![]));
                per.len() - 1
            });
            cur = Some(i);
        } else if !line.starts_with(' ') {
            cur = None;
        }
        match cur {
            Some(i) => per[i].1.push(line),
            None => general.push(line),
        }
    }
    (general.join("\n"), per.into_iter().map(|(n, l)| (n, l.join("\n"))).collect())
}

pub fn merge_analysis(streets: &mut [SumStreet], text: &str) -> String {
    let (general, per) = split_analysis(text);
    for s in streets.iter_mut() {
        if let Some((_, t)) = per.iter().find(|(n, _)| n.as_str() == s.title.as_str()) {
            s.analysis = t.as_str().into();
        }
    }
    general
}

pub fn reads_legend(streets: &[SumStreet]) -> String {
    use slint::Model;
    let mut people: Vec<String> = vec![];
    let mut bots: Vec<String> = vec![];
    for s in streets {
        for r in s.rows.iter() {
            if r.ranges < 0.0 {
                continue;
            }
            let (list, name) = (if r.hero { &mut people } else { &mut bots }, r.name.to_string());
            if !list.contains(&name) {
                list.push(name);
            }
        }
    }
    let mut parts = vec![];
    if !people.is_empty() {
        parts.push(format!("{}: adaptive reads (this hand's play against their past hands)", people.join(", ")));
    }
    if !bots.is_empty() {
        parts.push(format!("{}: base rates for their style, as the table looks from their seat (no bot keeps a range model of its own)", bots.join(", ")));
    }
    if parts.is_empty() { String::new() } else { format!("Ranges used. {}.", parts.join("; ")) }
}

pub fn model_of<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    model(v)
}
