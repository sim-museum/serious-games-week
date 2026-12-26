// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Actor, Phase};
use biq_core::models::*;
use biq_ui::forms::{self, Act, Form};
use biq_ui::u14::Page;
use biq_ui::u14_one::{self, known};
use biq_ui::{headless, paths, Ctl, MainWindow};
use slint::{ComponentHandle, Timer, TimerMode};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn wait_until(limit: Duration, done: impl Fn() -> bool + 'static) -> bool {
    let timer = Timer::default();
    let t0 = Instant::now();
    let ok = Rc::new(std::cell::Cell::new(false));
    let ok2 = ok.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(20), move || {
        if done() {
            ok2.set(true);
            let _ = slint::quit_event_loop();
        } else if t0.elapsed() > limit {
            let _ = slint::quit_event_loop();
        }
    });
    slint::run_event_loop().expect("event loop");
    drop(timer);
    ok.get()
}

fn find(ctl: &Ctl, act: Act) -> Option<i32> {
    let s = ctl.shared.lock().unwrap();
    let f = s.fm.active.as_ref()?;
    forms::layout(f, &s).rows.iter().position(|r| r.1 == act).map(|p| p as i32)
}

fn click(win: &MainWindow, ctl: &Ctl, act: Act) {
    let i = find(ctl, act).unwrap_or_else(|| panic!("no row for {act:?}"));
    win.invoke_fm_toggled(i);
}

fn type_in(win: &MainWindow, ctl: &Ctl, act: Act, text: &str) {
    let i = find(ctl, act).unwrap_or_else(|| panic!("no row for {act:?}"));
    win.invoke_fm_edited(i * 10, text.into());
}

#[derive(Debug)]
enum What {
    Hand(bool),
    Call,
    Card,
    Other,
    NoForm,
}

fn what(ctl: &Ctl) -> What {
    match ctl.shared.lock().unwrap().fm.active.as_ref() {
        Some(Form::U14(Page::Hand(h))) => What::Hand(h.dummy),
        Some(Form::U14(Page::Call(_))) => What::Call,
        Some(Form::U14(Page::Card(_))) => What::Card,
        Some(_) => What::Other,
        None => What::NoForm,
    }
}

fn phase_of(ctl: &Ctl) -> Option<Phase> {
    ctl.shared.lock().unwrap().game.as_ref().map(|g| g.phase)
}

fn hand_fields(cards: &[Card]) -> [String; 4] {
    let mut f: [String; 4] = Default::default();
    for su in 0..4u8 {
        let mut rs: Vec<u8> = cards.iter().filter(|c| c.suit == su).map(|c| c.rank).collect();
        rs.sort();
        f[su as usize] = if rs.is_empty() { "-".into() } else { rs.iter().map(|r| rank_to_char(*r)).collect() };
    }
    f
}

fn type_hand(win: &MainWindow, ctl: &Ctl, cards: &[Card]) {
    let f = hand_fields(cards);
    for i in 0..4 {
        type_in(win, ctl, Act::U14(1, i), &f[i]);
    }
    win.invoke_fm_btn(2);
}

