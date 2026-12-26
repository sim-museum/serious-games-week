// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::rooms::BoardRun;
use biq_core::models::*;
use biq_core::scoring::calculate_contract_score;

#[derive(Clone, Debug)]
pub struct LinDeal {
    pub board_number: i64,
    pub closed: bool,
    pub dealer: Seat,
    pub vul: Vulnerability,
    pub hands: [Option<Vec<Card>>; 4],
    pub auction: Vec<Bid>,
    pub tricks: Vec<Trick>,
    pub contract: Option<Contract>,
    pub declarer: Option<Seat>,
    pub declarer_tricks: i64,
    pub ns_score: i64,
    pub ew_score: i64,
    pub played_cards: usize,
}

impl Default for LinDeal {
    fn default() -> Self {
        LinDeal { board_number: 0, closed: false, dealer: NORTH, vul: Vulnerability::None, hands: [None, None, None, None], auction: vec![], tricks: vec![], contract: None, declarer: None, declarer_tricks: 0, ns_score: 0, ew_score: 0, played_cards: 0 }
    }
}

fn lin_seat(c: char) -> Option<Seat> {
    match c {
        '1' => Some(SOUTH),
        '2' => Some(WEST),
        '3' => Some(NORTH),
        '4' => Some(EAST),
        _ => None,
    }
}

fn lin_vul(v: &str) -> Vulnerability {
    match v {
        "o" | "0" => Vulnerability::None,
        "n" => Vulnerability::NS,
        "e" => Vulnerability::EW,
        "b" => Vulnerability::Both,
        _ => Vulnerability::None,
    }
}

fn parse_hand(text: &str) -> Vec<Card> {
    let mut cards = vec![];
    let mut cur: Option<Suit> = None;
    for ch in text.trim().chars() {
        let up = ch.to_ascii_uppercase();
        if let Some(s) = "SHDC".find(up).filter(|_| up.is_ascii()) {
            cur = Some(s as Suit);
        } else if let (Some(r), Some(s)) = ("AKQJT98765432".find(up).filter(|_| up.is_ascii()), cur) {
            cards.push(Card::new(s, r as Rank));
        }
    }
    cards
}

fn parse_md(value: &str, fixed: bool) -> (Seat, [Option<Vec<Card>>; 4]) {
    let mut hands: [Option<Vec<Card>>; 4] = [None, None, None, None];
    let mut chars = value.chars();
    let Some(head) = chars.next() else { return (NORTH, hands) };
    let rest: String = chars.collect();
    let rest = rest.trim_end_matches(',');
    let first = lin_seat(head).unwrap_or(SOUTH);
    let parts: Vec<&str> = rest.split(',').filter(|p| !p.is_empty()).collect();
    let mut seat = if fixed { SOUTH } else { first };
    for part in parts.iter().take(4) {
        hands[seat as usize] = Some(parse_hand(part));
        seat = seat_next(seat);
    }
    if hands.iter().filter(|h| h.is_some()).count() == 3 {
        let used: Vec<Card> = hands.iter().flatten().flatten().copied().collect();
        let missing = (0..4).find(|s| hands[*s].is_none()).unwrap();
        let mut left: Vec<Card> = vec![];
        for s in 0..4u8 {
            for r in 0..13u8 {
                let c = Card::new(s, r);
                if !used.contains(&c) {
                    left.push(c);
                }
            }
        }
        hands[missing] = Some(left);
    }
    (first, hands)
}

fn parse_bid(token: &str) -> Option<Bid> {
    let t = token.split('!').next().unwrap_or("").trim().to_lowercase();
    if t.is_empty() {
        return None;
    }
    match t.as_str() {
        "p" => return Some(biq_core::game::pass()),
        "d" => return Some(biq_core::game::double()),
        "r" => return Some(biq_core::game::redouble()),
        _ => {}
    }
    let cs: Vec<char> = t.chars().collect();
    if cs.len() >= 2 && cs[0].is_ascii_digit() {
        let level = cs[0].to_digit(10).unwrap() as i64;
        return match cs[1] {
            'n' => Some(biq_core::game::level_bid(level, NOTRUMP)),
            's' => Some(biq_core::game::level_bid(level, SPADES)),
            'h' => Some(biq_core::game::level_bid(level, HEARTS)),
            'd' => Some(biq_core::game::level_bid(level, DIAMONDS)),
            'c' => Some(biq_core::game::level_bid(level, CLUBS)),
            _ => None,
        };
    }
    None
}

