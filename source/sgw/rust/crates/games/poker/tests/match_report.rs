// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::sync::OnceLock;

use iq_report::check::check;
use poker::cards::Card;
use poker::game::Player;
use poker::match_pdf::{match_pdf, match_report, table_diagram, PdfOptions};
use poker::match_report::{key_moments, match_stats, record_from_window, ActRec, HandRecord, Kind, Match, PotRec, SeatRec};
use poker::rng::PyRandom;
use poker::window::{Need, Start, Window};

fn c(s: &str) -> Vec<Card> {
    poker::cards::parse_cards(s).unwrap()
}

fn seat(i: usize, name: &str, start: i64, end: i64, cards: &str, showdown: bool) -> SeatRec {
    SeatRec { seat: i, name: name.into(), colour: None, human: i == 0, dealt: true, start, end, cards: if cards.is_empty() { vec![] } else { c(cards) }, showdown, folded_on: None }
}

fn act(seat: usize, street: usize, kind: Kind, put: i64, to: i64, to_call: i64) -> ActRec {
    ActRec { seat, street, kind, put, to, to_call, all_in: false }
}

fn scripted() -> Match {
    use Kind::*;
    let fold = |mut s: SeatRec, st: usize| {
        s.folded_on = Some(st);
        s
    };
    let h1 = HandRecord {
        number: 1,
        blinds: (1, 2),
        button: 0,
        sb: 1,
        bb: 2,
        viewer: 0,
        seats: vec![seat(0, "Ann", 100, 66, "AhKd", true), fold(seat(1, "Bob", 100, 99, "", false), 0), seat(2, "Cleo", 100, 135, "7c7d", true)],
        board: c("Ks7h2c9dQs"),
        actions: vec![
            act(0, 0, Raise, 6, 6, 2),
            act(1, 0, Fold, 0, 1, 5),
            act(2, 0, Call, 4, 6, 4),
            act(2, 1, Check, 0, 0, 0),
            act(0, 1, Bet, 8, 8, 0),
            act(2, 1, Call, 8, 8, 8),
            act(2, 2, Check, 0, 0, 0),
            act(0, 2, Check, 0, 0, 0),
            act(2, 3, Bet, 20, 20, 0),
            act(0, 3, Call, 20, 20, 20),
        ],
        pots: vec![PotRec { label: "Main pot".into(), amount: 69, winners: vec!["Cleo".into()], refund: false }],
        pot_total: 69,
        showdown: true,
        equity: vec![],
        story: String::new(),
        review: String::new(),
        model_text: String::new(),
        flagged: vec![],
    };
    let h2 = HandRecord {
        number: 2,
        blinds: (1, 2),
        button: 1,
        sb: 2,
        bb: 0,
        viewer: 0,
        seats: vec![fold(seat(0, "Ann", 66, 64, "9s4d", false), 0), fold(seat(1, "Bob", 99, 81, "", false), 1), seat(2, "Cleo", 135, 155, "", false)],
        board: c("Jc8c3h"),
        actions: vec![act(1, 0, Raise, 6, 6, 2), act(2, 0, Raise, 17, 18, 5), act(0, 0, Fold, 0, 2, 16), act(1, 0, Call, 12, 18, 12), act(2, 1, Bet, 20, 20, 0), act(1, 1, Fold, 0, 0, 20)],
        pots: vec![PotRec { label: "Main pot".into(), amount: 58, winners: vec!["Cleo".into()], refund: false }],
        pot_total: 58,
        showdown: false,
        equity: vec![],
        story: String::new(),
        review: String::new(),
        model_text: String::new(),
        flagged: vec![],
    };
    let h3 = HandRecord {
        number: 3,
        blinds: (1, 2),
        button: 2,
        sb: 0,
        bb: 1,
        viewer: 0,
        seats: vec![fold(seat(0, "Ann", 64, 50, "Qh9h", false), 2), seat(1, "Bob", 81, 95, "", false), fold(seat(2, "Cleo", 155, 155, "", false), 0)],
        board: c("Qd5s2s8h"),
        actions: vec![
            act(2, 0, Fold, 0, 0, 2),
            act(0, 0, Call, 1, 2, 1),
            act(1, 0, Check, 0, 2, 0),
            act(0, 1, Bet, 4, 4, 0),
            act(1, 1, Raise, 12, 12, 4),
            act(0, 1, Call, 8, 12, 8),
            act(0, 2, Check, 0, 0, 0),
            act(1, 2, Bet, 20, 20, 0),
            act(0, 2, Fold, 0, 0, 20),
        ],
        pots: vec![PotRec { label: "Main pot".into(), amount: 48, winners: vec!["Bob".into()], refund: false }],
        pot_total: 48,
        showdown: false,
        equity: vec![],
        story: String::new(),
        review: String::new(),
        model_text: String::new(),
        flagged: vec![],
    };
    Match { started: "2026-12-11 20:00".into(), hands: vec![h1, h2, h3], saved_hands: 0, ..Default::default() }
}


