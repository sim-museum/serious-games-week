// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{self, Game, Phase};
use biq_core::models::*;
use biq_ui::forms::{self, Act, Form};
use biq_ui::prefs;
use biq_ui::u11::{self, Layout9};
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

fn labels(win: &MainWindow) -> Vec<String> {
    win.get_fm_rows().iter().map(|r| r.label.to_string()).collect()
}

fn menu_has(win: &MainWindow, needle: &str) -> bool {
    let menus = win.get_menus();
    (0..menus.row_count()).filter_map(|i| menus.row_data(i)).any(|m| (0..m.items.row_count()).filter_map(|j| m.items.row_data(j)).any(|e| e.text.contains(needle)))
}

fn overlay_all(win: &MainWindow) -> String {
    use slint::Model;
    let t = win.get_overlay_text().to_string();
    if !t.is_empty() {
        return t;
    }
    win.get_overlay_rich().iter().map(|l| l.spans.iter().map(|s| s.text.to_string()).collect::<String>()).collect::<Vec<_>>().join("\n")
}

fn main() {
    let home = biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let real_home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/u11_shots"));
    std::fs::create_dir_all(&out).unwrap();
    let tmp = std::env::temp_dir().join(format!("biq_u11_forms_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let logdir = tmp.join("log");
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", &logdir);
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

    for m in [
        "Dealer and Vulnerability",
        "Set Board Number",
        "Load deal by number",
        "Convert hand code / PBN",
        "Remark: Edit",
        "Remark: View",
        "Auction and Played Tricks",
        "Export HTML",
        "Save configuration",
        "Retrieve configuration",
        "Check configuration",
        "Help Contents",
        "IMP conversion table",
        "Probabilities table",
        "Scoring reference",
        "Bridge for Programmers",
        "Pairs tournament",
        "Teams tournament",
        "Other ways to play",
    ] {
        check(menu_has(&win, m), &format!("the menus list \"{m}\""), &mut fails);
    }

    let (num, orig) = {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        (g.board.board_number, g.original.clone())
    };
    ctl.run_command(u11::C_DEALER_VUL);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "Dealer and Vulnerability", "Deal > Dealer and Vulnerability opens", &mut fails);
    shot("rust_dealer_vul.png");
    win.invoke_fm_toggled(find(&ctl, Act::U11(0, 1)));
    win.invoke_fm_toggled(find(&ctl, Act::U11(1, 2)));
    win.invoke_fm_btn(2);
    {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(!win.get_fm_open() && g.board.dealer == EAST && g.board.vul() == Vulnerability::EW, "OK: dealer East, vulnerability E-W", &mut fails);
        check(g.board.board_number == num && g.original == orig && g.board.auction.is_empty() && g.phase == Phase::Bidding, "same board number and cards, the auction reset", &mut fails);
        check(s.note.hint == "Dealer E, vul E-W \u{2014} auction reset.", &format!("status line: {}", s.note.hint), &mut fails);
    }

    ctl.run_command(u11::C_BOARD_NO);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "Set Board Number", "Deal > Set Board Number opens", &mut fails);
    shot("rust_board_number.png");
    win.invoke_fm_edited(find(&ctl, Act::U11(3, 0)) * 10, "0".into());
    win.invoke_fm_btn(2);
    check(win.get_fm_open() && win.get_fm_note().as_str().contains("1 to 9999"), "board number 0 is refused with a message", &mut fails);
    win.invoke_fm_edited(find(&ctl, Act::U11(3, 0)) * 10, "6".into());
    win.invoke_fm_btn(2);
    {
        let (d, v) = biq_ui::dealfile::dealer_vul(6);
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(!win.get_fm_open() && g.board.board_number == 6 && g.board.dealer == d && g.board.vul() == v && g.original == orig, "board 6: dealer and vulnerability by the 16-board rotation, same cards", &mut fails);
        check(s.note.hint == format!("Board 6 \u{2014} dealer {}, vul {}.", seat_to_char(d), v.value()), &format!("status line: {}", s.note.hint), &mut fails);
    }
    ctl.run_command(u11::C_BOARD_NO);
    win.invoke_fm_toggled(find(&ctl, Act::U11(2, 0)));
    win.invoke_fm_edited(find(&ctl, Act::U11(3, 0)) * 10, "9".into());
    win.invoke_fm_btn(2);
    {
        let (d, _) = biq_ui::dealfile::dealer_vul(6);
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        check(g.board.board_number == 9 && g.board.dealer == d, "rotation off: the number only is relabelled, dealer unchanged", &mut fails);
    }

    let n12345 = biq_core::pavlicek::format_deal_base72(12345);
    ctl.run_command(u11::C_LOAD_NUM);
    check(ctl.shared.lock().unwrap().entry.as_ref().map(|e| e.title.starts_with("Load a deal by number")).unwrap_or(false), "Deal > Load deal by number opens the deal entry", &mut fails);
    shot("rust_load_number.png");
    ctl.de_edited(&n12345);
    ctl.de_ok("5", &n12345);
    {
        let want = biq_core::pavlicek::number_to_deal(12345).unwrap();
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        let mut a: Vec<Vec<u8>> = (0..4).map(|i| g.original[i].iter().map(|c| c.code52()).collect()).collect();
        let mut b: Vec<Vec<u8>> = (0..4).map(|i| want[i].iter().map(|c| c.code52()).collect()).collect();
        a.iter_mut().for_each(|x| x.sort());
        b.iter_mut().for_each(|x| x.sort());
        check(g.board.board_number == 5 && a == b, "a deal id deals that deal as board 5", &mut fails);
    }
    ctl.run_command(u11::C_CONVERT);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "Convert Hand Code / PBN", "Deal > Convert hand code / PBN opens", &mut fails);
    win.invoke_fm_edited(find(&ctl, Act::U11(6, 0)) * 10, n12345.clone().into());
    win.invoke_fm_toggled(find(&ctl, Act::U11(8, 0)));
    let want_pbn = {
        let d = biq_core::pavlicek::number_to_deal(12345).unwrap();
        biq_ui::u11_text::hands_to_pbn(&[0, 1, 2, 3].map(|i| Hand { cards: d[i].clone() }))
    };
    {
        let s = ctl.shared.lock().unwrap();
        match &s.fm.active {
            Some(Form::U11(u11::Page::Convert { pbn, info, .. })) => {
                check(*pbn == want_pbn, "Code -> PBN gives the deal's PBN", &mut fails);
                check(info.iter().any(|l| l.starts_with("Total HCP: 40")) && info.iter().any(|l| l.starts_with("Pavlicek (base-72): ")), "the deal information lists the HCP and the code", &mut fails);
            }
            _ => check(false, "the convert page is still open", &mut fails),
        }
    }
    shot("rust_convert.png");
    win.invoke_fm_edited(find(&ctl, Act::U11(7, 0)) * 10, "N:AKQ.JT9.87.6543 QJT.876.543.AKQJ".into());
    win.invoke_fm_toggled(find(&ctl, Act::U11(8, 1)));
    check(win.get_fm_note().as_str().starts_with("Could not convert: Expected 4 hands"), "PBN -> Code on a short deal says so (PyQt: an exception)", &mut fails);
    win.invoke_fm_edited(find(&ctl, Act::U11(7, 0)) * 10, want_pbn.clone().into());
    win.invoke_fm_toggled(find(&ctl, Act::U11(8, 1)));
    {
        let s = ctl.shared.lock().unwrap();
        match &s.fm.active {
            Some(Form::U11(u11::Page::Convert { code, .. })) => check(*code == n12345, "PBN -> Code gives the code back", &mut fails),
            _ => check(false, "the convert page is open", &mut fails),
        }
    }
    win.invoke_fm_toggled(find(&ctl, Act::U11(8, 2)));
    {
        let want = biq_core::pavlicek::number_to_deal(12345).unwrap();
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        let sorted = |h: &Vec<Card>| {
            let mut v: Vec<u8> = h.iter().map(|c| c.code52()).collect();
            v.sort();
            v
        };
        check(!win.get_fm_open() && (0..4).all(|i| sorted(&g.original[i]) == sorted(&want[i])), "Load into table deals the converted deal", &mut fails);
    }

    ctl.run_command(u11::C_REMARK_VIEW);
    check(ctl.shared.lock().unwrap().note.status == "No remark for this deal", "View Remark with none: PyQt's status text", &mut fails);
    ctl.run_command(u11::C_REMARK_EDIT);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "Edit Remark", "View > Edit Remark opens", &mut fails);
    check(labels(&win).iter().any(|l| l == "End of play"), "the 'show at' moments are listed", &mut fails);
    win.invoke_fm_toggled(find(&ctl, Act::U11(4, 0)));
    win.invoke_fm_edited(find(&ctl, Act::U11(5, 0)) * 10, "Count the losers before the first call".into());
    shot("rust_remark.png");
    win.invoke_fm_btn(2);
    check(ctl.shared.lock().unwrap().note.status == "Remark saved", "OK: Remark saved", &mut fails);
    let remarks_file = paths::player_dir().join("remarks.txt");
    check(std::fs::read_to_string(&remarks_file).map(|t| t.contains("Count the losers") && t.contains("\t1001\t")).unwrap_or(false), "the remark is kept in ~/sgw/Bridge/remarks.txt with its moments", &mut fails);
    ctl.run_command(u11::C_REMARK_VIEW);
    check(win.get_overlay_open() && win.get_overlay_text().as_str().contains("Count the losers") && win.get_overlay_text().as_str().contains("Start of deal, End of play"), "View Remark shows the text and the moments", &mut fails);
    win.invoke_overlay_close();
    ctl.shared.lock().unwrap().fm.u11.last_stage = -1;
    ctl.show();
    check(win.get_overlay_open() && win.get_overlay_title().as_str().starts_with("Remark") && win.get_overlay_text().as_str().contains("Count the losers"), "the remark comes up at the start of the deal", &mut fails);
    win.invoke_overlay_close();
    ctl.show();
    check(!win.get_overlay_open(), "and only once", &mut fails);
    ctl.run_command(forms::C_PRINT);
    check(matches!(ctl.shared.lock().unwrap().fm.active.as_ref(), Some(Form::Print(p)) if p.o.remark), "Print Current Hand has the remark box ticked (PyQt asked for a method that does not exist)", &mut fails);
    win.invoke_fm_btn(0);
    {
        let m = u11::parse_remarks(&std::fs::read_to_string(&remarks_file).unwrap());
        check(m.len() == 1 && m.values().next().unwrap().at == [true, false, false, true], "the file parses back to the same remark", &mut fails);
    }

    ctl.run_command(u11::C_RECORD);
    check(win.get_overlay_open() && win.get_overlay_mono() && win.get_overlay_title().as_str() == "Record (current)" && overlay_all(&win).contains("(no calls yet)"), "Play > Auction and Played Tricks: the empty record", &mut fails);
    win.invoke_overlay_close();
    let overlay = |id: usize, title: &str, needles: &[&str], fails: &mut Vec<String>, name: &str| {
        ctl.run_command(id);
        let t = win.get_overlay_text().to_string();
        check(win.get_overlay_open() && win.get_overlay_title().as_str() == title && needles.iter().all(|n| t.contains(n)), &format!("{title} opens ({} lines)", t.lines().count()), fails);
        if !name.is_empty() {
            shot(name);
        }
        win.invoke_overlay_close();
    };
    overlay(u11::C_IMP, "IMP Conversion Table", &["International Match Points", "4000+", "Negative differences"], &mut fails, "rust_imp.png");
    overlay(u11::C_PROB, "Bridge Probabilities", &["Suit Break Probabilities", "3-2", "A Priori HCP Distribution", "3.9e-6%", "Common Finesse"], &mut fails, "rust_prob.png");
    overlay(u11::C_SCORING, "Scoring Reference", &["Trick Scores", "Undertricks", "5 down", "2200", "Grand slam bonus"], &mut fails, "rust_scoring.png");
    overlay(u11::C_HELP, "Help", &["Quick Help", "Bids: 1C-7N, P = pass"], &mut fails, "rust_help.png");
    overlay(u11::C_ROSETTA, "Bridge for Programmers", &["Rosetta Stone", "Python", "Rust"], &mut fails, "rust_rosetta.png");
    overlay(u11::C_CHECK_CFG, "Configuration Check", &["Bridge Configuration Summary", "Players:", "Cheating: none", "Suit Layout: SHDC"], &mut fails, "rust_check_config.png");

    ctl.run_command(u11::C_PAIRS);
    check(ctl.shared.lock().unwrap().mc.dialog.as_ref().map(|d| d.draft.scoring == biq_ui::matchctl::Scoring::Mp).unwrap_or(false), "Other ways to play > Pairs tournament opens Match control on matchpoints", &mut fails);
    ctl.mc_cancel();
    ctl.run_command(u11::C_TEAMS);
    check(ctl.shared.lock().unwrap().mc.dialog.as_ref().map(|d| d.draft.scoring == biq_ui::matchctl::Scoring::Imp).unwrap_or(false), "Teams tournament opens it on IMPs", &mut fails);
    ctl.mc_cancel();

    ctl.prefs_change(&[("legacy_colors", "true".into()), ("card_style", "symbol".into())]);
    ctl.run_command(u11::C_SAVE_CFG);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "Save Configuration", "File > Save configuration opens", &mut fails);
    win.invoke_fm_edited(find(&ctl, Act::U11(9, 0)) * 10, "Test one/..".into());
    shot("rust_save_config.png");
    win.invoke_fm_btn(2);
    let cfg_file = u11::config_dir().join("Test one...toml");
    let cfg_file = if cfg_file.exists() { cfg_file } else { u11::config_dir().join("Test one.toml") };
    check(cfg_file.exists() && cfg_file.starts_with(paths::player_dir()), "the configuration is a file under ~/sgw/Bridge/Configurations (the name is cleaned)", &mut fails);
    let text = std::fs::read_to_string(&cfg_file).unwrap_or_default();
    check(text.contains("[prefs]") && text.contains("legacy_colors = true") && text.contains("card_style = \"symbol\"") && text.contains("[match]"), "it holds [prefs] and [match]", &mut fails);
    ctl.prefs_change(&[("legacy_colors", "false".into()), ("card_style", "graphical".into())]);
    ctl.run_command(u11::C_RETRIEVE_CFG);
    check(win.get_fm_open() && labels(&win).iter().any(|l| l == "Test one"), "File > Retrieve configuration lists it", &mut fails);
    shot("rust_retrieve_config.png");
    win.invoke_fm_btn(2);
    {
        let s = ctl.shared.lock().unwrap();
        check(!win.get_fm_open() && s.settings.legacy_colors && s.pf.extra.card_style == 1, "Retrieve puts the saved settings back", &mut fails);
        check(prefs::saved_pairs().get("card_style").map(|v| v == "symbol").unwrap_or(false), "and keeps them in bridge.toml (the one settings writer)", &mut fails);
    }
    ctl.prefs_change(&[("legacy_colors", "false".into()), ("card_style", "graphical".into())]);

    ctl.open_prefs();
    {
        let s = ctl.shared.lock().unwrap();
        let rows: Vec<String> = prefs::rows(&s).iter().map(|r| r.label.to_string()).collect();
        for want in ["Card style", "Suit order in a hand", "When your computer partner declares, turn the table", "Highlight playable cards", "Show played cards", "Log format", "Log folder", "Write the deal code in the logs"] {
            check(rows.iter().any(|r| r.starts_with(want)), &format!("Preferences has \"{want}\""), &mut fails);
        }
    }
    shot("rust_prefs_u11.png");
    ctl.pf_close();
    let cards: Vec<Card> = [(SPADES, 0u8), (SPADES, 5), (HEARTS, 1), (DIAMONDS, 2), (CLUBS, 3), (CLUBS, 7)].iter().map(|(s, r)| Card::new(*s, *r)).collect();
    let deck = biq_ui::deck::Deck::default();
    let suits_of = |cs: &Vec<biq_ui::CardV>| cs.iter().map(|c| c.suit.to_string()).collect::<Vec<_>>();
    let (v0, _) = view::row_hand(&deck, &cards, &|_| true, None, &|_| Default::default());
    check(suits_of(&v0) == ["\u{2660}", "\u{2660}", "\u{2665}", "\u{2666}", "\u{2663}", "\u{2663}"] && v0.iter().all(|c| c.hl), "default: suits S H D C, playable cards framed", &mut fails);
    ctl.prefs_change(&[("suit_order", "SHCD".into()), ("highlight", "false".into()), ("card_style", "text".into())]);
    let (v1, _) = view::row_hand(&deck, &cards, &|_| true, None, &|_| Default::default());
    check(suits_of(&v1) == ["S", "S", "H", "C", "C", "D"], "SHCD order and text cards: S S H C C D", &mut fails);
    check(v1.iter().all(|c| c.legal && !c.hl && !c.has_img), "highlight off: still playable, no frame", &mut fails);
    ctl.show();
    shot("rust_cards_text_shcd.png");
    ctl.prefs_change(&[("card_style", "symbol".into()), ("suit_order", "SHDC".into()), ("highlight", "true".into())]);
    let (v2, _) = view::row_hand(&deck, &cards, &|_| true, None, &|_| Default::default());
    check(suits_of(&v2)[0] == "\u{2660}" && v2.iter().all(|c| !c.has_img), "symbol cards: drawn faces with the suit symbol", &mut fails);
    ctl.show();
    shot("rust_cards_symbol.png");
    ctl.prefs_change(&[("card_style", "graphical".into())]);
    check(prefs::saved_pairs().get("card_style").is_none(), "the starting values are not saved (only the changes)", &mut fails);

    {
        let mut g = {
            let s = ctl.shared.lock().unwrap();
            Game::new_board(s.env.as_ref().unwrap(), 1).unwrap()
        };
        g.seat_person(SOUTH, true);
        while g.board.dealer != NORTH && g.phase == Phase::Bidding && g.to_act != NORTH {
            g.call(game::pass()).unwrap();
        }
        g.call(game::level_bid(1, NOTRUMP)).unwrap();
        for _ in 0..3 {
            g.call(game::pass()).unwrap();
        }
        check(g.phase == Phase::Play && g.contract.map(|c| c.declarer) == Some(NORTH), "a board where North declares 1NT", &mut fails);
        let mut g2 = g.clone();
        u11::turn_for_declarer(&mut g2, false);
        check(g2.human == SOUTH, "setting off: the table stays", &mut fails);
        u11::turn_for_declarer(&mut g, true);
        check(g.human == NORTH && view::screen_pos(g.human, NORTH) == 2 && g.human_plays(NORTH) && g.human_plays(SOUTH), "setting on: North at the bottom, the person plays both hands as declarer", &mut fails);
        {
            let env = ctl.shared.lock().unwrap().env.clone().unwrap();
            let lead = g.legal_plays()[0];
            g.play(lead, &game::engine_score(&env)).unwrap();
            let mut s = ctl.shared.lock().unwrap();
            s.game = Some(g.clone());
        }
        ctl.show();
        check(win.get_letter_bottom().as_str() == "N" && win.get_south().row_count() > 0, "the window draws North at the bottom", &mut fails);
        let filled = |w: &MainWindow| w.get_trick().iter().filter(|t| t.filled).count();
        check(filled(&win) == 1, "the opening lead is on the felt", &mut fails);
        ctl.prefs_change(&[("show_played", "false".into())]);
        check(filled(&win) == 0, "Show played cards off: the felt stays empty", &mut fails);
        ctl.prefs_change(&[("show_played", "true".into())]);
        check(filled(&win) == 1, "and on again", &mut fails);
        shot("rust_swap_north.png");
    }

    let custom = tmp.join("mylogs");
    ctl.prefs_change(&[("log_format", "sgw".into()), ("pav_numbers", "false".into()), ("log_dir", custom.to_string_lossy().to_string())]);
    ctl.new_deal();
    win.invoke_autoplay();
    for attempt in 0..8 {
        let c2 = ctl.clone();
        let ok = wait_until(Duration::from_secs(1500), move || {
            let s = c2.shared.lock().unwrap();
            s.game.as_ref().map(|g| g.phase == Phase::Done).unwrap_or(false) && s.after.dd.is_some() && s.after.steps.is_some()
        });
        check(ok, "a board played to the end (autoplay)", &mut fails);
        let has_contract = ctl.shared.lock().unwrap().game.as_ref().map(|g| g.contract.is_some()).unwrap_or(false);
        if !ok || has_contract || attempt == 7 {
            break;
        }
        ctl.new_deal();
        win.invoke_autoplay();
    }
    win.invoke_overlay_close();
    ctl.run_command(u11::C_RECORD);
    let rec = overlay_all(&win);
    check(rec.contains("Played tricks") && rec.lines().filter(|l| l.contains('*') && !l.contains("= the card")).count() == 13 && rec.lines().any(|l| l.starts_with("13 ")), "Record of a finished board: the auction and 13 tricks with their winners", &mut fails);
    shot("rust_record.png");
    win.invoke_overlay_close();
    ctl.run_command(u11::C_EXPORT);
    {
        let dir = paths::player_dir().join("Export");
        let f = dir.join("export-001.html");
        let html = std::fs::read_to_string(&f).unwrap_or_default();
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        let every_card = g.original.iter().flatten().all(|c| html.contains(&format!("{}", rank_to_char(c.rank)))) && !html.contains("(hidden)");
        check(f.exists() && html.contains(&format!("<h1>Board {}</h1>", g.board.board_number)) && html.contains("<h2>Play</h2>") && every_card && s.note.status.starts_with("Exported: "), "Export HTML wrote export-001.html with the whole deal, auction and play", &mut fails);
        let hands_html = html.matches("<div><span style").count();
        check(hands_html == 16, &format!("four hands of four suit lines ({hands_html}) although every card was played"), &mut fails);
    }
    {
        let bdls: Vec<PathBuf> = std::fs::read_dir(&custom).map(|rd| rd.flatten().map(|e| e.path()).collect()).unwrap_or_default();
        let bdl = bdls.iter().find(|p| p.extension().map(|e| e == "sgw").unwrap_or(false));
        let pbn = bdls.iter().any(|p| p.extension().map(|e| e == "pbn").unwrap_or(false));
        let has_contract = ctl.shared.lock().unwrap().game.as_ref().map(|g| g.contract.is_some()).unwrap_or(false);
        let text = bdl.and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        check(bdl.is_some() && !logdir.exists() || !has_contract, "the log went to the folder chosen in Preferences", &mut fails);
        check(!has_contract || (text.contains("  Deal code: -\n") && !pbn), ".sgw only, no deal code: no .pbn file and '-' for the deal", &mut fails);
    }

    win.window().set_size(slint::LogicalSize::new(1234.0, 777.0));
    ctl.save_layout(&win);
    check(u11::load_layout() == Some(Layout9 { width: 1234, height: 777, analysis: false }), "the window size is kept in [layout] of bridge.toml", &mut fails);
    win.window().set_size(slint::LogicalSize::new(1100.0, 720.0));
    let got = ctl.restore_layout(&win);
    let sz = win.window().size().to_logical(win.window().scale_factor());
    check(got.is_some() && sz.width.round() as u32 == 1234 && sz.height.round() as u32 == 777, "restore puts the window back at that size", &mut fails);
    check(u11::parse_layout("[layout]\nwidth = 10\nheight = 10\n").is_none() && u11::parse_layout("").is_none(), "a silly or missing size is not taken", &mut fails);
    check(std::fs::read_to_string(biq_ui::matchctl::settings_file().unwrap()).map(|t| t.contains("[prefs]") && t.contains("[layout]")).unwrap_or(false), "[layout] shares bridge.toml with [prefs] (one writer)", &mut fails);
    let _ = home;

    ctl.shutdown();
    println!("{} failures", fails.len());
    for f in &fails {
        println!("  FAIL {f}");
    }
    game::exit_clean(if fails.is_empty() { 0 } else { 1 });
}
