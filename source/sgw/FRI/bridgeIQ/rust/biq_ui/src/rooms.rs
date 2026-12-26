// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Env, Game, Phase, Settings};
use biq_core::models::*;
use biq_core::pavlicek;
use biq_core::scoring::diff_to_imps;
pub use biq_net::protocol::BoardRun;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub fn run_of_game(g: &Game, table: &str, st: &Settings) -> BoardRun {
    let (ns, ew) = st.side_names();
    let (contract, tricks, ns_score, ew_score) = match &g.outcome {
        Some(o) => (o.contract, o.declarer_tricks, o.ns_score, o.ew_score),
        None => (g.contract, g.board.declarer_tricks, 0, 0),
    };
    BoardRun {
        table: table.to_string(),
        board_number: g.board.board_number,
        pavlicek_id: pavlicek::deal_id(&g.original),
        hands: g.original.clone(),
        auction: g.board.auction.clone(),
        tricks: g.board.tricks.clone(),
        contract,
        declarer_tricks: tricks,
        ns_score,
        ew_score,
        played: g.phase == Phase::Done,
        ns_system: ns,
        ew_system: ew,
        vulnerability: g.board.vulnerability,
    }
}

pub fn own_stream(board: &BoardState) -> biq_core::play::declarer_search::OwnStream {
    biq_core::play::declarer_search::OwnStream::begin(0x0C10_5ED0_0000u128 ^ board.board_number as u128)
}

pub fn play_closed(env: &Env, st: &Settings, pristine: &BoardState, stop: &AtomicBool) -> Result<Option<BoardRun>, String> {
    biq_core::dds::set_background_thread();
    let _own = own_stream(pristine);
    let mut b = pristine.clone();
    b.auction.clear();
    b.tricks.clear();
    b.current_trick = None;
    b.contract = None;
    b.declarer_tricks = 0;
    b.defense_tricks = 0;
    let mut g = Game::from_board(b);
    while g.phase != Phase::Done {
        if stop.load(Ordering::SeqCst) {
            return Ok(None);
        }
        g.step_computer(env, st)?;
    }
    Ok(Some(run_of_game(&g, "closed", st)))
}

pub fn swing_ns(open_ns: i64, closed_ns: i64) -> i32 {
    diff_to_imps(open_ns - closed_ns)
}

#[derive(Default)]
pub struct Rooms {
    pub epoch: u64,
    pub stop: Option<Arc<AtomicBool>>,
    pub board: i64,
    pub running: bool,
    pub closed: Option<BoardRun>,
    pub error: Option<String>,
    pub session: BTreeMap<i64, (i64, i64)>,
    pub compare: Option<usize>,
    pub compare_closed: Option<usize>,
    pub cmp: Option<(BoardRun, Option<BoardRun>, Seat)>,
    pub disabled: bool,
}

impl Rooms {
    pub fn cancel(&mut self) {
        if let Some(s) = self.stop.take() {
            s.store(true, Ordering::SeqCst);
        }
        self.running = false;
        self.closed = None;
        self.error = None;
        self.compare = None;
        self.compare_closed = None;
        self.cmp = None;
        self.epoch += 1;
    }

    pub fn settle(&mut self, board: i64, open_ns: Option<i64>) -> bool {
        if self.session.contains_key(&board) {
            return false;
        }
        match (open_ns, self.closed.as_ref().filter(|c| c.board_number == board && c.played)) {
            (Some(o), Some(c)) => {
                self.session.insert(board, (o, c.ns_score));
                true
            }
            _ => false,
        }
    }

    pub fn totals(&self) -> (usize, i32) {
        (self.session.len(), self.session.values().map(|&(o, c)| swing_ns(o, c)).sum())
    }
}

fn result_word(c: &Contract, made: i64) -> String {
    let d = made - c.target_tricks() as i64;
    if d > 0 { format!("+{d}") } else if d == 0 { "=".to_string() } else { d.to_string() }
}

pub fn room_line(r: &BoardRun) -> String {
    match &r.contract {
        Some(c) => format!("{} by {}, {} tricks ({}), N/S {:+}", c.to_str(), seat_to_char(c.declarer), r.declarer_tricks, result_word(c, r.declarer_tricks), r.ns_score),
        None => "Passed out, N/S 0".to_string(),
    }
}

