// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::{seat_next, seat_partner, suit_to_char};
use crate::models::{Bid, Card, Contract, Hand, Seat, Suit, Vulnerability, CLUBS, DIAMONDS, HEARTS, NOTRUMP, SPADES};

const RANK_TOKEN: &[u8; 13] = b"AKQJT98765432";

pub fn rank_token(r: u8) -> char {
    RANK_TOKEN[r as usize] as char
}

fn is_honour(r: u8) -> bool {
    r <= 3
}

pub fn suit_cards(hand: &Hand, suit: Suit) -> Vec<Card> {
    let mut v: Vec<Card> = hand.cards.iter().filter(|c| c.suit == suit).cloned().collect();
    v.sort_by_key(|c| c.rank);
    v
}

pub fn suit_token_string(cards: &[Card]) -> String {
    cards.iter().map(|c| rank_token(c.rank)).collect()
}

pub fn bid_suits_by_seat(auction: &[Bid], dealer: Seat, target: Seat) -> Vec<Suit> {
    let mut out: Vec<Suit> = Vec::new();
    let mut seat = dealer;
    for b in auction {
        if seat == target && !b.is_pass && !b.is_double && !b.is_redouble {
            if let Some(s) = b.suit {
                if s != NOTRUMP && !out.contains(&s) {
                    out.push(s);
                }
            }
        }
        seat = seat_next(seat);
    }
    out
}

pub fn declarer_suits(auction: &[Bid], dealer: Seat, declarer: Seat) -> Vec<Suit> {
    bid_suits_by_seat(auction, dealer, declarer)
}

pub fn partner_suits(auction: &[Bid], leader: Seat, dealer: Seat) -> Vec<Suit> {
    let partner = seat_partner(leader);
    let mut out = bid_suits_by_seat(auction, dealer, partner);
    let order = [CLUBS, DIAMONDS, HEARTS, SPADES];
    let mut seat = dealer;
    let mut opening: Option<(Seat, &Bid)> = None;
    for b in auction {
        if !b.is_pass && opening.is_none() {
            opening = Some((seat, b));
        } else if seat == partner
            && opening.is_some()
            && opening.unwrap().0 != partner
            && opening.unwrap().0 != leader
            && !b.is_pass
            && !b.is_double
            && !b.is_redouble
            && !matches!(opening.unwrap().1.suit, None | Some(NOTRUMP))
            && opening.unwrap().1.level == 1
        {
            let op_suit = opening.unwrap().1.suit.unwrap();
            let mut shown: Vec<Suit> = Vec::new();
            if b.level == 2 && b.suit == Some(NOTRUMP) {
                shown = order.iter().cloned().filter(|&x| x != op_suit).take(2).collect();
            } else if b.level == 2 && b.suit == Some(op_suit) {
                if op_suit == CLUBS || op_suit == DIAMONDS {
                    shown = vec![HEARTS, SPADES];
                } else {
                    shown = vec![if op_suit == HEARTS { SPADES } else { HEARTS }];
                }
                if shown.contains(&op_suit) {
                    shown = vec![];
                }
            }
            for x in shown {
                if !out.contains(&x) {
                    out.push(x);
                }
            }
            if out.contains(&op_suit) && b.suit == Some(op_suit) {
                let p = out.iter().position(|&x| x == op_suit).unwrap();
                out.remove(p);
            }
            break;
        }
        seat = seat_next(seat);
    }
    out
}

