// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_sgwplay::lobby::LobbyModel;
use poker_ui::App;
use slint::{ComponentHandle, Model};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

fn home() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("pui_tablesize_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    unsafe {
        iq_common::test_support::isolate_home(&dir);
        std::env::set_var("XDG_CONFIG_HOME", dir.join(".config"));
        std::env::set_var("XDG_DATA_HOME", dir.join(".local/share"));
        std::env::set_var("SGW_PLAYER_DIR", dir.join("player"));
        std::env::set_var("SGW_OFF", "1");
        std::env::set_var("SGW_LLM", "none");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("POKER_NO_OPEN", "1");
        std::env::set_var("POKERIQ_SEED", "7");
    }
    dir
}

fn out_dir(home: &Path) -> PathBuf {
    let d = std::env::var_os("POKER_1215_SHOTS").map(PathBuf::from).unwrap_or_else(|| home.join("shots"));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn join(a: &mut App, port: u16, name: &str, colour: usize) {
    a.think_ms = 0;
    a.lan_beacon = false;
    a.open_lobby(Some("join"));
    a.lobby.as_mut().unwrap().without_setup();
    let l = a.lobby.as_mut().unwrap();
    l.set_address(&format!("127.0.0.1:{port}"));
    l.set_join_name(name);
    l.set_join_colour(colour);
    a.lobby_finish();
}

fn pdf_text(home: &Path, shots: &Path, picture: &str) -> String {
    let d = home.join("player").join("Poker");
    let mut v: Vec<PathBuf> = std::fs::read_dir(&d).unwrap().filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|x| x == "pdf")).collect();
    v.sort_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());
    let pdf = v.last().expect("a match PDF").clone();
    let out = std::process::Command::new("pdftotext").args(["-layout"]).arg(&pdf).arg("-").output().expect("pdftotext");
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let pages: Vec<&str> = text.split('\u{c}').collect();
    if let Some(p) = pages.iter().position(|p| p.contains("how strong the hand was")) {
        let prefix = shots.join(picture);
        let _ = std::process::Command::new("pdftoppm").args(["-png", "-r", "110", "-singlefile", "-f", &(p + 1).to_string(), "-l", &(p + 1).to_string()]).arg(&pdf).arg(&prefix).status();
        eprintln!("picture: {}.png (page {} of {})", prefix.display(), p + 1, pdf.display());
    }
    text
}