#[test]
fn statistics_of_a_scripted_match_match_the_hand_count() {
    let m = scripted();
    let s = match_stats(&m.hands);
    let names: Vec<&str> = s.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Ann", "Bob", "Cleo"]);
    let (a, b, cl) = (&s[0], &s[1], &s[2]);
    assert_eq!((a.hands, a.vpip, a.pfr), (3, 2, 1));
    assert_eq!((a.post_aggr, a.post_calls, a.aggression()), (2, 2, Some(1.0)));
    assert_eq!((a.faced_bets, a.folds_to_bets), (3, 1));
    assert_eq!((a.three_bet_chances, a.three_bets), (0, 0));
    assert_eq!((a.cbet_chances, a.cbets), (1, 1));
    assert_eq!((a.saw_flop, a.showdowns, a.showdowns_won), (2, 1, 0));
    assert_eq!((a.biggest_pot_won, a.biggest_loss, a.net), (0, 34, -50));
    assert!((a.net_bb + 25.0).abs() < 1e-9);
    assert!((a.bb_per_100().unwrap() + 2500.0 / 3.0).abs() < 1e-6);
    assert_eq!(a.stacks, vec![(1, 66), (2, 64), (3, 50)]);
    assert_eq!((b.hands, b.vpip, b.pfr), (3, 1, 1));
    assert_eq!((b.post_aggr, b.post_calls), (2, 0));
    assert!(b.aggression().unwrap().is_infinite());
    assert_eq!((b.faced_bets, b.folds_to_bets), (2, 1));
    assert_eq!((b.three_bet_chances, b.three_bets), (1, 0));
    assert_eq!((b.cbet_chances, b.cbets), (0, 0));
    assert_eq!((b.saw_flop, b.showdowns, b.showdowns_won), (2, 0, 0));
    assert_eq!((b.biggest_pot_won, b.biggest_loss, b.net), (48, 18, -5));
    assert_eq!((cl.hands, cl.vpip, cl.pfr), (3, 2, 1));
    assert_eq!((cl.post_aggr, cl.post_calls, cl.aggression()), (2, 1, Some(2.0)));
    assert_eq!((cl.faced_bets, cl.folds_to_bets), (1, 0));
    assert_eq!((cl.three_bet_chances, cl.three_bets, cl.three_bet_pct()), (2, 1, Some(50.0)));
    assert_eq!((cl.cbet_chances, cl.cbets), (1, 1));
    assert_eq!((cl.saw_flop, cl.showdowns, cl.showdowns_won, cl.wtsd_pct(), cl.wsd_pct()), (2, 1, 1, Some(50.0), Some(100.0)));
    assert_eq!((cl.biggest_pot_won, cl.biggest_loss, cl.net), (69, 0, 55));
    assert!((cl.net_bb - 27.5).abs() < 1e-9);
    assert_eq!(s.iter().map(|p| p.net).sum::<i64>(), 0, "chips are only moved");
}


#[test]
fn the_pdf_of_the_scripted_match_parses_back_with_its_numbers() {
    let m = scripted();
    let k = key_moments(&m);
    assert_eq!(k.iter().map(|x| x.hand).collect::<Vec<_>>(), vec![0, 1, 2]);
    assert!(k[0].reasons.iter().any(|r| r.contains("showdown")));
    let bytes = match_pdf(&m, &PdfOptions::default());
    let sum = check(&bytes).expect("a valid PDF");
    let all: String = (0..sum.pages).map(|p| sum.page_text(p)).collect();
    for want in ["Poker match report", "Statistics for the whole match", "VPIP", "Key moments", "All hands", "Cleo", "+$55", "-$50", "50% (1/2)"] {
        assert!(all.contains(want), "{want:?} missing in the PDF text");
    }
}

struct Played {
    m: Match,
    history: Vec<(String, i64, i64, i64)>,
    real: Vec<Vec<Vec<Card>>>,
}

fn played() -> &'static Played {
    static P: OnceLock<Played> = OnceLock::new();
    P.get_or_init(|| play_match(20261211, 14))
}

