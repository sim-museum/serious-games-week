// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::whatif::{controlled_seats, next_user_step, verdict, Line, Who, BIQ, DD};
use crate::{Ctl, MainWindow, State, WBtn, WData, WSeat};
use biq_core::game::{self, Env, Settings};
use biq_core::models::*;
use biq_core::scoring;
use slint::{Color, ModelRc, VecModel};
use std::time::Duration;

const SUIT_SYM: [&str; 5] = ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}", "NT"];
const STRAINS: [Suit; 5] = [CLUBS, DIAMONDS, HEARTS, SPADES, NOTRUMP];

fn rgb(c: u32) -> Color {
    Color::from_rgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

fn card_text(c: Card) -> String {
    format!("{}{}", SUIT_SYM[c.suit as usize], rank_to_char(c.rank))
}

pub fn same_call(a: &Bid, b: &Bid) -> bool {
    if a.is_pass || b.is_pass {
        return a.is_pass && b.is_pass;
    }
    if a.is_double || b.is_double {
        return a.is_double && b.is_double;
    }
    if a.is_redouble || b.is_redouble {
        return a.is_redouble && b.is_redouble;
    }
    a.level == b.level && a.suit == b.suit
}

pub fn call_text(b: &Bid) -> String {
    if b.is_pass {
        "Pass".into()
    } else if b.is_double {
        "X".into()
    } else if b.is_redouble {
        "XX".into()
    } else {
        format!("{}{}", b.level, if b.suit == Some(NOTRUMP) { "NT".to_string() } else { suit_to_char(b.suit.unwrap_or(NOTRUMP)).to_string() })
    }
}

pub fn auction_over(calls: &[Bid]) -> bool {
    calls.len() >= 4 && calls[calls.len() - 3..].iter().all(|c| c.is_pass)
}

pub fn legal_calls(calls: &[Bid], dealer: Seat) -> Vec<Bid> {
    if auction_over(calls) {
        return vec![];
    }
    let mut seat = dealer;
    let mut last_bid: Option<(i64, usize)> = None;
    let mut last_action: Option<(&str, Seat)> = None;
    for c in calls {
        if c.is_double {
            last_action = Some(("X", seat));
        } else if c.is_redouble {
            last_action = Some(("XX", seat));
        } else if !c.is_pass {
            last_bid = Some((c.level, STRAINS.iter().position(|s| Some(*s) == c.suit).unwrap_or(4)));
            last_action = Some(("bid", seat));
        }
        seat = seat_next(seat);
    }
    let me = seat;
    let mut out = vec![game::pass()];
    if let Some((what, who)) = last_action {
        if seat_is_ns(who) != seat_is_ns(me) {
            if what == "bid" {
                out.push(game::double());
            } else if what == "X" {
                out.push(game::redouble());
            }
        }
    }
    let (lvl, idx) = last_bid.unwrap_or((0, STRAINS.len() - 1));
    for level in 1..=7i64 {
        for (i, s) in STRAINS.iter().enumerate() {
            if (level, i) > (lvl, idx) {
                out.push(game::level_bid(level, *s));
            }
        }
    }
    out
}

pub fn contract_of(calls: &[Bid], dealer: Seat) -> Option<Contract> {
    let (mut seat, mut last, mut last_seat, mut dbl) = (dealer, None::<&Bid>, dealer, 0);
    let mut first: Vec<((bool, Suit), Seat)> = vec![];
    for b in calls {
        if b.is_double {
            dbl = 1;
        } else if b.is_redouble {
            dbl = 2;
        } else if !b.is_pass {
            last = Some(b);
            last_seat = seat;
            dbl = 0;
            let k = (seat_is_ns(seat), b.suit.unwrap_or(NOTRUMP));
            if !first.iter().any(|(x, _)| *x == k) {
                first.push((k, seat));
            }
        }
        seat = seat_next(seat);
    }
    let last = last?;
    let k = (seat_is_ns(last_seat), last.suit.unwrap_or(NOTRUMP));
    let declarer = first.iter().find(|(x, _)| *x == k).map(|(_, s)| *s)?;
    Some(Contract { level: last.level as u8, suit: last.suit.unwrap_or(NOTRUMP), doubled: dbl == 1, redoubled: dbl == 2, declarer })
}

pub fn dd_tricks(hands: &[Vec<Card>; 4], contract: Contract) -> Option<i32> {
    Line::new(hands, contract, &[], &[], 0, [false; 4], 1, NORTH, None, DD).ok()?.declarer_dd()
}

pub fn ns_score(contract: Option<Contract>, tricks: Option<i32>, vul: Option<Vulnerability>) -> Option<i64> {
    let Some(c) = contract else { return Some(0) };
    let t = tricks?;
    let v = vul.unwrap_or(Vulnerability::None).is_vulnerable(c.declarer);
    let s = scoring::calculate_contract_score(&c, t, v) as i64;
    Some(if seat_is_ns(c.declarer) { s } else { -s })
}

#[derive(Clone, Debug)]
pub struct CallRec {
    pub seat: Seat,
    pub bid: Bid,
    pub who: Who,
    pub why: String,
}

#[derive(Clone, Debug)]
pub struct Res {
    pub contract: Option<Contract>,
    pub tricks: Option<i32>,
    pub ns: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct BidLine {
    pub hands: [Vec<Card>; 4],
    pub dealer: Seat,
    pub vulnerability: Option<Vulnerability>,
    pub record: Vec<Bid>,
    pub controlled: [bool; 4],
    pub ns_system: String,
    pub ew_system: String,
    pub board_number: i64,
    pub calls: Vec<CallRec>,
    pub start: usize,
}

impl BidLine {
    pub fn new(hands: &[Vec<Card>; 4], dealer: Seat, vul: Option<Vulnerability>, record: &[Bid], step: usize, controlled: [bool; 4], ns: &str, ew: &str, board_number: i64) -> Result<BidLine, String> {
        if hands.iter().any(|h| h.len() != 13) {
            return Err("all four hands are needed".into());
        }
        let mut l = BidLine { hands: hands.clone(), dealer, vulnerability: vul, record: record.to_vec(), controlled, ns_system: ns.into(), ew_system: ew.into(), board_number, calls: vec![], start: 0 };
        for b in record.iter().take(step.min(record.len())) {
            let seat = l.to_call().unwrap_or(dealer);
            l.calls.push(CallRec { seat, bid: b.clone(), who: Who::Record, why: String::new() });
        }
        l.start = l.calls.len();
        Ok(l)
    }
    pub fn bids(&self) -> Vec<Bid> {
        self.calls.iter().map(|c| c.bid.clone()).collect()
    }
    pub fn finished(&self) -> bool {
        auction_over(&self.bids())
    }
    pub fn to_call(&self) -> Option<Seat> {
        if self.finished() {
            None
        } else {
            Some(((self.dealer as usize + self.calls.len()) % 4) as Seat)
        }
    }
    pub fn user_to_call(&self) -> bool {
        self.to_call().is_some_and(|s| self.controlled[s as usize])
    }
    pub fn legal(&self) -> Vec<Bid> {
        legal_calls(&self.bids(), self.dealer)
    }
    pub fn call(&mut self, bid: Bid, who: Who, why: &str) -> Result<(), String> {
        let Some(seat) = self.to_call() else { return Err("the auction is over".into()) };
        if !self.legal().iter().any(|b| same_call(b, &bid)) {
            return Err(format!("{} is not legal here", call_text(&bid)));
        }
        self.calls.push(CallRec { seat, bid, who, why: why.into() });
        Ok(())
    }
    pub fn undo(&mut self) -> bool {
        let idx = self.calls.iter().enumerate().filter(|(i, c)| c.who == Who::You && *i >= self.start).map(|(i, _)| i).next_back();
        match idx {
            Some(i) => {
                self.calls.truncate(i);
                true
            }
            None => false,
        }
    }
    pub fn system_for(&self, seat: Seat) -> String {
        let own = if seat_is_ns(seat) { &self.ns_system } else { &self.ew_system };
        if !own.is_empty() {
            own.clone()
        } else if !self.ns_system.is_empty() {
            self.ns_system.clone()
        } else if !self.ew_system.is_empty() {
            self.ew_system.clone()
        } else {
            "SAYC".into()
        }
    }
    pub fn board_for(&self) -> BoardState {
        let mut hands: [Option<Hand>; 4] = Default::default();
        for s in 0..4 {
            hands[s] = Some(Hand { cards: self.hands[s].clone() });
        }
        BoardState { board_number: self.board_number, dealer: self.dealer, vulnerability: Some(self.vulnerability.unwrap_or(Vulnerability::None)), hands, auction: self.bids(), ..Default::default() }
    }
    pub fn biq_call(&self, env: &Env, st: &Settings) -> (Option<Bid>, String) {
        let Some(seat) = self.to_call() else { return (None, String::new()) };
        let mut st = st.clone();
        st.prefs.ns_bidding_system = Some(self.system_for(NORTH));
        st.prefs.ew_bidding_system = Some(self.system_for(EAST));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game::computer_call(env, &st, &self.board_for(), seat)));
        match r {
            Ok((b, why)) if self.legal().iter().any(|x| same_call(x, &b)) => (Some(b), why),
            _ => (Some(game::pass()), "(no legal call found: pass)".into()),
        }
    }
    pub fn contract(&self) -> Option<Contract> {
        if self.finished() {
            contract_of(&self.bids(), self.dealer)
        } else {
            None
        }
    }
    pub fn result(&self) -> Option<Res> {
        if !self.finished() {
            return None;
        }
        let c = self.contract();
        let t = c.and_then(|c| dd_tricks(&self.hands, c));
        Some(Res { contract: c, tricks: t, ns: ns_score(c, t, self.vulnerability) })
    }
    pub fn record_result(&self) -> Option<Res> {
        if !auction_over(&self.record) {
            return None;
        }
        let c = contract_of(&self.record, self.dealer);
        let t = c.and_then(|c| dd_tricks(&self.hands, c));
        Some(Res { contract: c, tricks: t, ns: ns_score(c, t, self.vulnerability) })
    }
}

