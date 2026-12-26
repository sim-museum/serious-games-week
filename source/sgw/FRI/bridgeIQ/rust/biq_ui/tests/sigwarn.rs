// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::bidder::reason_text::bid_from_str;
use biq_core::game::{self, Game, Phase};
use biq_core::models::*;
use biq_ui::prefs::{Item, ITEMS};
use biq_ui::{altkeys, headless, padlayer, paths, Ctl, MainWindow, PadPtr};
use iq_sgwplay::pads::SharedPads;
use slint::{ComponentHandle, Model};
use std::time::Instant;

fn check(ok: bool, what: &str, fails: &mut Vec<String>) {
    println!("{} {}", if ok { "ok  " } else { "FAIL" }, what);
    if !ok {
        fails.push(what.to_string());
    }
}

const DEAL: [&str; 4] = ["96.AQJT5.K74.863", "KQ5.973.QT92.K75", "843.K82.J865.QT9", "AJT72.64.A3.AJ42"];

fn position() -> Game {
    let mut board = BoardState { board_number: 1, dealer: WEST, vulnerability: Some(Vulnerability::None), ..Default::default() };
    for (i, h) in DEAL.iter().enumerate() {
        board.hands[i] = Hand::from_pbn(h);
    }
    let mut g = Game::from_board(board);
    for c in ["4S", "P", "P", "P"] {
        g.call(bid_from_str(c).unwrap()).unwrap();
    }
    assert_eq!(g.phase, Phase::Play);
    let score = |_: &Contract, _: i32, _: bool| 0i64;
    for c in ["HA", "H3"] {
        g.play(Card::from_str(c).unwrap(), &score).unwrap();
    }
    assert_eq!(g.to_act, SOUTH);
    g
}

fn install(ctl: &Ctl) {
    {
        let mut s = ctl.shared.lock().unwrap();
        s.reset_board();
        s.settings.signalling = true;
        s.settings.apply_process();
        s.pf.extra.carding_ns = 1;
        s.game = Some(position());
    }
    ctl.show();
}

