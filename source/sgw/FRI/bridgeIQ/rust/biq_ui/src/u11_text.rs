// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::models::*;
use biq_core::scoring::{calculate_contract_score, diff_to_imps};

fn sym(s: Suit) -> &'static str {
    ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}", "NT"][s as usize]
}

pub const IMP_TABLE: [(&str, i32); 25] = [
    ("0-10", 0),
    ("20-40", 1),
    ("50-80", 2),
    ("90-120", 3),
    ("130-160", 4),
    ("170-210", 5),
    ("220-260", 6),
    ("270-310", 7),
    ("320-360", 8),
    ("370-420", 9),
    ("430-490", 10),
    ("500-590", 11),
    ("600-740", 12),
    ("750-890", 13),
    ("900-1090", 14),
    ("1100-1290", 15),
    ("1300-1490", 16),
    ("1500-1740", 17),
    ("1750-1990", 18),
    ("2000-2240", 19),
    ("2250-2490", 20),
    ("2500-2990", 21),
    ("3000-3490", 22),
    ("3500-3990", 23),
    ("4000+", 24),
];

pub fn imp_range(label: &str) -> (i64, Option<i64>) {
    if let Some(l) = label.strip_suffix('+') {
        return (l.parse().unwrap(), None);
    }
    let (a, b) = label.split_once('-').unwrap();
    (a.parse().unwrap(), Some(b.parse().unwrap()))
}

fn centre(t: &str, w: usize) -> String {
    let n = t.chars().count();
    if n >= w {
        return t.to_string();
    }
    let left = (w - n) / 2;
    format!("{}{}{}", " ".repeat(left), t, " ".repeat(w - n - left))
}

pub fn grid(head: &[&str], rows: &[Vec<String>], left_first: bool) -> String {
    let mut w: Vec<usize> = head.iter().map(|h| h.chars().count()).collect();
    for r in rows {
        for (i, c) in r.iter().enumerate() {
            w[i] = w[i].max(c.chars().count());
        }
    }
    let line = |cells: Vec<String>| -> String {
        cells
            .iter()
            .enumerate()
            .map(|(i, c)| if i == 0 && left_first { format!("{:<w$}", c, w = w[i]) } else { centre(c, w[i]) })
            .collect::<Vec<_>>()
            .join("  |  ")
    };
    let mut out = String::new();
    out.push_str(&line(head.iter().map(|h| h.to_string()).collect()));
    out.push('\n');
    out.push_str(&w.iter().map(|n| "-".repeat(*n)).collect::<Vec<_>>().join("--+--"));
    out.push('\n');
    for r in rows {
        out.push_str(&line(r.clone()));
        out.push('\n');
    }
    out
}

pub fn imp_text() -> String {
    let rows: Vec<Vec<String>> = IMP_TABLE.iter().map(|(p, i)| vec![p.to_string(), i.to_string()]).collect();
    format!("International Match Points (IMP) Scale\n\n{}\nNote: Negative differences give negative IMPs\n", grid(&["Point Difference", "IMPs"], &rows, false))
}

pub fn imp_table_mismatches() -> Vec<String> {
    let mut bad = vec![];
    for d in (0..=6000i64).step_by(10) {
        let want = IMP_TABLE.iter().find(|(l, _)| {
            let (lo, hi) = imp_range(l);
            d >= lo && hi.map(|h| d <= h).unwrap_or(true)
        });
        let have = diff_to_imps(d);
        match want {
            Some((_, i)) if *i == have => {}
            Some((l, i)) => bad.push(format!("{d}: table row {l} says {i}, engine {have}")),
            None => bad.push(format!("{d}: in no table row (engine {have})")),
        }
    }
    bad
}

pub const BREAKS: [(i32, &[(&str, &str)]); 7] = [
    (2, &[("1-1", "52"), ("2-0", "48")]),
    (3, &[("2-1", "78"), ("3-0", "22")]),
    (4, &[("3-1", "50"), ("2-2", "41"), ("4-0", "10")]),
    (5, &[("3-2", "68"), ("4-1", "28"), ("5-0", "4")]),
    (6, &[("4-2", "48"), ("3-3", "36"), ("5-1", "15"), ("6-0", "1")]),
    (7, &[("4-3", "62"), ("5-2", "31"), ("6-1", "7"), ("7-0", "0.5")]),
    (8, &[("5-3", "47"), ("4-4", "33"), ("6-2", "17"), ("7-1", "3"), ("8-0", "0.2")]),
];

