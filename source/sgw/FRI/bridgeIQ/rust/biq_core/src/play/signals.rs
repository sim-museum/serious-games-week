// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::{BoardState, Card, Seat, Suit};
use crate::models::{seat_is_ns, seat_partner, CLUBS, DIAMONDS, HEARTS, SPADES};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::LazyLock;

pub const HONOUR: i32 = 3;

fn env_is(name: &str, default: &str, want: &str) -> bool {
    std::env::var(name).unwrap_or_else(|_| default.to_string()) == want
}

static UDCA: LazyLock<AtomicBool> = LazyLock::new(|| AtomicBool::new(env_is("BIQ_SIGNAL_UDCA", "0", "1")));
static ATT: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
static CNT: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
static SIDES_SET: AtomicBool = AtomicBool::new(false);
static PACK: AtomicU8 = AtomicU8::new(0);
fn pack_on() -> bool {
    crate::fixes::on("SIGNALS_CONV_ATOMIC")
}

thread_local! {
    static READER: std::cell::Cell<Option<Seat>> = const { std::cell::Cell::new(None) };
}
static ENABLED: LazyLock<AtomicBool> = LazyLock::new(|| AtomicBool::new(env_is("BIQ_SIGNALLING", "1", "1")));
pub static SAFE: LazyLock<bool> = LazyLock::new(|| env_is("BIQ_SIGNAL_SAFE", "1", "1"));
pub static SELECTIVE: LazyLock<bool> = LazyLock::new(|| env_is("BIQ_SIGNAL_SELECTIVE", "1", "1"));
pub static COMMON_VIEW: LazyLock<bool> = LazyLock::new(|| env_is("BIQ_SIGNAL_COMMON_VIEW", "1", "1"));

pub fn set_convention(udca: bool) {
    UDCA.store(udca, Ordering::SeqCst);
    SIDES_SET.store(false, Ordering::SeqCst);
    PACK.store(0, Ordering::SeqCst);
}
pub fn apply_conventions(udca: bool, sides: Option<([bool; 2], [bool; 2])>) {
    match sides {
        Some((att, cnt)) if pack_on() => {
            UDCA.store(udca, Ordering::SeqCst);
            for i in 0..2 {
                ATT[i].store(att[i], Ordering::SeqCst);
                CNT[i].store(cnt[i], Ordering::SeqCst);
            }
            SIDES_SET.store(true, Ordering::SeqCst);
            PACK.store(0x10 | (att[0] as u8) | (att[1] as u8) << 1 | (cnt[0] as u8) << 2 | (cnt[1] as u8) << 3, Ordering::SeqCst);
        }
        Some((att, cnt)) => {
            set_convention(udca);
            set_side_conventions(att, cnt);
        }
        None => set_convention(udca),
    }
}
pub fn is_udca() -> bool {
    UDCA.load(Ordering::SeqCst)
}
pub fn set_side_conventions(att: [bool; 2], cnt: [bool; 2]) {
    for i in 0..2 {
        ATT[i].store(att[i], Ordering::SeqCst);
        CNT[i].store(cnt[i], Ordering::SeqCst);
    }
    SIDES_SET.store(true, Ordering::SeqCst);
    PACK.store(0x10 | (att[0] as u8) | (att[1] as u8) << 1 | (cnt[0] as u8) << 2 | (cnt[1] as u8) << 3, Ordering::SeqCst);
}
pub fn sides_set() -> bool {
    if pack_on() { PACK.load(Ordering::SeqCst) & 0x10 != 0 } else { SIDES_SET.load(Ordering::SeqCst) }
}
fn side_ix(seat: Seat) -> usize {
    if seat_is_ns(seat) { 0 } else { 1 }
}
pub fn att_upside(seat: Seat) -> bool {
    if pack_on() {
        let p = PACK.load(Ordering::SeqCst);
        return if p & 0x10 != 0 { p >> side_ix(seat) & 1 != 0 } else { is_udca() };
    }
    if SIDES_SET.load(Ordering::SeqCst) { ATT[side_ix(seat)].load(Ordering::SeqCst) } else { is_udca() }
}
pub fn count_upside(seat: Seat) -> bool {
    if pack_on() {
        let p = PACK.load(Ordering::SeqCst);
        return if p & 0x10 != 0 { p >> (2 + side_ix(seat)) & 1 != 0 } else { is_udca() };
    }
    if SIDES_SET.load(Ordering::SeqCst) { CNT[side_ix(seat)].load(Ordering::SeqCst) } else { is_udca() }
}
pub fn set_reader(seat: Option<Seat>) {
    READER.with(|r| r.set(seat));
}
pub fn reader_att_upside() -> bool {
    match READER.with(|r| r.get()) {
        Some(s) => att_upside(s),
        None => att_upside(0),
    }
}
pub fn reader_count_upside() -> bool {
    match READER.with(|r| r.get()) {
        Some(s) => count_upside(s),
        None => count_upside(0),
    }
}
pub fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::SeqCst);
}
pub fn is_enabled() -> bool {
    ENABLED.load(Ordering::SeqCst)
}

