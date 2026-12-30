// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::models::*;
use crate::pavlicek;
use crate::sgw;
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn log_dir(data_dir: &Path) -> PathBuf {
    match std::env::var("BIQ_LOG_DIR") {
        Ok(d) if !d.is_empty() => PathBuf::from(d),
        _ => {
            let base = match data_dir.parent() {
                Some(p) if p.file_name().map(|n| n == "backend").unwrap_or(false) => p.parent(),
                other => other,
            };
            base.map(|p| p.join("DATA").join("LOG")).unwrap_or_else(|| PathBuf::from("DATA/LOG"))
        }
    }
}

#[cfg(unix)]
#[repr(C)]
struct Tm {
    sec: i32,
    min: i32,
    hour: i32,
    mday: i32,
    mon: i32,
    year: i32,
    wday: i32,
    yday: i32,
    isdst: i32,
    gmtoff: i64,
    zone: *const u8,
}

#[cfg(unix)]
unsafe extern "C" {
    fn localtime_r(t: *const i64, out: *mut Tm) -> *mut Tm;
}

#[cfg(not(unix))]
fn today() -> (i32, i32, i32) {
    let [y, m, d, ..] = iq_common::localtime::local_now();
    (y, m, d)
}

#[cfg(unix)]
fn today() -> (i32, i32, i32) {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let mut tm = Tm { sec: 0, min: 0, hour: 0, mday: 1, mon: 0, year: 70, wday: 0, yday: 0, isdst: 0, gmtoff: 0, zone: std::ptr::null() };
    unsafe {
        localtime_r(&t, &mut tm);
    }
    (tm.year + 1900, tm.mon + 1, tm.mday)
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

fn seat_name(s: Seat) -> &'static str {
    ["North", "East", "South", "West"][s as usize]
}

pub(crate) fn vuln_name(v: Vulnerability) -> &'static str {
    match v {
        Vulnerability::None => "None",
        Vulnerability::NS => "N/S",
        Vulnerability::EW => "E/W",
        Vulnerability::Both => "Both",
    }
}

fn suit_lower(s: Suit) -> &'static str {
    ["s", "h", "d", "c", "nt"][s as usize]
}

fn card_bdl(c: Card) -> String {
    format!("{}{}", suit_lower(c.suit), rank_to_char(c.rank))
}

pub(crate) fn contract_bdl(c: &Contract) -> String {
    let mut r = format!("{}{}", c.level, suit_lower(c.suit));
    if c.redoubled {
        r.push_str("xx");
    } else if c.doubled {
        r.push('x');
    }
    r
}

fn suit_cards(h: &[Card], suit: Suit) -> String {
    let mut cs: Vec<Card> = h.iter().copied().filter(|c| c.suit == suit).collect();
    if cs.is_empty() {
        return "-".into();
    }
    cs.sort_by_key(|c| c.rank);
    cs.iter().map(|c| rank_to_char(c.rank).to_string()).collect::<Vec<_>>().join(" ")
}

pub(crate) fn cards_block(h: &[Vec<Card>; 4]) -> String {
    let mut lines = Vec::new();
    let (n, e, s, w) = (&h[0], &h[1], &h[2], &h[3]);
    for (k, su) in [SPADES, HEARTS, DIAMONDS, CLUBS].into_iter().enumerate() {
        let tag = if k == 0 { "Cards        " } else { "             " };
        lines.push(format!("{tag}:                  {} ", suit_cards(n, su)));
    }
    for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        lines.push(format!("             :   {:<20}          {} ", suit_cards(w, su), suit_cards(e, su)));
    }
    for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        lines.push(format!("             :                  {} ", suit_cards(s, su)));
    }
    lines.join("\n")
}

