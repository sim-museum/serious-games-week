// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_pad::buttons::DEFAULT;
use iq_pad::dev::PadEvent;
use iq_pad::focus::Point;
use iq_pad::screen::{Dialog, DialogAct, Dispatcher, PadScreen};
use iq_ui::dialogpad;
use iq_ui::PadDialogSample as Dlg;
use slint::ComponentHandle;
use std::time::Instant;


struct Game<'a> {
    w: &'a Dlg,
}
impl PadScreen for Game<'_> {
    fn dialog(&self) -> Option<Dialog> {
        Some(dialogpad::dialog(self.w, "post", None))
    }
    fn dialog_activate(&mut self, _seat: i64, id: &str) {
        assert!(dialogpad::activate(self.w, None, id));
    }
    fn dialog_act(&mut self, _seat: i64, act: DialogAct) {
        match act {
            DialogAct::Back => assert!(dialogpad::back(self.w, None)),
            DialogAct::Scroll(p) => assert!(dialogpad::scroll(self.w, None, p)),
        }
    }
    fn screen(&self) -> iq_common::zoom::Screen {
        iq_common::zoom::Screen::new(1000, 800)
    }
    fn points(&self) -> Vec<Point> {
        vec![]
    }
    fn activate(&mut self, _seat: i64, _point: &str) {
        panic!("never the window behind");
    }
}

fn ev(name: &str) -> PadEvent {
    PadEvent { pad: "gilrs:1".into(), name: name.into(), repeat: false }
}

#[test]
fn pad_alone_reaches_and_presses_each_control() {
    i_slint_backend_testing::init_no_event_loop();
    let w = Dlg::new().unwrap();
    w.show().unwrap();
    let mut g = Game { w: &w };
    let labels: Vec<String> = g.dialog().unwrap().points.iter().map(|p| p.label.clone()).collect();
    let rows: Vec<&String> = labels.iter().filter(|l| l.starts_with("Line ")).collect();
    assert!(!rows.is_empty() && rows.len() < 20, "only the rows on show count: {rows:?}");
    assert_eq!(rows[0], "Line 0");
    let labels: Vec<String> = labels.iter().filter(|l| !l.starts_with("Line ")).cloned().collect();
    assert_eq!(labels, ["Show moves", "Game summary", "Play Cindy Lam", "Close"], "the disabled button is left out");
    let mut d = Dispatcher::new(0, true, 0x2080ff, "P1", DEFAULT);
    let t = Instant::now();
    assert_eq!(d.dialog_rings(&g).len(), 1);
    d.press(&mut g, &ev("a"), t);
    assert_eq!(w.get_last(), "line 0");
    dialogpad::scroll(&w, None, 1);
    let shown: Vec<String> = g.dialog().unwrap().points.iter().map(|p| p.label.clone()).filter(|l| l.starts_with("Line ")).collect();
    assert!(!shown.is_empty() && !shown.contains(&"Line 0".to_string()), "{shown:?}");
    dialogpad::scroll(&w, None, -5);
    let tick = g.dialog().unwrap().points.iter().find(|p| p.label == "Show moves").unwrap().id.clone();
    let mut d = Dispatcher::new(0, true, 0x2080ff, "P1", DEFAULT);
    let label_of = |d: &Dispatcher, g: &Game| -> String {
        let pts = g.dialog().unwrap().points;
        pts.iter().find(|p| Some(p.id.as_str()) == d.dialog_focus.id.as_deref()).map(|p| p.label.clone()).unwrap_or_default()
    };
    for _ in 0..30 {
        if !label_of(&d, &g).starts_with("Line ") {
            break;
        }
        d.press(&mut g, &ev("down"), t);
    }
    assert!(!label_of(&d, &g).starts_with("Line "), "down reaches the bottom bar");
    for _ in 0..4 {
        d.press(&mut g, &ev("left"), t);
    }
    assert_eq!(d.dialog_focus.id.as_deref(), Some(tick.as_str()), "left along the bar to the tick");
    d.press(&mut g, &ev("a"), t);
    assert!(w.get_ticked());
    for (moves, want) in [(1, "summary"), (2, "play"), (3, "close")] {
        let mut d = Dispatcher::new(0, true, 0x2080ff, "P1", DEFAULT);
        d.press(&mut g, &ev("x"), t);
        d.dialog_focus.id = Some(tick.clone());
        for _ in 0..moves {
            d.press(&mut g, &ev("right"), t);
        }
        d.press(&mut g, &ev("a"), t);
        assert_eq!(w.get_last(), want, "{moves} to the right");
    }
    w.set_last("".into());
    d.press(&mut g, &ev("b"), t);
    assert_eq!(w.get_last(), "close");
    d.press(&mut g, &ev("rt"), t);
    let down = w.get_scrolled();
    assert!(down < -100.0, "scrolled {down}");
    d.press(&mut g, &ev("lt"), t);
    assert!(w.get_scrolled() > down);
}

#[test]
fn a_hidden_button_is_not_a_point() {
    i_slint_backend_testing::init_no_event_loop();
    let w = Dlg::new().unwrap();
    w.set_hide_summary(true);
    w.show().unwrap();
    let labels: Vec<String> = dialogpad::dialog(&w, "post", None).points.iter().map(|p| p.label.clone()).collect();
    assert!(!labels.iter().any(|l| l == "Game summary"), "{labels:?}");
}

