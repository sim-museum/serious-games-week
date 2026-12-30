// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::analysis::{self, Carding, Read};
use crate::{Ctl, State};
use biq_core::game::{self, Actor, Phase};
use biq_core::models::*;
use biq_core::play::signals;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    Attitude,
    Count,
    TrumpEcho,
    Smith,
    Discard,
    SuitPrefDiscard,
    RuffLead,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Warn {
    pub moment: Moment,
    pub card: Card,
    pub says: String,
    pub truth: String,
    pub rule: String,
    pub better: Vec<Card>,
}

pub const TITLE: &str = "A misleading signal?";
pub const PLAY: &str = "Play it anyway";
pub const OTHER: &str = "Choose another card";
pub const TICK: &str = "Do not warn me again";

fn cap(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

impl Warn {
    pub fn text(&self) -> String {
        let alts: Vec<String> = self.better.iter().take(3).map(|c| card_name(*c)).collect();
        let alts = match alts.len() {
            0 => String::new(),
            1 => alts[0].clone(),
            n => format!("{} or {}", alts[..n - 1].join(", "), alts[n - 1]),
        };
        let last = if alts.is_empty() { "None of your other cards would say it truly here.".to_string() } else { format!("{} would tell partner the truth.", cap(&alts)) };
        format!(
            "{} tells partner {} ({}).\nYour hand says otherwise: {}.\n{last} The analysis will mark this card \"false\".",
            cap(&card_name(self.card)),
            self.says,
            self.rule,
            self.truth,
        )
    }
}

const SUIT_NAMES: [&str; 4] = ["spades", "hearts", "diamonds", "clubs"];
const HONOUR_NAMES: [&str; 5] = ["ace", "king", "queen", "jack", "ten"];

fn suit_name(s: Suit) -> &'static str {
    SUIT_NAMES[s.min(3) as usize]
}

pub fn card_name(c: Card) -> String {
    let r = if (c.rank as usize) < HONOUR_NAMES.len() { HONOUR_NAMES[c.rank as usize].to_string() } else { (14 - c.rank as i32).to_string() };
    format!("the {r} of {}", suit_name(c.suit))
}

