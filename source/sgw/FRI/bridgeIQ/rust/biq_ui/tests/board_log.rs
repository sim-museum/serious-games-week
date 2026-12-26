// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::board_log::{self, BoardLog};
use biq_core::game::{self, Game, Phase};
use biq_core::models::*;
use biq_ui::paths;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn scripted(env: &game::Env, number: i64, calls: &[Bid]) -> Game {
    let mut g = Game::new_board(env, number).expect("deal");
    for b in calls {
        g.call(b.clone()).expect("legal call");
    }
    while g.phase == Phase::Play {
        let c = g.legal_plays()[0];
        g.play(c, &|c: &Contract, t: i32, v: bool| biq_core::scoring::calculate_contract_score(c, t, v) as i64).expect("legal card");
    }
    g
}

fn main() {
    biq_ui::testenv::isolate();
    let mut fails = vec![];
    let tmp = std::env::temp_dir().join(format!("biq_log_test_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    unsafe { std::env::set_var("BIQ_LOG_DIR", &tmp) };
    let env = paths::find_env().expect("data folder");
    check(board_log::log_dir(&env.data_dir) == tmp, "BIQ_LOG_DIR names the log folder", &mut fails);
    unsafe { std::env::remove_var("BIQ_LOG_DIR") };
    let default_dir = board_log::log_dir(&env.data_dir);
    check(default_dir.ends_with("DATA/LOG"), "without BIQ_LOG_DIR the folder is DATA/LOG beside the program", &mut fails);
    unsafe { std::env::set_var("BIQ_LOG_DIR", &tmp) };

    let one_nt = game::level_bid(1, NOTRUMP);
    let g1 = scripted(&env, 1, &[one_nt, game::pass(), game::pass(), game::pass()]);
    let mut g2 = Game::new_board(&env, 2).unwrap();
    for _ in 0..4 {
        g2.call(game::pass()).unwrap();
    }
    check(g1.phase == Phase::Done && g1.board.tricks.len() == 13, "the scripted board was played to the end", &mut fails);

    let log = BoardLog::new(&board_log::log_dir(&env.data_dir), "biq", "biq").unwrap();
    check(log.file == tmp.join("log-001.sgw"), "the first log file is log-001.sgw", &mut fails);
    let head = std::fs::read_to_string(&log.file).unwrap();
    check(head.starts_with("DOCTYPE: SGW 0.5\n# How to read this file\n"), "the .sgw header and its reading help", &mut fails);
    check(head.contains("\nDescription: log file from ") && head.contains("\nScoring: Teams, scored in IMPs\n"), "description and scoring", &mut fails);
    check(head.contains("\n  North-South system:") && head.lines().any(|l| l.starts_with("  East-West signals:") && l.ends_with("attitude: a high card encourages; count: high-low shows an even number")), "each pair's agreements in words", &mut fails);
    let extras = biq_core::sgw::LogExtras { players: ["Computer".into(), "Computer".into(), "You".into(), "Computer".into()], room: "Open".into(), no_deal_code: false, sections: vec![] };
    check(log.log_board(&g1.board, &g1.original, board_log::LogOpts::default(), &extras).unwrap(), "the played board is logged", &mut fails);
    check(!log.log_hand(&g2.board, &g2.original).unwrap(), "a passed-out board is not logged", &mut fails);

    let text = std::fs::read_to_string(&log.file).unwrap();
    println!("---- the first 40 lines of {}", log.file.display());
    for l in text.lines().take(40) {
        println!("{l}");
    }
    println!("----");
    let id = biq_core::pavlicek::deal_id(&g1.original);
    check(text.contains(&format!("\nBoard 1\n  Room: Open\n  Dealer: North\n  Vulnerable: None\n  Deal code: {id}\n")), "board, dealer, vulnerability and deal code", &mut fails);
    check(text.contains("\nAuction (* = alerted call)\n  West    North   East    South\n  -       1NT     Pass    Pass\n  Pass\n"), "the bidding table", &mut fails);
    check(text.contains("\nContract: 1NT by North\n  Dummy: South; opening lead: East\n"), "the contract line", &mut fails);
    let play_lines = text.lines().filter(|l| l.get(..7).map(|p| p.trim().parse::<u32>().is_ok()).unwrap_or(false) && l.contains('+')).count();
    check(play_lines == 13, &format!("13 trick lines (found {play_lines})"), &mut fails);
    let made = g1.board.declarer_tricks;
    check(text.contains(&format!("\nResult: {made} tricks, 1NT ")), "the result line", &mut fails);
    let ns = biq_core::scoring::calculate_contract_score(&g1.contract.unwrap(), made as i32, false) as i64;
    check(text.contains(&format!("\nScore: North-South {}\n", if ns > 0 { format!("+{ns}") } else { ns.to_string() })), "the score line", &mut fails);
    check(text.contains("\n  Room: Open\n") && text.contains("\n  South player: You\n") && text.contains("\nHands (high-card points after each seat)\n"), "room, players and the hand diagram", &mut fails);
    match biq_core::sgw::parse_sgw(&text) {
        Ok(f) => {
            let b = &f.boards[0];
            let mut hands = g1.original.clone();
            for h in hands.iter_mut() {
                h.sort_by_key(|c| (c.suit, c.rank));
            }
            check(f.boards.len() == 1 && b.hands == hands && b.contract == g1.contract && b.tricks == g1.board.tricks && b.auction.len() == 4, "the .sgw reads back to the deal, auction, contract and play", &mut fails);
        }
        Err(e) => check(false, &format!("the .sgw reads back ({e})"), &mut fails),
    }

    let bdl = board_log::bdl_entry(&g1.board, &g1.original).unwrap();
    check(bdl.contains(&format!("Deal         :   {id}\n")), "the BDL entry carries the deal code", &mut fails);
    check(bdl.contains("Deal-text    :   Board #1\nDealer       :   North\nVuln         :   None  \n"), "dealer, vulnerability and deal text", &mut fails);
    check(bdl.contains("Contract     :  1nt   North     +0\n"), "the contract line", &mut fails);
    check(bdl.contains("Trick-prep   : E \n"), "the opening leader", &mut fails);
    let is_trick = |l: &str| -> bool {
        if !(l.starts_with("Tricks       : ") || l.starts_with("             : ")) || l.len() < 24 {
            return false;
        }
        let r = l[15..].trim_start();
        match r.split_once(' ') {
            Some((n, rest)) => n.parse::<u32>().is_ok() && rest.len() > 6 && rest.starts_with(' ') && "NESW".contains(&rest[1..2]) && &rest[2..6] == "    ",
            None => false,
        }
    };
    let tricks_lines = bdl.lines().filter(|l| is_trick(l)).count();
    check(tricks_lines == 13, &format!("13 trick lines in the BDL (found {tricks_lines})"), &mut fails);
    let diff = made - 7;
    let res = if diff > 0 { format!("+{diff}") } else if diff == 0 { "=".into() } else { diff.to_string() };
    let score = board_log::simple_score(&g1.contract.unwrap(), made, false);
    check(bdl.contains(&format!("Result       :  1nt   North    {res}      {score}      {id}\n")), "the result line: tricks, score and deal id", &mut fails);
    check(bdl.trim_end().ends_with(&"*".repeat(60)), "the entry ends with the separator line", &mut fails);

    let pbn = std::fs::read_to_string(tmp.join("log-001.pbn")).unwrap();
    let hand = |s: usize| -> String {
        (0..4u8)
            .map(|su| {
                let mut cs: Vec<u8> = g1.original[s].iter().filter(|c| c.suit == su).map(|c| c.rank).collect();
                cs.sort_by(|a, b| b.cmp(a));
                cs.iter().map(|r| rank_to_char(*r)).collect::<String>()
            })
            .collect::<Vec<_>>()
            .join(".")
    };
    let deal = format!("N:{} {} {} {}", hand(0), hand(1), hand(2), hand(3));
    check(pbn.contains(&format!("[Deal \"{deal}\"]")), "the PBN deal line", &mut fails);
    check(pbn.starts_with("[Event \"BridgeIQ Session\"]\n[Board \"1\"]\n[Dealer \"N\"]\n[Vulnerable \"None\"]\n"), "the PBN header fields", &mut fails);
    check(pbn.contains("[Contract \"1NT\"]\n[Declarer \"N\"]\n") && pbn.contains(&format!("[Result \"{made}\"]")), "the PBN contract, declarer and result", &mut fails);
    check(pbn.matches("[Board ").count() == 1, "one PBN record (the passed-out board is not in it)", &mut fails);

    let ppl = std::fs::read(tmp.join("log-001.ppl")).unwrap();
    check(ppl.len() == 774 && ppl[0] == 1 && ppl[1] == 4, "the PPL is 774 bytes with the 01 04 header", &mut fails);
    check(&ppl[2..9] == b"Board 1", "the PPL names the board", &mut fails);
    let mut bits = [0u32; 4];
    for p in 0..4 {
        for su in 0..4 {
            let o = 0x30 + (p * 4 + su) * 2;
            bits[p] += u16::from_le_bytes([ppl[o], ppl[o + 1]]).count_ones();
        }
    }
    check(bits == [13, 13, 13, 13], "the PPL holds 13 cards in each hand", &mut fails);
    let mut seen = [false; 52];
    for i in 0..52 {
        seen[ppl[0x78 + i] as usize % 52] = true;
    }
    check(seen.iter().all(|x| *x) && ppl[0xAC] == 52, "the PPL play list is the 52 cards, each once", &mut fails);

    let log2 = BoardLog::new(&tmp, "biq", "biq").unwrap();
    check(log2.file == tmp.join("log-002.sgw"), "the next run's log is log-002.sgw", &mut fails);
    std::fs::write(tmp.join("log-003.bdl"), "DOCTYPE: BDL 17.1\n").unwrap();
    let log4 = BoardLog::new(&tmp, "biq", "biq").unwrap();
    check(log4.file == tmp.join("log-004.sgw"), "an old log-003.bdl keeps its number: the next log is log-004.sgw", &mut fails);
    let _ = std::fs::remove_dir_all(&tmp);
    println!("{}", if fails.is_empty() { "BOARD LOG TEST PASSED" } else { "BOARD LOG TEST FAILED" });
    game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