fn parse_card(token: &str) -> Option<Card> {
    let cs: Vec<char> = token.trim().to_uppercase().chars().collect();
    if cs.len() != 2 {
        return None;
    }
    let s = "SHDC".find(cs[0]).filter(|_| cs[0].is_ascii())?;
    let r = "AKQJT98765432".find(cs[1]).filter(|_| cs[1].is_ascii())?;
    Some(Card::new(s as Suit, r as Rank))
}

pub fn derive_contract(auction: &[Bid], dealer: Seat) -> Option<(Contract, Seat)> {
    let mut last: Option<usize> = None;
    for (i, b) in auction.iter().enumerate() {
        if !(b.is_pass || b.is_double || b.is_redouble) {
            last = Some(i);
        }
    }
    let li = last?;
    let lb = &auction[li];
    let bidder = |i: usize| ((dealer as usize + i) % 4) as Seat;
    let ns = seat_is_ns(bidder(li));
    let mut declarer = None;
    for (i, b) in auction[..=li].iter().enumerate() {
        if b.is_pass || b.is_double || b.is_redouble || b.suit != lb.suit {
            continue;
        }
        if seat_is_ns(bidder(i)) == ns {
            declarer = Some(bidder(i));
            break;
        }
    }
    let declarer = declarer.unwrap_or_else(|| bidder(li));
    let (mut dbl, mut rdbl) = (false, false);
    for b in &auction[li + 1..] {
        if b.is_double {
            dbl = true;
            rdbl = false;
        } else if b.is_redouble {
            rdbl = true;
        }
    }
    Some((Contract { level: lb.level as u8, suit: lb.suit.unwrap_or(NOTRUMP), doubled: dbl, redoubled: rdbl, declarer }, declarer))
}

fn replay_tricks(cards: &[Card], contract: Option<&Contract>, declarer: Option<Seat>) -> (Vec<Trick>, i64) {
    let (Some(contract), Some(declarer)) = (contract, declarer) else { return (vec![], 0) };
    if cards.is_empty() {
        return (vec![], 0);
    }
    let trump = if contract.suit == NOTRUMP { None } else { Some(contract.suit) };
    let mut leader = seat_next(declarer);
    let mut tricks = vec![];
    let mut dt = 0;
    let mut i = 0;
    while i + 4 <= cards.len() {
        let cs = cards[i..i + 4].to_vec();
        let mut w = 0;
        for j in 1..4 {
            let (c, wc) = (cs[j], cs[w]);
            if trump.is_some() && Some(c.suit) == trump && Some(wc.suit) != trump {
                w = j;
            } else if c.suit == wc.suit && c.rank < wc.rank {
                w = j;
            }
        }
        let winner = ((leader as usize + w) % 4) as Seat;
        tricks.push(Trick { cards: cs, leader, winner: Some(winner) });
        if seat_is_ns(winner) == seat_is_ns(declarer) {
            dt += 1;
        }
        leader = winner;
        i += 4;
    }
    (tricks, dt)
}

