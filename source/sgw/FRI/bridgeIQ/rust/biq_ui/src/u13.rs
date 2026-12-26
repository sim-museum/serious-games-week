// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::view::SEAT_NAMES;
use crate::forms::{blank, button, line, mono, switch, title, Act, Layout};
use crate::{paths, Ctl, PrefRow, State};
use biq_core::bid_descriptions::describe_bid;
use biq_core::game::{Env, Game, Phase};
use biq_core::models::*;
use iq_common::palette::MenuNode;
use std::time::Duration;

pub const C_FIRST: usize = 140;
pub const C_MULTIPLAY: usize = 140;
pub const C_SIGNAL: usize = 141;
pub const C_BIDLIST: usize = 142;
pub const C_MULTI_STOP: usize = 143;
pub const C_LIN: usize = 144;
pub const C_FLOW: usize = 145;
pub const C_SIM: usize = 146;
pub const C_MINI: usize = 147;
pub const C_LAST: usize = 159;

#[derive(Clone, Debug)]
pub struct Multi {
    pub total: usize,
    pub done: usize,
    pub pause: bool,
    pub analysis: bool,
    pub log: bool,
    pub results: Vec<String>,
    pub last_deal: String,
}

#[derive(Default)]
pub struct Store {
    pub mp: Option<Multi>,
    pub mini: crate::u13_mini::MiniCfg,
    pub mini_loaded: bool,
    pub mini_hold: bool,
    pub mini_decl: Option<Seat>,
}

impl Store {
    pub fn mini_load(&mut self) {
        if !self.mini_loaded {
            self.mini_loaded = true;
            self.mini = crate::u13_mini::load_cfg();
        }
    }
}

#[derive(Clone, Debug)]
pub enum Page {
    Multi { n: String, pause: bool, analysis: bool, log: bool },
    BidList { rows: Vec<BidRow>, sel: usize, seat: Seat },
    Mini(crate::u13_mini::MiniPage),
    Sim { checks: [bool; 16], legal: [bool; 16], n: String, running: Option<(usize, usize)>, results: Vec<crate::u13_sim::SimResult>, cancel: std::sync::Arc<std::sync::atomic::AtomicBool>, seat: Seat, info: Vec<String> },
}

#[derive(Clone, Debug)]
pub struct BidRow {
    pub bid: Bid,
    pub name: String,
    pub points: String,
    pub length: String,
    pub alert: bool,
    pub help: String,
}

pub const MAX_BOARDS: usize = 100;

fn wide(label: &str, text: &str, a: Act) -> (PrefRow, Act) {
    (PrefRow { kind: 9, label: label.into(), text: text.into(), ..blank() }, a)
}

pub fn bid_row_text(r: &BidRow) -> String {
    let mut parts = vec![r.name.clone()];
    let pl = format!("{} {}", r.points, r.length);
    if !pl.trim().is_empty() {
        parts.push(pl.trim().to_string());
    }
    if r.alert {
        parts.push("! alert".into());
    }
    if !r.help.is_empty() {
        parts.push(r.help.replace('\n', " "));
    }
    parts.join("  |  ")
}

