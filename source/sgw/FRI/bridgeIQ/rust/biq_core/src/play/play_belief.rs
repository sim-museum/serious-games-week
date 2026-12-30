// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use super::native_lead;
use crate::models::{BoardState, Card, Hand, Seat, Suit, Vulnerability};
use std::collections::BTreeSet;
use std::sync::LazyLock;

pub const HONOUR_MAX: i64 = 4;
pub const LEAD_CARD_MISS: f64 = 0.3;
pub const LEAD_SUIT_MISS: f64 = 0.6;

type R<T> = Result<T, String>;

fn env_f(name: &str, default: f64) -> f64 {
    match std::env::var(name) {
        Ok(s) => s.trim().parse::<f64>().unwrap_or(default),
        Err(_) => default,
    }
}

pub static HONOUR_DISCARD_MISS: LazyLock<f64> = LazyLock::new(|| env_f("BIQ_PLAY_HDISC_MISS", 0.5));
pub static THIRD_LOW_MISS: LazyLock<f64> = LazyLock::new(|| env_f("BIQ_PLAY_THIRD_LOW_MISS", 0.3));
pub static FOURTH_WIN_MISS: LazyLock<f64> = LazyLock::new(|| env_f("BIQ_PLAY_FOURTH_WIN_MISS", 0.3));

pub type Play = (Seat, i64, Option<bool>);

fn id(c: &Card) -> i64 {
    c.suit as i64 * 13 + c.rank as i64
}

fn seat_at(leader: Seat, i: usize) -> Seat {
    ((leader as usize + i) % 4) as Seat
}

pub fn plays_so_far(board: &BoardState, trick: Option<&[Card]>, seat: Option<Seat>) -> R<Vec<Play>> {
    let mut out: Vec<Play> = Vec::new();
    let mut tricks: Vec<(Seat, Vec<Card>)> = board.tricks.iter().filter(|t| !t.cards.is_empty()).map(|t| (t.leader, t.cards.clone())).collect();
    let cur = board.current_trick.as_ref();
    match trick {
        Some(t) if !t.is_empty() => {
            let lead = match seat {
                Some(s) => ((s as i64 - t.len() as i64).rem_euclid(4)) as Seat,
                None => cur.ok_or("'NoneType' object has no attribute 'leader'")?.leader,
            };
            tricks.push((lead, t.to_vec()));
        }
        _ => {
            if let Some(c) = cur {
                if !c.cards.is_empty() {
                    tricks.push((c.leader, c.cards.clone()));
                }
            }
        }
    }
    for (leader, cards) in tricks {
        for (i, c) in cards.iter().enumerate() {
            out.push((seat_at(leader, i), id(c), if i == 0 { None } else { Some(c.suit == cards[0].suit) }));
        }
    }
    Ok(out)
}

pub fn equivalents(card: i64, holding: &BTreeSet<i64>, gone: &BTreeSet<i64>) -> i64 {
    let (su, r) = (card.div_euclid(13), card.rem_euclid(13));
    let mut n = 1;
    for step in [-1i64, 1] {
        let mut k = r + step;
        while (0..13).contains(&k) {
            let c = su * 13 + k;
            if holding.contains(&c) {
                n += 1;
            } else if !gone.contains(&c) {
                break;
            }
            k += step;
        }
    }
    n
}

pub fn restricted_choice(plays: &[Play], seat: Seat, remaining: &BTreeSet<i64>) -> (f64, Vec<(i64, i64)>) {
    let mut hold: BTreeSet<i64> = remaining.clone();
    hold.extend(plays.iter().filter(|p| p.0 == seat).map(|p| p.1));
    let mut gone: BTreeSet<i64> = BTreeSet::new();
    let (mut w, mut notes) = (1.0f64, Vec::new());
    for &(who, c, followed) in plays {
        if who == seat {
            if followed == Some(true) && c.rem_euclid(13) <= HONOUR_MAX {
                let n = equivalents(c, &hold, &gone);
                if n > 1 {
                    w /= n as f64;
                    notes.push((c, n));
                }
            }
            hold.remove(&c);
        }
        gone.insert(c);
    }
    (w, notes)
}

