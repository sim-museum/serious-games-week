// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{view, Ctl, State};
use biq_core::bidder_base::parse_auction;
use biq_core::bidding_systems::get_system;
use biq_core::game::{self, Env, Settings};
use biq_core::models::*;
use biq_core::play::engine::{Candidates, CardCandidate};
use biq_core::play::nopeek;
use std::cell::RefCell;
use std::collections::BTreeSet;

pub const TRICK_THRESHOLD: f64 = 1.0;
pub const MC_SAMPLES: i64 = 15;

#[derive(Clone, Debug, PartialEq)]
pub struct Warn {
    pub title: String,
    pub text: String,
    pub sim: Option<(Bid, Bid, String)>,
}

pub fn call_name(b: &Bid) -> String {
    if b.is_pass || b.is_double || b.is_redouble {
        return view::call_text(b).0;
    }
    let s = if b.suit == Some(NOTRUMP) || b.suit.is_none() { "NT".to_string() } else { ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"][b.suit.unwrap() as usize].to_string() };
    format!("{}{}", b.level, s)
}

pub fn bids_match(a: &Bid, b: &Bid) -> bool {
    if a.is_pass != b.is_pass || a.is_double != b.is_double || a.is_redouble != b.is_redouble {
        return false;
    }
    if a.is_pass || a.is_double || a.is_redouble {
        return true;
    }
    a.level == b.level && a.suit == b.suit
}

pub fn check_call(env: &Env, st: &Settings, board: &BoardState, seat: Seat, bid: &Bid) -> Option<Warn> {
    let (ns, ew) = st.side_names();
    let sys_name = if seat_is_ns(seat) { ns } else { ew };
    let (engine_bid, who) = game::computer_call(env, st, board, seat);
    if bids_match(bid, &engine_bid) {
        return None;
    }
    let why = if !engine_bid.explanation.is_empty() { engine_bid.explanation.clone() } else { who };
    let why = if why.is_empty() { String::new() } else { format!("\nWhy ({}): {}", if sys_name.is_empty() { "system".to_string() } else { biq_core::bidding_systems::display_name(&sys_name) }, why) };
    let text = format!(
        "From {} the native bidder would call {}, not {}.\nGet a hint (full explanation) or cancel and re-bid? Clicking the same call again after dismissing this box makes your original call.{why}",
        seat_to_char(seat),
        call_name(&engine_bid),
        call_name(bid)
    );
    Some(Warn { title: "Possible bidding blunder".into(), text, sim: Some((bid.clone(), engine_bid, sys_name)) })
}

fn card_scores(env: &Env, board: &BoardState, seat: Seat, trick_cards: &[Card]) -> Option<Vec<CardCandidate>> {
    let mut e = game::engine(env);
    let resp = e.get_mc_card_play(board, seat, trick_cards, MC_SAMPLES).ok()?;
    match resp.candidates? {
        Candidates::Cards(v) => Some(v),
        _ => None,
    }
}

pub fn check_card(env: &Env, st: &Settings, board: &BoardState, seat: Seat, card: Card) -> Option<Warn> {
    let trick_cards: Vec<Card> = board.current_trick.as_ref().map(|t| t.cards.clone()).unwrap_or_default();
    let hand = board.hand(seat).map(|h| h.cards.clone()).unwrap_or_default();
    if hand.is_empty() {
        return None;
    }
    let lead = trick_cards.first().map(|c| c.suit);
    if game::legal_cards(&hand, lead).len() <= 1 {
        return None;
    }
    let cands = card_scores(env, board, seat, &trick_cards);
    if std::env::var_os("BIQ_BLUNDER_TRACE").is_some() {
        eprintln!("blunder trace: {} {} -> {:?}", seat_to_char(seat), card.to_str(), cands.as_ref().map(|v| v.iter().map(|c| (c.card.to_str(), c.score)).collect::<Vec<_>>()));
    }
    let cands = cands?;
    if cands.is_empty() {
        return None;
    }
    let mut best: Option<&CardCandidate> = None;
    let mut user: Option<&CardCandidate> = None;
    for c in &cands {
        if best.is_none_or(|b| c.score > b.score) {
            best = Some(c);
        }
        if user.is_none() && c.card == card {
            user = Some(c);
        }
    }
    let (best, user) = (best?, user?);
    if best.score - user.score < TRICK_THRESHOLD {
        return None;
    }
    let biq_card = if st.use_nopeek { nopeek::decide(board, seat, &trick_cards, true, &mut nopeek::Explain::off()).ok().flatten() } else { game::computer_card(env, st, board, seat) };
    let biq_card = biq_card?;
    if biq_card == card {
        return None;
    }
    let biq = cands.iter().find(|c| c.card == biq_card)?;
    let loss = biq.score - user.score;
    if loss < TRICK_THRESHOLD {
        return None;
    }
    let text = format!(
        "Playing {} from {} looks like a blunder.\nMonte-Carlo + double-dummy says it loses about {:.1} trick{} on average compared with the best play.\nGet a hint (the computer's recommendation), or cancel and pick again? Clicking the same card again after dismissing this box plays your original card.",
        card.to_str(),
        seat_to_char(seat),
        loss,
        if loss >= 1.5 { "s" } else { "" }
    );
    Some(Warn { title: "Possible blunder".into(), text, sim: None })
}

#[derive(Default)]
struct St {
    on: Option<bool>,
    warned: BTreeSet<String>,
    busy: bool,
    sim: Option<(BoardState, Seat, Bid, Bid, String)>,
    table_kept: Option<Option<bool>>,
}

thread_local! {
    static ST: RefCell<St> = RefCell::new(St::default());
}

fn toml_value() -> Option<bool> {
    let text = std::fs::read_to_string(crate::matchctl::settings_file()?).ok()?;
    let mut in_table = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_table = t == "[teaching]";
        } else if in_table {
            if let Some((k, v)) = t.split_once('=') {
                if k.trim() == "check_user_actions" {
                    return Some(v.trim() == "true");
                }
            }
        }
    }
    None
}

