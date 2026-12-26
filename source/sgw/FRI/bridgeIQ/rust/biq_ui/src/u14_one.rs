// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::forms::{blank, line, radio, title, Act, Form, Layout};
use crate::u14::Page;
use crate::view::SEAT_NAMES;
use crate::{Ctl, PrefRow};
use biq_core::game::{self, Actor, Phase};
use biq_core::models::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OneRun {
    pub seat: Seat,
    pub sim: bool,
}

#[derive(Clone, Debug)]
pub struct OneHand {
    pub seat: Seat,
    pub dummy: bool,
    pub f: [String; 4],
}

#[derive(Clone, Debug)]
pub struct OneCall {
    pub seat: Seat,
    pub kind: usize,
    pub level: usize,
    pub strain: usize,
}

#[derive(Clone, Debug)]
pub struct OneCard {
    pub seat: Seat,
    pub suit: usize,
    pub rank: usize,
}

pub const STRAIN_NAMES: [&str; 5] = ["\u{2663} clubs", "\u{2666} diamonds", "\u{2665} hearts", "\u{2660} spades", "NT no-trumps"];
pub const STRAIN_SUITS: [Suit; 5] = [CLUBS, DIAMONDS, HEARTS, SPADES, NOTRUMP];
const SUIT_SYM: [&str; 4] = ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"];
const SUIT_NAME: [&str; 4] = ["spades", "hearts", "diamonds", "clubs"];

pub fn parse_suit(text: &str) -> Option<Vec<u8>> {
    let mut out: Vec<u8> = vec![];
    for ch in text.to_uppercase().chars().filter(|c| *c != ' ' && *c != '.') {
        if ch == '-' {
            return if out.is_empty() { Some(vec![]) } else { None };
        }
        let r = rank_from_str(&ch.to_string())?;
        if ch == '1' || out.contains(&r) {
            return None;
        }
        out.push(r);
    }
    out.sort();
    Some(out)
}

pub fn parse_hand(f: &[String; 4]) -> Result<Vec<Card>, String> {
    let mut cards = vec![];
    for (i, t) in f.iter().enumerate() {
        match parse_suit(t) {
            Some(rs) => cards.extend(rs.into_iter().map(|r| Card::new(i as Suit, r))),
            None => return Err(format!("Invalid ranks in the {} field. Use A K Q J T 9 .. 2; use '-' for a void; no card twice.", SUIT_NAME[i])),
        }
    }
    if cards.len() != 13 {
        return Err(format!("The hand has {} cards: it must be exactly 13.", cards.len()));
    }
    Ok(cards)
}

pub fn count_text(f: &[String; 4]) -> String {
    let mut total = 0;
    for t in f {
        match parse_suit(t) {
            Some(r) => total += r.len(),
            None => return "Some ranks are not valid.".into(),
        }
    }
    match total.cmp(&13) {
        std::cmp::Ordering::Less => format!("{total} cards: {} more needed.", 13 - total),
        std::cmp::Ordering::Greater => format!("{total} cards: {} too many.", total - 13),
        _ => "13 cards.".into(),
    }
}

pub fn known(g: &game::Game, seat: Seat) -> bool {
    g.original[seat as usize].len() == 13
}

pub fn played_by(g: &game::Game) -> Vec<(Seat, Card)> {
    let mut v = vec![];
    for t in g.board.tricks.iter().chain(g.board.current_trick.iter()) {
        for (i, c) in t.cards.iter().enumerate() {
            v.push((((t.leader as usize + i) % 4) as Seat, *c));
        }
    }
    v
}

pub fn card_choices(g: &game::Game, seat: Seat) -> Vec<Card> {
    if known(g, seat) {
        return game::legal_cards(g.hand(seat), g.lead_suit());
    }
    let mut taken = [false; 52];
    for (_, c) in played_by(g) {
        taken[c.code52() as usize] = true;
    }
    for s in 0..4u8 {
        if known(g, s) {
            for c in g.hand(s) {
                taken[c.code52() as usize] = true;
            }
        }
    }
    (0..52u8).filter(|c| !taken[*c as usize]).map(Card::from_code52).collect()
}

pub fn rebuild_original(g: &mut game::Game) {
    if g.board.tricks.len() != 13 {
        return;
    }
    let mut o: [Vec<Card>; 4] = Default::default();
    for t in &g.board.tricks {
        for (i, c) in t.cards.iter().enumerate() {
            o[(t.leader as usize + i) % 4].push(*c);
        }
    }
    if o.iter().all(|h| h.len() == 13) {
        for h in o.iter_mut() {
            h.sort_by_key(|c| (c.suit, c.rank));
        }
        g.original = o;
    }
}

