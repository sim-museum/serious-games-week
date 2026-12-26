// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use biq_core::game::Phase;
use biq_core::models::*;
use biq_net::bot::{self, BotConfig, BotReport};
use biq_net::client::{Guest, GuestConfig, GuestEvent};
use biq_net::guest::GuestTable;
use biq_net::host::Who;
use common::*;
use std::time::{Duration, Instant};

fn drive_counting(h: &mut Host, limit: Duration) -> Result<[usize; 4], String> {
    let t0 = Instant::now();
    let mut local = [0usize; 4];
    while h.table.phase() != Some(Phase::Done) {
        if t0.elapsed() > limit {
            return Err("the board did not finish in time".into());
        }
        let turn = h.table.turn();
        let play = h.table.phase() == Some(Phase::Play);
        let moved = h.step()?;
        if moved && play {
            if let Some((seat, Who::Local)) = turn {
                local[seat as usize] += 1;
            }
        }
    }
    h.pump(Duration::from_millis(50));
    Ok(local)
}

fn cards_by(r: &BotReport, seat: Seat) -> usize {
    r.cards_played.iter().filter(|(s, _)| *s == seat).count()
}

fn main() {
    biq_ui::testenv::isolate();
    let mut fails = vec![];
    let limit = Duration::from_secs(25);

    {
        let mut found = false;
        for board in 1..60 {
            let mut h = start_host(SOUTH, vec![], "");
            let cfg = BotConfig { guest: GuestConfig::new("127.0.0.1", h.port, "Eli", Some(EAST)), first_bid: true, limit };
            let t = std::thread::spawn(move || bot::run_bot(cfg));
            h.wait_seated(1, Duration::from_secs(10));
            h.pump(Duration::from_millis(300));
            h.deal(board);
            let r = drive_counting(&mut h, limit);
            let rep = t.join().unwrap();
            let g = h.table.game.as_ref().unwrap();
            let declarer = g.declarer();
            h.table.server.stop();
            println!("(a) board {board}: declarer {declarer:?}, drive {:?}, guest errors {:?}", r.as_ref().map(|_| ()), rep.errors);
            if r.is_err() || declarer != Some(WEST) {
                continue;
            }
            found = true;
            println!("(a) board {board}: West declares, the guest at East played {} cards", rep.cards_played.len());
            check(rep.errors.is_empty(), &format!("(a) no errors ({:?})", rep.errors), &mut fails);
            check(cards_by(&rep, WEST) == 13 && cards_by(&rep, EAST) == 13, "(a) the guest played all 26 cards of declarer West and dummy East", &mut fails);
            let host_view = h.summary();
            check(rep.outcome.is_some() && rep.host_result == Some((host_view.declarer_tricks, host_view.ns_score, host_view.ew_score)), "(a) the guest and the host agree on the result", &mut fails);
            let west_from_guest = h.log.iter().filter(|a| matches!(a, biq_net::host::Applied::Card { seat, .. } if *seat == WEST)).count();
            check(west_from_guest == 13, &format!("(a) the host did not play West's cards for the computer: {west_from_guest} of 13 came from the guest"), &mut fails);
            let shown = rep.received.iter().filter(|m| m.payload.get("for_partner").is_some()).count();
            check(shown == 1, &format!("(a) the guest was shown its computer partner's hand once ({shown})"), &mut fails);
            break;
        }
        check(found, "(a) a board where West declares turned up", &mut fails);
    }

    {
        let mut found = false;
        for board in 1..60 {
            let mut h = start_host(SOUTH, vec![NORTH, EAST, WEST], "");
            h.deal(board);
            let r = drive_counting(&mut h, limit);
            let declarer = h.table.game.as_ref().unwrap().declarer();
            h.table.server.stop();
            let Ok(local) = r else { continue };
            if declarer != Some(NORTH) {
                continue;
            }
            found = true;
            println!("(b) board {board}: North declares, the host's player played {local:?}");
            check(local[NORTH as usize] == 13 && local[SOUTH as usize] == 13, "(b) the host's own player played all 26 cards of declarer North and dummy South", &mut fails);
            break;
        }
        check(found, "(b) a board where North declares turned up", &mut fails);
    }

    {
        let (mut south_dec, mut north_dec) = (false, false);
        for board in 1..80 {
            if south_dec && north_dec {
                break;
            }
            let mut h = start_host(SOUTH, vec![EAST, WEST], "");
            let cfg = BotConfig { guest: GuestConfig::new("127.0.0.1", h.port, "Nora", Some(NORTH)), first_bid: true, limit };
            let t = std::thread::spawn(move || bot::run_bot(cfg));
            h.wait_seated(1, Duration::from_secs(10));
            h.pump(Duration::from_millis(300));
            h.deal(board);
            let r = drive_counting(&mut h, limit);
            let rep = t.join().unwrap();
            let declarer = h.table.game.as_ref().unwrap().declarer();
            h.table.server.stop();
            let Ok(local) = r else { continue };
            let shown = rep.received.iter().filter(|m| m.payload.get("for_partner").is_some()).count();
            check(shown == 0, &format!("(c) board {board}: a human partner is never shown a hand it does not hold"), &mut fails);
            match declarer {
                Some(SOUTH) if !south_dec => {
                    south_dec = true;
                    check(local[SOUTH as usize] == 13 && local[NORTH as usize] == 13 && rep.cards_played.is_empty(), &format!("(c) board {board}: South declares: the host's player plays both, the guest is dummy and plays none"), &mut fails);
                }
                Some(NORTH) if !north_dec => {
                    north_dec = true;
                    check(rep.cards_played.len() == 26 && local == [0; 4], &format!("(c) board {board}: North declares: the guest plays both, the host's player is dummy and plays none"), &mut fails);
                }
                _ => {}
            }
        }
        check(south_dec && north_dec, "(c) boards with each partner as declarer turned up", &mut fails);
    }

    for swap in [true, false] {
        let mut found = false;
        for board in 1..60 {
            let mut h = start_host(SOUTH, vec![], "");
            let (guest, rx) = Guest::start(GuestConfig::new("127.0.0.1", h.port, "Eli", Some(EAST)));
            let mut table = GuestTable::new(EAST);
            table.swap = swap;
            let mut rep = BotReport::default();
            let mut first = true;
            h.wait_seated(1, Duration::from_secs(10));
            h.pump(Duration::from_millis(300));
            h.deal(board);
            let t0 = Instant::now();
            let mut bottoms: Vec<Seat> = vec![];
            while h.table.phase() != Some(Phase::Done) && t0.elapsed() < limit {
                h.step().unwrap();
                while let Ok(ev) = rx.try_recv() {
                    if let GuestEvent::Connected { .. } = ev {
                        continue;
                    }
                    bot::feed(&mut table, &guest, ev, &mut rep);
                }
                bot::act(&mut table, &guest, &mut first, &mut rep);
                if let Some(g) = table.game.as_ref().filter(|g| g.phase == Phase::Play && table.known[WEST as usize]) {
                    bottoms.push(g.human);
                }
            }
            let declarer = h.table.game.as_ref().and_then(|g| g.declarer());
            guest.leave();
            h.table.server.stop();
            if declarer != Some(WEST) || h.table.phase() != Some(Phase::Done) {
                continue;
            }
            found = true;
            let want = if swap { WEST } else { EAST };
            check(!bottoms.is_empty() && bottoms.iter().all(|b| *b == want), &format!("(d) switch {}: the guest's table has {} at the bottom through the play ({} looks)", if swap { "on" } else { "off" }, seat_to_char(want), bottoms.len()), &mut fails);
            check(rep.errors.is_empty() && cards_by(&rep, WEST) == 13 && cards_by(&rep, EAST) == 13, &format!("(d) switch {}: the guest still plays all 26 cards ({:?})", if swap { "on" } else { "off" }, rep.errors), &mut fails);
            break;
        }
        check(found, "(d) a board where West declares turned up (guest)", &mut fails);
        let mut found = false;
        for board in 1..60 {
            let mut h = start_host(SOUTH, vec![NORTH, EAST, WEST], "");
            h.table.settings.swap_ns_declarer = swap;
            h.deal(board);
            let t0 = Instant::now();
            let mut bottoms: Vec<Seat> = vec![];
            while h.table.phase() != Some(Phase::Done) && t0.elapsed() < limit {
                h.step().unwrap();
                if let Some(g) = h.table.game.as_ref().filter(|g| g.phase == Phase::Play) {
                    bottoms.push(g.human);
                }
            }
            let declarer = h.table.game.as_ref().and_then(|g| g.declarer());
            h.table.server.stop();
            if declarer != Some(NORTH) || h.table.phase() != Some(Phase::Done) {
                continue;
            }
            found = true;
            let want = if swap { NORTH } else { SOUTH };
            check(!bottoms.is_empty() && bottoms.iter().all(|b| *b == want), &format!("(d) switch {}: the host person's table has {} at the bottom through the play ({} looks)", if swap { "on" } else { "off" }, seat_to_char(want), bottoms.len()), &mut fails);
            break;
        }
        check(found, "(d) a board where North declares turned up (host)", &mut fails);
    }
    {
        let mut h = start_host(SOUTH, vec![EAST, WEST], "");
        let (guest, rx) = Guest::start(GuestConfig::new("127.0.0.1", h.port, "Nora", Some(NORTH)));
        let mut table = GuestTable::new(NORTH);
        let mut rep = BotReport::default();
        let mut first = true;
        h.wait_seated(1, Duration::from_secs(10));
        h.pump(Duration::from_millis(300));
        h.deal(2);
        let t0 = Instant::now();
        let mut turned = false;
        while h.table.phase() != Some(Phase::Done) && t0.elapsed() < limit {
            h.step().unwrap();
            while let Ok(ev) = rx.try_recv() {
                if let GuestEvent::Connected { .. } = ev {
                    continue;
                }
                bot::feed(&mut table, &guest, ev, &mut rep);
            }
            bot::act(&mut table, &guest, &mut first, &mut rep);
            turned |= table.game.as_ref().is_some_and(|g| g.human != NORTH) || h.table.game.as_ref().is_some_and(|g| g.human != SOUTH);
        }
        guest.leave();
        h.table.server.stop();
        check(!turned && h.table.phase() == Some(Phase::Done), "(d) two people as partners: neither table turns", &mut fails);
    }

    println!("{}", if fails.is_empty() { "U14a NET PARTNER TEST PASSED" } else { "U14a NET PARTNER TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
