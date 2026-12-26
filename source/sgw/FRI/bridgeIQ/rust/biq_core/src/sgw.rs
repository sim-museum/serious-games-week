// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::board_log;
use crate::models::*;
use crate::pavlicek;
use std::path::Path;

pub const DOCTYPE: &str = "DOCTYPE: SGW 0.5";
pub const DOCTYPE_PREFIX: &str = "DOCTYPE: SGW";

pub const COMMENTARY: &str = "Commentary";
pub const ANALYSIS: &str = "Analysis";
pub const VERDICT: &str = "Verdict";
pub const DOUBLE_DUMMY: &str = "Double dummy";

const OLD_SYSTEM_WORDS: &str = "the game's own system (not named in the old file)";
const OLD_LEAD_CODE: &str = "-hiA-lo2-ln4-lwN-3cH-";
const OLD_SIGNAL_CODE: &str = "-ldA-lwN-paA-pwN-dcC-maH-mcH-pcY-dsN-dnN-";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Sgw,
    Bdl,
    Pbn,
}

impl Format {
    pub fn of_path(p: &Path) -> Option<Format> {
        match p.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "sgw" => Some(Format::Sgw),
            "bdl" => Some(Format::Bdl),
            "pbn" => Some(Format::Pbn),
            _ => None,
        }
    }
    pub fn of_name(s: &str) -> Option<Format> {
        Format::of_path(Path::new(&format!("x.{}", s.trim_start_matches('.'))))
    }
    pub fn ext(self) -> &'static str {
        match self {
            Format::Sgw => "sgw",
            Format::Bdl => "bdl",
            Format::Pbn => "pbn",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct PairConventions {
    pub system: String,
    pub leads: String,
    pub signals: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Section {
    pub label: String,
    pub paragraphs: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SgwBoard {
    pub number: i64,
    pub title: String,
    pub room: String,
    pub players: [String; 4],
    pub dealer: Seat,
    pub vul: Vulnerability,
    pub deal_code: String,
    pub hands: [Vec<Card>; 4],
    pub auction: Vec<Bid>,
    pub contract: Option<Contract>,
    pub tricks: Vec<Trick>,
    pub declarer_tricks: Option<i64>,
    pub ns_score: Option<i64>,
    pub sections: Vec<Section>,
}

impl Default for SgwBoard {
    fn default() -> Self {
        SgwBoard {
            number: 0,
            title: String::new(),
            room: String::new(),
            players: Default::default(),
            dealer: NORTH,
            vul: Vulnerability::None,
            deal_code: String::new(),
            hands: Default::default(),
            auction: vec![],
            contract: None,
            tricks: vec![],
            declarer_tricks: None,
            ns_score: None,
            sections: vec![],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SgwFile {
    pub description: String,
    pub scoring: String,
    pub conventions: [PairConventions; 2],
    pub boards: Vec<SgwBoard>,
}

const SEATS: [&str; 4] = ["North", "East", "South", "West"];
const SYM: [char; 4] = ['♠', '♥', '♦', '♣'];
const PAIRS: [&str; 2] = ["North-South", "East-West"];

pub fn seat_word(s: Seat) -> &'static str {
    SEATS[s as usize & 3]
}

fn seat_of_word(w: &str) -> Option<Seat> {
    let w = w.trim().trim_end_matches([',', ':', ';']).to_ascii_lowercase();
    match w.as_str() {
        "north" | "n" => Some(NORTH),
        "east" | "e" => Some(EAST),
        "south" | "s" => Some(SOUTH),
        "west" | "w" => Some(WEST),
        _ => None,
    }
}

fn suit_of_char(c: char) -> Option<Suit> {
    match c {
        '♠' | 'S' | 's' => Some(SPADES),
        '♥' | 'H' | 'h' => Some(HEARTS),
        '♦' | 'D' | 'd' => Some(DIAMONDS),
        '♣' | 'C' | 'c' => Some(CLUBS),
        _ => None,
    }
}

fn rank_text(r: Rank) -> String {
    if r == 4 { "10".into() } else { rank_to_char(r).to_string() }
}

pub fn card_text(c: Card) -> String {
    format!("{}{}", SYM[c.suit as usize], rank_text(c.rank))
}

pub fn parse_card(tok: &str) -> Option<Card> {
    let t = tok.trim().trim_end_matches(['+', '-', ',']);
    let mut it = t.chars();
    let first = it.next()?;
    if let Some(s) = suit_of_char(first) {
        if let Some(r) = rank_from_str(it.as_str()) {
            return Some(Card::new(s, r));
        }
    }
    let last = t.chars().last()?;
    let s = suit_of_char(last).filter(|_| SYM.contains(&last))?;
    let r = rank_from_str(&t[..t.len() - last.len_utf8()])?;
    Some(Card::new(s, r))
}

fn strain_text(s: Suit) -> String {
    if s == NOTRUMP { "NT".into() } else { SYM[s as usize].to_string() }
}

pub fn contract_text(c: &Contract) -> String {
    format!("{}{}{}", c.level, strain_text(c.suit), if c.redoubled { "XX" } else if c.doubled { "X" } else { "" })
}

pub fn call_text(b: &Bid) -> String {
    if b.is_pass {
        "Pass".into()
    } else if b.is_double {
        "X".into()
    } else if b.is_redouble {
        "XX".into()
    } else {
        format!("{}{}", b.level, strain_text(b.suit.unwrap_or(NOTRUMP)))
    }
}

fn parse_strain(s: &str) -> Option<Suit> {
    let u = s.to_ascii_uppercase();
    if u == "NT" || u == "N" {
        return Some(NOTRUMP);
    }
    let mut it = s.chars();
    let c = it.next()?;
    if it.next().is_some() {
        return None;
    }
    suit_of_char(c)
}

pub fn parse_call(tok: &str) -> Option<Bid> {
    let mut t = tok.trim();
    let mut alert = false;
    while let Some(r) = t.strip_suffix('*').or_else(|| t.strip_suffix('!')) {
        alert = true;
        t = r;
    }
    let mut b = match t.to_ascii_uppercase().as_str() {
        "PASS" | "P" => crate::game::pass(),
        "X" | "D" | "DBL" | "DOUBLE" => crate::game::double(),
        "XX" | "R" | "RDBL" | "REDOUBLE" => crate::game::redouble(),
        _ => {
            let level = t.chars().next()?.to_digit(10)? as i64;
            if !(1..=7).contains(&level) {
                return None;
            }
            crate::game::level_bid(level, parse_strain(&t[1..])?)
        }
    };
    b.alert = alert;
    Some(b)
}

fn parse_contract_text(s: &str) -> Option<Contract> {
    let s = s.trim();
    let (c, by) = match s.split_once(" by ") {
        Some((a, b)) => (a.trim(), Some(b.trim())),
        None => (s, None),
    };
    let mut x = 0;
    let mut core = c;
    while let Some(r) = core.strip_suffix('X').or_else(|| core.strip_suffix('x')) {
        x += 1;
        core = r;
    }
    let level = core.chars().next()?.to_digit(10)? as u8;
    let suit = parse_strain(&core[1..])?;
    let declarer = by.and_then(|w| w.split_whitespace().next()).and_then(seat_of_word).unwrap_or(SOUTH);
    Some(Contract { level, suit, doubled: x == 1, redoubled: x >= 2, declarer })
}

fn vul_words(v: Vulnerability) -> &'static str {
    match v {
        Vulnerability::None => "None",
        Vulnerability::NS => "North-South",
        Vulnerability::EW => "East-West",
        Vulnerability::Both => "Both",
    }
}

fn parse_vul(v: &str) -> Vulnerability {
    match v.trim().to_ascii_lowercase().replace(' ', "").as_str() {
        "north-south" | "ns" | "n-s" | "n/s" => Vulnerability::NS,
        "east-west" | "ew" | "e-w" | "e/w" => Vulnerability::EW,
        "both" | "all" | "b" => Vulnerability::Both,
        _ => Vulnerability::None,
    }
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn letters_to_symbols(text: &str) -> String {
    map_words(text, |w| {
        let b = w.as_bytes();
        if b.len() == 2 && (b'1'..=b'7').contains(&b[0]) && b"SHDC".contains(&b[1]) {
            return Some(format!("{}{}", w.chars().next().unwrap(), SYM[suit_of_char(b[1] as char).unwrap() as usize]));
        }
        if b"shdc".contains(&b[0]) && ((b.len() == 2 && b"AKQJT98765432".contains(&b[1])) || &w[1..] == "10") {
            let r = rank_from_str(&w[1..])?;
            return Some(format!("{}{}", SYM[suit_of_char(b[0] as char).unwrap() as usize], rank_text(r)));
        }
        None
    })
}

pub fn symbols_to_letters(text: &str) -> String {
    let ch: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < ch.len() {
        let c = ch[i];
        if let Some(k) = SYM.iter().position(|s| *s == c) {
            let prev_digit = i > 0 && ('1'..='7').contains(&ch[i - 1]);
            let next_rank = ch.get(i + 1).map(|n| "AKQJT98765432".contains(*n) || (*n == '1' && ch.get(i + 2) == Some(&'0'))).unwrap_or(false);
            if prev_digit {
                out.push(['S', 'H', 'D', 'C'][k]);
            } else if next_rank {
                out.push(['s', 'h', 'd', 'c'][k]);
            } else {
                out.push(['S', 'H', 'D', 'C'][k]);
            }
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

fn map_words(text: &str, f: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if !word.is_empty() {
            out.push_str(&f(word).unwrap_or_else(|| word.clone()));
            word.clear();
        }
    };
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    let mut cur = String::new();
    for w in text.split_whitespace() {
        if !cur.is_empty() && cur.chars().count() + 1 + w.chars().count() > width {
            lines.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(w);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

pub fn leads_in_words(c: &crate::play::native_lead::LeadConv) -> String {
    let small = |k: u8, nt: bool| match k {
        1 => "third from an even number, fifth from an odd one",
        2 => "second from an even number, fourth from an odd one",
        3 if nt => "the lowest card (attitude)",
        3 => "top of nothing",
        _ => "fourth best",
    };
    format!(
        "against a suit contract: the {} from ace-king, the {} from king-queen, {} from length{}; against notrump: the {} from ace-king, {} from length",
        if c.suit_ak_king { "king" } else { "ace" },
        if c.kq_queen { "queen" } else { "king" },
        small(c.suit_small, false),
        if c.mud { ", the middle card from three small (then up, then down)" } else { "" },
        if c.nt_ak_king { "king" } else { "ace" },
        small(c.nt_small, true),
    )
}

pub fn signals_in_words(signalling: bool, att_upside: bool, cnt_upside: bool) -> String {
    if !signalling {
        return "no signals".into();
    }
    format!(
        "attitude: {} encourages; count: {} shows an even number",
        if att_upside { "a low card" } else { "a high card" },
        if cnt_upside { "low-high" } else { "high-low" }
    )
}

pub fn default_conventions(ns_system: &str, ew_system: &str) -> [PairConventions; 2] {
    let leads = leads_in_words(&Default::default());
    let signals = signals_in_words(true, false, false);
    let sys = |s: &str| if s == "biq" { OLD_SYSTEM_WORDS.to_string() } else { s.to_string() };
    [
        PairConventions { system: sys(ns_system), leads: leads.clone(), signals: signals.clone() },
        PairConventions { system: sys(ew_system), leads, signals },
    ]
}

pub fn conventions_of(st: &crate::game::Settings) -> [PairConventions; 2] {
    let (ns, ew) = st.side_names();
    let names = [crate::bidding_systems::display_name(&ns), crate::bidding_systems::display_name(&ew)];
    let mut out: [PairConventions; 2] = Default::default();
    for i in 0..2 {
        let (lead, att, cnt) = match &st.conv {
            Some(c) => (c.lead[i], c.att_up[i], c.cnt_up[i]),
            None => (Default::default(), st.udca, st.udca),
        };
        out[i] = PairConventions { system: names[i].clone(), leads: leads_in_words(&lead), signals: signals_in_words(st.signalling, att, cnt) };
    }
    out
}

fn scoring_words(s: &str) -> String {
    match s {
        "IMP" => "Teams, scored in IMPs".into(),
        "MP" => "Pairs, scored in matchpoints".into(),
        o => o.into(),
    }
}

fn scoring_of_words(s: &str) -> String {
    let s = s.trim();
    let u = s.to_ascii_uppercase();
    if u.contains("IMP") {
        "IMP".into()
    } else if u.contains("MATCHPOINT") || u == "MP" || u.contains("(MP)") || u == "MATCHPOINTS" {
        "MP".into()
    } else {
        s.into()
    }
}

fn sort_hand(h: &mut [Card]) {
    h.sort_by_key(|c| (c.suit, c.rank));
}

fn full(h: &[Vec<Card>; 4]) -> bool {
    h.iter().all(|x| x.len() == 13)
}

fn trump_of(c: &Contract) -> Option<Suit> {
    if c.suit == NOTRUMP { None } else { Some(c.suit) }
}

fn finish(b: &mut SgwBoard) {
    if b.hands.iter().all(|h| h.is_empty()) {
        if let Some(n) = pavlicek::parse_deal_number(&b.deal_code) {
            if let Some(h) = pavlicek::number_to_deal(n) {
                b.hands = h;
            }
        }
    }
    for h in b.hands.iter_mut() {
        sort_hand(h);
    }
    if b.deal_code.is_empty() && full(&b.hands) {
        b.deal_code = pavlicek::deal_id(&b.hands);
    }
    if let Some(c) = b.contract {
        for t in b.tricks.iter_mut() {
            if t.winner.is_none() && t.cards.len() == 4 {
                t.winner = Some(trick_winner(&t.cards, t.leader, trump_of(&c)));
            }
        }
    }
    for x in b.auction.iter_mut() {
        x.explanation = collapse(&x.explanation);
        x.rule_reason.clear();
    }
    for s in b.sections.iter_mut() {
        s.paragraphs = s.paragraphs.iter().map(|p| collapse(p)).filter(|p| !p.is_empty()).collect();
    }
    b.sections.retain(|s| !s.paragraphs.is_empty());
    b.title = collapse(&b.title);
    for p in b.players.iter_mut() {
        *p = collapse(p);
    }
}

#[derive(Clone, Debug, Default)]
pub struct LogExtras {
    pub players: [String; 4],
    pub room: String,
    pub no_deal_code: bool,
    pub sections: Vec<Section>,
}

pub fn board_from_game(board: &BoardState, original: &[Vec<Card>; 4], x: &LogExtras) -> SgwBoard {
    let ns_score = board.contract.map(|c| {
        let s = crate::scoring::calculate_contract_score(&c, board.declarer_tricks as i32, board.vul().is_vulnerable(c.declarer)) as i64;
        if seat_is_ns(c.declarer) { s } else { -s }
    });
    let auction = board
        .auction
        .iter()
        .map(|a| Bid { level: a.level, suit: a.suit, is_pass: a.is_pass, is_double: a.is_double, is_redouble: a.is_redouble, alert: a.alert, explanation: a.explanation.clone(), rule_reason: String::new() })
        .collect();
    let mut b = SgwBoard {
        number: board.board_number,
        room: x.room.clone(),
        players: x.players.clone(),
        dealer: board.dealer,
        vul: board.vul(),
        deal_code: if x.no_deal_code { "-".into() } else { String::new() },
        hands: original.clone(),
        auction,
        contract: board.contract,
        tricks: board.tricks.iter().filter(|t| t.cards.len() == 4).cloned().collect(),
        declarer_tricks: board.contract.map(|_| board.declarer_tricks),
        ns_score,
        sections: x.sections.clone(),
        ..Default::default()
    };
    finish(&mut b);
    b
}

pub fn held_by(target: Format, f: &SgwFile) -> SgwFile {
    let mut out = f.clone();
    if target == Format::Bdl {
        for b in out.boards.iter_mut() {
            b.auction.clear();
            b.players = Default::default();
        }
    }
    out
}

const RULE: &str = "================================================================================";

pub fn how_to_read() -> &'static str {
    "# How to read this file\n\
     #   A bridge board log in the game's own plain-text format (UTF-8). The full description is docs/sgw-format.md.\n\
     #   Lines starting with # are comments; the game ignores them when it reads the file.\n\
     #   The file header names the scoring and each pair's agreements. Then each board follows a line of = signs.\n\
     #   Seats: North, East, South, West. Suits: ♠ spades, ♥ hearts, ♦ diamonds, ♣ clubs; NT is notrump.\n\
     #   Cards: the suit, then the rank (♠A, ♥10). Calls: 1♣ to 7NT, Pass, X (double), XX (redouble); * marks an alerted call.\n\
     #   Auction: one row per round, West North East South; '-' fills the places before the dealer.\n\
     #   Play: one line per trick, the cards in the order played; + marks the card that won the trick, then the winner and\n\
     #   the running count of tricks for declarer and for the defence.\n\
     #   Score: North-South's score for the board. Deal code: the deal as one number in base 72, enough to deal it again\n\
     #   exactly (see docs/sgw-format.md for how it is decoded).\n"
}

pub fn header_text(f: &SgwFile) -> String {
    let mut l: Vec<String> = vec![DOCTYPE.into(), how_to_read().trim_end().into(), String::new()];
    l.push(format!("Description: {}", collapse(&f.description)));
    l.push(format!("Scoring: {}", scoring_words(&f.scoring)));
    l.push(String::new());
    l.push("Agreements".into());
    for (i, p) in f.conventions.iter().enumerate() {
        l.push(format!("  {:<21}{}", format!("{} system:", PAIRS[i]), p.system));
        l.push(format!("  {:<21}{}", format!("{} leads:", PAIRS[i]), p.leads));
        l.push(format!("  {:<21}{}", format!("{} signals:", PAIRS[i]), p.signals));
    }
    l.push(String::new());
    l.join("\n") + "\n"
}

fn hand_lines(h: &[Card]) -> [String; 4] {
    let mut out: [String; 4] = Default::default();
    for (k, su) in [SPADES, HEARTS, DIAMONDS, CLUBS].into_iter().enumerate() {
        let mut cs: Vec<Card> = h.iter().copied().filter(|c| c.suit == su).collect();
        cs.sort_by_key(|c| c.rank);
        let ranks = if cs.is_empty() { "-".to_string() } else { cs.iter().map(|c| rank_text(c.rank)).collect::<Vec<_>>().join(" ") };
        out[k] = format!("{} {}", SYM[su as usize], ranks);
    }
    out
}

fn hcp(h: &[Card]) -> i32 {
    h.iter().map(|c| c.hcp()).sum()
}

pub fn board_text(b: &SgwBoard) -> String {
    let mut l: Vec<String> = vec![RULE.into(), format!("Board {}", b.number)];
    if !b.title.is_empty() {
        l.push(format!("  Title: {}", b.title));
    }
    if !b.room.is_empty() {
        l.push(format!("  Room: {}", b.room));
    }
    l.push(format!("  Dealer: {}", seat_word(b.dealer)));
    l.push(format!("  Vulnerable: {}", vul_words(b.vul)));
    l.push(format!("  Deal code: {}", if b.deal_code.is_empty() { "-" } else { &b.deal_code }));
    for s in 0..4 {
        if !b.players[s].is_empty() {
            l.push(format!("  {} player: {}", SEATS[s], b.players[s]));
        }
    }
    l.push(String::new());
    l.push("Hands (high-card points after each seat)".into());
    let hl: Vec<[String; 4]> = (0..4).map(|s| hand_lines(&b.hands[s])).collect();
    let pad = " ".repeat(22);
    l.push(format!("{pad}North {}", hcp(&b.hands[0])));
    for k in 0..4 {
        l.push(format!("{pad}{}", hl[0][k]));
    }
    l.push(format!("  {:<40}East {}", format!("West {}", hcp(&b.hands[3])), hcp(&b.hands[1])));
    for k in 0..4 {
        l.push(format!("  {:<40}{}", hl[3][k], hl[1][k]));
    }
    l.push(format!("{pad}South {}", hcp(&b.hands[2])));
    for k in 0..4 {
        l.push(format!("{pad}{}", hl[2][k]));
    }
    if !b.auction.is_empty() {
        l.push(String::new());
        l.push("Auction (* = alerted call)".into());
        l.push(format!("  {:<8}{:<8}{:<8}{}", "West", "North", "East", "South"));
        let lead_in = (b.dealer as usize + 1) % 4;
        let mut cells: Vec<String> = vec!["-".into(); lead_in];
        for x in &b.auction {
            cells.push(format!("{}{}", call_text(x), if x.alert { "*" } else { "" }));
        }
        for row in cells.chunks(4) {
            l.push(format!("  {}", row.iter().map(|c| format!("{c:<8}")).collect::<String>().trim_end()));
        }
        let notes: Vec<String> = b
            .auction
            .iter()
            .enumerate()
            .filter(|(_, x)| !x.explanation.is_empty())
            .map(|(i, x)| format!("    {}. {} {}{}: {}", i + 1, seat_word(((b.dealer as usize + i) % 4) as Seat), call_text(x), if x.alert { " (alert)" } else { "" }, x.explanation))
            .collect();
        if !notes.is_empty() {
            l.push("  Notes on the calls (call number, seat, call: meaning)".into());
            l.extend(notes);
        }
    }
    l.push(String::new());
    match b.contract {
        Some(c) => {
            l.push(format!("Contract: {} by {}", contract_text(&c), seat_word(c.declarer)));
            l.push(format!("  Dummy: {}; opening lead: {}", seat_word(seat_partner(c.declarer)), seat_word(seat_next(c.declarer))));
        }
        None => l.push("Contract: passed out".into()),
    }
    if let (Some(c), false) = (b.contract, b.tricks.is_empty()) {
        l.push(String::new());
        l.push("Play (cards in the order played; + marks the card that won the trick)".into());
        l.push(format!("  {:<7}{:<8}{:<22}{:<8}{:<10}{}", "Trick", "Leader", "Cards", "Winner", "Declarer", "Defence"));
        let (mut d, mut f) = (0, 0);
        let decl_ns = seat_is_ns(c.declarer);
        for (i, t) in b.tricks.iter().enumerate() {
            let w = t.winner.unwrap_or(t.leader);
            if seat_is_ns(w) == decl_ns { d += 1 } else { f += 1 }
            let cards: String = t
                .cards
                .iter()
                .enumerate()
                .map(|(j, card)| {
                    let won = ((t.leader as usize + j) % 4) as Seat == w;
                    format!("{:<5}", format!("{}{}", card_text(*card), if won { "+" } else { "" }))
                })
                .collect();
            l.push(format!("  {:>5}  {:<8}{:<22}{:<8}{:<10}{}", i + 1, seat_word(t.leader), cards, seat_word(w), d, f));
        }
        if let Some(dt) = b.declarer_tricks {
            if b.tricks.len() < 13 {
                l.push(format!("  The last {} tricks were claimed: declarer {} in all, the defence {}.", 13 - b.tricks.len(), dt, 13 - dt));
            }
        }
    }
    if let (Some(c), Some(dt)) = (b.contract, b.declarer_tricks) {
        l.push(String::new());
        let diff = dt - c.target_tricks() as i64;
        let how = match diff {
            0 => "made exactly".to_string(),
            1 => "made with an overtrick".to_string(),
            d if d > 1 => format!("made with {d} overtricks"),
            d => format!("{} down", -d),
        };
        l.push(format!("Result: {dt} tricks, {} {how}", contract_text(&c)));
    }
    if let Some(s) = b.ns_score {
        if b.declarer_tricks.is_none() {
            l.push(String::new());
        }
        l.push(format!("Score: North-South {}", if s > 0 { format!("+{s}") } else { s.to_string() }));
    }
    for s in &b.sections {
        l.push(String::new());
        l.push(s.label.clone());
        for (k, p) in s.paragraphs.iter().enumerate() {
            if k > 0 {
                l.push(String::new());
            }
            for line in wrap(p, 100) {
                l.push(format!("  {line}"));
            }
        }
    }
    l.push(String::new());
    l.join("\n") + "\n"
}

pub fn write_sgw(f: &SgwFile) -> String {
    let mut out = header_text(f);
    for b in &f.boards {
        out.push_str(&board_text(b));
    }
    out
}

#[derive(PartialEq)]
enum Mode {
    Head,
    Agreements,
    BoardHead,
    Hands,
    Auction,
    Notes,
    Play,
    Section,
    Other,
}

fn parse_ranks(s: &str, suit: Suit, out: &mut Vec<Card>) {
    for tok in s.split_whitespace() {
        if let Some(r) = rank_from_str(tok) {
            out.push(Card::new(suit, r));
        }
    }
}

fn diagram_line(line: &str, seats: &[Seat], hands: &mut [Vec<Card>; 4]) {
    let starts: Vec<(usize, Suit)> = line.char_indices().filter_map(|(i, c)| SYM.iter().position(|s| *s == c).map(|k| (i, k as Suit))).collect();
    for (n, &(i, su)) in starts.iter().enumerate() {
        let end = starts.get(n + 1).map(|x| x.0).unwrap_or(line.len());
        let seat = match seats.get(n) {
            Some(s) => *s,
            None => break,
        };
        parse_ranks(&line[i + SYM[su as usize].len_utf8()..end], su, &mut hands[seat as usize]);
    }
}

pub fn parse_sgw(text: &str) -> Result<SgwFile, String> {
    let text = text.replace("\r\n", "\n");
    let first = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    if !first.trim_start_matches('\u{feff}').starts_with(DOCTYPE_PREFIX) {
        return Err("not a .sgw file: the first line is not \"DOCTYPE: SGW ...\"".into());
    }
    let mut f = SgwFile::default();
    let mut boards: Vec<SgwBoard> = vec![];
    let mut mode = Mode::Head;
    let mut hand_seats: Vec<Seat> = vec![];
    let mut para = String::new();
    let flush_para = |boards: &mut Vec<SgwBoard>, para: &mut String| {
        if let Some(s) = boards.last_mut().and_then(|b| b.sections.last_mut()) {
            if !para.trim().is_empty() {
                s.paragraphs.push(collapse(para));
            }
        }
        para.clear();
    };
    for raw in text.lines() {
        if raw.starts_with('#') || raw.starts_with(DOCTYPE_PREFIX) {
            continue;
        }
        let line = raw.trim_end();
        if line.is_empty() {
            if mode == Mode::Section {
                flush_para(&mut boards, &mut para);
            } else if mode != Mode::Head && mode != Mode::Agreements {
                mode = Mode::Other;
            }
            continue;
        }
        let top = !line.starts_with(' ');
        if top {
            if mode == Mode::Section {
                flush_para(&mut boards, &mut para);
            }
            if line.starts_with("====") {
                boards.push(SgwBoard::default());
                mode = Mode::BoardHead;
                continue;
            }
            if boards.is_empty() {
                if let Some(v) = line.strip_prefix("Description:") {
                    f.description = v.trim().into();
                } else if let Some(v) = line.strip_prefix("Scoring:") {
                    f.scoring = scoring_of_words(v);
                } else if line.starts_with("Agreements") || line.starts_with("Conventions") {
                    mode = Mode::Agreements;
                }
                continue;
            }
            let b = boards.last_mut().unwrap();
            if let Some(v) = line.strip_prefix("Board") {
                b.number = v.trim().parse().unwrap_or(0);
                mode = Mode::BoardHead;
            } else if line.starts_with("Hands") {
                mode = Mode::Hands;
                hand_seats.clear();
            } else if line.starts_with("Auction") {
                mode = Mode::Auction;
            } else if line.starts_with("Play") && !line.starts_with("Player") {
                mode = Mode::Play;
            } else if let Some(v) = line.strip_prefix("Contract:") {
                b.contract = parse_contract_text(v);
                mode = Mode::Other;
            } else if let Some(v) = line.strip_prefix("Result:") {
                b.declarer_tricks = v.split_whitespace().next().and_then(|t| t.parse().ok());
                mode = Mode::Other;
            } else if let Some(v) = line.strip_prefix("Score:") {
                let v = v.trim();
                let (side, n) = v.rsplit_once(' ').unwrap_or(("North-South", v));
                if let Ok(n) = n.trim_start_matches('+').parse::<i64>() {
                    b.ns_score = Some(if side.to_ascii_lowercase().starts_with("east") { -n } else { n });
                }
                mode = Mode::Other;
            } else if !line.contains(':') {
                b.sections.push(Section { label: line.trim().into(), paragraphs: vec![] });
                mode = Mode::Section;
            } else {
                mode = Mode::Other;
            }
            continue;
        }
        let t = line.trim();
        match mode {
            Mode::Agreements => {
                let (k, v) = match t.split_once(':') {
                    Some(x) => x,
                    None => continue,
                };
                let k = k.to_ascii_lowercase();
                let i = if k.starts_with("east") { 1 } else { 0 };
                let p = &mut f.conventions[i];
                if k.ends_with("system") {
                    p.system = v.trim().into();
                } else if k.ends_with("leads") {
                    p.leads = v.trim().into();
                } else if k.ends_with("signals") {
                    p.signals = v.trim().into();
                }
            }
            Mode::BoardHead => {
                let b = boards.last_mut().unwrap();
                let (k, v) = match t.split_once(':') {
                    Some((k, v)) => (k.trim().to_ascii_lowercase(), v.trim()),
                    None => continue,
                };
                match k.as_str() {
                    "title" => b.title = v.into(),
                    "room" => b.room = v.into(),
                    "dealer" => b.dealer = seat_of_word(v).unwrap_or(NORTH),
                    "vulnerable" => b.vul = parse_vul(v),
                    "deal code" => b.deal_code = v.into(),
                    k if k.ends_with(" player") => {
                        if let Some(s) = seat_of_word(&k[..k.len() - 7]) {
                            b.players[s as usize] = v.into();
                        }
                    }
                    _ => {}
                }
            }
            Mode::Hands => {
                let b = boards.last_mut().unwrap();
                if t.contains(SYM.as_slice()) {
                    diagram_line(line, &hand_seats, &mut b.hands);
                } else {
                    hand_seats = t.split_whitespace().filter_map(seat_of_word).collect();
                }
            }
            Mode::Auction | Mode::Notes => {
                let b = boards.last_mut().unwrap();
                if t.starts_with("Notes") {
                    mode = Mode::Notes;
                    continue;
                }
                if mode == Mode::Notes {
                    if let Some((n, rest)) = t.split_once(". ") {
                        if let (Ok(n), Some((_, text))) = (n.parse::<usize>(), rest.split_once(": ")) {
                            if let Some(x) = b.auction.get_mut(n.wrapping_sub(1)) {
                                x.explanation = text.trim().into();
                                if rest.split_once(": ").map(|(h, _)| h.contains("(alert)")).unwrap_or(false) {
                                    x.alert = true;
                                }
                            }
                        }
                    }
                    continue;
                }
                if t.starts_with("West") {
                    continue;
                }
                for tok in t.split_whitespace() {
                    if tok == "-" {
                        continue;
                    }
                    if let Some(c) = parse_call(tok) {
                        b.auction.push(c);
                    }
                }
            }
            Mode::Play => {
                let b = boards.last_mut().unwrap();
                let toks: Vec<&str> = t.split_whitespace().collect();
                if toks.len() < 7 || toks[0].parse::<u32>().is_err() {
                    continue;
                }
                let Some(leader) = seat_of_word(toks[1]) else { continue };
                let mut cards = vec![];
                let mut winner = None;
                for tok in &toks[2..] {
                    if let Some(c) = parse_card(tok).filter(|_| tok.chars().any(|c| SYM.contains(&c))) {
                        cards.push(c);
                    } else if let Some(w) = seat_of_word(tok) {
                        winner = Some(w);
                        break;
                    }
                }
                b.tricks.push(Trick { cards, leader, winner });
            }
            Mode::Section => {
                if !para.is_empty() {
                    para.push(' ');
                }
                para.push_str(t);
            }
            _ => {}
        }
    }
    if mode == Mode::Section {
        flush_para(&mut boards, &mut para);
    }
    for b in boards.iter_mut() {
        finish(b);
    }
    f.boards = boards;
    Ok(f)
}

fn starts_with_label(line: &str) -> bool {
    const LABELS: [&str; 31] = [
        "The deal", "Bidding", "Auction", "Lead", "Opening lead", "Play", "Defence", "Defense", "Score", "Result", "Takeaways",
        "Takeaway", "Summary", "Plan", "Commentary", "Analysis", "Verdict", "Double dummy", "Note", "Coach", "Declarer play", "Signals",
        "Variation", "Players", "Systems", "Saved", "Player seat", "At the table", "AI text", "Call note", "Signal",
    ];
    let l = line.trim_start();
    if l.starts_with("Why ") && l.chars().take(40).collect::<String>().contains('?') {
        return true;
    }
    LABELS.iter().any(|lab| match l.strip_prefix(lab) {
        Some(rest) => rest.starts_with(':') || (rest.starts_with(" (") && (rest.contains("):") || !rest.contains(')'))) || (*lab == "Coach" && rest.starts_with(" - ")),
        None => false,
    })
}

fn wrap_bdl(p: &str, width: usize) -> Vec<String> {
    let words: Vec<&str> = p.split_whitespace().collect();
    let mut lines: Vec<String> = vec![];
    let mut i = 0;
    while i < words.len() {
        let mut j = i;
        let mut len = 0usize;
        while j < words.len() {
            let add = words[j].chars().count() + if j > i { 1 } else { 0 };
            if j > i && len + add > width {
                break;
            }
            len += add;
            j += 1;
        }
        while j < words.len() && j > i + 1 && starts_with_label(&words[j..].join(" ")) {
            j -= 1;
        }
        lines.push(words[i..j].join(" "));
        i = j;
    }
    lines
}

const BDL_WIDTH: usize = 104;

fn bdl_header(f: &SgwFile) -> String {
    let sys = |s: &str| if s == OLD_SYSTEM_WORDS { "biq".to_string() } else { s.to_string() };
    let default_leads = leads_in_words(&Default::default());
    let default_signals = signals_in_words(true, false, false);
    let leads = |w: &str| -> (String, String) {
        if w == default_leads {
            (OLD_LEAD_CODE.into(), OLD_LEAD_CODE.into())
        } else if let Some(r) = w.strip_prefix("old file codes: suit ") {
            match r.split_once(", notrump ") {
                Some((a, b)) => (a.into(), b.into()),
                None => (r.into(), r.into()),
            }
        } else {
            (w.into(), w.into())
        }
    };
    let signals = |w: &str| -> String {
        if w == default_signals {
            OLD_SIGNAL_CODE.into()
        } else if let Some(r) = w.strip_prefix("old file code: ") {
            r.into()
        } else {
            w.into()
        }
    };
    let (ns_l, ew_l) = (leads(&f.conventions[0].leads), leads(&f.conventions[1].leads));
    let scoring = match f.scoring.as_str() {
        "IMP" => "Team (IMP)".to_string(),
        "MP" => "Pairs (MP)".to_string(),
        o => o.to_string(),
    };
    format!(
        "DOCTYPE: BDL 17.1\n.description.eng = \"{}\"\n\nScoring      :  {}\n.Bidding cnv :  N/S: {}\n.            :  E/W: {}\n.Lead cnv.   :  N/S.Suit   : {}\n.            :  N/S.Notrump: {}\n.            :  E/W.Suit   : {}\n.            :  E/W.Notrump: {}\n.Signal cnv. :  N/S: {}\n.            :  E/W: {}\n.Strength    :  72,c18,q7,r0,t1  Bs auto  E QPR  Mm 5\n.Cheating    :  Never\n\n",
        f.description.replace('"', "'"),
        scoring,
        sys(&f.conventions[0].system),
        sys(&f.conventions[1].system),
        ns_l.0,
        ns_l.1,
        ew_l.0,
        ew_l.1,
        signals(&f.conventions[0].signals),
        signals(&f.conventions[1].signals)
    )
}

fn bdl_board(b: &SgwBoard) -> String {
    let code = if b.deal_code.is_empty() { "-".to_string() } else { b.deal_code.clone() };
    let mut l: Vec<String> = vec![];
    l.push(format!("Deal         :   {code}"));
    let extra = if !b.title.is_empty() {
        format!(" ({})", b.title)
    } else if !b.room.is_empty() {
        format!(" ({} room)", b.room.to_ascii_lowercase())
    } else {
        String::new()
    };
    l.push(format!("Deal-text    :   Board #{}{}", b.number, extra));
    l.push(format!("Dealer       :   {}", seat_word(b.dealer)));
    l.push(format!("Vuln         :   {}  ", board_log::vuln_name(b.vul)));
    l.push(board_log::cards_block(&b.hands));
    l.push(String::new());
    match b.contract {
        Some(c) => {
            let dn = if c.redoubled { "+2" } else if c.doubled { "+1" } else { "+0" };
            l.push(format!("Trick-prep   : {} ", seat_to_char(seat_next(c.declarer))));
            l.push(format!("Contract     :  {}   {}     {}", board_log::contract_bdl(&c), seat_word(c.declarer), dn));
            l.push(String::new());
            if !b.tricks.is_empty() {
                l.push(board_log::tricks_block(&b.tricks, &c));
            }
            l.push(String::new());
            if let Some(dt) = b.declarer_tricks {
                let diff = dt - c.target_tricks() as i64;
                let r = if diff > 0 { format!("+{diff}") } else if diff == 0 { "=".to_string() } else { diff.to_string() };
                let score = match b.ns_score {
                    Some(s) => if seat_is_ns(c.declarer) { s } else { -s },
                    None => board_log::simple_score(&c, dt, b.vul.is_vulnerable(c.declarer)),
                };
                l.push(format!("Result       :  {}   {}    {}      {}      {}", board_log::contract_bdl(&c), seat_word(c.declarer), r, score, code));
                l.push(String::new());
            }
        }
        None => {
            l.push("Contract     :  Passed".into());
            l.push(String::new());
        }
    }
    let mut paras: Vec<String> = vec![];
    for (k, s) in b.sections.iter().enumerate() {
        for (i, p) in s.paragraphs.iter().enumerate() {
            let named = i == 0 && (k > 0 || s.label != COMMENTARY);
            let p = symbols_to_letters(p);
            paras.push(if named { format!("{}: {p}", s.label) } else { p });
        }
    }
    if !paras.is_empty() {
        let mut first = true;
        for p in &paras {
            for line in wrap_bdl(p, BDL_WIDTH) {
                l.push(format!("{}  {line}", if first { "Commentary   :" } else { ".            :" }));
                first = false;
            }
        }
        l.push(String::new());
    }
    l.push("*".repeat(60));
    l.push(String::new());
    l.push(String::new());
    l.join("\n")
}

pub fn write_bdl(f: &SgwFile) -> String {
    let mut out = bdl_header(f);
    for b in &f.boards {
        out.push_str(&bdl_board(b));
    }
    out
}

fn bdl_card(tok: &str) -> Option<(Card, Option<char>)> {
    let mark = tok.chars().last().filter(|c| *c == '+' || *c == '-');
    parse_card(tok).map(|c| (c, mark))
}

fn bdl_paragraphs(lines: &[String]) -> Vec<String> {
    let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let mut out: Vec<String> = vec![];
    for (i, l) in lines.iter().enumerate() {
        let first_word = l.split_whitespace().next().unwrap_or("").chars().count();
        let new_para = i == 0 || starts_with_label(l) || lines[i - 1].chars().count() + 1 + first_word <= width;
        if new_para || out.is_empty() {
            out.push(l.clone());
        } else {
            let last = out.last_mut().unwrap();
            last.push(' ');
            last.push_str(l);
        }
    }
    out.into_iter().map(|p| letters_to_symbols(&collapse(&p))).collect()
}

fn sections_of(paras: Vec<String>) -> Vec<Section> {
    let mut out: Vec<Section> = vec![];
    for p in paras {
        let named = [COMMENTARY, ANALYSIS, VERDICT, DOUBLE_DUMMY].iter().find_map(|lab| p.strip_prefix(&format!("{lab}: ")).map(|r| (*lab, r.to_string())));
        match named {
            Some((lab, rest)) => out.push(Section { label: lab.into(), paragraphs: vec![rest] }),
            None => match out.last_mut() {
                Some(s) => s.paragraphs.push(p),
                None => out.push(Section { label: COMMENTARY.into(), paragraphs: vec![p] }),
            },
        }
    }
    out
}

#[derive(Default)]
struct BdlAcc {
    b: SgwBoard,
    any: bool,
    cards: Vec<String>,
    commentary: Vec<String>,
    result_diff: Option<i64>,
    result_score: Option<i64>,
}

impl BdlAcc {
    fn finish(mut self, out: &mut Vec<SgwBoard>) {
        if !self.any {
            return;
        }
        if self.cards.len() >= 12 {
            let hs = board_log_card_block(&self.cards);
            self.b.hands = hs;
        }
        if let Some(c) = self.b.contract {
            if let Some(d) = self.result_diff {
                self.b.declarer_tricks = Some(c.target_tricks() as i64 + d);
            }
            if let Some(s) = self.result_score {
                self.b.ns_score = Some(if seat_is_ns(c.declarer) { s } else { -s });
            }
        }
        if !self.commentary.is_empty() {
            self.b.sections = sections_of(bdl_paragraphs(&self.commentary));
        }
        finish(&mut self.b);
        out.push(self.b);
    }
}

fn board_log_card_block(lines: &[String]) -> [Vec<Card>; 4] {
    let ranks = |s: &str, suit: Suit, out: &mut Vec<Card>| {
        for tok in s.split_whitespace() {
            if let Some(r) = rank_from_str(tok) {
                out.push(Card::new(suit, r));
            }
        }
    };
    let mut h: [Vec<Card>; 4] = Default::default();
    for k in 0..4 {
        ranks(&lines[k], k as Suit, &mut h[NORTH as usize]);
        ranks(&lines[8 + k], k as Suit, &mut h[SOUTH as usize]);
        let l = &lines[4 + k];
        let t = l.trim_start();
        let (w, e) = split_widest_gap(t);
        ranks(w, k as Suit, &mut h[WEST as usize]);
        ranks(e, k as Suit, &mut h[EAST as usize]);
    }
    h
}

fn split_widest_gap(t: &str) -> (&str, &str) {
    let b = t.as_bytes();
    let (mut best, mut best_len) = (None, 0usize);
    let mut i = 0;
    while i < b.len() {
        if b[i] == b' ' {
            let s = i;
            while i < b.len() && b[i] == b' ' {
                i += 1;
            }
            if i - s > best_len && i < b.len() {
                best_len = i - s;
                best = Some((s, i));
            }
        } else {
            i += 1;
        }
    }
    match best {
        Some((s, e)) if best_len >= 4 => (&t[..s], &t[e..]),
        _ => (t, ""),
    }
}

pub fn parse_bdl(text: &str) -> Result<SgwFile, String> {
    let text = text.replace("\r\n", "\n");
    let mut f = SgwFile::default();
    let mut boards: Vec<SgwBoard> = vec![];
    let mut acc = BdlAcc::default();
    let mut key = String::new();
    let mut lead_code: [[String; 2]; 2] = Default::default();
    let mut sig_code: [String; 2] = Default::default();
    let mut systems: [String; 2] = Default::default();
    for raw in text.lines() {
        let s = raw.trim();
        if s.starts_with("****") || s.starts_with("====") || s.starts_with("----") {
            std::mem::take(&mut acc).finish(&mut boards);
            key.clear();
            continue;
        }
        if let Some(r) = s.strip_prefix(".description.eng") {
            f.description = r.trim().trim_start_matches('=').trim().trim_matches('"').to_string();
            continue;
        }
        let Some((k, v)) = raw.split_once(':') else { continue };
        let k = k.trim();
        if k != "." && !k.is_empty() {
            key = k.to_ascii_lowercase();
        }
        let value = v.trim_end();
        let vt = value.trim();
        match key.as_str() {
            "doctype" => {}
            "scoring" => f.scoring = scoring_of_words(vt),
            ".bidding cnv" => {
                if let Some(x) = vt.strip_prefix("N/S:") {
                    systems[0] = x.trim().into();
                } else if let Some(x) = vt.strip_prefix("E/W:") {
                    systems[1] = x.trim().into();
                }
            }
            ".lead cnv." | ".lead cnv" => {
                let side = if vt.starts_with("E/W") { 1 } else { 0 };
                let nt = vt.contains("Notrump");
                if let Some((_, code)) = vt.split_once(':') {
                    lead_code[side][nt as usize] = code.trim().into();
                }
            }
            ".signal cnv." | ".signal cnv" => {
                if let Some(x) = vt.strip_prefix("N/S:") {
                    sig_code[0] = x.trim().into();
                } else if let Some(x) = vt.strip_prefix("E/W:") {
                    sig_code[1] = x.trim().into();
                }
            }
            "deal" => {
                acc.any = true;
                acc.b.deal_code = if vt == "-" { "-".into() } else { vt.into() };
            }
            "deal-text" => {
                acc.any = true;
                if let Some(p) = vt.find('#') {
                    let digits: String = vt[p + 1..].chars().take_while(|c| c.is_ascii_digit()).collect();
                    acc.b.number = digits.parse().unwrap_or(0);
                    let rest = vt[p + 1 + digits.len()..].trim();
                    if let Some(inner) = rest.strip_prefix('(').and_then(|r| r.strip_suffix(')')) {
                        let low = inner.to_ascii_lowercase();
                        if low == "open room" || low == "closed room" {
                            acc.b.room = if low.starts_with("open") { "Open".into() } else { "Closed".into() };
                        } else {
                            acc.b.title = inner.into();
                            if low.starts_with("closed room") {
                                acc.b.room = "Closed".into();
                            } else if low.starts_with("open room") {
                                acc.b.room = "Open".into();
                            }
                        }
                    } else if !rest.is_empty() {
                        acc.b.title = rest.into();
                    }
                }
            }
            "dealer" => acc.b.dealer = seat_of_word(vt).unwrap_or(NORTH),
            "vuln" | "vulnerability" | "vul" => acc.b.vul = parse_vul(vt),
            "cards" => {
                acc.any = true;
                acc.cards.push(value.to_string());
            }
            "contract" => {
                let mut toks = vt.split_whitespace();
                let c = toks.next().unwrap_or("");
                if !c.eq_ignore_ascii_case("passed") && !c.is_empty() {
                    let decl = toks.next().and_then(seat_of_word).unwrap_or(SOUTH);
                    acc.b.contract = parse_contract_text(c).map(|mut x| {
                        x.declarer = decl;
                        x
                    });
                }
            }
            "tricks" => {
                let toks: Vec<&str> = vt.split_whitespace().collect();
                if toks.len() >= 3 {
                    if let Some(leader) = toks[1].chars().next().and_then(seat_from_char) {
                        let mut cards = vec![];
                        let mut winner = None;
                        for (j, tok) in toks[2..].iter().enumerate().take(4) {
                            if let Some((c, mark)) = bdl_card(tok) {
                                if mark.is_some() {
                                    winner = Some(((leader as usize + j) % 4) as Seat);
                                }
                                cards.push(c);
                            }
                        }
                        if cards.len() == 4 {
                            acc.b.tricks.push(Trick { cards, leader, winner });
                        }
                    }
                }
            }
            "result" => {
                let p: Vec<&str> = vt.split_whitespace().collect();
                if p.len() >= 4 {
                    acc.result_diff = match p[2] {
                        "=" => Some(0),
                        t => t.trim_start_matches('+').parse().ok(),
                    };
                    acc.result_score = p[3].parse().ok();
                }
            }
            "commentary" => acc.commentary.push(vt.to_string()),
            _ => {}
        }
    }
    acc.finish(&mut boards);
    let default_leads = leads_in_words(&Default::default());
    let default_signals = signals_in_words(true, false, false);
    for i in 0..2 {
        let sys = &systems[i];
        f.conventions[i].system = if sys == "biq" { OLD_SYSTEM_WORDS.into() } else { sys.clone() };
        let [su, nt] = &lead_code[i];
        f.conventions[i].leads = if su == OLD_LEAD_CODE && nt == OLD_LEAD_CODE {
            default_leads.clone()
        } else if su == nt && !su.starts_with('-') {
            su.clone()
        } else if su.is_empty() && nt.is_empty() {
            String::new()
        } else {
            format!("old file codes: suit {su}, notrump {nt}")
        };
        let sg = &sig_code[i];
        f.conventions[i].signals = if sg == OLD_SIGNAL_CODE {
            default_signals.clone()
        } else if sg.starts_with('-') {
            format!("old file code: {sg}")
        } else {
            sg.clone()
        };
    }
    f.boards = boards;
    Ok(f)
}

fn pbn_card(c: Card) -> String {
    format!("{}{}", suit_to_char(c.suit), rank_to_char(c.rank))
}

fn pbn_call(b: &Bid) -> String {
    let s = if b.is_pass {
        "Pass".to_string()
    } else if b.is_double {
        "X".into()
    } else if b.is_redouble {
        "XX".into()
    } else {
        let su = b.suit.unwrap_or(NOTRUMP);
        format!("{}{}", b.level, if su == NOTRUMP { "NT".to_string() } else { suit_to_char(su).to_string() })
    };
    if b.alert { s + "!" } else { s }
}

fn pbn_text(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '♠' => out.push_str("\\S"),
            '♥' => out.push_str("\\H"),
            '♦' => out.push_str("\\D"),
            '♣' => out.push_str("\\C"),
            '}' => out.push(')'),
            '{' => out.push('('),
            c => out.push(c),
        }
    }
    out
}

fn from_pbn_text(s: &str) -> String {
    s.replace("\\S", "♠").replace("\\H", "♥").replace("\\D", "♦").replace("\\C", "♣")
}

fn tag_value(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn write_pbn(f: &SgwFile) -> String {
    let mut out = String::from("% PBN 2.1\n% EXPORT\n% Converted from the game's own board-log format (.sgw)\n\n");
    for (gi, b) in f.boards.iter().enumerate() {
        let mut l: Vec<String> = vec![];
        let tag = |l: &mut Vec<String>, k: &str, v: &str| l.push(format!("[{k} \"{}\"]", tag_value(v)));
        tag(&mut l, "Event", &f.description);
        tag(&mut l, "Board", &b.number.to_string());
        for s in [WEST, NORTH, EAST, SOUTH] {
            if !b.players[s as usize].is_empty() {
                tag(&mut l, SEATS[s as usize], &b.players[s as usize]);
            }
        }
        tag(&mut l, "Dealer", &seat_to_char(b.dealer).to_string());
        tag(&mut l, "Vulnerable", match b.vul {
            Vulnerability::None => "None",
            Vulnerability::NS => "NS",
            Vulnerability::EW => "EW",
            Vulnerability::Both => "All",
        });
        let deal = format!("N:{}", (0..4).map(|s| Hand { cards: b.hands[s].clone() }.to_pbn()).collect::<Vec<_>>().join(" "));
        tag(&mut l, "Deal", &deal);
        if !b.deal_code.is_empty() {
            tag(&mut l, "DealId", &b.deal_code);
        }
        if !f.scoring.is_empty() {
            tag(&mut l, "Scoring", &f.scoring);
        }
        if !b.room.is_empty() {
            tag(&mut l, "Room", &b.room);
        }
        if !b.title.is_empty() {
            tag(&mut l, "Description", &b.title);
        }
        if gi == 0 {
            for (i, side) in ["NS", "EW"].iter().enumerate() {
                let p = &f.conventions[i];
                tag(&mut l, &format!("BidSystem{side}"), &p.system);
                tag(&mut l, &format!("Leads{side}"), &p.leads);
                tag(&mut l, &format!("Signals{side}"), &p.signals);
            }
        }
        match b.contract {
            Some(c) => {
                tag(&mut l, "Declarer", &seat_to_char(c.declarer).to_string());
                let x = if c.redoubled { "XX" } else if c.doubled { "X" } else { "" };
                tag(&mut l, "Contract", &format!("{}{}{}", c.level, if c.suit == NOTRUMP { "NT".to_string() } else { suit_to_char(c.suit).to_string() }, x));
                if let Some(dt) = b.declarer_tricks {
                    tag(&mut l, "Result", &dt.to_string());
                }
            }
            None => {
                tag(&mut l, "Declarer", "");
                tag(&mut l, "Contract", "Pass");
            }
        }
        if let Some(s) = b.ns_score {
            tag(&mut l, "Score", &if s >= 0 { format!("NS {s}") } else { format!("EW {}", -s) });
        }
        if !b.auction.is_empty() {
            tag(&mut l, "Auction", &seat_to_char(b.dealer).to_string());
            let mut notes: Vec<String> = vec![];
            let mut toks: Vec<String> = vec![];
            for x in &b.auction {
                let mut t = pbn_call(x);
                if !x.explanation.is_empty() {
                    notes.push(x.explanation.clone());
                    t = format!("{t} ={}=", notes.len());
                }
                toks.push(t);
            }
            for row in toks.chunks(4) {
                l.push(row.join(" "));
            }
            for (i, n) in notes.iter().enumerate() {
                tag(&mut l, "Note", &format!("{}:{}", i + 1, pbn_text(n)));
            }
        }
        if let (Some(c), false) = (b.contract, b.tricks.is_empty()) {
            let first = seat_next(c.declarer);
            tag(&mut l, "Play", &seat_to_char(first).to_string());
            for t in &b.tricks {
                let mut row: [String; 4] = Default::default();
                for (j, card) in t.cards.iter().enumerate() {
                    let seat = (t.leader as usize + j) % 4;
                    row[(seat + 4 - first as usize) % 4] = pbn_card(*card);
                }
                l.push(row.iter().map(|s| if s.is_empty() { "-".to_string() } else { s.clone() }).collect::<Vec<_>>().join(" "));
            }
            if b.tricks.len() < 13 {
                l.push("*".into());
            }
        }
        for s in &b.sections {
            for p in &s.paragraphs {
                let text = pbn_text(&format!("{}: {p}", s.label));
                let w = wrap(&text, 78);
                l.push(format!("{{{}}}", w.join("\n")));
            }
        }
        out.push_str(&l.join("\n"));
        out.push_str("\n\n");
    }
    out
}

#[derive(Default)]
struct PbnGame {
    tags: Vec<(String, String)>,
    data: Vec<(String, Vec<String>)>,
    comments: Vec<String>,
}

impl PbnGame {
    fn tag(&self, k: &str) -> Option<&str> {
        self.tags.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_str()).filter(|v| *v != "#")
    }
    fn tokens(&self, k: &str) -> &[String] {
        self.data.iter().find(|(a, _)| a == k).map(|(_, v)| v.as_slice()).unwrap_or(&[])
    }
}

fn pbn_games(text: &str) -> Vec<PbnGame> {
    let mut games: Vec<PbnGame> = vec![];
    let mut cur = PbnGame::default();
    let ch: Vec<char> = text.replace("\r\n", "\n").chars().collect();
    let mut i = 0;
    let mut line_start = true;
    let push_game = |games: &mut Vec<PbnGame>, cur: &mut PbnGame| {
        if !cur.tags.is_empty() {
            games.push(std::mem::take(cur));
        } else {
            *cur = PbnGame::default();
        }
    };
    while i < ch.len() {
        let c = ch[i];
        if c == '\n' {
            if line_start && !cur.tags.is_empty() {
                push_game(&mut games, &mut cur);
            }
            line_start = true;
            i += 1;
            continue;
        }
        if line_start && c == '%' {
            while i < ch.len() && ch[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == ' ' || c == '\t' {
            i += 1;
            continue;
        }
        line_start = false;
        match c {
            ';' => {
                let s = i + 1;
                while i < ch.len() && ch[i] != '\n' {
                    i += 1;
                }
                cur.comments.push(ch[s..i].iter().collect());
            }
            '{' => {
                let s = i + 1;
                while i < ch.len() && ch[i] != '}' {
                    i += 1;
                }
                cur.comments.push(ch[s..i.min(ch.len())].iter().collect());
                i += 1;
            }
            '[' => {
                let s = i + 1;
                let mut j = s;
                while j < ch.len() && !ch[j].is_whitespace() && ch[j] != '"' && ch[j] != ']' {
                    j += 1;
                }
                let name: String = ch[s..j].iter().collect();
                while j < ch.len() && ch[j] != '"' && ch[j] != ']' {
                    j += 1;
                }
                let mut value = String::new();
                if j < ch.len() && ch[j] == '"' {
                    j += 1;
                    while j < ch.len() && ch[j] != '"' {
                        if ch[j] == '\\' && j + 1 < ch.len() {
                            j += 1;
                        }
                        value.push(ch[j]);
                        j += 1;
                    }
                    j += 1;
                }
                while j < ch.len() && ch[j] != ']' {
                    j += 1;
                }
                i = j + 1;
                if name == "Event" && cur.tags.iter().any(|(k, _)| k == "Deal" || k == "Board") {
                    push_game(&mut games, &mut cur);
                }
                cur.tags.push((name.clone(), value));
                cur.data.push((name, vec![]));
            }
            _ => {
                let s = i;
                while i < ch.len() && !ch[i].is_whitespace() && ch[i] != '{' && ch[i] != ';' && ch[i] != '[' {
                    i += 1;
                }
                let tok: String = ch[s..i].iter().collect();
                if let Some(d) = cur.data.last_mut() {
                    d.1.push(tok);
                }
            }
        }
    }
    push_game(&mut games, &mut cur);
    games
}

pub fn parse_pbn(text: &str) -> Result<SgwFile, String> {
    let games = pbn_games(text);
    let mut f = SgwFile::default();
    for g in &games {
        if f.description.is_empty() {
            if let Some(e) = g.tag("Event") {
                f.description = e.into();
            }
        }
        if f.scoring.is_empty() {
            if let Some(s) = g.tag("Scoring") {
                f.scoring = scoring_of_words(s);
            }
        }
        for (i, side) in ["NS", "EW"].iter().enumerate() {
            let p = &mut f.conventions[i];
            if p.system.is_empty() {
                p.system = g.tag(&format!("BidSystem{side}")).unwrap_or("").into();
            }
            if p.leads.is_empty() {
                p.leads = g.tag(&format!("Leads{side}")).unwrap_or("").into();
            }
            if p.signals.is_empty() {
                p.signals = g.tag(&format!("Signals{side}")).unwrap_or("").into();
            }
        }
        let mut b = SgwBoard { number: g.tag("Board").and_then(|v| v.trim().parse().ok()).unwrap_or(0), ..Default::default() };
        if let Some(d) = g.tag("Deal") {
            let (first, rest) = match d.split_once(':') {
                Some((a, r)) => (a.trim().chars().next().and_then(seat_from_char).unwrap_or(NORTH), r),
                None => (NORTH, d),
            };
            for (k, h) in rest.split_whitespace().enumerate().take(4) {
                if let Some(h) = Hand::from_pbn(h) {
                    b.hands[(first as usize + k) % 4] = h.cards;
                }
            }
        }
        b.deal_code = g.tag("DealId").unwrap_or("").into();
        b.dealer = g.tag("Dealer").and_then(|v| v.chars().next()).and_then(seat_from_char).unwrap_or(NORTH);
        b.vul = parse_vul(g.tag("Vulnerable").unwrap_or("None"));
        for s in 0..4 {
            if let Some(n) = g.tag(SEATS[s]).filter(|n| !n.is_empty() && *n != "?") {
                b.players[s] = n.into();
            }
        }
        b.room = g.tag("Room").unwrap_or("").into();
        b.title = g.tag("Description").unwrap_or("").into();
        let decl = g.tag("Declarer").and_then(|v| v.chars().next()).and_then(seat_from_char);
        b.contract = match (g.tag("Contract"), decl) {
            (Some(c), Some(d)) if !c.eq_ignore_ascii_case("pass") && !c.is_empty() => parse_contract_text(c).map(|mut x| {
                x.declarer = d;
                x
            }),
            _ => None,
        };
        b.declarer_tricks = g.tag("Result").and_then(|v| v.trim().parse().ok()).filter(|_| b.contract.is_some());
        if let Some(s) = g.tag("Score") {
            let t: Vec<&str> = s.split_whitespace().collect();
            b.ns_score = match t.as_slice() {
                ["NS", n] => n.parse().ok(),
                ["EW", n] => n.parse::<i64>().ok().map(|x| -x),
                [n] => n.parse().ok(),
                _ => None,
            };
        }
        let notes: Vec<(usize, String)> = g
            .tags
            .iter()
            .filter(|(k, _)| k == "Note")
            .filter_map(|(_, v)| v.split_once(':').and_then(|(n, t)| n.trim().parse::<usize>().ok().map(|n| (n, from_pbn_text(t)))))
            .collect();
        for tok in g.tokens("Auction") {
            if let Some(n) = tok.strip_prefix('=').and_then(|t| t.strip_suffix('=')) {
                if let (Ok(n), Some(last)) = (n.parse::<usize>(), b.auction.last_mut()) {
                    if let Some((_, t)) = notes.iter().find(|(k, _)| *k == n) {
                        last.explanation = t.clone();
                    }
                }
                continue;
            }
            if tok.eq_ignore_ascii_case("AP") {
                for _ in 0..3 {
                    b.auction.push(crate::game::pass());
                }
                continue;
            }
            if tok == "-" || tok == "*" || tok.starts_with('$') {
                continue;
            }
            if let Some(c) = parse_call(tok) {
                b.auction.push(c);
            }
        }
        if let (Some(c), Some(first)) = (b.contract, g.tag("Play").and_then(|v| v.chars().next()).and_then(seat_from_char)) {
            let cards: Vec<Option<Card>> = g.tokens("Play").iter().filter(|t| *t != "*").map(|t| if t == "-" { None } else { parse_card(t) }).collect();
            let mut leader = first;
            for row in cards.chunks(4) {
                if row.len() < 4 || row.iter().any(|x| x.is_none()) {
                    break;
                }
                let by_seat: Vec<(Seat, Card)> = row.iter().enumerate().map(|(j, x)| (((first as usize + j) % 4) as Seat, x.unwrap())).collect();
                let played: Vec<Card> = (0..4).map(|k| by_seat.iter().find(|(s, _)| *s as usize == (leader as usize + k) % 4).unwrap().1).collect();
                let w = trick_winner(&played, leader, trump_of(&c));
                b.tricks.push(Trick { cards: played, leader, winner: Some(w) });
                leader = w;
            }
        }
        for cm in &g.comments {
            let text = from_pbn_text(&collapse(cm));
            let (label, body) = match text.split_once(": ") {
                Some((lab, rest)) if lab.split_whitespace().count() <= 3 && !lab.is_empty() => (lab.to_string(), rest.to_string()),
                _ => (COMMENTARY.to_string(), text.clone()),
            };
            match b.sections.last_mut() {
                Some(s) if s.label == label => s.paragraphs.push(body),
                _ => b.sections.push(Section { label, paragraphs: vec![body] }),
            }
        }
        if !full(&b.hands) && b.deal_code.is_empty() {
            continue;
        }
        finish(&mut b);
        f.boards.push(b);
    }
    Ok(f)
}

pub fn parse(text: &str, from: Format) -> Result<SgwFile, String> {
    match from {
        Format::Sgw => parse_sgw(text),
        Format::Bdl => parse_bdl(text),
        Format::Pbn => parse_pbn(text),
    }
}

pub fn write(f: &SgwFile, to: Format) -> String {
    match to {
        Format::Sgw => write_sgw(f),
        Format::Bdl => write_bdl(f),
        Format::Pbn => write_pbn(f),
    }
}

pub fn convert_text(text: &str, from: Format, to: Format) -> Result<String, String> {
    Ok(write(&parse(text, from)?, to))
}

pub fn read_file(path: &Path) -> Result<SgwFile, String> {
    let from = Format::of_path(path).ok_or_else(|| format!("{}: not a .sgw, .bdl or .pbn file", path.display()))?;
    let bytes = std::fs::read(path).map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    parse(&String::from_utf8_lossy(&bytes), from)
}

pub fn convert_file(input: &Path, output: &Path, overwrite: bool) -> Result<usize, String> {
    let to = Format::of_path(output).ok_or_else(|| format!("{}: the output must end in .sgw, .bdl or .pbn", output.display()))?;
    if output == input || std::fs::canonicalize(output).ok().is_some_and(|o| std::fs::canonicalize(input).ok() == Some(o)) {
        return Err("the output file is the input file".into());
    }
    if output.exists() && !overwrite {
        return Err(format!("{} exists (use --force to replace it)", output.display()));
    }
    let f = read_file(input)?;
    std::fs::write(output, write(&f, to)).map_err(|e| format!("Could not write {}: {e}", output.display()))?;
    Ok(f.boards.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_cards_and_symbols() {
        assert_eq!(call_text(&parse_call("1NT").unwrap()), "1NT");
        assert_eq!(call_text(&parse_call("4♠").unwrap()), "4♠");
        assert!(parse_call("2C!").unwrap().alert);
        assert_eq!(parse_card("♦10"), Some(Card::new(DIAMONDS, 4)));
        assert_eq!(parse_card("cA+"), Some(Card::new(CLUBS, 0)));
        let t = "East led the c6; 1H - 1S - 2H - 4S, then d10 and 3NT. As declarer, sQ.";
        let s = letters_to_symbols(t);
        assert_eq!(s, "East led the ♣6; 1♥ - 1♠ - 2♥ - 4♠, then ♦10 and 3NT. As declarer, ♠Q.");
        assert_eq!(symbols_to_letters(&s), "East led the c6; 1H - 1S - 2H - 4S, then d10 and 3NT. As declarer, sQ.");
    }

    #[test]
    fn label_starts() {
        assert!(starts_with_label("The deal: N/S have"));
        assert!(starts_with_label("Bidding (1H - 1S - 2H - 4S, Precision: 1H = five or more): South"));
        assert!(starts_with_label("Why not slam? 6S makes"));
        assert!(!starts_with_label("Play continued with"));
        assert!(!starts_with_label("by South, one down"));
    }
}