pub fn layout(p: &Page, s: &State) -> Layout {
    let _ = s;
    let mut rows: Vec<(PrefRow, Act)> = vec![];
    match p {
        Page::Multi { n, pause, analysis, log } => {
            rows.push(line("Let the computer play all four hands, board after board."));
            rows.push(line("Useful for watching how the computer bids and plays, for testing bidding systems and for making sample hands."));
            rows.push(wide("Number of deals to play (1-100)", n, Act::U13(0, 0)));
            rows.push(switch("Pause between deals (press Next deal to go on)", *pause, Act::U13(1, 0)));
            rows.push(switch("Show the result screen after each deal", *analysis, Act::U13(2, 0)));
            rows.push(switch("Log results to a file in ~/sgw/Bridge/Multiplay", *log, Act::U13(3, 0)));
            Layout { title: "Computer Multiplay".into(), intro: "Every seat is played by the computer (Autoplay) for as many boards as you choose.".into(), btn0: "Cancel".into(), btn1: "".into(), btn2: "Start".into(), rows }
        }
        Page::Sim { checks, legal, n, running, results, seat, info, .. } => {
            rows.push(title("Current Position"));
            for l in info {
                rows.push(line(l));
            }
            rows.push(title("Candidate bids to simulate (a call that is not legal now cannot be ticked)"));
            for (i, name) in crate::u13_sim::CANDIDATES.iter().enumerate() {
                let mut r = switch(name, checks[i] && legal[i], Act::U13(10, i));
                r.0.enabled = legal[i];
                rows.push(r);
            }
            rows.push(wide("Number of samples (10-1000)", n, Act::U13(6, 0)));
            rows.push(button("Run Simulation", true, running.is_none(), Act::U13(7, 0)));
            rows.push(button("Cancel the run", false, running.is_some(), Act::U13(8, 0)));
            if let Some((d, t)) = running {
                rows.push(line(&format!("Running: {d} of {t} deals solved ...")));
            }
            if !results.is_empty() {
                rows.push(title("Simulation Results"));
                for l in crate::u13_sim::table_lines(results) {
                    rows.push(mono(&l));
                }
                rows.push(line(&format!("{} deals; the other hands are random (the auction does not narrow them); IMPs are against the average of the calls ticked.", results[0].samples)));
            }
            Layout { title: "Bid Simulation".into(), intro: format!("Try each ticked call for {} on random deals that keep this hand: the double-dummy tricks of the contract the call ends in are scored.", SEAT_NAMES[*seat as usize]), btn0: "".into(), btn1: "".into(), btn2: "Close".into(), rows }
        }
        Page::Mini(m) => return crate::u13_mini::layout(m),
        Page::BidList { rows: list, sel, seat } => {
            rows.push(button("Select Bid", true, true, Act::U13(5, 0)));
            rows.push(line("Call  |  points and lengths  |  ! alert  |  meaning"));
            for (i, r) in list.iter().enumerate() {
                rows.push((PrefRow { kind: 4, label: bid_row_text(r).into(), on: *sel == i, ..blank() }, Act::U13(4, i)));
            }
            Layout { title: format!("Possible bids for {}", SEAT_NAMES[*seat as usize]), intro: "Every call that is legal now, with its meaning in the bidder's own system. Select Bid makes the chosen call when it is your turn.".into(), btn0: "".into(), btn1: "".into(), btn2: "Close".into(), rows }
        }
    }
}

pub fn menu_items(s: &State) -> (Vec<MenuNode>, Vec<MenuNode>, Vec<MenuNode>) {
    let item = |id: usize, text: &str, key: &str, enabled: bool| {
        let mut n = MenuNode::item(id, text, key);
        n.enabled = enabled;
        n
    };
    let own = s.env.is_ok() && s.net.is_none();
    let defending = s.game.as_ref().map(|g| g.contract.is_some() && (!g.board.tricks.is_empty() || g.board.current_trick.as_ref().map(|t| !t.cards.is_empty()).unwrap_or(false))).unwrap_or(false);
    let bidding = s.game.as_ref().map(|g| g.phase == Phase::Bidding).unwrap_or(false);
    let mut play = vec![MenuNode::sep()];
    if s.fm.u13.mp.is_some() {
        play.push(item(C_MULTI_STOP, "Stop Computer Multiplay", "", true));
    } else {
        play.push(item(C_MULTIPLAY, "Computer Multiplay ...", "", own));
    }
    play.push(item(C_SIGNAL, "Explain last signal", "Ctrl+Shift+S", defending));
    play.push(item(C_MINI, "MiniBridge mode ...", "", own));
    let (u14_play, u14_bid) = crate::u14::menu_items(s);
    play.extend(u14_play);
    let mut bid = vec![item(C_BIDLIST, "Possible bids (list) ...", "", bidding), item(C_FLOW, "Show bidding flowchart ...", "Ctrl+Shift+I", s.game.is_some() && s.env.is_ok()), item(C_SIM, "Bid Simulation ...", "", bidding)];
    bid.extend(u14_bid);
    let file = vec![item(C_LIN, "Load closed-room database (LIN) ...", "", own)];
    (play, bid, file)
}

pub struct SignalCtx {
    pub card: Card,
    pub defender: Seat,
    pub trick_index: usize,
    pub position: usize,
    pub led_by_partner: bool,
    pub led_suit: Option<Suit>,
    pub trump: Option<Suit>,
    pub prior: Vec<Card>,
    pub is_discard: bool,
    pub udca: bool,
    pub count_udca: bool,
}

fn card_name(c: Card) -> String {
    let s = ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"][c.suit as usize % 4];
    format!("{s}{}", rank_to_char(c.rank))
}