pub fn honour_discard(plays: &[Play], seat: Seat, remaining: &BTreeSet<i64>) -> (f64, Vec<(i64, i64)>) {
    let mut hold: BTreeSet<i64> = remaining.clone();
    hold.extend(plays.iter().filter(|p| p.0 == seat).map(|p| p.1));
    let (mut w, mut notes) = (1.0f64, Vec::new());
    for &(who, c, followed) in plays {
        if who != seat {
            continue;
        }
        hold.remove(&c);
        let r = c.rem_euclid(13);
        if followed == Some(false) && (1..=HONOUR_MAX).contains(&r) && hold.contains(&(c - 1)) {
            w *= *HONOUR_DISCARD_MISS;
            notes.push((c, c - 1));
        }
    }
    (w, notes)
}

const SEAT_TITLE: [&str; 4] = ["North", "East", "South", "West"];
const NAMES: &[u8; 13] = b"AKQJT98765432";

fn nm(r: i64) -> char {
    NAMES[r as usize] as char
}

pub fn last_play_note(plays: &[Play], hidden: &[Seat]) -> Option<String> {
    for &(who, c, followed) in plays.iter().rev() {
        if !hidden.contains(&who) {
            continue;
        }
        let name = nm(c.rem_euclid(13));
        if followed == Some(true) && c.rem_euclid(13) <= HONOUR_MAX {
            return Some(format!(
                "{} followed with the {}: if it also holds the card next to it, it had a choice (restricted choice), so it is less likely to hold it",
                SEAT_TITLE[who as usize], name
            ));
        }
        if followed == Some(false) {
            return Some(format!("{} discarded the {} (out of the suit led)", SEAT_TITLE[who as usize], name));
        }
    }
    None
}

pub fn lead_factor(board: &BoardState, leader_original: &BTreeSet<i64>, misses: Option<(f64, f64)>) -> f64 {
    if board.tricks.is_empty() || board.tricks[0].cards.is_empty() || board.contract.is_none() {
        return 1.0;
    }
    let lead = board.tricks[0].cards[0];
    if leader_original.iter().any(|&c| !(0..52).contains(&c)) {
        return 1.0;
    }
    let hand = Hand { cards: leader_original.iter().map(|&c| Card::new((c / 13) as Suit, (c % 13) as u8)).collect() };
    let vul: Option<Vulnerability> = board.vulnerability;
    let dec = match native_lead::select_opening_lead(&hand, board.contract.as_ref().unwrap(), &board.auction, board.dealer, board.tricks[0].leader, vul) {
        Ok(d) => d,
        Err(_) => return 1.0,
    };
    let (card_miss, suit_miss) = match misses {
        Some(m) => m,
        None => (LEAD_CARD_MISS, LEAD_SUIT_MISS),
    };
    if dec.card.suit != lead.suit {
        return suit_miss;
    }
    if dec.card.rank == lead.rank { 1.0 } else { card_miss }
}

pub fn tricks_so_far(board: &BoardState, trick: Option<&[Card]>, seat: Option<Seat>) -> R<Vec<(Seat, Vec<i64>)>> {
    let mut out: Vec<(Seat, Vec<i64>)> = board.tricks.iter().filter(|t| !t.cards.is_empty()).map(|t| (t.leader, t.cards.iter().map(id).collect())).collect();
    let cur = board.current_trick.as_ref();
    match trick {
        Some(t) if !t.is_empty() => {
            let lead = match seat {
                Some(s) => ((s as i64 - t.len() as i64).rem_euclid(4)) as Seat,
                None => cur.ok_or("'NoneType' object has no attribute 'leader'")?.leader,
            };
            out.push((lead, t.iter().map(id).collect()));
        }
        _ => {
            if let Some(c) = cur {
                if !c.cards.is_empty() {
                    out.push((c.leader, c.cards.iter().map(id).collect()));
                }
            }
        }
    }
    Ok(out)
}

pub fn beats(a: i64, b: i64, trump: Option<i64>) -> bool {
    if a.div_euclid(13) == b.div_euclid(13) {
        return a.rem_euclid(13) < b.rem_euclid(13);
    }
    trump.is_some() && Some(a.div_euclid(13)) == trump
}

pub fn winner_idx(cards: &[i64], trump: Option<i64>) -> usize {
    let mut w = 0;
    for i in 1..cards.len() {
        if beats(cards[i], cards[w], trump) {
            w = i;
        }
    }
    w
}

fn played_by(tricks: &[(Seat, Vec<i64>)], seat: Seat) -> Vec<i64> {
    let mut v = Vec::new();
    for (leader, cards) in tricks {
        for (i, &c) in cards.iter().enumerate() {
            if seat_at(*leader, i) == seat {
                v.push(c);
            }
        }
    }
    v
}

