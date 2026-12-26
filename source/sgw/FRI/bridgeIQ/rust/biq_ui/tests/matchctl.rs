// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{Game, Phase};
use biq_core::models::*;
use biq_core::pavlicek;
use biq_core::scoring::diff_to_imps;
use biq_ui::matchctl::{Choices, Comparison, Scoring, Source};
use biq_ui::{headless, paths, rooms, rubber, Ctl, MainWindow};
use slint::{ComponentHandle, Model, Timer, TimerMode};
use std::path::{Path, PathBuf};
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

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else {
                out.push(p);
            }
        }
    }
}

fn play_out(win: &MainWindow, ctl: &Ctl, closed: bool, rows: usize) -> bool {
    win.invoke_autoplay();
    let c2 = ctl.clone();
    wait_until(Duration::from_secs(2400), move || {
        let s = c2.shared.lock().unwrap();
        s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) && (!closed || s.rooms.closed.is_some()) && s.table.rows.len() == rows
    })
}

fn deal_id_of(g: &Game) -> String {
    pavlicek::deal_id(&g.original)
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 860u32);
    let real_home = biq_ui::testenv::real_home();
    let real_bridge = real_home.join("sgw/Bridge");
    let real_bridge_before = std::fs::read_dir(&real_bridge).map(|r| r.count()).unwrap_or(0);
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/u7c_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let scratch = std::env::temp_dir().join(format!("biq_matchctl_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let home = scratch.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let bridge = home.join("sgw/Bridge");
    let pbn_path = home.join("three.pbn");
    let bdl_path = home.join("two.bdl");
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_CONFIG_HOME", home.join(".config"));
        std::env::set_var("XDG_CACHE_HOME", home.join(".cache"));
        std::env::set_var("XDG_DATA_HOME", home.join(".local/share"));
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", home.join("biq_log"));
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
        for v in ["SGW_HOME", "SGW_PLAYER_DIR", "BIQ_NO_CLOSED_ROOM"] {
            std::env::remove_var(v);
        }
    }
    let mut fails: Vec<String> = vec![];
    let only = std::env::var("BIQ_MATCH_PARTS").unwrap_or_default();
    let want = |p: &str| only.is_empty() || only.contains(p);
    let want7 = want("7");
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let env = paths::find_env().expect("the engine's data");
    let cfg_path = paths::find_config_dir(Some(&env.data_dir)).map(|d| d.join("B-MATCH.CFG"));
    let cfg_before = cfg_path.as_ref().and_then(|p| std::fs::read(p).ok());
    let ctl = Ctl::new(&win, paths::find_env(), 1);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };

    {
        let s = ctl.shared.lock().unwrap();
        check(s.mc.cfg_source.ends_with("B-MATCH.CFG") && s.mc.choices == Choices::default(), &format!("B-MATCH.CFG ({}) seeds the dialog: deal number 1, Team (IMP), Closed room (its 'comparison = None' is not applied)", s.mc.cfg_source), &mut fails);
    }
    ctl.open_match_control();
    check(win.get_mc_open() && win.get_mc_source() == 0 && win.get_mc_scoring() == 1 && win.get_mc_comp() == 0 && win.get_mc_boards() == "16" && win.get_mc_start() == "1", "the dialog opens as PyQt's: Deal number 1, Team (IMP), Closed room, 16 boards", &mut fails);
    check(win.get_mc_en_start() && !win.get_mc_en_file() && win.get_mc_en_closed() && !win.get_mc_en_fileres() && win.get_mc_en_boards(), "Deal number: the start number and the boards box are live, the file buttons and 'Results of file' are not", &mut fails);
    shot("rust_match_dialog.png");
    win.invoke_mc_pick(0, 1);
    check(win.get_mc_source() == 1 && !win.get_mc_en_start() && win.get_mc_en_file() && win.get_mc_en_fileres() && !win.get_mc_en_boards(), "Deal file: the file buttons and 'Results of file' are live, the start number is not", &mut fails);
    win.invoke_mc_pick(2, 1);
    win.invoke_mc_pick(1, 0);
    check(win.get_mc_scoring() == 0 && win.get_mc_comp() == 2 && !win.get_mc_en_closed() && !win.get_mc_en_fileres(), "Rubber forces 'None or later' and switches Closed room and Results of file off", &mut fails);
    win.invoke_mc_ok("1".into(), "1".into(), "16".into());
    check(win.get_mc_open() && win.get_mc_note().to_string().contains("Choose a file"), "Ok with a file source and no file says so and stays open", &mut fails);
    shot("rust_match_dialog_file_rubber.png");
    win.invoke_mc_cancel();
    check(!win.get_mc_open() && ctl.shared.lock().unwrap().mc.session.is_none(), "Cancel closes it and starts nothing", &mut fails);

    if want("2") {
        let c = Choices { start_number: 5, num_boards: 4, ..Default::default() };
        ctl.open_match_control();
        win.invoke_mc_ok("5".into(), "1".into(), "4".into());
        check(!win.get_mc_open() && ctl.shared.lock().unwrap().mc.session.as_ref().map(|s| (s.total, s.choices.start_number, s.choices.num_boards)) == Some((Some(4), 5, 4)), "Ok starts a teams match of 4 boards from board 5", &mut fails);
        struct Played {
            board: i64,
            open: rooms::BoardRun,
            closed: rooms::BoardRun,
            dealer: Seat,
            vul: Vulnerability,
        }
        let mut played: Vec<Played> = vec![];
        for k in 0..4usize {
            let ok = play_out(&win, &ctl, true, 2 * (k + 1));
            check(ok, &format!("board {}: finished, closed room in, both rows in the table", 5 + k), &mut fails);
            if !ok {
                break;
            }
            let (g, closed, st) = {
                let s = ctl.shared.lock().unwrap();
                (s.game.clone().unwrap(), s.rooms.closed.clone().unwrap(), s.settings.clone())
            };
            let want = Game::new_board(&env, 5 + k as i64).unwrap();
            check(g.board.board_number == 5 + k as i64 && g.original == want.original && g.board.dealer == want.board.dealer && g.board.vul() == want.board.vul(), &format!("the board dealt is board {} exactly as the engine deals that number", 5 + k), &mut fails);
            played.push(Played { board: g.board.board_number, open: rooms::run_of_game(&g, "open", &st), closed, dealer: g.board.dealer, vul: g.board.vul() });
            if k < 3 {
                check(win.get_deal_text().to_string().contains(&format!("board {} of 4", k + 1)), "the bottom bar says which board of the match this is", &mut fails);
                ctl.new_deal();
            }
        }
        if played.len() == 4 {
            check(win.get_next_deal_text() == "Match result", "after the last board the Next deal button reads 'Match result'", &mut fails);
            ctl.new_deal();
            let sum: i64 = played.iter().map(|p| diff_to_imps(p.open.ns_score - p.closed.ns_score) as i64).sum();
            let title = win.get_me_title().to_string();
            let text = win.get_me_text().to_string();
            check(win.get_me_open() && title.starts_with("Teams match complete: 4 boards of 4"), &format!("the next deal after board 8 opens the match's end: {title}"), &mut fails);
            check(text.contains(&format!("North-South {:+} IMP", sum)) && text.contains("Total: ") && text.contains("Board 5") && text.contains("Board 8"), &format!("with the total ({sum:+} IMP, the sum of the swings) and a line per board"), &mut fails);
            check(ctl.shared.lock().unwrap().rooms.totals() == (4, sum as i32), "the session total is 4 boards and the same sum", &mut fails);
            check(win.get_me_can_new(), "and it offers a new match", &mut fails);
            check(win.get_me_table() && win.get_me_rows().row_count() == 4 && win.get_me_ns() == "N/S Team" && win.get_me_ew() == "E/W Team", "the end panel is a table: the team names and a line per board (PyQt's TeamsScoreDialog)", &mut fails);
            check(win.get_me_score() == format!("IMPs: {} - {}", sum.max(0), (-sum).max(0)), &format!("with PyQt's \"IMPs: a - b\" ({})", win.get_me_score()), &mut fails);
            check(win.get_me_heads().iter().map(|h| h.to_string()).collect::<Vec<_>>() == vec!["Open Contract", "Open N/S", "IMP", "Board", "Closed Contract", "Closed N/S", "IMP"], "and PyQt's seven headings", &mut fails);
            shot("rust_match_end.png");
            let boards_json: Vec<serde_json::Value> = played.iter().map(|p| serde_json::json!({"open": p.open.to_value(), "closed": p.closed.to_value(), "dealer": seat_to_char(p.dealer).to_string(), "vul": p.vul.value()})).collect();
            std::fs::write(out.join("u7c_boards.json"), serde_json::Value::Array(boards_json).to_string()).unwrap();
            let _ = played.iter().map(|p| p.board).count();
            win.invoke_me_new();
            let s = ctl.shared.lock().unwrap();
            check(!win.get_me_open() && s.game.as_ref().map(|g| g.board.board_number) == Some(9) && s.table.rows.is_empty() && s.mc.session.as_ref().map(|x| (x.played, x.total)) == Some((1, Some(4))), "New match goes on from board 9 with an empty table", &mut fails);
            let _ = c;
        }
    }

    if want("3") {
        let mut file_boards: Vec<(BoardState, [Vec<Card>; 4])> = vec![];
        let mut pbn = String::new();
        for (k, (dealer, vul)) in [(EAST, Vulnerability::Both), (WEST, Vulnerability::NS), (NORTH, Vulnerability::EW)].into_iter().enumerate() {
            let g = Game::new_board(&env, 40 + k as i64).unwrap();
            let mut b = g.board.clone();
            b.board_number = 90 + k as i64;
            b.dealer = dealer;
            b.vulnerability = Some(vul);
            pbn += &biq_core::board_log::pbn_entry(&b, &g.original);
            file_boards.push((b, g.original.clone()));
        }
        std::fs::write(&pbn_path, &pbn).unwrap();
        let ch = Choices { source: Source::DealFile, file: pbn_path.to_string_lossy().to_string(), scoring: Scoring::Mp, comparison: Comparison::None, ..Default::default() };
        check(ctl.match_apply(ch).is_ok(), "a PBN of 3 deals is accepted (Deal file, Pair (MP), None)", &mut fails);
        for k in 0..3usize {
            if k > 0 {
                ctl.new_deal();
            }
            let (n, id, dealer, vul) = {
                let s = ctl.shared.lock().unwrap();
                let g = s.game.as_ref().unwrap();
                (g.board.board_number, deal_id_of(g), g.board.dealer, g.board.vul())
            };
            let (fb, fo) = &file_boards[k];
            check(n == k as i64 + 1 && id == pavlicek::deal_id(fo) && dealer == fb.dealer && vul == fb.vul(), &format!("deal {} of the file is on the table: its hands, dealer {} and vulnerability {} (not the cycle's)", k + 1, seat_to_char(dealer), vul.value()), &mut fails);
            check(play_out(&win, &ctl, false, k + 1), &format!("file board {} is played out", k + 1), &mut fails);
        }
        ctl.new_deal();
        check(win.get_me_open() && win.get_me_title().to_string().starts_with("Deal file match complete: 3 boards of 3"), "after the 3rd deal the match's end is shown", &mut fails);
        {
            let s = ctl.shared.lock().unwrap();
            check(s.table.method == "Pairs" && s.table.rows.len() == 3 && s.table.rows.iter().all(|r| r.mp == Some(0.0) && r.imps.is_none() && !r.closed), "the table is a Pairs table: matchpoints per row, no IMPs (one row per board: 0 of 0)", &mut fails);
        }
        win.invoke_me_close();
    }

    if want("4") {
        let mut bdl = String::from("BridgeIQ log header\n************************************************************\n");
        let mut recs: Vec<(Contract, i64, i64)> = vec![];
        for (k, (dealer, vul, c, made)) in [
            (SOUTH, Vulnerability::None, Contract { level: 4, suit: SPADES, doubled: false, redoubled: false, declarer: SOUTH }, 10),
            (WEST, Vulnerability::Both, Contract { level: 3, suit: NOTRUMP, doubled: false, redoubled: false, declarer: EAST }, 9),
        ]
        .into_iter()
        .enumerate()
        {
            let g = Game::new_board(&env, 60 + k as i64).unwrap();
            let mut b = g.board.clone();
            b.dealer = dealer;
            b.vulnerability = Some(vul);
            b.contract = Some(c);
            b.declarer_tricks = made;
            bdl += &biq_core::board_log::bdl_entry(&b, &g.original).unwrap();
            let sc = biq_core::scoring::calculate_contract_score(&c, made as i32, vul.is_vulnerable(c.declarer)) as i64;
            recs.push((c, made, if seat_is_ns(c.declarer) { sc } else { -sc }));
        }
        std::fs::write(&bdl_path, &bdl).unwrap();
        let ch = Choices { source: Source::DealFile, file: bdl_path.to_string_lossy().to_string(), scoring: Scoring::Imp, comparison: Comparison::File, ..Default::default() };
        check(ctl.match_apply(ch).is_ok(), "a BDL of 2 deals with contracts is accepted (Deal file, Team (IMP), Results of file)", &mut fails);
        for k in 0..2usize {
            if k > 0 {
                ctl.new_deal();
            }
            {
                let s = ctl.shared.lock().unwrap();
                let g = s.game.as_ref().unwrap();
                let (c, _, _) = &recs[k];
                check(g.phase == Phase::Play && g.contract == Some(*c) && g.to_act == seat_next(c.declarer) && g.board.auction.len() == 1, &format!("deal {}: the auction is skipped, {} by {} is played, {} leads", k + 1, c.to_str(), seat_to_char(c.declarer), seat_to_char(seat_next(c.declarer))), &mut fails);
            }
            check(play_out(&win, &ctl, false, 2 * (k + 1)), &format!("file board {} is played out and the file's result is the second row", k + 1), &mut fails);
            let s = ctl.shared.lock().unwrap();
            let (o, f) = (&s.table.rows[2 * k], &s.table.rows[2 * k + 1]);
            let (c, tricks, ns) = &recs[k];
            check(f.closed && f.ns == *ns && f.contract == Some(*c) && f.tricks == *tricks && o.imps == Some(diff_to_imps(o.ns - ns)) && f.imps == Some(-diff_to_imps(o.ns - ns)), &format!("board {}: the file's {} ({ns:+}) against the table's {:+}: {:+} IMP", k + 1, c.to_str(), o.ns, diff_to_imps(o.ns - ns)), &mut fails);
        }
        ctl.new_deal();
        check(win.get_me_open() && win.get_me_title().to_string().starts_with("Deal file match complete: 2 boards of 2"), "the 2nd deal ends the match", &mut fails);
        win.invoke_me_close();
    }

    let ch = Choices { start_number: 70, scoring: Scoring::Rubber, comparison: Comparison::None, ..Default::default() };
    check(ctl.match_apply(ch).is_ok(), "Rubber from board 70, no comparison", &mut fails);
    let mut want = rubber::Rubbers::default();
    for k in 0..2usize {
        if k > 0 {
            ctl.new_deal();
        }
        check(play_out(&win, &ctl, false, k + 1), &format!("rubber board {} is played out", 70 + k), &mut fails);
        let s = ctl.shared.lock().unwrap();
        if let Some(o) = s.game.as_ref().and_then(|g| g.outcome.clone()) {
            if let Some(c) = o.contract {
                want.add_hand(&c, o.declarer_tricks);
            }
        }
    }
    {
        let s = ctl.shared.lock().unwrap();
        check(s.table.method == "Rubber" && s.rooms.closed.is_none() && s.mc.rubbers.cur == want.cur, &format!("the scorecard holds the hands played ({} entries) and no closed room was played", want.cur.entries.len()), &mut fails);
    }
    ctl.open_rubber();
    check(win.get_overlay_open() && win.get_overlay_text().to_string().contains("Totals   NS:") && win.get_overlay_text().to_string() == want.card_text(), "Deal > Rubber scorecard shows it", &mut fails);
    shot("rust_match_rubber.png");
    win.set_overlay_open(false);
    ctl.run_command(biq_ui::C_CLOSED_LATER);
    {
        let s = ctl.shared.lock().unwrap();
        println!("closed later: running {} closed {} error {:?} board {} epoch {}", s.rooms.running, s.rooms.closed.is_some(), s.rooms.error, s.rooms.board, s.rooms.epoch);
    }
    let ok_later = wait_until(Duration::from_secs(600), {
        let c2 = ctl.clone();
        move || { let s = c2.shared.lock().unwrap(); s.rooms.closed.is_some() || s.rooms.error.is_some() }
    });
    {
        let s = ctl.shared.lock().unwrap();
        println!("closed later after: running {} closed {} error {:?}", s.rooms.running, s.rooms.closed.is_some(), s.rooms.error);
    }
    check(ok_later && ctl.shared.lock().unwrap().rooms.closed.is_some(), "'Play the closed room for this board' plays it afterwards (None or later)", &mut fails);
    check(ctl.shared.lock().unwrap().table.rows.len() == 3, "and puts its row into the table (open row once, closed row after it)", &mut fails);

    if want7 {
        let hand_text = |h: &[Card]| -> String {
            (0..4u8)
                .map(|su| {
                    let mut cs: Vec<&Card> = h.iter().filter(|c| c.suit == su).collect();
                    cs.sort_by_key(|c| c.rank);
                    if cs.is_empty() { "-".to_string() } else { cs.iter().map(|c| rank_to_char(c.rank)).collect::<String>() }
                })
                .collect::<Vec<_>>()
                .join(".")
        };
        let g = Game::new_board(&env, 77).unwrap();
        let typed = format!("N:{}", (0..4).map(|s| hand_text(&g.original[s])).collect::<Vec<_>>().join(" "));
        ctl.open_match_control();
        check(win.get_mc_en_user(), "the dialog offers \"User entered\"", &mut fails);
        win.invoke_mc_pick(0, 3);
        check(win.get_mc_source() == 3 && win.get_mc_comp() == 2 && !win.get_mc_en_closed(), "User entered forces \"None or later\" (PyQt's dependency)", &mut fails);
        win.invoke_mc_ok("1".into(), "1".into(), "16".into());
        check(!win.get_mc_open() && win.get_de_open(), "Ok opens Enter Deal: the player types the first board", &mut fails);
        check(win.get_de_board() == "1", "on board 1", &mut fails);
        win.invoke_de_edited("N:AKQ.JT9.87.6543 xx".into());
        check(!win.get_de_note().is_empty() && win.get_de_preview().is_empty(), &format!("a bad deal is explained as it is typed ({})", win.get_de_note()), &mut fails);
        win.invoke_de_ok("1".into(), "N:AKQ.JT9.87.6543 T98.A32.KQJ.AK72 765.654.AT9.QJT 432.Q87.6543.982".into());
        check(win.get_de_open() && !win.get_de_note().is_empty(), &format!("Ok with a wrong deal stays open and says why ({})", win.get_de_note()), &mut fails);
        win.set_de_text(typed.clone().into());
        win.invoke_de_edited(typed.clone().into());
        check(win.get_de_note().is_empty() && win.get_de_preview().to_string().lines().count() == 4, "a good deal shows its four hands", &mut fails);
        win.invoke_de_pick(0, 3);
        win.invoke_de_pick(1, 2);
        win.invoke_de_ok("41".into(), typed.clone().into());
        {
            let s = ctl.shared.lock().unwrap();
            let gm = s.game.as_ref().unwrap();
            check(!win.get_de_open() && gm.board.board_number == 41 && gm.board.dealer == WEST && gm.board.vul() == Vulnerability::EW, "Ok deals board 41 with the dealer West and E/W vulnerable as chosen", &mut fails);
            check((0..4).all(|s| { let key = |v: &Vec<Card>| { let mut k: Vec<u8> = v.iter().map(|c| c.code52()).collect(); k.sort_unstable(); k }; key(&gm.original[s]) == key(&g.original[s]) }) && gm.phase != Phase::Done, "the four hands are the typed ones, and the auction starts", &mut fails);
        }
        shot("rust_user_entered_deal.png");
        ctl.new_deal();
        check(win.get_de_open() && win.get_de_board() == "42", &format!("the next deal asks for the next typed board (board {})", win.get_de_board()), &mut fails);
        shot("rust_enter_deal.png");
        win.invoke_de_cancel();
        check(!win.get_de_open() && ctl.shared.lock().unwrap().game.as_ref().map(|g| g.board.board_number) == Some(41), "Cancel leaves the board on the table", &mut fails);
        let f = biq_ui::matchctl::settings_file().expect("a settings file");
        let saved = std::fs::read_to_string(&f).unwrap_or_default();
        let mut c = Choices::default();
        check(f.starts_with(home.join(".config/sgw")) && saved.contains("source = \"user\"") && c.apply_toml(&saved) && c.source == Source::UserEntered && c.comparison == Comparison::None, &format!("the accepted choices are saved in {}", f.display()), &mut fails);
        let win2 = MainWindow::new().expect("window");
        win2.show().expect("show");
        let ctl2 = Ctl::new(&win2, paths::find_env(), 1);
        check(ctl2.shared.lock().unwrap().mc.choices.source == Source::UserEntered && ctl2.shared.lock().unwrap().mc.cfg_source.contains("bridge.toml"), "a new run opens Match control on the saved choices (User entered)", &mut fails);
    }

    let mut files = vec![];
    walk(&scratch, &mut files);
    check(files.iter().all(|f| f.starts_with(&home)), "everything written is under the scratch HOME", &mut fails);
    check(files.iter().all(|f| f.starts_with(home.join("biq_log")) || f.starts_with(home.join(".config/sgw")) || f == &pbn_path || f == &bdl_path), "and only the board log, the saved match choices (.config/sgw) and the test's own two deal files", &mut fails);
    check(!bridge.exists(), "~/sgw/Bridge is not made by a match", &mut fails);
    check(std::fs::read_dir(&real_bridge).map(|r| r.count()).unwrap_or(0) == real_bridge_before, "the real ~/sgw/Bridge is unchanged", &mut fails);
    check(cfg_path.as_ref().and_then(|p| std::fs::read(p).ok()) == cfg_before, "PyQt's B-MATCH.CFG is untouched", &mut fails);
    let _ = std::fs::remove_dir_all(&scratch);
    println!("{}", if fails.is_empty() { "MATCHCTL TEST PASSED".to_string() } else { format!("MATCHCTL TEST FAILED: {fails:?}") });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
