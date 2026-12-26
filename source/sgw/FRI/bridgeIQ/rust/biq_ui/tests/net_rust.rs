// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
mod common;
use biq_core::game::{Game, Phase};
use biq_core::models::*;
use biq_net::bot::{self, BotConfig, BotReport};
use biq_net::client::{Guest, GuestConfig, GuestEvent};
use biq_net::guest::{GuestTable, Update};
use biq_net::host::Who;
use common::*;
use std::time::{Duration, Instant};

fn summary_of(r: &BotReport) -> Option<Summary> {
    let o = r.outcome.clone()?;
    Some(Summary {
        auction: r.auction.clone(),
        contract: o.contract.map(|c| format!("{}{}{}{}", c.level, suit_to_char(c.suit), if c.redoubled { "XX" } else if c.doubled { "X" } else { "" }, seat_to_char(c.declarer))),
        declarer_tricks: o.declarer_tricks,
        ns_score: o.ns_score,
        ew_score: o.ew_score,
        plays: r.tricks.iter().flat_map(|t| t.cards.iter().enumerate().map(move |(i, c)| (((t.leader as usize + i) % 4) as Seat, *c))).collect(),
    })
}

fn masking_ok(r: &BotReport, dummy: Option<Seat>) -> (bool, String) {
    let first_card = r.received.iter().position(|m| m.ty == biq_net::protocol::MessageType::CardPlayed);
    let mine = r.seat.unwrap();
    for (seat, idx, reveal) in r.seats_seen_face_up() {
        if seat == mine && !reveal {
            continue;
        }
        let after_lead = first_card.is_some_and(|f| idx > f) || r.sent_cards >= 1;
        if reveal && after_lead && Some(seat) == dummy {
            continue;
        }
        return (false, format!("seat {} face up in message {idx} (reveal {reveal}, after the lead {after_lead})", seat_to_char(seat)));
    }
    let deals = r.received.iter().filter(|m| m.ty == biq_net::protocol::MessageType::DealStart && m.payload.get("reveal_dummy").is_none()).count();
    (deals >= 1, format!("{deals} deals"))
}