pub fn opp_suits(auction: &[Bid], leader: Seat, dealer: Seat) -> Vec<Suit> {
    let opps = [seat_next(leader), (leader + 3) & 3];
    let ours = [leader, seat_partner(leader)];
    let mut out: Vec<Suit> = Vec::new();
    let mut our_suits: Vec<Suit> = Vec::new();
    let mut their_nt = false;
    let mut their_4nt = false;
    let mut seat = dealer;
    let mut first_call = true;
    let mut strong_2c = false;
    for b in auction {
        let natural = !b.is_pass && !b.is_double && !b.is_redouble && b.suit.is_some();
        if natural && ours.contains(&seat) && b.suit != Some(NOTRUMP) {
            let s = b.suit.unwrap();
            if !our_suits.contains(&s) {
                our_suits.push(s);
            }
        } else if natural && opps.contains(&seat) {
            if b.suit == Some(NOTRUMP) {
                their_nt = true;
                if b.level == 4 {
                    their_4nt = true;
                }
            } else {
                let s = b.suit.unwrap();
                let artificial = our_suits.contains(&s)
                    || their_nt
                    || their_4nt
                    || (first_call && b.level == 2 && s == CLUBS)
                    || (strong_2c && b.level == 2 && s == DIAMONDS);
                if first_call && b.level == 2 && s == CLUBS {
                    strong_2c = true;
                }
                if !artificial && !out.contains(&s) {
                    out.push(s);
                }
            }
        }
        if !b.is_pass {
            first_call = false;
        }
        seat = seat_next(seat);
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct LeadConv {
    pub suit_ak_king: bool,
    pub kq_queen: bool,
    pub suit_small: u8,
    pub mud: bool,
    pub nt_ak_king: bool,
    pub nt_small: u8,
}

static LEADS: std::sync::RwLock<[LeadConv; 2]> = std::sync::RwLock::new([LeadConv { suit_ak_king: false, kq_queen: false, suit_small: 0, mud: false, nt_ak_king: false, nt_small: 0 }; 2]);

pub fn set_side_leads(c: [LeadConv; 2]) {
    *LEADS.write().unwrap() = c;
}

pub fn lead_conv_for(seat: Seat) -> LeadConv {
    LEADS.read().unwrap()[if crate::models::seat_is_ns(seat) { 0 } else { 1 }]
}

fn small_pick(cards: &[Card], kind: u8, nt: bool) -> Card {
    let n = cards.len();
    match kind {
        1 => {
            let ix = if n % 2 == 0 { 2 } else { 4 };
            cards[ix.min(n - 1)]
        }
        2 => {
            let good = cards.iter().filter(|c| is_honour(c.rank)).count() >= 2;
            if good { cards[3.min(n - 1)] } else { cards[1.min(n - 1)] }
        }
        _ => {
            if nt { cards[n - 1] } else { cards[0] }
        }
    }
}

pub fn fourth_best(cards: &[Card]) -> Result<Card, String> {
    if cards.len() >= 4 {
        Ok(cards[3])
    } else {
        cards.last().cloned().ok_or_else(|| "list index out of range".to_string())
    }
}

pub fn pick_card_from_suit(cards: &[Card], is_trump_contract: bool, partners_suit: bool, trump_suit: Option<Suit>) -> Result<Card, String> {
    pick_card_from_suit_conv(cards, is_trump_contract, partners_suit, trump_suit, &LeadConv::default())
}

pub fn pick_card_from_suit_conv(cards: &[Card], is_trump_contract: bool, partners_suit: bool, _trump_suit: Option<Suit>, conv: &LeadConv) -> Result<Card, String> {
    let n = cards.len();
    let kq_q = is_trump_contract && conv.kq_queen;
    let (ak_king, small) = if is_trump_contract { (conv.suit_ak_king, conv.suit_small) } else { (conv.nt_ak_king, conv.nt_small) };
    let by_rule = |cs: &[Card]| -> Result<Card, String> {
        if small == 0 || cs.is_empty() { fourth_best(cs) } else { Ok(small_pick(cs, small, !is_trump_contract)) }
    };
    if n == 0 {
        return Err("can't lead from an empty suit".into());
    }
    let token = suit_token_string(cards);
    let is_nt = !is_trump_contract;
    if n == 1 {
        return Ok(cards[0]);
    }
    if n == 2 {
        if token == "AK" {
            return Ok(if ak_king { cards[1] } else { cards[0] });
        }
        if token == "KQ" && kq_q {
            return Ok(cards[1]);
        }
        if ["KQ", "QJ", "JT", "T9"].contains(&token.as_str()) {
            return Ok(cards[0]);
        }
        let first_is_honor = cards[0].rank <= 3;
        if first_is_honor {
            return Ok(if is_trump_contract { cards[0] } else { cards[1] });
        }
        return Ok(cards[0]);
    }
    if ak_king && token.starts_with("AK") {
        return Ok(cards[1]);
    }
    if kq_q && token.starts_with("KQ") {
        return Ok(cards[1]);
    }
    for seq in ["AKQ", "AKJ", "KQJ", "QJT", "JT9", "T98"] {
        if token.starts_with(seq) {
            return Ok(cards[0]);
        }
    }
    for p in ["AK", "KQ", "QJ", "JT"] {
        if token.starts_with(p) {
            return Ok(cards[0]);
        }
    }
    for p in ["KJT", "AJT", "AT9"] {
        if token.starts_with(p) {
            return Ok(cards[1]);
        }
    }
    if cards.iter().all(|c| !is_honour(c.rank)) {
        if n == 3 && (small == 0 || conv.mud) {
            return Ok(cards[1]);
        }
        if small != 0 {
            return Ok(small_pick(cards, small, is_nt));
        }
        if n == 3 {
            return Ok(cards[1]);
        }
        return Ok(if is_nt { cards[1] } else { cards[0] });
    }
    if cards[0].rank == 0 && !cards.iter().any(|c| c.rank == 1) && !cards.iter().any(|c| c.rank == 2) {
        if is_trump_contract && !partners_suit {
            return Ok(cards[0]);
        }
        return by_rule(cards);
    }
    by_rule(cards)
}

#[derive(Clone, Debug)]
pub struct SuitScore {
    pub suit: Suit,
    pub score: f64,
    pub explanation: String,
}

pub fn score_suit_for_lead(hand: &Hand, suit: Suit, contract: &Contract, partner_suits: &[Suit], opp_suits: &[Suit], vul: bool) -> Option<SuitScore> {
    let cards = suit_cards(hand, suit);
    if cards.is_empty() {
        return None;
    }
    let n = cards.len();
    let token = suit_token_string(&cards);
    let is_nt = contract.suit == NOTRUMP;
    let is_trump_suit = suit == contract.suit && !is_nt;
    let bid_by_partner = partner_suits.contains(&suit);
    let bid_by_opp = opp_suits.contains(&suit);
    let mut score = 0.0f64;
    let mut parts: Vec<String> = Vec::new();
    if is_trump_suit {
        return None;
    }
    if bid_by_partner {
        score += 50.0;
        parts.push("partner bid".into());
    }
    if bid_by_opp && !bid_by_partner {
        score -= 20.0;
        parts.push("opps bid".into());
    }
    if is_nt {
        score += (n * 6) as f64;
        parts.push(format!("length-{}", n));
        for (seq, bonus) in [("AKQ", 30), ("KQJ", 28), ("QJT", 25), ("JT9", 22), ("AKJ", 20), ("KQT", 18), ("AK", 12), ("KQ", 12), ("QJ", 10)] {
            if token.starts_with(seq) {
                score += bonus as f64;
                parts.push(format!("+seq {}", seq));
                break;
            }
        }
        let honors = cards.iter().filter(|c| c.rank <= 3).count();
        score += (honors * 3) as f64;
    } else {
        let trump_len = suit_cards(hand, contract.suit).len();
        if n == 1 && !bid_by_opp && trump_len <= 3 {
            score += 35.0;
            parts.push("singleton".into());
        }
        for (seq, bonus) in [("AKQ", 30), ("KQJ", 30), ("QJT", 28), ("JT9", 22), ("AK", 25), ("KQ", 20), ("QJ", 15), ("JT", 10)] {
            if token.starts_with(seq) {
                score += bonus as f64;
                parts.push(format!("+seq {}", seq));
                break;
            }
        }
        if n == 2 && cards.iter().all(|c| !is_honour(c.rank)) && !bid_by_opp {
            score += 8.0;
            parts.push("doubleton-xx".into());
        }
        score += n as f64 * 1.5;
        if cards[0].rank == 0 && !cards.iter().any(|c| c.rank == 1) && !bid_by_partner {
            score -= 8.0;
            parts.push("Axxx (avoid underlead)".into());
        }
        if vul && n >= 4 && cards.iter().all(|c| c.rank > 2) {
            score -= 3.0;
        }
    }
    Some(SuitScore { suit, score, explanation: if parts.is_empty() { "neutral".into() } else { parts.join(", ") } })
}

#[derive(Clone, Debug)]
pub struct LeadDecision {
    pub card: Card,
    pub suit_choice_reason: String,
    pub card_choice_reason: String,
}

pub fn select_opening_lead(hand: &Hand, contract: &Contract, auction: &[Bid], dealer: Seat, leader: Seat, vulnerability: Option<Vulnerability>) -> Result<LeadDecision, String> {
    let partner_suits = partner_suits(auction, leader, dealer);
    let opp_suits = opp_suits(auction, leader, dealer);
    let vul = vulnerability.ok_or("'NoneType' object has no attribute 'is_vulnerable'")?.is_vulnerable(leader);
    let decl_suits: Vec<Suit> = declarer_suits(auction, dealer, contract.declarer).into_iter().filter(|x| opp_suits.contains(x)).collect();
    let my_suits = bid_suits_by_seat(auction, dealer, leader);
    let mut candidates: Vec<SuitScore> = Vec::new();
    for suit in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        if let Some(mut sc) = score_suit_for_lead(hand, suit, contract, &partner_suits, &opp_suits, vul) {
            if decl_suits.contains(&suit) && !partner_suits.contains(&suit) {
                sc.score -= 12.0;
                sc.explanation.push_str(", declarer's suit");
            }
            if contract.suit == NOTRUMP && my_suits.contains(&suit) && !opp_suits.contains(&suit) && suit_cards(hand, suit).len() >= 5 {
                sc.score += 10.0;
                sc.explanation.push_str(", my suit");
            }
            candidates.push(sc);
        }
    }
    if candidates.is_empty() {
        let c = hand.cards.first().ok_or("list index out of range")?;
        return Ok(LeadDecision { card: *c, suit_choice_reason: "fallback".into(), card_choice_reason: "first card available".into() });
    }
    candidates.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));
    let best = &candidates[0];
    let cards_in_suit = suit_cards(hand, best.suit);
    let is_trump = contract.suit != NOTRUMP;
    let partners = partner_suits.contains(&best.suit);
    let card = pick_card_from_suit_conv(&cards_in_suit, is_trump, partners, if is_trump { Some(contract.suit) } else { None }, &lead_conv_for(leader))?;
    let holding = suit_token_string(&cards_in_suit);
    Ok(LeadDecision {
        card,
        suit_choice_reason: format!("{} {} (score {:.1})", suit_to_char(best.suit), best.explanation, best.score),
        card_choice_reason: format!("from {}: lead {}", holding, rank_token(card.rank)),
    })
}