pub(crate) fn tricks_block(tricks: &[Trick], contract: &Contract) -> String {
    let decl_ns = seat_is_ns(contract.declarer);
    let mut lines = Vec::new();
    for (i, t) in tricks.iter().enumerate() {
        let num = i + 1;
        let leader = t.leader;
        let winner = t.winner.expect("trick without a winner");
        let declarer_won = seat_is_ns(winner) == decl_ns;
        let mut strs = Vec::new();
        for (j, c) in t.cards.iter().enumerate() {
            let mut s = card_bdl(*c);
            if ((leader as usize + j) % 4) as Seat == winner {
                s.push(if declarer_won { '+' } else { '-' });
            }
            strs.push(format!("{s:<4}"));
        }
        let widx = ((winner as usize + 4 - leader as usize) % 4).min(t.cards.len().saturating_sub(1));
        let ind = ["S", "H", "D", "C", "", ""][t.cards[widx].suit as usize];
        let spacing = if declarer_won { "     " } else { "         " };
        let tag = if num == 1 { "Tricks       " } else { "             " };
        lines.push(format!("{tag}: {:2}  {}    {}{}{} ", num, seat_to_char(leader), strs.join(" "), spacing, ind));
    }
    lines.join("\n")
}

pub fn simple_score(c: &Contract, made: i64, vulnerable: bool) -> i64 {
    let level = c.level as i64;
    let result = made - (6 + level);
    if result < 0 {
        let under = -result;
        if c.redoubled {
            if vulnerable {
                return if under > 1 { -(200 + 400 * (under - 1)) } else { -200 };
            }
            let mut score = -100;
            for i in 1..under {
                score -= if i < 3 { 200 } else { 400 };
            }
            return score;
        } else if c.doubled {
            if vulnerable {
                return if under > 1 { -(100 + 200 * (under - 1)) } else { -100 };
            }
            let mut score = -100;
            for i in 1..under {
                score -= if i < 3 { 200 } else { 300 };
            }
            return score;
        }
        return if !vulnerable { -50 * under } else { -100 * under };
    }
    let mut trick_score = if c.suit == NOTRUMP {
        40 + 30 * (level - 1)
    } else if c.suit == SPADES || c.suit == HEARTS {
        30 * level
    } else {
        20 * level
    };
    if c.doubled {
        trick_score *= 2;
    }
    if c.redoubled {
        trick_score *= 4;
    }
    let mut score = trick_score;
    score += if trick_score >= 100 { if vulnerable { 500 } else { 300 } } else { 50 };
    if level == 6 {
        score += if vulnerable { 750 } else { 500 };
    } else if level == 7 {
        score += if vulnerable { 1500 } else { 1000 };
    }
    if c.doubled {
        score += 50;
    }
    if c.redoubled {
        score += 100;
    }
    if result > 0 {
        if c.redoubled {
            score += result * if vulnerable { 400 } else { 200 };
        } else if c.doubled {
            score += result * if vulnerable { 200 } else { 100 };
        } else if c.suit == NOTRUMP || c.suit == SPADES || c.suit == HEARTS {
            score += result * 30;
        } else {
            score += result * 20;
        }
    }
    score
}

pub fn bdl_entry(board: &BoardState, original: &[Vec<Card>; 4]) -> Option<String> {
    bdl_entry_with(board, original, true)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogOpts {
    pub sgw: bool,
    pub pbn: bool,
    pub pavlicek: bool,
}

impl Default for LogOpts {
    fn default() -> Self {
        LogOpts { sgw: true, pbn: true, pavlicek: true }
    }
}

pub fn bdl_entry_with(board: &BoardState, original: &[Vec<Card>; 4], pavlicek_numbers: bool) -> Option<String> {
    let contract = board.contract?;
    let deal_id = if pavlicek_numbers { pavlicek::deal_id(original) } else { "-".to_string() };
    let made = board.declarer_tricks;
    let diff = made - contract.target_tricks() as i64;
    let result_str = if diff > 0 { format!("+{diff}") } else if diff == 0 { "=".to_string() } else { diff.to_string() };
    let vulnerable = board.vul().is_vulnerable(contract.declarer);
    let score = simple_score(&contract, made, vulnerable);
    let dn = if contract.redoubled { "+2" } else if contract.doubled { "+1" } else { "+0" };
    let mut l: Vec<String> = Vec::new();
    l.push(format!("Deal         :   {deal_id}"));
    l.push(format!("Deal-text    :   Board #{}", board.board_number));
    l.push(format!("Dealer       :   {}", seat_name(board.dealer)));
    l.push(format!("Vuln         :   {}  ", vuln_name(board.vul())));
    l.push(cards_block(original));
    l.push(String::new());
    l.push(format!("Trick-prep   : {} ", seat_to_char(seat_next(contract.declarer))));
    l.push(format!("Contract     :  {}   {}     {}", contract_bdl(&contract), seat_name(contract.declarer), dn));
    l.push(String::new());
    if !board.tricks.is_empty() {
        l.push(tricks_block(&board.tricks, &contract));
    }
    l.push(String::new());
    l.push(format!("Result       :  {}   {}    {}      {}      {}", contract_bdl(&contract), seat_name(contract.declarer), result_str, score, deal_id));
    l.push(String::new());
    l.push("************************************************************".into());
    l.push(String::new());
    l.push(String::new());
    Some(l.join("\n"))
}

fn pbn_hand(h: &[Card]) -> String {
    let mut parts = Vec::new();
    for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
        let mut cs: Vec<Card> = h.iter().copied().filter(|c| c.suit == su).collect();
        cs.sort_by(|a, b| b.rank.cmp(&a.rank));
        parts.push(cs.iter().map(|c| rank_to_char(c.rank)).collect::<String>());
    }
    parts.join(".")
}