fn wide(label: &str, text: &str, a: Act) -> (PrefRow, Act) {
    (PrefRow { kind: 9, label: label.into(), text: text.into(), ..blank() }, a)
}

fn rad(label: &str, on: bool, enabled: bool, a: Act) -> (PrefRow, Act) {
    let mut r = radio(label, on, a);
    r.0.enabled = enabled;
    r
}

pub fn hand_layout(h: &OneHand) -> Layout {
    let mut rows = vec![];
    rows.push(line("Type each suit's ranks, highest first or in any order: A K Q J T 9 8 7 6 5 4 3 2 (T is the ten)."));
    rows.push(line("A void is a dash. The four lines hold 13 cards."));
    for (i, name) in SUIT_NAME.iter().enumerate() {
        rows.push(wide(&format!("{} {}", SUIT_SYM[i], name), &h.f[i], Act::U14(1, i)));
    }
    rows.push(line(&count_text(&h.f)));
    let who = SEAT_NAMES[h.seat as usize];
    Layout {
        title: if h.dummy { format!("One Player: enter dummy ({who})'s hand") } else { format!("One Player: enter your hand ({who})") },
        intro: if h.dummy {
            "Dummy is down. Type its 13 cards (the ones it has already played are taken out).".into()
        } else {
            "One Player mode: the program is given only this hand. Every other call and card is entered as it is made at the table.".into()
        },
        btn0: "Cancel".into(),
        btn1: "Clear all".into(),
        btn2: "OK".into(),
        rows,
    }
}

pub fn call_layout(c: &OneCall, g: Option<&game::Game>) -> Layout {
    let mut rows: Vec<(PrefRow, Act)> = vec![];
    let legal = |b: &Bid| g.map(|g| game::call_is_legal(&g.board.auction, g.board.dealer, b)).unwrap_or(true);
    let bid_ok = |l: usize, st: usize| legal(&game::level_bid(l as i64, STRAIN_SUITS[st]));
    rows.push(title("The call"));
    rows.push(rad("Pass", c.kind == 1, true, Act::U14(2, 1)));
    rows.push(rad("Double", c.kind == 2, legal(&game::double()), Act::U14(2, 2)));
    rows.push(rad("Redouble", c.kind == 3, legal(&game::redouble()), Act::U14(2, 3)));
    rows.push(rad("A bid (pick the level and the strain)", c.kind == 0, true, Act::U14(2, 0)));
    rows.push(title("Level"));
    for l in 1..=7usize {
        rows.push(rad(&l.to_string(), c.kind == 0 && c.level == l, (0..5).any(|st| bid_ok(l, st)), Act::U14(3, l)));
    }
    rows.push(title("Strain"));
    for (i, n) in STRAIN_NAMES.iter().enumerate() {
        rows.push(rad(n, c.kind == 0 && c.strain == i, bid_ok(c.level, i), Act::U14(4, i)));
    }
    Layout { title: format!("One Player: the call of {}", SEAT_NAMES[c.seat as usize]), intro: "Enter the call this seat made at the table.".into(), btn0: "Cancel".into(), btn1: "".into(), btn2: "OK".into(), rows }
}

pub fn card_layout(c: &OneCard, g: Option<&game::Game>) -> Layout {
    let choices: Vec<Card> = g.map(|g| card_choices(g, c.seat)).unwrap_or_default();
    let mut rows: Vec<(PrefRow, Act)> = vec![];
    rows.push(title("Suit"));
    for s in 0..4usize {
        let any = choices.iter().any(|x| x.suit as usize == s);
        rows.push(rad(&format!("{} {}", SUIT_SYM[s], SUIT_NAME[s]), c.suit == s, any, Act::U14(5, s)));
    }
    rows.push(title(&format!("Rank of the {}", SUIT_NAME[c.suit.min(3)])));
    for r in 0..13usize {
        let ok = choices.iter().any(|x| x.suit as usize == c.suit && x.rank as usize == r);
        if ok {
            rows.push(rad(&format!("{}{}", SUIT_SYM[c.suit.min(3)], rank_to_char(r as u8)), c.rank == r, true, Act::U14(6, r)));
        }
    }
    let lead = g.and_then(|g| g.lead_suit()).map(|s| format!(" (led: {})", SUIT_NAME[s as usize])).unwrap_or_default();
    Layout { title: format!("One Player: the card of {}", SEAT_NAMES[c.seat as usize]), intro: format!("Pick the card that was actually played{lead}."), btn0: "Cancel".into(), btn1: "".into(), btn2: "OK".into(), rows }
}

