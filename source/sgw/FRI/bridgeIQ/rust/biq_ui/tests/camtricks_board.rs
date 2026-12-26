// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_core::models::*;
use biq_core::sgw::{self, SgwBoard};
use biq_ui::analog::{self, BoardSetup};
use biq_ui::camtricks::{Question, Readings, TrickEvent, TrickReader, Zone};

fn corpus() -> Vec<SgwBoard> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../biq_core/tests/fixtures/sgw/log-064.bdl");
    sgw::parse_bdl(&std::fs::read_to_string(p).unwrap()).unwrap().boards
}

fn auction_of(b: &SgwBoard) -> Vec<Bid> {
    if !b.auction.is_empty() {
        return b.auction.clone();
    }
    let c = b.contract.unwrap();
    let mut v = vec![];
    let mut seat = b.dealer;
    while seat != c.declarer {
        v.push(biq_core::game::pass());
        seat = seat_next(seat);
    }
    v.push(biq_core::game::level_bid(c.level as i64, c.suit));
    if c.doubled || c.redoubled {
        v.push(biq_core::game::double());
        if c.redoubled {
            v.push(biq_core::game::redouble());
        }
    }
    v.extend([biq_core::game::pass(), biq_core::game::pass(), biq_core::game::pass()]);
    v
}

fn setup_of(b: &SgwBoard) -> BoardSetup {
    BoardSetup { number: b.number, dealer: b.dealer, vul: b.vul }
}

fn feed_trick(r: &mut TrickReader, t: &Trick, events: &mut Vec<TrickEvent>) {
    let mut on: [Option<Card>; 4] = [None; 4];
    for (k, &c) in t.cards.iter().enumerate() {
        let seat = (t.leader as usize + k) % 4;
        on[seat] = Some(c);
        let mut moving = Readings::cards(on);
        moving.steady = false;
        events.extend(r.feed(&moving));
        events.extend(r.feed(&Readings::cards(on)));
    }
    let mut lifting = Readings::cards(on);
    lifting.steady = false;
    events.extend(r.feed(&lifting));
    events.extend(r.feed(&Readings::empty()));
}

fn record(g: &biq_core::game::Game) -> SgwBoard {
    analog::board_record(g)
}

#[test]
fn corpus_boards_read_trick_by_trick_equal_the_record() {
    let boards = corpus();
    let full: Vec<&SgwBoard> = boards.iter().filter(|b| b.tricks.len() == 13 && b.contract.is_some()).collect();
    assert!(!full.is_empty(), "the corpus has a fully played board");
    for b in full {
        let mut r = TrickReader::new(setup_of(b), auction_of(b)).unwrap();
        assert_eq!(Some(r.contract), b.contract);
        let mut ev = vec![];
        for t in &b.tricks {
            assert_eq!(r.leader(), t.leader, "board {}: the leader", b.number);
            feed_trick(&mut r, t, &mut ev);
        }
        assert!(r.finished());
        assert!(!ev.iter().any(|e| matches!(e, TrickEvent::Asked(_))), "board {}: no question on a clean board: {ev:?}", b.number);
        assert_eq!(ev.iter().filter(|e| matches!(e, TrickEvent::TrickDone { .. })).count(), 13);
        assert!(ev.contains(&TrickEvent::BoardDone));
        let g = r.finish(None).unwrap();
        assert_eq!(g.phase, Phase::Done);
        let mine = record(&g);
        assert_eq!(mine.hands, b.hands.clone().map(|h| biq_core::game::sorted_cards(&h)), "board {}: the deal", b.number);
        assert_eq!(mine.auction.iter().map(sgw::call_text).collect::<Vec<_>>(), auction_of(b).iter().map(sgw::call_text).collect::<Vec<_>>());
        assert_eq!(mine.tricks, b.tricks, "board {}: the play", b.number);
        assert_eq!(mine.contract, b.contract);
        assert_eq!(mine.declarer_tricks, b.declarer_tricks);
        assert_eq!(mine.ns_score, b.ns_score, "board {}: the score", b.number);
        assert_eq!(r.read_sure, 52);
        let og = analog::game_from_board(&SgwBoard { auction: auction_of(b), ..b.clone() }).unwrap();
        let orig = sgw::board_from_game(&og.board, &og.original, &Default::default());
        let lines = |x: &SgwBoard| sgw::board_text(&SgwBoard { title: String::new(), ..x.clone() });
        assert_eq!(lines(&mine), lines(&orig), "board {}: the .sgw text", b.number);
    }
}