pub fn interpret_rs(token: &str, vul: Vulnerability) -> Option<(i64, i64)> {
    let t: Vec<char> = token.chars().collect();
    let mut i = 0;
    if t.is_empty() || !t[0].is_ascii_digit() {
        return None;
    }
    let level = t[0].to_digit(10)? as u8;
    i += 1;
    let up = |k: usize| t.get(k).map(|c| c.to_ascii_uppercase());
    let suit = if up(i) == Some('N') && up(i + 1) == Some('T') {
        i += 2;
        NOTRUMP
    } else {
        let s = "CDHS".find(up(i)?)?;
        i += 1;
        [CLUBS, DIAMONDS, HEARTS, SPADES][s]
    };
    let (mut dbl, mut rdbl) = (false, false);
    if up(i) == Some('X') && up(i + 1) == Some('X') {
        rdbl = true;
        i += 2;
    } else if up(i) == Some('X') {
        dbl = true;
        i += 1;
    }
    let declarer = seat_from_char(up(i)?)?;
    i += 1;
    let rest: String = t[i..].iter().collect();
    let c = Contract { level, suit, doubled: dbl, redoubled: rdbl, declarer };
    let target = c.target_tricks();
    let made = if rest == "=" {
        target
    } else if let Some(n) = rest.strip_prefix('+') {
        if n.is_empty() || !n.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        target + n.parse::<i32>().ok()?
    } else if let Some(n) = rest.strip_prefix('-') {
        if n.is_empty() || !n.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        target - n.parse::<i32>().ok()?
    } else {
        return None;
    };
    let score = calculate_contract_score(&c, made, vul.is_vulnerable(declarer)) as i64;
    Some(if seat_is_ns(declarer) { (score, -score) } else { (-score, score) })
}

pub fn parse_lin_text(text: &str, fixed: bool) -> Vec<LinDeal> {
    let flat = text.replace('\r', "").replace('\n', "");
    let tokens: Vec<&str> = flat.split('|').collect();
    let mut pairs: Vec<(String, &str)> = vec![];
    let mut i = 0;
    while i + 1 < tokens.len() {
        let key = tokens[i].trim().to_lowercase();
        if !key.is_empty() {
            pairs.push((key, tokens[i + 1]));
        }
        i += 2;
    }
    let mut deals: Vec<LinDeal> = vec![];
    let mut current: Option<LinDeal> = None;
    let mut play: Vec<Card> = vec![];
    let mut rs_values: Vec<String> = vec![];
    let rs_split = |v: &str| -> Vec<String> { v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect() };

    fn commit(current: &mut Option<LinDeal>, play: &mut Vec<Card>, deals: &mut Vec<LinDeal>, fixed: bool) {
        let Some(mut d) = current.take() else { return };
        if d.contract.is_none() && !d.auction.is_empty() {
            if let Some((c, dec)) = derive_contract(&d.auction, d.dealer) {
                d.contract = Some(c);
                d.declarer = Some(dec);
            }
        }
        let (tricks, dt) = replay_tricks(play, d.contract.as_ref(), d.declarer);
        d.played_cards = play.len();
        if !tricks.is_empty() {
            d.tricks = tricks;
            d.declarer_tricks = dt;
        }
        let scorable = !fixed || !d.tricks.is_empty();
        if d.ns_score == 0 && d.ew_score == 0 && scorable {
            if let (Some(c), Some(dec)) = (d.contract.as_ref(), d.declarer) {
                let score = calculate_contract_score(c, d.declarer_tricks as i32, d.vul.is_vulnerable(dec)) as i64;
                if seat_is_ns(dec) {
                    d.ns_score = score;
                    d.ew_score = -score;
                } else {
                    d.ew_score = score;
                    d.ns_score = -score;
                }
            }
        }
        deals.push(d);
        play.clear();
    }

    for (key, val) in &pairs {
        if key == "qx" {
            commit(&mut current, &mut play, &mut deals, fixed);
            let mut d = LinDeal::default();
            let v = val.trim().to_lowercase();
            if v.starts_with('o') || v.starts_with('c') {
                d.closed = v.starts_with('c');
                let num: String = v.chars().skip(1).filter(|c| c.is_ascii_digit()).collect();
                if !num.is_empty() {
                    d.board_number = num.parse().unwrap_or(0);
                }
            } else {
                let num: String = v.chars().filter(|c| c.is_ascii_digit()).collect();
                if !num.is_empty() {
                    d.board_number = num.parse().unwrap_or(0);
                }
            }
            current = Some(d);
            play.clear();
            continue;
        }
        let Some(d) = current.as_mut() else {
            if key == "rs" {
                rs_values = rs_split(val);
            }
            continue;
        };
        match key.as_str() {
            "md" => {
                let (dealer, hands) = parse_md(val, fixed);
                d.dealer = dealer;
                d.hands = hands;
            }
            "sv" => d.vul = lin_vul(&val.trim().to_lowercase()),
            "mb" => {
                if let Some(b) = parse_bid(val) {
                    d.auction.push(b);
                }
            }
            "pc" => {
                if let Some(c) = parse_card(val) {
                    play.push(c);
                }
            }
            "rs" => rs_values = rs_split(val),
            _ => {}
        }
    }
    commit(&mut current, &mut play, &mut deals, fixed);
    for (idx, d) in deals.iter_mut().enumerate() {
        if idx < rs_values.len() && d.ns_score == 0 && d.ew_score == 0 {
            if let Some((ns, ew)) = interpret_rs(&rs_values[idx], d.vul) {
                d.ns_score = ns;
                d.ew_score = if ew != 0 { ew } else { -ns };
            }
        }
    }
    deals
}

