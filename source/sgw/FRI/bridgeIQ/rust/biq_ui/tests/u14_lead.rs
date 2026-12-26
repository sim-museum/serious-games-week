// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use biq_core::game::{self, Actor, Settings, SideConv};
use biq_core::models::*;
use biq_core::play::native_lead::{self, LeadConv};
use biq_core::play::signals;
use biq_ui::forms::{self, Act, Form};
use biq_ui::u14::Page;
use biq_ui::u14_lead::SideCfg;
use biq_ui::{headless, paths, prefs, Ctl, MainWindow};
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

fn find(ctl: &Ctl, act: Act) -> i32 {
    let s = ctl.shared.lock().unwrap();
    let f = s.fm.active.as_ref().expect("a form is open");
    forms::layout(f, &s).rows.iter().position(|r| r.1 == act).unwrap_or_else(|| panic!("no row for {act:?}")) as i32
}

fn dlg(ctl: &Ctl) -> (usize, SideCfg) {
    match ctl.shared.lock().unwrap().fm.active.as_ref() {
        Some(Form::U14(Page::Lead(d))) => (d.side, d.c),
        _ => panic!("the dialog is not open"),
    }
}

fn cards(s: &str) -> Vec<Card> {
    s.split_whitespace().map(|c| Card::from_str(c).unwrap()).collect()
}