type R<T> = Result<T, String>;

fn first_max<T, K: PartialOrd>(items: &[T], key: impl Fn(&T) -> K) -> Option<usize> {
    let mut best: Option<(usize, K)> = None;
    for (i, it) in items.iter().enumerate() {
        let k = key(it);
        match &best {
            Some((_, bk)) if !(k > *bk) => {}
            _ => best = Some((i, k)),
        }
    }
    best.map(|b| b.0)
}

fn group_by_suit(cands: &[Card]) -> Vec<(Suit, Vec<Card>)> {
    let mut by: Vec<(Suit, Vec<Card>)> = Vec::new();
    for c in cands {
        match by.iter_mut().find(|(s, _)| *s == c.suit) {
            Some((_, v)) => v.push(*c),
            None => by.push((c.suit, vec![*c])),
        }
    }
    by
}

pub fn lowest_card(cands: &[Card]) -> R<Card> {
    let by = group_by_suit(cands);
    if by.is_empty() {
        return Err("max() iterable argument is empty".into());
    }
    let si = first_max(&by, |(s, v)| (v.len() as i64, -(*s as i64))).unwrap();
    let v = &by[si].1;
    Ok(v[first_max(v, |c| c.rank as i64).unwrap()])
}

pub fn winner_seat(trick: &[Card], leader: Seat, trump: Option<Suit>) -> R<Seat> {
    let first = *trick.first().ok_or("list index out of range")?;
    let (mut wi, mut wc, lead) = (0usize, first, first.suit);
    for (i, c) in trick.iter().enumerate().skip(1) {
        let c_t = trump.is_some() && Some(c.suit) == trump;
        let w_t = trump.is_some() && Some(wc.suit) == trump;
        if c_t && !w_t {
            wi = i;
            wc = *c;
        } else if c_t && w_t && c.rank < wc.rank {
            wi = i;
            wc = *c;
        } else if !c_t && !w_t && c.suit == lead && c.rank < wc.rank {
            wi = i;
            wc = *c;
        }
    }
    Ok(((leader as usize + wi) % 4) as Seat)
}

pub fn hl(cands: &[Card], high: bool) -> R<Card> {
    let mut spots: Vec<Card> = cands.iter().filter(|c| (c.rank as i32) > HONOUR + 1).cloned().collect();
    if spots.is_empty() {
        if *SAFE {
            return first_max(cands, |c| c.rank as i64).map(|i| cands[i]).ok_or_else(|| "max() iterable argument is empty".to_string());
        }
        spots = cands.to_vec();
    }
    spots.sort_by_key(|c| c.rank);
    if spots.is_empty() {
        return Err("list index out of range".into());
    }
    Ok(if high { spots[0] } else { spots[spots.len() - 1] })
}

pub fn like_suit(suit_cards: &[Card], trump: Option<Suit>) -> bool {
    if suit_cards.iter().any(|c| (c.rank as i32) <= HONOUR) {
        return true;
    }
    trump.is_some() && suit_cards.len() == 2
}

fn cards_of(board: &BoardState, seat: Seat) -> R<&Vec<Card>> {
    board.hand(seat).map(|h| &h.cards).ok_or_else(|| "KeyError: seat".to_string())
}

pub fn discard_signal(cands: &[Card], board: &BoardState, seat: Seat, trump: Option<Suit>) -> R<Card> {
    let by = group_by_suit(cands);
    let hand = cards_of(board, seat)?;
    let honourless = |s: Suit| !hand.iter().any(|c| c.suit == s && (c.rank as i32) <= HONOUR);
    let mut suits: Vec<(Suit, &Vec<Card>)> = by.iter().map(|(s, v)| (*s, v)).collect();
    suits.sort_by_key(|(s, v)| (!honourless(*s), -(v.len() as i64), *s));
    let (suit, cs) = *suits.first().ok_or("list index out of range")?;
    let mut group = cs.clone();
    group.sort_by_key(|c| c.rank);
    let mut others: Vec<Suit> = [SPADES, HEARTS, DIAMONDS, CLUBS].iter().cloned().filter(|&s| s != suit && Some(s) != trump).collect();
    others.sort();
    if others.len() >= 2 {
        let hi: Vec<Card> = hand.iter().filter(|c| c.suit == others[0]).cloned().collect();
        let lo: Vec<Card> = hand.iter().filter(|c| c.suit == others[1]).cloned().collect();
        let hi_like = like_suit(&hi, trump);
        let lo_like = like_suit(&lo, trump);
        if hi_like && !lo_like {
            return Ok(group[0]);
        }
        if lo_like && !hi_like {
            return Ok(group[group.len() - 1]);
        }
    }
    Ok(group[group.len() - 1])
}

