// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Game, Phase};
use biq_core::models::*;
use biq_ui::rooms::{self, BoardRun};
use biq_ui::{after, compare, headless, paths, Ctl, MainWindow};
use slint::platform::Key;
use slint::{ComponentHandle, Model};
use std::path::PathBuf;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

fn key(k: Key) -> String {
    String::from(char::from(k))
}

type Err = (i32, Seat, Card, i32, i64, Vec<Card>);
fn review_errors(run: &BoardRun) -> Vec<Err> {
    let trump = run.contract.map(|c| c.suit);
    let st = after::compute_steps(&run.hands, &run.tricks, trump);
    st.lost
        .iter()
        .map(|d| {
            let opts = st.steps[d.step as usize].as_ref().map(|x| x.1.clone()).unwrap_or_default();
            let top = opts.iter().map(|x| x.1).max().unwrap_or(0);
            let mut best: Vec<Card> = opts.iter().filter(|x| x.1 == top).map(|x| x.0).collect();
            best.sort_by_key(|c| (c.suit, c.rank));
            (d.trick, d.seat, d.card, d.lost, d.step, best)
        })
        .collect()
}

fn card_text(c: Card) -> String {
    let sym = ["\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}"][c.suit as usize];
    let rk = if c.rank == 4 { "10".to_string() } else { rank_to_char(c.rank).to_string() };
    format!("{sym}{rk}")
}

fn expect_text(e: &Err) -> String {
    let seat = ["North", "East", "South", "West"][e.1 as usize];
    let b: Vec<String> = e.5.iter().map(|c| card_text(*c)).collect();
    let pref = match b.len() {
        1 => b[0].clone(),
        2..=4 => format!("{} or {}", b[..b.len() - 1].join(", "), b[b.len() - 1]),
        n => format!("{}, {} or {} more", b[..2].join(", "), b[2], n - 3),
    };
    format!("Trick {}, {}: {} (cost {} trick{}) - double dummy preferred {pref}", e.0, seat, card_text(e.2), e.3, if e.3 == 1 { "" } else { "s" })
}

