// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::forms::{blank, line, radio, switch, title, wrap, Act, Layout};
use iq_common::palette::MenuNode;
use crate::{Ctl, State};
use biq_core::bidding_systems::{get_system, list_systems, BiddingSystem};
use biq_core::game::{Env, Game};
use biq_core::models::*;
use std::collections::VecDeque;

pub const C_VARIATIONS: usize = 110;
pub const C_DECK: usize = 111;
pub const C_HANDLOG: usize = 112;
pub const C_SYSTEMS: usize = 113;
pub const C_INFER: usize = 114;

#[derive(Clone, Debug)]
pub struct LogEntry {
    pub board: i64,
    pub deal_id: String,
    pub title: String,
    pub text: String,
}

#[derive(Default)]
pub struct Store {
    pub infer_on: bool,
    pub log: Vec<LogEntry>,
    pub queue: VecDeque<BoardState>,
    pub deck_total: usize,
    pub deck_done: usize,
    pub deck_label: String,
    pub hint: Option<String>,
}

impl Store {
    pub fn remember(&mut self, e: LogEntry) {
        self.log.retain(|x| !(x.board == e.board && x.deal_id == e.deal_id));
        self.log.push(e);
    }
}

pub fn variations() -> Vec<(String, String)> {
    let mut v = vec![];
    let seats = ["N", "E", "S", "W"];
    let names = ["North", "East", "South", "West"];
    for a in 0..4 {
        for b in a + 1..4 {
            v.push((format!("swap {}{}", seats[a], seats[b]), format!("Swap the {} and {} hands", names[a], names[b])));
        }
    }
    let suits = ["S", "H", "D", "C"];
    let sn = ["spades", "hearts", "diamonds", "clubs"];
    for a in 0..4 {
        for b in a + 1..4 {
            v.push((format!("suits {}{}", suits[a], suits[b]), format!("Exchange {} and {} in every hand", sn[a], sn[b])));
        }
    }
    for k in 1..4 {
        v.push((format!("rotate {}", 90 * k), format!("Turn the table {} degrees clockwise (each hand moves {} seat{} on)", 90 * k, k, if k == 1 { "" } else { "s" })));
    }
    v
}

pub fn apply_variation(hands: &[Vec<Card>; 4], key: &str) -> Result<[Vec<Card>; 4], String> {
    let (kind, arg) = key.split_once(' ').ok_or_else(|| format!("Unknown variation: {key}"))?;
    let seat = |c: char| "NESW".find(c);
    let suit = |c: char| "SHDC".find(c);
    let mut out = hands.clone();
    let two = |arg: &str, f: &dyn Fn(char) -> Option<usize>| -> Result<(usize, usize), String> {
        let mut it = arg.chars();
        match (it.next().and_then(f), it.next().and_then(f), it.next()) {
            (Some(a), Some(b), None) if a != b => Ok((a, b)),
            _ => Err(format!("Unknown variation: {key}")),
        }
    };
    match kind {
        "swap" => {
            let (a, b) = two(arg, &seat)?;
            out.swap(a, b);
        }
        "suits" => {
            let (a, b) = two(arg, &suit)?;
            for h in out.iter_mut() {
                for c in h.iter_mut() {
                    if c.suit as usize == a {
                        c.suit = b as Suit;
                    } else if c.suit as usize == b {
                        c.suit = a as Suit;
                    }
                }
            }
        }
        "rotate" => {
            let k = match arg {
                "90" => 1,
                "180" => 2,
                "270" => 3,
                _ => return Err(format!("Unknown variation: {key}")),
            };
            for s in 0..4 {
                out[(s + k) % 4] = hands[s].clone();
            }
        }
        _ => return Err(format!("Unknown variation: {key}")),
    }
    Ok(out)
}

include!("u10_flags.rs");

pub fn display_name(name: &str) -> String {
    biq_core::bidding_systems::display_name(name)
}

pub fn full_name(env: &Env, name: &str) -> String {
    if name == "Precision90M" {
        return "Precision - Modern Precision".into();
    }
    let desc = get_system(&env.sys_dir, name).description;
    if desc.is_empty() {
        name.into()
    } else {
        format!("{name} \u{2014} {desc}")
    }
}

