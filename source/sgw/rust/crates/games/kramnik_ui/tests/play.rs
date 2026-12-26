// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use kramnik::{Color, Over};
use kramnik_ui::{App, MainWindow};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, LogicalSize};

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
}

impl Rig {
    fn new() -> Rig {
        i_slint_backend_testing::init_no_event_loop();
        let (win, st) = kramnik_ui::build();
        win.window().set_size(LogicalSize::new(1600.0, 960.0));
        win.show().unwrap();
        Rig { win, st }
    }

    fn centre(&self, sq: &str) -> LogicalPosition {
        let b = sq.as_bytes();
        let (col, row) = ((b[0] - b'a') as f32, 8.0 - (b[1] - b'0') as f32);
        let s = self.win.get_sq();
        LogicalPosition::new(self.win.get_board_ox() + (col + 0.5) * s, self.win.get_board_oy() + (row + 0.5) * s)
    }

    fn press(&self, p: LogicalPosition) {
        let w = self.win.window();
        w.dispatch_event(WindowEvent::PointerMoved { position: p });
        w.dispatch_event(WindowEvent::PointerPressed { position: p, button: PointerEventButton::Left });
    }

    fn release(&self, p: LogicalPosition) {
        let w = self.win.window();
        w.dispatch_event(WindowEvent::PointerMoved { position: p });
        w.dispatch_event(WindowEvent::PointerReleased { position: p, button: PointerEventButton::Left });
    }

    fn click(&self, sq: &str) {
        let p = self.centre(sq);
        self.press(p);
        self.release(p);
    }

    fn mv(&self, from: &str, to: &str) {
        self.click(from);
        self.click(to);
    }
}

#[test]
fn scholars_mate_line_by_clicks_is_check_not_mate() {
    hermetic_home();
    let r = Rig::new();
    for (a, b) in
        [("e2", "e4"), ("e7", "e5"), ("d1", "h5"), ("b8", "c6"), ("f1", "c4"), ("g8", "f6"), ("h5", "f7")]
    {
        r.mv(a, b);
    }
    {
        let app = r.st.borrow();
        assert_eq!(app.game.history.len(), 7);
        assert_eq!(app.game.history[6].san, "Qxf7+");
        assert_eq!(app.game.over, None);
        let legal = app.game.legal();
        assert_eq!(legal.len(), 1);
        assert_eq!(legal[0].kind, kramnik::MoveKind::SelfCap);
    }
    assert!(r.win.get_status_check());
    r.mv("e8", "d8");
    assert!(r.st.borrow().game.history[7].self_cap);
}

#[test]
fn mate_is_announced() {
    hermetic_home();
    let r = Rig::new();
    r.st.borrow_mut().set_fen("7k/8/6K1/8/8/8/8/R7 w - - 0 1").unwrap();
    r.mv("a1", "a8");
    {
        let app = r.st.borrow();
        assert_eq!(app.game.history[0].san, "Ra8#");
        assert_eq!(app.game.over, Some(Over::Mate { winner: Color::W }));
    }
    assert_eq!(r.win.get_status_head().as_str(), "Checkmate — ");
    assert_eq!(r.win.get_status_bold().as_str(), "White wins!");
    r.mv("g6", "g5");
    assert_eq!(r.st.borrow().game.history.len(), 1);
}

#[test]
fn self_capture_is_a_move() {
    hermetic_home();
    let r = Rig::new();
    r.mv("a1", "a2");
    let app = r.st.borrow();
    assert_eq!(app.game.history.len(), 1);
    assert!(app.game.history[0].self_cap);
    assert_eq!(app.game.history[0].san, "Rxa2");
    assert_eq!(app.game.turn, Color::B);
    drop(app);
    use slint::Model;
    let row = r.win.get_moves().row_data(0).unwrap();
    assert!(row.wself && row.white.as_str() == "Rxa2");
}

#[test]
fn drag_and_undo_flip_review() {
    hermetic_home();
    let r = Rig::new();
    let (from, to) = (r.centre("e2"), r.centre("e4"));
    r.press(from);
    r.win.window().dispatch_event(WindowEvent::PointerMoved { position: to });
    r.release(to);
    assert_eq!(r.st.borrow().game.history.len(), 1, "a piece dragged onto its target is played");
    r.win.invoke_flip();
    assert_eq!(r.st.borrow().orient, Color::B);
    r.win.invoke_flip();
    r.win.invoke_undo();
    assert_eq!(r.st.borrow().game.history.len(), 0);
}

#[test]
fn promotion_asks_which_piece() {
    hermetic_home();
    let r = Rig::new();
    for t in ["a2a4", "b7b5", "a4b5", "a7a6", "b5a6", "g8f6", "a6a7", "h7h6"] {
        assert!(r.st.borrow_mut().play_token(t), "{t}");
    }
    r.mv("a7", "b8");
    assert_eq!(r.st.borrow().pending.len(), 4, "four promotion choices wait");
    assert!(r.win.get_promo_open());
    r.win.invoke_promo_chosen(0);
    let app = r.st.borrow();
    assert!(app.pending.is_empty());
    assert_eq!(app.game.history.last().unwrap().san, "axb8=Q");
}

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}