pub fn user_call_steps(record: &[Bid], dealer: Seat, controlled: &[bool; 4]) -> Vec<usize> {
    (0..record.len()).filter(|i| controlled[((dealer as usize + i) % 4)]).collect()
}

fn contract_text(c: Option<&Contract>) -> String {
    match c {
        None => "passed out".into(),
        Some(c) => format!("{} by {}", c.to_str(), seat_to_char(c.declarer)),
    }
}

#[derive(Clone)]
pub struct Args {
    pub hands: [Vec<Card>; 4],
    pub contract: Contract,
    pub auction: Vec<Bid>,
    pub record: Vec<Trick>,
    pub step: usize,
    pub controlled: [bool; 4],
    pub board_number: i64,
    pub dealer: Seat,
    pub vul: Option<Vulnerability>,
}

#[derive(Default)]
pub struct Wi {
    pub title: String,
    pub gn: u64,
    pub busy: bool,
    pub auto: bool,
    pub last_trick: Option<Trick>,
    pub msg: String,
    pub line: Option<Line>,
    pub args: Option<Args>,
    pub rec_decl: Option<i64>,
    pub recorded: Option<(Seat, Card)>,
    pub bl: Option<BidLine>,
    pub bargs: Option<(BidLineArgs, Vec<usize>, usize)>,
    pub rec_res: Option<Res>,
    pub rec_decl_b: Option<i64>,
    pub hint: Option<(Bid, String)>,
    pub room: u8,
    pub var_calls: Option<(usize, Vec<Bid>)>,
}