pub fn pbn_entry(board: &BoardState, original: &[Vec<Card>; 4]) -> String {
    let deal = format!("N:{}", (0..4).map(|s| pbn_hand(&original[s])).collect::<Vec<_>>().join(" "));
    let vul = match board.vul() {
        Vulnerability::None => "None",
        Vulnerability::NS => "NS",
        Vulnerability::EW => "EW",
        Vulnerability::Both => "All",
    };
    let mut l: Vec<String> = vec![
        "[Event \"BridgeIQ Session\"]".into(),
        format!("[Board \"{}\"]", board.board_number),
        format!("[Dealer \"{}\"]", seat_to_char(board.dealer)),
        format!("[Vulnerable \"{vul}\"]"),
        format!("[Deal \"{deal}\"]"),
    ];
    if let Some(c) = &board.contract {
        let s = ["S", "H", "D", "C", "NT"][c.suit as usize];
        let x = if c.redoubled { "XX" } else if c.doubled { "X" } else { "" };
        l.push(format!("[Contract \"{}{}{}\"]", c.level, s, x));
        l.push(format!("[Declarer \"{}\"]", seat_to_char(c.declarer)));
        l.push(format!("[Result \"{}\"]", board.declarer_tricks));
    }
    l.push(String::new());
    l.join("\n") + "\n"
}

pub fn ppl_bytes(board: &BoardState, original: &[Vec<Card>; 4]) -> Vec<u8> {
    let mut buf = vec![0u8; 774];
    buf[0] = 0x01;
    buf[1] = 0x04;
    let name: String = format!("Board {}", board.board_number).chars().take(9).collect();
    buf[2..2 + name.len()].copy_from_slice(name.as_bytes());
    let desc = b"BridgeIQ";
    buf[0x0C..0x0C + desc.len()].copy_from_slice(desc);
    let psuit = |s: Suit| 3 - s as usize;
    let prank = |r: Rank| 12 - r as usize;
    for (pi, h) in original.iter().enumerate() {
        for c in h {
            let off = 0x30 + (pi * 4 + psuit(c.suit)) * 2;
            let m = u16::from_le_bytes([buf[off], buf[off + 1]]) | (1u16 << prank(c.rank));
            buf[off..off + 2].copy_from_slice(&m.to_le_bytes());
        }
    }
    if !board.tricks.is_empty() {
        let mut idx = 0;
        'o: for t in &board.tricks {
            for c in &t.cards {
                buf[0x78 + idx] = (psuit(c.suit) * 13 + prank(c.rank)) as u8;
                idx += 1;
                if idx >= 52 {
                    break 'o;
                }
            }
        }
        buf[0xAC] = 52;
        buf[0xAD] = 0xFF;
        buf[0xAE] = 0xFF;
        buf[0xAF] = 0xFF;
    }
    buf
}