pub const HCP: [(i32, f64); 38] = [
    (0, 0.36),
    (1, 0.79),
    (2, 1.36),
    (3, 2.46),
    (4, 3.85),
    (5, 5.19),
    (6, 6.55),
    (7, 8.03),
    (8, 8.89),
    (9, 9.36),
    (10, 9.41),
    (11, 8.94),
    (12, 8.03),
    (13, 6.91),
    (14, 5.69),
    (15, 4.42),
    (16, 3.31),
    (17, 2.36),
    (18, 1.61),
    (19, 1.04),
    (20, 0.64),
    (21, 0.38),
    (22, 0.21),
    (23, 0.11),
    (24, 0.056),
    (25, 0.026),
    (26, 0.012),
    (27, 0.0049),
    (28, 0.0019),
    (29, 0.00067),
    (30, 0.00022),
    (31, 0.000064),
    (32, 0.000017),
    (33, 0.0000039),
    (34, 0.0000008),
    (35, 0.00000013),
    (36, 0.000000018),
    (37, 0.0000000020),
];

pub const FINESSES: [(&str, &str); 9] = [
    ("Simple finesse (50%)", "50%"),
    ("Either of two finesses", "75%"),
    ("Both of two finesses", "25%"),
    ("AQ10 - play for K or J", "76%"),
    ("AJ10 - play for K or Q", "76%"),
    ("KJ9 - double finesse", "24%"),
    ("AQ9 - double finesse for J", "26%"),
    ("8 card fit - drop vs finesse", "52% finesse"),
    ("9 card fit - drop vs finesse", "52% drop"),
];

pub fn hcp_cell(p: f64) -> String {
    if p >= 0.01 {
        format!("{p:.2}%")
    } else if p >= 0.0001 {
        format!("{p:.4}%")
    } else {
        let s = format!("{p:.1e}");
        let (m, e) = s.split_once('e').unwrap();
        format!("{m}e{e}%")
    }
}

pub fn probabilities_text() -> String {
    let mut out = String::from("Suit Break Probabilities\n\n");
    let mut rows: Vec<Vec<String>> = vec![];
    for (n, ds) in BREAKS.iter() {
        for (i, (d, p)) in ds.iter().enumerate() {
            rows.push(vec![if i == 0 { n.to_string() } else { String::new() }, d.to_string(), format!("{p}%")]);
        }
    }
    out.push_str(&grid(&["Cards Out", "Distribution", "Probability %"], &rows, false));
    out.push_str("\nA Priori HCP Distribution\n\n");
    let rows: Vec<Vec<String>> = HCP.iter().map(|(h, p)| vec![h.to_string(), hcp_cell(*p)]).collect();
    out.push_str(&grid(&["HCP", "Probability %"], &rows, false));
    out.push_str("\nCommon Finesse Probabilities\n\n");
    let rows: Vec<Vec<String>> = FINESSES.iter().map(|(a, b)| vec![a.to_string(), b.to_string()]).collect();
    out.push_str(&grid(&["Situation", "Success Rate"], &rows, true));
    out
}

pub fn break_exact(n: i32, a: i32) -> f64 {
    fn comb(n: i64, k: i64) -> f64 {
        if k < 0 || k > n {
            return 0.0;
        }
        let mut r = 1.0f64;
        for i in 0..k {
            r = r * (n - i) as f64 / (i + 1) as f64;
        }
        r
    }
    let b = n - a;
    let one = comb(n as i64, a as i64) * comb(26 - n as i64, 13 - a as i64) / comb(26, 13);
    if a == b { 100.0 * one } else { 100.0 * 2.0 * one }
}

pub fn hcp_exact(h: usize) -> f64 {
    fn comb(n: u64, k: u64) -> f64 {
        let mut r = 1.0f64;
        for i in 0..k {
            r = r * (n - i) as f64 / (i + 1) as f64;
        }
        r
    }
    let mut ways = vec![vec![0.0f64; 41]; 14];
    ways[0][0] = 1.0;
    for pts in [4usize, 3, 2, 1] {
        for _ in 0..4 {
            for c in (0..13).rev() {
                for p in (0..41 - pts).rev() {
                    let w = ways[c][p];
                    if w > 0.0 {
                        ways[c + 1][p + pts] += w;
                    }
                }
            }
        }
    }
    let mut total = 0.0;
    for c in 0..=13usize {
        if h < ways[c].len() {
            total += ways[c][h] * comb(36, (13 - c) as u64);
        }
    }
    100.0 * total / comb(52, 13)
}