pub fn system_summary(s: &BiddingSystem) -> String {
    let first = if s.description.is_empty() { s.name.as_str() } else { s.description.as_str() };
    let lines = [
        first.to_string(),
        String::new(),
        format!("\u{2022} 1NT: {}-{} HCP", s.one_nt_min_hcp, s.one_nt_max_hcp),
        format!("\u{2022} 2NT: {}-{} HCP", s.two_nt_min_hcp, s.two_nt_max_hcp),
        format!("\u{2022} Strong opening: {} ({}+ HCP)", s.strong_open_call, s.strong_open_min_hcp),
        format!("\u{2022} Majors: {}+ card opening", s.one_major_card_min),
        format!("\u{2022} 2-over-1: {}+ HCP", s.two_over_one_min_hcp),
        format!("\u{2022} RKC: {}", s.rkc_variant),
        format!("\u{2022} Conventions enabled: {}", s.conventions.len()),
    ];
    lines.join("\n")
}

pub fn convention_labels(s: &BiddingSystem) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for flag in &s.conventions {
        if let Some((_, label)) = FLAG_LABELS.iter().find(|(k, _)| k == flag) {
            if !out.iter().any(|x| x == label) {
                out.push(label.to_string());
            }
        }
    }
    out.sort();
    out
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub key: String,
    pub name: String,
    pub short: String,
    pub description: String,
    pub conventions: Vec<String>,
}

pub fn catalog(env: &Env) -> Vec<Entry> {
    list_systems()
        .into_iter()
        .map(|k| {
            let s = get_system(&env.sys_dir, &k);
            Entry { name: full_name(env, &k), short: display_name(&k), description: system_summary(&s), conventions: convention_labels(&s), key: k }
        })
        .collect()
}

#[derive(Clone, Debug)]
pub enum Page {
    Variations { sel: usize },
    Systems { sel: usize, ns: usize, ew: usize, same: bool },
    HandLog { sel: usize },
    Deck(crate::lessondeck::DeckPage),
}

pub fn pick_row(t: &str, on: bool, k: usize, i: usize) -> (crate::PrefRow, Act) {
    radio(t, on, Act::U10(k, i))
}

pub fn layout(p: &Page, s: &State) -> Layout {
    let mut rows: Vec<(crate::PrefRow, Act)> = vec![];
    match p {
        Page::Variations { sel } => {
            let v = variations();
            let mut group = "";
            for (i, (key, label)) in v.iter().enumerate() {
                let g = key.split(' ').next().unwrap_or("");
                if g != group {
                    group = g;
                    rows.push(title(match g {
                        "swap" => "Swap two hands",
                        "suits" => "Exchange two suits",
                        _ => "Rotate the table",
                    }));
                }
                rows.push(pick_row(label, *sel == i, 0, i));
            }
            Layout {
                title: "Variations".into(),
                intro: "Replay this deal with the cards moved: the dealer, the vulnerability and the board number stay, the auction starts again. Play it and compare with the original.".into(),
                btn0: "Cancel".into(),
                btn1: "".into(),
                btn2: "OK".into(),
                rows,
            }
        }
        Page::Systems { sel, ns, ew, same } => {
            let cat = s.env.as_ref().ok().map(catalog).unwrap_or_default();
            rows.push(title("Select Bidding System"));
            for (i, e) in cat.iter().enumerate() {
                let shown: String = if e.name.chars().count() > 80 { e.name.chars().take(79).collect::<String>() + "\u{2026}" } else { e.name.clone() };
                rows.push(pick_row(&shown, *sel == i, 1, i));
            }
            if let Some(e) = cat.get(*sel) {
                rows.push(title("System Description"));
                for l in e.description.split('\n') {
                    if l.is_empty() {
                        rows.push(line(""));
                    }
                    for w in wrap(l, 88) {
                        if !w.is_empty() {
                            rows.push(line(&w));
                        }
                    }
                }
                rows.push(title("Included Conventions"));
                if e.conventions.is_empty() {
                    rows.push(line("(none listed)"));
                }
                for c in &e.conventions {
                    rows.push(line(&format!("\u{2022} {c}")));
                }
            }
            rows.push(title("N/S vs E/W: configure different systems for each pair"));
            let names: Vec<String> = cat.iter().map(|e| e.short.clone()).collect();
            rows.push((crate::PrefRow { kind: 2, label: "North-South system".into(), options: opts(names.clone()), index: *ns as i32, ..blank() }, Act::U10(2, 0)));
            rows.push((crate::PrefRow { kind: 2, label: "East-West system".into(), options: opts(names), index: *ew as i32, enabled: !*same, ..blank() }, Act::U10(2, 1)));
            rows.push(switch("Use same system for both pairs", *same, Act::U10(3, 0)));
            Layout {
                title: "Bidding Systems \u{2014} Native".into(),
                intro: "Browse a system's description and conventions; the N/S and E/W choices below are what Apply and OK set (the computer bids them from its next call).".into(),
                btn0: "Cancel".into(),
                btn1: "Apply".into(),
                btn2: "OK".into(),
                rows,
            }
        }
        Page::HandLog { sel } => {
            let log = &s.fm.u.log;
            let n = log.len();
            for (r, e) in log.iter().rev().enumerate() {
                rows.push(pick_row(&format!("Board {}  (deal {})", e.board, e.deal_id), *sel == r, 4, r));
            }
            if let Some(e) = log.get(n.wrapping_sub(1).wrapping_sub(*sel)) {
                rows.push(title(&format!("Hand Log \u{2014} Board {} (cached)", e.board)));
                for l in e.text.split('\n') {
                    if l.is_empty() {
                        rows.push(line(""));
                    }
                    for w in wrap(l, 88) {
                        rows.push(line(&w));
                    }
                }
            }
            Layout {
                title: "Hand Log (AI Analysis)".into(),
                intro: "The analyses of this session, newest first. Reopening one asks the language model nothing new.".into(),
                btn0: "".into(),
                btn1: "".into(),
                btn2: "Close".into(),
                rows,
            }
        }
        Page::Deck(d) => crate::lessondeck::layout(d, s),
    }
}