pub fn variation_of(wi: &Wi) -> Option<crate::variations::Variation> {
    use crate::variations::Variation;
    if let Some(l) = &wi.line {
        let new = &l.played[l.start.min(l.played.len())..];
        let cards: Vec<(Seat, Card)> = new.iter().map(|(s, c, _)| (*s, *c)).collect();
        let (from_call, calls) = match &wi.var_calls {
            Some((k, c)) => (Some(*k), c.iter().map(crate::variations::plain_call).collect()),
            None => (None, vec![]),
        };
        if from_call.is_none() && !new.iter().any(|(_, _, w)| matches!(w, Who::You | Who::Dd)) {
            return None;
        }
        let done = l.finished();
        let tricks = if done { Some(l.tricks_won().0 as i32) } else { l.declarer_dd() };
        return Some(Variation { room: wi.room, from_call, calls, from_card: l.start, cards, contract: Some(l.contract), tricks, dd: !done, ns_score: ns_score(Some(l.contract), tricks, l.vulnerability) });
    }
    let b = wi.bl.as_ref()?;
    let new = &b.calls[b.start.min(b.calls.len())..];
    if !new.iter().any(|c| c.who == Who::You) {
        return None;
    }
    let calls: Vec<Bid> = new.iter().map(|c| crate::variations::plain_call(&c.bid)).collect();
    let r = b.result();
    Some(Variation {
        room: wi.room,
        from_call: Some(b.start),
        calls,
        from_card: 0,
        cards: vec![],
        contract: r.as_ref().and_then(|r| r.contract),
        tricks: r.as_ref().and_then(|r| r.tricks),
        dd: true,
        ns_score: r.as_ref().and_then(|r| r.ns),
    })
}

#[derive(Clone)]
pub struct BidLineArgs {
    pub hands: [Vec<Card>; 4],
    pub dealer: Seat,
    pub vul: Option<Vulnerability>,
    pub record: Vec<Bid>,
    pub controlled: [bool; 4],
    pub ns: String,
    pub ew: String,
    pub board_number: i64,
}