pub const TRICK_SCORE_LABELS: [(&str, i32, Suit); 9] = [
    ("1\u{2663}/1\u{2666}", 1, CLUBS),
    ("1\u{2665}/1\u{2660}", 1, HEARTS),
    ("1NT", 1, NOTRUMP),
    ("2\u{2663}/2\u{2666}", 2, CLUBS),
    ("2\u{2665}/2\u{2660}", 2, HEARTS),
    ("2NT", 2, NOTRUMP),
    ("3\u{2663}/3\u{2666}", 3, CLUBS),
    ("3\u{2665}/3\u{2660}", 3, HEARTS),
    ("3NT", 3, NOTRUMP),
];

fn contract(level: u8, suit: Suit, d: u8) -> Contract {
    Contract { level, suit, doubled: d == 1, redoubled: d == 2, declarer: SOUTH }
}

pub fn trick_points(level: u8, suit: Suit) -> i32 {
    let s = calculate_contract_score(&contract(level, suit, 0), 6 + level as i32, false);
    if s >= 400 { s - 300 } else { s - 50 }
}

pub fn trick_scores() -> Vec<[String; 4]> {
    TRICK_SCORE_LABELS
        .iter()
        .map(|(l, lv, su)| {
            let t = trick_points(*lv as u8, *su);
            [l.to_string(), t.to_string(), (2 * t).to_string(), (4 * t).to_string()]
        })
        .collect()
}

pub const PYQT_UNDERTRICKS: [[&str; 7]; 5] = [
    ["1 down", "50", "100", "100", "200", "200", "400"],
    ["2 down", "100", "200", "300", "500", "600", "1000"],
    ["3 down", "150", "300", "500", "800", "1000", "1600"],
    ["4 down", "200", "400", "800", "1100", "1400", "2200"],
    ["5 down", "250", "500", "1100", "1400", "1800", "2800"],
];

pub fn undertricks() -> Vec<[String; 7]> {
    (1..=5)
        .map(|down| {
            let mut row = [format!("{down} down"), String::new(), String::new(), String::new(), String::new(), String::new(), String::new()];
            let mut k = 1;
            for d in 0..3u8 {
                for vul in [false, true] {
                    let c = contract(4, HEARTS, d);
                    row[k] = (-calculate_contract_score(&c, 10 - down, vul)).to_string();
                    k += 1;
                }
            }
            row
        })
        .collect()
}

pub fn undertrick_diffs() -> Vec<(usize, usize, String, String)> {
    let mut out = vec![];
    for (r, row) in undertricks().iter().enumerate() {
        for c in 0..7 {
            if row[c] != PYQT_UNDERTRICKS[r][c] {
                out.push((r, c, PYQT_UNDERTRICKS[r][c].to_string(), row[c].clone()));
            }
        }
    }
    out
}

pub fn bonuses() -> Vec<[String; 3]> {
    let sc = |c: Contract, t: i32, v: bool| calculate_contract_score(&c, t, v);
    let both = |f: &dyn Fn(bool) -> i32| [f(false).to_string(), f(true).to_string()];
    let mut rows: Vec<[String; 3]> = vec![];
    let mut add = |label: &str, v: [String; 2]| rows.push([label.to_string(), v[0].clone(), v[1].clone()]);
    add("Partscore bonus", both(&|v| sc(contract(1, CLUBS, 0), 7, v) - trick_points(1, CLUBS)));
    add("Game bonus", both(&|v| sc(contract(3, NOTRUMP, 0), 9, v) - trick_points(3, NOTRUMP)));
    let game = |v: bool| sc(contract(3, NOTRUMP, 0), 9, v) - trick_points(3, NOTRUMP);
    add("Small slam bonus", both(&|v| sc(contract(6, CLUBS, 0), 12, v) - 6 * 20 - game(v)));
    add("Grand slam bonus", both(&|v| sc(contract(7, CLUBS, 0), 13, v) - 7 * 20 - game(v)));
    add("Making doubled contract", both(&|v| sc(contract(1, CLUBS, 1), 7, v) - 2 * trick_points(1, CLUBS) - 50));
    add("Making redoubled contract", both(&|v| sc(contract(1, CLUBS, 2), 7, v) - 4 * trick_points(1, CLUBS) - 50));
    add("Overtrick (undoubled, minor)", both(&|v| sc(contract(1, CLUBS, 0), 8, v) - sc(contract(1, CLUBS, 0), 7, v)));
    add("Overtrick (undoubled, major/NT)", both(&|v| sc(contract(1, HEARTS, 0), 8, v) - sc(contract(1, HEARTS, 0), 7, v)));
    add("Overtrick (doubled)", both(&|v| sc(contract(1, CLUBS, 1), 8, v) - sc(contract(1, CLUBS, 1), 7, v)));
    add("Overtrick (redoubled)", both(&|v| sc(contract(1, CLUBS, 2), 8, v) - sc(contract(1, CLUBS, 2), 7, v)));
    for r in rows.iter_mut() {
        if r[0].starts_with("Making") {
            r[1] = format!("+{}", r[1]);
            r[2] = format!("+{}", r[2]);
        }
    }
    rows
}