fn cfg_value(s: &State) -> bool {
    std::fs::read_to_string(&s.prefs_source).ok().and_then(|t| game::parse_cfg(&t).get("preference.blunder_check_enabled").map(|v| v == "1")).unwrap_or(true)
}

pub fn table_off() {
    ST.with(|st| {
        let mut st = st.borrow_mut();
        if st.table_kept.is_none() {
            st.table_kept = Some(st.on);
        }
        st.on = Some(false);
    });
}

pub fn table_restore() {
    ST.with(|st| {
        let mut st = st.borrow_mut();
        if let Some(k) = st.table_kept.take() {
            st.on = k;
        }
    });
}

fn checked_board(s: &State, g: &game::Game, seat: Seat) -> BoardState {
    if s.net.is_some() { crate::table_aids::own_view(&g.snapshot(), seat) } else { g.snapshot() }
}

pub fn enabled(s: &State) -> bool {
    ST.with(|st| st.borrow().on).or_else(toml_value).unwrap_or_else(|| cfg_value(s))
}

fn key_card(seat: Seat, c: Card) -> String {
    format!("card {seat} {}", c.to_str())
}

fn key_call(seat: Seat, b: &Bid) -> String {
    format!("call {seat} {}", call_name(b))
}

impl Ctl {
    pub fn blunder_clear(&self) {
        ST.with(|st| st.borrow_mut().warned.clear());
    }

    pub fn blunder_toggle(&self) {
        let on = {
            let s = self.shared.lock().unwrap();
            !enabled(&s)
        };
        ST.with(|st| st.borrow_mut().on = Some(on));
        crate::analysis_ui::save_table(&format!("[teaching]\ncheck_user_actions = {on}\n"));
        {
            let mut s = self.shared.lock().unwrap();
            s.note.hint = format!("Check user actions: {}.", if on { "ON" } else { "OFF" });
        }
        self.show();
    }