fn pause_ms() -> u64 {
    std::env::var("BIQ_WHATIF_PAUSE_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(700)
}

fn human_seats(s: &State) -> Vec<Seat> {
    let mut v = vec![s.human];
    if s.partner_human {
        v.push(seat_partner(s.human));
    }
    v
}

impl Ctl {
    pub fn wi_open(&self, room: usize) {
        let r: Result<(), String> = (|| {
            let mut s = self.shared.lock().unwrap();
            let step = if room == 1 { s.rooms.compare_closed.or(s.rooms.compare).unwrap_or(0) } else { s.rooms.compare.unwrap_or(0) };
            let Some((open, closed, dealer)) = Self::both_runs(&s) else { return Ok(()) };
            let run = if room == 0 { Some(open) } else { closed };
            let Some(run) = run else { return Err("There is no closed room for this board.".into()) };
            let Some(contract) = run.contract else { return Err("That room was passed out: there is no play to try.".into()) };
            if run.hands.iter().any(|h| h.len() != 13) {
                return Err("The hands of that room are not all known.".into());
            }
            let controlled = controlled_seats(Some(&contract), &human_seats(&s));
            let rec: Vec<Trick> = run.tricks.clone();
            let step = next_user_step(&rec, step, &controlled);
            let args = Args { hands: run.hands.clone(), contract, auction: run.auction.clone(), record: rec, step, controlled, board_number: run.board_number, dealer, vul: run.vulnerability };
            let title = format!("Board {}, {}", run.board_number, if room == 0 { "Open room: your table" } else { "Closed room: the computer at all four seats" });
            let recorded = crate::compare::played(&run).get(step).copied();
            let line = Line::new(&args.hands, contract, &args.auction, &args.record, step, controlled, args.board_number, dealer, args.vul, BIQ).map_err(|e| format!("Could not start the line: {e}"))?;
            s.wi = Some(Wi { title, line: Some(line), args: Some(args), rec_decl: if run.played { Some(run.declarer_tricks) } else { None }, recorded, room: room as u8, ..Default::default() });
            Ok(())
        })();
        match r {
            Ok(()) => self.wi_advance(),
            Err(m) => self.wi_note(&m),
        }
    }

    fn wi_note(&self, m: &str) {
        self.open_overlay("Try another card", m);
    }

    pub fn wi_advance(&self) {
        let job = {
            let mut s = self.shared.lock().unwrap();
            let env = s.env.clone();
            let st = s.settings.clone();
            let Some(wi) = s.wi.as_mut() else { return };
            let Some(line) = wi.line.as_ref() else { return };
            if line.finished() {
                wi.auto = false;
            }
            if line.finished() || (line.user_to_play() && !wi.auto) {
                wi.busy = false;
                None
            } else {
                wi.gn += 1;
                wi.busy = true;
                Some((wi.gn, line.clone(), wi.auto, env, st))
            }
        };
        self.show();
        let Some((gn, line, auto, env, st)) = job else { return };
        let me = self.clone();
        std::thread::spawn(move || {
            let card = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match &env {
                Ok(e) => {
                    if auto {
                        line.dd_card()
                    } else {
                        line.next_other_card(e, &st)
                    }
                }
                Err(_) => line.dd_card(),
            }))
            .ok()
            .flatten();
            let _ = slint::invoke_from_event_loop(move || me.wi_other(gn, card));
        });
    }

    fn wi_other(&self, gn: u64, card: Option<Card>) {
        let who = {
            let mut s = self.shared.lock().unwrap();
            let Some(wi) = s.wi.as_mut() else { return };
            if wi.gn != gn {
                return;
            }
            wi.busy = false;
            if card.is_none() {
                wi.msg = "The computer could not choose a card here.".into();
                None
            } else {
                Some(if wi.auto || wi.line.as_ref().is_some_and(|l| l.others == DD) { Who::Dd } else { Who::Biq })
            }
        };
        match (card, who) {
            (Some(c), Some(w)) => self.wi_play(c, w),
            _ => self.show(),
        }
    }

    fn wi_play(&self, card: Card, who: Who) {
        let complete = {
            let mut s = self.shared.lock().unwrap();
            let Some(wi) = s.wi.as_mut() else { return };
            let Some(line) = wi.line.as_mut() else { return };
            if line.play(card, who).is_err() {
                return;
            }
            let last = line.tricks.last().cloned();
            match last {
                Some(t) if t.cards.len() == 4 => {
                    wi.last_trick = Some(t);
                    true
                }
                _ => {
                    wi.last_trick = None;
                    false
                }
            }
        };
        if complete {
            self.show();
            let me = self.clone();
            let ms = pause_ms();
            if ms == 0 {
                self.wi_after_trick();
            } else {
                slint::Timer::single_shot(Duration::from_millis(ms), move || me.wi_after_trick());
            }
        } else {
            self.wi_advance();
        }
    }

    fn wi_after_trick(&self) {
        if let Some(wi) = self.shared.lock().unwrap().wi.as_mut() {
            wi.last_trick = None;
        }
        self.wi_advance();
    }

    pub fn wi_pick(&self, id: i32) {
        let bid_mode = self.shared.lock().unwrap().wi.as_ref().is_some_and(|w| w.bl.is_some());
        if bid_mode {
            return self.wi_pick_call(id);
        }
        let card = Card::from_code52(id as u8);
        let ok = {
            let s = self.shared.lock().unwrap();
            s.wi.as_ref().and_then(|w| w.line.as_ref().map(|l| !w.busy && w.last_trick.is_none() && l.user_to_play() && l.legal(None).contains(&card))).unwrap_or(false)
        };
        if ok {
            self.wi_play(card, Who::You);
        }
    }

    pub fn wi_others(&self) {
        let bid_mode = self.shared.lock().unwrap().wi.as_ref().is_some_and(|w| w.bl.is_some());
        if bid_mode {
            let step = {
                let mut s = self.shared.lock().unwrap();
                let Some(wi) = s.wi.as_mut() else { return };
                let Some((_, steps, cur)) = wi.bargs.as_mut() else { return };
                if steps.is_empty() {
                    return;
                }
                *cur = (*cur + 1) % steps.len();
                steps[*cur]
            };
            return self.wi_branch(step);
        }
        let busy = {
            let mut s = self.shared.lock().unwrap();
            let Some(wi) = s.wi.as_mut() else { return };
            if let Some(l) = wi.line.as_mut() {
                l.others = if l.others == BIQ { DD } else { BIQ };
            }
            if wi.busy {
                wi.gn += 1;
                wi.busy = false;
            }
            true
        };
        if busy {
            self.wi_advance();
        }
    }

    pub fn wi_auto(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(wi) = s.wi.as_mut() else { return };
            if wi.auto {
                wi.auto = false;
            } else if wi.line.as_ref().is_some_and(|l| !l.finished()) {
                wi.auto = true;
            } else {
                return;
            }
            wi.gn += 1;
            wi.busy = false;
        }
        if self.shared.lock().unwrap().wi.as_ref().is_some_and(|w| w.last_trick.is_none()) {
            self.wi_advance();
        } else {
            self.show();
        }
    }

    pub fn wi_undo(&self) {
        let bid_mode = {
            let mut s = self.shared.lock().unwrap();
            let Some(wi) = s.wi.as_mut() else { return };
            wi.auto = false;
            wi.gn += 1;
            wi.busy = false;
            wi.last_trick = None;
            if let Some(l) = wi.line.as_mut() {
                l.undo();
            }
            if let Some(b) = wi.bl.as_mut() {
                b.undo();
            }
            wi.bl.is_some()
        };
        if bid_mode {
            self.wi_advance_bid();
        } else {
            self.wi_advance();
        }
    }

    pub fn wi_restart(&self) {
        self.wi_keep();
        let bid_step = {
            let mut s = self.shared.lock().unwrap();
            let Some(wi) = s.wi.as_mut() else { return };
            wi.auto = false;
            wi.gn += 1;
            wi.busy = false;
            wi.last_trick = None;
            if wi.bl.is_some() {
                wi.bargs.as_ref().map(|(_, steps, cur)| steps.get(*cur).copied().unwrap_or(0))
            } else {
                if let (Some(a), Some(l)) = (wi.args.clone(), wi.line.as_ref()) {
                    let others = l.others;
                    wi.line = Line::new(&a.hands, a.contract, &a.auction, &a.record, a.step, a.controlled, a.board_number, a.dealer, a.vul, others).ok();
                }
                None
            }
        };
        match bid_step {
            Some(step) => self.wi_branch(step),
            None => self.wi_advance(),
        }
    }

    pub fn wi_keep(&self) -> Option<usize> {
        let mut s = self.shared.lock().unwrap();
        let v = s.wi.as_ref().and_then(variation_of)?;
        let (open, _, _) = Self::both_runs(&s)?;
        let key = crate::variations::key_of(open.board_number, &open.hands);
        let n = s.vars.add(&key, v);
        s.note.status = format!("Kept as variation {n} of board {}: Compare lists it, and Save board keeps it in the board's files.", open.board_number);
        Some(n)
    }

    pub fn wi_close(&self) {
        self.wi_keep();
        {
            let mut s = self.shared.lock().unwrap();
            if let Some(wi) = s.wi.as_mut() {
                wi.gn += 1;
            }
            s.wi = None;
        }
        self.show();
        if let Some(w) = self.win.upgrade() {
            w.invoke_focus_host();
        }
    }

    pub fn wi_open_call(&self) {
        self.wi_open_call_room(0);
    }

    pub fn wi_open_call_room(&self, room: u8) {
        let r: Result<Option<usize>, String> = (|| {
            let mut s = self.shared.lock().unwrap();
            let Some((open_run, closed, dealer)) = Self::both_runs(&s) else { return Ok(None) };
            let open = if room == 1 {
                match closed {
                    Some(c) => c,
                    None => return Err("There is no closed room for this board.".into()),
                }
            } else {
                open_run
            };
            if open.hands.iter().any(|h| h.len() != 13) {
                return Err("The hands of that room are not all known.".into());
            }
            let mut controlled = [false; 4];
            for h in human_seats(&s) {
                controlled[h as usize] = true;
            }
            let steps = user_call_steps(&open.auction, dealer, &controlled);
            let args = BidLineArgs { hands: open.hands.clone(), dealer, vul: open.vulnerability, record: open.auction.clone(), controlled, ns: open.ns_system.clone(), ew: open.ew_system.clone(), board_number: open.board_number };
            let first = steps.first().copied().unwrap_or(0);
            let title = format!("Board {}, {}", open.board_number, if room == 1 { "Closed room: the computer at all four seats" } else { "Open room: your table" });
            s.wi = Some(Wi { title, bargs: Some((args, steps, 0)), rec_decl_b: if open.played { Some(open.declarer_tricks) } else { None }, room, ..Default::default() });
            Ok(Some(first))
        })();
        match r {
            Ok(Some(first)) => self.wi_branch(first),
            Ok(None) => {}
            Err(m) => self.wi_note(&m),
        }
    }

    fn wi_branch(&self, step: usize) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(wi) = s.wi.as_mut() else { return };
            let Some((a, _, _)) = wi.bargs.clone() else { return };
            wi.gn += 1;
            wi.busy = false;
            wi.hint = None;
            wi.bl = BidLine::new(&a.hands, a.dealer, a.vul, &a.record, step, a.controlled, &a.ns, &a.ew, a.board_number).ok();
            if wi.rec_res.is_none() {
                wi.rec_res = wi.bl.as_ref().and_then(|b| b.record_result());
            }
        }
        self.wi_advance_bid();
    }

    fn wi_advance_bid(&self) {
        let job = {
            let mut s = self.shared.lock().unwrap();
            let env = s.env.clone();
            let st = s.settings.clone();
            let Some(wi) = s.wi.as_mut() else { return };
            let Some(b) = wi.bl.as_ref() else { return };
            if b.finished() || b.user_to_call() {
                wi.busy = false;
                None
            } else {
                wi.gn += 1;
                wi.busy = true;
                Some((wi.gn, b.clone(), env, st))
            }
        };
        self.show();
        let Some((gn, line, env, st)) = job else { return };
        let me = self.clone();
        std::thread::spawn(move || {
            let r = match &env {
                Ok(e) => line.biq_call(e, &st),
                Err(_) => (Some(game::pass()), "(no data: pass)".into()),
            };
            let _ = slint::invoke_from_event_loop(move || me.wi_biq_call(gn, r.0, r.1));
        });
    }

    fn wi_biq_call(&self, gn: u64, bid: Option<Bid>, why: String) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(wi) = s.wi.as_mut() else { return };
            if wi.gn != gn {
                return;
            }
            wi.busy = false;
            let (Some(b), Some(bl)) = (bid, wi.bl.as_mut()) else {
                wi.msg = format!("The computer could not choose a call: {why}");
                drop(s);
                return self.show();
            };
            let _ = bl.call(b, Who::Biq, &why);
        }
        self.wi_advance_bid();
    }

    fn wi_pick_call(&self, id: i32) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(wi) = s.wi.as_mut() else { return };
            let Some(bl) = wi.bl.as_mut() else { return };
            if wi.busy || !bl.user_to_call() {
                return;
            }
            let legal = bl.legal();
            let Some(b) = legal.get(id as usize).cloned() else { return };
            let _ = bl.call(b, Who::You, "");
        }
        self.wi_advance_bid();
    }

    pub fn wi_play_out(&self) {
        {
            let mut s = self.shared.lock().unwrap();
            let human = human_seats(&s);
            let Some(wi) = s.wi.as_mut() else { return };
            let Some(bl) = wi.bl.as_ref() else { return };
            let Some(c) = bl.contract() else { return };
            let controlled = controlled_seats(Some(&c), &human);
            let args = Args { hands: bl.hands.clone(), contract: c, auction: bl.bids(), record: vec![], step: 0, controlled, board_number: bl.board_number, dealer: bl.dealer, vul: bl.vulnerability };
            let line = Line::new(&args.hands, c, &args.auction, &[], 0, controlled, args.board_number, args.dealer, args.vul, BIQ).ok();
            let title = format!("{} \u{2014} {} played out", wi.title, c.to_str());
            let var_calls = Some((bl.start, bl.calls[bl.start.min(bl.calls.len())..].iter().map(|c| c.bid.clone()).collect()));
            *wi = Wi { title, line, args: Some(args), recorded: None, room: wi.room, var_calls, ..Default::default() };
        }
        self.wi_advance();
    }

    pub fn wi_engine_compare(&self) {
        let job = {
            let s = self.shared.lock().unwrap();
            let Some((open, closed, dealer)) = Self::both_runs(&s) else { return };
            let Ok(env) = s.env.clone() else { return };
            (open, closed, dealer, env, s.settings.clone())
        };
        let (open, closed, dealer, env, st) = job;
        let me = self.clone();
        std::thread::spawn(move || {
            let mut text = format!("Engine decision-tree compare - Board {}\n\nEach row is one call. Actual = the call that was made; Native = what the computer's rule-based bidder calls from the same auction so far, the same hand and the system recorded for that side. A row marked X is a divergence.\n", open.board_number);
            for (label, run) in [("Open room", Some(open)), ("Closed room", closed)] {
                let Some(run) = run else { continue };
                text += &format!("\n{label}\n");
                text += &engine_trace(&run, dealer, &env, &st);
            }
            let _ = slint::invoke_from_event_loop(move || me.open_overlay("Engine compare", &text));
        });
    }

    pub fn wi_push(&self, w: &MainWindow, s: &State) {
        let Some(wi) = s.wi.as_ref() else {
            w.set_wi_open(false);
            return;
        };
        w.set_wi_open(true);
        let mut d = match (&wi.line, &wi.bl) {
            (Some(l), _) => play_data(wi, l),
            (_, Some(b)) => bid_data(wi, b),
            _ => return,
        };
        if variation_of(wi).is_some() {
            d.title = format!("{} (kept as a variation when closed)", d.title).into();
        }
        w.set_wi(d);
    }
}