pub fn scoring_text() -> String {
    let t: Vec<Vec<String>> = trick_scores().iter().map(|r| r.to_vec()).collect();
    let u: Vec<Vec<String>> = undertricks().iter().map(|r| r.to_vec()).collect();
    let b: Vec<Vec<String>> = bonuses().iter().map(|r| r.to_vec()).collect();
    format!(
        "Trick Scores (points per contract, before any bonus)\n\n{}\nUndertricks (penalty to the defenders' score)\n\n{}\nBonuses\n\n{}",
        grid(&["Contract", "Undoubled", "Doubled", "Redoubled"], &t, true),
        grid(&["Result", "NV Undbl", "Vul Undbl", "NV Dbl", "Vul Dbl", "NV Rdbl", "Vul Rdbl"], &u, true),
        grid(&["Bonus Type", "Non-Vul", "Vulnerable"], &b, true)
    )
}

pub const SEATS4: [Seat; 4] = [NORTH, EAST, SOUTH, WEST];

pub fn hands_to_pbn(h: &[Hand; 4]) -> String {
    format!("N:{}", SEATS4.iter().map(|s| h[*s as usize].to_pbn()).collect::<Vec<_>>().join(" "))
}

pub fn distribution(h: &Hand) -> String {
    let mut l: Vec<usize> = [SPADES, HEARTS, DIAMONDS, CLUBS].iter().map(|s| h.suit_length(*s)).collect();
    l.sort_by(|a, b| b.cmp(a));
    l.iter().map(|n| n.to_string()).collect::<Vec<_>>().join("-")
}

pub fn deal_info(h: &[Hand; 4]) -> String {
    let mut lines: Vec<String> = SEATS4.iter().map(|s| format!("{}: {} HCP, {}", seat_to_char(*s), h[*s as usize].hcp(), distribution(&h[*s as usize]))).collect();
    let total: i32 = h.iter().map(|x| x.hcp()).sum();
    lines.push(format!("\nTotal HCP: {total}"));
    let n = biq_core::pavlicek::deal_to_number(&h[0], &h[1], &h[2]);
    lines.push(format!("\nPavlicek (base-72): {}", biq_core::pavlicek::format_deal_base72(n)));
    lines.join("\n")
}

fn complete(h: &[Option<Hand>; 4]) -> Result<[Hand; 4], String> {
    let names = ["North", "East", "South", "West"];
    let mut out: [Hand; 4] = Default::default();
    let mut seen = [false; 52];
    for s in 0..4 {
        match &h[s] {
            Some(x) if x.cards.len() == 13 => out[s] = x.clone(),
            Some(x) => return Err(format!("{} holds {} cards, not 13.", names[s], x.cards.len())),
            None => return Err(format!("{}'s hand is missing.", names[s])),
        }
        for c in &out[s].cards {
            if std::mem::replace(&mut seen[c.code52() as usize], true) {
                return Err(format!("The {} of {} is in two hands.", rank_to_char(c.rank), suit_to_char(c.suit)));
            }
        }
    }
    Ok(out)
}

pub fn code_to_hands(code: &str) -> Result<[Hand; 4], String> {
    let code = code.trim();
    if code.is_empty() {
        return Err("Please enter a hand code to convert.".into());
    }
    let n = biq_core::pavlicek::parse_deal_number(code).ok_or("That is not a hand code (a base-72 deal id).")?;
    let d = biq_core::pavlicek::number_to_deal(n).ok_or("That hand code is out of range.")?;
    Ok([0, 1, 2, 3].map(|i| Hand { cards: d[i].clone() }))
}

pub fn pbn_to_hands(pbn: &str) -> Result<[Hand; 4], String> {
    let pbn = pbn.trim();
    if pbn.is_empty() {
        return Err("Please enter a PBN deal to convert.".into());
    }
    let (first, rest) = match pbn.split_once(':') {
        Some((a, b)) => (a.trim().chars().next().and_then(seat_from_char).ok_or("Unknown seat in the PBN deal.")?, b.trim()),
        None => (NORTH, pbn),
    };
    let parts: Vec<&str> = rest.split_whitespace().collect();
    if parts.len() != 4 {
        return Err(format!("Expected 4 hands, got {}", parts.len()));
    }
    let mut hands: [Option<Hand>; 4] = Default::default();
    for (i, p) in parts.iter().enumerate() {
        hands[(first as usize + i) % 4] = Some(Hand::from_pbn(p).ok_or_else(|| format!("Cannot read the hand {p}."))?);
    }
    complete(&hands)
}

