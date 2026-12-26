// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{level_bid, pass};
use biq_core::models::*;
use biq_core::play::dd_cards::Lost;
use biq_core::scoring::calculate_contract_score;
use biq_ui::annotate::{self, AiText, Dd, Facts, Room, Signal};
use biq_ui::{annotate_pdf, dealfile, pbn_check, u13_lin};

const DEAL: &str = "N:AK7.T72.J974.AK9 J82.J854.KT8.Q87 Q643.AQ63.Q2.T65 T95.K9.A653.J432";

fn hands() -> [Vec<Card>; 4] {
    let h = dealfile::pbn_deal(DEAL).unwrap();
    [0, 1, 2, 3].map(|s| h[s].clone().unwrap().cards)
}

fn play(hands: &[Vec<Card>; 4], c: &Contract, n: usize, high: bool) -> (Vec<Trick>, i64) {
    let mut h = hands.clone();
    let trump = if c.suit == NOTRUMP { None } else { Some(c.suit) };
    let mut leader = seat_next(c.declarer);
    let mut tricks = vec![];
    let mut won = 0;
    for _ in 0..n {
        let mut cards: Vec<Card> = vec![];
        for k in 0..4 {
            let s = ((leader as usize + k) % 4) as usize;
            let card = if k == 0 {
                let long = (0..4u8).max_by_key(|su| (h[s].iter().filter(|c| c.suit == *su).count(), 4 - su)).unwrap();
                *h[s].iter().filter(|c| c.suit == long).min_by_key(|c| c.rank).unwrap()
            } else {
                let led = cards[0].suit;
                let follow: Vec<Card> = h[s].iter().copied().filter(|c: &Card| c.suit == led).collect();
                let pool = if follow.is_empty() { h[s].clone() } else { follow };
                if high { *pool.iter().min_by_key(|c| c.rank).unwrap() } else { *pool.iter().max_by_key(|c| c.rank).unwrap() }
            };
            h[s].retain(|x| *x != card);
            cards.push(card);
        }
        let w = trick_winner(&cards, leader, trump);
        if seat_is_ns(w) == seat_is_ns(c.declarer) {
            won += 1;
        }
        tricks.push(Trick { cards, leader, winner: Some(w) });
        leader = w;
    }
    (tricks, won)
}

fn auction() -> Vec<Bid> {
    let mut stayman = level_bid(2, CLUBS);
    stayman.alert = true;
    stayman.explanation = "Stayman: asks for a four-card major {artificial}, \"forcing\" \u{2665}/\u{2660}".into();
    vec![pass(), level_bid(1, NOTRUMP), pass(), stayman, pass(), level_bid(2, DIAMONDS), pass(), level_bid(3, NOTRUMP), pass(), pass(), pass()]
}

fn ns_score(c: &Contract, tricks: i64, vul: Vulnerability) -> i64 {
    let s = calculate_contract_score(c, tricks as i32, vul.is_vulnerable(c.declarer)) as i64;
    if seat_is_ns(c.declarer) { s } else { -s }
}

fn room(players: [&str; 4], high: bool, n: usize) -> Room {
    let c = Contract { level: 3, suit: NOTRUMP, doubled: false, redoubled: false, declarer: NORTH };
    let (tricks, won) = play(&hands(), &c, n, high);
    let made = if n == 13 { won } else { won + 1 };
    Room {
        players: players.map(String::from),
        auction: auction(),
        tricks,
        contract: Some(c),
        declarer_tricks: made,
        ns_score: ns_score(&c, made, Vulnerability::Both),
        ns_system: "Precision".into(),
        ew_system: "Precision".into(),
        lost: None,
        signals: vec![],
    }
}

