// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[path = "common/analog_synth.rs"]
mod synth;

use biq_core::game::{Game, Phase};
use biq_core::models::*;
use biq_ui::analog::{self, By, Doubt, Event, TrackerConfig, TrickTracker};
use iq_vision::image::Rgb;
use iq_vision::synth::{effects, Scene};
use synth::*;

#[derive(Default, Debug)]
struct Tally {
    accepted: usize,
    by_player: usize,
    caught: Vec<Doubt>,
    unsure: usize,
    out_of_turn: usize,
    dummy: usize,
    tricks: usize,
}

fn track(t: &mut TrickTracker, frames: &[Rgb], plan: &[(Seat, Card)], tally: &mut Tally) {
    for f in frames {
        let mut ev = t.feed(&f.to_gray());
        while let Some(d) = t.doubt().cloned() {
            match &d {
                Doubt::NotLegal { .. } => tally.caught.push(d.clone()),
                Doubt::Unsure { .. } => tally.unsure += 1,
                Doubt::OutOfTurn { .. } => tally.out_of_turn += 1,
            }
            assert!(!d.words().is_empty());
            let n: usize = t.game.board.tricks.len() * 4 + t.game.board.current_trick.as_ref().map_or(0, |x| x.cards.len());
            ev.extend(t.correct(plan[n].1).expect("the planned card is legal"));
        }
        for e in ev {
            match e {
                Event::Played { by: By::Player, .. } => tally.by_player += 1,
                Event::Played { .. } => tally.accepted += 1,
                Event::DummyExposed { .. } => tally.dummy += 1,
                Event::TrickDone { .. } => tally.tricks += 1,
                _ => {}
            }
        }
    }
}

fn played_list(g: &Game) -> Vec<(Seat, Card)> {
    biq_ui::after::played(g)
}

#[test]
fn a_full_deal_is_scanned_from_one_picture() {
    isolate();
    let deck = learn(&deck_rows(None));
    let (mut read, mut wrong, mut asked) = (0, 0, 0);
    for seed in [3u64, 11] {
        let hands = deal(seed);
        let mut img = render(&deal_items(&hands), seed);
        let h = view().homography(&Scene::new(T, T));
        effects::glare(&mut img, h.apply(laid(EAST, 3).0), 40.0, 90.0);
        let mut scan = analog::scan_deal(&img.to_gray(), &cal(), &deck, 0.5);
        for s in 0..4 {
            for x in &scan.hands[s] {
                if let analog::Slot::Read { card, .. } = x {
                    read += 1;
                    if !hands[s].contains(card) {
                        wrong += 1;
                    }
                }
            }
        }
        for (s, i) in scan.to_fix() {
            asked += 1;
            let have: Vec<Card> = scan.hands[s as usize].iter().filter_map(|x| x.card()).collect();
            let c = *hands[s as usize].iter().find(|c| !have.contains(c)).unwrap();
            scan.fill(s, i, c).unwrap();
        }
        let got = scan.hands().unwrap();
        for s in 0..4 {
            let (mut a, mut b) = (got[s].clone(), hands[s].clone());
            a.sort_by_key(|c| c.code52());
            b.sort_by_key(|c| c.code52());
            assert_eq!(a, b, "seat {s}");
        }
        assert!(scan.fill(0, 0, got[1][0]).is_err(), "a card held elsewhere is refused");
    }
    eprintln!("deal scan: 2 deals, 104 cards; read by the camera {read}, wrong {wrong}, asked {asked}");
    assert_eq!(wrong, 0);
    assert!(read >= 96, "{read}");
}