pub fn hands_to_code(h: &[Hand; 4]) -> String {
    biq_core::pavlicek::format_deal_base72(biq_core::pavlicek::deal_to_number(&h[0], &h[1], &h[2]))
}

#[derive(Clone, Debug, Default)]
pub struct RecInput {
    pub dealer: Seat,
    pub auction: Vec<Bid>,
    pub tricks: Vec<Trick>,
    pub current: Option<Trick>,
    pub hands: [Vec<Card>; 4],
    pub visible: [bool; 4],
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    pub auction: Vec<[String; 4]>,
    pub tricks: Vec<(char, [String; 4], char)>,
    pub unseen: Vec<(char, String)>,
}

pub fn rec_bid(b: &Bid) -> String {
    if b.is_pass {
        "-".into()
    } else if b.is_double {
        "X".into()
    } else if b.is_redouble {
        "XX".into()
    } else {
        match b.suit {
            Some(s) if s != NOTRUMP => format!("{}{}", b.level, sym(s)),
            _ => format!("{}NT", b.level),
        }
    }
}

fn card_text(c: &Card) -> String {
    format!("{}{}", sym(c.suit), rank_to_char(c.rank))
}

pub fn auction_complete(a: &[Bid]) -> bool {
    if a.len() < 4 {
        return false;
    }
    let mut passes = 0;
    let mut has_bid = false;
    for b in a {
        if !b.is_pass {
            has_bid = true;
            passes = 0;
        } else {
            passes += 1;
        }
    }
    (has_bid && passes >= 3) || (!has_bid && passes >= 4)
}