fn main() {
    biq_ui::testenv::isolate();
    let tmp = std::env::temp_dir().join(format!("biq_sigwarn_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_LOG_DIR", tmp.join("log"));
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("BIQ_SIGNAL_WARN", "1");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let shots = std::env::var("BIQ_TEST_SHOTS").ok().map(std::path::PathBuf::from);
    let size = (1400u32, 860u32);
    let adapter = headless::install(size.0, size.1);
    let win = MainWindow::new().expect("window");
    win.show().expect("show");
    let pads = SharedPads::new();
    pads.plug("p1", "Pad one");
    biq_ui::pad::set_source(Box::new(pads.clone()));
    let ctl = Ctl::new(&win, paths::find_env(), 5);
    ctl.set_seating(SOUTH, true);
    ctl.pad_attach("p1");
    win.window().dispatch_event(slint::platform::WindowEvent::WindowActiveChanged(true));
    let mut f: Vec<String> = vec![];
    let press = |name: &str| {
        pads.press("p1", name);
        ctl.pad_tick(Instant::now());
    };
    let ptr = || win.global::<PadPtr>().get_ptr();
    let shot = |name: &str| {
        if let Some(d) = &shots {
            let _ = std::fs::create_dir_all(d);
            let _ = headless::render_png(&adapter, size.0, size.1, &d.join(format!("sigwarn_{name}.png")));
        }
    };
    let state = || {
        let s = ctl.shared.lock().unwrap();
        let g = s.game.as_ref().unwrap();
        let n = g.board.current_trick.as_ref().map_or(0, |t| t.cards.len());
        let h2 = g.board.hand(SOUTH).unwrap().cards.contains(&Card::from_str("H2").unwrap());
        (n, g.to_act == SOUTH, h2)
    };
    let h2 = Card::from_str("H2").unwrap().code52();
    let keys = || {
        let m = win.get_pad_keys();
        (0..m.row_count()).filter_map(|i| m.row_data(i)).map(|k| format!("{} {}", k.key, k.text)).collect::<Vec<_>>()
    };

    install(&ctl);
    check(state() == (2, true, true), "South to play to trick 1, two cards in the trick", &mut f);
    ctl.human_card(h2);
    check(win.get_bl_open(), "the 2 of hearts under partner's ace (holding the king) raises the box", &mut f);
    check(state() == (2, true, true), "the card is held: nothing played", &mut f);
    let text = win.get_bl_text().to_string();
    println!("     box: {} | {}", win.get_bl_title(), text.replace('\n', " / "));
    check(win.get_bl_title().as_str() == biq_ui::sigwarn::TITLE, "the box's title", &mut f);
    check(text.contains("2 of hearts") && text.contains("do not want") && text.contains("the king") && text.contains("8 of hearts"), "the box says what the card tells partner and what the hand says", &mut f);
    check(win.get_bl_btn0().as_str() == "Play it anyway" && win.get_bl_btn2().as_str() == "Choose another card" && !win.get_bl_sim(), "the two buttons", &mut f);
    check(ptr() == 602, &format!("the pad frame starts on Choose another card ({})", ptr()), &mut f);
    let k = keys();
    check(k.iter().any(|x| x.contains("A press Choose another card")) && k.iter().any(|x| x.contains("B Choose another card")), &format!("the key bar names the buttons ({k:?})"), &mut f);
    shot("box");
    altkeys::refresh(&win, &ctl.menu_bar());
    let e = altkeys::current();
    let mut letters: Vec<char> = e.iter().map(|x| x.letter).collect();
    let n = letters.len();
    letters.sort();
    letters.dedup();
    check(letters.len() == n, &format!("the {n} Alt letters are unique"), &mut f);
    for l in [biq_ui::sigwarn::PLAY, biq_ui::sigwarn::OTHER] {
        let x = e.iter().find(|x| x.label == l);
        check(x.is_some() && !altkeys::letter(l).is_empty(), &format!("{l:?} has an Alt letter ({:?})", x.map(|x| x.letter)), &mut f);
    }
    let pts = padlayer::grid_points_of(&win, &ctl.shared.lock().unwrap());
    let bad = iq_pad::grid::unreachable(&pts, padlayer::window_rect(&win));
    let labels: Vec<String> = pts.iter().map(|p| p.label.clone()).collect();
    check(labels.iter().any(|l| l == "Play it anyway") && labels.iter().any(|l| l == "Choose another card") && bad.is_empty(), &format!("the point grid reaches both buttons ({labels:?}, unreachable {bad:?})"), &mut f);

    press("b");
    check(!win.get_bl_open() && state() == (2, true, true), "pad B: Choose another card closes the box, the trick unchanged", &mut f);
    ctl.human_card(h2);
    check(win.get_bl_open() && state() == (2, true, true), "the same card again: the box again", &mut f);
    check(ptr() == 602, &format!("the frame starts on Choose another card ({})", ptr()), &mut f);
    press("a");
    check(!win.get_bl_open() && state() == (2, true, true), "A on Choose another card: closed, the trick unchanged", &mut f);
    ctl.human_card(h2);
    check(win.get_bl_open() && ptr() == 602, "the box again, the frame on Choose another card", &mut f);
    press("left");
    check(ptr() == 600, &format!("d-pad left: Play it anyway (the greyed middle button skipped; frame {})", ptr()), &mut f);
    press("a");
    let (_, _, still) = state();
    check(!win.get_bl_open() && !still, "A on Play it anyway: the 2 of hearts is played", &mut f);
    check(win.get_bl_btn0().as_str() == "Hint" && win.get_bl_btn2().as_str() == "" && win.get_bl_tick().is_empty(), "the box's buttons are the blunder check's again (no tick)", &mut f);

    let key = |t: &str| win.invoke_key(t.into(), false, false, false, false, false, win.get_typing());
    install(&ctl);
    ctl.human_card(h2);
    check(win.get_bl_open() && win.get_bl_tick().as_str() == biq_ui::sigwarn::TICK && !win.get_bl_tick_on(), "the box has the tick \"Do not warn me again\", not ticked", &mut f);
    key(&String::from(char::from(slint::platform::Key::Escape)));
    check(!win.get_bl_open() && state() == (2, true, true), "Escape: Choose another card, the trick unchanged", &mut f);
    ctl.human_card(h2);
    key("\n");
    check(!win.get_bl_open() && state() == (2, true, true), "Enter: Choose another card (the default), the trick unchanged", &mut f);

    ctl.human_card(h2);
    press("left");
    press("left");
    check(ptr() == 603, &format!("d-pad left twice: the tick ({})", ptr()), &mut f);
    let pts = padlayer::grid_points_of(&win, &ctl.shared.lock().unwrap());
    check(pts.iter().any(|p| p.label == biq_ui::sigwarn::TICK), "the point grid reaches the tick", &mut f);
    press("a");
    check(win.get_bl_tick_on() && win.get_bl_open() && state() == (2, true, true), "A ticks it; the box stays, nothing played", &mut f);
    shot("tick");
    press("b");
    check(!win.get_bl_open() && state() == (2, true, true), "B with the tick: Choose another card, nothing played", &mut f);
    check(!ctl.shared.lock().unwrap().pf.extra.sig_warn, "the tick turned the warning off", &mut f);
    let saved = std::fs::read_to_string(biq_ui::matchctl::settings_file().unwrap()).unwrap_or_default();
    check(saved.contains("sig_warn = false"), "kept in the player's settings (bridge.toml)", &mut f);
    ctl.human_card(h2);
    let (_, _, still) = state();
    check(!win.get_bl_open() && !still, "no warning again: the same card is played at once", &mut f);
    install(&ctl);
    let row = ITEMS.iter().position(|i| *i == Item::SigWarn).expect("the Preferences row") as i32;
    ctl.open_prefs();
    check(!biq_ui::prefs::rows(&ctl.shared.lock().unwrap())[row as usize].on, "Preferences shows the warning off", &mut f);
    win.invoke_pf_toggled(row);
    ctl.pf_close();
    ctl.human_card(h2);
    check(win.get_bl_open() && state() == (2, true, true), "switched on again in Preferences: the box again", &mut f);
    press("b");

    install(&ctl);
    ctl.open_prefs();
    let rows = biq_ui::prefs::rows(&ctl.shared.lock().unwrap());
    let pr = &rows[row as usize];
    check(pr.label.as_str() == "Warn before a misleading signal" && pr.kind == 1 && pr.on, "Preferences > Defensive signalling has the switch, on", &mut f);
    let title_above = ITEMS[..row as usize].iter().rev().find_map(|i| if let Item::Title(t) = i { Some(*t) } else { None });
    check(title_above == Some("Defensive signalling"), "under Defensive signalling", &mut f);
    win.invoke_pf_toggled(row);
    ctl.pf_close();
    let saved = std::fs::read_to_string(biq_ui::matchctl::settings_file().unwrap()).unwrap_or_default();
    check(saved.contains("sig_warn = false"), "the switch off is kept in bridge.toml", &mut f);
    check(state() == (2, true, true), "the same position again", &mut f);
    ctl.human_card(h2);
    let (_, _, still) = state();
    check(!win.get_bl_open() && !still, "with the switch off the card is played at once", &mut f);
    let back = biq_ui::prefs::saved_pairs();
    check(back.get("sig_warn").map(String::as_str) == Some("false"), "a later run reads the switch back", &mut f);

    let _ = std::fs::remove_dir_all(&tmp);
    println!("{}", if f.is_empty() { "SIGWARN TEST PASSED".to_string() } else { format!("SIGWARN TEST FAILED ({})", f.len()) });
    game::exit_clean(if f.is_empty() { 0 } else { 1 });
}