fn list_of(room: &biq_ui::CmpRoom) -> Vec<(String, bool)> {
    room.errors.iter().map(|e| (e.text.to_string(), e.sel)).collect()
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 860u32);
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| biq_ui::testenv::real_home().join("sgw/out/fri_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_fri_cmp_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let ctl = Ctl::new(&win, paths::find_env(), 3);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    let env = ctl.shared.lock().unwrap().env.clone().expect("env");
    let st = ctl.shared.lock().unwrap().settings.clone();
    st.apply_process();

    let max_boards: i64 = std::env::var("BIQ_FRI_BOARDS").ok().and_then(|v| v.parse().ok()).unwrap_or(10);
    let mut pair: Option<(i64, BoardRun, BoardRun, Seat)> = None;
    let mut clean: Option<BoardRun> = None;
    for n in 1..=max_boards {
        let mut a = Game::new_board(&env, n).expect("board");
        a.play_all_computer(&env, &st).expect("open room");
        if a.phase != Phase::Done {
            continue;
        }
        let open = rooms::run_of_game(&a, "open", &st);
        let mut b = Game::new_board(&env, n).expect("board");
        let _own = rooms::own_stream(&b.board);
        b.play_all_computer(&env, &st).expect("closed room");
        let closed = rooms::run_of_game(&b, "closed", &st);
        let (eo, ec) = (review_errors(&open).len(), review_errors(&closed).len());
        println!("board {n}: open room {eo} errors, closed room {ec}");
        if clean.is_none() && open.contract.is_some() && eo == 0 {
            clean = Some(open.clone());
        }
        if clean.is_none() && closed.contract.is_some() && ec == 0 {
            clean = Some(closed.clone());
        }
        if pair.is_none() && eo >= 1 && ec >= 1 && open.tricks.len() == 13 && closed.tricks.len() == 13 {
            pair = Some((n, open, closed, a.board.dealer));
        }
        if pair.is_some() && clean.is_some() {
            break;
        }
    }
    let Some((n, open, closed, dealer)) = pair else {
        check(false, "found a board whose two rooms both have a double-dummy error", &mut fails);
        finish(fails);
        return;
    };
    println!("using board {n}");

    {
        let mut s = ctl.shared.lock().unwrap();
        s.rooms.cmp = Some((open.clone(), Some(closed.clone()), dealer));
        s.rooms.compare = Some(0);
        s.rooms.compare_closed = None;
    }
    ctl.show();
    let (eo, ec) = (review_errors(&open), review_errors(&closed));
    let (lo, lc) = (list_of(&win.get_cmp_left()), list_of(&win.get_cmp_right()));
    check(lo.iter().map(|x| x.0.clone()).collect::<Vec<_>>() == eo.iter().map(expect_text).collect::<Vec<_>>(), &format!("open room list = the DD review's {} errors: {:?}", eo.len(), lo.first()), &mut fails);
    check(lc.iter().map(|x| x.0.clone()).collect::<Vec<_>>() == ec.iter().map(expect_text).collect::<Vec<_>>(), &format!("closed room list = the DD review's {} errors: {:?}", ec.len(), lc.first()), &mut fails);
    let marked_at_start = |l: &[(String, bool)], e: &[Err]| l.iter().zip(e).all(|(x, d)| x.1 == (d.4 == 0));
    check(marked_at_start(&lo, &eo) && marked_at_start(&lc, &ec), "at the start no entry is marked (but an opening lead that is one)", &mut fails);
    check(lo.iter().chain(lc.iter()).all(|x| x.0.starts_with("Trick ") && x.0.contains(": ") && x.0.contains("(cost ") && x.0.contains(") - double dummy preferred ") && x.0.chars().count() <= 90), &format!("entries read \"Trick N, Seat: card (cost k trick(s)) - double dummy preferred ...\": {:?}", lo.first()), &mut fails);
    shot("B12_compare_lists.png");

    let ci = ec.len() - 1;
    win.invoke_cmp_pick(1, ci as i32);
    let want_c = ec[ci].4 as usize;
    let (l, r) = (win.get_cmp_left(), win.get_cmp_right());
    let total = |run: &BoardRun| run.tricks.iter().map(|t| t.cards.len()).sum::<usize>();
    check(win.get_cmp_pos().contains("open 0,") && win.get_cmp_pos().contains(&format!("closed {want_c}")), &format!("clicking closed entry {ci} puts the closed room at card {want_c} (just before the card): {}", win.get_cmp_pos()), &mut fails);
    check(l.trick.iter().all(|c| c.text.is_empty()), "the open room did not move (nothing on its table)", &mut fails);
    let seat_c = ec[ci].1 as usize;
    let ctext = card_text(ec[ci].2);
    let on_table = r.trick.row_data(seat_c).map(|c| c.text.to_string()).unwrap_or_default();
    check(on_table.is_empty(), &format!("the error card is not yet on the closed room's table at {} ({on_table:?})", ["N", "E", "S", "W"][seat_c]), &mut fails);
    let dd = r.dd.to_string();
    println!("     closed dd line: {dd}");
    let seat_ch = ["N", "E", "S", "W"][seat_c];
    check(dd.starts_with(&format!("Double dummy, {seat_ch} to play")) && ec[ci].5.iter().all(|b| dd.contains(&format!("{} ", card_text(*b))) && dd.split("  ").any(|x| x.starts_with(&card_text(*b)) && x.ends_with('*'))) && dd.split("  ").any(|x| x.starts_with(&format!("{ctext} ")) && !x.ends_with('*')), &format!("the double-dummy line is {seat_ch}'s choices, the preferred cards starred, {ctext} not"), &mut fails);
    check(r.hl == -1 && l.hl == -1, "nothing boxed yet (the card is not on the table)", &mut fails);
    check(list_of(&r)[ci].1 && list_of(&r).iter().filter(|x| x.1).count() == 1 && marked_at_start(&list_of(&l), &eo), "its entry is marked, no other (the open room as at the start)", &mut fails);
    check(ctl.shared.lock().unwrap().rooms.compare == Some(0) && ctl.shared.lock().unwrap().rooms.compare_closed == Some(want_c), "state: open step 0, closed step set apart", &mut fails);
    let pc = compare::panel(&closed, "x", dealer, want_c);
    check((0..4).all(|sd| (0..4).all(|su| r.hands.row_data(sd * 4 + su).map(|x| x.text.to_string()) == Some(pc.hands[sd][su].clone()))), "the closed room's hands are those just before that card", &mut fails);
    shot("B12_compare_closed_click.png");

    let oi = 0;
    win.invoke_cmp_pick(0, oi as i32);
    let want_o = eo[oi].4 as usize;
    let (l, _r) = (win.get_cmp_left(), win.get_cmp_right());
    let pos_ok = if want_o == want_c { win.get_cmp_pos().starts_with(&format!("Card {want_o}/")) } else { win.get_cmp_pos().contains(&format!("open {want_o},")) && win.get_cmp_pos().contains(&format!("closed {want_c}")) };
    check(pos_ok, &format!("clicking open entry {oi}: {}", win.get_cmp_pos()), &mut fails);
    check(list_of(&l)[oi].1 && list_of(&win.get_cmp_right())[ci].1, "both entries marked", &mut fails);
    check(l.dd.to_string().starts_with(&format!("Double dummy, {} to play", ["N", "E", "S", "W"][eo[oi].1 as usize])), &format!("the open room's double-dummy line is the erring seat's choices: {}", l.dd), &mut fails);
    shot("B12_compare_both_click.png");

    headless::press(&win, &key(Key::RightArrow));
    let (po, pc2) = (compare::panel(&open, "x", dealer, want_o + 1), compare::panel(&closed, "x", dealer, (want_c + 1).min(total(&closed))));
    let (l, r) = (win.get_cmp_left(), win.get_cmp_right());
    let same = |room: &biq_ui::CmpRoom, p: &compare::Panel| (0..4).all(|sd| (0..4).all(|su| room.hands.row_data(sd * 4 + su).map(|x| x.text.to_string()) == Some(p.hands[sd][su].clone())));
    check(same(&l, &po) && same(&r, &pc2), "Right key: each room goes one card on from its own place", &mut fails);
    check(l.hl == eo[oi].1 as i32 && r.hl == seat_c as i32 && l.trick.row_data(eo[oi].1 as usize).map(|c| c.text.to_string()) == Some(card_text(eo[oi].2)), "one card on: the error cards are on the tables, boxed, each in its own room", &mut fails);
    headless::press(&win, &key(Key::Home));
    check(win.get_cmp_pos().starts_with("Card 0/") && ctl.shared.lock().unwrap().rooms.compare_closed.is_none(), "Home brings both rooms to the start together", &mut fails);
    win.invoke_cmp_pick(1, ci as i32);
    win.invoke_cmp_pick(0, oi as i32);
    if want_o == want_c {
        check(win.get_cmp_pos().starts_with("Card ") && win.get_cmp_pos().contains('/'), "same card in both rooms: one place shown", &mut fails);
    }

    win.invoke_cmp_pick(1, ci as i32);
    {
        let s = ctl.shared.lock().unwrap();
        check(s.rooms.compare_closed.is_some() || want_c == want_o, "closed room set apart before Play on", &mut fails);
    }
    ctl.wi_open(1);
    {
        let s = ctl.shared.lock().unwrap();
        let wi = s.wi.as_ref();
        let at = wi.and_then(|w| w.args.as_ref()).map(|a| a.step);
        println!("Play on (closed) starts at step {at:?}; the closed room is at {want_c}");
        check(at.map(|a| a >= want_c).unwrap_or(false), "Play on: closed starts at or after the closed room's own step", &mut fails);
    }
    ctl.wi_close();

    if let Some(cl) = clean {
        {
            let mut s = ctl.shared.lock().unwrap();
            s.rooms.cmp = Some((cl.clone(), Some(closed.clone()), dealer));
            s.rooms.compare = Some(0);
            s.rooms.compare_closed = None;
        }
        ctl.show();
        let l = win.get_cmp_left();
        check(l.errors.row_count() == 0 && l.err_note.as_str() == "No double-dummy errors.", "a room with no error: no list, \"No double-dummy errors.\"", &mut fails);
        shot("B12_compare_no_errors.png");
    } else {
        println!("note: no error-free room among the boards tried; the empty case is checked on a passed-out run only");
    }
    {
        let mut po = open.clone();
        po.contract = None;
        let p = compare::panel(&po, "x", dealer, 0);
        check(p.errors.is_empty() && p.err_note.contains("Passed out"), "a passed-out room: no list, says so", &mut fails);
    }
    finish(fails);
}

fn finish(fails: Vec<String>) {
    if fails.is_empty() {
        println!("fri_compare: all ok");
    } else {
        println!("fri_compare: {} FAIL", fails.len());
    }
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