fn play_board(win: &MainWindow, ctl: &Ctl, bidder: Seat, autoplay: bool, fails: &mut Vec<String>, shot: &dyn Fn(&str), tag: &str) {
    let mut shot_call = false;
    let mut shot_card = false;
    let mut shot_dummy = false;
    let mut dummy_typed = false;
    let mut revealed_seen = false;
    for step in 0..600 {
        let ph = phase_of(ctl);
        if ph == Some(Phase::Done) {
            break;
        }
        match what(ctl) {
            What::Call => {
                if !shot_call {
                    shot(&format!("rust_one_{tag}_call.png"));
                    shot_call = true;
                }
                let (seat, bid_made) = {
                    let s = ctl.shared.lock().unwrap();
                    let g = s.game.as_ref().unwrap();
                    (g.to_act, g.board.auction.iter().any(|b| !b.is_pass))
                };
                if seat == bidder && !bid_made {
                    click(win, ctl, Act::U14(3, 1));
                    click(win, ctl, Act::U14(4, 2));
                } else {
                    click(win, ctl, Act::U14(2, 1));
                }
                win.invoke_fm_btn(2);
            }
            What::Card => {
                if !shot_card {
                    shot(&format!("rust_one_{tag}_card.png"));
                    shot_card = true;
                }
                let r = {
                    let s = ctl.shared.lock().unwrap();
                    let f = s.fm.active.as_ref().unwrap();
                    forms::layout(f, &s).rows.iter().find_map(|r| match r.1 {
                        Act::U14(6, r) => Some(r),
                        _ => None,
                    })
                };
                match r {
                    Some(r) => {
                        click(win, ctl, Act::U14(6, r));
                        win.invoke_fm_btn(2);
                    }
                    None => {
                        check(false, "a card page always lists a card", fails);
                        return;
                    }
                }
            }
            What::Hand(true) => {
                if !shot_dummy {
                    shot(&format!("rust_one_{tag}_dummy_page.png"));
                    shot_dummy = true;
                }
                let cards: Vec<Card> = {
                    let s = ctl.shared.lock().unwrap();
                    let g = s.game.as_ref().unwrap();
                    let mut taken = [false; 52];
                    for (_, c) in u14_one::played_by(g) {
                        taken[c.code52() as usize] = true;
                    }
                    for st in 0..4u8 {
                        if known(g, st) {
                            for c in &g.original[st as usize] {
                                taken[c.code52() as usize] = true;
                            }
                        }
                    }
                    (0..52u8).filter(|c| !taken[*c as usize]).take(13).map(Card::from_code52).collect()
                };
                type_in(win, ctl, Act::U14(1, 0), "AA");
                win.invoke_fm_btn(2);
                check(matches!(what(ctl), What::Hand(true)), "a suit with a card twice is refused", fails);
                type_hand(win, ctl, &cards);
                check(matches!(what(ctl), What::NoForm | What::Card | What::Call), "dummy's hand is accepted", fails);
                dummy_typed = true;
            }
            What::Hand(false) => {
                check(false, "no hand page for the person's own hand in the middle of a board", fails);
                return;
            }
            What::Other => {
                check(false, "no other form during the board", fails);
                return;
            }
            What::NoForm => {
                let (actor, bidding, to_act, dummy_known_now) = {
                    let s = ctl.shared.lock().unwrap();
                    let g = s.game.as_ref().unwrap();
                    (g.actor(), g.phase == Phase::Bidding, g.to_act, g.dummy().map(|d| known(g, d)).unwrap_or(true))
                };
                if dummy_typed && !revealed_seen {
                    revealed_seen = dummy_known_now;
                }
                match actor {
                    Actor::Human(_) if autoplay && !bidding => {
                        let before = ctl.shared.lock().unwrap().game.as_ref().map(|g| u14_one::played_by(g).len()).unwrap_or(0);
                        let c = ctl.clone();
                        let ok = wait_until(Duration::from_secs(120), move || {
                            let s = c.shared.lock().unwrap();
                            s.fm.active.is_some() || s.game.as_ref().map(|g| u14_one::played_by(g).len() != before || g.phase == Phase::Done).unwrap_or(true)
                        });
                        if !ok {
                            check(false, "Autoplay played the person's card", fails);
                            return;
                        }
                    }
                    Actor::Human(_) if bidding => {
                        ctl.human_call(biq_core::game::pass());
                    }
                    Actor::Human(_) => {
                        let code = {
                            let s = ctl.shared.lock().unwrap();
                            s.game.as_ref().unwrap().legal_plays()[0].code52()
                        };
                        ctl.human_card(code);
                    }
                    _ => {
                        let _ = to_act;
                        let c = ctl.clone();
                        let n0 = ctl.shared.lock().unwrap().epoch;
                        wait_until(Duration::from_millis(300), move || c.shared.lock().unwrap().fm.active.is_some() || c.shared.lock().unwrap().epoch != n0);
                        let waiting = ctl.shared.lock().unwrap().waiting_next;
                        if waiting {
                            ctl.next_card();
                        }
                    }
                }
            }
        }
        if step == 599 {
            check(false, "the board ended within 600 steps", fails);
        }
        if step == 40 && !shot_card {
        }
    }
}

