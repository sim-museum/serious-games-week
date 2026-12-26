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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{carding_preset, signal_reads, BiqSignals, SigCtx, AS_BIQ_PLAYS, CARDING_NAMES};

    const S: Seat = SOUTH;

    fn c(s: &str) -> Card {
        Card::from_str(s).unwrap()
    }

    fn cfg(name: &'static str) -> impl Fn(Seat) -> Carding {
        move |_| carding_preset(name, BiqSignals { udca: false, signalling: true }, 0)
    }

    fn board(south: &str, strain: Suit, declarer: Seat, tricks: &[(Seat, &str)], cur: (Seat, &str)) -> BoardState {
        let mut b = BoardState { contract: Some(Contract { level: 4, suit: strain, doubled: false, redoubled: false, declarer }), ..Default::default() };
        b.hands[S as usize] = Hand::from_pbn(south);
        let cards = |t: &str| t.split_whitespace().map(c).collect::<Vec<Card>>();
        b.tricks = tricks.iter().map(|(l, t)| Trick { cards: cards(t), leader: *l, winner: None }).collect();
        b.current_trick = Some(Trick { cards: cards(cur.1), leader: cur.0, winner: None });
        b
    }

    fn warn(b: &BoardState, card: &str, f: &dyn Fn(Seat) -> Carding) -> Option<Warn> {
        check(b, S, c(card), f, true)
    }

    #[test]
    fn attitude_weak_suit_high_spot() {
        let std = cfg("Standard");
        let b = board("973.KT5.J865.QT9", HEARTS, WEST, &[], (NORTH, "SK S5"));
        let w = warn(&b, "S9", &std).expect("the 9 encourages from a weak suit: warned");
        assert_eq!(w.moment, Moment::Attitude);
        assert_eq!(w.better, vec![c("S3")]);
        let t = w.text();
        assert!(t.contains("9 of spades") && t.contains("like the suit") && t.contains("nothing in the suit") && t.contains("3 of spades") && t.contains("\"false\""), "{t}");
        assert!(warn(&b, "S7", &std).is_some(), "the 7 is not the lowest: it encourages too");
        assert!(warn(&b, "S3", &std).is_none(), "the 3 discourages: true");
        let ud = cfg("Upside-down");
        assert!(warn(&b, "S3", &ud).is_some() && warn(&b, "S9", &ud).is_none());
    }

    #[test]
    fn attitude() {
        let std = cfg("Standard");
        let b = board("K82.T95.J865.QT9", HEARTS, WEST, &[], (NORTH, "SA S5"));
        let w = warn(&b, "S2", &std).expect("the 2 discourages with the king: warned");
        assert_eq!(w.better, vec![c("S8")]);
        assert!(w.text().contains("2 of spades") && w.text().contains("the king"), "{}", w.text());
        assert!(warn(&b, "S8", &std).is_none());
        assert!(warn(&b, "SK", &std).is_none(), "an honour is not read");
        let last = board("2...", HEARTS, WEST, &[], (NORTH, "SA S5"));
        assert!(warn(&last, "S2", &std).is_none(), "forced");
        let single = board("2.KT5.J865.QT94", HEARTS, WEST, &[], (NORTH, "SA S5"));
        assert!(warn(&single, "S2", &std).is_none(), "singleton");
        let b2 = board("K93.T95.J865.QT9", HEARTS, WEST, &[], (NORTH, "S8 S2"));
        assert!(warn(&b2, "S3", &std).is_none() && warn(&b2, "S9", &std).is_none(), "a card that could win");
        let b3 = board("K82.T95.J865.QT9", HEARTS, WEST, &[(NORTH, "S3 S5 S4 S6")], (NORTH, "SA S7"));
        assert!(warn(&b3, "S2", &std).is_none(), "second round");
        assert!(check(&b, S, c("S2"), &std, false).is_none(), "the computer's card");
        let decl = board("K82.T95.J865.QT9", HEARTS, SOUTH, &[], (WEST, "SA S5"));
        assert!(warn(&decl, "S2", &std).is_none(), "declarer");
        let off = |_| carding_preset(AS_BIQ_PLAYS, BiqSignals { udca: false, signalling: false }, 0);
        assert!(warn(&b, "S2", &off).is_none(), "signals off");
    }

    #[test]
    fn count() {
        let std = cfg("Standard");
        let b = board("K82.T95.8632.QT9", NOTRUMP, EAST, &[], (EAST, "DQ"));
        let w = warn(&b, "D2", &std).expect("the 2 shows odd with four: warned");
        assert_eq!(w.moment, Moment::Count);
        assert_eq!(w.better[0], c("D8"));
        assert!(w.text().contains("4 cards"), "{}", w.text());
        assert!(warn(&b, "D8", &std).is_none() && warn(&b, "D6", &std).is_none());
        let ud = cfg("Upside-down");
        assert!(warn(&b, "D2", &ud).is_none() && warn(&b, "D8", &ud).is_some(), "upside-down count");
        let b3 = board("K82.T95.832.QT9J", NOTRUMP, EAST, &[], (EAST, "DQ"));
        assert!(warn(&b3, "D2", &std).is_none() && warn(&b3, "D8", &std).is_some());
        let mut nc = b.clone();
        nc.hands[WEST as usize] = Hand::from_pbn("AJ.AK.AK7.AK8765");
        let w = warn(&nc, "D8", &std).expect("a high card when no count is needed: warned");
        assert!(w.text().contains("needs no count"), "{}", w.text());
        assert!(warn(&nc, "D2", &std).is_none());
    }

    #[test]
    fn trump_echo() {
        let std = cfg("Standard");
        let b = board("952.KT5.J865.QT9", SPADES, WEST, &[], (WEST, "SA S3 S4"));
        let w = warn(&b, "S2", &std).expect("the 2 shows even with three: warned");
        assert_eq!(w.moment, Moment::TrumpEcho);
        assert!(warn(&b, "S9", &std).is_none());
    }

    #[test]
    fn discards() {
        let std = cfg("Standard");
        let b = board("84..963.K72", SPADES, WEST, &[], (NORTH, "HK H2"));
        let w = warn(&b, "C2", &std).expect("the 2 of clubs denies the king: warned");
        assert_eq!(w.moment, Moment::Discard);
        assert_eq!(w.better[0], c("C7"));
        assert!(warn(&b, "C7", &std).is_none() && warn(&b, "D3", &std).is_none());
        assert!(warn(&b, "D9", &std).is_some() && warn(&b, "D6", &std).is_some(), "a diamond above the 3 asks for diamonds");
        assert!(warn(&b, "S4", &std).is_none(), "a ruff");
        let lav = cfg("Std + Lavinthal");
        let w = warn(&b, "D9", &lav).expect("suit preference for hearts: warned");
        assert_eq!(w.moment, Moment::SuitPrefDiscard);
        assert!(warn(&b, "D3", &lav).is_none());
    }

    #[test]
    fn ruff_lead() {
        let std = cfg("Standard");
        let shown = [(SOUTH, "DA D3 H2 D4")];
        let b = board("8.75.962.A8743", SPADES, WEST, &shown, (SOUTH, ""));
        let w = warn(&b, "D9", &std).expect("the 9 asks for hearts: warned");
        assert_eq!(w.moment, Moment::RuffLead);
        assert!(w.better.contains(&c("D2")));
        assert!(warn(&b, "D2", &std).is_none());
        let b2 = board("8.75.962.A8743", SPADES, WEST, &[(SOUTH, "DA D3 H2 D4"), (WEST, "SA H3 S2 S3")], (SOUTH, ""));
        assert!(warn(&b2, "D9", &std).is_none(), "partner has no trump");
        let nt = board("8.75.962.A8743", NOTRUMP, WEST, &shown, (SOUTH, ""));
        assert!(warn(&nt, "D9", &std).is_none(), "no-trump");
    }

    #[test]
    fn smith_echo() {
        let smith = |_| carding_preset("Standard", BiqSignals { udca: false, signalling: true }, 1);
        let b = board("T42.KJ8.863.Q97", NOTRUMP, EAST, &[(SOUTH, "H5 H2 H4 HA")], (EAST, "DQ"));
        let w = warn(&b, "D3", &smith).expect("the 3 says the hearts are not wanted: warned");
        assert_eq!(w.moment, Moment::Smith);
        assert!(warn(&b, "D8", &smith).is_none());
    }

    #[test]
    fn plain_words() {
        let b = board("K82.T95.J865.QT9", HEARTS, WEST, &[], (NORTH, "SA S5"));
        let t = warn(&b, "S2", &cfg("Standard")).unwrap().text();
        for bad in ["LAN", "Lavinthal", "UDCA", "biq"] {
            assert!(!t.contains(bad), "{t}");
        }
        assert_eq!(card_name(c("HT")), "the ten of hearts");
    }

    fn next(seed: &mut u64) -> u64 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed
    }

    fn to_play(b: &BoardState) -> Seat {
        match &b.current_trick {
            Some(t) if !t.cards.is_empty() => (t.leader + t.cards.len() as u8) % 4,
            _ => b.tricks.last().and_then(|t| t.winner).unwrap_or((b.contract.unwrap().declarer + 1) % 4),
        }
    }

    fn play(b: &mut BoardState, seat: Seat, card: Card, trump: Option<Suit>) -> bool {
        let h = b.hands[seat as usize].as_mut().unwrap();
        h.cards.retain(|x| *x != card);
        let mut t = b.current_trick.take().filter(|t| !t.cards.is_empty()).unwrap_or(Trick { cards: vec![], leader: seat, winner: None });
        t.cards.push(card);
        if t.cards.len() == 4 {
            let w = biq_core::play::signal_read::winner_pos(&t.cards, trump).unwrap();
            t.winner = Some((t.leader + w as u8) % 4);
            b.tricks.push(t);
            true
        } else {
            b.current_trick = Some(t);
            false
        }
    }

    fn false_label(b: &BoardState, carding: &dyn Fn(Seat) -> Carding, seat: Seat, ti: usize, card: Card) -> bool {
        let c = b.contract.unwrap();
        let trump = (c.suit != NOTRUMP).then_some(c.suit);
        let vis = [true; 4];
        let sc = SigCtx { board: b, declarer: c.declarer, trump, carding, visible: &vis };
        signal_reads(&sc).iter().any(|r| r.seat == seat && r.trick == ti as i64 && r.card == card && r.honest == Some(false))
    }

    #[test]
    fn box_and_analysis_agree() {
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let (mut boxes, mut judged, mut excused) = (0, 0, 0);
        for deal in 0..600 {
            let mut deck: Vec<Card> = (0..52u8).map(Card::from_code52).collect();
            for i in (1..52).rev() {
                let j = (next(&mut seed) % (i as u64 + 1)) as usize;
                deck.swap(i, j);
            }
            let strain = (next(&mut seed) % 5) as Suit;
            let strain = if strain == 4 { NOTRUMP } else { strain };
            let declarer = (next(&mut seed) % 4) as Seat;
            let mut b = BoardState { contract: Some(Contract { level: 3, suit: strain, doubled: false, redoubled: false, declarer }), ..Default::default() };
            for s in 0..4 {
                b.hands[s] = Some(Hand { cards: deck[s * 13..s * 13 + 13].to_vec() });
            }
            let trump = (strain != NOTRUMP).then_some(strain);
            let name = CARDING_NAMES[deal % CARDING_NAMES.len()];
            let (udca, smith) = (next(&mut seed) % 2 == 0, (deal / 5 % 3) as u8);
            let carding = move |_s: Seat| carding_preset(name, BiqSignals { udca, signalling: true }, smith);
            let mut pending: Vec<(Seat, usize, Card, bool, bool)> = vec![];
            let mut settled: Vec<(Seat, usize, Card, bool)> = vec![];
            for _ in 0..52 {
                let seat = to_play(&b);
                let hand = b.hands[seat as usize].as_ref().unwrap().cards.clone();
                let lead = b.current_trick.as_ref().and_then(|t| t.cards.first()).map(|c| c.suit);
                let legal = game::legal_cards(&hand, lead);
                let card = legal[(next(&mut seed) % legal.len() as u64) as usize];
                if seat_is_ns(seat) != seat_is_ns(declarer) {
                    let w = check(&b, seat, card, &carding, true);
                    if let Some(w) = &w {
                        assert!(!w.says.is_empty() && !w.truth.is_empty() && !w.rule.is_empty() && !w.better.contains(&card));
                    }
                    pending.push((seat, b.tricks.len(), card, w.is_some(), legal.len() == 1));
                }
                if play(&mut b, seat, card, trump) {
                    let ti = b.tricks.len() - 1;
                    for (s, t, cd, boxed, forced) in pending.iter().copied().filter(|p| p.1 == ti) {
                        let lab = false_label(&b, &carding, s, t, cd);
                        judged += 1;
                        boxes += boxed as usize;
                        if forced {
                            continue;
                        }
                        let tr = &b.tricks[t];
                        let won_trump = Some(tr.cards[0].suit) == trump && cd.suit == tr.cards[0].suit && tr.winner == Some(s);
                        if boxed && !lab && won_trump {
                            excused += 1;
                        } else {
                            assert_eq!(boxed, lab, "deal {deal}: box {boxed} v analysis {lab} for {cd:?} by {s} at trick {t} ({name}, udca {udca}, smith {smith})");
                        }
                        settled.push((s, t, cd, boxed));
                    }
                }
            }
            for (s, t, cd, boxed) in settled {
                assert!(boxed || !false_label(&b, &carding, s, t, cd), "deal {deal}: {cd:?} marked false at the end of the board without a box");
            }
        }
        println!("boxes {boxes} of {judged} defender cards; {excused} trumps boxed that went on to win");
        assert!(boxes > 100 && judged > 10_000 && excused * 20 < boxes, "boxes {boxes} of {judged} defender cards, {excused} excused");
    }
}