pub fn engine_trace(run: &biq_net::protocol::BoardRun, dealer: Seat, env: &Env, st: &Settings) -> String {
    let name = |own: &str| if own.is_empty() { "SAYC".to_string() } else { own.to_string() };
    let (ns, ew) = (name(&run.ns_system), name(&run.ew_system));
    let mut st = st.clone();
    st.prefs.ns_bidding_system = Some(ns.clone());
    st.prefs.ew_bidding_system = Some(ew.clone());
    let mut hands: [Option<Hand>; 4] = Default::default();
    for s in 0..4 {
        hands[s] = Some(Hand { cards: run.hands[s].clone() });
    }
    let mut out = String::from("  #  seat  side  system         actual   native        why (native)\n");
    let mut misses = 0;
    for (i, actual) in run.auction.iter().enumerate() {
        let seat = ((dealer as usize + i) % 4) as Seat;
        let board = BoardState { board_number: run.board_number, dealer, vulnerability: Some(run.vulnerability.unwrap_or(Vulnerability::None)), hands: hands.clone(), auction: run.auction[..i].to_vec(), ..Default::default() };
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game::computer_call(env, &st, &board, seat)));
        let (native, why) = match r {
            Ok((b, w)) => (Some(b), w),
            Err(_) => (None, "engine error".to_string()),
        };
        let ok = native.as_ref().is_some_and(|n| same_call(actual, n));
        if !ok {
            misses += 1;
        }
        out += &format!("{:>3}  {:<4}  {:<4}  {:<13}  {:<7}  {:<6}{}  {}\n", i + 1, seat_to_char(seat), if seat_is_ns(seat) { "NS" } else { "EW" }, if seat_is_ns(seat) { &ns } else { &ew }, call_text(actual), native.as_ref().map(call_text).unwrap_or_else(|| "-".into()), if ok { " ok" } else { " X " }, why);
    }
    out += &format!("{misses} of {} calls diverged from the native bidder.\n", run.auction.len());
    out
}