impl Ctl {
    pub fn one_after_deal(&self) {
        enum Step {
            None,
            Ask(Seat),
        }
        let step = {
            let mut guard = self.shared.lock().unwrap();
            let s = &mut *guard;
            s.fm.u13.mini_load();
            let cfg = s.fm.u13.mini;
            if !cfg.one || s.net.is_some() {
                s.fm.u14.one = None;
                if let Some(h) = s.fm.u14.human_before.take() {
                    s.human = h;
                    if let Some(g) = s.game.as_mut() {
                        g.seat_person(h, s.partner_human);
                    }
                }
                return;
            }
            let seat = (cfg.one_seat as Seat).min(3);
            let Some(g) = s.game.as_mut() else { return };
            if g.phase != Phase::Bidding || !g.board.auction.is_empty() {
                return;
            }
            if s.fm.u14.human_before.is_none() {
                s.fm.u14.human_before = Some(s.human);
            }
            s.fm.u14.one = Some(OneRun { seat, sim: cfg.one_sim });
            Step::Ask(seat)
        };
        if let Step::Ask(seat) = step {
            self.u14_open(Page::Hand(OneHand { seat, dummy: false, f: Default::default() }));
        }
    }

    pub(crate) fn u14_open(&self, p: Page) {
        {
            let mut s = self.shared.lock().unwrap();
            s.fm.note.clear();
            s.fm.active = Some(Form::U14(p));
        }
        self.show();
    }

    pub fn one_gate(&self) -> bool {
        enum Need {
            No,
            Wait,
            Hand(Seat),
            Call(Seat),
            Card(Seat),
        }
        let need = {
            let mut guard = self.shared.lock().unwrap();
            let s = &mut *guard;
            let Some(one) = s.fm.u14.one else { return false };
            if s.net.is_some() {
                return false;
            }
            let other_form = s.fm.active.is_some();
            let Some(g) = s.game.as_mut() else { return false };
            if g.human != one.seat {
                g.human = one.seat;
            }
            if g.phase == Phase::Done {
                rebuild_original(g);
                return false;
            }
            let n = match g.phase {
                Phase::Bidding => {
                    if g.to_act == one.seat {
                        Need::No
                    } else {
                        Need::Call(g.to_act)
                    }
                }
                _ => match g.dummy() {
                    Some(d) if g.dummy_exposed() && !known(g, d) => Need::Hand(d),
                    _ => match g.actor() {
                        Actor::Computer(seat) => Need::Card(seat),
                        _ => Need::No,
                    },
                },
            };
            match n {
                Need::No => Need::No,
                _ if other_form => Need::Wait,
                n => n,
            }
        };
        match need {
            Need::No => false,
            Need::Wait => true,
            Need::Hand(d) => {
                self.shared.lock().unwrap().note.status = format!("One Player: dummy is down. Type {}'s hand.", SEAT_NAMES[d as usize]);
                self.u14_open(Page::Hand(OneHand { seat: d, dummy: true, f: Default::default() }));
                true
            }
            Need::Call(seat) => {
                let (level, strain) = {
                    let s = self.shared.lock().unwrap();
                    s.game.as_ref().map(|g| first_legal_bid(g)).unwrap_or((1, 0))
                };
                self.shared.lock().unwrap().note.status = format!("One Player: enter the call {} made at the table.", SEAT_NAMES[seat as usize]);
                self.u14_open(Page::Call(OneCall { seat, kind: 1, level, strain }));
                true
            }
            Need::Card(seat) => {
                let suit = {
                    let s = self.shared.lock().unwrap();
                    s.game.as_ref().map(|g| first_suit(g, seat)).unwrap_or(0)
                };
                self.shared.lock().unwrap().note.status = format!("One Player: enter the card {} played at the table.", SEAT_NAMES[seat as usize]);
                self.u14_open(Page::Card(OneCard { seat, suit, rank: 13 }));
                true
            }
        }
    }

