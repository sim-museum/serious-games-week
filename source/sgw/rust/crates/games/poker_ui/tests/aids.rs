// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use poker::game::Player;
use poker::rng::PyRandom;
use poker::window::{Need, Window};
use poker_ui::session::{lineup, HERO};
use poker_ui::{App, MainWindow};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, Model, SharedString};

const SEED: u128 = 20260130;

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
}

impl Rig {
    fn new() -> Rig {
        i_slint_backend_testing::init_no_event_loop();
        let (win, st) = poker_ui::build_seeded(SEED);
        win.window().set_size(LogicalSize::new(1800.0, 1000.0));
        win.show().unwrap();
        Rig { win, st }
    }

    fn click(&self, x: f32, y: f32) {
        let p = LogicalPosition::new(x, y);
        let w = self.win.window();
        w.dispatch_event(WindowEvent::PointerMoved { position: p });
        w.dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Left });
        w.dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Left });
    }

    fn key(&self, text: &str) {
        let t: SharedString = text.into();
        self.win.window().dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
        self.win.window().dispatch_event(WindowEvent::KeyReleased { text: t });
    }

    fn tick(&self) {
        i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(100));
        slint::platform::update_timers_and_animations();
    }

    fn check(&self, which: usize) {
        let x = [80.0, 240.0, 400.0][which];
        self.click(x, self.win.get_menu_height() + 30.0);
    }

    fn to_hero(&self) {
        let w = &self.win;
        self.click(w.get_new_hand_x(), w.get_new_hand_y());
        for _ in 0..400 {
            if self.st.borrow().hero_turn() {
                return;
            }
            self.tick();
        }
        panic!("the hero never got a turn");
    }

    fn hero_acts(&self, call: bool) {
        let w = &self.win;
        let y = w.get_btn_y();
        let to_call = self.st.borrow().snap.to_call(HERO);
        match (call, to_call > 0) {
            (false, _) => self.click(w.get_fold_x(), y),
            (true, true) => self.click(w.get_call_x(), y),
            (true, false) => self.click(w.get_check_x(), y),
        }
    }

    fn finish_hand(&self) {
        for _ in 0..2000 {
            if self.st.borrow().new_hand_enabled() {
                return;
            }
            if self.st.borrow().hero_turn() {
                self.hero_acts(true);
            } else {
                self.tick();
            }
        }
        panic!("hand did not finish");
    }
}

fn reference_hand(toggles: impl Fn(&mut Window, &mut PyRandom, usize)) -> Vec<i64> {
    let mut rng = PyRandom::new(SEED);
    let table = lineup(&mut rng);
    let mut w = Window::new(table.iter().map(|(n, s)| Player::new(n, s)).collect());
    w.randomize_bots_enabled = false;
    w.start_hand(&mut rng);
    let mut decisions = 0;
    loop {
        match w.need() {
            Need::Human => {
                toggles(&mut w, &mut rng, decisions);
                decisions += 1;
                w.apply_human_action(&mut rng, 'c', 0);
            }
            Need::Bot(_) => {
                w.bot_step(&mut rng);
            }
            Need::NextCard => w.next_card(&mut rng),
            Need::HandOver | Need::None => break,
        }
    }
    w.g.players.iter().map(|p| p.stack).collect()
}

#[test]
fn god_mode_toggle_mid_hand_reveals_the_cards_and_keeps_the_stream() {
    hermetic_home();
    let r = Rig::new();
    r.to_hero();
    assert!(r.win.get_god_en() && !r.win.get_god_on());
    let seats = r.win.get_seats();
    assert!(seats.row_data(1).unwrap().c0.back, "an opponent's card must be hidden before God Mode");
    r.check(0);
    assert!(r.win.get_god_on(), "the click did not switch God Mode on");
    assert!(!r.win.get_tom_en(), "Theory of Mind is exclusive with God Mode");
    let seats = r.win.get_seats();
    assert!((1..6).all(|i| !seats.row_data(i).unwrap().c0.back), "God Mode must show every hand");
    r.hero_acts(true);
    let mut n = 0;
    for _ in 0..2000 {
        if r.st.borrow().new_hand_enabled() {
            break;
        }
        if r.st.borrow().hero_turn() {
            if n == 0 {
                r.check(0);
                assert!(!r.win.get_god_on());
            }
            n += 1;
            r.hero_acts(true);
        } else {
            r.tick();
        }
    }
    let want = reference_hand(|w, _rng, k| match k {
        0 => w.toggle_god_mode(true),
        1 => w.toggle_god_mode(false),
        _ => {}
    });
    assert_eq!(r.st.borrow().stacks(), want, "the UI hand must equal the engine with the same toggles");
}

#[test]
fn show_tells_panel_rows_and_stream() {
    hermetic_home();
    let r = Rig::new();
    r.to_hero();
    assert!(!r.win.get_stats_on());
    r.check(1);
    assert!(r.win.get_tells_on() && r.win.get_stats_on());
    let rows = r.win.get_stat_rows();
    assert_eq!(rows.row_count(), 6);
    let title = r.win.get_stat_title().to_string();
    assert!(title.contains("Calling costs") || title.contains("checking is free"), "title {title:?}");
    assert!(rows.row_data(0).unwrap().hero);
    assert!(r.win.get_seats().row_data(1).unwrap().c0.back);
    r.hero_acts(true);
    r.finish_hand();
    let want = reference_hand(|w, rng, k| {
        if k == 0 {
            w.toggle_stats(true, rng);
        }
    });
    assert_eq!(r.st.borrow().stacks(), want);
    assert!(!r.win.get_tells_on() && !r.win.get_stats_on(), "Show Tells ended with the hand");
    r.check(1);
    assert!(r.win.get_tells_on());
}