#[test]
fn a_claim_mid_board_with_the_rest_given_by_hand() {
    let b = corpus().into_iter().find(|b| b.tricks.len() == 13).unwrap();
    let mut r = TrickReader::new(setup_of(&b), auction_of(&b)).unwrap();
    let mut ev = vec![];
    for t in &b.tricks[..8] {
        feed_trick(&mut r, t, &mut ev);
    }
    let decl = b.contract.unwrap().declarer;
    let total = b.tricks.iter().filter(|t| seat_is_ns(t.winner.unwrap()) == seat_is_ns(decl)).count() as i64;
    assert!(r.claim(14).is_err());
    r.claim(total).unwrap();
    assert!(r.finish(None).is_err(), "the unseen cards must be given first");
    assert_eq!(r.unseen().len(), 20);
    assert_eq!(r.still_held(), 5);
    let mut rest: [Vec<Card>; 4] = Default::default();
    for t in &b.tricks[8..] {
        for (k, &c) in t.cards.iter().enumerate() {
            rest[(t.leader as usize + k) % 4].push(c);
        }
    }
    let mut wrong = rest.clone();
    wrong[0].pop();
    assert!(r.finish(Some(&wrong)).is_err());
    let g = r.finish(Some(&rest)).unwrap();
    assert_eq!(g.phase, Phase::Done);
    let mine = record(&g);
    assert_eq!(mine.hands, b.hands.clone().map(|h| biq_core::game::sorted_cards(&h)));
    assert_eq!(mine.tricks.len(), 8);
    assert_eq!(mine.declarer_tricks, b.declarer_tricks);
    assert_eq!(mine.ns_score, b.ns_score);
}

#[test]
fn kept_as_text_and_continued() {
    let b = corpus().into_iter().find(|b| b.tricks.len() == 13).unwrap();
    let mut r = TrickReader::new(setup_of(&b), auction_of(&b)).unwrap();
    let mut ev = vec![];
    for t in &b.tricks[..6] {
        feed_trick(&mut r, t, &mut ev);
    }
    let text = r.to_text();
    let mut back = TrickReader::from_text(&text).unwrap();
    assert_eq!(back.tricks, r.tricks);
    assert_eq!(back.leader(), b.tricks[6].leader);
    for t in &b.tricks[6..] {
        feed_trick(&mut back, t, &mut ev);
    }
    assert_eq!(record(&back.finish(None).unwrap()).tricks, b.tricks);
}

#[test]
fn a_confirmed_revoke_stays_in_the_record() {
    let calls: Vec<Bid> = "1NT P P P".split_whitespace().map(|t| sgw::parse_call(t).unwrap()).collect();
    let mut r = TrickReader::new(BoardSetup::for_number(1), calls).unwrap();
    let c = |s: &str| Card::from_str(s).unwrap();
    let mut ev = vec![];
    for i in 0..13u8 {
        let mut on = [None; 4];
        for s in 0..4u8 {
            on[s as usize] = Some(Card::new(s, i));
        }
        if i == 1 {
            on[NORTH as usize] = Some(c("HK"));
            on[EAST as usize] = Some(c("SK"));
        }
        ev.extend(r.feed(&Readings::cards(on)));
        if r.question().is_some() {
            assert!(matches!(r.question(), Some(Question::Revoke { seat: NORTH, .. })), "{:?}", r.question());
            ev.extend(r.confirm().unwrap());
        }
        ev.extend(r.feed(&Readings::empty()));
    }
    assert!(r.finished());
    let g = r.finish(None).unwrap();
    assert_eq!(g.phase, Phase::Done);
    assert_eq!(g.board.tricks.len(), 13);
    assert_eq!(g.board.tricks[1].cards, r.tricks[1].cards);
    let mut rd = Readings::empty();
    rd.zones[0] = Zone::Unclear("two cards".into());
    assert!(r.feed(&rd).is_empty(), "nothing is read after the board");
}