#[test]
fn a_whole_board_is_played_through_pictures() {
    isolate();
    let hands = deal(5);
    let plan = planned(&hands, 17);
    assert_eq!(plan.len(), 52);
    let deck = learn(&deck_rows(None));
    let frames = play_frames(&hands, &plan, 52, 4, 40);
    let g = analog::game_after_auction(&hands, &setup(), &auction_calls()).unwrap();
    let mut t = TrickTracker::new(g, cal(), deck, TrackerConfig { steady_frames: 3, ..Default::default() });
    let mut tally = Tally::default();
    track(&mut t, &frames, &plan, &mut tally);
    eprintln!(
        "13 tricks, {} pictures: {} cards accepted without asking, {} chosen by the player (unsure {}, out of turn {}, stopped by the rules {})",
        frames.len(),
        tally.accepted,
        tally.by_player,
        tally.unsure,
        tally.out_of_turn,
        tally.caught.len()
    );
    assert!(t.finished(), "after {} tricks", t.game.board.tricks.len());
    assert_eq!(played_list(&t.game), plan, "the record is the play");
    assert_eq!(tally.dummy, 1);
    assert_eq!(tally.tricks, 13);
    assert_eq!(tally.accepted + tally.by_player, 52);
    assert!(tally.accepted >= 44, "{tally:?}");
    assert_eq!(t.counts.accepted, tally.accepted);
}

#[test]
fn a_wrong_reading_is_stopped_by_the_rules() {
    isolate();
    let hands = deal(5);
    let plan = planned(&hands, 17);
    let pos = |c: Card| plan.iter().position(|p| p.1 == c).unwrap();
    let (p, a, b) = (4..52)
        .filter(|&i| i % 4 != 0)
        .find_map(|i| {
            let (seat, a) = plan[i];
            let led = plan[i - i % 4].1.suit;
            if a.suit != led {
                return None;
            }
            hands[seat as usize].iter().copied().filter(|c| c.suit != a.suit && pos(*c) > i - i % 4 + 7).max_by_key(|c| pos(*c)).map(|b| (i, a, b))
        })
        .expect("a follow-suit play with another suit in hand");
    let deck = learn(&deck_rows(Some((a, b))));
    let stop = p - p % 4 + 4;
    let frames = play_frames(&hands, &plan, stop, 4, 40);
    let g = analog::game_after_auction(&hands, &setup(), &auction_calls()).unwrap();
    let mut t = TrickTracker::new(g, cal(), deck, TrackerConfig { steady_frames: 3, ..Default::default() });
    let mut tally = Tally::default();
    track(&mut t, &frames, &plan, &mut tally);
    eprintln!("wrong deck ({} learned as {}): caught {:?}; accepted {}, chosen {}", biq_core::sgw::card_text(a), biq_core::sgw::card_text(b), tally.caught, tally.accepted, tally.by_player);
    assert!(tally.caught.iter().any(|d| matches!(d, Doubt::NotLegal { read, .. } if *read == b)), "{tally:?}");
    assert_eq!(played_list(&t.game), plan[..stop].to_vec(), "only true cards reach the record");
    let rest = 13 - t.game.board.defense_tricks;
    let ev = t.claim(rest).unwrap();
    assert!(ev.contains(&Event::BoardDone) && t.finished());
}

#[test]
fn a_recorded_folder_replays_into_a_logged_board_and_back() {
    isolate();
    let dir = scratch("session");
    let hands = deal(8);
    let plan = planned(&hands, 23);
    let truth = write_session(&dir, &hands, &plan, 8);
    let (r, text) = analog::run_recorded(&dir).unwrap();
    eprintln!("recorded folder: {text}");
    assert_eq!(r.game.phase, Phase::Done);
    assert_eq!(played_list(&r.game), plan[..8].to_vec());
    assert_eq!(r.game.outcome, truth.outcome);
    assert!(r.events.iter().any(|e| matches!(e, Event::Claimed { .. })));
    let text = analog::sgw_text(&[analog::board_record(&r.game)]);
    let path = dir.join("analog.sgw");
    std::fs::write(&path, &text).unwrap();
    let f = biq_core::sgw::read_file(&path).unwrap();
    assert_eq!(f.boards.len(), 1);
    assert_eq!(f.boards[0].hands.iter().map(|h| h.len()).sum::<usize>(), 52);
    let back = analog::game_from_board(&f.boards[0]).unwrap();
    assert_eq!(back.phase, Phase::Done);
    assert_eq!(back.board.tricks, r.game.board.tricks);
    assert_eq!(back.outcome, r.game.outcome);
    assert_eq!(biq_ui::after::max_pos(&back), 6 + 8);
    let sv = biq_ui::after::score_view(&back, &biq_ui::after::AfterData::default());
    let _ = sv;
    assert_eq!(biq_ui::dealfile::read_file(&path).unwrap().len(), 1);
}