const AI: &str = "Verdict: closed room better\n1. S, trick 4 (open room)\n   Played: Dummy covered with the HQ, which lost to West's king.\n   Better: Dummy plays the ace (HA) or ducks with the H3, keeping the queen.\n   Cost: 2 tricks (double-dummy solver)\n   Why: West, who plays after dummy, held K-9 {a tenace}, so the queen could never win by \"finesse\" \u{2014} na\u{ef}ve.\n2. N, call #2 (open room)\n   Played: 1NT\n   Better: 1\u{2663}\n   Cost: 0\n   Why: Precision opens 1\u{2663} with 16+.\n3. E, trick 2 (closed room)\n   Played: the D8\n   Better: the DK\n   Cost: 1 trick\n   Why: an entry.\nTakeaway: Before covering with an honour, ask who plays after it.\n\nwritten by: online model";

fn leave_cleanly() {
    #[cfg(target_os = "linux")]
    {
        static ONCE: std::sync::Once = std::sync::Once::new();
        extern "C" fn quit(code: i32, _: *mut std::ffi::c_void) {
            use std::io::Write;
            let _ = std::io::stdout().flush();
            let _ = std::io::stderr().flush();
            biq_core::game::exit_clean(code);
        }
        unsafe extern "C" {
            fn on_exit(f: extern "C" fn(i32, *mut std::ffi::c_void), arg: *mut std::ffi::c_void) -> i32;
        }
        ONCE.call_once(|| unsafe {
            on_exit(quit, std::ptr::null_mut());
        });
    }
}

fn facts() -> Facts {
    leave_cleanly();
    let mut open = room(["North (Computer)", "Computer", "Ann \u{e9}l\u{e8}ve", "Computer"], false, 13);
    let closed = room(["Computer", "Computer", "Computer", "Computer"], true, 13);
    let t4 = &open.tricks[3];
    let j = (0..4).find(|j| (t4.leader as usize + j) % 4 == SOUTH as usize).unwrap();
    let south_held: Vec<Card> = {
        let mut h = hands()[SOUTH as usize].clone();
        for t in &open.tricks[..3] {
            for (k, c) in t.cards.iter().enumerate() {
                if (t.leader as usize + k) % 4 == SOUTH as usize {
                    h.retain(|x| x != c);
                }
            }
        }
        h.retain(|x| *x != t4.cards[j]);
        h
    };
    open.lost = Some(vec![Lost { trick: 4, seat: SOUTH, card: t4.cards[j], lost: 2, step: 3 * 4 + j as i64, best: south_held.iter().take(2).copied().collect() }]);
    let t2 = &open.tricks[1];
    open.signals = vec![Signal { seat: t2.leader, trick: 2, card: t2.cards[0], meaning: "attitude: encouraging".into(), honest: Some(false), expected: Some(t2.cards[0]) }];
    let mut table = [[Some(0); 5]; 4];
    for (s, row) in table.iter_mut().enumerate() {
        for (k, x) in row.iter_mut().enumerate() {
            *x = Some(if s % 2 == 0 { 9 - k as i32 % 3 } else { 4 + k as i32 % 3 });
        }
    }
    Facts {
        board: 7,
        dealer: WEST,
        vul: Vulnerability::Both,
        hands: hands(),
        when: [2026, 12, 11, 21, 30],
        event: "Serious Games Week Bridge".into(),
        scoring: "IMP".into(),
        human: SOUTH,
        human_name: "Ann".into(),
        conventions: biq_core::sgw::default_conventions("Precision", "Precision"),
        open,
        closed: Some(closed),
        dd: Some(Dd { table, par_score: "NS 600".into(), par_contracts: "NS:NS 3NT".into() }),
        ai: vec![AiText { kind: annotate::LABEL_COMPARISON.into(), writer: "online model".into(), text: AI.into(), made_for: String::new() }],
        table_notes: vec![],
        variations: vec![],
    }
}

