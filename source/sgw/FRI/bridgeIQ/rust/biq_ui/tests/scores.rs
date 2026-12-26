// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::Phase;
use biq_core::models::*;
use biq_core::scoring::diff_to_imps;
use biq_ui::scoretab;
use biq_ui::{compare, headless, paths, rooms, Ctl, MainWindow};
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

fn key(k: slint::platform::Key) -> String {
    String::from(char::from(k))
}

fn list(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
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

fn expect_contract(r: &rooms::BoardRun) -> String {
    match r.contract {
        None => "Pass ".to_string(),
        Some(c) => {
            let d = r.declarer_tricks - (6 + c.level as i64);
            let diff = if d > 0 { format!("+{d}") } else if d == 0 { "=".to_string() } else { d.to_string() };
            format!("{} {} {}", seat_to_char(c.declarer), c.to_str(), diff)
        }
    }
}

fn cells_of(win: &MainWindow, i: usize) -> Vec<String> {
    let row = win.get_sc_rows().row_data(i).expect("a row");
    (0..7).map(|c| row.cells.row_data(c).map(|s| s.to_string()).unwrap_or_default()).collect()
}

fn heads_of(win: &MainWindow) -> Vec<String> {
    let h = win.get_sc_heads();
    (0..h.row_count()).map(|i| h.row_data(i).unwrap().to_string()).collect()
}

fn today() -> String {
    let p = iq_common::localtime::local_now();
    format!("{:04}-{:02}-{:02}", p[0], p[1], p[2])
}

fn main() {
    biq_ui::testenv::isolate();
    let size = (1400u32, 860u32);
    let real_home = biq_ui::testenv::real_home();
    let real_bridge = real_home.join("sgw/Bridge");
    let real_bridge_before = list(&real_bridge);
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/u7b_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let scratch = std::env::temp_dir().join(format!("biq_scores_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&scratch);
    let home = scratch.join("home");
    std::fs::create_dir_all(&home).unwrap();
    let bridge = home.join("sgw/Bridge");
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
    check(paths::player_dir() == bridge, "the player's folder is ~/sgw/Bridge of the scratch HOME", &mut fails);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let first_board = std::env::var("BIQ_TEST_BOARD").ok().and_then(|v| v.parse::<i64>().ok()).unwrap_or(3);
    let ctl = Ctl::new(&win, paths::find_env(), first_board);
    let shot = |name: &str| {
        let p = out.join(name);
        match headless::render_png(&adapter, size.0, size.1, &p) {
            Ok(()) => println!("saved {}", p.display()),
            Err(e) => println!("shot {name} failed: {e}"),
        }
    };
    check(!bridge.exists(), "~/sgw/Bridge is not made at start", &mut fails);
    check(!ctl.resume_saved_match(), "a start with no saved match resumes nothing", &mut fails);

    struct Played {
        board: i64,
        dealer: Seat,
        vul: Vulnerability,
        open: rooms::BoardRun,
        closed: rooms::BoardRun,
    }
    let mut played: Vec<Played> = vec![];
    ctl.start();
    for round in 0..3usize {
        win.invoke_autoplay();
        let c2 = ctl.clone();
        let ok = wait_until(Duration::from_secs(2400), move || {
            let s = c2.shared.lock().unwrap();
            s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) && s.rooms.closed.is_some() && s.table.rows.len() == 2 * (round + 1)
        });
        check(ok, &format!("round {round}: the board finished, the closed room came in, and both rows are in the table"), &mut fails);
        if !ok {
            break;
        }
        let (g, closed, st) = {
            let s = ctl.shared.lock().unwrap();
            (s.game.clone().unwrap(), s.rooms.closed.clone().unwrap(), s.settings.clone())
        };
        played.push(Played { board: g.board.board_number, dealer: g.board.dealer, vul: g.board.vul(), open: rooms::run_of_game(&g, "open", &st), closed });
        if round < 2 {
            ctl.new_deal();
        }
    }
    if played.len() == 3 {
        let (rows, totals, imp_total) = {
            let s = ctl.shared.lock().unwrap();
            (s.table.rows.clone(), s.rooms.totals(), s.table.ns_imps_total())
        };
        let mut sum = 0i64;
        let mut rows_ok = rows.len() == 6;
        for (k, p) in played.iter().enumerate() {
            let swing = diff_to_imps(p.open.ns_score - p.closed.ns_score) as i64;
            sum += swing;
            let (o, c) = (&rows[2 * k], &rows[2 * k + 1]);
            let one = o.board_number == p.board && !o.closed && o.contract == p.open.contract && o.declarer == p.open.contract.map(|c| c.declarer) && o.tricks == p.open.declarer_tricks && o.ns == p.open.ns_score && o.ew == p.open.ew_score && o.imps == Some(swing as i32) && o.pavlicek == p.open.pavlicek_id && !o.pavlicek.is_empty();
            let two = c.board_number == p.board && c.closed && c.contract == p.closed.contract && c.tricks == p.closed.declarer_tricks && c.ns == p.closed.ns_score && c.ew == p.closed.ew_score && c.imps == Some(-swing as i32) && c.pavlicek == o.pavlicek;
            if !(one && two) {
                println!("  board {}: open row ok {one}, closed row ok {two}", p.board);
            }
            rows_ok &= one && two;
        }
        check(rows_ok, "the table has an open row then a closed row per board: contract, declarer, tricks, scores, IMPs, deal id", &mut fails);
        check(totals == (3, sum as i32) && imp_total == sum, &format!("the match total is 3 boards, {sum:+} IMP (the sum of the swings)"), &mut fails);
        let sw: Vec<i64> = played.iter().map(|p| diff_to_imps(p.open.ns_score - p.closed.ns_score) as i64).collect();
        println!("swings {sw:?}");

        win.invoke_scores();
        check(win.get_scores_open() && win.get_sc_rows().row_count() == 3, "Scores opens a panel with one line per board", &mut fails);
        let sum_text = win.get_sc_summary().to_string();
        check(sum_text.contains("Boards: 3") && sum_text.contains(&format!("Running IMPs (N/S): {sum:+}")) && sum_text.contains(&format!("Running IMPs (E/W): {:+}", -sum)), &format!("the summary line reads: {sum_text}"), &mut fails);
        let mut cells_ok = true;
        for (k, p) in played.iter().enumerate() {
            let c = cells_of(&win, k);
            let swing = sw[k];
            let want = vec![
                expect_contract(&p.open),
                p.open.ns_score.to_string(),
                format!("{swing:+}"),
                format!("{}  Dlr {}  Vul {}", p.board, seat_to_char(p.dealer), p.vul.value()),
                expect_contract(&p.closed),
                p.closed.ns_score.to_string(),
                format!("{:+}", -swing),
            ];
            if c != want {
                println!("  line {k}: {c:?} | wanted {want:?}");
                cells_ok = false;
            }
        }
        check(cells_ok, "every line reads: open contract, N/S, IMP | board, dealer, vulnerability | closed contract, N/S, IMP (PyQt's seven columns)", &mut fails);
        check(heads_of(&win) == vec!["Open: Contract", "Open N/S", "Open IMP", "Board / Dlr / Vul", "Closed: Contract", "Closed N/S", "Closed IMP"], "the headings are PyQt's", &mut fails);
        shot("rust_scores_3boards.png");
        let boards_json: Vec<serde_json::Value> = played.iter().map(|p| serde_json::json!({"open": p.open.to_value(), "closed": p.closed.to_value()})).collect();
        std::fs::write(out.join("u7b_boards.json"), serde_json::Value::Array(boards_json).to_string()).unwrap();
        win.invoke_sc_pick_view(1);
        check(heads_of(&win)[2] == "Open MP" && heads_of(&win)[6] == "Closed MP" && (0..3).all(|k| cells_of(&win, k)[2].is_empty() && cells_of(&win, k)[6].is_empty()), "Pairs MP view: its headings, and no matchpoints in a Teams table (as PyQt)", &mut fails);
        win.invoke_sc_pick_view(3);
        let want3: Vec<(String, String)> = sw.iter().map(|&s| (format!("{:+.1}", s as f64), format!("{:+.1}", -s as f64))).collect();
        let got3: Vec<(String, String)> = (0..3).map(|k| (cells_of(&win, k)[2].clone(), cells_of(&win, k)[6].clone())).collect();
        check(heads_of(&win)[2] == "Open IMP-3w" && got3 == want3, &format!("3-way view: the two rooms' IMPs as one decimal {got3:?}"), &mut fails);
        win.invoke_sc_pick_view(2);
        let signs_ok = (0..3).all(|k| {
            let o = cells_of(&win, k)[2].clone();
            let c = cells_of(&win, k)[6].clone();
            let d = played[k].open.ns_score - played[k].closed.ns_score;
            let want_pos = d > 0;
            o.parse::<f64>().is_ok() && c.parse::<f64>().is_ok() && (d == 0 || (o.starts_with('+') == want_pos && c.starts_with('-') == want_pos))
        });
        check(heads_of(&win)[2] == "Open xIMP" && signs_ok, "Cross-IMP view: its headings, and the open room's sign is the swing's", &mut fails);
        win.invoke_sc_pick_view(0);

        win.invoke_sc_cell(0, 0);
        check(!win.get_cmp_open(), "a click on a cell only selects the line", &mut fails);
        win.invoke_sc_cell(1, 3);
        check(win.get_cmp_open() && !win.get_cmp_ai_visible(), "a click on the board column opens Compare (the AI comparison belongs to the board on the table: hidden)", &mut fails);
        let p = &played[1];
        let want_l = compare::panel(&p.open, "Open room: your table", p.dealer, 0).head;
        let want_r = compare::panel(&p.closed, "Closed room: the computer at all four seats", p.dealer, 0).head;
        check(win.get_cmp_left().head.to_string() == want_l && win.get_cmp_right().head.to_string() == want_r, &format!("Compare shows board {}'s two rooms, not the board on the table ({want_l})", p.board), &mut fails);
        headless::press(&win, &key(slint::platform::Key::End));
        let max = compare::max_step(&p.open, &p.closed);
        check(win.get_cmp_pos().contains(&format!("Card {max}/{max}")), "Compare steps to the end", &mut fails);
        shot("rust_scores_compare.png");
        headless::press(&win, &key(slint::platform::Key::Escape));
        check(!win.get_cmp_open() && win.get_scores_open(), "Escape closes Compare and the Scores panel is still there", &mut fails);
        win.invoke_sc_replay();
        check(win.get_cmp_open() && win.get_cmp_right().title.to_string().contains("No second room") && win.get_cmp_left().head.to_string() == want_l, "Replay shows the selected line's one room", &mut fails);
        headless::press(&win, &key(slint::platform::Key::Escape));
        win.invoke_sc_dbl(2, 0);
        check(win.get_cmp_open(), "a double click on a line with both rooms opens Compare", &mut fails);
        headless::press(&win, &key(slint::platform::Key::Escape));

        win.invoke_sc_names();
        win.set_sc_n0("Ann Lee".into());
        win.invoke_sc_names_ok("Ann Lee".into(), "".into(), "Bo".into(), "".into(), "Team <A>".into(), "".into());
        check(ctl.shared.lock().unwrap().table.names[0] == "Ann Lee" && ctl.shared.lock().unwrap().table.names[4] == "Team <A>" && win.get_sc_names_line().to_string().contains("North: Ann Lee"), "Edit Names keeps the names and shows them", &mut fails);
        check(!bridge.exists(), "~/sgw/Bridge is still not made while no file was written", &mut fails);
        win.invoke_sc_export();
        check(win.get_fb_open() && bridge.is_dir(), "Export HTML opens the file browser in ~/sgw/Bridge", &mut fails);
        win.invoke_fb_choose();
        let html = std::fs::read_to_string(bridge.join("scoring-table.html")).unwrap_or_default();
        check(!win.get_fb_open() && html.contains("<h1>BridgeIQ Scoring Table</h1>") && html.contains("North: Ann Lee, South: Bo, N/S team: Team &lt;A&gt;") && (0..3).all(|k| html.contains(&format!("<td>{}</td>", played[k].board))) && html.matches("<tr>").count() == 7, "Export HTML wrote ~/sgw/Bridge/scoring-table.html: one row per room, the names escaped", &mut fails);
        win.invoke_sc_save();
        win.invoke_fb_choose();
        let saved = std::fs::read_to_string(bridge.join("match-001.qss")).unwrap_or_default();
        let want_qss = ctl.shared.lock().unwrap().table.to_qss();
        check(saved == want_qss && saved.contains("player.N = Ann Lee") && saved.contains("board.6.number = "), "Save wrote ~/sgw/Bridge/match-001.qss: the table's .qss", &mut fails);
        win.invoke_sc_clear();
        check(win.get_sc_clear_ask() && ctl.shared.lock().unwrap().table.rows.len() == 6, "Clear asks first: nothing is cleared yet", &mut fails);
        win.invoke_sc_clear();
        check(ctl.shared.lock().unwrap().table.rows.is_empty() && win.get_sc_rows().row_count() == 0 && ctl.shared.lock().unwrap().rooms.totals() == (0, 0), "the second Clear removes every result and the match total", &mut fails);
        win.invoke_sc_retrieve();
        let idx = (0..win.get_fb_data().rows.row_count()).find(|&i| win.get_fb_data().rows.row_data(i).unwrap().name == "match-001.qss");
        check(win.get_fb_open() && idx.is_some(), "Retrieve lists the saved table", &mut fails);
        win.invoke_fb_open_row(idx.unwrap_or(0) as i32);
        {
            let s = ctl.shared.lock().unwrap();
            let t = &s.table;
            check(t.rows.len() == 6 && t.names[0] == "Ann Lee" && s.rooms.totals() == (3, sum as i32), "Retrieve brings the table back, with the match total", &mut fails);
            let back: Vec<String> = (0..3).map(|k| expect_contract(&played[k].open)).collect();
            let cells = biq_ui::scoretab::contract_cell;
            let got: Vec<String> = (0..3).map(|k| cells(&t.rows[2 * k])).collect();
            check(back == got, "the contracts and declarers survive the file (PyQt's loader drops them: fixed)", &mut fails);
        }
        check(win.get_sc_note().to_string().starts_with("Loaded 6 rows"), "the panel says what was loaded", &mut fails);
        win.invoke_sc_close();
        check(!win.get_scores_open(), "Close shuts the panel", &mut fails);

        check(!bridge.join("SAVED-MATCH.qss").exists(), "no SAVED-MATCH.qss before Save Match + Exit", &mut fails);
        let w2 = win.as_weak();
        let t = Timer::default();
        t.start(TimerMode::SingleShot, Duration::from_millis(30), move || {
            if let Some(w) = w2.upgrade() {
                w.invoke_menu_activated(biq_ui::C_SAVE_EXIT as i32);
            }
        });
        let t0 = Instant::now();
        slint::run_event_loop().expect("event loop");
        drop(t);
        check(t0.elapsed() < Duration::from_secs(20), "File > Save Match + Exit ends the window's event loop", &mut fails);
        let sm = std::fs::read_to_string(bridge.join("SAVED-MATCH.qss")).unwrap_or_default();
        let table_now = ctl.shared.lock().unwrap().table.clone();
        check(sm == table_now.to_qss() && sm.starts_with("# BridgeIQ score sheet\n.version = 17.1\n.date = \nscoring.method = Teams\n"), "SAVED-MATCH.qss is the table in PyQt's .qss format", &mut fails);
        let auto = ctl.autosave_at_close();
        check(auto.as_deref() == Some(bridge.join("match-002.qss").as_path()), "the auto-save at close writes the next match-NNN.qss (002: 001 was the Save)", &mut fails);
        let at = std::fs::read_to_string(bridge.join("match-002.qss")).unwrap_or_default();
        check(at.contains(&format!(".date = {}", today())) && at.contains("board.6.number = "), "the auto-saved table carries today's date", &mut fails);

        let ctl2 = Ctl::new(&win, paths::find_env(), 500);
        check(ctl2.shared.lock().unwrap().table.rows.is_empty(), "a fresh start begins with an empty table", &mut fails);
        check(ctl2.resume_saved_match(), "the fresh start resumes the saved match", &mut fails);
        {
            let s = ctl2.shared.lock().unwrap();
            check(s.table.rows.len() == 6 && s.rooms.totals() == (3, sum as i32) && s.table.names[0] == "Ann Lee", &format!("it has the 3 boards, the match total {sum:+} IMP and the names"), &mut fails);
            let same = s.table.rows.iter().zip(&table_now.rows).all(|(a, b)| a.board_number == b.board_number && a.contract == b.contract && a.declarer == b.declarer && a.tricks == b.tricks && a.ns == b.ns && a.ew == b.ew && a.imps == b.imps && a.pavlicek == b.pavlicek && a.ns_system == b.ns_system);
            check(same, "every row came back as saved", &mut fails);
        }
        check(!bridge.join("SAVED-MATCH.qss").exists() && std::fs::read_to_string(bridge.join("SAVED-MATCH.qss.restored")).ok().as_deref() == Some(sm.as_str()), "the resumed file is renamed SAVED-MATCH.qss.restored (same bytes)", &mut fails);
        check(!ctl2.resume_saved_match(), "a second start resumes nothing (the file was consumed)", &mut fails);
        win.invoke_scores();
        check(win.get_sc_rows().row_count() == 3 && !win.get_sc_can_compare(), "the resumed panel shows the 3 lines; Compare is off (a score sheet holds no play)", &mut fails);
        win.invoke_sc_cell(0, 3);
        check(!win.get_cmp_open(), "a click on a restored line opens no Compare", &mut fails);
        win.invoke_sc_dbl(0, 0);
        check(win.get_overlay_open() && win.get_overlay_text().to_string().contains(&format!("Board {}", played[0].board)), "a double click on a restored line shows its summary (as PyQt without a run)", &mut fails);
        {
            let text = win.get_overlay_text().to_string();
            let g = biq_core::game::Game::new_board(&paths::find_env().expect("the data"), played[0].board).expect("the board");
            let mut all = true;
            for seat in 0..4usize {
                let suits: Vec<String> = [(SPADES, "\u{2660}"), (HEARTS, "\u{2665}"), (DIAMONDS, "\u{2666}"), (CLUBS, "\u{2663}")]
                    .iter()
                    .map(|(su, sym)| {
                        let mut cs: Vec<Card> = g.original[seat].iter().filter(|c| c.suit == *su).copied().collect();
                        cs.sort_by_key(|c| c.rank);
                        format!("{sym} {}", cs.iter().map(|c| rank_to_char(c.rank)).collect::<String>())
                    })
                    .collect();
                let line = format!("  {}: {}", seat_to_char(seat as Seat), suits.join(" "));
                if !text.contains(&line) {
                    println!("   missing: {line}");
                    all = false;
                }
            }
            check(all, "the restored line's review shows the four hands, decoded from its deal id (the hands the board was dealt)", &mut fails);
        }
        win.set_overlay_open(false);

        let pyqt = std::env::var("BIQ_PYQT_QSS").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("/home/user/sgw/FRI/bridgeIQ/bridgeIQ/DATA/LOCAL-MATCHES/match-030.qss"));
        match std::fs::read_to_string(&pyqt) {
            Ok(text) => {
                std::fs::write(bridge.join("pyqt-match.qss"), &text).unwrap();
                let n = text.lines().filter(|l| l.contains(".number = ")).count();
                let first: i64 = text.lines().find(|l| l.contains(".number = ")).and_then(|l| l.split('=').nth(1)).and_then(|v| v.trim().parse().ok()).unwrap_or(-1);
                win.invoke_menu_activated(biq_ui::C_RESTORE as i32);
                let idx = (0..win.get_fb_data().rows.row_count()).find(|&i| win.get_fb_data().rows.row_data(i).unwrap().name == "pyqt-match.qss");
                check(win.get_fb_open() && idx.is_some(), "Restore Score Table opens the browser in ~/sgw/Bridge, listing the .qss", &mut fails);
                win.invoke_fb_open_row(idx.unwrap_or(0) as i32);
                let s = ctl2.shared.lock().unwrap();
                check(s.table.rows.len() == n && s.table.rows.first().map(|r| r.board_number) == Some(first) && s.table.rows.iter().all(|r| r.run.is_none()), &format!("the PyQt file restored: {n} rows, first board {first}"), &mut fails);
                drop(s);
                check(win.get_scores_open() && win.get_sc_rows().row_count() > 0, "and the Scores panel shows it", &mut fails);
                check(std::fs::read_to_string(&pyqt).ok().as_deref() == Some(text.as_str()), "the PyQt file itself was not touched", &mut fails);
            }
            Err(e) => println!("skipped (5): {} not readable: {e}", pyqt.display()),
        }
    }

    let mut files = vec![];
    walk(&scratch, &mut files);
    let outside: Vec<&PathBuf> = files.iter().filter(|f| !f.starts_with(&home)).collect();
    let in_bridge: Vec<String> = list(&bridge);
    println!("~/sgw/Bridge (scratch): {in_bridge:?}");
    check(outside.is_empty(), "everything written is under the scratch HOME", &mut fails);
    check(files.iter().all(|f| f.starts_with(&bridge) || f.starts_with(home.join("biq_log"))), "and only in ~/sgw/Bridge (the board log goes to the test's own log folder)", &mut fails);
    check(list(&real_bridge) == real_bridge_before, "the real ~/sgw/Bridge is unchanged", &mut fails);
    let _ = std::fs::remove_dir_all(&scratch);
    println!("{}", if fails.is_empty() { "SCORES TEST PASSED".to_string() } else { format!("SCORES TEST FAILED: {fails:?}") });
    biq_core::game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