pub fn attitude_like(lead_rank: Option<i32>, ranks: &[i32], trump_contract: bool) -> bool {
    let (sel, cv) = (*SELECTIVE, *COMMON_VIEW);
    if trump_contract && ranks.len() == 2 && !(cv && sel) {
        return true;
    }
    let lead_rank = match lead_rank {
        Some(l) if sel => l,
        _ => return ranks.iter().any(|&r| r <= HONOUR),
    };
    if lead_rank == 0 {
        return ranks.contains(&1);
    }
    if lead_rank == 1 {
        if cv && ranks.contains(&3) && ranks.len() <= 3 {
            return true;
        }
        return ranks.contains(&0) || ranks.contains(&2);
    }
    if lead_rank <= 4 {
        return ranks.iter().any(|&r| r < lead_rank && r <= 2);
    }
    ranks.iter().any(|&r| r <= 2)
}

pub fn count_wanted(hidden_ak: i64) -> bool {
    !*SELECTIVE || hidden_ak > 0
}

fn mask(cards: impl Iterator<Item = Card>, led: Suit) -> u32 {
    let mut m = 0u32;
    for c in cards {
        if c.suit == led {
            m |= 1 << c.rank;
        }
    }
    m
}

pub fn hidden_ak(board: &BoardState, seat: Seat, trick: &[Card], declarer: Seat, led: Suit) -> R<i64> {
    let mut seen: u32 = if *COMMON_VIEW { 0 } else { mask(cards_of(board, seat)?.iter().cloned(), led) };
    let dummy = seat_partner(declarer);
    if dummy != seat {
        if let Some(h) = board.hand(dummy) {
            seen |= mask(h.cards.iter().cloned(), led);
        }
    }
    for t in &board.tricks {
        seen |= mask(t.cards.iter().cloned(), led);
    }
    seen |= mask(trick.iter().cloned(), led);
    Ok([0u32, 1].iter().filter(|&&r| seen & (1 << r) == 0).count() as i64)
}

pub fn choose_signal_card(cands: &[Card], board: &BoardState, seat: Seat, trick: &[Card], declarer: Seat, trump: Option<Suit>) -> R<Card> {
    if cands.len() <= 1 {
        return cands.first().cloned().ok_or_else(|| "list index out of range".to_string());
    }
    if !is_enabled() {
        return lowest_card(cands);
    }
    let (att_up, cnt_up) = (att_upside(seat), count_upside(seat));
    let pos = trick.len();
    let distinct_suits = {
        let mut s: Vec<Suit> = cands.iter().map(|c| c.suit).collect();
        s.sort();
        s.dedup();
        s.len()
    };
    if pos == 0 || distinct_suits > 1 {
        return discard_signal(cands, board, seat, trump);
    }
    let led = trick[0].suit;
    let leader = (((seat as i64 - pos as i64) % 4 + 4) % 4) as Seat;
    let winner = winner_seat(trick, leader, trump)?;
    let suit_cards: Vec<Card> = cards_of(board, seat)?.iter().filter(|c| c.suit == led).cloned().collect();
    if *SELECTIVE {
        if board.tricks.iter().any(|t| !t.cards.is_empty() && t.cards[0].suit == led) {
            return hl(cands, false);
        }
        if seat_is_ns(leader) == seat_is_ns(seat) {
            let ranks: Vec<i32> = suit_cards.iter().map(|c| c.rank as i32).collect();
            let like = attitude_like(Some(trick[0].rank as i32), &ranks, trump.is_some());
            return hl(cands, like != att_up);
        }
        if !count_wanted(hidden_ak(board, seat, trick, declarer, led)?) {
            return hl(cands, false);
        }
        let even = suit_cards.len() % 2 == 0;
        let high = even != cnt_up;
        if *COMMON_VIEW && high && pos < 3 {
            let keep9: Vec<Card> = cands.iter().filter(|c| c.rank != 5).cloned().collect();
            if !keep9.is_empty() && keep9.iter().any(|c| (c.rank as i32) > HONOUR + 1) {
                return hl(&keep9, true);
            }
        }
        return hl(cands, high);
    }
    let partner_context = seat_is_ns(leader) == seat_is_ns(seat) || seat_is_ns(winner) == seat_is_ns(seat);
    if partner_context {
        let like = like_suit(&suit_cards, trump);
        return hl(cands, like != att_up);
    }
    let even = suit_cards.len() % 2 == 0;
    hl(cands, even != cnt_up)
}