fn opts(v: Vec<String>) -> slint::ModelRc<slint::SharedString> {
    slint::ModelRc::new(slint::VecModel::from(v.into_iter().map(slint::SharedString::from).collect::<Vec<_>>()))
}

impl Ctl {
    pub fn run_u10(&self, id: usize) {
        match id {
            C_VARIATIONS => {
                let msg = {
                    let s = self.shared.lock().unwrap();
                    if s.net.is_some() {
                        Some("Variations are not offered at a table with other people.")
                    } else if s.game.is_none() {
                        Some("Start a deal first.")
                    } else {
                        None
                    }
                };
                match msg {
                    Some(m) => self.open_overlay("No deal", m),
                    None => self.u10_open(Page::Variations { sel: 0 }),
                }
            }
            C_SYSTEMS => {
                let page = {
                    let s = self.shared.lock().unwrap();
                    let Ok(env) = s.env.as_ref() else { return };
                    let cat = catalog(env);
                    let (ns, ew) = s.settings.side_names();
                    let idx = |n: &str| cat.iter().position(|e| e.key == n).unwrap_or(0);
                    let (a, b) = (idx(&ns), idx(&ew));
                    Page::Systems { sel: a, ns: a, ew: b, same: a == b }
                };
                self.u10_open(page);
            }
            C_HANDLOG => self.open_hand_log(),
            C_DECK => self.open_deck(),
            C_INFER => {
                {
                    let mut s = self.shared.lock().unwrap();
                    s.fm.u.infer_on = !s.fm.u.infer_on;
                }
                self.show();
            }
            _ => {}
        }
    }

    pub fn u10_open(&self, p: Page) {
        {
            let mut s = self.shared.lock().unwrap();
            s.fm.note.clear();
            s.fm.active = Some(crate::forms::Form::U10(p));
        }
        self.show();
    }

    fn open_hand_log(&self) {
        let (empty, finished, ai_ready) = {
            let s = self.shared.lock().unwrap();
            (s.fm.u.log.is_empty(), s.game.as_ref().map(|g| g.phase == biq_core::game::Phase::Done && g.contract.is_some()).unwrap_or(false), s.settings.ai_analysis && s.ai.is_some() && s.ai_run.is_none())
        };
        if !empty {
            self.u10_open(Page::HandLog { sel: 0 });
        } else if finished && ai_ready {
            self.ai_analysis();
        } else {
            self.shared.lock().unwrap().note.status = "No hand analysis yet \u{2014} finish a hand first.".into();
            self.show();
        }
    }

    pub fn u10_click(&self, k: usize, i: usize) {
        {
            let mut s = self.shared.lock().unwrap();
            let cat_len = s.env.as_ref().ok().map(|e| catalog(e).len()).unwrap_or(0);
            let Some(crate::forms::Form::U10(p)) = s.fm.active.as_mut() else { return };
            match (p, k) {
                (Page::Variations { sel }, 0) => *sel = i,
                (Page::Systems { sel, ns, ew, same }, 1) => {
                    *sel = i;
                    *ns = i;
                    if *same {
                        *ew = i;
                    }
                }
                (Page::Systems { ns, ew, same, .. }, 3) => {
                    *same = !*same;
                    if *same {
                        *ew = *ns;
                    }
                }
                (Page::HandLog { sel }, 4) => *sel = i,
                (Page::Deck(d), _) => d.click(k, i),
                _ => {}
            }
            let _ = cat_len;
        }
        self.show();
    }