fn play_match(seed: u128, hands: usize) -> Played {
    let mut rng = PyRandom::new(seed);
    let mut players = vec![Player::new("Hero", "human")];
    for (n, s) in poker::bots::make_random_bot_lineup(&mut rng) {
        players.push(Player::new(n, s));
    }
    let mut w = Window::new(players);
    w.engine_bots = false;
    let mut m = Match::default();
    let mut real = vec![];
    let mut k = 0usize;
    for _ in 0..hands {
        if w.start_hand(&mut rng) != Start::Dealt {
            break;
        }
        for _ in 0..400 {
            match w.need() {
                Need::Human => {
                    k += 1;
                    let (a, amt) = if k % 7 == 0 { ('f', 0) } else if k % 5 == 0 { ('r', 3 * w.g.bb_amount()) } else { ('c', 0) };
                    w.apply_human_action(&mut rng, a, amt);
                }
                Need::Bot(_) => {
                    w.bot_step(&mut rng);
                }
                Need::NextCard => w.next_card(&mut rng),
                _ => break,
            }
        }
        assert_eq!(w.need(), Need::HandOver);
        let r = record_from_window(&w, 0, false, &|_| None, "").expect("a record of the finished hand");
        assert_eq!(r.seats.iter().map(|s| s.end - s.start).sum::<i64>(), 0, "hand {}", r.number);
        let refunds: i64 = w.last_pot_breakdown.iter().filter(|p| p.uncalled).map(|p| p.amount).sum();
        assert_eq!(r.pot_total, w.g.players.iter().map(|p| p.total_invested).sum::<i64>() - refunds, "hand {}: pot", r.number);
        let active = w.g.players.iter().filter(|p| p.active).count();
        for (i, s) in r.seats.iter().enumerate() {
            assert_eq!(s.showdown, active > 1 && w.g.players[i].active, "hand {}: seat {i}", r.number);
        }
        real.push(w.g.players.iter().map(|p| p.hand.clone()).collect());
        m.upsert(r);
    }
    let history = m
        .hands
        .iter()
        .flat_map(|h| h.seats.iter().map(|s| s.name.clone()))
        .fold(vec![], |mut v: Vec<String>, n| {
            if !v.contains(&n) {
                v.push(n);
            }
            v
        })
        .into_iter()
        .map(|n| {
            let empty = vec![];
            let h = w.ctx.history.history_of(&n).unwrap_or(&empty);
            let sum = |f: fn(&poker::tom::Cell169) -> i64| h.iter().map(|(_, c)| f(c)).sum::<i64>();
            (n.clone(), sum(|c| c.seen), sum(|c| c.played), sum(|c| c.raised))
        })
        .collect();
    Played { m, history, real }
}

fn sym(cs: &[Card]) -> String {
    cs.iter()
        .map(|c| {
            let s = c.to_string();
            let suit = match &s[1..] {
                "s" => '\u{2660}',
                "h" => '\u{2665}',
                "d" => '\u{2666}',
                _ => '\u{2663}',
            };
            format!("{}{suit}", &s[..1])
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn a_played_match_keeps_no_hidden_card() {
    let p = played();
    assert!(p.m.hands.len() >= 10, "hands {}", p.m.hands.len());
    let mut hidden = 0;
    for (h, real) in p.m.hands.iter().zip(&p.real) {
        for (i, s) in h.seats.iter().enumerate() {
            if i == h.viewer || s.showdown {
                assert_eq!(&s.cards, &real[i], "hand {}: seat {i} should be shown", h.number);
                continue;
            }
            assert!(s.cards.is_empty(), "hand {}: seat {i}'s hidden cards kept", h.number);
            if real[i].len() < 2 {
                continue;
            }
            hidden += 1;
            let plain: String = real[i].iter().map(|c| c.to_string()).collect::<Vec<_>>().join(" ");
            for t in [&h.story, &h.review, &h.model_text] {
                assert!(!t.contains(&plain) && !t.contains(&sym(&real[i])), "hand {}: seat {i}'s hidden hand {plain} in the text", h.number);
            }
            assert!(h.equity.iter().all(|(n, _)| n != &s.name), "hand {}: seat {i}'s equity kept", h.number);
        }
        assert!(!h.story.is_empty(), "hand {}: the narrative", h.number);
    }
    assert!(hidden > 10, "the match had hidden hands to keep out ({hidden})");
    assert!(p.m.hands.iter().any(|h| !h.equity.is_empty()), "the viewer's equity rows");
}

#[test]
fn a_played_match_agrees_with_the_session_history() {
    let p = played();
    let stats = match_stats(&p.m.hands);
    assert_eq!(stats.len(), p.history.len());
    for (name, seen, played, raised) in &p.history {
        let s = stats.iter().find(|s| &s.name == name).expect("a player's numbers");
        assert_eq!((s.hands as i64, s.vpip as i64, s.pfr as i64), (*seen, *played, *raised), "{name}: hands, VPIP, PFR");
    }
    assert!(stats.iter().any(|p| p.saw_flop > 0) && stats.iter().any(|p| p.showdowns > 0));
    assert_eq!(stats.iter().map(|p| p.net).sum::<i64>(), 0);
}

#[test]
fn the_pdf_of_a_played_match_is_valid_and_shows_no_hidden_card() {
    let p = played();
    for h in &p.m.hands {
        let d = table_diagram(h);
        for (s, rec) in d.seats.iter().zip(&h.seats) {
            assert_eq!(s.cards.len(), rec.cards.len(), "hand {}: the diagram shows only the record's cards", h.number);
        }
    }
    let o = PdfOptions { table: "Against the computer players".into(), saved: "2026-12-11 22:00".into(), ..PdfOptions::default() };
    let r = match_report(&p.m, &o);
    assert!(r.diagrams() >= 4 && r.diagrams() <= 12 + 2, "diagrams {}", r.diagrams());
    let bytes = r.to_bytes();
    let s = check(&bytes).expect("a valid PDF");
    assert!(s.pages >= 4, "pages {}", s.pages);
    if let Ok(dir) = std::env::var("POKER_MATCH_PDF_OUT") {
        std::fs::write(format!("{dir}/poker_match_test.pdf"), &bytes).unwrap();
    }
}
