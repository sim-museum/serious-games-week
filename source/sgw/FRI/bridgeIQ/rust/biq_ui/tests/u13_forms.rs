// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_ui::forms::{self, Act};
use biq_ui::u13;
use biq_ui::{headless, paths, view, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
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

fn find(ctl: &Ctl, act: Act) -> i32 {
    let s = ctl.shared.lock().unwrap();
    let f = s.fm.active.as_ref().expect("a form is open");
    forms::layout(f, &s).rows.iter().position(|r| r.1 == act).unwrap_or_else(|| panic!("no row for {act:?}")) as i32
}

fn menu_has(win: &MainWindow, needle: &str) -> bool {
    let menus = win.get_menus();
    (0..menus.row_count()).filter_map(|i| menus.row_data(i)).any(|m| (0..m.items.row_count()).filter_map(|j| m.items.row_data(j)).any(|e| e.text.contains(needle)))
}

fn win_done(s: &biq_ui::State) -> bool {
    s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false)
}

fn main() {
    let home = biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let real_home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/u13_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_u13_forms_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("BIQ_MULTIPLAY_GAP_MS", "50");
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

    for m in ["Computer Multiplay", "Explain last signal", "Possible bids"] {
        check(menu_has(&win, m), &format!("the menus list \"{m}\""), &mut fails);
    }

    {
        let c = ctl.clone();
        wait_until(Duration::from_secs(120), move || c.shared.lock().unwrap().game.as_ref().map(|g| matches!(g.actor(), biq_core::game::Actor::Human(_))).unwrap_or(false));
    }
    let (legal, n_before) = {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        (g.legal_calls().len(), g.board.auction.len())
    };
    ctl.run_command(u13::C_BIDLIST);
    check(win.get_fm_open() && win.get_fm_title().as_str().starts_with("Possible bids for"), "Possible bids opens during the auction", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        if let Some(biq_ui::forms::Form::U13(u13::Page::BidList { rows, .. })) = s.fm.active.as_ref() {
            check(rows.len() == legal, &format!("one row for each legal call ({} of {})", rows.len(), legal), &mut fails);
            check(rows.iter().any(|r| r.name == "Pass") && rows.iter().any(|r| r.name.starts_with("1")), "Pass and the one-level calls are listed", &mut fails);
            check(rows.iter().filter(|r| r.bid.level > 0).any(|r| !r.points.is_empty()), "calls carry their points from the system", &mut fails);
        } else {
            check(false, "the page is the bid list", &mut fails);
        }
    }
    shot("rust_bid_list.png");
    win.invoke_fm_toggled(find(&ctl, Act::U13(4, 0)));
    win.invoke_fm_toggled(find(&ctl, Act::U13(5, 0)));
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(!win.get_fm_open() && g.board.auction.len() > n_before, "Select Bid makes the chosen call (the first row) and closes the list", &mut fails);
    }

    ctl.run_command(u13::C_MULTIPLAY);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "Computer Multiplay", "Computer Multiplay opens", &mut fails);
    shot("rust_multiplay.png");
    win.invoke_fm_edited(find(&ctl, Act::U13(0, 0)) * 10, "0".into());
    win.invoke_fm_btn(2);
    check(win.get_fm_open(), "0 deals is refused (the form stays open)", &mut fails);
    win.invoke_fm_edited(find(&ctl, Act::U13(0, 0)) * 10, "3".into());
    win.invoke_fm_toggled(find(&ctl, Act::U13(1, 0)));
    win.invoke_fm_btn(2);
    check(!win.get_fm_open() && ctl.shared.lock().unwrap().autoplay, "Start closes the form and Autoplay is on", &mut fails);
    let c = ctl.clone();
    let ok = wait_until(Duration::from_secs(1500), move || {
        let s = c.shared.lock().unwrap();
        s.fm.u13.mp.is_none() && win_done(&s)
    });
    check(ok, "three boards were played and the multiplay ended", &mut fails);
    let dir = paths::player_dir().join("Multiplay");
    let files: Vec<PathBuf> = std::fs::read_dir(&dir).map(|r| r.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    check(files.len() == 1, &format!("one result file in {}", dir.display()), &mut fails);
    if let Some(f) = files.first() {
        let t = std::fs::read_to_string(f).unwrap_or_default();
        let lines = t.lines().filter(|l| l.starts_with("Board")).count();
        check(lines == 3, &format!("the file has 3 board lines (has {lines})"), &mut fails);
        check(t.contains("Total N-S"), "and a total", &mut fails);
    }
    check(win.get_overlay_open() && win.get_overlay_text().as_str().contains("3 boards played"), "the summary is shown", &mut fails);
    shot("rust_multiplay_done.png");
    win.set_overlay_open(false);

    let (title, text) = {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        match u13::signal_text(g, false) {
            Ok(t) => t,
            Err(e) => e,
        }
    };
    let passed_out = ctl.shared.lock().unwrap().game.as_ref().map(|g| g.contract.is_none()).unwrap_or(true);
    check(passed_out || (title.starts_with("Signal") && text.contains("Trick ")), &format!("the last signal is explained: {}", text.replace('\n', " | ")), &mut fails);
    ctl.run_command(u13::C_SIGNAL);
    check(win.get_overlay_open(), "Explain last signal opens a message", &mut fails);
    shot("rust_signal.png");
    win.set_overlay_open(false);

    ctl.run_command(u13::C_MULTIPLAY);
    win.invoke_fm_edited(find(&ctl, Act::U13(0, 0)) * 10, "2".into());
    win.invoke_fm_toggled(find(&ctl, Act::U13(2, 0)));
    win.invoke_fm_toggled(find(&ctl, Act::U13(3, 0)));
    win.invoke_fm_btn(2);
    let c = ctl.clone();
    let ok = wait_until(Duration::from_secs(1500), move || c.shared.lock().unwrap().fm.u13.mp.as_ref().map(|m| m.done >= 1).unwrap_or(false));
    check(ok, "board 1 of 2 is played", &mut fails);
    let n1 = ctl.shared.lock().unwrap().game.as_ref().map(|g| g.board.board_number).unwrap_or(0);
    {
        let s = ctl.shared.lock().unwrap();
        check(s.game.as_ref().map(|g| g.phase) == Some(Phase::Done) && !s.score_open, "with the pause on it waits, and the result screen is off", &mut fails);
        check(s.note.status.contains("Press Next deal"), &format!("the status says how to go on: {}", s.note.status), &mut fails);
    }
    ctl.run_command(u13::C_MULTI_STOP);
    check(ctl.shared.lock().unwrap().fm.u13.mp.is_none(), "Stop Computer Multiplay ends it", &mut fails);
    ctl.new_deal();
    check(!ctl.shared.lock().unwrap().autoplay && ctl.shared.lock().unwrap().game.as_ref().map(|g| g.board.board_number) != Some(n1), "after Stop a new deal is an ordinary one (Autoplay off)", &mut fails);
    check(std::fs::read_dir(&dir).map(|r| r.count()).unwrap_or(0) == 1, "log off wrote no second file", &mut fails);

    check(menu_has(&win, "Load closed-room database (LIN)"), "the menus list \"Load closed-room database (LIN)\"", &mut fails);
    {
        use biq_core::models::*;
        let (orig, open_rows) = {
            let s = ctl.shared.lock().unwrap();
            let row = s.table.rows.iter().find(|r| !r.closed && r.run.is_some()).expect("an open row").clone();
            (row.run.unwrap().hands, s.table.rows.iter().filter(|r| !r.closed).count())
        };
        let hand = |h: &Vec<Card>| -> String {
            let mut s = String::new();
            for su in [SPADES, HEARTS, DIAMONDS, CLUBS] {
                s.push(suit_to_char(su));
                let mut cs: Vec<&Card> = h.iter().filter(|c| c.suit == su).collect();
                cs.sort_by_key(|c| c.rank);
                for c in cs {
                    s.push(rank_to_char(c.rank));
                }
            }
            s
        };
        let lin = format!(
            "qx|c1|md|3{},{},{},|sv|o|mb|1n|mb|p|mb|3n|mb|p|mb|p|mb|p|pc|H2|pc|H3|pc|H4|pc|H5|rs|3NTN=,|\nqx|c2|md|1SAKQJT98765432,HAKQJT98765432,DAKQJT98765432,|sv|b|mb|p|mb|p|mb|p|mb|p|",
            hand(&orig[SOUTH as usize]),
            hand(&orig[WEST as usize]),
            hand(&orig[NORTH as usize])
        );
        let f = paths::player_dir().join("closed.lin");
        std::fs::create_dir_all(paths::player_dir()).unwrap();
        std::fs::write(&f, &lin).unwrap();
        let mut s = ctl.shared.lock().unwrap();
        let before = s.table.rows.len();
        let r = biq_ui::commands_extra::chosen(&mut s, biq_ui::commands_extra::FB_LIN_DB, &f);
        check(r.is_ok(), "a LIN file is accepted", &mut fails);
        let closed: Vec<_> = s.table.rows.iter().filter(|r| r.closed && r.ns_system == "LIN").collect();
        check(closed.len() == 1 && s.table.rows.len() == before + 1, &format!("the deal that was played gets a closed-room row, the other (a freak deal) is skipped as it has no contract: {} closed row(s)", closed.len()), &mut fails);
        let _ = open_rows;
        check(closed.iter().all(|r| s.table.rows.iter().any(|o| !o.closed && o.board_number == r.board_number)), "and it carries the board number of the open row it pairs with", &mut fails);
        check(s.scores.open, "the score table opens", &mut fails);
        check(matches!(s.cx.pending, Some(biq_ui::commands_extra::Action::Text(..))), "a summary is queued", &mut fails);
        s.cx.pending = None;
        s.scores.open = false;
        drop(s);
        let deals = biq_ui::dealfile::read_file(&f).unwrap();
        check(deals.len() == 2, &format!("as a deal file the LIN holds {} deals", deals.len()), &mut fails);
        check(deals[0].board.dealer == NORTH && deals[0].has_auction, "dealer from the md digit (3 = North), the auction makes the deal be bid again", &mut fails);
        let e = std::fs::write(paths::player_dir().join("empty.lin"), "nothing here");
        check(e.is_ok(), "empty file written", &mut fails);
        let mut s = ctl.shared.lock().unwrap();
        let r = biq_ui::commands_extra::chosen(&mut s, biq_ui::commands_extra::FB_LIN_DB, &paths::player_dir().join("empty.lin"));
        check(r.is_err(), "a file without deals is refused with a reason", &mut fails);
    }

    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        let run = biq_ui::rooms::run_of_game(g, "open", &s.settings);
        let p = biq_ui::compare::panel(&run, "Open room", g.board.dealer, 0);
        check(p.systems.starts_with(&format!("Dealer {}, Vul ", biq_core::models::seat_to_char(g.board.dealer))), &format!("each Compare panel names dealer and vulnerability: {}", p.systems), &mut fails);
        check(p.auction.len() > 4, "and lists the auction in a grid", &mut fails);
    }

    check(menu_has(&win, "Show bidding flowchart"), "the menus list \"Show bidding flowchart\"", &mut fails);
    {
        let c = ctl.clone();
        wait_until(Duration::from_secs(120), move || c.shared.lock().unwrap().game.as_ref().map(|g| g.phase == Phase::Bidding && matches!(g.actor(), biq_core::game::Actor::Human(_))).unwrap_or(false));
    }
    ctl.run_command(u13::C_FLOW);
    {
        let c = ctl.clone();
        wait_until(Duration::from_secs(120), move || c.flow_shown().is_some());
    }
    let pos_box: String = win.get_flow_boxes().iter().filter(|b| b.kind == 3).map(|b| format!("{} {}", b.head, b.body)).collect();
    check(win.get_flow_open() && pos_box.contains("South at the table") && pos_box.contains("system "), "Show bidding flowchart opens with the seat and the system", &mut fails);
    check(win.get_flow_boxes().iter().any(|b| b.hot && b.kind != 3), "it marks the path of the hand and the call it ends at", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        let mut b = g.board.clone();
        b.auction.clear();
        let sys = view::system_of(s.env.as_ref().unwrap(), &s.settings, s.human);
        let f = biq_ui::u13_flow::flowchart_for(&b, s.human, &sys).unwrap();
        check(f.text.matches("      ? ").count() >= 3 && f.text.contains("[you: yes]") && f.text.contains("<== YOUR CALL") && f.puml.as_deref().map(|p| p.starts_with("@startuml")).unwrap_or(false), "an opening position lists the chart's questions with the hand's answers and the PlantUML text", &mut fails);
        check(!f.commentary.is_empty(), &format!("with the call's meaning: {}", f.commentary), &mut fails);
    }
    shot("rust_flowchart.png");
    win.invoke_flow_close();

    check(menu_has(&win, "Bid Simulation"), "the menus list \"Bid Simulation\"", &mut fails);
    ctl.run_command(u13::C_SIM);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "Bid Simulation", "Bid Simulation opens during the auction", &mut fails);
    let legal_n = {
        let s = ctl.shared.lock().unwrap();
        if let Some(biq_ui::forms::Form::U13(u13::Page::Sim { legal, checks, .. })) = s.fm.active.as_ref() {
            check(checks[0] == legal[0] && legal[0], "Pass is ticked to begin with", &mut fails);
            legal.iter().filter(|l| **l).count()
        } else {
            0
        }
    };
    let (auction_len, last_level) = {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        (g.board.auction.len(), g.board.auction.iter().filter(|b| b.level > 0).map(|b| b.level).max().unwrap_or(0))
    };
    check(legal_n == 16 || auction_len > 0, &format!("an opening position offers all 16 candidates (offers {legal_n} after {auction_len} calls, highest bid level {last_level})"), &mut fails);
    for i in [5usize, 8] {
        let ok = matches!(ctl.shared.lock().unwrap().fm.active.as_ref(), Some(biq_ui::forms::Form::U13(u13::Page::Sim { legal, .. })) if legal[i]);
        if ok {
            win.invoke_fm_toggled(find(&ctl, Act::U13(10, i)));
        }
    }
    win.invoke_fm_edited(find(&ctl, Act::U13(6, 0)) * 10, "5".into());
    win.invoke_fm_toggled(find(&ctl, Act::U13(7, 0)));
    let refused = win.get_fm_open() && win.get_fm_note().to_string().contains("10 to 1000") && matches!(ctl.shared.lock().unwrap().fm.active.as_ref(), Some(biq_ui::forms::Form::U13(u13::Page::Sim { running: None, results, .. })) if results.is_empty());
    check(refused, "5 samples is refused with the range and nothing runs", &mut fails);
    win.invoke_fm_edited(find(&ctl, Act::U13(6, 0)) * 10, "10".into());
    win.invoke_fm_toggled(find(&ctl, Act::U13(7, 0)));
    let c = ctl.clone();
    let ok = wait_until(Duration::from_secs(300), move || matches!(c.shared.lock().unwrap().fm.active.as_ref(), Some(biq_ui::forms::Form::U13(u13::Page::Sim { running: None, results, .. })) if !results.is_empty()));
    check(ok, "the simulation ran to its results", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        if let Some(biq_ui::forms::Form::U13(u13::Page::Sim { results, .. })) = s.fm.active.as_ref() {
            check(results.len() >= 2 && results.iter().all(|r| r.samples == 10), &format!("{} calls simulated on 10 deals each", results.len()), &mut fails);
            let pass = results.iter().find(|r| r.bid == "PASS");
            check(pass.is_some_and(|p| if auction_len == 0 { p.avg_score == 0.0 } else { p.avg_score != 0.0 }), "Pass scores 0 with no auction, and as the opponents' (or our) contract once one is bid", &mut fails);
            check(results.iter().all(|r| (0.0..=100.0).contains(&r.avg_mp)), "MP% is a rank among the calls", &mut fails);
        }
    }
    shot("rust_bid_simulation.png");
    win.invoke_fm_btn(2);
    check(!win.get_fm_open(), "Close ends it", &mut fails);

    check(menu_has(&win, "MiniBridge mode"), "the menus list \"MiniBridge mode\"", &mut fails);
    ctl.run_command(u13::C_MINI);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "MiniBridge Mode", "MiniBridge mode opens", &mut fails);
    shot("rust_minibridge_mode.png");
    win.invoke_fm_toggled(find(&ctl, Act::U13(20, 1)));
    win.invoke_fm_btn(2);
    {
        let f = biq_ui::matchctl::settings_file().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
        check(!win.get_fm_open() && ctl.shared.lock().unwrap().fm.u13.mini.on && f.contains("[minibridge]") && f.contains("mode = \"minibridge\""), "OK turns the mode on and keeps it in bridge.toml", &mut fails);
    }
    let (mut saw_bot, mut saw_person) = (false, false);
    for _ in 0..30 {
        if saw_bot && saw_person {
            break;
        }
        win.set_overlay_open(false);
        ctl.new_deal();
        let (human, hps, phase, contract, auction_len) = {
            let s = ctl.shared.lock().unwrap();
            let g = s.game.as_ref().unwrap();
            let h = |seat: usize| biq_ui::u13_mini::hcp(g.board.hand(seat as u8).map(|x| x.cards.as_slice()).unwrap_or(&[]));
            (s.human, [h(0), h(1), h(2), h(3)], g.phase, g.contract, g.board.auction.len())
        };
        let decl = biq_ui::u13_mini::declarer_by_points(&hps);
        if decl == human {
            saw_person = true;
            check(win.get_fm_open() && win.get_fm_title().as_str().starts_with("MiniBridge round 1") && phase == Phase::Bidding && auction_len == 0, "the person has the stronger side: round 1 comes up, nobody bids", &mut fails);
            if saw_person && !saw_bot || true {
                shot("rust_minibridge_round1.png");
            }
            win.invoke_fm_edited(find(&ctl, Act::U13(22, 0)) * 10, "44".into());
            win.invoke_fm_btn(2);
            check(win.get_fm_open() && win.get_fm_title().as_str().starts_with("MiniBridge round 1"), "44 points is refused", &mut fails);
            win.invoke_fm_toggled(find(&ctl, Act::U13(23, 0)));
            win.invoke_fm_btn(2);
            check(win.get_fm_open() && win.get_fm_title().as_str().starts_with("MiniBridge round 2"), "round 1 (with the Hint) leads to round 2", &mut fails);
            shot("rust_minibridge_round2.png");
            win.invoke_fm_toggled(find(&ctl, Act::U13(28, 0)));
            win.invoke_fm_btn(2);
            let s = ctl.shared.lock().unwrap();
            let g = s.game.as_ref().unwrap();
            let h = |seat: u8| g.board.hand(seat).map(|x| x.cards.clone()).unwrap_or_default();
            let want = biq_ui::u13_mini::auto_contract(&h(decl), &h(biq_core::models::seat_partner(decl)), decl);
            check(!win.get_fm_open() && g.phase == Phase::Play && g.contract.map(|c| (c.level, c.suit, c.declarer)) == Some((want.level, want.suit, decl)), &format!("the picked contract ({}) is played, the person declares", want.to_str()), &mut fails);
        } else {
            saw_bot = true;
            check(phase == Phase::Play && contract.map(|c| c.declarer) == Some(decl) && auction_len == 1, "a computer declarer: no auction, the contract is set for the side with more points", &mut fails);
            check(win.get_overlay_open() && win.get_overlay_text().as_str().contains("has the stronger side") && win.get_overlay_text().as_str().contains("Points: N"), "and the person is told, with all four hands' points", &mut fails);
            let want = {
                let s = ctl.shared.lock().unwrap();
                let g = s.game.as_ref().unwrap();
                let h = |seat: u8| g.original[seat as usize].clone();
                biq_ui::u13_mini::auto_contract(&h(decl), &h(biq_core::models::seat_partner(decl)), decl)
            };
            check(contract.map(|c| (c.level, c.suit)) == Some((want.level, want.suit)), "it is the program's contract", &mut fails);
            shot("rust_minibridge_bot.png");
        }
    }
    check(saw_bot && saw_person, "both kinds of board were seen in 30 deals", &mut fails);
    win.set_overlay_open(false);
    ctl.run_command(u13::C_MINI);
    win.invoke_fm_toggled(find(&ctl, Act::U13(21, 1)));
    win.invoke_fm_toggled(find(&ctl, Act::U13(21, 2)));
    win.invoke_fm_btn(2);
    ctl.new_deal();
    check(win.get_fm_open() && win.get_fm_title().as_str().starts_with("MiniBridge round 1"), "declarer by points off: the person declares every board", &mut fails);
    check(!win.get_fm_rows().iter().any(|r| r.label.contains("Hint")), "suggest off: no Hint button", &mut fails);
    win.invoke_fm_btn(0);
    check(!win.get_fm_open() && ctl.shared.lock().unwrap().game.as_ref().map(|g| g.phase) == Phase::Bidding.into(), "Cancel leaves an ordinary auction", &mut fails);
    ctl.run_command(u13::C_MINI);
    win.invoke_fm_toggled(find(&ctl, Act::U13(20, 0)));
    win.invoke_fm_btn(2);
    ctl.new_deal();
    check(!win.get_fm_open() && !ctl.shared.lock().unwrap().fm.u13.mini.on, "Standard Bridge again: no rounds", &mut fails);

    let _ = home;
    println!("{}", if fails.is_empty() { "U13 FORMS TEST PASSED".to_string() } else { format!("U13 FORMS TEST FAILED: {fails:?}") });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