pub fn record(inp: &RecInput) -> Record {
    let mut rec = Record::default();
    if !inp.auction.is_empty() {
        let mut cells: Vec<String> = vec!["-".to_string(); inp.dealer as usize];
        cells.extend(inp.auction.iter().map(rec_bid));
        if !auction_complete(&inp.auction) {
            cells.push("?".into());
        }
        for ch in cells.chunks(4) {
            let mut row: [String; 4] = Default::default();
            for (i, c) in ch.iter().enumerate() {
                row[i] = c.clone();
            }
            rec.auction.push(row);
        }
    }
    for t in &inp.tricks {
        let mut cards: [String; 4] = Default::default();
        for (i, c) in t.cards.iter().enumerate() {
            cards[((t.leader as usize) + i) % 4] = card_text(c);
        }
        for c in cards.iter_mut() {
            if c.is_empty() {
                *c = "?".into();
            }
        }
        rec.tricks.push((seat_to_char(t.leader), cards, t.winner.map(seat_to_char).unwrap_or(' ')));
    }
    let unseen: Vec<Seat> = SEATS4.iter().copied().filter(|s| !inp.visible[*s as usize]).collect();
    if inp.visible.iter().all(|v| !v) || unseen.is_empty() {
        return rec;
    }
    let suits = [SPADES, HEARTS, DIAMONDS, CLUBS];
    let mut played = [[false; 13]; 4];
    let mut count = [0i32; 4];
    let mut void = [[false; 4]; 4];
    let mut walk = |t: &Trick| {
        if t.cards.is_empty() {
            return;
        }
        let lead = t.cards[0].suit;
        for (i, c) in t.cards.iter().enumerate() {
            let seat = (t.leader as usize + i) % 4;
            played[c.suit as usize][c.rank as usize] = true;
            if unseen.contains(&(seat as Seat)) {
                count[seat] += 1;
                if c.suit != lead {
                    void[seat][lead as usize] = true;
                }
            }
        }
    };
    for t in &inp.tricks {
        walk(t);
    }
    if let Some(t) = &inp.current {
        walk(t);
    }
    let mut remaining: [Vec<Rank>; 4] = Default::default();
    for su in suits {
        for r in 0..13u8 {
            if played[su as usize][r as usize] {
                continue;
            }
            let seen = (0..4).any(|s| inp.visible[s] && inp.hands[s].iter().any(|c| c.suit == su && c.rank == r));
            if !seen {
                remaining[su as usize].push(r);
            }
        }
    }
    let rem_total = |s: Seat| 13 - count[s as usize];
    let suit_total = |su: Suit| remaining[su as usize].len() as i32;
    let mut b = [[[0i32; 2]; 4]; 4];
    for &s in &unseen {
        for su in suits {
            b[s as usize][su as usize] = if void[s as usize][su as usize] { [0, 0] } else { [0, suit_total(su).min(rem_total(s))] };
        }
    }
    for _ in 0..8 {
        let mut changed = false;
        for su in suits {
            for &s in &unseen {
                let others_max: i32 = unseen.iter().filter(|h| **h != s).map(|h| b[*h as usize][su as usize][1]).sum();
                let new_lo = b[s as usize][su as usize][0].max(suit_total(su) - others_max);
                if new_lo > b[s as usize][su as usize][0] {
                    b[s as usize][su as usize][0] = new_lo;
                    changed = true;
                }
            }
        }
        for &s in &unseen {
            let sum_lo: i32 = suits.iter().map(|x| b[s as usize][*x as usize][0]).sum();
            for su in suits {
                let cap = rem_total(s) - (sum_lo - b[s as usize][su as usize][0]);
                let new_hi = b[s as usize][su as usize][1].min(cap.max(0));
                if new_hi < b[s as usize][su as usize][1] {
                    b[s as usize][su as usize][1] = new_hi;
                    changed = true;
                }
            }
        }
        for &s in &unseen {
            let sum_hi: i32 = suits.iter().map(|x| b[s as usize][*x as usize][1]).sum();
            for su in suits {
                let floor = rem_total(s) - (sum_hi - b[s as usize][su as usize][1]);
                if floor > b[s as usize][su as usize][0] {
                    b[s as usize][su as usize][0] = floor;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    for &s in &unseen {
        let mut line = format!("({} cards):  ", rem_total(s));
        for su in suits {
            let [lo, hi] = b[s as usize][su as usize];
            let others_all_void = unseen.iter().filter(|h| **h != s).all(|h| b[*h as usize][su as usize][1] == 0);
            let ranks = &remaining[su as usize];
            let body = if lo == 0 && hi == 0 {
                "\u{2014}".to_string()
            } else if others_all_void && !ranks.is_empty() {
                format!("{} ({})", ranks.iter().map(|r| rank_to_char(*r).to_string()).collect::<Vec<_>>().join(" "), ranks.len())
            } else if lo == hi {
                format!("({lo})")
            } else {
                format!("({lo}-{hi})")
            };
            line.push_str(&format!("{} {}   ", sym(su), body));
        }
        rec.unseen.push((seat_to_char(s), line));
    }
    rec
}

pub fn record_text(r: &Record) -> String {
    let mut out = String::from("Auction\n\n   N       E       S       W\n");
    if r.auction.is_empty() {
        out.push_str("   (no calls yet)\n");
    }
    for row in &r.auction {
        out.push_str(&format!("   {}\n", row.iter().map(|c| centre(c, 6)).collect::<Vec<_>>().join("  ")));
    }
    if !r.tricks.is_empty() {
        out.push_str("\nPlayed tricks (* = the card that won)\n\n   Lead    N       E       S       W\n");
        for (i, (lead, cards, win)) in r.tricks.iter().enumerate() {
            let cells: Vec<String> = (0..4)
                .map(|s| {
                    let mark = if seat_to_char(s as Seat) == *win { "*" } else { "" };
                    centre(&format!("{}{}", cards[s], mark), 6)
                })
                .collect();
            out.push_str(&format!("{:>2} {:^4}   {}\n", i + 1, lead, cells.join("  ")));
        }
    }
    if !r.unseen.is_empty() {
        out.push_str("\nCards still out (the hands you cannot see)\n\n");
        for (s, l) in &r.unseen {
            out.push_str(&format!("{s} {l}\n"));
        }
    }
    out
}

fn esc(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;")
}

pub struct ExportInput<'a> {
    pub number: i64,
    pub dealer: Seat,
    pub vul: Vulnerability,
    pub hands: &'a [Option<Hand>; 4],
    pub auction: &'a [Bid],
    pub tricks: &'a [Trick],
    pub contract: Option<Contract>,
    pub declarer_tricks: i64,
}

fn bid_symbol(b: &Bid) -> String {
    if b.is_pass {
        "Pass".into()
    } else if b.is_double {
        "X".into()
    } else if b.is_redouble {
        "XX".into()
    } else {
        match b.suit {
            Some(s) if s != NOTRUMP => format!("{}{}", b.level, sym(s)),
            _ => format!("{}NT", b.level),
        }
    }
}

pub fn export_html(b: &ExportInput) -> String {
    let hand_block = |seat: Seat| -> String {
        match &b.hands[seat as usize] {
            None => "<em>(hidden)</em>".to_string(),
            Some(h) => {
                let mut rows = vec![];
                for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
                    let mut ranks: Vec<Rank> = h.cards.iter().filter(|c| c.suit == su).map(|c| c.rank).collect();
                    ranks.sort();
                    let rstr: String = ranks.iter().map(|r| rank_to_char(*r)).collect();
                    let rstr = if rstr.is_empty() { "\u{2014}".to_string() } else { rstr };
                    let color = if su == HEARTS || su == DIAMONDS { "#c00" } else { "#000" };
                    rows.push(format!("<div><span style=\"color:{color}\">{}</span> {}</div>", sym(su), esc(&rstr)));
                }
                rows.join("\n")
            }
        }
    };
    let (n_block, e_block, s_block, w_block) = (hand_block(NORTH), hand_block(EAST), hand_block(SOUTH), hand_block(WEST));
    let mut auction_rows_html = String::new();
    if !b.auction.is_empty() {
        let mut cells: Vec<String> = vec!["\u{2014}".to_string(); b.dealer as usize];
        cells.extend(b.auction.iter().map(bid_symbol));
        let mut rows = vec![];
        for ch in cells.chunks(4) {
            let mut row: Vec<String> = ch.to_vec();
            while row.len() < 4 {
                row.push(String::new());
            }
            rows.push(format!("<tr>{}</tr>", row.iter().map(|c| format!("<td>{}</td>", esc(c))).collect::<String>()));
        }
        auction_rows_html = format!("<table class=\"auction\"><thead><tr><th>N</th><th>E</th><th>S</th><th>W</th></tr></thead><tbody>{}</tbody></table>", rows.join(""));
    }
    let mut play_html = String::new();
    if !b.tricks.is_empty() {
        let mut rows = vec![];
        for (i, t) in b.tricks.iter().enumerate() {
            let cards: Vec<String> = t
                .cards
                .iter()
                .enumerate()
                .map(|(j, c)| format!("<span title=\"{}\">{}</span>", seat_to_char(((t.leader as usize + j) % 4) as Seat), esc(&format!("{}{}", sym(c.suit), rank_to_char(c.rank)))))
                .collect();
            rows.push(format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                i + 1,
                seat_to_char(t.leader),
                cards.join(" "),
                t.winner.map(|w| seat_to_char(w).to_string()).unwrap_or_default()
            ));
        }
        play_html = format!(
            "<h2>Play</h2><table class=\"play\"><thead><tr><th>#</th><th>Lead</th><th>Cards (N E S W order from leader)</th><th>Won</th></tr></thead><tbody>{}</tbody></table>",
            rows.join("")
        );
    }
    let mut contract_line = "\u{2014}".to_string();
    if let Some(c) = &b.contract {
        contract_line = format!("{} by {}", esc(&c.to_str()), seat_to_char(c.declarer));
        if b.tricks.len() == 13 {
            contract_line.push_str(&format!(" \u{2014} {} tricks ({:+})", b.declarer_tricks, b.declarer_tricks - 6 - c.level as i64));
        }
    }
    let vul = match b.vul {
        Vulnerability::None => "None",
        Vulnerability::NS => "N-S",
        Vulnerability::EW => "E-W",
        Vulnerability::Both => "Both",
    };
    let auction_part = if auction_rows_html.is_empty() { String::new() } else { format!("<h2>Auction</h2>{auction_rows_html}") };
    format!(
        "<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\n<title>Board {num}</title>\n<style>\n  body {{ font: 14px sans-serif; max-width: 720px; margin: 1em auto;\n          color: #111; }}\n  .deal {{ display: grid;\n           grid-template-columns: 1fr 1fr 1fr;\n           gap: 4px; text-align: center;\n           border: 1px solid #888; padding: 12px;\n           background: #fafafa; }}\n  .deal > div {{ font-family: monospace; line-height: 1.45;\n                 white-space: pre; min-width: 8em; }}\n  .deal .north {{ grid-column: 2; }}\n  .deal .west  {{ grid-column: 1; text-align: right; }}\n  .deal .east  {{ grid-column: 3; text-align: left; }}\n  .deal .south {{ grid-column: 2; }}\n  table {{ border-collapse: collapse; margin-top: 12px; }}\n  th, td {{ border: 1px solid #ccc; padding: 3px 8px;\n            text-align: center; }}\n  .auction td {{ font-family: monospace; }}\n  .play td:nth-child(3) {{ font-family: monospace; }}\n  h1, h2 {{ margin-bottom: 4px; }}\n</style></head>\n<body>\n<h1>Board {num}</h1>\n<p><strong>Dealer:</strong> {dealer} &nbsp;\n   <strong>Vul:</strong> {vul} &nbsp;\n   <strong>Contract:</strong> {contract_line}</p>\n<div class=\"deal\">\n  <div class=\"north\">N<br>{n_block}</div>\n  <div class=\"west\">W<br>{w_block}</div>\n  <div class=\"east\">E<br>{e_block}</div>\n  <div class=\"south\">S<br>{s_block}</div>\n</div>\n{auction_part}\n{play_html}\n</body></html>\n",
        num = b.number,
        dealer = seat_to_char(b.dealer),
        vul = esc(vul),
    )
}

pub const ROSETTA_MD: &str = include_str!("u11_rosetta.md");

pub fn rosetta_text() -> String {
    let mut out = vec![];
    for l in ROSETTA_MD.lines() {
        let t = l.trim_end();
        if t.starts_with('|') {
            let cells: Vec<&str> = t.trim_matches('|').split('|').map(|c| c.trim()).collect();
            if cells.iter().all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':')) {
                continue;
            }
            out.push(cells.join("  |  ").replace("**", ""));
            continue;
        }
        let t = t.trim_start_matches('#').trim_start();
        out.push(t.replace("**", "").replace('`', ""));
    }
    out.join("\n")
}

