// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::ai::{self, signalling_text, HintInput, Job, Prepared};
use biq_core::ai_analysis as aa;
use biq_core::bidding_systems::get_system;
use biq_core::game::{bid_to_str, card_hint_report, Env, Settings};
use biq_core::models::*;
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashSet};

pub const PLAN_TITLE: &str = "Strategy plan";
pub const PLAN_MARK: &str = "\u{1}PLAN\n";

#[derive(Clone, Debug, PartialEq)]
pub struct PNext {
    pub when: String,
    pub go: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PStep {
    pub id: usize,
    pub act: String,
    pub why: String,
    pub next: Vec<PNext>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub goal: String,
    pub first: String,
    pub steps: Vec<PStep>,
    pub takeaway: String,
}

pub const MAX_STEPS: usize = 7;

pub fn plan_schema(legal: &[String]) -> Value {
    json!({"type": "object", "required": ["goal", "first", "steps", "takeaway"], "properties": {
        "goal": {"type": "string", "maxLength": 160},
        "first": {"type": "string", "enum": legal},
        "steps": {"type": "array", "minItems": 2, "maxItems": MAX_STEPS, "items": {"type": "object", "required": ["id", "do", "why", "next"], "properties": {
            "id": {"type": "integer"},
            "do": {"type": "string", "maxLength": 110},
            "why": {"type": "string", "maxLength": 170},
            "next": {"type": "array", "maxItems": 3, "items": {"type": "object", "required": ["when", "go"], "properties": {
                "when": {"type": "string", "maxLength": 80},
                "go": {"type": "integer"}}}}}}},
        "takeaway": {"type": "string", "maxLength": 200}}})
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("").trim().to_string()
}

pub fn parse_plan(v: &Value) -> Result<Plan, Vec<String>> {
    let mut errs = Vec::new();
    let steps_v = v.get("steps").and_then(|x| x.as_array()).cloned().unwrap_or_default();
    let n = steps_v.len();
    let mut steps = Vec::new();
    for (i, st) in steps_v.iter().enumerate() {
        let id = st.get("id").and_then(|x| x.as_i64()).unwrap_or(-1);
        if id != i as i64 + 1 {
            errs.push(format!("step ids must run 1, 2, 3 ... in order (step {} has id {id})", i + 1));
        }
        let mut next = Vec::new();
        for nx in st.get("next").and_then(|x| x.as_array()).cloned().unwrap_or_default() {
            let go = nx.get("go").and_then(|x| x.as_i64()).unwrap_or(-1);
            if go != 0 && !(go > i as i64 + 1 && go <= n as i64) {
                errs.push(format!("step {}: a branch may only go to a later step (2..{n}) or to 0 to end the plan, not to {go}", i + 1));
            }
            next.push(PNext { when: s(&nx, "when"), go: go.max(0) as usize });
        }
        if s(st, "do").is_empty() {
            errs.push(format!("step {} has no action", i + 1));
        }
        steps.push(PStep { id: i + 1, act: s(st, "do"), why: s(st, "why"), next });
    }
    for k in 2..=n {
        if !steps.iter().any(|st| st.next.iter().any(|x| x.go == k)) {
            errs.push(format!("step {k} is never reached: some earlier step must have a branch that goes to it"));
        }
    }
    if s(v, "goal").is_empty() {
        errs.push("goal is empty".into());
    }
    if errs.is_empty() {
        Ok(Plan { goal: s(v, "goal"), first: s(v, "first"), steps, takeaway: s(v, "takeaway") })
    } else {
        Err(errs)
    }
}

pub fn card_tokens(text: &str) -> Vec<Card> {
    let ch: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let rank_at = |i: usize| -> Option<(Rank, usize)> {
        let c = *ch.get(i)?;
        if c == '1' && ch.get(i + 1) == Some(&'0') {
            return Some((4, 2));
        }
        let r = rank_from_str(&c.to_string())?;
        if c == '1' || c == '0' {
            return None;
        }
        Some((r, 1))
    };
    for i in 0..ch.len() {
        let sym = match ch[i] {
            '\u{2660}' => Some(SPADES),
            '\u{2665}' => Some(HEARTS),
            '\u{2666}' => Some(DIAMONDS),
            '\u{2663}' => Some(CLUBS),
            _ => None,
        };
        if let Some(su) = sym {
            if let Some((r, _)) = rank_at(i + 1) {
                out.push(Card::new(su, r));
            }
            continue;
        }
        if matches!(ch[i], 'S' | 'H' | 'D' | 'C') && (i == 0 || !ch[i - 1].is_alphanumeric()) {
            if let Some((r, len)) = rank_at(i + 1) {
                if !ch.get(i + 1 + len).map(|c| c.is_alphanumeric()).unwrap_or(false) {
                    out.push(Card::new(suit_from_char(ch[i]).unwrap(), r));
                }
            }
        }
    }
    out
}

pub fn check_plan(v: &Value, choice: &str, gone: &HashSet<Card>, play: bool) -> Vec<String> {
    let mut errs = Vec::new();
    if !choice.is_empty() && s(v, "first") != choice {
        errs.push(format!("first must be {choice}: the engine's own {} and the plan starts with it (you have {})", if play { "card" } else { "call" }, s(v, "first")));
    }
    let plan = match parse_plan(v) {
        Ok(p) => p,
        Err(e) => {
            errs.extend(e);
            return errs;
        }
    };
    if !choice.is_empty() {
        let first_act = plan.steps[0].act.to_lowercase();
        let forms: Vec<String> = if play {
            match Card::from_str(choice) {
                Some(c) => vec![aa::card_symbol(c).to_lowercase(), c.to_str().to_lowercase()],
                None => vec![choice.to_lowercase()],
            }
        } else {
            match biq_core::bidder::reason_text::bid_from_str(choice) {
                Ok(b) => vec![aa::bid_symbol(&b).to_lowercase(), bid_to_str(&b).to_lowercase(), choice.to_lowercase()],
                Err(_) => vec![choice.to_lowercase()],
            }
        };
        let named = forms.iter().any(|f| first_act.contains(f.as_str())) || (!play && first_act.contains(choice.to_lowercase().as_str()));
        if !named {
            errs.push(format!("step 1 must say to {} {choice}", if play { "play" } else { "bid" }));
        }
    }
    if play {
        for st in &plan.steps {
            for c in card_tokens(&st.act) {
                if gone.contains(&c) {
                    errs.push(format!("step {} tells the player to use {}, which has already been played", st.id, aa::card_symbol(c)));
                }
            }
        }
    }
    errs
}

pub fn plan_text(p: &Plan) -> String {
    format!("Goal: {}\n\n{}", p.goal, steps_text(p))
}

pub fn steps_text(p: &Plan) -> String {
    let mut t = String::new();
    for st in &p.steps {
        if !t.is_empty() {
            t.push('\n');
        }
        t.push_str(&format!("{}. {}", st.id, st.act));
        if !st.why.is_empty() {
            t.push_str(&format!("\n   Why: {}", st.why));
        }
        for n in &st.next {
            if n.go == 0 {
                t.push_str(&format!("\n   {} -> the plan ends.", n.when));
            } else {
                t.push_str(&format!("\n   {} -> go to step {}.", n.when, n.go));
            }
        }
    }
    if !p.takeaway.is_empty() {
        t.push_str(&format!("\n\nTakeaway: {}", p.takeaway));
    }
    t
}

#[derive(Clone, Debug, PartialEq)]
pub struct DrawNode {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub title: String,
    pub body: String,
    pub kind: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DrawEdge {
    pub path: String,
    pub head: String,
    pub label: String,
    pub lx: f32,
    pub ly: f32,
    pub lw: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawing {
    pub nodes: Vec<DrawNode>,
    pub edges: Vec<DrawEdge>,
    pub w: f32,
    pub h: f32,
}

pub const NODE_W: f32 = 230.0;
const GAP_X: f32 = 36.0;
const MARGIN: f32 = 24.0;

fn lines_of(text: &str, per_line: usize) -> usize {
    let mut lines = 0;
    for para in text.split('\n') {
        let mut cur = 0;
        let mut any = false;
        for w in para.split_whitespace() {
            let l = w.chars().count();
            if cur > 0 && cur + 1 + l > per_line {
                lines += 1;
                cur = l;
            } else {
                cur += if cur > 0 { 1 + l } else { l };
            }
            any = true;
        }
        if any || para.is_empty() {
            lines += 1;
        }
    }
    lines.max(1)
}

pub fn layout(p: &Plan) -> Drawing {
    let n = p.steps.len();
    if n == 0 {
        return Drawing::default();
    }
    let mut level = vec![0usize; n];
    for i in 0..n {
        for nx in &p.steps[i].next {
            if nx.go > i + 1 && nx.go <= n {
                level[nx.go - 1] = level[nx.go - 1].max(level[i] + 1);
            }
        }
    }
    let has_end = p.steps.iter().any(|st| st.next.iter().any(|x| x.go == 0));
    let mut nlevels = level.iter().copied().max().unwrap_or(0) + 1;
    let end_level = nlevels;
    if has_end {
        nlevels += 1;
    }
    let hs: Vec<f32> = p.steps.iter().map(|st| 14.0 + 17.0 * lines_of(&format!("{}. {}", st.id, st.act), 26) as f32 + 4.0 + 14.0 * lines_of(&st.why, 33) as f32 + 6.0).collect();
    let mut by_level: Vec<Vec<usize>> = vec![vec![]; nlevels];
    for i in 0..n {
        by_level[level[i]].push(i);
    }
    if has_end {
        by_level[end_level].push(usize::MAX);
    }
    let widest = by_level.iter().map(|l| l.len()).max().unwrap_or(1) as f32;
    let w = (widest * NODE_W + (widest - 1.0) * GAP_X + 2.0 * MARGIN).max(NODE_W + 2.0 * MARGIN + 120.0);
    let mut lvl_h = vec![0f32; nlevels];
    let mut lvl_y = vec![0f32; nlevels];
    for (k, l) in by_level.iter().enumerate() {
        lvl_h[k] = l.iter().map(|&i| if i == usize::MAX { 34.0 } else { hs[i] }).fold(0.0, f32::max);
    }
    let out_total: Vec<usize> = (0..nlevels).map(|k| by_level[k].iter().filter(|&&i| i != usize::MAX).map(|&i| p.steps[i].next.len()).sum()).collect();
    let mut y = MARGIN;
    for k in 0..nlevels {
        lvl_y[k] = y;
        y += lvl_h[k] + 30.0 + 20.0 * out_total[k] as f32;
    }
    let h = y - 30.0 + MARGIN;
    let mut pos: Vec<(f32, f32)> = vec![(0.0, 0.0); n];
    let mut end_pos = (0.0, 0.0);
    for (k, l) in by_level.iter().enumerate() {
        let cnt = l.len() as f32;
        let total = cnt * NODE_W + (cnt - 1.0) * GAP_X;
        let x0 = (w - total) / 2.0;
        for (j, &i) in l.iter().enumerate() {
            let x = x0 + j as f32 * (NODE_W + GAP_X);
            if i == usize::MAX {
                end_pos = (x, lvl_y[k]);
            } else {
                pos[i] = (x, lvl_y[k]);
            }
        }
    }
    let mut d = Drawing { w, h, ..Default::default() };
    for (i, st) in p.steps.iter().enumerate() {
        d.nodes.push(DrawNode { x: pos[i].0, y: pos[i].1, w: NODE_W, h: hs[i], title: format!("{}. {}", st.id, st.act), body: st.why.clone(), kind: 0 });
    }
    if has_end {
        d.nodes.push(DrawNode { x: end_pos.0 + 40.0, y: end_pos.1, w: NODE_W - 80.0, h: 34.0, title: "Plan ends".into(), body: String::new(), kind: 2 });
    }
    let mut chan = vec![0usize; nlevels];
    for (i, st) in p.steps.iter().enumerate() {
        let cnt = st.next.len();
        for (k, nx) in st.next.iter().enumerate() {
            let (tx, ty) = if nx.go == 0 { (end_pos.0 + 40.0 + (NODE_W - 80.0) / 2.0, end_pos.1) } else { (pos[nx.go - 1].0 + NODE_W / 2.0, pos[nx.go - 1].1) };
            let sx = pos[i].0 + NODE_W * (k as f32 + 1.0) / (cnt as f32 + 1.0);
            let sy = pos[i].1 + hs[i];
            let c = chan[level[i]];
            chan[level[i]] += 1;
            let ym = lvl_y[level[i]] + lvl_h[level[i]] + 14.0 + 20.0 * c as f32;
            let tgt_level = if nx.go == 0 { end_level } else { level[nx.go - 1] };
            let span = tgt_level - level[i];
            let mut path = format!("M {sx} {sy} L {sx} {ym}");
            if span > 1 {
                let gx = if (i + nx.go) % 2 == 0 { MARGIN / 2.0 } else { w - MARGIN / 2.0 };
                let yt = ty - 12.0;
                path.push_str(&format!(" L {gx} {ym} L {gx} {yt} L {tx} {yt} L {tx} {ty}"));
            } else {
                path.push_str(&format!(" L {tx} {ym} L {tx} {ty}"));
            }
            let head = format!("M {tx} {ty} L {} {} L {} {} Z", tx - 5.0, ty - 9.0, tx + 5.0, ty - 9.0);
            let lw = (nx.when.chars().count() as f32 * 6.2 + 12.0).clamp(40.0, 230.0);
            let (lx, ly) = if span > 1 {
                ((sx + 6.0).clamp(2.0, w - lw - 2.0), ym - 17.0)
            } else if tx + 6.0 + lw <= w - 2.0 {
                (tx + 6.0, ym + 6.0)
            } else {
                ((tx - 6.0 - lw).max(2.0), ym + 6.0)
            };
            d.edges.push(DrawEdge { path, head, label: nx.when.clone(), lx, ly, lw });
        }
    }
    d
}

pub fn payload(header: &str, plan_json: &Value) -> String {
    format!("{PLAN_MARK}{}", json!({"header": header, "plan": plan_json}))
}

pub fn open_payload(text: &str) -> Option<(String, Plan)> {
    let body = text.strip_prefix(PLAN_MARK)?;
    let v: Value = serde_json::from_str(body).ok()?;
    let plan = parse_plan(v.get("plan")?).ok()?;
    Some((v.get("header").and_then(|h| h.as_str()).unwrap_or("").to_string(), plan))
}

pub fn salvage(reply: &str) -> String {
    let t = reply.trim();
    if let Ok(v) = serde_json::from_str::<Value>(t) {
        let mut lines = Vec::new();
        for (i, st) in v.get("steps").and_then(|x| x.as_array()).cloned().unwrap_or_default().iter().enumerate() {
            let act = s(st, "do");
            if act.is_empty() {
                continue;
            }
            let why = s(st, "why");
            lines.push(format!("{}. {}{}", i + 1, act, if why.is_empty() { String::new() } else { format!(" ({why})") }));
        }
        return lines.join("\n");
    }
    let low = t.to_lowercase();
    let refusal = ["i cannot", "i can't", "i can not", "i'm unable", "i am unable", "i'm sorry", "i am sorry", "as an ai"].iter().any(|r| low.contains(r));
    if t.is_empty() || refusal || t.starts_with('{') || t.starts_with('[') {
        String::new()
    } else {
        t.chars().take(1500).collect()
    }
}

pub fn fallback_text(header: &str, last_reply: &str, errs: &str) -> String {
    let mut t = format!("{header}\n\nThe model's strategy plan could not be drawn");
    if errs.is_empty() {
        t.push_str(".\n");
    } else {
        t.push_str(&format!(" ({errs}).\n"));
    }
    let sal = salvage(last_reply);
    if !sal.is_empty() {
        t.push_str(&format!("\nWhat the model wrote:\n{sal}\n"));
    }
    t.push_str("\nThe recommendation above is the engine's own and does not depend on the model.");
    t
}

fn tricks_so_far(b: &BoardState) -> (i64, i64) {
    let trump = b.contract.and_then(|c| if c.suit == NOTRUMP { None } else { Some(c.suit) });
    let (mut ns, mut ew) = (0, 0);
    for t in &b.tricks {
        let w = t.winner.or_else(|| if t.cards.len() == 4 { Some(biq_core::play::declarer_search::_winner(&t.cards, t.leader, trump)) } else { None });
        match w {
            Some(w) if seat_is_ns(w) => ns += 1,
            Some(_) => ew += 1,
            None => {}
        }
    }
    (ns, ew)
}

pub fn played_cards(b: &BoardState) -> HashSet<Card> {
    let mut gone = HashSet::new();
    for t in b.tricks.iter().chain(b.current_trick.iter()) {
        for c in &t.cards {
            gone.insert(*c);
        }
    }
    gone
}

pub fn unseen_text(b: &BoardState, seat: Seat, open: &[Seat]) -> String {
    let gone = played_cards(b);
    let mut seen: BTreeSet<u8> = gone.iter().map(|c| c.code52()).collect();
    for &s in open.iter().chain(std::iter::once(&seat)) {
        if let Some(h) = &b.hands[s as usize] {
            for c in &h.cards {
                seen.insert(c.code52());
            }
        }
    }
    let mut parts = Vec::new();
    for su in 0..4u8 {
        let mut cs: Vec<u8> = (0..13u8).filter(|r| !seen.contains(&(su * 13 + r))).collect();
        cs.sort();
        let txt: String = cs.iter().map(|&r| rank_to_char(r)).collect();
        parts.push(format!("{} {}", aa::card_symbol(Card::new(su, 0)).chars().next().unwrap_or('?'), if txt.is_empty() { "-".into() } else { txt }));
    }
    parts.join("   ")
}

fn rank_plain(r: Rank) -> String {
    match rank_to_char(r) {
        'T' => "10".into(),
        c => c.to_string(),
    }
}

fn play_facts(g: &HintInput, seat: Seat, rep: Option<&biq_core::hint_why::HintReport>, open: &[Seat]) -> Vec<String> {
    let b = &g.board;
    let mut lines = Vec::new();
    let (ns, ew) = tricks_so_far(b);
    if let Some(c) = b.contract {
        let role = if seat_is_ns(seat) == seat_is_ns(c.declarer) { "declaring" } else { "defending" };
        lines.push(format!("Contract {} by {}; {} is {role}. Tricks so far: North-South {ns}, East-West {ew}.", c.to_str(), seat_to_char(c.declarer), seat_to_char(seat)));
    }
    if let Some(r) = rep {
        lines.push(format!("{}'s side needs {} more trick{} to {} the contract.", seat_to_char(seat), r.need.max(0), if r.need == 1 { "" } else { "s" }, if r.defending { "beat" } else { "make" }));
    }
    lines.push(format!("Cards nobody has shown {} (so they are in the hidden hands): {}", seat_to_char(seat), unseen_text(b, seat, open)));
    if let Some(r) = rep {
        lines.push(format!("Double-dummy results over {} sampled layouts of the hidden hands (each consistent with the bidding and the cards played):", r.n));
        for l in r.lines.iter().take(6) {
            lines.push(format!("  {}: {} the contract in {} of {} layouts, {:.1} tricks on average", aa::card_symbol(l.card), if r.defending { "beats" } else { "makes" }, l.goal_layouts, r.n, l.avg_tricks));
        }
        lines.push(format!("The engine's reason: {}", r.text));
    }
    lines
}

pub fn plan_job(env: Env, settings: Settings, g: HintInput, seat: Seat) -> Job {
    let phase = if g.bidding { "bidding" } else { "play" };
    Job {
        title: PLAN_TITLE.into(),
        wait_label: format!("{} is planning your {}...", ai::MODEL_MARK, if g.bidding { "bidding" } else { "play" }),
        build: Box::new(move || {
            let board = g.board.clone();
            let play = phase == "play";
            let (legal, choice, header, facts): (Vec<String>, String, String, Vec<String>) = if !play {
                let legal: Vec<String> = aa::legal_calls(&board.auction, board.dealer).iter().map(bid_to_str).collect();
                let meanings = aa::public_call_meanings(&board.auction, board.dealer);
                let (ns, ew) = settings.side_names();
                let name = if seat_is_ns(seat) { ns } else { ew };
                let (b, why) = aa::system_call(&env.data_dir, &env.sys_dir, &name, seat, board.hands[seat as usize].as_ref(), board.dealer, board.vul(), &board.auction);
                let (c, r) = match b {
                    Some(b) => (bid_to_str(&b), why),
                    None => (String::new(), String::new()),
                };
                let mut facts = vec![format!("Legal calls now: {}", legal.join(", "))];
                if !meanings.is_empty() {
                    facts.push("What the calls so far mean (the alerts shown at the table):".into());
                    facts.extend(meanings);
                }
                let header = if c.is_empty() { "The computer has no call to recommend here.".to_string() } else { format!("The computer recommends: bid {}{}", bid_symbol_of(&c), if r.is_empty() { String::new() } else { format!(" \u{2014} {r}") }) };
                if !c.is_empty() {
                    facts.push(format!("The bidding system's own call for {} (the computer's recommendation): {c}{}", seat_to_char(seat), if r.is_empty() { String::new() } else { format!(" -- {r}") }));
                }
                (legal, c, header, facts)
            } else {
                let hand: Vec<Card> = board.hands[seat as usize].as_ref().map(|h| h.cards.clone()).unwrap_or_default();
                let trick: Vec<Card> = board.current_trick.as_ref().map(|t| t.cards.clone()).unwrap_or_default();
                let legal: Vec<String> = aa::legal_cards(&hand, &trick).iter().map(|c| c.to_str()).collect();
                let open: Vec<Seat> = match board.contract {
                    Some(c) if g.dummy_exposed => {
                        let dummy = seat_partner(c.declarer);
                        if seat == dummy { vec![dummy, c.declarer] } else { vec![dummy] }
                    }
                    _ => vec![],
                };
                let (card, rep) = match card_hint_report(&env, &settings, &board, seat) {
                    Some((c, why, rep)) => ((c, why), rep),
                    None => ((Card::new(0, 0), String::new()), None),
                };
                let has = !legal.is_empty() && legal.contains(&card.0.to_str());
                let mut facts = vec![format!("Legal cards now (follow suit if able): {}", legal.join(", "))];
                facts.extend(play_facts(&g, seat, rep.as_ref(), &open));
                let (c, why) = if has { (card.0.to_str(), card.1) } else { (String::new(), String::new()) };
                let header = if c.is_empty() { "The computer has no card to recommend here.".to_string() } else { format!("The computer recommends: play {} \u{2014} {why}", aa::card_symbol(card.0)) };
                (legal, c, header, facts)
            };
            let state_text = aa::bdl_snapshot(
                &board,
                Some(&g.original),
                &aa::SnapOpts {
                    viewer: Some(seat),
                    phase: Some(phase.into()),
                    dummy_visible: play && g.dummy_exposed,
                    deal_id: g.deal_id(),
                    current_seat: Some(seat),
                    include_footer: false,
                    ..Default::default()
                },
            );
            let sc = seat_to_char(seat);
            let what = if play { format!("play {}", if choice.is_empty() { "(none)".to_string() } else { aa::card_symbol(Card::from_str(&choice).unwrap_or(Card::new(0, 0))) }) } else { format!("bid {}", if choice.is_empty() { "(none)".to_string() } else { bid_symbol_of(&choice) }) };
            let mut q: Vec<String> = vec![format!("FACTS FOR {sc} (everything below is known to {sc} at the table; the engine computed the numbers):")];
            q.extend(facts);
            q.push(String::new());
            q.push(format!(
                "TASK: Write a short strategy plan for {sc}'s side as a decision flow. The engine has already chosen the first move: {what}. Do NOT change it and do not invent facts: you only ORDER and EXPLAIN. \
                 Step 1 is to {what}. The later steps say what to do next depending on what happens (who wins the trick, which card or call appears). \
                 Each step has: do (the action, at most 110 characters), why (at most 170 characters, only from the facts above), and next: at most 3 branches, each {{when: what happened, at most 80 characters; go: the number of a LATER step, or 0 if the plan ends there}}. \
                 Number the steps 1, 2, 3 ... (2 to {MAX_STEPS} steps). A branch may only go to a later step, and every step after step 1 must be reached by some branch. \
                 Give a goal (what the side is trying to achieve) and a takeaway (one lesson). Name only cards you can see or the unseen cards listed; never tell the player to play a card already played. Use plain international English."
            ));
            let question = q.join("\n");
            let (ns_name, ew_name) = settings.side_names();
            let (ns, ew) = (get_system(&env.sys_dir, &ns_name), get_system(&env.sys_dir, &ew_name));
            let prompt = aa::hint_prompt(phase, seat, &state_text, &question, Some(&ns), Some(&ew), &signalling_text(&settings));
            let schema = plan_schema(&legal);
            let gone = played_cards(&board);
            let (choice2, header2, header3) = (choice.clone(), header.clone(), header.clone());
            let none = legal.is_empty() || choice.is_empty();
            Prepared {
                prompt,
                schema,
                system: aa::SYSTEM_PROMPT.into(),
                check: Box::new(move |a| if none { vec!["there is no engine recommendation to plan from".into()] } else { check_plan(a, &choice2, &gone, play) }),
                render: Box::new(move |a| payload(&header2, a)),
                fallback: Some(Box::new(move |reply, errs| fallback_text(&header3, reply, errs))),
                books: None,
            }
        }),
    }
}

fn bid_symbol_of(s: &str) -> String {
    match biq_core::bidder::reason_text::bid_from_str(s) {
        Ok(b) => aa::bid_symbol(&b),
        Err(_) => s.to_string(),
    }
}

pub fn rank_text(c: Card) -> String {
    rank_plain(c.rank)
}