fn suit_sym(s: Suit) -> &'static str {
    ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}", "NT"][s as usize % 5]
}

fn size(r: Rank) -> i32 {
    if r <= 4 {
        0
    } else if r <= 6 {
        1
    } else if r <= 8 {
        2
    } else {
        3
    }
}

pub fn explain(c: &SignalCtx) -> Option<String> {
    let conv = if c.udca { "upside-down (UDCA)" } else { "standard" };
    let conv_c = if c.count_udca { "upside-down (UDCA)" } else { "standard" };
    if c.position == 0 {
        return Some(format!("{} is a lead, not a signal.", card_name(c.card)));
    }
    if Some(c.card.suit) == c.trump && c.led_suit != c.trump {
        return None;
    }
    let sz = size(c.card.rank);
    if sz == 0 {
        return None;
    }
    let (hi_word, lo_word) = if c.udca { ("discourages", "encourages") } else { ("encourages", "discourages") };
    if c.is_discard {
        let s = suit_sym(c.card.suit);
        return Some(match sz {
            1 => format!("{} is a discard. Under {conv} signals a high card {hi_word} {s}: partner is told {} lead {s}.", card_name(c.card), if c.udca { "not to" } else { "to" }),
            3 => format!("{} is a discard. Under {conv} signals a low card {lo_word} {s}: partner is told {} lead {s}.", card_name(c.card), if c.udca { "to" } else { "not to" }),
            _ => format!("{} is a discard from the middle of the range: no clear message under {conv} signals.", card_name(c.card)),
        });
    }
    let s = suit_sym(c.card.suit);
    if c.led_by_partner {
        return Some(match sz {
            1 => format!("{} follows partner's lead of {s}. Under {conv} signals a high card {hi_word}: partner is told to {} the suit.", card_name(c.card), if c.udca { "stop leading" } else { "continue" }),
            3 => format!("{} follows partner's lead of {s}. Under {conv} signals a low card {lo_word}: partner is told to {} the suit.", card_name(c.card), if c.udca { "continue" } else { "stop leading" }),
            _ => format!("{} follows partner's lead of {s}: a middle card, no clear attitude under {conv} signals.", card_name(c.card)),
        });
    }
    match c.prior.last() {
        None => Some(match sz {
            1 => format!("{} in {s} (led by the other side): under {conv_c} signals a high card first shows an {} number of cards.", card_name(c.card), if c.count_udca { "odd" } else { "even" }),
            3 => format!("{} in {s} (led by the other side): under {conv_c} signals a low card first shows an {} number of cards.", card_name(c.card), if c.count_udca { "even" } else { "odd" }),
            _ => format!("{} in {s}: a middle card, no clear count under {conv} signals.", card_name(c.card)),
        }),
        Some(p) => {
            let (now, before) = (c.card.rank, p.rank);
            if now == before {
                return None;
            }
            let high_low = now > before;
            Some(format!(
                "{} after {} in {s}: a {} under {conv_c} signals shows an {} number of cards.",
                card_name(c.card),
                card_name(*p),
                if high_low { "high-low" } else { "low-high" },
                if high_low != c.count_udca { "even" } else { "odd" }
            ))
        }
    }
}