fn main() {
    let _home = biq_ui::testenv::isolate();
    let size = (1400u32, 900u32);
    let real_home = biq_ui::testenv::real_home();
    let out = std::env::var("BIQ_TEST_SHOTS").map(PathBuf::from).unwrap_or_else(|_| real_home.join("sgw/out/u14_shots"));
    std::fs::create_dir_all(&out).unwrap();
    unsafe {
        std::env::set_var("BIQ_TRICK_PAUSE_MS", "0");
        std::env::set_var("BIQ_NO_CLOSED_ROOM", "1");
        std::env::set_var("BIQ_BLUNDER_CHECK", "0");
        std::env::set_var("IQ_LLM_KEEP_WARM", "0");
        std::env::set_var("IQ_LLM_BASE_URL", biq_ui::fake_llm::DEAD_URL);
    }
    let mut fails: Vec<String> = vec![];

    {
        let st = Settings::default();
        check(st.conv.is_none(), "the default settings carry no side conventions", &mut fails);
        st.apply_process();
        check(native_lead::lead_conv_for(NORTH) == LeadConv::default() && native_lead::lead_conv_for(WEST) == LeadConv::default(), "so both sides lead by the engine's own rule", &mut fails);
        check(!signals::att_upside(NORTH) && !signals::count_upside(WEST), "and signal standard", &mut fails);
        let ak = cards("SA SK S5 S3");
        let akd = native_lead::pick_card_from_suit(&ak, true, false, Some(HEARTS)).unwrap();
        check(akd.rank == 0, "AK53: the default leads the ace", &mut fails);
        let c = LeadConv { suit_ak_king: true, ..Default::default() };
        check(native_lead::pick_card_from_suit_conv(&ak, true, false, Some(HEARTS), &c).unwrap().rank == 1, "the king-from-AK convention leads the king (suit contract)", &mut fails);
        check(native_lead::pick_card_from_suit_conv(&ak, false, false, None, &c).unwrap().rank == 0, "and not at no-trump (its own switch)", &mut fails);
        let cn = LeadConv { nt_ak_king: true, ..Default::default() };
        check(native_lead::pick_card_from_suit_conv(&ak, false, false, None, &cn).unwrap().rank == 1, "the no-trump switch leads the king at no-trump", &mut fails);
        let kq = cards("SK SQ S5 S3");
        check(native_lead::pick_card_from_suit(&kq, true, false, Some(HEARTS)).unwrap().rank == 1, "KQ53: the default leads the king", &mut fails);
        let q = LeadConv { kq_queen: true, ..Default::default() };
        check(native_lead::pick_card_from_suit_conv(&kq, true, false, Some(HEARTS), &q).unwrap().rank == 2, "the queen-from-KQ convention leads the queen", &mut fails);
        let six = cards("SA S9 S7 S5 S3 S2");
        let fourth = native_lead::pick_card_from_suit(&six, true, true, None).unwrap();
        let by = |small: u8| native_lead::pick_card_from_suit_conv(&six, true, true, None, &LeadConv { suit_small: small, ..Default::default() }).unwrap();
        check(by(0) == fourth && fourth.rank == 9, "fourth best is the default (the 5)", &mut fails);
        check(by(1) == six[2], "third / fifth from an even number of cards: the third best", &mut fails);
        let five = cards("SA S9 S7 S5 S3");
        let by5 = |small: u8| native_lead::pick_card_from_suit_conv(&five, true, true, None, &LeadConv { suit_small: small, ..Default::default() }).unwrap();
        check(by5(1) == five[4], "from an odd number the fifth best", &mut fails);
        check(by5(2) == five[1], "second / fourth: the second best from a suit with one honour", &mut fails);
        let three = cards("S9 S6 S2");
        check(native_lead::pick_card_from_suit(&three, true, false, None).unwrap() == three[1], "three small cards: the middle one (the engine's rule)", &mut fails);
        check(native_lead::pick_card_from_suit_conv(&three, true, false, None, &LeadConv { suit_small: 3, mud: true, ..Default::default() }).unwrap() == three[1], "MUD keeps the middle card", &mut fails);
        check(native_lead::pick_card_from_suit_conv(&three, true, false, None, &LeadConv { suit_small: 3, ..Default::default() }).unwrap() == three[0], "top of nothing without MUD leads the top", &mut fails);
        let low = native_lead::pick_card_from_suit_conv(&cards("SA S9 S7 S5"), false, false, None, &LeadConv { nt_small: 3, ..Default::default() }).unwrap();
        check(low.rank == 9, "no-trump attitude leads the lowest", &mut fails);

        let hand = Hand::from_pbn("AK53.J84.T92.Q73").unwrap();
        let contract = Contract { level: 4, suit: HEARTS, doubled: false, redoubled: false, declarer: SOUTH };
        let auction = vec![game::pass(), game::pass(), game::level_bid(1, HEARTS), game::pass(), game::level_bid(4, HEARTS), game::pass(), game::pass(), game::pass()];
        let lead = |seat: Seat| native_lead::select_opening_lead(&hand, &contract, &auction, NORTH, seat, Some(Vulnerability::None)).unwrap();
        let base_w = lead(WEST);
        native_lead::set_side_leads([LeadConv::default(), LeadConv { suit_ak_king: true, ..Default::default() }]);
        let (nsl, ewl) = (lead(NORTH), lead(WEST));
        check(nsl.card == lead(NORTH).card && ewl.card.suit == base_w.card.suit, "the lead suit does not change", &mut fails);
        check(base_w.card.suit != SPADES || (base_w.card.rank == 0 && ewl.card.rank == 1), &format!("East-West's AK convention leads the king ({} v {})", base_w.card.to_str(), ewl.card.to_str()), &mut fails);
        check(native_lead::select_opening_lead(&hand, &contract, &auction, NORTH, NORTH, Some(Vulnerability::None)).unwrap().card == native_lead::select_opening_lead(&hand, &contract, &auction, NORTH, NORTH, Some(Vulnerability::None)).unwrap().card, "(repeatable)", &mut fails);
        native_lead::set_side_leads(Default::default());
        check(lead(WEST).card == base_w.card, "with the defaults set again the lead is the old one", &mut fails);

        let mut board = BoardState::default();
        board.hands[SOUTH as usize] = Some(Hand { cards: cards("H9 H6 H2 SK S5 S3 DQ D7 D4 C9 C6 C3 CA") });
        board.hands[WEST as usize] = Some(Hand { cards: cards("H9 H6 H2 SK S5 S3 DQ D7 D4 C9 C6 C3 CA") });
        let trick_ns = vec![cards("H5")[0], cards("HJ")[0]];
        let trick_ew = trick_ns.clone();
        let cand = cards("H9 H6 H2");
        let sign = |seat: Seat, trick: &[Card], decl: Seat| signals::choose_signal_card(&cand, &board, seat, trick, decl, None).unwrap();
        signals::set_side_conventions([false, false], [false, false]);
        let (s0, w0) = (sign(SOUTH, &trick_ns, EAST), sign(WEST, &trick_ew, NORTH));
        signals::set_side_conventions([true, false], [false, false]);
        let (s1, w1) = (sign(SOUTH, &trick_ns, EAST), sign(WEST, &trick_ew, NORTH));
        check(s0 != s1, &format!("North-South upside-down turns South's signal ({} -> {})", s0.to_str(), s1.to_str()), &mut fails);
        check(w0 == w1, "and leaves East-West's alone", &mut fails);
        signals::set_convention(false);
        check(!signals::att_upside(SOUTH), "set_convention puts both sides back to the one switch", &mut fails);
        signals::set_side_conventions([true, false], [true, false]);
        signals::set_reader(Some(SOUTH));
        check(signals::reader_att_upside() && signals::reader_count_upside(), "South reads signals as North-South agrees (upside-down)", &mut fails);
        signals::set_reader(Some(EAST));
        check(!signals::reader_att_upside(), "East reads them as East-West agrees", &mut fails);
        signals::set_reader(None);
        signals::set_convention(false);
        let _ = SideConv { att_up: [false; 2], cnt_up: [false; 2], lead: Default::default() };
    }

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
    let toml = || std::fs::read_to_string(biq_ui::matchctl::settings_file().unwrap()).unwrap_or_default();
    ctl.run_command(biq_ui::u14::C_LEAD_NS);
    check(win.get_fm_open() && win.get_fm_title().as_str() == "Lead & Signalling Conventions (N/S)", &format!("the N/S dialog opens ({})", win.get_fm_title()), &mut fails);
    check(dlg(&ctl).1 == SideCfg::defaults(false), "it starts at PyQt's defaults", &mut fails);
    shot("rust_lead_ns_defaults.png");
    win.invoke_fm_picked(find(&ctl, Act::U14(40, 0)), 1);
    win.invoke_fm_picked(find(&ctl, Act::U14(42, 0)), 1);
    win.invoke_fm_picked(find(&ctl, Act::U14(44, 0)), 1);
    win.invoke_fm_toggled(find(&ctl, Act::U14(46, 1)));
    win.invoke_fm_toggled(find(&ctl, Act::U14(49, 1)));
    shot("rust_lead_ns_edited.png");
    win.invoke_fm_btn(2);
    check(!win.get_fm_open(), "OK closes the dialog", &mut fails);
    let t = toml();
    check(t.contains("[lead_signals_ns]") && t.contains("suit_ak = 1") && t.contains("suit_small = 1") && t.contains("att_upside = true") && t.contains("discard = 1") && !t.contains("[lead_signals_ew]"), "the choices are saved for N/S only in bridge.toml", &mut fails);
    {
        let s = ctl.shared.lock().unwrap();
        let c = s.settings.conv.expect("conv set");
        check(c.att_up == [true, false] && c.cnt_up == [false, false] && c.lead[0].suit_ak_king && c.lead[0].suit_small == 1 && c.lead[0].nt_ak_king && !c.lead[1].suit_ak_king, "the engine's settings carry them (N/S changed, E/W as before)", &mut fails);
        check(native_lead::lead_conv_for(SOUTH).suit_ak_king && !native_lead::lead_conv_for(EAST).suit_ak_king && signals::att_upside(NORTH) && !signals::att_upside(EAST), "and the engine is switched", &mut fails);
        check(prefs::CARDING[s.pf.extra.carding_ns].1 == "UDCA + Lavinthal", &format!("Preferences' N/S carding became {}", prefs::CARDING[s.pf.extra.carding_ns].0), &mut fails);
        check(s.pf.extra.carding_ew == 0, "E/W's carding is untouched", &mut fails);
    }
    check(toml().contains("carding_ns = \"UDCA + Lavinthal\""), "and is saved with the Preferences", &mut fails);
    {
        let mut s = ctl.shared.lock().unwrap();
        s.fm.u14.loaded = false;
        s.fm.u14.sig_saved = [false; 2];
        s.fm.u14.sig = Default::default();
        s.settings.conv = None;
        s.u14_ensure_loaded();
        check(s.fm.u14.sig_saved == [true, false] && s.fm.u14.sig[0].suit_ak == 1 && s.settings.conv.is_some(), "the choices are read back from bridge.toml", &mut fails);
    }
    ctl.run_command(biq_ui::u14::C_LEAD_NS);
    let (side, c) = dlg(&ctl);
    check(side == 0 && c.suit_ak == 1 && c.suit_small == 1 && c.nt_ak == 1 && c.att_up && c.disc == 1, "the dialog shows what was saved (PyQt shows its defaults)", &mut fails);
    win.invoke_fm_btn(0);
    ctl.run_command(biq_ui::u14::C_LEAD_EW);
    check(win.get_fm_title().as_str() == "Lead & Signalling Conventions (E/W)" && dlg(&ctl).1 == SideCfg::defaults(false), "the E/W dialog is its own, at the defaults", &mut fails);
    win.invoke_fm_btn(0);

    ctl.prefs_change(&[("carding_ns", "Std + Lavinthal".into())]);
    {
        let s = ctl.shared.lock().unwrap();
        let c = s.fm.u14.sig[0];
        check(!c.att_up && !c.cnt_up && c.disc == 1, "Preferences carding Std + Lavinthal sets the dialog's attitude, count and discard", &mut fails);
        check(s.settings.conv.map(|c| c.att_up) == Some([false, false]), "and the engine follows", &mut fails);
        check(c.suit_ak == 1, "the lead choices stay", &mut fails);
    }
    ctl.prefs_change(&[("udca", "true".into())]);
    {
        let s = ctl.shared.lock().unwrap();
        check(s.fm.u14.sig[0].att_up && s.fm.u14.sig[0].cnt_up, "Preferences' signalling convention sets a saved side to upside-down", &mut fails);
        check(!s.fm.u14.sig_saved[1] && s.lead_cfg(1).att_up && s.settings.conv.map(|c| c.att_up) == Some([true, true]), "and an unsaved side follows it too", &mut fails);
    }
    ctl.prefs_change(&[("udca", "false".into())]);
    ctl.run_command(biq_ui::u14::C_LEAD_NS);
    win.invoke_fm_btn(1);
    check(dlg(&ctl).1 == SideCfg::defaults(false), "Defaults resets the dialog", &mut fails);
    win.invoke_fm_btn(0);
    check(ctl.shared.lock().unwrap().fm.u14.sig[0].suit_ak == 1, "Cancel keeps what was saved", &mut fails);

    if fails.is_empty() {
        println!("all ok");
        game::exit_clean(0);
    } else {
        println!("{} FAILED: {:?}", fails.len(), fails);
        game::exit_clean(1);
    }
}