fn seat_names(c: &[bool; 4]) -> String {
    (0..4u8).filter(|&s| c[s as usize]).map(|s| seat_to_char(s).to_string()).collect::<Vec<_>>().join(", ")
}

fn hand_lines(cards: &[Card], played: &[Card]) -> Vec<String> {
    (0..4u8)
        .map(|su| {
            let mut v: Vec<Card> = cards.iter().copied().filter(|c| c.suit == su && !played.contains(c)).collect();
            v.sort_by_key(|c| c.rank);
            let t: String = if v.is_empty() { "-".into() } else { v.iter().map(|c| rank_to_char(c.rank)).collect() };
            format!("{} {}", SUIT_SYM[su as usize], t)
        })
        .collect()
}

fn wseat(name: String, lines: Vec<String>, mine: bool, turn: bool) -> WSeat {
    let (mut suits, mut ranks, mut cols) = (vec![], vec![], vec![]);
    for l in &lines {
        let (sym, rest) = l.split_once(' ').unwrap_or(("", l.as_str()));
        let col = SUIT_SYM.iter().take(4).position(|s| *s == sym).map_or(0xe8eef4, |i| crate::suittext::dark_rgb(i));
        suits.push(sym.to_string());
        ranks.push(rest.to_string());
        cols.push(rgb(col));
    }
    WSeat { name: name.into(), lines: strs(lines), suits: strs(suits), ranks: strs(ranks), cols: ModelRc::new(VecModel::from(cols)), mine, turn }
}

fn strs(v: Vec<String>) -> ModelRc<slint::SharedString> {
    ModelRc::new(VecModel::from(v.into_iter().map(slint::SharedString::from).collect::<Vec<_>>()))
}