pub fn lin_run(d: &LinDeal) -> Option<BoardRun> {
    let contract = d.contract?;
    d.declarer?;
    let mut hands: [Vec<Card>; 4] = Default::default();
    for s in 0..4 {
        hands[s] = d.hands[s].clone().filter(|h| !h.is_empty())?;
    }
    Some(BoardRun {
        table: "closed".into(),
        board_number: d.board_number,
        pavlicek_id: String::new(),
        hands,
        auction: d.auction.clone(),
        tricks: d.tricks.clone(),
        contract: Some(contract),
        declarer_tricks: d.declarer_tricks,
        ns_score: d.ns_score,
        ew_score: d.ew_score,
        played: !d.tricks.is_empty(),
        ns_system: String::new(),
        ew_system: String::new(),
        vulnerability: Some(d.vul),
    })
}

pub fn file_deals(text: &str) -> Vec<crate::dealfile::FileDeal> {
    use crate::dealfile::{FileDeal, Recorded};
    let mut out: Vec<FileDeal> = vec![];
    let mut seen: Vec<Vec<Vec<Card>>> = vec![];
    for d in parse_lin_text(text, true) {
        let mut sorted: Vec<Vec<Card>> = vec![];
        let mut hands: [Option<Hand>; 4] = [None, None, None, None];
        for s in 0..4 {
            let Some(h) = d.hands[s].clone() else { sorted.clear(); break };
            let mut x = h.clone();
            x.sort_by_key(|c| (c.suit, c.rank));
            sorted.push(x);
            hands[s] = Some(Hand { cards: h });
        }
        if sorted.len() != 4 || seen.contains(&sorted) {
            continue;
        }
        seen.push(sorted);
        let n = out.len() as i64 + 1;
        let board = BoardState { board_number: n, dealer: d.dealer, vulnerability: Some(d.vul), hands, ..Default::default() };
        let recorded = d.contract.filter(|_| !d.tricks.is_empty() || d.ns_score != 0).map(|c| Recorded { contract: Some(c), ns_score: d.ns_score, tricks: if d.tricks.is_empty() { None } else { Some(d.declarer_tricks) } });
        out.push(FileDeal { board, contract: d.contract, has_auction: !d.auction.is_empty(), recorded });
    }
    out
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attach {
    pub paired: usize,
    pub alone: usize,
    pub skipped: usize,
}

pub fn attach(table: &mut crate::scoretab::Table, deals: &[LinDeal]) -> Attach {
    use crate::scoretab::Row;
    let mut out = Attach::default();
    for d in deals {
        let Some(mut run) = lin_run(d) else {
            out.skipped += 1;
            continue;
        };
        let same = |a: &[Vec<Card>; 4], b: &[Vec<Card>; 4]| (0..4).all(|s| {
            let (mut x, mut y) = (a[s].clone(), b[s].clone());
            x.sort_by_key(|c| (c.suit, c.rank));
            y.sort_by_key(|c| (c.suit, c.rank));
            x == y
        });
        let mate = table.rows.iter().position(|r| !r.closed && r.run.as_ref().map(|o| same(&o.hands, &run.hands)).unwrap_or(false));
        let target = match mate {
            Some(i) => {
                run.board_number = table.rows[i].board_number;
                out.paired += 1;
                run.board_number
            }
            None => {
                out.alone += 1;
                run.board_number
            }
        };
        table.rows.retain(|r| !(r.closed && r.board_number == target));
        let mut row = Row::from_run(&run, true, d.dealer, d.vul);
        row.ns_system = "LIN".into();
        row.ew_system = "LIN".into();
        table.rows.push(row);
    }
    table.recalc();
    out
}

pub fn load_database(s: &mut crate::State, path: &std::path::Path) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    let deals = parse_lin_text(&String::from_utf8_lossy(&bytes), true);
    if deals.is_empty() {
        return Err("No deals were found in the selected LIN file.".into());
    }
    let a = attach(&mut s.table, &deals);
    s.scores.open = true;
    let text = format!(
        "Loaded {} deal{} from {}.\n\n  {} paired with a board you played (same deal)\n  {} added to the score table on their own\n  {} skipped (no contract, or not all four hands)",
        deals.len(),
        if deals.len() == 1 { "" } else { "s" },
        path.display(),
        a.paired,
        a.alone,
        a.skipped
    );
    s.note.status = format!("LIN: {} closed-room deals loaded", a.paired + a.alone);
    s.cx.pending = Some(crate::commands_extra::Action::Text("Load closed-room database (LIN)".into(), text));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "qx|o1|md|3SAK2HQJ3D954CAQ76,S87HK94DAKJ2CKJT5,SQJ54H8765DQ6C932,|sv|o|mb|1N|mb|p|mb|3N!|mb|p|mb|p|mb|p|pc|H5|pc|H4|pc|HK|pc|H3|";

    #[test]
    fn standard_md_gives_dealer_and_south_first() {
        let d = &parse_lin_text(SAMPLE, true)[0];
        assert_eq!(d.dealer, NORTH);
        assert_eq!(d.hands[SOUTH as usize].as_ref().unwrap().len(), 13);
        assert_eq!(d.hands[WEST as usize].as_ref().unwrap()[0], Card::new(SPADES, 6));
        assert_eq!(d.hands[NORTH as usize].as_ref().unwrap()[0], Card::new(SPADES, 2));
        assert_eq!(d.hands[EAST as usize].as_ref().unwrap().len(), 13);
        let all: Vec<Card> = d.hands.iter().flatten().flatten().copied().collect();
        assert_eq!(all.len(), 52);
        assert_eq!(d.contract.unwrap().declarer, NORTH);
    }

    #[test]
    fn pyqt_md_puts_the_hands_on_other_seats() {
        let d = &parse_lin_text(SAMPLE, false)[0];
        assert_eq!(d.hands[NORTH as usize].as_ref().unwrap()[0], Card::new(SPADES, 0));
    }

    #[test]
    fn rs_token_scores() {
        let (ns, ew) = interpret_rs("3NTN=", Vulnerability::None).unwrap();
        assert_eq!((ns, ew), (400, -400));
        let (ns, _) = interpret_rs("5DXE-1", Vulnerability::None).unwrap();
        assert_eq!(ns, 100);
        assert!(interpret_rs("garbage", Vulnerability::None).is_none());
    }

    #[test]
    fn an_auction_without_play_is_not_scored_as_all_tricks_lost() {
        let t = "qx|o1|md|3SAK2HQJ3D954CAQ76,S87HK94DAKJ2CKJT5,SQJ54H8765DQ6C932,|sv|o|mb|1N|mb|p|mb|3N|mb|p|mb|p|mb|p|rs|3NTN+1,";
        let fixed = &parse_lin_text(t, true)[0];
        assert_eq!(fixed.ns_score, 430);
        let pyqt = &parse_lin_text(t, false)[0];
        assert!(pyqt.ns_score < 0);
    }
}