pub fn old_bdl_header(ns_system: &str, ew_system: &str) -> String {
    let (y, m, d) = today();
    let date = format!("{}/{:02}/{}", MONTHS[(m - 1) as usize], d, y);
    format!(
        "DOCTYPE: BDL 17.1\n.description.eng = \"log file from {date}\"\n\nScoring      :  Team (IMP)\n.Bidding cnv :  N/S: {ns_system}\n.            :  E/W: {ew_system}\n.Lead cnv.   :  N/S.Suit   : -hiA-lo2-ln4-lwN-3cH-\n.            :  N/S.Notrump: -hiA-lo2-ln4-lwN-3cH-\n.            :  E/W.Suit   : -hiA-lo2-ln4-lwN-3cH-\n.            :  E/W.Notrump: -hiA-lo2-ln4-lwN-3cH-\n.Signal cnv. :  N/S: -ldA-lwN-paA-pwN-dcC-maH-mcH-pcY-dsN-dnN-\n.            :  E/W: -ldA-lwN-paA-pwN-dcC-maH-mcH-pcY-dsN-dnN-\n.Strength    :  72,c18,q7,r0,t1  Bs auto  E QPR  Mm 5\n.Cheating    :  Never\n\n"
    )
}

pub struct BoardLog {
    pub dir: PathBuf,
    pub number: u32,
    pub file: PathBuf,
}

impl BoardLog {
    pub fn new(dir: &Path, ns_system: &str, ew_system: &str) -> std::io::Result<BoardLog> {
        BoardLog::new_after(dir, &[], ns_system, ew_system)
    }

    pub fn new_after(dir: &Path, older: &[PathBuf], ns_system: &str, ew_system: &str) -> std::io::Result<BoardLog> {
        BoardLog::new_with(dir, older, sgw::default_conventions(ns_system, ew_system))
    }

    pub fn new_with(dir: &Path, older: &[PathBuf], conventions: [sgw::PairConventions; 2]) -> std::io::Result<BoardLog> {
        std::fs::create_dir_all(dir)?;
        let mut number = 1u32;
        let taken = |n: u32| {
            ["sgw", "bdl"].iter().any(|ext| {
                let f = format!("log-{n:03}.{ext}");
                dir.join(&f).exists() || older.iter().any(|o| o.join(&f).exists())
            })
        };
        while taken(number) {
            number += 1;
        }
        let file = dir.join(format!("log-{number:03}.sgw"));
        let (y, m, d) = today();
        let date = format!("{}/{:02}/{}", MONTHS[(m - 1) as usize], d, y);
        let head = sgw::SgwFile { description: format!("log file from {date}"), scoring: "IMP".into(), conventions, boards: vec![] };
        std::fs::write(&file, sgw::header_text(&head))?;
        Ok(BoardLog { dir: dir.to_path_buf(), number, file })
    }

    pub fn log_hand(&self, board: &BoardState, original: &[Vec<Card>; 4]) -> std::io::Result<bool> {
        self.log_hand_with(board, original, LogOpts::default())
    }

    pub fn log_hand_with(&self, board: &BoardState, original: &[Vec<Card>; 4], o: LogOpts) -> std::io::Result<bool> {
        self.log_board(board, original, o, &sgw::LogExtras::default())
    }

    pub fn log_board(&self, board: &BoardState, original: &[Vec<Card>; 4], o: LogOpts, extras: &sgw::LogExtras) -> std::io::Result<bool> {
        if board.contract.is_none() {
            return Ok(false);
        }
        if o.sgw {
            let x = sgw::LogExtras { no_deal_code: !o.pavlicek, ..extras.clone() };
            let block = sgw::board_text(&sgw::board_from_game(board, original, &x));
            std::fs::OpenOptions::new().append(true).open(&self.file)?.write_all(block.as_bytes())?;
        }
        if o.pbn {
            std::fs::OpenOptions::new().create(true).append(true).open(self.file.with_extension("pbn"))?.write_all(pbn_entry(board, original).as_bytes())?;
        }
        std::fs::write(self.file.with_extension("ppl"), ppl_bytes(board, original))?;
        Ok(true)
    }
}