    pub fn u10_pick(&self, i: usize, v: usize) {
        {
            let mut s = self.shared.lock().unwrap();
            if let Some(crate::forms::Form::U10(Page::Systems { sel, ns, ew, same })) = s.fm.active.as_mut() {
                match i {
                    0 => {
                        *ns = v;
                        *sel = v;
                        if *same {
                            *ew = v;
                        }
                    }
                    _ => *ew = v,
                }
            }
        }
        self.show();
    }

    pub fn u10_btn(&self, b: i32) {
        let page = {
            let s = self.shared.lock().unwrap();
            match &s.fm.active {
                Some(crate::forms::Form::U10(p)) => p.clone(),
                _ => return,
            }
        };
        match (&page, b) {
            (Page::Variations { sel }, 2) => self.variation_ok(*sel),
            (Page::Systems { ns, ew, .. }, 1) => {
                self.systems_apply(*ns, *ew);
            }
            (Page::Systems { ns, ew, .. }, 2) => {
                self.systems_apply(*ns, *ew);
                self.fm_close();
            }
            (Page::Deck(d), 2) => self.deck_ok(d.clone()),
            (_, 0) | (Page::HandLog { .. }, _) => self.fm_close(),
            _ => {}
        }
    }

    fn systems_apply(&self, ns: usize, ew: usize) {
        let names: Vec<String> = {
            let s = self.shared.lock().unwrap();
            s.env.as_ref().ok().map(|e| catalog(e).into_iter().map(|x| x.key).collect()).unwrap_or_default()
        };
        let (Some(a), Some(b)) = (names.get(ns).cloned(), names.get(ew).cloned()) else { return };
        self.set_system(0, &a);
        self.set_system(1, &b);
        let msg = if a == b { format!("Bidding system set to: {}", display_name(&a)) } else { format!("N/S system: {}   E/W system: {}", display_name(&a), display_name(&b)) };
        let mut s = self.shared.lock().unwrap();
        s.note.hint = msg.clone();
        s.fm.note = msg;
    }

    fn variation_ok(&self, sel: usize) {
        let key = match variations().get(sel) {
            Some(v) => v.0.clone(),
            None => return,
        };
        let err = {
            let mut s = self.shared.lock().unwrap();
            let Some(g) = s.game.clone() else { return };
            match apply_variation(&g.original, &key) {
                Err(e) => Some(e),
                Ok(hands) => {
                    let mut board = BoardState { board_number: g.board.board_number, dealer: g.board.dealer, vulnerability: g.board.vulnerability, ..Default::default() };
                    for seat in 0..4 {
                        board.hands[seat] = Some(Hand { cards: hands[seat].clone() });
                    }
                    let mut ng = Game::from_board(board);
                    ng.seat_person(s.human, s.partner_human);
                    s.fm.active = None;
                    if !s.rooms.running {
                        s.rooms.epoch += 1;
                    }
                    s.reset_board();
                    if let Ok(env) = s.env.clone() {
                        s.settings.apply_process();
                        s.settings.begin_auction(&env);
                    }
                    s.game = Some(ng);
                    s.note.hint = format!("Variation applied ({key}) \u{2014} replay this hand and compare to the original");
                    None
                }
            }
        };
        match err {
            Some(e) => self.open_overlay("Variation failed", &e),
            None => {
                self.show();
                if let Some(w) = self.win.upgrade() {
                    w.invoke_focus_host();
                }
                self.drive();
            }
        }
    }
}

pub fn menu_items(s: &State) -> (Vec<MenuNode>, Vec<MenuNode>, Vec<MenuNode>) {
    let item = |id: usize, text: &str, enabled: bool| {
        let mut n = MenuNode::item(id, text, "");
        n.enabled = enabled;
        n
    };
    let own = s.env.is_ok() && s.net.is_none();
    let deal = vec![item(C_VARIATIONS, "Variations (swap hands, exchange suits, turn the table) ...", own && s.game.is_some()), item(C_DECK, "Lesson deck (a run of deals on one situation) ...", own)];
    let bidding = vec![item(C_SYSTEMS, "Bidding Systems (browse, choose N/S and E/W) ...", s.env.is_ok())];
    let mut inf = item(C_INFER, "Show auction inferences (teaching)", true);
    inf.checked = Some(s.fm.u.infer_on);
    let play = vec![MenuNode::sep(), item(C_HANDLOG, "Hand Log (earlier analyses of this session) ...", true), inf];
    (deal, bidding, play)
}