fn play_data(wi: &Wi, line: &Line) -> WData {
    let c = line.contract;
    let need = c.target_tricks();
    let to_play = line.to_play();
    let dd = if wi.last_trick.is_some() { None } else { line.dd() };
    let (decl, defs) = line.tricks_won();
    let tno = line.start / 4 + 1;
    let rec_txt = match wi.recorded {
        Some((s, cd)) => format!("the record played {} {}", seat_to_char(s), card_text(cd)),
        None => "end of the record".into(),
    };
    let start_dd = line.start_dd.map(|v| v.to_string()).unwrap_or_else(|| "?".into());
    let head = format!(
        "{} by {} \u{2014} line from trick {tno} ({rec_txt}). You play {}; other hands: {}. Double dummy at that point: declarer {start_dd} (needs {need}){}.",
        c.to_str(),
        seat_to_char(c.declarer),
        seat_names(&line.controlled),
        if line.others == BIQ { "the computer" } else { "double dummy" },
        wi.rec_decl.map(|r| format!("; the record made {r}")).unwrap_or_default()
    );
    let mut played: [Vec<Card>; 4] = Default::default();
    for t in &line.tricks {
        for (i, cd) in t.cards.iter().enumerate() {
            played[(t.leader as usize + i) % 4].push(*cd);
        }
    }
    let user_turn = wi.last_trick.is_none() && !wi.busy && line.user_to_play();
    let seats: Vec<WSeat> = (0..4u8)
        .map(|s| wseat(format!("{}{}", ["North", "East", "South", "West"][s as usize], if line.controlled[s as usize] { " (you)" } else { "" }), hand_lines(&line.hands13[s as usize], &played[s as usize]), line.controlled[s as usize], user_turn && to_play == Some(s)))
        .collect();
    let t = wi.last_trick.clone().or_else(|| line.tricks.last().filter(|t| t.cards.len() < 4).cloned());
    let (mut trick, mut tcol) = (vec![String::new(); 4], vec![rgb(0xe8eef4); 4]);
    let label = match &t {
        None => {
            let n = line.tricks.iter().filter(|x| x.cards.len() == 4).count() + 1;
            if line.finished() { "Complete".to_string() } else { format!("Trick {} (lead)", n.min(13)) }
        }
        Some(t) => {
            let n = line.tricks.iter().position(|x| x == t).map(|i| i + 1).unwrap_or(line.tricks.len());
            for (i, cd) in t.cards.iter().enumerate() {
                let seat = (t.leader as usize + i) % 4;
                let k = line.tricks.iter().take_while(|x| *x != t).map(|x| x.cards.len()).sum::<usize>() + i;
                let tag = match line.played.get(k).map(|p| p.2) {
                    Some(Who::You) => "you",
                    Some(Who::Biq) => "comp.",
                    Some(Who::Dd) => "DD",
                    Some(Who::Record) => "record",
                    None => "",
                };
                trick[seat] = format!("{} {}", card_text(*cd), tag);
                tcol[seat] = rgb(crate::suittext::dark_rgb(cd.suit as usize));
            }
            format!("Trick {n}{}", t.winner.filter(|_| t.cards.len() == 4).map(|w| format!(" \u{2014} won by {}", seat_to_char(w))).unwrap_or_default())
        }
    };
    let status = if line.finished() {
        let mut cmp = vec![];
        if let Some(v) = line.start_dd {
            cmp.push(format!("double dummy at the branch {v}"));
        }
        if let Some(r) = wi.rec_decl {
            cmp.push(format!("the record {r}"));
        }
        format!("This line: declarer {decl} tricks, {}. {}Undo or Restart to try another way.", verdict(&c, decl), if cmp.is_empty() { String::new() } else { format!("({}.) ", cmp.join("; ")) })
    } else if wi.auto {
        "Playing the rest double dummy (every hand's best card) ...".to_string()
    } else if wi.busy {
        format!("{} is choosing {}'s card ...", if line.others == BIQ { "The computer" } else { "The solver" }, to_play.map(seat_to_char).unwrap_or('?'))
    } else if user_turn {
        let now = line.declarer_dd().map(|v| v.to_string()).unwrap_or_else(|| "?".into());
        format!("Your turn: {} to play. Click a card. Numbers = tricks for your side if you play that card, double dummy (green best, red gives tricks away). Declarer can take {now} from here (needs {need}). Tricks so far: declarer {decl}, defence {defs}.", to_play.map(seat_to_char).unwrap_or('?'))
    } else if !wi.msg.is_empty() {
        wi.msg.clone()
    } else {
        format!("Tricks so far: declarer {decl}, defence {defs}.")
    };
    let mut log = vec![];
    let mut k = 0;
    for (i, tr) in line.tricks.iter().enumerate() {
        let mut cells = vec![];
        for (j, cd) in tr.cards.iter().enumerate() {
            let seat = (tr.leader as usize + j) % 4;
            let t = format!("{}{}{}", seat_to_char(seat as Seat), card_text(*cd), if k >= line.start { "*" } else { "" });
            cells.push(t);
            k += 1;
        }
        if i + 1 >= tno {
            log.push(format!("{}: {}", i + 1, cells.join("  ")));
        }
    }
    let mut buttons = vec![];
    if user_turn {
        if let (Some(seat), Some((dseat, tr))) = (to_play, dd.as_ref()) {
            if *dseat == seat {
                let top = tr.iter().map(|(_, v)| *v).max().unwrap_or(0);
                let mut legal = line.legal(None);
                legal.sort_by_key(|c| (c.suit, c.rank));
                for cd in legal {
                    let v = tr.iter().find(|(k, _)| *k == cd).map(|(_, v)| *v);
                    buttons.push(WBtn { text: card_text(cd).into(), color: rgb(crate::suittext::dark_rgb(cd.suit as usize)), note: v.map(|v| v.to_string()).unwrap_or_default().into(), notecol: rgb(if v == Some(top) { 0x7ad17a } else { 0xff7b72 }), id: cd.code52() as i32 });
                }
            }
        }
    }
    WData {
        title: format!("Try another card \u{2014} {}", wi.title).into(),
        head: head.into(),
        trick_label: label.into(),
        trick: strs(trick),
        trick_col: ModelRc::new(VecModel::from(tcol)),
        status: status.into(),
        log: strs(log),
        seats: ModelRc::new(VecModel::from(seats)),
        buttons: ModelRc::new(VecModel::from(buttons)),
        buttons_title: if user_turn { "Your cards (click one); the number is the tricks for your side double dummy".into() } else { "".into() },
        others: format!("Other hands: {}", if line.others == BIQ { "computer" } else { "double dummy" }).into(),
        auto: if wi.auto { "Stop".into() } else { "Play the rest double dummy".into() },
        can_undo: line.played[line.start..].iter().any(|p| p.2 == Who::You),
        can_auto: !line.finished(),
        can_play_out: false,
        busy: wi.busy,
        bid_mode: false,
    }
}