fn side_words(imps: i32, human_ns: bool) -> String {
    let mine = if human_ns { imps } else { -imps };
    if mine == 0 { "0 IMP".to_string() } else { format!("{:+} IMP for you ({})", mine, if human_ns { "N/S" } else { "E/W" }) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImpHead {
    pub head: String,
    pub sub: String,
    pub sign: i32,
}

fn imps_word(n: i32) -> String {
    format!("{n:+} IMP{}", if n.abs() == 1 { "" } else { "s" }).replace("+0 ", "0 ")
}

pub fn imp_headline(open: &BoardRun, closed: Option<&BoardRun>, running: bool, error: Option<&str>, totals: (usize, i32), human_ns: bool) -> ImpHead {
    let side = if human_ns { "N/S" } else { "E/W" };
    let mine = |ns: i32| if human_ns { ns } else { -ns };
    match closed {
        Some(c) if c.played => {
            let m = mine(swing_ns(open.ns_score, c.ns_score));
            let verdict = match m.signum() {
                1 => "you did better than the computer table",
                -1 => "the computer table did better",
                _ => "the same result as the computer table",
            };
            let sub = format!("You are {side}. Session: {} over {} board{}.", imps_word(mine(totals.1)), totals.0, if totals.0 == 1 { "" } else { "s" });
            ImpHead { head: format!("{}: {verdict}", imps_word(m)), sub, sign: m.signum() }
        }
        _ => {
            let head = if running && error.is_none() { "IMPs: the computer table is still playing this board ...".to_string() } else { "No IMPs for this board: the computer table did not play it".to_string() };
            let sub = if totals.0 >= 1 { format!("You are {side}. Session: {} over {} board{}.", imps_word(mine(totals.1)), totals.0, if totals.0 == 1 { "" } else { "s" }) } else { format!("You are {side}.") };
            ImpHead { head, sub, sign: 0 }
        }
    }
}

pub fn score_lines(open: &BoardRun, closed: Option<&BoardRun>, running: bool, error: Option<&str>, totals: (usize, i32), human_ns: bool) -> String {
    let mut s = format!("Open room (your table): {}\n", room_line(open));
    match closed {
        Some(c) if c.played => {
            let swing = swing_ns(open.ns_score, c.ns_score);
            s += &format!("Closed room (computer, all four seats): {}\n", room_line(c));
            let verdict = biq_core::ai_analysis::room_verdict(open.ns_score, c.ns_score);
            s += &format!("IMP swing: {} ({}). Session: {} board{}, {}.", side_words(swing, human_ns), verdict, totals.0, if totals.0 == 1 { "" } else { "s" }, side_words(totals.1, human_ns));
        }
        _ => {
            if let Some(e) = error {
                s += &format!("Closed room: not played ({e}).");
            } else if running {
                s += "Closed room: the computer is still playing this board ...";
            } else {
                s += "Closed room: not available for this board.";
            }
        }
    }
    s
}

pub fn matches_board(run: &BoardRun, board: &BoardState, original: &[Vec<Card>; 4]) -> bool {
    if !run.pavlicek_id.is_empty() && original.iter().all(|h| h.len() == 13) {
        return run.pavlicek_id == pavlicek::deal_id(original);
    }
    run.board_number == board.board_number
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(table: &str, ns: i64, played: bool) -> BoardRun {
        BoardRun {
            table: table.into(),
            board_number: 1,
            pavlicek_id: String::new(),
            hands: Default::default(),
            auction: vec![],
            tricks: vec![],
            contract: None,
            declarer_tricks: 0,
            ns_score: ns,
            ew_score: -ns,
            played,
            ns_system: String::new(),
            ew_system: String::new(),
            vulnerability: None,
        }
    }

    #[test]
    fn imp_headline_both_sides() {
        let (open, closed) = (run("open", 50, true), run("closed", -140, true));
        let sw = swing_ns(open.ns_score, closed.ns_score);
        assert_eq!(sw, 5, "+190 is 5 IMPs");
        let ns = imp_headline(&open, Some(&closed), false, None, (3, 12), true);
        assert_eq!(ns.head, "+5 IMPs: you did better than the computer table");
        assert_eq!(ns.sign, 1);
        assert_eq!(ns.sub, "You are N/S. Session: +12 IMPs over 3 boards.");
        let ew = imp_headline(&open, Some(&closed), false, None, (3, 12), false);
        assert_eq!(ew.head, "-5 IMPs: the computer table did better");
        assert_eq!(ew.sign, -1);
        assert_eq!(ew.sub, "You are E/W. Session: -12 IMPs over 3 boards.");
        let one = imp_headline(&run("open", 420, true), Some(&run("closed", 450, true)), false, None, (1, -1), true);
        assert_eq!((one.head.as_str(), one.sign), ("-1 IMP: the computer table did better", -1));
        assert_eq!(one.sub, "You are N/S. Session: -1 IMP over 1 board.");
        let tie = imp_headline(&run("open", 420, true), Some(&run("closed", 420, true)), false, None, (2, 0), false);
        assert_eq!((tie.head.as_str(), tie.sign), ("0 IMPs: the same result as the computer table", 0));
        let none = imp_headline(&open, None, false, None, (0, 0), true);
        assert_eq!((none.head.as_str(), none.sign), ("No IMPs for this board: the computer table did not play it", 0));
        let unplayed = imp_headline(&open, Some(&run("closed", 0, false)), false, Some("no deal file"), (2, 4), false);
        assert!(unplayed.head.starts_with("No IMPs") && unplayed.sub.contains("-4 IMPs over 2 boards"), "{unplayed:?}");
        let busy = imp_headline(&open, None, true, None, (0, 0), true);
        assert!(busy.head.contains("still playing"), "{}", busy.head);
    }
}
