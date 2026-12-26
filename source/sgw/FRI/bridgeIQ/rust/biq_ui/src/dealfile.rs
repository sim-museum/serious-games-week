// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Recorded {
    pub contract: Option<Contract>,
    pub ns_score: i64,
    pub tricks: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct FileDeal {
    pub board: BoardState,
    pub contract: Option<Contract>,
    pub has_auction: bool,
    pub recorded: Option<Recorded>,
}

impl FileDeal {
    pub fn preset(&self) -> Option<Contract> {
        if self.has_auction { None } else { self.contract }
    }
}

pub fn dealer_vul(number: i64) -> (Seat, Vulnerability) {
    crate::scoretab::dealer_vul(number)
}

fn full_hands(b: &BoardState) -> bool {
    (0..4).all(|s| b.hands[s].as_ref().map(|h| h.cards.len() == 13).unwrap_or(false))
}

pub fn read_file(path: &std::path::Path) -> Result<Vec<FileDeal>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let raw = match ext.as_str() {
        "pbn" => parse_pbn(&text),
        "bdl" => parse_bdl(&text),
        "sgw" => parse_sgw(&text)?,
        "lin" => crate::u13_lin::file_deals(&text),
        _ => return Err(format!("{} is not a deal file (.sgw, .pbn, .bdl or .lin).", path.display())),
    };
    let mut out = vec![];
    for mut d in raw {
        if !full_hands(&d.board) {
            continue;
        }
        d.board.board_number = out.len() as i64 + 1;
        out.push(d);
    }
    Ok(out)
}

fn pbn_vul(v: &str) -> Option<Vulnerability> {
    match v.trim() {
        "None" | "none" | "Love" | "love" | "-" | "0" => Some(Vulnerability::None),
        "NS" | "N-S" => Some(Vulnerability::NS),
        "EW" | "E-W" => Some(Vulnerability::EW),
        "All" | "Both" | "Both vulnerable" => Some(Vulnerability::Both),
        _ => None,
    }
}

pub fn pbn_deal(deal: &str) -> Option<[Option<Hand>; 4]> {
    let (first, rest) = match deal.split_once(':') {
        Some((a, b)) => (seat_from_char(a.trim().chars().next()?)?, b),
        None => (NORTH, deal),
    };
    let mut hands: [Option<Hand>; 4] = Default::default();
    for (i, h) in rest.split_whitespace().enumerate() {
        if i > 3 {
            break;
        }
        hands[((first as usize + i) % 4) as usize] = Some(Hand::from_pbn(h)?);
    }
    Some(hands)
}

pub fn parse_pbn(text: &str) -> Vec<FileDeal> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = vec![];
    for rec in text.split("\n\n") {
        if rec.trim().is_empty() {
            continue;
        }
        let mut tags: Vec<(String, String)> = vec![];
        for line in rec.lines() {
            let line = line.trim();
            if line.starts_with('[') && line.ends_with(']') {
                let inner = &line[1..line.len() - 1];
                if let Some((k, v)) = inner.split_once(' ') {
                    tags.push((k.to_string(), v.trim().trim_matches('"').to_string()));
                }
            }
        }
        let tag = |k: &str| tags.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str());
        let Some(deal) = tag("Deal") else { continue };
        let Some(hands) = pbn_deal(deal) else { continue };
        let number = tag("Board").and_then(|b| b.trim().parse::<i64>().ok());
        let (mut dealer, mut vul) = dealer_vul(number.unwrap_or(out.len() as i64 + 1));
        if let Some(d) = tag("Dealer").and_then(|d| d.chars().next()).and_then(seat_from_char) {
            dealer = d;
        }
        if let Some(v) = tag("Vulnerable").and_then(pbn_vul) {
            vul = v;
        }
        let board = BoardState { board_number: number.unwrap_or(0), dealer, vulnerability: Some(vul), hands, ..Default::default() };
        out.push(FileDeal { board, contract: None, has_auction: false, recorded: None });
    }
    out
}

pub fn parse_sgw(text: &str) -> Result<Vec<FileDeal>, String> {
    let f = biq_core::sgw::parse_sgw(text)?;
    Ok(f.boards
        .into_iter()
        .map(|b| {
            let mut hands: [Option<Hand>; 4] = Default::default();
            for s in 0..4 {
                if !b.hands[s].is_empty() {
                    hands[s] = Some(Hand { cards: b.hands[s].clone() });
                }
            }
            let board = BoardState { board_number: b.number, dealer: b.dealer, vulnerability: Some(b.vul), hands, ..Default::default() };
            let recorded = b.ns_score.map(|ns| Recorded { contract: b.contract, ns_score: ns, tricks: b.declarer_tricks });
            FileDeal { board, contract: b.contract, has_auction: !b.auction.is_empty(), recorded }
        })
        .collect())
}