pub fn last_defensive(g: &Game, udca: bool) -> Result<(SignalCtx, usize), String> {
    let Some(contract) = g.contract else { return Err("Play has to be under way for a signal to interpret.".into()) };
    let b = &g.board;
    if b.tricks.is_empty() && b.current_trick.as_ref().map(|t| t.cards.is_empty()).unwrap_or(true) {
        return Err("Play has to be under way for a signal to interpret.".into());
    }
    let decl_ns = seat_is_ns(contract.declarer);
    let mut tricks: Vec<(usize, &Trick)> = vec![];
    if let Some(t) = &b.current_trick {
        if !t.cards.is_empty() {
            tricks.push((b.tricks.len(), t));
        }
    }
    for (i, t) in b.tricks.iter().enumerate().rev() {
        tricks.push((i, t));
    }
    for (ti, t) in tricks {
        let mut found = None;
        let mut seat = t.leader;
        for (pos, c) in t.cards.iter().enumerate() {
            if seat_is_ns(seat) != decl_ns {
                found = Some((seat, pos, *c));
            }
            seat = seat_next(seat);
        }
        let Some((defender, position, card)) = found else { continue };
        let led_suit = t.cards.first().map(|c| c.suit);
        let trump = if contract.suit == NOTRUMP { None } else { Some(contract.suit) };
        let mut prior = vec![];
        let all: Vec<&Trick> = b.tricks.iter().chain(b.current_trick.iter()).collect();
        for (k, pt) in all.iter().enumerate() {
            if k >= ti {
                break;
            }
            let mut s2 = pt.leader;
            for c in &pt.cards {
                if s2 == defender && c.suit == card.suit {
                    prior.push(*c);
                }
                s2 = seat_next(s2);
            }
        }
        let is_discard = led_suit.map(|l| card.suit != l && Some(card.suit) != trump).unwrap_or(false);
        let (att_udca, cnt_udca) = if biq_core::play::signals::sides_set() { (biq_core::play::signals::att_upside(defender), biq_core::play::signals::count_upside(defender)) } else { (udca, udca) };
        return Ok((
            SignalCtx { card, defender, trick_index: ti, position, led_by_partner: t.leader == seat_partner(defender), led_suit, trump, prior, is_discard, udca: att_udca, count_udca: cnt_udca },
            ti,
        ));
    }
    Err("No defensive card has been played yet.".into())
}

pub fn signal_text(g: &Game, udca: bool) -> Result<(String, String), (String, String)> {
    match last_defensive(g, udca) {
        Err(e) => Err(("No defensive card yet".into(), e)),
        Ok((c, _)) => {
            let t = explain(&c).unwrap_or_else(|| "No clean signal applies to this card (forced play, an honour, a ruff or a later card).".into());
            Ok((format!("Signal \u{2014} {}", seat_to_char(c.defender)), format!("Trick {}, position {}: {} played\n\n  {}", c.trick_index + 1, c.position + 1, card_name(c.card), t)))
        }
    }
}

pub fn bid_rows(g: &Game, env: &Env, settings: &biq_core::game::Settings) -> Vec<BidRow> {
    let seat = g.to_act;
    let sys = crate::view::system_of(env, settings, seat);
    g.legal_calls()
        .into_iter()
        .map(|b| {
            let d = describe_bid(&b, &g.board.auction, seat, g.board.dealer, &sys);
            BidRow { name: crate::view::call_text(&b).0, bid: b, points: d.points, length: d.length, alert: d.artificial, help: d.help }
        })
        .collect()
}

impl Ctl {
    fn u13_no_deal(&self) -> bool {
        let none = self.shared.lock().unwrap().game.is_none();
        if none {
            self.shared.lock().unwrap().note.status = "Deal a hand first.".into();
            self.show();
        }
        none
    }

    pub(crate) fn u13_overlay(&self, title: &str, text: &str, mono: bool) {
        if let Some(w) = self.win.upgrade() {
            w.set_overlay_title(title.into());
            w.set_overlay_text(biq_core::bidding_systems::display_text(&text).into());
            w.set_overlay_mono(mono);
            w.set_overlay_open(true);
        }
    }

    fn u13_open(&self, p: Page) {
        {
            let mut s = self.shared.lock().unwrap();
            s.fm.note.clear();
            s.fm.active = Some(crate::forms::Form::U13(p));
        }
        self.show();
    }

    pub fn u13_key(&self, t: &str, shift: bool) -> bool {
        let is = |l: &str, ctl: &str| t == l || t == ctl;
        if shift && is("s", "\u{13}") {
            self.run_u13(C_SIGNAL);
            true
        } else {
            self.u13_key_more(t, shift)
        }
    }

    pub fn run_u13(&self, id: usize) {
        match id {
            C_MULTIPLAY => self.u13_open(Page::Multi { n: "10".into(), pause: true, analysis: true, log: true }),
            C_MULTI_STOP => {
                self.shared.lock().unwrap().fm.u13.mp = None;
                self.shared.lock().unwrap().note.status = "Computer Multiplay stopped.".into();
                self.show();
            }
            C_SIGNAL => {
                if self.u13_no_deal() {
                    return;
                }
                let r = {
                    let s = self.shared.lock().unwrap();
                    signal_text(s.game.as_ref().unwrap(), s.settings.udca)
                };
                match r {
                    Ok((t, x)) => self.u13_overlay(&t, &x, false),
                    Err((t, x)) => self.u13_overlay(&t, &x, false),
                }
            }
            C_BIDLIST => {
                let r = {
                    let s = self.shared.lock().unwrap();
                    match (&s.game, &s.env) {
                        (Some(g), Ok(env)) if g.phase == Phase::Bidding => Some((bid_rows(g, env, &s.settings), g.to_act)),
                        _ => None,
                    }
                };
                match r {
                    Some((rows, seat)) => self.u13_open(Page::BidList { rows, sel: 0, seat }),
                    None => {
                        self.shared.lock().unwrap().note.status = "List is only available during bidding".into();
                        self.show();
                    }
                }
            }
            C_MINI => self.mini_open(),
            C_LIN => self.scores_browse(crate::scores::Purpose::Extra(crate::commands_extra::FB_LIN_DB)),
            _ => self.run_u13_more(id),
        }
    }