pub const HELP_TEXT: &str = "Bridge - Quick Help

The menus at the top run the session:
  Deal > Next deal (Ctrl+N) - a new deal; Match control - closed-room match, scoring, comparison
  Deal > Enter a deal, Dealer and Vulnerability, Set Board Number, Load deal by number, Convert hand code / PBN
  Play > Hint, Undo, Claim, Compare, DD review (the first card that lost a trick double dummy)
  File > Print, Export HTML, Save / Retrieve / Check Configuration
  Help > Keys (Ctrl+/), Command palette (Ctrl+K) - type any command, reference tables
  Deal > Other ways to play: single deal, tournaments, match control, deal files, lesson decks

Views: Ctrl+1 table, Ctrl+2 analysis, Ctrl+3 compare;
  numpad 0 / F10 flips table and analysis;
  numpad 1-9 / F1-F9 magnify part of the window.
  Alt+T or Esc: from the analysis back to the table.

Bids: 1C-7N, P = pass, X = double.  Cards: suit then rank.
Ctrl+Shift+H open all hands, Ctrl+B bidding information.";

pub const HELP_KEPT: [&str; 4] = [
    "Views: Ctrl+1 table, Ctrl+2 analysis, Ctrl+3 compare;",
    "  numpad 0 / F10 flips table and analysis;",
    "  numpad 1-9 / F1-F9 magnify part of the window.",
    "Bids: 1C-7N, P = pass, X = double.  Cards: suit then rank.",
];