fn scratch(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("biq_annotate_{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

#[test]
fn the_ai_text_is_read_back() {
    let p = annotate::parse_ai(AI);
    assert_eq!(p.verdict, "closed room better");
    assert_eq!(p.points.len(), 3);
    assert_eq!(p.points[0].who, Some(SOUTH));
    assert_eq!(p.points[0].when, annotate::When::Trick(4));
    assert!(!p.points[0].closed && p.points[2].closed);
    assert_eq!(p.points[1].when, annotate::When::Call(2));
    assert!(p.points[0].cost.starts_with("2 tricks"));
    assert!(p.takeaway.starts_with("Before covering"));
    assert_eq!(p.writer, "online model");
}

#[test]
fn the_pbn_is_strict_pbn_and_reads_back() {
    let f = facts();
    let text = annotate::pbn(&f);
    if let Ok(d) = std::env::var("ANNOT_KEEP") {
        let base = std::path::Path::new(&d).join("bridge_test_board7_annotated");
        let saved = annotate::write_all(&f, &base, &annotate_pdf::report(&f).to_bytes()).unwrap();
        println!("kept {:?}", saved.all());
    }
    let games = match pbn_check::check(&text) {
        Ok(g) => g,
        Err(e) => panic!("{}\n\n{text}", e.join("\n")),
    };
    assert_eq!(games.len(), 2);
    let (o, c) = (&games[0], &games[1]);
    assert_eq!(o.tag("Room"), Some("Open"));
    assert_eq!(c.tag("Room"), Some("Closed"));
    assert_eq!(o.tag("South"), Some("Ann eleve"), "names in ASCII");
    assert_eq!(o.tag("Deal"), Some(DEAL));
    assert_eq!(o.tag("Contract"), Some("3NT"));
    assert_eq!(o.tag("Result"), Some(f.open.declarer_tricks.to_string().as_str()));
    assert_eq!(o.tag("OptimumScore"), Some("NS 600"));
    assert_eq!(o.tag("DoubleDummyTricks").map(str::len), Some(20));
    assert!(o.tag("Annotator").unwrap().contains("online model"));
    let imps = f.ns_imps().unwrap();
    assert_eq!(o.tag("ScoreIMP").unwrap(), if imps >= 0 { format!("NS {imps}") } else { format!("EW {}", -imps) });
    assert_eq!(o.calls.len(), 11);
    assert!(o.calls[3].ends_with('!'), "the alert");
    assert_eq!(o.play.len(), 13);
    let all = o.comments.join("\n");
    for want in ["Verdict: closed room better", "Played: Dummy covered", "Better: Dummy plays the ace", "Cost: 2 tricks", "Takeaway: Before covering", "Double dummy:", "Signal:", "Swing:", "written by: online model", "deal code", "LIN: qx|o7|"] {
        assert!(all.contains(want), "{want:?} in the comments:\n{all}");
    }
    let i_t4 = text.find("AI comparison 1: Played").unwrap();
    let i_play = text.find("[Play ").unwrap();
    assert!(i_t4 > i_play);
    let i_c2 = text.find("AI comparison 2: Played: 1NT").unwrap();
    assert!(i_c2 > text.find("[Auction ").unwrap() && i_c2 < i_play);
    let i_closed = text.find("[Room \"Closed\"]").unwrap();
    assert!(text.find("AI comparison 3:").unwrap() > text[..i_closed].rfind("[Event").unwrap());
    assert!(text.contains("(a tenace)"), "braces in a comment become parentheses");
    assert!(text.contains("[Note \"1:Stayman: asks for a four-card major (artificial), \\\"forcing\\\" \\\\H/\\\\S\"]") || text.contains("[Note \"1:Stayman: asks for a four-card major {artificial}, \\\"forcing\\\" \\\\H/\\\\S\"]"), "{text}");
    assert!(text.is_ascii());
    let back = biq_core::sgw::parse_pbn(&text).unwrap();
    assert_eq!(back.boards.len(), 2);
    for (b, r) in back.boards.iter().zip([&f.open, f.closed.as_ref().unwrap()]) {
        let mut h = f.hands.clone();
        for x in h.iter_mut() {
            x.sort_by_key(|c| (c.suit, c.rank));
        }
        assert_eq!(b.hands, h);
        assert_eq!(b.dealer, WEST);
        assert_eq!(b.vul, Vulnerability::Both);
        assert_eq!(b.auction.iter().map(|x| (x.level, x.suit, x.is_pass, x.alert)).collect::<Vec<_>>(), r.auction.iter().map(|x| (x.level, x.suit, x.is_pass, x.alert)).collect::<Vec<_>>());
        assert_eq!(b.tricks, r.tricks);
        assert_eq!(b.contract, r.contract);
        assert_eq!(b.declarer_tricks, Some(r.declarer_tricks));
        assert_eq!(b.ns_score, Some(r.ns_score));
    }
    assert!(back.boards[0].auction[3].explanation.starts_with("Stayman"));
    let p = scratch("b.pbn");
    std::fs::write(&p, &text).unwrap();
    let deals = dealfile::read_file(&p).unwrap();
    assert_eq!(deals.len(), 2);
    assert_eq!(deals[0].board.hands[NORTH as usize].as_ref().unwrap().cards.len(), 13);
    let _ = std::fs::remove_file(&p);
}

#[test]
fn the_games_own_log_and_the_bdl_read_back() {
    let f = facts();
    let sgw_text = biq_core::sgw::write_sgw(&annotate::sgw_file(&f, false));
    let back = biq_core::sgw::parse_sgw(&sgw_text).unwrap();
    assert_eq!(back.boards.len(), 2);
    assert_eq!(back.boards[0].auction.len(), 11);
    assert_eq!(back.boards[0].tricks, f.open.tricks);
    assert_eq!(back.boards[1].tricks, f.closed.as_ref().unwrap().tricks);
    assert_eq!(back.boards[0].deal_code, f.deal_code());
    let labels: Vec<&str> = back.boards[0].sections.iter().map(|s| s.label.as_str()).collect();
    for want in ["Verdict", "AI comparison", "Notes on the play", "Hand string"] {
        assert!(labels.contains(&want), "{want} in {labels:?}");
    }
    let notes = &back.boards[0].sections.iter().find(|s| s.label == "Notes on the play").unwrap().paragraphs;
    assert!(notes.iter().any(|p| p.starts_with("Trick 4, South") && p.contains("Double dummy:")), "{notes:?}");
    assert!(sgw_text.contains("Hands (high-card points after each seat)"));
    let bdl_text = biq_core::sgw::write_bdl(&annotate::sgw_file(&f, true));
    let back = biq_core::sgw::parse_bdl(&bdl_text).unwrap();
    assert_eq!(back.boards.len(), 2);
    assert_eq!(back.boards[0].tricks, f.open.tricks);
    assert_eq!(back.boards[0].contract, f.open.contract);
    assert!(bdl_text.contains("Auction: West North East South: Pass 1NT Pass 2"), "{bdl_text}");
    for (name, text) in [("b.sgw", &sgw_text), ("b.bdl", &bdl_text)] {
        let p = scratch(name);
        std::fs::write(&p, text).unwrap();
        let deals = dealfile::read_file(&p).unwrap();
        assert_eq!(deals.len(), 2, "{name}");
        let mut want = f.hands[EAST as usize].clone();
        want.sort_by_key(|c| (c.suit, c.rank));
        let mut got = deals[0].board.hands[EAST as usize].as_ref().unwrap().cards.clone();
        got.sort_by_key(|c| (c.suit, c.rank));
        assert_eq!(got, want, "{name}");
        let _ = std::fs::remove_file(&p);
    }
}

#[test]
fn the_hand_strings_decode_to_the_board() {
    let f = facts();
    let code = f.deal_code();
    let deal = biq_core::pavlicek::number_to_deal(biq_core::pavlicek::parse_deal_number(&code).unwrap()).unwrap();
    for s in 0..4 {
        let (mut a, mut b) = (deal[s].clone(), f.hands[s].clone());
        a.sort_by_key(|c| (c.suit, c.rank));
        b.sort_by_key(|c| (c.suit, c.rank));
        assert_eq!(a, b);
    }
    for closed in [false, true] {
        let line = annotate::lin(&f, closed);
        assert!(!line.contains('\n'));
        let d = &u13_lin::parse_lin_text(&line, true)[0];
        let room = if closed { f.closed.as_ref().unwrap() } else { &f.open };
        assert_eq!(d.dealer, WEST);
        assert_eq!(d.vul, Vulnerability::Both);
        assert_eq!(d.closed, closed);
        for s in 0..4 {
            let mut a = d.hands[s].clone().unwrap();
            let mut b = f.hands[s].clone();
            a.sort_by_key(|c| (c.suit, c.rank));
            b.sort_by_key(|c| (c.suit, c.rank));
            assert_eq!(a, b, "seat {s}");
        }
        assert_eq!(d.auction.iter().map(|x| (x.level, x.suit, x.is_pass)).collect::<Vec<_>>(), room.auction.iter().map(|x| (x.level, x.suit, x.is_pass)).collect::<Vec<_>>());
        assert_eq!(d.tricks, room.tricks);
        assert_eq!(d.contract, room.contract);
        assert_eq!(d.declarer_tricks, room.declarer_tricks);
    }
}

#[test]
fn without_a_model_the_files_carry_the_facts_only() {
    let mut f = facts();
    f.ai.clear();
    let text = annotate::pbn(&f);
    pbn_check::check(&text).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(!text.contains("written by"), "{}", text.lines().filter(|l| l.contains("written by")).collect::<Vec<_>>().join("\n"));
    assert!(text.contains("No language-model text"));
    assert!(text.contains("Double dummy:") && text.contains("Swing:"));
    let sgw = biq_core::sgw::write_sgw(&annotate::sgw_file(&f, false));
    assert!(!sgw.contains("AI comparison"));
}

#[test]
fn a_claimed_board_a_passed_out_board_and_no_closed_room() {
    let mut f = facts();
    f.open = room(["Computer", "Computer", "You", "Computer"], false, 9);
    f.closed = None;
    f.ai.clear();
    let text = annotate::pbn(&f);
    let g = pbn_check::check(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].play.len(), 9);
    assert!(g[0].tag("Room").is_none() && g[0].tag("ScoreIMP").is_none());
    let line = annotate::lin(&f, false);
    assert!(line.ends_with(&format!("mc|{}|", f.open.declarer_tricks)));
    f.open.auction = vec![pass(), pass(), pass(), pass()];
    f.open.contract = None;
    f.open.tricks.clear();
    f.open.declarer_tricks = 0;
    f.open.ns_score = 0;
    let text = annotate::pbn(&f);
    let g = pbn_check::check(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    assert_eq!(g[0].tag("Contract"), Some("Pass"));
    assert!(annotate_pdf::report(&f).to_bytes().starts_with(b"%PDF"));
}

#[test]
fn the_checker_finds_what_is_wrong() {
    let f = facts();
    let good = annotate::pbn(&f);
    assert!(pbn_check::check(&good).is_ok());
    let bad = |from: &str, to: &str| {
        assert!(good.contains(from), "{from}");
        pbn_check::check(&good.replacen(from, to, 1)).err().unwrap_or_else(|| panic!("{from} -> {to} not found")).join("\n")
    };
    assert!(bad("[Site \"?\"]", "[Site \"a\\b\"]").contains("escapes nothing"));
    assert!(bad("(a tenace)", "{a tenace}").contains("brace"));
    assert!(bad("[Contract \"3NT\"]", "[Contract \"4NT\"]").contains("Contract"));
    assert!(bad("[Annotator", "[Zebra \"x\"]\n[Annotator").contains("sorted"));
    assert!(bad("[Play \"E\"]", "[Play \"W\"]").contains("left-hand opponent"));
    assert!(bad("% EXPORT", "%").contains("EXPORT"));
    assert!(bad("[Deal \"N:AK7", "[Deal \"N:KA7").contains("high to low"));
    let mut swapped = good.clone();
    let i = swapped.find("[Play \"E\"]\n").unwrap() + "[Play \"E\"]\n".len();
    let line_end = swapped[i..].find('\n').unwrap() + i;
    let first: Vec<String> = swapped[i..line_end].split(' ').map(String::from).collect();
    if first.len() == 4 && !first.iter().any(|x| x.starts_with('{')) {
        let s = format!("{} {} {} {}", first[1], first[0], first[2], first[3]);
        swapped.replace_range(i..line_end, &s);
        assert!(pbn_check::check(&swapped).is_err(), "cards in the wrong columns");
    }
    let long = good.replacen("% EXPORT\n", &format!("% EXPORT\n% {}\n", "x".repeat(260)), 1);
    assert!(pbn_check::check(&long).unwrap_err().join("\n").contains("at most 255"));
}

#[test]
fn the_pdf_has_the_parts() {
    let f = facts();
    let bytes = annotate_pdf::report(&f).to_bytes();
    let s = iq_report::check::check(&bytes).expect("a valid PDF");
    let all: String = (0..s.pages).map(|p| s.page_text(p)).collect();
    for want in ["The deal (high-card points", "The other room", "The lesson", "The record", "The play in this room", "The play in the other room", "Takeaway: Before covering", "Verdict: closed room better", "Other room", "Deal code", "LIN", "no language model"] {
        assert!(all.contains(want), "{want:?} in the PDF");
    }
    assert!(annotate_pdf::report(&f).diagrams() >= 1, "the deal");
}

#[test]
fn the_bdl_holds_both_rooms_and_the_variations() {
    use biq_ui::variations::{self, Variation};
    let mut f = facts();
    f.table_notes = vec!["Bob left the table during trick 3 and came back at trick 5.".into()];
    f.human_name = "Ann".into();
    let c3 = f.open.contract.unwrap();
    let t4 = &f.open.tricks[3];
    let p1 = Variation {
        room: 0,
        from_call: None,
        calls: vec![],
        from_card: 13,
        cards: (1..4).map(|j| (((t4.leader as usize + j) % 4) as Seat, t4.cards[j])).collect(),
        contract: Some(c3),
        tricks: Some(8),
        dd: true,
        ns_score: Some(-100),
    };
    let p2 = Variation { room: 1, from_call: Some(3), calls: vec![pass(), pass(), pass()], from_card: 0, cards: vec![], contract: None, tricks: None, dd: true, ns_score: None };
    let mut x = biq_core::game::double();
    x.alert = true;
    let c4 = Contract { level: 4, suit: SPADES, doubled: false, redoubled: false, declarer: SOUTH };
    let p3 = Variation {
        room: 0,
        from_call: Some(1),
        calls: vec![level_bid(1, SPADES), x, level_bid(4, SPADES), pass(), pass(), pass()],
        from_card: 0,
        cards: f.open.tricks[0].cards.iter().enumerate().map(|(j, c)| (((f.open.tricks[0].leader as usize + j) % 4) as Seat, *c)).collect(),
        contract: Some(c4),
        tricks: Some(10),
        dd: false,
        ns_score: Some(620),
    };
    f.variations = vec![p1, p2, p3];
    let dir = scratch("vars");
    let _ = std::fs::remove_dir_all(&dir);
    let base = dir.join("board7_compare");
    let paths = variations::save(&f, &base, None).expect("saved");
    for p in &paths {
        assert!(p.exists(), "{}", p.display());
    }
    let bdl = std::fs::read_to_string(&paths[0]).unwrap();
    assert!(bdl.starts_with("DOCTYPE: BDL"), "the old format: {}", &bdl[..80]);
    let g = variations::facts_from_bdl(&bdl).expect("read back");
    assert_eq!(g.variations, f.variations);
    for (a, b) in [(&g.open, &f.open), (g.closed.as_ref().unwrap(), f.closed.as_ref().unwrap())] {
        assert_eq!(a.tricks, b.tricks);
        assert_eq!(a.contract, b.contract);
        assert_eq!(a.declarer_tricks, b.declarer_tricks);
        assert_eq!(a.ns_score, b.ns_score);
        assert_eq!(a.players, b.players);
        assert_eq!((a.ns_system.as_str(), a.ew_system.as_str()), (b.ns_system.as_str(), b.ew_system.as_str()));
        assert_eq!(a.auction.len(), b.auction.len());
        for (x, y) in a.auction.iter().zip(&b.auction) {
            assert_eq!(variations::call_code(x), variations::call_code(y));
            assert_eq!(x.alert, y.alert);
            assert_eq!(biq_core::sgw::symbols_to_letters(&x.explanation), biq_core::sgw::symbols_to_letters(y.explanation.trim()));
        }
        assert_eq!(a.signals.len(), b.signals.len());
        for (x, y) in a.signals.iter().zip(&b.signals) {
            assert_eq!((x.seat, x.trick, x.card, x.honest, x.expected), (y.seat, y.trick, y.card, y.honest, y.expected));
        }
    }
    assert_eq!(g.hands.iter().map(|h| h.len()).sum::<usize>(), 52);
    assert_eq!((g.board, g.dealer, g.vul, g.human, g.human_name.as_str()), (f.board, f.dealer, f.vul, f.human, "Ann"));
    assert_eq!(g.when, f.when);
    assert_eq!(g.table_notes, f.table_notes);
    let norm = |t: &str| t.lines().map(|l| biq_core::sgw::symbols_to_letters(&l.split_whitespace().collect::<Vec<_>>().join(" "))).filter(|l| !l.is_empty()).collect::<Vec<_>>();
    assert_eq!(g.ai.len(), f.ai.len());
    for (a, b) in g.ai.iter().zip(&f.ai) {
        assert_eq!((a.kind.as_str(), a.writer.as_str()), (b.kind.as_str(), b.writer.as_str()));
        assert_eq!(norm(&a.text), norm(&b.text));
    }
    let mut g2 = g.clone();
    g2.dd = f.dd.clone();
    g2.open.lost = f.open.lost.clone();
    if let (Some(a), Some(b)) = (g2.closed.as_mut(), f.closed.as_ref()) {
        a.lost = b.lost.clone();
    }
    assert_eq!(biq_core::sgw::write_bdl(&annotate::sgw_file(&g2, true)), bdl, "the .bdl reads back to itself");
    let pbn = std::fs::read_to_string(&paths[1]).unwrap();
    let games = pbn_check::check(&pbn).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(games.len(), 2);
    for (n, room) in [(1, "open"), (2, "closed"), (3, "open")] {
        assert!(pbn.contains(&format!("{{Variation {n}, {room} room")), "variation {n} in the PBN:\n{pbn}");
    }
    assert!(pbn.contains("Verdict: closed room better") || pbn.contains("closed room better"), "the AI's verdict as a comment");
    assert!(pbn.contains("Takeaway"), "the AI's takeaway as a comment");
    let pdf = std::fs::read(&paths[2]).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    let t = f.variations[0].text(1, f.dealer);
    assert!(t.starts_with("Variation 1, open room: the play from trick 4, card 2") && t.contains("double dummy") && t.contains("N/S -100"), "{t}");
    let t = f.variations[1].text(2, f.dealer);
    assert!(t.contains("other calls from call 4") && t.contains("passed out"), "{t}");
    let _ = std::fs::remove_dir_all(&dir);
}