    pub fn one_click(&self, k: usize, j: usize) {
        {
            let mut s = self.shared.lock().unwrap();
            let Some(Form::U14(p)) = s.fm.active.as_mut() else { return };
            match (p, k) {
                (Page::Call(c), 2) => c.kind = j,
                (Page::Call(c), 3) => {
                    c.kind = 0;
                    c.level = j;
                }
                (Page::Call(c), 4) => {
                    c.kind = 0;
                    c.strain = j;
                }
                (Page::Card(c), 5) => {
                    c.suit = j;
                    c.rank = 13;
                }
                (Page::Card(c), 6) => c.rank = j,
                _ => {}
            }
        }
        self.show();
    }

    pub fn one_edited(&self, j: usize, text: &str) {
        let mut s = self.shared.lock().unwrap();
        if let Some(Form::U14(Page::Hand(h))) = s.fm.active.as_mut() {
            if j < 4 {
                h.f[j] = text.to_string();
            }
        }
    }

    pub fn one_btn(&self, p: &Page, b: i32) {
        match (p, b) {
            (Page::Hand(h), 1) => {
                let mut s = self.shared.lock().unwrap();
                if let Some(Form::U14(Page::Hand(x))) = s.fm.active.as_mut() {
                    x.f = Default::default();
                }
                let _ = h;
                drop(s);
                self.show();
            }
            (Page::Hand(h), 2) => self.one_hand_ok(h),
            (Page::Call(c), 2) => self.one_call_ok(c),
            (Page::Card(c), 2) => self.one_card_ok(c),
            (Page::Hand(h), _) if !h.dummy => {
                {
                    let mut s = self.shared.lock().unwrap();
                    s.fm.u14.one = None;
                    s.fm.active = None;
                    s.note.status = "One Player mode cancelled for this deal: the board is played as usual.".into();
                }
                self.show();
                self.drive();
            }
            _ => {
                self.fm_close();
                self.shared.lock().unwrap().note.status = "One Player: waiting. Play > Enter the next call or card goes on.".into();
                self.show();
            }
        }
    }

    fn one_note(&self, text: &str) {
        self.shared.lock().unwrap().fm.note = text.to_string();
        self.show();
    }

    fn one_hand_ok(&self, h: &OneHand) {
        let cards = match parse_hand(&h.f) {
            Ok(c) => c,
            Err(e) => return self.one_note(&e),
        };
        {
            let mut guard = self.shared.lock().unwrap();
            let s = &mut *guard;
            let Some(g) = s.game.as_mut() else { return };
            let mine: Vec<Card> = played_by(g).into_iter().filter(|(who, _)| *who == h.seat).map(|(_, c)| c).collect();
            if let Some(c) = mine.iter().find(|c| !cards.contains(c)) {
                let m = format!("{} has played {}, which is not in the hand you typed.", SEAT_NAMES[h.seat as usize], c.to_str());
                drop(guard);
                return self.one_note(&m);
            }
            let clash = cards.iter().find(|c| played_by(g).iter().any(|(who, x)| x == *c && *who != h.seat) || (0..4u8).any(|o| o != h.seat && known(g, o) && g.hand(o).contains(c)));
            if let Some(c) = clash {
                let m = format!("{} is already in another hand or has been played by another seat.", c.to_str());
                drop(guard);
                return self.one_note(&m);
            }
            let remaining: Vec<Card> = cards.iter().copied().filter(|c| !mine.contains(c)).collect();
            if !h.dummy {
                for seat in 0..4usize {
                    g.board.hands[seat] = Some(Hand { cards: vec![] });
                    g.original[seat] = vec![];
                }
                g.human = h.seat;
                g.partner_human = false;
                s.human = h.seat;
                s.history.clear();
                s.note.status = format!("One Player mode: the program knows {}'s hand only. You enter the other calls and cards.", SEAT_NAMES[h.seat as usize]);
            }
            g.board.hands[h.seat as usize] = Some(Hand { cards: remaining });
            g.original[h.seat as usize] = cards;
            s.fm.active = None;
        }
        self.show();
        self.drive();
    }