    pub fn u13_click(&self, k: usize, i: usize) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(crate::forms::Form::U13(p)) = s.fm.active.as_mut() else { return };
            match (p, k) {
                (Page::Multi { pause, .. }, 1) => *pause = !*pause,
                (Page::Multi { analysis, .. }, 2) => *analysis = !*analysis,
                (Page::Multi { log, .. }, 3) => *log = !*log,
                (Page::BidList { sel, .. }, 4) => *sel = i,
                (Page::Sim { checks, legal, .. }, 10) if legal.get(i).copied().unwrap_or(false) => checks[i] = !checks[i],
                _ => {}
            }
        }
        if k == 5 {
            self.bidlist_select();
            return;
        }
        if (20..=29).contains(&k) {
            self.mini_click(k, i);
            return;
        }
        self.u13_click_more(k, i);
        self.show();
    }

    pub fn u13_edited(&self, k: usize, text: &str) {
        if k == 22 {
            self.mini_edited(text);
            return;
        }
        let mut s = self.shared.lock().unwrap();
        let Some(crate::forms::Form::U13(p)) = s.fm.active.as_mut() else { return };
        match (p, k) {
            (Page::Multi { n, .. }, 0) => *n = text.to_string(),
            (Page::Sim { n, .. }, 6) => *n = text.to_string(),
            _ => {}
        }
    }

    pub fn u13_btn(&self, b: i32) {
        let page = {
            let s = self.shared.lock().unwrap();
            match &s.fm.active {
                Some(crate::forms::Form::U13(p)) => p.clone(),
                _ => return,
            }
        };
        match (&page, b) {
            (Page::Multi { .. }, 0) | (Page::BidList { .. }, 0 | 1) => self.fm_close(),
            (Page::Multi { n, pause, analysis, log }, 2) => match n.trim().parse::<usize>() {
                Ok(k) if (1..=MAX_BOARDS).contains(&k) => self.multiplay_start(k, *pause, *analysis, *log),
                _ => {
                    self.shared.lock().unwrap().fm.note = format!("The number of deals is a whole number from 1 to {MAX_BOARDS}.");
                    self.show();
                }
            },
            (Page::BidList { .. }, 2) => self.fm_close(),
            (Page::Mini(m), _) => self.mini_btn(m, b),
            (Page::Sim { cancel, .. }, _) => {
                cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                self.fm_close();
            }
            _ => self.u13_btn_more(&page, b),
        }
    }

    pub fn bidlist_select(&self) {
        let pick = {
            let s = self.shared.lock().unwrap();
            let Some(crate::forms::Form::U13(Page::BidList { rows, sel, .. })) = &s.fm.active else { return };
            let human = s.game.as_ref().map(|g| g.phase == Phase::Bidding && matches!(g.actor(), biq_core::game::Actor::Human(_))).unwrap_or(false);
            rows.get(*sel).map(|r| (r.bid.clone(), r.name.clone(), human))
        };
        let Some((bid, name, human)) = pick else { return };
        if human {
            self.shared.lock().unwrap().fm.active = None;
            self.human_call(bid);
            self.show();
        } else {
            self.shared.lock().unwrap().fm.note = format!("Selected {name}: it is not your turn to call.");
            self.show();
        }
    }

    fn multiplay_start(&self, n: usize, pause: bool, analysis: bool, log: bool) {
        {
            let mut s = self.shared.lock().unwrap();
            s.fm.u13.mp = Some(Multi { total: n, done: 0, pause, analysis, log, results: vec![], last_deal: String::new() });
            s.fm.active = None;
        }
        self.new_deal();
        self.shared.lock().unwrap().note.status = format!("Computer multiplay: {n} deals");
        self.show();
    }

    pub fn multiplay_board_end(&self) {
        enum Next {
            None,
            Again(u64),
            Wait(String),
            Finish(Multi),
        }
        let next = {
            let mut s = self.shared.lock().unwrap();
            let Some(mut mp) = s.fm.u13.mp.take() else { return };
            let Some(g) = s.game.as_ref() else {
                s.fm.u13.mp = Some(mp);
                return;
            };
            let id = biq_core::pavlicek::deal_id(&g.original);
            let key = format!("{id}/{}", s.epoch);
            if mp.last_deal == key {
                s.fm.u13.mp = Some(mp);
                return;
            }
            mp.last_deal = key;
            mp.done += 1;
            let (head, _) = crate::view::result_lines(g);
            let score = g.outcome.as_ref().map(|o| if o.contract.is_none() { 0 } else { o.ns_score - o.ew_score }).unwrap_or(0);
            mp.results.push(format!("Board {:>3}  deal {}  {}  N-S {:+}", g.board.board_number, id, head, score));
            if !mp.analysis {
                s.score_open = false;
            }
            if mp.done >= mp.total {
                Next::Finish(mp)
            } else if mp.pause {
                let st = format!("Computer multiplay: board {} of {} done. Press Next deal to go on.", mp.done, mp.total);
                s.fm.u13.mp = Some(mp);
                Next::Wait(st)
            } else {
                let ep = s.epoch;
                s.note.status = format!("Computer multiplay: board {} of {} done.", mp.done, mp.total);
                s.fm.u13.mp = Some(mp);
                Next::Again(ep)
            }
        };
        match next {
            Next::None => {}
            Next::Wait(st) => {
                self.shared.lock().unwrap().note.status = st;
            }
            Next::Again(ep) => {
                let me = self.clone();
                let ms: u64 = std::env::var("BIQ_MULTIPLAY_GAP_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(2500);
                slint::Timer::single_shot(Duration::from_millis(ms), move || {
                    let same = {
                        let s = me.shared.lock().unwrap();
                        s.epoch == ep && s.fm.u13.mp.is_some()
                    };
                    if same {
                        me.new_deal();
                    }
                });
            }
            Next::Finish(mp) => {
                let (text, path) = multiplay_summary(&mp);
                let note = match path {
                    Some(p) => format!("Computer multiplay finished: {} boards. Results in {}", mp.done, p.display()),
                    None => format!("Computer multiplay finished: {} boards.", mp.done),
                };
                self.shared.lock().unwrap().note.status = note;
                self.u13_overlay("Computer Multiplay", &text, true);
            }
        }
    }
}