fn bid_data(wi: &Wi, b: &BidLine) -> WData {
    let to_call = b.to_call();
    let user_turn = !wi.busy && b.user_to_call();
    let rec = wi.rec_res.clone();
    let rc = rec.as_ref().and_then(|r| r.contract);
    let mut rec_txt = format!("At the table: {}", contract_text(rc.as_ref()));
    if let (Some(d), Some(_)) = (wi.rec_decl_b, rc) {
        rec_txt += &format!(", made {d} tricks");
    }
    if let (Some(t), Some(_)) = (rec.as_ref().and_then(|r| r.tricks), rc) {
        rec_txt += &format!(" (double dummy {t})");
    }
    let vul = b.vulnerability.map(|v| v.value()).unwrap_or("None");
    let branch = b.start;
    let bseat = ((b.dealer as usize + branch) % 4) as Seat;
    let rec_call = b.record.get(branch).map(call_text).unwrap_or_else(|| "\u{2014}".into());
    let hint = wi.hint.as_ref().map(|(x, why)| format!(" The computer would call {} here{}", call_text(x), if why.is_empty() { ".".into() } else { format!(": {why}") })).unwrap_or_default();
    let head = format!(
        "Dealer {}, vulnerable: {vul}. Systems: N/S {}, E/W {}. {rec_txt}. Branch: {}'s call in round {} (the table: {rec_call}). You call for {}; the computer for the others.{hint}",
        seat_to_char(b.dealer),
        b.system_for(NORTH),
        b.system_for(EAST),
        seat_to_char(bseat),
        branch / 4 + 1,
        seat_names(&b.controlled)
    );
    let seats: Vec<WSeat> = (0..4u8)
        .map(|s| {
            let lines = if b.controlled[s as usize] { hand_lines(&b.hands[s as usize], &[]) } else { vec![] };
            wseat(format!("{}{}", ["North", "East", "South", "West"][s as usize], if b.controlled[s as usize] { " (you)" } else { "" }), lines, b.controlled[s as usize], to_call == Some(s) && user_turn)
        })
        .collect();
    let mut cells: Vec<String> = vec![String::new(); [WEST, NORTH, EAST, SOUTH].iter().position(|s| *s == b.dealer).unwrap_or(0)];
    for c in &b.calls {
        cells.push(format!("{}{}", call_text(&c.bid), match c.who {
            Who::You => "*",
            Who::Biq => "+",
            _ => "",
        }));
    }
    if to_call.is_some() {
        cells.push("?".into());
    }
    let mut log = vec![format!("{:<8}{:<8}{:<8}{:<8}", "West", "North", "East", "South")];
    for r in cells.chunks(4) {
        log.push(r.iter().map(|c| format!("{c:<8}")).collect::<String>());
    }
    log.push("(* = yours, + = the computer's, the rest is the table's)".into());
    for c in b.calls.iter().skip(b.start).filter(|c| c.who == Who::Biq) {
        log.push(format!("{} {}: {}", seat_to_char(c.seat), call_text(&c.bid), if c.why.is_empty() { "(no reason given)" } else { &c.why }));
    }
    let res = b.result();
    let status = if let Some(r) = &res {
        let new_txt = match &r.contract {
            None => "passed out (0)".to_string(),
            Some(c) => match r.tricks {
                Some(t) => {
                    let need = c.target_tricks();
                    let v = if t == need { "made".to_string() } else if t > need { format!("+{}", t - need) } else { format!("down {}", need - t) };
                    format!("{}: double dummy {t} tricks, {v} ({:+} N/S)", c.to_str(), r.ns.unwrap_or(0))
                }
                None => c.to_str(),
            },
        };
        let side_ns = (0..4u8).find(|s| b.controlled[*s as usize]).map(seat_is_ns).unwrap_or(true);
        let cmp = match (rec.as_ref().and_then(|x| x.ns), r.ns) {
            (Some(o), Some(n)) => {
                let d = n - o;
                let imps = scoring::diff_to_imps(if side_ns { d } else { -d });
                format!(" The table's {} scored the same way: {o:+} N/S. Your auction: {imps:+} IMP for your side (both double dummy).", contract_text(rc.as_ref()))
            }
            _ => String::new(),
        };
        format!("Final contract: {new_txt}.{cmp} Undo, Restart or pick another call to try again.")
    } else if wi.busy {
        format!("The computer is choosing {}'s call ...", to_call.map(seat_to_char).unwrap_or('?'))
    } else if user_turn {
        format!("Your call for {}. Pick it below.", to_call.map(seat_to_char).unwrap_or('?'))
    } else if !wi.msg.is_empty() {
        wi.msg.clone()
    } else {
        String::new()
    };
    let mut buttons = vec![];
    if user_turn {
        for (i, x) in b.legal().iter().enumerate() {
            let (col, text) = if x.is_pass {
                (0xe8eef4, "Pass".to_string())
            } else if x.is_double {
                (0xff7b72, "X".into())
            } else if x.is_redouble {
                (0x58a6ff, "XX".into())
            } else {
                let su = x.suit.unwrap_or(NOTRUMP);
                (if su == NOTRUMP { 0xe8eef4 } else { crate::suittext::dark_rgb(su as usize) }, format!("{}{}", x.level, SUIT_SYM[su as usize]))
            };
            buttons.push(WBtn { text: text.into(), color: rgb(col), note: "".into(), notecol: rgb(0), id: i as i32 });
        }
    }
    let (step_no, steps_n) = wi.bargs.as_ref().map(|(_, s, c)| (c + 1, s.len())).unwrap_or((1, 1));
    WData {
        title: format!("Try another call \u{2014} {}", wi.title).into(),
        head: head.into(),
        trick_label: "".into(),
        trick: strs(vec![String::new(); 4]),
        trick_col: ModelRc::new(VecModel::from(vec![rgb(0xe8eef4); 4])),
        status: status.into(),
        log: strs(log),
        seats: ModelRc::new(VecModel::from(seats)),
        buttons: ModelRc::new(VecModel::from(buttons)),
        buttons_title: if user_turn { "Your call".into() } else { "".into() },
        others: format!("Branch: your call {step_no} of {steps_n}").into(),
        auto: "".into(),
        can_undo: b.calls[b.start..].iter().any(|c| c.who == Who::You),
        can_auto: false,
        can_play_out: res.as_ref().is_some_and(|r| r.contract.is_some()),
        busy: wi.busy,
        bid_mode: true,
    }
}