    fn one_call_ok(&self, c: &OneCall) {
        let bid = match c.kind {
            1 => game::pass(),
            2 => game::double(),
            3 => game::redouble(),
            _ => game::level_bid(c.level as i64, STRAIN_SUITS[c.strain.min(4)]),
        };
        {
            let mut guard = self.shared.lock().unwrap();
            let s = &mut *guard;
            let env = s.env.clone().ok();
            let settings = s.settings.clone();
            let Some(g) = s.game.as_mut() else { return };
            if g.phase != Phase::Bidding || g.to_act != c.seat {
                s.fm.active = None;
                drop(guard);
                self.show();
                return self.drive();
            }
            if !game::call_is_legal(&g.board.auction, g.board.dealer, &bid) {
                drop(guard);
                return self.one_note("That call is not legal now.");
            }
            let snapshot = g.clone();
            if g.call(bid).is_err() {
                return;
            }
            if g.phase == Phase::Play {
                if let Some(env) = env {
                    settings.begin_play(&env);
                }
            }
            s.history.push(snapshot);
            s.note.hint.clear();
            s.fm.active = None;
        }
        self.show();
        self.drive();
    }

    fn one_card_ok(&self, c: &OneCard) {
        if c.rank > 12 {
            return self.one_note("Pick the card first.");
        }
        let card = Card::new(c.suit as Suit, c.rank as Rank);
        {
            let mut guard = self.shared.lock().unwrap();
            let s = &mut *guard;
            let Some(env) = s.env.clone().ok() else { return };
            let Some(g) = s.game.as_mut() else { return };
            if g.phase != Phase::Play || g.to_act != c.seat {
                s.fm.active = None;
                drop(guard);
                self.show();
                return self.drive();
            }
            if !card_choices(g, c.seat).contains(&card) {
                drop(guard);
                return self.one_note("That card cannot be played now.");
            }
            let snapshot = g.clone();
            let tricks_before = g.board.tricks.len();
            let was_known = known(g, c.seat);
            if !was_known {
                g.board.hands[c.seat as usize] = Some(Hand { cards: vec![card] });
            }
            let r = g.play(card, &game::engine_score(&env));
            if r.is_err() {
                *g = snapshot;
                drop(guard);
                return self.one_note("That card cannot be played now.");
            }
            let trick_done = g.board.tricks.len() > tricks_before && g.phase == Phase::Play;
            if g.phase == Phase::Done {
                rebuild_original(g);
            }
            s.pause_next = trick_done;
            s.history.push(snapshot);
            s.sel = None;
            s.note.hint.clear();
            s.fm.active = None;
        }
        self.show();
        self.drive();
    }

    pub fn one_next(&self) {
        if self.shared.lock().unwrap().fm.u14.one.is_none() {
            return;
        }
        self.drive();
    }

    pub fn one_sim_allowed(&self) -> bool {
        self.shared.lock().unwrap().fm.u14.one.map(|o| o.sim).unwrap_or(true)
    }
}

fn first_legal_bid(g: &game::Game) -> (usize, usize) {
    for l in 1..=7usize {
        for st in 0..5usize {
            if game::call_is_legal(&g.board.auction, g.board.dealer, &game::level_bid(l as i64, STRAIN_SUITS[st])) {
                return (l, st);
            }
        }
    }
    (1, 0)
}

fn first_suit(g: &game::Game, seat: Seat) -> usize {
    let ch = card_choices(g, seat);
    if let Some(l) = g.lead_suit() {
        if ch.iter().any(|c| c.suit == l) {
            return l as usize;
        }
    }
    ch.first().map(|c| c.suit as usize).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f(a: &str, b: &str, c: &str, d: &str) -> [String; 4] {
        [a.into(), b.into(), c.into(), d.into()]
    }

    #[test]
    fn suits_parse_like_pyqt() {
        assert_eq!(parse_suit("AKQ75"), Some(vec![0, 1, 2, 7, 9]));
        assert_eq!(parse_suit("7 5 q.k"), Some(vec![1, 2, 7, 9]));
        assert_eq!(parse_suit("-"), Some(vec![]));
        assert_eq!(parse_suit("A-"), None);
        assert_eq!(parse_suit("AA"), None);
        assert_eq!(parse_suit("A1"), None);
        assert_eq!(parse_suit("AX"), None);
    }

    #[test]
    fn hands_need_thirteen() {
        assert_eq!(parse_hand(&f("AKQ75", "KJ4", "T92", "83")).unwrap().len(), 13);
        assert!(parse_hand(&f("AKQ75", "KJ4", "T92", "8")).unwrap_err().contains("12 cards"));
        assert!(parse_hand(&f("AKQ75", "KJ4", "T92", "8Z")).unwrap_err().contains("clubs"));
        assert_eq!(count_text(&f("AKQ75", "KJ4", "T92", "")), "11 cards: 2 more needed.");
    }
}