    pub fn blunder_gate_card(&self, code: u8) -> bool {
        let card = Card::from_code52(code);
        let job = {
            let mut s = self.shared.lock().unwrap();
            if !enabled(&s) {
                return false;
            }
            let Some(env) = s.env.clone().ok() else { return false };
            let Some(g) = s.game.as_ref() else { return false };
            let seat = match g.actor() {
                game::Actor::Human(x) => x,
                _ => return false,
            };
            if g.phase != game::Phase::Play {
                return false;
            }
            let key = key_card(seat, card);
            let (busy, warned) = ST.with(|st| {
                let st = st.borrow();
                (st.busy, st.warned.contains(&key))
            });
            if busy {
                return true;
            }
            if warned || std::env::var("BIQ_BLUNDER_CHECK").ok().as_deref() == Some("0") {
                return false;
            }
            let mut settings = s.settings.clone();
            settings.use_nopeek |= s.net.is_some();
            let job = (s.epoch, env, settings, checked_board(&s, g, seat), seat);
            s.note.hint = "Checking for blunders (Monte-Carlo + DDS) ...".into();
            job
        };
        ST.with(|st| st.borrow_mut().busy = true);
        self.show();
        let (epoch, env, settings, board, seat) = job;
        let me = self.clone();
        std::thread::spawn(move || {
            let w = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| forced().or_else(|| check_card(&env, &settings, &board, seat, card)))).unwrap_or(None);
            let _ = slint::invoke_from_event_loop(move || me.blunder_done(epoch, Some(code), None, seat, w, board));
        });
        true
    }

    pub fn blunder_gate_call(&self, b: &Bid) -> bool {
        let job = {
            let mut s = self.shared.lock().unwrap();
            if !enabled(&s) {
                return false;
            }
            let Some(env) = s.env.clone().ok() else { return false };
            let Some(g) = s.game.as_ref() else { return false };
            if g.phase != game::Phase::Bidding || g.actor() != game::Actor::Human(g.human) || !game::call_is_legal(&g.board.auction, g.board.dealer, b) {
                return false;
            }
            let seat = g.human;
            let key = key_call(seat, b);
            let (busy, warned) = ST.with(|st| {
                let st = st.borrow();
                (st.busy, st.warned.contains(&key))
            });
            if busy {
                return true;
            }
            if warned || std::env::var("BIQ_BLUNDER_CHECK").ok().as_deref() == Some("0") {
                return false;
            }
            let mut settings = s.settings.clone();
            settings.use_nopeek |= s.net.is_some();
            let job = (s.epoch, env, settings, checked_board(&s, g, seat), seat);
            s.note.hint = "Checking the call ...".into();
            job
        };
        ST.with(|st| st.borrow_mut().busy = true);
        self.show();
        let (epoch, env, settings, board, seat) = job;
        let me = self.clone();
        let bid = b.clone();
        std::thread::spawn(move || {
            let w = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| forced().or_else(|| check_call(&env, &settings, &board, seat, &bid)))).unwrap_or(None);
            let _ = slint::invoke_from_event_loop(move || me.blunder_done(epoch, None, Some(bid), seat, w, board));
        });
        true
    }

    fn blunder_done(&self, epoch: u64, card: Option<u8>, call: Option<Bid>, seat: Seat, warn: Option<Warn>, board: BoardState) {
        ST.with(|st| st.borrow_mut().busy = false);
        let same = {
            let mut s = self.shared.lock().unwrap();
            let same = s.epoch == epoch;
            if s.note.hint.starts_with("Checking") {
                s.note.hint.clear();
            }
            same
        };
        if !same {
            return self.show();
        }
        match warn {
            None => {
                ST.with(|st| st.borrow_mut().warned.clear());
                self.blunder_commit(card, call, true);
            }
            Some(w) => {
                ST.with(|st| {
                    let mut st = st.borrow_mut();
                    match (&card, &call) {
                        (Some(c), _) => {
                            st.warned.insert(key_card(seat, Card::from_code52(*c)));
                        }
                        (_, Some(b)) => {
                            st.warned.insert(key_call(seat, b));
                        }
                        _ => {}
                    }
                    st.sim = w.sim.clone().map(|(a, b, n)| (board, seat, a, b, n));
                });
                if let Some(win) = self.win.upgrade() {
                    win.set_bl_title(w.title.clone().into());
                    win.set_bl_text(w.text.clone().into());
                    win.set_bl_sim(w.sim.is_some());
                    win.set_bl_btn0("Hint".into());
                    win.set_bl_btn2("".into());
                    win.set_bl_open(true);
                }
                self.show();
            }
        }
    }

    fn blunder_commit(&self, card: Option<u8>, call: Option<Bid>, _fresh: bool) {
        if let Some(c) = card {
            self.human_card_now(c);
        } else if let Some(b) = call {
            self.human_call_now(b);
        }
        ST.with(|st| st.borrow_mut().warned.clear());
    }

    pub fn blunder_act(&self, which: i32) {
        if self.sigwarn_act(which) {
            return;
        }
        let sim = ST.with(|st| st.borrow_mut().sim.take());
        if let Some(w) = self.win.upgrade() {
            w.set_bl_open(false);
            w.invoke_focus_host();
        }
        match which {
            0 => self.hint(),
            1 => {
                let Some((board, seat, user, engine, sys_name)) = sim else { return };
                let env = self.shared.lock().unwrap().env.clone();
                let Ok(env) = env else { return };
                self.open_overlay(&format!("Why not {}?", call_name(&user)), "Working it out ...");
                let me = self.clone();
                std::thread::spawn(move || {
                    let txt = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let hand = board.hand(seat).cloned().unwrap_or(Hand { cards: vec![] });
                        let state = parse_auction(seat, board.dealer, &board.auction, board.vul());
                        let sys = get_system(&env.sys_dir, if sys_name.is_empty() { "SAYC" } else { &sys_name });
                        let n = biq_core::bidder::bid_sim::SW.n_samples.max(0) as usize;
                        match crate::simboth::compare(&env.data_dir, &state, &hand, &sys, [&engine, &user], n, 60.0) {
                            Ok(res) => crate::simboth::text(res.as_ref(), &call_name(&user), &call_name(&engine), seat),
                            Err(e) => format!("Could not run the comparison: {e}"),
                        }
                    }))
                    .unwrap_or_else(|_| "Could not run the comparison.".into());
                    let title = format!("Why not {}?", call_name(&user));
                    let _ = slint::invoke_from_event_loop(move || me.open_overlay(&title, &txt));
                });
            }
            _ => {}
        }
    }
}

fn forced() -> Option<Warn> {
    match std::env::var("BIQ_BLUNDER_FORCE").ok().as_deref() {
        Some("card") => Some(Warn { title: "Possible blunder".into(), text: "forced (test)".into(), sim: None }),
        Some("call") => Some(Warn { title: "Possible bidding blunder".into(), text: "forced (test)".into(), sim: Some((game::pass(), game::pass(), "SAYC".into())) }),
        _ => None,
    }
}