fn rank_of(tok: &str) -> Option<Rank> {
    match tok {
        "10" => rank_from_str("T"),
        t if t.len() == 1 => rank_from_str(t),
        _ => None,
    }
}

fn suit_hand(lines: [&str; 4]) -> Option<Hand> {
    let mut cards = vec![];
    for (si, l) in lines.iter().enumerate() {
        for tok in l.split_whitespace() {
            if let Some(r) = rank_of(tok) {
                cards.push(Card::new(si as Suit, r));
            }
        }
    }
    if cards.is_empty() { None } else { Some(Hand { cards }) }
}

fn split_we(line: &str) -> (String, String) {
    let ch: Vec<char> = line.chars().collect();
    let (mut best_start, mut best_len) = (0usize, 0usize);
    let mut gap: Option<usize> = None;
    for (k, c) in ch.iter().enumerate() {
        if *c == ' ' {
            if gap.is_none() {
                gap = Some(k);
            }
        } else if let Some(g) = gap.take() {
            if k - g > best_len {
                best_len = k - g;
                best_start = g;
            }
        }
    }
    if let Some(g) = gap {
        if ch.len() - g > best_len {
            best_len = ch.len() - g;
            best_start = g;
        }
    }
    if best_len >= 4 && best_start > 0 {
        (ch[..best_start].iter().collect(), ch[best_start + best_len..].iter().collect())
    } else {
        (line.to_string(), String::new())
    }
}

fn card_block(lines: &[String]) -> [Option<Hand>; 4] {
    let get = |i: usize| lines.get(i).map(|s| s.as_str()).unwrap_or("");
    let mut hands: [Option<Hand>; 4] = Default::default();
    hands[NORTH as usize] = suit_hand([get(0), get(1), get(2), get(3)]);
    let (mut w, mut e) = (vec![], vec![]);
    for j in 4..8 {
        let (a, b) = split_we(get(j));
        w.push(a);
        e.push(b);
    }
    hands[WEST as usize] = suit_hand([&w[0], &w[1], &w[2], &w[3]]);
    hands[EAST as usize] = suit_hand([&e[0], &e[1], &e[2], &e[3]]);
    hands[SOUTH as usize] = suit_hand([get(8), get(9), get(10), get(11)]);
    hands
}

fn bdl_contract(value: &str) -> Option<Contract> {
    let v = value.trim().to_ascii_uppercase();
    if v.is_empty() || v == "PASSED" || v == "PASSED OUT" || v == "ALL PASS" {
        return None;
    }
    let b: Vec<char> = v.chars().collect();
    let level = b.first()?.to_digit(10)? as u8;
    let mut i = 1;
    let suit = match b.get(i)? {
        'S' => SPADES,
        'H' => HEARTS,
        'D' => DIAMONDS,
        'C' => CLUBS,
        'N' => NOTRUMP,
        _ => return None,
    };
    i += 1;
    if suit == NOTRUMP && b.get(i) == Some(&'T') {
        i += 1;
    }
    let mut x = 0;
    while x < 2 && b.get(i) == Some(&'X') {
        x += 1;
        i += 1;
    }
    Some(Contract { level, suit, doubled: x == 1, redoubled: x == 2, declarer: SOUTH })
}

fn bdl_vul(v: &str) -> Vulnerability {
    match v.trim().to_ascii_uppercase().as_str() {
        "NS" | "N-S" | "N/S" | "NORTH-SOUTH" => Vulnerability::NS,
        "EW" | "E-W" | "E/W" | "EAST-WEST" => Vulnerability::EW,
        "BOTH" | "ALL" | "B" => Vulnerability::Both,
        _ => Vulnerability::None,
    }
}

#[derive(Default)]
struct Acc {
    seen: bool,
    pavlicek: bool,
    hands: [Option<Hand>; 4],
    dealer: Seat,
    vul: Option<Vulnerability>,
    contract: Option<Contract>,
    declarer: Option<Seat>,
    has_auction: bool,
    score: Option<i64>,
    diff: Option<i64>,
    number: Option<i64>,
}

impl Acc {
    fn valid(&self) -> bool {
        self.hands.iter().any(|h| h.is_some()) || self.pavlicek
    }

    fn finish(mut self, out: &mut Vec<FileDeal>) {
        if !self.valid() {
            return;
        }
        let decl = self.declarer;
        if let (Some(c), Some(d)) = (self.contract.as_mut(), decl) {
            c.declarer = d;
        }
        let number = self.number.unwrap_or(out.len() as i64 + 1);
        let (_, dv) = dealer_vul(number);
        let board = BoardState { board_number: number, dealer: self.dealer, vulnerability: Some(self.vul.unwrap_or(dv)), hands: self.hands, ..Default::default() };
        let recorded = self.score.map(|sc| {
            let ns = match self.contract {
                Some(c) if !seat_is_ns(c.declarer) => -sc,
                _ => sc,
            };
            let tricks = match (self.contract, self.diff) {
                (Some(c), Some(d)) => Some(c.target_tricks() as i64 + d),
                _ => None,
            };
            Recorded { contract: self.contract, ns_score: ns, tricks }
        });
        out.push(FileDeal { board, contract: self.contract, has_auction: self.has_auction, recorded });
    }
}