pub fn third_hand_low(tricks: &[(Seat, Vec<i64>)], seat: Seat, remaining: &BTreeSet<i64>, trump: Option<i64>) -> (f64, Vec<(i64, i64)>) {
    let mut hold: BTreeSet<i64> = remaining.clone();
    hold.extend(played_by(tricks, seat));
    let (mut w, mut notes) = (1.0f64, Vec::new());
    for (leader, cards) in tricks {
        for (i, &c) in cards.iter().enumerate() {
            let who = seat_at(*leader, i);
            if who == seat
                && i == 2
                && *leader == (seat + 2) % 4
                && c.div_euclid(13) == cards[0].div_euclid(13)
                && c.rem_euclid(13) <= HONOUR_MAX
                && beats(c, cards[winner_idx(&cards[..2], trump)], trump)
                && c.rem_euclid(13) < 12
                && hold.contains(&(c + 1))
            {
                w *= *THIRD_LOW_MISS;
                notes.push((c, c + 1));
            }
            if who == seat {
                hold.remove(&c);
            }
        }
    }
    (w, notes)
}

pub fn fourth_hand_wins(tricks: &[(Seat, Vec<i64>)], seat: Seat, remaining: &BTreeSet<i64>, trump: Option<i64>) -> (f64, Vec<(i64, i64)>) {
    let mut hold: BTreeSet<i64> = remaining.clone();
    hold.extend(played_by(tricks, seat));
    let (mut w, mut notes) = (1.0f64, Vec::new());
    for (leader, cards) in tricks {
        for (i, &c) in cards.iter().enumerate() {
            let who = seat_at(*leader, i);
            if who == seat && i == 3 && c.div_euclid(13) == cards[0].div_euclid(13) {
                let wi = winner_idx(&cards[..3], trump);
                let winner_seat = seat_at(*leader, wi);
                if winner_seat != (seat + 2) % 4 && !beats(c, cards[wi], trump) {
                    if hold.iter().any(|&x| x.div_euclid(13) == c.div_euclid(13) && x != c && beats(x, cards[wi], trump)) {
                        w *= *FOURTH_WIN_MISS;
                        notes.push((c, cards[wi]));
                    }
                }
            }
            if who == seat {
                hold.remove(&c);
            }
        }
    }
    (w, notes)
}

pub fn readings(board: &BoardState, hidden: &[Seat], last: usize) -> R<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    let suit_ch = |c: i64| b"SHDC"[c.div_euclid(13) as usize] as char;
    for (leader, cards) in tricks_so_far(board, None, None)? {
        for (i, &c) in cards.iter().enumerate() {
            let who = seat_at(leader, i);
            if !hidden.contains(&who) {
                continue;
            }
            let r = c.rem_euclid(13);
            let name = format!("{}{}", nm(r), suit_ch(c));
            let follows = i > 0 && c.div_euclid(13) == cards[0].div_euclid(13);
            let title = SEAT_TITLE[who as usize];
            if i > 0 && !follows {
                if (1..=HONOUR_MAX).contains(&r) {
                    out.push(format!("{} discarded the {}: probably not holding the {}{} too", title, name, nm(r - 1), suit_ch(c)));
                }
                continue;
            }
            if i == 2 && leader == (who + 2) % 4 && r <= HONOUR_MAX && r < 12 && beats(c, cards[winner_idx(&cards[..2], None)], None) {
                out.push(format!(
                    "{} played the {} third hand: with the {}{} too it would usually play that (lower of touching cards)",
                    title,
                    name,
                    nm(r + 1),
                    suit_ch(c)
                ));
            } else if follows && r <= HONOUR_MAX {
                out.push(format!(
                    "{} followed with the {}: if it also held the next card it had a choice (restricted choice), so it is less likely to hold it",
                    title, name
                ));
            }
            if i == 3 && follows && cards.len() == 4 {
                let wi = winner_idx(&cards[..3], None);
                if seat_at(leader, wi) != (who + 2) % 4 && !beats(c, cards[wi], None) {
                    out.push(format!(
                        "{} let {}{} win in fourth seat: it probably has no higher card in the suit",
                        title,
                        nm(cards[wi].rem_euclid(13)),
                        suit_ch(cards[wi])
                    ));
                }
            }
        }
    }
    out.reverse();
    out.truncate(last);
    Ok(out)
}