fn honours_text(cs: &[Card]) -> String {
    let mut h: Vec<&Card> = cs.iter().filter(|c| (c.rank as i32) <= signals::HONOUR).collect();
    h.sort_by_key(|c| c.rank);
    let names: Vec<String> = h.iter().map(|c| format!("the {}", HONOUR_NAMES[c.rank as usize])).collect();
    match names.len() {
        0 => String::new(),
        1 => names[0].clone(),
        n => format!("{} and {}", names[..n - 1].join(", "), names[n - 1]),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Lowest,
    Highest,
    Middle,
}

fn end_of(c: Card, holding: &[Card], spots_only: bool) -> End {
    let mut r: Vec<Rank> = holding.iter().filter(|x| x.suit == c.suit).map(|x| x.rank).collect();
    if spots_only {
        let s: Vec<Rank> = r.iter().copied().filter(|&x| x > 4).collect();
        if !s.is_empty() {
            r = s;
        }
    }
    if Some(&c.rank) == r.iter().max() {
        End::Lowest
    } else if Some(&c.rank) == r.iter().min() {
        End::Highest
    } else {
        End::Middle
    }
}

pub fn check(board: &BoardState, seat: Seat, card: Card, carding: &dyn Fn(Seat) -> Carding, human: bool) -> Option<Warn> {
    if !human {
        return None;
    }
    let contract = board.contract?;
    if seat_is_ns(seat) == seat_is_ns(contract.declarer) {
        return None;
    }
    let trump = (contract.suit != NOTRUMP).then_some(contract.suit);
    let hand: Vec<Card> = board.hand(seat)?.cards.clone();
    let cur: &[Card] = board.current_trick.as_ref().map(|t| t.cards.as_slice()).unwrap_or(&[]);
    let lead = cur.first().map(|c| c.suit);
    let legal = game::legal_cards(&hand, lead);
    if legal.len() <= 1 || !legal.contains(&card) {
        return None;
    }
    let read = |c: Card| analysis::pending_read(board, contract.declarer, trump, carding, seat, c);
    let r = read(card)?;
    if r.honest != Some(false) {
        return None;
    }
    let mut better: Vec<Card> = r.expected.filter(|e| legal.contains(e)).into_iter().collect();
    for c in legal.iter().copied() {
        if c != card && !better.contains(&c) && read(c).is_some_and(|x| x.honest == Some(true)) {
            better.push(c);
        }
    }
    let (moment, says, truth, rule) = words(board, seat, &r, &hand, trump, &carding(seat), cur);
    Some(Warn { moment, card, says, truth, rule, better })
}

fn words(board: &BoardState, seat: Seat, r: &Read, hand: &[Card], trump: Option<Suit>, cfg: &Carding, cur: &[Card]) -> (Moment, String, String, String) {
    let card = r.card;
    let holding = |s: Suit| -> Vec<Card> { hand.iter().filter(|c| c.suit == s).copied().collect() };
    let suit = suit_name(card.suit);
    let sp = |target: Suit, other: Suit| -> (String, String) {
        let (ht, ho) = (holding(target), holding(other));
        let hon = |h: &[Card]| {
            let t = honours_text(h);
            if t.is_empty() { "no honour".to_string() } else { t }
        };
        (format!("{} rather than {}", suit_name(target), suit_name(other)), format!("your honours favour {} ({}) over {} ({})", suit_name(other), hon(&ho), suit_name(target), hon(&ht)))
    };
    let is_trump = Some(card.suit) == trump;
    match r.kind {
        "att" | "cnt" if is_trump => {
            let n = holding(card.suit).len();
            let odd = n % 2 == 1;
            let rule = if cfg.count_reverse { "upside-down trump echo: low then high shows an odd number of trumps" } else { "trump echo: high then low shows an odd number of trumps" };
            let says = match end_of(card, hand, false) {
                End::Middle => "nothing clear about your trumps: it is neither your highest nor your lowest trump".to_string(),
                e => {
                    let shows_odd = (e == End::Highest) != cfg.count_reverse;
                    format!("that you hold an {} number of trumps", if shows_odd { "odd" } else { "even" })
                }
            };
            (Moment::TrumpEcho, says, format!("you hold {n} trumps, an {} number", if odd { "odd" } else { "even" }), rule.into())
        }
        "att" => {
            let enc = (end_of(card, hand, true) != End::Lowest) != cfg.udca;
            let says = if enc { "that you like the suit and want it continued" } else { "that you do not want the suit continued" };
            let ranks: Vec<i32> = holding(card.suit).iter().map(|c| c.rank as i32).collect();
            let like = signals::attitude_like(cur.first().map(|c| c.rank as i32), &ranks, trump.is_some());
            let h = honours_text(&holding(card.suit));
            let truth = match (like, h.is_empty()) {
                (true, false) => format!("with {h} you would like partner to go on with the suit"),
                (true, true) => "your holding would like partner to go on with the suit".to_string(),
                _ => "you hold nothing in the suit that helps partner's lead".to_string(),
            };
            let rule = if cfg.udca { "upside-down attitude: a low card encourages" } else { "standard attitude: a high card encourages" };
            (Moment::Attitude, says.into(), truth, rule.into())
        }
        "cnt" => {
            let n = holding(card.suit).len();
            let even = n % 2 == 0;
            let shows_even = (end_of(card, hand, true) != End::Lowest) != cfg.udca;
            let says = format!("that you hold an {} number of cards in the suit", if shows_even { "even" } else { "odd" });
            let truth = if shows_even == even {
                "partner needs no count here (the ace and king of the suit are in view), so your lowest card is the normal play".to_string()
            } else {
                format!("you hold {n} cards in the suit, an {} number", if even { "even" } else { "odd" })
            };
            let rule = if cfg.udca { "upside-down count: low then high shows an even number" } else { "standard count: high then low shows an even number" };
            (Moment::Count, says, truth, rule.into())
        }
        "smith" => {
            let ls = board.tricks.first().and_then(|t| t.cards.first()).map(|c| c.suit).unwrap_or(card.suit);
            let leader0 = board.tricks.first().map(|t| t.leader);
            let rev = cfg.smith == 2 && leader0 == Some(seat);
            let lh = holding(ls);
            let says = match end_of(card, hand, true) {
                End::Middle => format!("nothing clear about the opening lead in {}", suit_name(ls)),
                e => {
                    let likes = (e == End::Highest) != rev;
                    if likes { format!("that you like the opening lead in {} and want it continued", suit_name(ls)) } else { format!("that you do not want the opening lead's suit, {}, continued", suit_name(ls)) }
                }
            };
            let like = lh.len() >= 3 || lh.iter().any(|c| (c.rank as i32) <= signals::HONOUR);
            let h = honours_text(&lh);
            let truth = match (like, h.is_empty()) {
                (true, false) => format!("with {h} of {} you would like the lead continued", suit_name(ls)),
                (true, true) => format!("with {} {} left you would like the lead continued", lh.len(), suit_name(ls)),
                _ => format!("your {} do not call for the lead to be continued", suit_name(ls)),
            };
            let rule = if rev { "reverse Smith echo for the opening leader: a low card likes the lead" } else { "Smith echo: a high card on declarer's first suit likes the opening lead" };
            (Moment::Smith, says, truth, rule.into())
        }
        "dsc" if r.tag == "sp" => {
            let cands: Vec<Suit> = (0..4u8).filter(|&s| s != card.suit && Some(s) != trump).collect();
            let live = analysis::live_ranks_of_suit(board, card.suit, board.tricks.len(), cur);
            let hi = analysis::is_high(card, &live);
            let (target, other) = if hi { (cands[0], cands[1]) } else { (cands[1], cands[0]) };
            let (want, truth) = sp(target, other);
            (Moment::SuitPrefDiscard, format!("that you want {want}"), truth, "suit-preference discards: a high card asks for the higher-ranking of the other two suits".into())
        }
        "dsc" => {
            let h = holding(card.suit);
            let says = match end_of(card, hand, true) {
                End::Middle => format!("nothing clear about {suit}: it is neither your highest nor your lowest spot card there"),
                e => {
                    let asks = (e == End::Highest) != cfg.udca;
                    if asks { format!("that you want {suit}") } else { format!("that you do not want {suit}") }
                }
            };
            let hon = honours_text(&h);
            let truth = if hon.is_empty() { format!("you hold no honour in {suit}") } else { format!("you hold {hon} of {suit}") };
            let rule = if cfg.udca { "upside-down attitude discards: a low card asks for the suit" } else { "attitude discards: a high card asks for the suit" };
            (Moment::Discard, says, truth, rule.into())
        }
        _ => {
            let cands: Vec<Suit> = (0..4u8).filter(|&s| s != card.suit && Some(s) != trump).collect();
            let live = analysis::live_ranks_of_suit(board, card.suit, board.tricks.len(), &[]);
            let hi = analysis::is_high(card, &live);
            let (target, other) = if hi { (cands[0], cands[1]) } else { (cands[1], cands[0]) };
            let (want, truth) = sp(target, other);
            (Moment::RuffLead, format!("to return {want} after the ruff"), truth, "suit preference: a high card asks for the higher-ranking suit".into())
        }
    }
}

thread_local! {
    static PENDING: RefCell<Option<(u64, u8)>> = const { RefCell::new(None) };
}

pub fn is_open() -> bool {
    PENDING.with(|p| p.borrow().is_some())
}

pub fn warning_now(s: &State, code: u8) -> Option<Warn> {
    if !s.pf.extra.sig_warn || std::env::var("BIQ_SIGNAL_WARN").ok().as_deref() == Some("0") {
        return None;
    }
    let g = s.game.as_ref()?;
    if g.phase != Phase::Play {
        return None;
    }
    let Actor::Human(seat) = g.actor() else { return None };
    let carding = crate::analysis_ui::table_carding(s);
    check(&g.board, seat, Card::from_code52(code), &carding, true)
}

impl Ctl {
    pub fn sigwarn_gate(&self, code: u8) -> bool {
        let (epoch, w) = {
            let mut s = self.shared.lock().unwrap();
            let Some(w) = warning_now(&s, code) else { return false };
            s.pad.ptr = Some((crate::pad::Ctx::Blunder, 602));
            (s.epoch, w)
        };
        PENDING.with(|p| *p.borrow_mut() = Some((epoch, code)));
        if let Some(win) = self.win.upgrade() {
            win.set_bl_title(TITLE.into());
            win.set_bl_text(w.text().into());
            win.set_bl_btn0(PLAY.into());
            win.set_bl_btn2(OTHER.into());
            win.set_bl_tick(TICK.into());
            win.set_bl_tick_on(false);
            win.set_bl_sim(false);
            win.set_bl_open(true);
        }
        self.show();
        true
    }

    pub fn sigwarn_act(&self, which: i32) -> bool {
        let Some((epoch, code)) = PENDING.with(|p| p.borrow_mut().take()) else { return false };
        let mut never = false;
        if let Some(w) = self.win.upgrade() {
            never = w.get_bl_tick_on();
            w.set_bl_open(false);
            w.set_bl_btn0("Hint".into());
            w.set_bl_btn2("".into());
            w.set_bl_tick("".into());
            w.set_bl_tick_on(false);
            w.invoke_focus_host();
        }
        if never {
            self.prefs_change(&[("sig_warn", "false".to_string())]);
        }
        let same = self.shared.lock().unwrap().epoch == epoch;
        if which == 0 && same {
            self.human_card_checked(code);
        } else {
            self.show();
        }
        true
    }
}

