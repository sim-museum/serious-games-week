// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use poker::game::Player;
use poker::rng::PyRandom;
use poker::window::{Need, Start, Window};
use poker_ui::session::{lineup, HERO};
use poker_ui::{App, MainWindow};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize, SharedString};

const SEED: u128 = 20260130;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Fold,
    Call,
    Raise(i64),
}

fn decide(hand: i64, to_call: i64, street: usize, min_above: i64, raised: &mut bool) -> Act {
    if to_call > 30 {
        return Act::Fold;
    }
    match hand {
        1 => Act::Call,
        2 if to_call > 0 => Act::Fold,
        2 => Act::Call,
        _ if street == 0 && !*raised => {
            *raised = true;
            Act::Raise(to_call + min_above)
        }
        _ => Act::Call,
    }
}

fn reference(hands: i64) -> Vec<Vec<i64>> {
    let mut rng = PyRandom::new(SEED);
    let table = lineup(&mut rng);
    let mut w = Window::new(table.iter().map(|(n, s)| Player::new(n, s)).collect());
    w.randomize_bots_enabled = false;
    let mut out = vec![];
    for _ in 0..hands {
        assert_eq!(w.start_hand(&mut rng), Start::Dealt);
        let mut raised = false;
        loop {
            match w.need() {
                Need::Human => {
                    let to_call = (w.g.current_bet - w.g.players[HERO].bet_in_round).max(0);
                    let min_above = w.g.bb_amount().max(w.g.last_raise_size);
                    match decide(w.g.hand_number, to_call, w.g.street_idx, min_above, &mut raised) {
                        Act::Fold => w.apply_human_action(&mut rng, 'f', 0),
                        Act::Call => w.apply_human_action(&mut rng, 'c', 0),
                        Act::Raise(t) => w.apply_human_action(&mut rng, 'r', t),
                    }
                }
                Need::Bot(_) => {
                    w.bot_step(&mut rng);
                }
                Need::NextCard => w.next_card(&mut rng),
                Need::HandOver | Need::None => break,
            }
        }
        out.push(w.g.players.iter().map(|p| p.stack).collect());
    }
    out
}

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

    fn stacks(&self) -> Vec<i64> {
        self.st.borrow().stacks()
    }

    fn play_hand(&self) {
        let w = &self.win;
        self.click(w.get_new_hand_x(), w.get_new_hand_y());
        assert!(self.st.borrow().in_hand, "New Hand click did not deal");
        let mut raised = false;
        for _ in 0..2000 {
            if self.st.borrow().new_hand_enabled() {
                return;
            }
            if w.get_confirm_open() {
                self.click(w.get_confirm_ok_x(), w.get_confirm_y());
                continue;
            }
            let (hero, hand, to_call, street, min_above) = {
                let a = self.st.borrow();
                (a.hero_turn(), a.snap.hand_number, a.snap.to_call(HERO), a.snap.street_idx, a.snap.min_raise_above())
            };
            if !hero {
                self.tick();
                continue;
            }
            let y = w.get_btn_y();
            match decide(hand, to_call, street, min_above, &mut raised) {
                Act::Fold => self.click(w.get_fold_x(), y),
                Act::Call if to_call > 0 => self.click(w.get_call_x(), y),
                Act::Call => self.click(w.get_check_x(), y),
                Act::Raise(_) => {
                    self.click(w.get_raise_x(), y);
                    assert!(w.get_raise_open(), "raise box did not open");
                    self.click(w.get_ok_x(), w.get_ok_y());
                }
            }
        }
        let a = self.st.borrow();
        panic!("hand did not finish: in_hand {} to_act {:?} confirm {} raise {} log {:?}", a.in_hand, a.snap.to_act, w.get_confirm_open(), w.get_raise_open(), a.snap.log.iter().rev().take(4).collect::<Vec<_>>());
    }
}

#[test]
fn three_hands_by_clicks_match_the_engine() {
    hermetic_home();
    let want = reference(3);
    let r = Rig::new();
    for (i, expect) in want.iter().enumerate() {
        r.play_hand();
        assert_eq!(&r.stacks(), expect, "stacks after hand {}", i + 1);
        assert_eq!(r.st.borrow().snap.hand_number, i as i64 + 1);
    }
    assert_eq!(r.stacks().iter().sum::<i64>(), 6 * 200);
}

#[test]
fn keys_deal_act_and_zoom() {
    hermetic_home();
    let r = Rig::new();
    r.key("n");
    assert!(r.st.borrow().in_hand, "N did not deal");
    for _ in 0..200 {
        if r.st.borrow().hero_turn() {
            break;
        }
        r.tick();
    }
    assert!(r.st.borrow().hero_turn());
    let before = r.st.borrow().snap.log.len();
    r.key(" ");
    assert!(r.st.borrow().snap.log.len() > before, "Space did not act");
    r.key("5");
    assert!(r.win.get_zoomed());
    r.key("5");
    assert!(!r.win.get_zoomed());
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