#[derive(Clone, Debug, Default)]
pub struct CfgView {
    pub version: String,
    pub players: [(String, String); 4],
    pub strength_ns: String,
    pub strength_ew: String,
    pub system_ns: String,
    pub system_ew: String,
    pub scoring: String,
    pub deal_source: String,
    pub comparison: String,
    pub single_click: bool,
    pub shdc: bool,
    pub swap_ns: bool,
    pub logging: bool,
    pub cheating: String,
}

pub fn pyb(b: bool) -> &'static str {
    if b { "True" } else { "False" }
}

pub fn config_summary(c: &CfgView) -> String {
    let p = |i: usize| format!("{} - {}", c.players[i].0, c.players[i].1);
    [
        "Bridge Configuration Summary".to_string(),
        "=".repeat(40),
        String::new(),
        format!("Version: {}", c.version),
        String::new(),
        "Players:".into(),
        format!("  North: {}", p(0)),
        format!("  East:  {}", p(1)),
        format!("  South: {}", p(2)),
        format!("  West:  {}", p(3)),
        String::new(),
        "Strength:".into(),
        format!("  N/S: {}", c.strength_ns),
        format!("  E/W: {}", c.strength_ew),
        String::new(),
        "Bidding Systems:".into(),
        format!("  N/S: {}", c.system_ns),
        format!("  E/W: {}", c.system_ew),
        String::new(),
        "Match Settings:".into(),
        format!("  Scoring: {}", c.scoring),
        format!("  Deal Source: {}", c.deal_source),
        format!("  Comparison: {}", c.comparison),
        String::new(),
        "Preferences:".into(),
        format!("  Single Click: {}", pyb(c.single_click)),
        format!("  Suit Layout: {}", if c.shdc { "SHDC" } else { "SHCD" }),
        format!("  Swap N/S when N declarer: {}", pyb(c.swap_ns)),
        format!("  Logging: {}", pyb(c.logging)),
        String::new(),
        format!("Cheating: {}", c.cheating),
    ]
    .join("\n")
}