pub fn multiplay_summary(mp: &Multi) -> (String, Option<std::path::PathBuf>) {
    let mut text = format!("Computer Multiplay: {} boards played\n\n", mp.done);
    for r in &mp.results {
        text.push_str(r);
        text.push('\n');
    }
    let ns: i64 = mp.results.iter().filter_map(|r| r.rsplit("N-S ").next().and_then(|v| v.trim().parse::<i64>().ok())).sum();
    text.push_str(&format!("\nTotal N-S {ns:+}\n"));
    let path = if mp.log {
        let dir = paths::player_dir().join("Multiplay");
        let _ = std::fs::create_dir_all(&dir);
        let mut n = 1;
        while dir.join(format!("multiplay-{n:03}.txt")).exists() {
            n += 1;
        }
        let p = dir.join(format!("multiplay-{n:03}.txt"));
        std::fs::write(&p, &text).ok().map(|_| p)
    } else {
        None
    };
    (text, path)
}

impl Ctl {
    fn u13_key_more(&self, t: &str, shift: bool) -> bool {
        if shift && (t == "i" || t == "\u{9}") {
            self.run_u13(C_FLOW);
            return true;
        }
        false
    }
    fn run_u13_more(&self, id: usize) {
        if (crate::u14::C_RULES..=crate::u14::C_ONE_NEXT).contains(&id) {
            self.run_u14(id);
        }
        if id == C_SIM {
            self.sim_open();
        }
        if id == C_FLOW {
            if self.u13_no_deal() {
                return;
            }
            self.flow_open();
        }
    }
    fn u13_click_more(&self, k: usize, _i: usize) {
        match k {
            7 => self.sim_run(),
            8 => {
                if let Some(crate::forms::Form::U13(Page::Sim { cancel, .. })) = self.shared.lock().unwrap().fm.active.as_ref() {
                    cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
            _ => {}
        }
    }

    fn sim_open(&self) {
        let r = {
            let s = self.shared.lock().unwrap();
            match (&s.game, &s.env) {
                (Some(g), Ok(_)) if g.phase == Phase::Bidding => {
                    let seat = g.to_act;
                    if s.fm.u14.one.map(|o| !o.sim).unwrap_or(false) {
                        Err("One Player mode: \"Use player for simulation\" is off (Deal > MiniBridge mode).".to_string())
                    } else if seat != s.human && !crate::view::all_hands() {
                        Err("The simulation is for your own call (it keeps your hand and deals the rest at random).".to_string())
                    } else {
                        let h = g.board.hand(seat).map(|h| h.cards.clone()).unwrap_or_default();
                        let hcp = biq_core::bidder_base::evaluate_hand(&Hand { cards: h.clone() }).hcp;
                        let mut by = vec![];
                        for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
                            let mut cs: Vec<&Card> = h.iter().filter(|c| c.suit == su).collect();
                            cs.sort_by_key(|c| c.rank);
                            by.push(format!("{} {}", ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"][su as usize], if cs.is_empty() { "-".to_string() } else { cs.iter().map(|c| rank_to_char(c.rank)).collect() }));
                        }
                        let info = vec![format!("Board: {}     Bidder: {}", g.board.board_number, seat_to_char(seat)), format!("Hand: {}", by.join("  ")), format!("HCP: {hcp}")];
                        let legal_calls = g.legal_calls();
                        let mut legal = [false; 16];
                        let mut checks = [false; 16];
                        for (i, name) in crate::u13_sim::CANDIDATES.iter().enumerate() {
                            legal[i] = legal_calls.iter().any(|b| b.is_pass == (i == 0) && (i == 0 || (b.level == crate::u13_sim::bid_of(name).level && b.suit == crate::u13_sim::bid_of(name).suit)));
                        }
                        checks[0] = legal[0];
                        Ok(Page::Sim { checks, legal, n: "100".into(), running: None, results: vec![], cancel: Default::default(), seat, info })
                    }
                }
                (Some(_), Ok(_)) => Err("Simulation is only available during bidding.".to_string()),
                _ => Err("Please start a new deal first.".to_string()),
            }
        };
        match r {
            Ok(p) => self.u13_open(p),
            Err(e) => {
                self.shared.lock().unwrap().note.status = e;
                self.show();
            }
        }
    }

    fn sim_run(&self) {
        let job = {
            let mut s = self.shared.lock().unwrap();
            let (auction, dealer, vul, hand) = match s.game.as_ref() {
                Some(g) => (g.board.auction.clone(), g.board.dealer, g.board.vul(), g.board.hand(g.to_act).map(|h| h.cards.clone()).unwrap_or_default()),
                None => return,
            };
            let Some(crate::forms::Form::U13(Page::Sim { checks, legal, n, running, results, cancel, seat, .. })) = s.fm.active.as_mut() else { return };
            let count = match n.trim().parse::<usize>() {
                Ok(k) if (10..=1000).contains(&k) => k,
                _ => {
                    s.fm.note = "The number of samples is a whole number from 10 to 1000.".into();
                    drop(s);
                    self.show();
                    return;
                }
            };
            let picked: Vec<usize> = (0..16).filter(|i| checks[*i] && legal[*i]).collect();
            if picked.is_empty() || running.is_some() {
                return;
            }
            results.clear();
            *running = Some((0, count));
            cancel.store(false, std::sync::atomic::Ordering::Relaxed);
            let seat = *seat;
            let cancel = cancel.clone();
            s.fm.note.clear();
            (picked, count, auction, dealer, vul, hand, seat, cancel)
        };
        self.show();
        let (picked, count, auction, dealer, vul, hand, seat, cancel) = job;
        let me = self.clone();
        std::thread::spawn(move || {
            let names: Vec<String> = picked.iter().map(|i| crate::u13_sim::CANDIDATES[*i].to_string()).collect();
            let bids: Vec<Bid> = names.iter().map(|n| crate::u13_sim::bid_of(n)).collect();
            let samples = crate::u13_sim::sample_deals(&hand, seat, count);
            let (me2, c2) = (me.clone(), cancel.clone());
            let mut progress = move |d: usize, t: usize| {
                let (m, c) = (me2.clone(), c2.clone());
                let _ = slint::invoke_from_event_loop(move || m.sim_progress(&c, d, t));
            };
            let res = crate::u13_sim::run(&samples, seat, dealer, vul, &auction, &bids, &names, &cancel, &mut progress);
            let _ = slint::invoke_from_event_loop(move || me.sim_done(&cancel, res));
        });
    }

    fn sim_progress(&self, who: &std::sync::Arc<std::sync::atomic::AtomicBool>, d: usize, t: usize) {
        {
            let mut s = self.shared.lock().unwrap();
            match s.fm.active.as_mut() {
                Some(crate::forms::Form::U13(Page::Sim { cancel, running, .. })) if std::sync::Arc::ptr_eq(cancel, who) && running.is_some() => *running = Some((d, t)),
                _ => return,
            }
        }
        self.show();
    }

    fn sim_done(&self, who: &std::sync::Arc<std::sync::atomic::AtomicBool>, res: Vec<crate::u13_sim::SimResult>) {
        {
            let mut s = self.shared.lock().unwrap();
            match s.fm.active.as_mut() {
                Some(crate::forms::Form::U13(Page::Sim { cancel, running, results, .. })) if std::sync::Arc::ptr_eq(cancel, who) => {
                    *running = None;
                    *results = res;
                }
                _ => return,
            }
        }
        self.show();
    }
    fn u13_btn_more(&self, _p: &Page, _b: i32) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(card: &str, led_by_partner: bool, prior: &[&str], discard: bool, udca: bool, pos: usize) -> SignalCtx {
        let c = |s: &str| Card::from_str(s).unwrap();
        SignalCtx { card: c(card), defender: WEST, trick_index: 2, position: pos, led_by_partner, led_suit: Some(c(card).suit), trump: None, prior: prior.iter().map(|s| c(s)).collect(), is_discard: discard, udca, count_udca: udca }
    }

    #[test]
    fn attitude_follows_the_convention() {
        let hi = explain(&ctx("H9", true, &[], false, false, 1)).unwrap();
        assert!(hi.contains("encourages") && hi.contains("continue"), "{hi}");
        let hi_u = explain(&ctx("H9", true, &[], false, true, 1)).unwrap();
        assert!(hi_u.contains("discourages") && hi_u.contains("stop leading"), "{hi_u}");
        let lo = explain(&ctx("H3", true, &[], false, false, 1)).unwrap();
        assert!(lo.contains("discourages") && lo.contains("stop leading"), "{lo}");
    }

    #[test]
    fn attitude_and_count_can_differ() {
        let mut c = ctx("D4", false, &["D8"], false, false, 1);
        c.count_udca = true;
        let t = explain(&c).unwrap();
        assert!(t.contains("high-low") && t.contains("odd") && t.contains("upside-down"), "{t}");
        let mut a = ctx("H9", true, &[], false, false, 1);
        a.count_udca = true;
        assert!(explain(&a).unwrap().contains("encourages"), "attitude stays standard");
    }

    #[test]
    fn count_high_low_is_even_in_standard() {
        let t = explain(&ctx("D4", false, &["D8"], false, false, 1)).unwrap();
        assert!(t.contains("high-low") && t.contains("even"), "{t}");
        let t = explain(&ctx("D4", false, &["D8"], false, true, 1)).unwrap();
        assert!(t.contains("odd"), "{t}");
        let t = explain(&ctx("D8", false, &["D4"], false, false, 1)).unwrap();
        assert!(t.contains("low-high") && t.contains("odd"), "{t}");
    }

    #[test]
    fn leads_honours_and_ruffs_are_no_signals() {
        assert!(explain(&ctx("HK", true, &[], false, false, 1)).is_none());
        assert!(explain(&ctx("H3", true, &[], false, false, 0)).unwrap().contains("lead"));
        let mut c = ctx("S3", false, &[], false, false, 1);
        c.trump = Some(SPADES);
        c.led_suit = Some(HEARTS);
        assert!(explain(&c).is_none());
    }

    #[test]
    fn discards_signal_the_suit_discarded() {
        let t = explain(&ctx("C9", false, &[], true, false, 1)).unwrap();
        assert!(t.contains("discard") && t.contains("encourages"), "{t}");
    }
}