fn main() {
    biq_ui::testenv::isolate();
    let mut fails = vec![];
    let limit = Duration::from_secs(90);

    {
        let mut h = start_host(SOUTH, vec![], "");
        let mk = |seat: Seat, name: &str, first_bid: bool| {
            let cfg = BotConfig { guest: GuestConfig::new("127.0.0.1", h.port, name, Some(seat)), first_bid, limit };
            std::thread::spawn(move || bot::run_bot(cfg))
        };
        let (tn, te) = (mk(NORTH, "Nora", true), mk(EAST, "Eli", false));
        check(h.wait_seated(2, Duration::from_secs(10)), "(a) both guests sat down (North, East)", &mut fails);
        check(h.table.who(NORTH) == Who::Guest && h.table.who(EAST) == Who::Guest && h.table.who(WEST) == Who::Computer && h.table.who(SOUTH) == Who::Local, "(a) North and East are guests, West the computer, South the host's own player", &mut fails);
        h.deal(11);
        let r = h.drive(limit);
        check(r.is_ok(), &format!("(a) the board finished ({:?})", r), &mut fails);
        let host = h.summary();
        let (rn, re) = (tn.join().unwrap(), te.join().unwrap());
        println!("(a) host: {host:?}");
        check(host.contract.is_some(), "(a) the board has a contract (not passed out)", &mut fails);
        for (name, r) in [("North", &rn), ("East", &re)] {
            check(r.errors.is_empty(), &format!("(a) {name}: no errors ({:?})", r.errors), &mut fails);
            check(summary_of(r).as_ref() == Some(&host), &format!("(a) {name}: sees the host's auction, all 52 cards and result"), &mut fails);
            check(r.host_result == Some((host.declarer_tricks, host.ns_score, host.ew_score)), &format!("(a) {name}: the host's BOARD_COMPLETE agrees with what it worked out"), &mut fails);
            let dummy = h.table.game.as_ref().unwrap().dummy();
            let (ok, why) = masking_ok(r, dummy);
            check(ok, &format!("(a) {name}: only its own hand before the lead, dummy after it ({why})"), &mut fails);
        }
        let g = h.table.game.as_ref().unwrap();
        let calls_by = |seat: Seat| g.board.auction.iter().enumerate().filter(|(i, _)| (g.board.dealer as usize + i) % 4 == seat as usize).count();
        check(rn.sent_calls == calls_by(NORTH) && re.sent_calls == calls_by(EAST), &format!("(a) each guest sent exactly its own calls (N {}, E {})", rn.sent_calls, re.sent_calls), &mut fails);
        check(rn.sent_cards + re.sent_cards >= 1, "(a) the guests played cards", &mut fails);
        h.table.server.stop();
    }

    {
        let mut h = start_host(SOUTH, vec![WEST], "table pw");
        let try_join = |pw: &str, seat: Option<Seat>| -> GuestEvent {
            let mut c = GuestConfig::new("127.0.0.1", h.port, "Zed", seat);
            c.password = pw.into();
            let (g, rx) = Guest::start(c);
            let ev = rx.recv_timeout(Duration::from_secs(5)).expect("an answer");
            std::mem::forget(g);
            ev
        };
        check(matches!(try_join("", Some(NORTH)), GuestEvent::Failed { code, .. } if code == "wrong_password"), "a guest with no password is refused (needs a password)", &mut fails);
        check(matches!(try_join("nope", Some(NORTH)), GuestEvent::Failed { code, .. } if code == "wrong_password"), "a guest with the wrong password is refused", &mut fails);
        std::thread::sleep(std::time::Duration::from_millis(1100));
        check(matches!(try_join("  table pw ", Some(SOUTH)), GuestEvent::SeatTaken { .. }), "the host's own seat is taken (soft refusal, stays connected)", &mut fails);
        check(matches!(try_join("table pw", Some(WEST)), GuestEvent::SeatTaken { free, .. } if free == vec!['N', 'E']), "a closed (computer) seat is taken, the free seats are N and E", &mut fails);
        check(matches!(try_join("table pw", Some(EAST)), GuestEvent::Connected { seat, .. } if seat == EAST), "the right password takes a free seat", &mut fails);
        h.pump(Duration::from_millis(100));
        check(h.table.who(EAST) == Who::Guest, "the host sees the guest at East", &mut fails);
        h.table.server.stop();
    }

    {
        let mut h = start_host(SOUTH, vec![], "");
        let (mut guest, mut rx) = Guest::start(GuestConfig::new("127.0.0.1", h.port, "Eli", Some(EAST)));
        let mut table = GuestTable::new(EAST);
        let mut rep = BotReport::default();
        let mut first = true;
        h.wait_seated(1, Duration::from_secs(10));
        let pump_guest = |guest: &Guest, rx: &std::sync::mpsc::Receiver<GuestEvent>, table: &mut GuestTable, rep: &mut BotReport, first: &mut bool| {
            while let Ok(ev) = rx.try_recv() {
                if let GuestEvent::Connected { .. } = ev {
                    continue;
                }
                bot::feed(table, guest, ev, rep);
            }
            bot::act(table, guest, first, rep);
        };
        h.deal(23);
        let t0 = Instant::now();
        let mut e_cards = 0;
        while e_cards < 3 {
            assert!(t0.elapsed() < limit, "no progress");
            h.step().unwrap();
            pump_guest(&guest, &rx, &mut table, &mut rep, &mut first);
            e_cards = h.table.game.as_ref().map(|g| g.board.tricks.iter().flat_map(|t| t.cards.iter().enumerate().map(move |(i, _)| (t.leader as usize + i) % 4)).filter(|s| *s == EAST as usize).count()).unwrap_or(0);
            if h.table.phase() == Some(Phase::Done) {
                break;
            }
        }
        check(h.table.phase() == Some(Phase::Play), "(rejoin) East has played cards and the board is still on", &mut fails);
        let before = h.table.game.as_ref().unwrap().clone();
        guest.drop_connection();
        let t1 = Instant::now();
        while h.table.server.guest_seats().contains(&EAST) {
            assert!(t1.elapsed() < Duration::from_secs(10), "the host never noticed the drop");
            h.pump(Duration::from_millis(20));
        }
        check(h.table.who(EAST) == Who::Computer, "(rejoin) the dropped guest's seat is the computer's again", &mut fails);
        let mut computer_e = 0;
        let t2 = Instant::now();
        while computer_e < 1 && h.table.phase() == Some(Phase::Play) {
            assert!(t2.elapsed() < limit, "no progress");
            let (seat, who) = h.table.turn().unwrap();
            let moved = h.step().unwrap();
            if moved && seat == EAST && who == Who::Computer {
                computer_e += 1;
            }
        }
        check(computer_e >= 1 || h.table.phase() == Some(Phase::Done), "(rejoin) the computer played East's card while the guest was away", &mut fails);
        let mut sat = false;
        for _ in 0..20 {
            let (g2, rx2) = Guest::start(GuestConfig::new("127.0.0.1", h.port, "Eli", Some(EAST)));
            let ev = rx2.recv_timeout(Duration::from_secs(5));
            if matches!(ev, Ok(GuestEvent::Connected { .. })) {
                guest = g2;
                rx = rx2;
                sat = true;
                break;
            }
            h.pump(Duration::from_millis(100));
        }
        check(sat, "(rejoin) the guest sat down at East again", &mut fails);
        table = GuestTable::new(EAST);
        rep = BotReport::default();
        h.pump(Duration::from_millis(100));
        let t3 = Instant::now();
        while table.game.is_none() {
            assert!(t3.elapsed() < Duration::from_secs(10), "no state came");
            pump_guest(&guest, &rx, &mut table, &mut rep, &mut first);
            std::thread::sleep(Duration::from_millis(10));
        }
        let hg = h.table.game.as_ref().unwrap();
        let gg = table.game.as_ref().unwrap();
        let texts = |g: &Game| g.board.auction.iter().map(biq_core::game::bid_to_str).collect::<Vec<_>>();
        check(texts(gg) == texts(hg) && gg.board.tricks == hg.board.tricks && gg.to_act == hg.to_act, "(rejoin) the guest has the auction and every trick played, and whose move it is", &mut fails);
        check(gg.board.current_trick == hg.board.current_trick && gg.contract == hg.contract, "(rejoin) ... the trick in progress and the contract", &mut fails);
        check(gg.hand(EAST) == hg.hand(EAST) && !gg.hand(EAST).is_empty(), "(rejoin) its own hand is what is left of East's cards", &mut fails);
        let shown_dummy = if hg.dummy_exposed() { hg.dummy() } else { None };
        let seen: Vec<_> = rep.seats_seen_face_up().into_iter().filter(|(s, _, _)| *s != EAST && Some(*s) != shown_dummy).collect();
        check(seen.is_empty(), "(rejoin) the state shows no hand but East's (dummy only if it was shown)", &mut fails);
        check(before.board.tricks.len() <= gg.board.tricks.len(), "(rejoin) it has at least the tricks that were there when it dropped", &mut fails);
        let t4 = Instant::now();
        while h.table.phase() != Some(Phase::Done) {
            assert!(t4.elapsed() < limit, "no progress after the rejoin");
            h.step().unwrap();
            pump_guest(&guest, &rx, &mut table, &mut rep, &mut first);
        }
        let t5 = Instant::now();
        while table.outcome().is_none() && t5.elapsed() < Duration::from_secs(10) {
            pump_guest(&guest, &rx, &mut table, &mut rep, &mut first);
            std::thread::sleep(Duration::from_millis(10));
        }
        let host = h.summary();
        bot::finish(&table, &mut rep);
        check(summary_of(&rep).as_ref() == Some(&host), "(rejoin) after the rejoin the guest and the host agree on the auction, the 52 cards and the score", &mut fails);
        check(rep.errors.is_empty(), &format!("(rejoin) no errors on the guest ({:?})", rep.errors), &mut fails);
        let _ = Update::BoardDone;
        let _: Option<Game> = None;
        h.table.server.stop();
    }

    println!("{}", if fails.is_empty() { "NET RUST TEST PASSED" } else { "NET RUST TEST FAILED" });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