fn main() {
    let _home = biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let real_home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/u14_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_u14_one_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    ctl.start();
    {
        let c = ctl.clone();
        wait_until(Duration::from_secs(120), move || c.shared.lock().unwrap().game.as_ref().map(|g| matches!(g.actor(), Actor::Human(_))).unwrap_or(false));
    }

    ctl.run_command(biq_ui::u13::C_MINI);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "MiniBridge Mode", "the mode dialog opens", &mut fails);
    check(find(&ctl, Act::U13(20, 2)).is_some() && find(&ctl, Act::U13(29, 3)).is_some(), "it offers One Player mode and the four seats", &mut fails);
    shot("rust_one_mode.png");
    click(&win, &ctl, Act::U13(20, 2));
    click(&win, &ctl, Act::U13(29, 2));
    win.invoke_fm_btn(2);
    let saved = std::fs::read_to_string(biq_ui::matchctl::settings_file().unwrap()).unwrap_or_default();
    check(saved.contains("mode = \"one_player\"") && saved.contains("one_player_seat = \"S\"") && saved.contains("one_player_use_for_sim = true"), "the choice is saved in bridge.toml", &mut fails);

    ctl.new_deal();
    check(matches!(what(&ctl), What::Hand(false)), "the next deal asks for the person's hand", &mut fails);
    shot("rust_one_hand.png");
    type_in(&win, &ctl, Act::U14(1, 0), "AKQ75");
    type_in(&win, &ctl, Act::U14(1, 1), "KJ4");
    win.invoke_fm_btn(2);
    check(matches!(what(&ctl), What::Hand(false)) && win.get_fm_note().as_str().contains("must be exactly 13"), &format!("an 8-card hand is refused ({})", win.get_fm_note()), &mut fails);
    shot("rust_one_hand_error.png");
    win.invoke_fm_btn(0);
    check(matches!(what(&ctl), What::NoForm) && ctl.shared.lock().unwrap().fm.u14.one.is_none(), "Cancel plays the deal as usual", &mut fails);
    check(ctl.shared.lock().unwrap().game.as_ref().map(|g| (0..4u8).all(|s| g.hand(s).len() == 13)).unwrap_or(false), "with all four hands", &mut fails);

    ctl.new_deal();
    let deal_hands: [Vec<Card>; 4] = ctl.shared.lock().unwrap().game.as_ref().map(|g| g.original.clone()).unwrap();
    let south_hand: Vec<Card> = deal_hands[SOUTH as usize].clone();
    type_hand(&win, &ctl, &south_hand);
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(known(g, SOUTH) && !known(g, NORTH) && !known(g, EAST) && !known(g, WEST), "only South's hand is known", &mut fails);
        check(g.hand(NORTH).is_empty() && g.hand(EAST).is_empty() && g.hand(WEST).is_empty() && g.hand(SOUTH).len() == 13, "the other hands are empty in the game", &mut fails);
        check(g.human == SOUTH && s.human == SOUTH, "the table sits South", &mut fails);
    }
    let rooms_off = !ctl.shared.lock().unwrap().closed_on();
    check(rooms_off, "no closed room is played in this mode", &mut fails);
    play_board(&win, &ctl, NORTH, false, &mut fails, &shot, "a");
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(g.phase == Phase::Done, "board 1 is played to the end", &mut fails);
        check(g.board.tricks.len() == 13 && g.outcome.is_some(), "13 tricks and a score", &mut fails);
        check(g.original.iter().all(|h| h.len() == 13), "every hand is known from the play", &mut fails);
        let mut all: Vec<u8> = g.original.iter().flatten().map(|c| c.code52()).collect();
        all.sort();
        all.dedup();
        check(all.len() == 52, "the four hands are the 52 cards", &mut fails);
        let mut typed = south_hand.clone();
        typed.sort_by_key(|c| (c.suit, c.rank));
        check(g.original[SOUTH as usize] == typed, "South's hand is what was typed", &mut fails);
        check(g.contract.map(|c| c.declarer) == Some(NORTH) || g.contract.is_none(), "North declared", &mut fails);
        check(s.log_text.starts_with("Logged to") || g.contract.is_none(), &format!("the board is logged: {}", s.log_text), &mut fails);
    }
    shot("rust_one_done_a.png");

    ctl.new_deal();
    check(matches!(what(&ctl), What::Hand(false)), "the next deal asks for the hand again", &mut fails);
    let south2: Vec<Card> = ctl.shared.lock().unwrap().game.as_ref().map(|g| g.original[SOUTH as usize].clone()).unwrap();
    type_hand(&win, &ctl, &south2);
    play_board_until_play(&win, &ctl, EAST, &mut fails);
    ctl.toggle_autoplay();
    play_board(&win, &ctl, EAST, true, &mut fails, &shot, "b");
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(g.phase == Phase::Done && g.board.tricks.len() == 13, "board 2 is played to the end", &mut fails);
        check(g.original.iter().all(|h| h.len() == 13), "every hand is known from the play (dummy typed, South known, East entered)", &mut fails);
        let souths: usize = g.board.tricks.iter().filter(|t| t.cards.len() == 4).count();
        check(souths == 13, "13 complete tricks (South's cards were played by the computer or the person)", &mut fails);
        check(g.contract.map(|c| c.declarer) == Some(EAST) || g.contract.is_none(), "East declared", &mut fails);
    }
    shot("rust_one_done_b.png");

    ctl.run_command(biq_ui::u13::C_MINI);
    click(&win, &ctl, Act::U13(21, 3));
    win.invoke_fm_btn(2);
    ctl.new_deal();
    let south3: Vec<Card> = ctl.shared.lock().unwrap().game.as_ref().map(|g| g.original[SOUTH as usize].clone()).unwrap();
    type_hand(&win, &ctl, &south3);
    check(!ctl.one_sim_allowed(), "\"Use player for simulation\" off: Bid Simulation is refused in this mode", &mut fails);
    ctl.run_command(biq_ui::u13::C_MINI);
    click(&win, &ctl, Act::U13(20, 0));
    win.invoke_fm_btn(2);
    ctl.new_deal();
    check(ctl.shared.lock().unwrap().fm.u14.one.is_none() && matches!(what(&ctl), What::NoForm), "Standard Bridge mode: an ordinary deal again", &mut fails);
    check(ctl.shared.lock().unwrap().game.as_ref().map(|g| (0..4u8).all(|s| g.hand(s).len() == 13)).unwrap_or(false), "with four hands", &mut fails);

    if fails.is_empty() {
        println!("all ok");
        biq_core::game::exit_clean(0);
    } else {
        println!("{} FAILED: {:?}", fails.len(), fails);
        biq_core::game::exit_clean(1);
    }
}

fn play_board_until_play(win: &MainWindow, ctl: &Ctl, bidder: Seat, fails: &mut Vec<String>) {
    for _ in 0..60 {
        if phase_of(ctl) != Some(Phase::Bidding) {
            return;
        }
        match what(ctl) {
            What::Call => {
                let (seat, bid_made) = {
                    let s = ctl.shared.lock().unwrap();
                    let g = s.game.as_ref().unwrap();
                    (g.to_act, g.board.auction.iter().any(|b| !b.is_pass))
                };
                if seat == bidder && !bid_made {
                    click(win, ctl, Act::U14(3, 1));
                    click(win, ctl, Act::U14(4, 2));
                } else {
                    click(win, ctl, Act::U14(2, 1));
                }
                win.invoke_fm_btn(2);
            }
            What::NoForm => {
                let human = matches!(ctl.shared.lock().unwrap().game.as_ref().map(|g| g.actor()), Some(Actor::Human(_)));
                if human {
                    ctl.human_call(biq_core::game::pass());
                } else {
                    check(false, "the auction waits for an entry or the person", fails);
                    return;
                }
            }
            _ => {
                check(false, "only call pages during the auction", fails);
                return;
            }
        }
    }
}