pub fn parse_bdl(text: &str) -> Vec<FileDeal> {
    let mut out = vec![];
    let mut acc = Acc::default();
    let mut cards: Option<Vec<String>> = None;
    for raw in text.replace("\r\n", "\n").lines() {
        let stripped = raw.trim();
        if stripped.is_empty() {
            continue;
        }
        if stripped.starts_with("===") || stripped.starts_with("---") || stripped.starts_with("****") {
            std::mem::take(&mut acc).finish(&mut out);
            cards = None;
            continue;
        }
        let Some((before, after)) = raw.split_once(':') else { continue };
        let key = before.trim().to_ascii_lowercase();
        if key.is_empty() || key == "." {
            if let Some(c) = cards.as_mut() {
                c.push(after.to_string());
                if c.len() >= 12 {
                    acc.hands = card_block(c);
                    cards = None;
                }
            }
            continue;
        }
        cards = None;
        acc.seen = true;
        let value = after.trim();
        match key.as_str() {
            "board" | "board number" | "board#" => {
                if let Ok(n) = value.parse::<i64>() {
                    acc.number = Some(n);
                }
            }
            "pavlicek" | "deal id" | "deal_id" | "deal" => acc.pavlicek = !value.is_empty() || acc.pavlicek,
            "deal-text" | "deal_text" | "description" => {
                if let Some(p) = value.find('#') {
                    let digits: String = value[p + 1..].chars().take_while(|c| c.is_ascii_digit()).collect();
                    if let Ok(n) = digits.parse::<i64>() {
                        acc.number = Some(n);
                    }
                }
            }
            "dealer" => {
                if let Some(d) = value.chars().next().and_then(seat_from_char) {
                    acc.dealer = d;
                }
            }
            "vulnerability" | "vul" | "vuln" => acc.vul = Some(bdl_vul(value)),
            "contract" => {
                acc.contract = bdl_contract(value);
                for tok in value.split_whitespace() {
                    let up = tok.to_ascii_uppercase();
                    if ["NORTH", "EAST", "SOUTH", "WEST"].contains(&up.as_str()) {
                        acc.declarer = seat_from_char(up.chars().next().unwrap());
                        break;
                    }
                }
            }
            "declarer" => {
                if let Some(d) = value.chars().next().and_then(seat_from_char) {
                    acc.declarer = Some(d);
                }
            }
            "bids" | "bidding" | "auction" => acc.has_auction = true,
            "cards" => cards = Some(vec![value.to_string()]),
            "result" => {
                let parts: Vec<&str> = value.split_whitespace().collect();
                if parts.len() >= 4 {
                    if let Ok(s) = parts[3].parse::<i64>() {
                        acc.score = Some(s);
                    }
                    acc.diff = match parts[2] {
                        "=" => Some(0),
                        t => t.trim_start_matches('+').parse::<i64>().ok(),
                    };
                }
            }
            _ => {}
        }
    }
    acc.finish(&mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const PBN: &str = "[Event \"x\"]\r\n[Board \"2\"]\r\n[Deal \"N:AKQJ.T98.765.432 T987.AKQ.J32.AK5 6543.J76.AKQ.QJ6 2.5432.T984.T987\"]\r\n\r\n[Board \"3\"]\r\n[Dealer \"W\"]\r\n[Vulnerable \"Love\"]\r\n[Deal \"S:AKQJ.T98.765.432 T987.AKQ.J32.AK5 6543.J76.AKQ.QJ6 2.5432.T984.T987\"]\r\n";

    #[test]
    fn pbn_crlf_tags_and_first_seat() {
        let d = parse_pbn(PBN);
        assert_eq!(d.len(), 2);
        assert_eq!((d[0].board.dealer, d[0].board.vul()), (1, Vulnerability::NS));
        assert_eq!(d[1].board.dealer, WEST);
        assert_eq!(d[1].board.vul(), Vulnerability::None);
        assert_eq!(d[1].board.hands[SOUTH as usize].as_ref().unwrap().cards.len(), 13);
        assert_eq!(d[1].board.hands[SOUTH as usize].as_ref().unwrap().to_pbn(), Hand::from_pbn("AKQJ.T98.765.432").unwrap().to_pbn());
    }

    #[test]
    fn bdl_contract_and_declarer() {
        let c = bdl_contract("4sx   West     +1").unwrap();
        assert_eq!((c.level, c.suit, c.doubled, c.redoubled), (4, SPADES, true, false));
        assert_eq!(bdl_contract("3nt").unwrap().suit, NOTRUMP);
        assert!(bdl_contract("passed").is_none());
    }
}