#[test]
fn theory_of_mind_view_boards_modes_and_exclusivity() {
    hermetic_home();
    let r = Rig::new();
    r.to_hero();
    r.check(2);
    assert!(r.win.get_tom_view() && r.win.get_tom_on());
    assert!(!r.win.get_god_en() && !r.win.get_tells_en(), "the assists are off limits while the panel is up");
    r.check(0);
    assert!(!r.win.get_god_on());
    assert_eq!(r.win.get_tom_opps().row_count(), 5, "five opponent panes");
    assert_eq!(r.win.get_metrics().row_count(), 9, "nine scorecard rows");
    assert!(r.win.get_equity_label().starts_with("Equity (vs "));
    assert!(r.win.get_advisor_advice().to_string().contains("POT ODDS"));
    let al = r.win.get_advisor_advice_lines();
    assert!(al.row_count() > 1, "advice arrives as lines");
    assert!((0..al.row_count()).any(|i| al.row_data(i).unwrap().color != slint::Color::from_rgb_u8(0xdd, 0xdd, 0xdd)), "meaning colours reach the panel");
    let o = r.win.get_tom_opps().row_data(0).unwrap();
    assert_eq!(o.cells.row_count(), 169);
    assert_eq!(o.hist.row_count(), 169);
    assert!(format!("{}{}", r.win.get_ev_call(), r.win.get_ev_check()).contains("EV $"));
    assert!(!r.win.get_board2());
    r.key("0");
    assert!(r.win.get_board2());
    assert_eq!(r.win.get_outs_cells().row_count(), 52);
    assert_eq!(r.win.get_range_mode(), 1);
    r.key("o");
    assert_eq!(r.win.get_range_mode(), 2, "O cycles loose, neutral, tight");
    r.st.borrow_mut().prefs_draft = (false, false, true);
    r.st.borrow_mut().prefs_save();
    poker_ui::sync(&r.win, &r.st);
    assert!(r.win.get_equity_label().contains("vs Actual"), "{}", r.win.get_equity_label());
    r.key("0");
    if r.st.borrow().can_fold() {
        r.hero_acts(false);
        assert!(!r.win.get_tom_view(), "folding ends the Theory of Mind view");
        assert!(r.win.get_god_on() && r.win.get_tells_on());
    }
    r.finish_hand();
}

#[test]
fn hand_summary_after_a_hand() {
    hermetic_home();
    let r = Rig::new();
    assert!(!r.win.get_summary_en());
    r.to_hero();
    r.hero_acts(true);
    r.finish_hand();
    assert!(r.win.get_summary_en());
    r.click(r.win.get_summary_btn_x(), r.win.get_menu_height() + 30.0);
    assert!(r.win.get_summary_open(), "the Hand Summary button did not open the dialog");
    assert!(r.win.get_summary().row_count() >= 1);
    assert!(!r.win.get_summary_head().is_empty());
    r.click(900.0, 1000.0 - 52.0 + 20.0);
    assert!(!r.win.get_summary_open());
}

#[test]
fn hand_summary_banner_names_the_assists_used_in_the_hand() {
    hermetic_home();
    let r = Rig::new();
    r.to_hero();
    assert!(r.win.get_assists_banner().is_empty());
    r.check(0);
    r.hero_acts(true);
    r.finish_hand();
    r.click(r.win.get_summary_btn_x(), r.win.get_menu_height() + 30.0);
    let b = r.win.get_assists_banner().to_string();
    assert_eq!(b, "\u{26a0} ASSISTS USED WHILE STILL IN THE HAND \u{26a0}\n  Host: God Mode (before the flop)", "{b}");
    r.click(900.0 + 80.0 + 60.0, 1000.0 - 52.0 + 20.0);
    assert!(r.win.get_summary_open());
    r.click(900.0, 1000.0 - 52.0 + 20.0);
    assert!(r.win.get_summary_open(), "Close in Stats must return to the text, not close");
    r.click(900.0, 1000.0 - 52.0 + 20.0);
    assert!(!r.win.get_summary_open());
}

#[test]
fn prefs_are_stored_in_a_temporary_config_dir() {
    hermetic_home();
    let dir = std::env::temp_dir().join(format!("poker_ui_prefs_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    {
        i_slint_backend_testing::init_no_event_loop();
        let (win, st) = poker_ui::build_seeded(SEED);
        let s = poker::settings::Settings::open(&dir, &dir).unwrap();
        assert!(s.data.use_visible_cards_only && !s.data.legacy_colors);
        st.borrow_mut().attach_settings(s);
        st.borrow_mut().open_prefs();
        st.borrow_mut().prefs_draft = (false, true, false);
        st.borrow_mut().prefs_save();
        poker_ui::sync(&win, &st);
        assert!(!win.get_prefs_open());
    }
    let again = poker::settings::Settings::open(&dir, &dir).unwrap();
    assert!(!again.data.use_visible_cards_only);
    assert!(again.data.legacy_colors);
    assert!(!again.data.randomize_bots_enabled);
    assert!(dir.join("sgw").join("poker.toml").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