#[test]
fn smaller_tables_and_the_confidence_gap() {
    let dir = home();
    let shots = out_dir(&dir);
    let (w, h) = (1800u32, 1100u32);
    let sw = poker_ui::shot::install(w, h);
    let shot = |name: &str| {
        let p = shots.join(name);
        poker_ui::shot::render_png(&sw, w, h, p.to_str().unwrap()).unwrap();
        eprintln!("picture: {}", p.display());
    };

    assert_eq!(poker_ui::place_seats(2), vec![0, -1, -1, 1, -1, -1]);
    assert_eq!(poker_ui::place_seats(3), vec![0, -1, 1, -1, 2, -1]);
    assert_eq!(poker_ui::place_seats(4), vec![0, -1, 1, 2, -1, 3]);
    assert_eq!(poker_ui::place_seats(5), vec![0, 1, 2, 3, 4, -1]);
    assert_eq!(poker_ui::place_seats(6), vec![0, 1, 2, 3, 4, 5]);

    {
        let mut m = LobbyModel::new(poker_ui::hubapp::rules(), None, "", vec![], 1);
        m.set_mode_key("host");
        m.set_others(3);
        assert_eq!((m.computers(), m.table_seats()), (2, 6), "{}", m.table_text());
        m.set_computers(0);
        assert_eq!(m.table_text(), "At the table: 4 seats, no computer players");
        assert!(m.stops().contains(&iq_sgwplay::lobby::Focus::Table));
        let p = m.plan.seated();
        assert_eq!(p.seats.len(), 4);
        assert!(p.seats.iter().all(|s| s.kind != "ai"));
        assert_eq!(p.seats.iter().map(|s| s.index).collect::<Vec<_>>(), vec![0, 1, 2, 3]);
        let back = iq_sgwplay::seats::Plan::from_json(&m.plan.to_json()).unwrap();
        assert_eq!(back.computers, 0);
        assert_eq!(back.seated().seats.len(), 4);
        m.set_others(1);
        m.step_table(-1);
        assert_eq!((m.computers(), m.table_seats()), (0, 2), "{}", m.table_text());
        let mut s = LobbyModel::new(poker_ui::hubapp::rules(), Some(iq_sgwplay::seats::default_plan(&poker_ui::hubapp::rules())), "", vec![], 1).into_solo();
        for _ in 0..8 {
            s.step_table(-1);
        }
        assert_eq!((s.computers(), s.table_seats()), (1, 2), "single player keeps one computer player: {}", s.table_text());
        assert_eq!(s.table_text(), "At the table: 2 seats, 1 computer player");
        let v = s.view();
        assert_eq!(v.rows.iter().filter(|r| r.who == "Nobody (empty seat)").count(), 4, "{:?}", v.rows.iter().map(|r| r.who.clone()).collect::<Vec<_>>());
        let r = iq_sgwplay::seats::Rules::new("go", "Go", &["Black", "White"], 47830);
        assert_eq!(LobbyModel::new(r, None, "", vec![], 1).table_text(), "");
    }

    {
        let mut d = poker::settings::PokerSettings::default();
        assert!(!d.to_toml().contains("table_seats"), "the default table writes nothing new");
        d.table_seats = 2;
        assert_eq!(poker::settings::PokerSettings::from_toml(&d.to_toml()).table_seats, 2);
    }

    let (win, st) = poker_ui::build_seeded(20261215);
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().unwrap();
    {
        let mut a = st.borrow_mut();
        a.think_ms = 0;
        a.open_prefs();
        assert_eq!(a.prefs_table, 6);
        a.prefs_table = 2;
        a.prefs_save();
        assert_eq!(a.table_n(), 2, "{}", a.message);
    }
    let mut hands = 0;
    let mut gaps_seen = (0, 0);
    while hands < 6 && (gaps_seen.0 == 0 || gaps_seen.1 == 0 || hands < 2) {
        hands += 1;
        {
            let mut a = st.borrow_mut();
            a.new_hand();
            assert!(a.in_hand, "hand {hands} not dealt: {}", a.message);
            let dealt: Vec<usize> = (0..6).filter(|&i| a.window().g.players[i].hand.len() >= 2).collect();
            assert_eq!(dealt, vec![0, 1], "hand {hands}: only the two seats at the table are dealt");
            let mut calls: VecDeque<String> = std::iter::repeat("c".to_string()).take(80).collect();
            a.play_script(&mut calls);
        }
        poker_ui::sync(&win, &st);
        let ps: Vec<i32> = win.get_place_seat().iter().collect();
        assert_eq!(ps, vec![0, -1, -1, 1, -1, -1]);
        st.borrow_mut().summary_open = true;
        win.set_summary_stats(true);
        poker_ui::sync(&win, &st);
        for s in win.get_summary().iter() {
            for r in s.rows.iter() {
                if !r.shown {
                    continue;
                }
                assert!(r.bar >= 0.0 && r.share > 0.0, "{} {}: no dot or tick", s.title, r.name);
                let want = 1.0 / s.rows.iter().filter(|r| r.shown).count() as f32;
                assert!((r.share - want).abs() < 1e-6, "{} {}: tick {} not a random hand's share {want}", s.title, r.name, r.share);
                if r.ring >= 0.0 {
                    let lean = poker::confidence::lean(r.bar as f64, r.ring as f64).code();
                    assert_eq!(r.lean, lean);
                    assert!(!r.lean_text.is_empty() && r.nums.starts_with("really "));
                    match lean {
                        1 => gaps_seen.0 += 1,
                        2 => gaps_seen.1 += 1,
                        _ => {}
                    }
                }
                let want_trend = match s.title.as_str() {
                    "Flop" => 1,
                    "Turn" => 2,
                    "River" => 3,
                    _ => 0,
                };
                assert!(r.trend.row_count() <= want_trend, "{} {}: {} trend steps", s.title, r.name, r.trend.row_count());
            }
        }
        if hands == 1 {
            st.borrow_mut().summary_open = false;
            win.set_summary_stats(false);
            poker_ui::sync(&win, &st);
            shot("headsup_table.png");
            st.borrow_mut().summary_open = true;
            win.set_summary_stats(true);
            poker_ui::sync(&win, &st);
        }
        if s_has_flop(&win) && !shots.join("headsup_stats.png").exists() {
            shot("headsup_stats.png");
            st.borrow_mut().stats_resize(4);
            poker_ui::sync(&win, &st);
            shot("headsup_stats_text_larger.png");
            st.borrow_mut().stats_resize(-4);
        }
        st.borrow_mut().summary_open = false;
        win.set_summary_stats(false);
        poker_ui::sync(&win, &st);
    }
    eprintln!("heads-up: {hands} hands; over-confident lines {}, under-confident {}", gaps_seen.0, gaps_seen.1);
    {
        let mut a = st.borrow_mut();
        let names: Vec<String> = a.window().g.players.iter().map(|p| p.name.clone()).collect();
        assert!(a.save_match_pdf(), "{}", a.message);
        let text = pdf_text(&dir, &shots, "headsup_match_pdf");
        assert!(text.contains(&names[0]) && text.contains(&names[1]), "the PDF names both players");
        for n in &names[2..] {
            assert!(!text.contains(n.as_str()), "the PDF names {n}, who never sat at the heads-up table");
        }
        assert!(text.contains("how strong the hand was"), "the PDF's gap lines");
    }

    {
        let mut a = st.borrow_mut();
        a.new_game();
        a.set_table_seats(3);
        assert_eq!(a.table_n(), 3, "{}", a.message);
    }
    let t0 = Instant::now();
    let mut watched = std::collections::BTreeSet::new();
    let mut hands = 0;
    while watched.len() < 2 {
        hands += 1;
        assert!(hands <= 15, "in 15 hands the two computer players never went to the flop and turn after the player folded");
        st.borrow_mut().new_hand();
        assert_eq!((0..6).filter(|&i| st.borrow().window().g.players[i].hand.len() >= 2).count(), 3, "a table of three is dealt three hands");
        while st.borrow().in_hand {
            assert!(t0.elapsed() < Duration::from_secs(120), "watching stuck");
            if st.borrow().hero_turn() {
                st.borrow_mut().fold();
            }
            let board = st.borrow().snap.board.len();
            if st.borrow().spectating() && board >= 3 && !watched.contains(&board) {
                poker_ui::sync(&win, &st);
                assert_eq!(win.get_place_seat().iter().collect::<Vec<i32>>(), vec![0, -1, 1, -1, 2, -1]);
                let rows: Vec<_> = win.get_stat_rows().iter().collect();
                if rows.len() == 2 {
                    assert!(rows.iter().all(|r| r.cg && r.truth >= 0.0 && (r.share - 0.5).abs() < 1e-6), "{rows:?}");
                    assert!(rows.iter().all(|r| r.trend.row_count() >= 1), "the trend so far: {rows:?}");
                    shot(&format!("watching_three_{board}.png"));
                    watched.insert(board);
                }
            }
            if st.borrow().bot_turn() {
                st.borrow_mut().bot_go();
            }
        }
    }
    eprintln!("watching: {hands} hands, streets {watched:?}");
    drop(win);
    drop(st);

    let host = Rc::new(RefCell::new(App::new(41)));
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    {
        let mut a = host.borrow_mut();
        a.think_ms = 0;
        a.lan_beacon = false;
        a.open_lobby(Some("host"));
        a.lobby.as_mut().unwrap().without_setup();
        let l = a.lobby.as_mut().unwrap();
        l.set_port(&port.to_string());
        l.set_name(0, "Ann");
        l.set_colour(0, 0);
        l.set_others(3);
        l.set_computers(0);
        assert_eq!(l.table_seats(), 4, "{}", l.table_text());
        a.lobby_finish();
        assert!(a.sess_server_running(), "{}", a.message);
        assert_eq!(a.sess_server_seats(), 4);
        assert_eq!(a.table_n(), 4);
    }
    let port = host.borrow().sess_server_port();
    let (win, gus) = poker_ui::build_seeded(42);
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().unwrap();
    let gil = Rc::new(RefCell::new(App::new(43)));
    let guy = Rc::new(RefCell::new(App::new(44)));
    let pump = |n: usize| {
        for _ in 0..n {
            host.borrow_mut().pump_net();
            gus.borrow_mut().pump_net();
            gil.borrow_mut().pump_net();
            guy.borrow_mut().pump_net();
            std::thread::sleep(Duration::from_millis(2));
        }
    };
    let t0 = Instant::now();
    for (g, name, colour) in [(&gus, "Gus", 1), (&gil, "Gil", 2), (&guy, "Guy", 3)] {
        join(&mut g.borrow_mut(), port, name, colour);
        while !g.borrow().is_guest() {
            pump(1);
            assert!(t0.elapsed() < Duration::from_secs(60), "{name} never seated: {}", g.borrow().message);
        }
        pump(10);
    }
    pump(30);
    let apps = [&host, &gus, &gil, &guy];
    let mut folds = 0;
    let mut watched = false;
    for hand in 1..=3 {
        let t1 = Instant::now();
        while !apps.iter().all(|a| a.borrow().in_hand && a.borrow().snap.dealt) {
            assert!(t1.elapsed() < Duration::from_secs(60), "hand {hand} not dealt: {}", host.borrow().message);
            pump(1);
            for a in apps {
                if a.borrow().new_hand_enabled() {
                    a.borrow_mut().new_hand();
                }
            }
        }
        pump(20);
        {
            let hw = host.borrow();
            let dealt: Vec<usize> = (0..6).filter(|&i| hw.window().g.players[i].hand.len() >= 2).collect();
            assert_eq!(dealt, vec![0, 1, 2, 3], "hand {hand}: the four people are dealt in, nobody else");
        }
        let mut names: Option<Vec<String>> = None;
        for (who, a) in [("Ann", &host), ("Gus", &gus), ("Gil", &gil), ("Guy", &guy)] {
            poker_ui::sync(&win, a);
            assert_eq!(a.borrow().table_n(), 4, "{who}");
            assert_eq!(win.get_place_seat().iter().collect::<Vec<i32>>(), vec![0, -1, 1, 2, -1, 3], "{who}");
            let n: Vec<String> = win.get_seats().iter().take(4).map(|s| s.name.to_string()).collect();
            let mut sorted = n.clone();
            sorted.sort();
            assert_eq!(sorted, vec!["Ann", "Gil", "Gus", "Guy"], "{who}: the four people at the table");
            match &names {
                None => names = Some(n),
                Some(m) => assert_eq!(&n, m, "{who} lays the table out differently"),
            }
            if hand == 1 {
                shot(&format!("four_{}_table.png", who.to_lowercase()));
            }
        }
        loop {
            assert!(t0.elapsed() < Duration::from_secs(400), "stuck: {}", host.borrow().message);
            pump(1);
            assert!(!host.borrow().bot_turn(), "a computer player's turn at a table of people");
            for (k, a) in apps.iter().enumerate() {
                let mut x = a.borrow_mut();
                if x.hero_turn() {
                    if k == 1 && hand == 2 && x.snap.to_call(poker_ui::session::HERO) > 0 {
                        x.fold();
                        folds += 1;
                    } else {
                        x.primary();
                    }
                }
            }
            if !host.borrow().in_hand {
                break;
            }
            if hand == 2 && !watched && gus.borrow().spectating() && gus.borrow().snap.board.len() >= 3 {
                pump(10);
                poker_ui::sync(&win, &gus);
                let rows: Vec<_> = win.get_stat_rows().iter().collect();
                if !rows.is_empty() {
                    assert!(rows.iter().all(|r| r.cg), "the watching screen draws gap lines: {rows:?}");
                    assert!(rows.iter().all(|r| r.name.as_str() != "Gus"), "the folded player has no line");
                    assert!(rows.iter().all(|r| r.truth >= 0.0 && r.tell.as_str() != "still in: cards not shown"), "{rows:?}");
                    shot("four_gus_watching.png");
                    watched = true;
                }
            }
        }
        pump(30);
        if hand == 1 {
            for (who, a) in [("gil", &gil), ("ann", &host)] {
                a.borrow_mut().summary_open = true;
                win.set_summary_stats(true);
                poker_ui::sync(&win, a);
                let shown: usize = win.get_summary().iter().map(|s| s.rows.iter().filter(|r| r.shown).count()).max().unwrap_or(0);
                assert!(shown <= 4 && shown >= 2, "{who}: {shown} lines on a street");
                assert!(win.get_summary().iter().all(|s| s.rows.iter().all(|r| !r.shown || !["Ann", "Gil", "Guy", "Gus"].iter().all(|n| *n != r.name.as_str()))), "{who}: a line for somebody not at the table");
                shot(&format!("four_{who}_stats.png"));
                a.borrow_mut().summary_open = false;
                win.set_summary_stats(false);
                poker_ui::sync(&win, a);
            }
        }
    }
    eprintln!("four people: 3 hands; Gus folded {folds} time(s); watched: {watched}");
    assert_eq!(folds, 1, "Gus folded in hand 2");
    for (who, a) in [("Gus", &gus), ("Ann", &host)] {
        let mut x = a.borrow_mut();
        let stats = poker::match_report::match_stats(&x.match_pdf.rec.hands);
        let mut names: Vec<String> = stats.iter().map(|p| p.name.clone()).collect();
        names.sort();
        assert_eq!(names, vec!["Ann", "Gil", "Gus", "Guy"], "{who}'s match stats");
        assert!(x.save_match_pdf(), "{who}: {}", x.message);
    }
    let text = pdf_text(&dir, &shots, "four_match_pdf");
    for n in ["Ann", "Gil", "Guy", "Gus"] {
        assert!(text.contains(n), "the PDF names {n}");
    }
    for a in apps {
        a.borrow_mut().leave_network();
    }
}

fn s_has_flop(win: &poker_ui::MainWindow) -> bool {
    win.get_summary().iter().any(|s| s.title.as_str() == "Flop" && s.rows.iter().filter(|r| r.shown).count() >= 2)
}
