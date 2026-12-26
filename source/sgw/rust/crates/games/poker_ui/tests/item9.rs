// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use poker_ui::{App, MainWindow};
use slint::platform::WindowEvent;
use slint::{ComponentHandle, LogicalPosition, LogicalSize, Model};

const SEED: u128 = 7;

fn hermetic_home() {
    static HOME: std::sync::Once = std::sync::Once::new();
    HOME.call_once(|| unsafe {
        iq_common::test_support::scratch_home(module_path!());
    });
}

struct Rig {
    win: MainWindow,
    st: Rc<RefCell<App>>,
}

impl Rig {
    fn new() -> Rig {
        hermetic_home();
        i_slint_backend_testing::init_no_event_loop();
        let (win, st) = poker_ui::build_seeded(SEED);
        win.window().set_size(LogicalSize::new(1800.0, 1000.0));
        win.show().unwrap();
        st.borrow_mut().think_ms = 0;
        Rig { win, st }
    }

    fn sync(&self) {
        poker_ui::sync(&self.win, &self.st);
    }

    fn play(&self, before: usize, script: &str) {
        {
            let mut a = self.st.borrow_mut();
            for _ in 0..before {
                a.new_hand();
                let mut calls: VecDeque<String> = std::iter::repeat("f".to_string()).take(80).collect();
                a.play_script(&mut calls);
            }
            a.new_hand();
            let mut s: VecDeque<String> = script.split(',').filter(|t| !t.is_empty()).map(|t| t.to_string()).collect();
            a.play_script(&mut s);
        }
        self.sync();
    }
}

const SUITS: [char; 8] = ['\u{2663}', '\u{2666}', '\u{2665}', '\u{2660}', '\u{2667}', '\u{2662}', '\u{2661}', '\u{2664}'];

fn plain_card_texts(win: &MainWindow) -> Vec<String> {
    let size = win.window().size().to_logical(win.window().scale_factor());
    ElementHandle::find_by_element_type_name(win, "Text")
        .filter(|e| {
            let s = e.size();
            let p = e.absolute_position();
            s.width > 0.5 && s.height > 0.5 && p.x < size.width && p.y < size.height && p.x + s.width > 0.0 && p.y + s.height > 0.0 && e.computed_opacity() > 0.0
        })
        .filter_map(|e| {
            let t = e.accessible_label().unwrap_or_default().to_string();
            let face = t.chars().count() == 1;
            (!face && t.chars().any(|c| SUITS.contains(&c))).then(|| format!("{:?} @({:.0},{:.0}): {}", e.id(), e.absolute_position().x, e.absolute_position().y, t.chars().take(70).collect::<String>()))
        })
        .collect()
}

fn is_styled(e: &ElementHandle) -> bool {
    e.type_name().is_some_and(|t| t == "StyledText" || t == "PaneText") || e.bases().is_some_and(|mut b| b.any(|t| t == "StyledText"))
}

fn styled(win: &MainWindow) -> Vec<ElementHandle> {
    i_slint_backend_testing::ElementQuery::from_root(win).match_descendants().match_predicate(is_styled).find_all()
}

fn styled_texts(win: &MainWindow) -> usize {
    styled(win).len()
}

#[test]
fn d_no_card_text_reaches_a_plain_text_element() {
    let r = Rig::new();
    let mut found = vec![];
    r.play(3, "c");
    r.st.borrow_mut().toggle_tom();
    r.sync();
    found.extend(plain_card_texts(&r.win).into_iter().map(|t| format!("tom1 {t}")));
    r.st.borrow_mut().board2 = true;
    r.sync();
    found.extend(plain_card_texts(&r.win).into_iter().map(|t| format!("tom2 {t}")));
    r.st.borrow_mut().board2 = false;
    r.st.borrow_mut().toggle_tom();
    r.sync();
    found.extend(plain_card_texts(&r.win).into_iter().map(|t| format!("table {t}")));
    r.st.borrow_mut().toggle_god();
    r.st.borrow_mut().toggle_tells();
    r.sync();
    assert!(r.win.get_stats_on(), "the stats panel is not up");
    found.extend(plain_card_texts(&r.win).into_iter().map(|t| format!("god {t}")));
    {
        let mut a = r.st.borrow_mut();
        let mut s: VecDeque<String> = std::iter::repeat("c".to_string()).take(40).collect();
        a.play_script(&mut s);
        a.summary_open = true;
    }
    r.sync();
    found.extend(plain_card_texts(&r.win).into_iter().map(|t| format!("summary {t}")));
    r.win.set_summary_stats(true);
    r.sync();
    found.extend(plain_card_texts(&r.win).into_iter().map(|t| format!("stats {t}")));
    for f in &found {
        println!("PLAIN {f}");
    }
    println!("styled texts on the Stats screen: {}", styled_texts(&r.win));
    assert!(found.is_empty(), "{} plain card texts:\n{}", found.len(), found.join("\n"));
}

fn clipboard() -> Option<String> {
    i_slint_core::context::with_global_context(|| panic!("no platform"), |ctx| ctx.platform().clipboard_text(i_slint_core::platform::Clipboard::DefaultClipboard)).ok().flatten()
}

fn set_clipboard(t: &str) {
    let _ = i_slint_core::context::with_global_context(|| panic!("no platform"), |ctx| ctx.platform().set_clipboard_text(t, i_slint_core::platform::Clipboard::DefaultClipboard));
}

fn wheel(win: &MainWindow, x: f32, y: f32, dy: f32) {
    let p = LogicalPosition::new(x, y);
    win.window().dispatch_event(WindowEvent::PointerMoved { position: p });
    win.window().dispatch_event(WindowEvent::PointerScrolled { position: p, delta_x: 0.0, delta_y: dy });
}

fn rows<T: Clone + 'static>(m: slint::ModelRc<T>) -> Vec<T> {
    (0..m.row_count()).filter_map(|i| m.row_data(i)).collect()
}

#[test]
fn b_tom_panes_are_real_text_and_the_wheel_scrolls_a_pane() {
    let r = Rig::new();
    r.win.window().set_size(LogicalSize::new(1280.0, 720.0));
    r.play(3, "c");
    r.st.borrow_mut().toggle_tom();
    for board2 in [false, true] {
        r.st.borrow_mut().board2 = board2;
        r.sync();
        let opps = rows(r.win.get_tom_opps());
        assert_eq!(opps.len(), 5);
        let texts = styled(&r.win);
        assert!(texts.len() >= 8, "board2={board2}: only {} styled texts", texts.len());
        let ex = texts.iter().filter(|e| e.size().height > 30.0 && e.absolute_position().y > 60.0).max_by(|a, b| a.size().height.total_cmp(&b.size().height)).expect("a pane text");
        let p = ex.absolute_position();
        let at = LogicalPosition::new(p.x + 10.0, p.y + 8.0);
        let w = r.win.window();
        w.dispatch_event(WindowEvent::PointerMoved { position: at });
        w.dispatch_event(WindowEvent::PointerPressed { position: at, button: slint::platform::PointerEventButton::Left });
        w.dispatch_event(WindowEvent::PointerReleased { position: at, button: slint::platform::PointerEventButton::Left });
        let ctrl: slint::SharedString = slint::platform::Key::Control.into();
        w.dispatch_event(WindowEvent::KeyPressed { text: ctrl.clone() });
        for k in ["a", "c"] {
            w.dispatch_event(WindowEvent::KeyPressed { text: k.into() });
            w.dispatch_event(WindowEvent::KeyReleased { text: k.into() });
        }
        w.dispatch_event(WindowEvent::KeyReleased { text: ctrl });
        let copied = clipboard().unwrap_or_default();
        println!("board2={board2}: copied {} characters: {:?}", copied.chars().count(), copied.chars().take(60).collect::<String>());
        assert!(copied.chars().count() > 20, "board2={board2}: nothing copied from a pane text");
        let mut known: String = opps.iter().map(|o| format!("{}\n{}\n", o.explain, o.notation)).collect();
        for t in [r.win.get_advisor_advice(), r.win.get_advisor_summary(), r.win.get_hand_actions(), r.win.get_commit_text(), r.win.get_texture_label(), r.win.get_scare_label()] {
            known.push_str(&t);
            known.push('\n');
        }
        let head: String = copied.trim().lines().next().unwrap_or("").chars().take(30).collect();
        assert!(known.contains(head.trim()), "board2={board2}: the copy {head:?} is not a pane text");
        set_clipboard("");
        assert!(ElementHandle::find_by_element_type_name(&r.win, "Image").all(|e| e.size().width < 200.0 || e.size().height < 100.0), "no pane is a picture");
        let first_line = opps[0].explain.lines().find(|l| l.trim().len() > 8).unwrap_or("").to_string();
        assert!(!first_line.is_empty());
        let plain = ElementHandle::find_by_element_type_name(&r.win, "Text").filter(|e| e.accessible_label().is_some_and(|l| l.contains(first_line.as_str()))).count();
        assert_eq!(plain, 0, "board2={board2}: the explanation is still a plain Text");
    }
    r.st.borrow_mut().board2 = true;
    r.sync();
    let size = r.win.window().size().to_logical(r.win.window().scale_factor());
    let tall = styled(&r.win)
        .into_iter()
        .filter(|e| e.absolute_position().y > 60.0 && e.absolute_position().y < size.height * 0.6)
        .max_by(|a, b| a.size().height.total_cmp(&b.size().height))
        .expect("a pane text");
    let (p0, h) = (tall.absolute_position(), tall.size().height);
    println!("tallest pane text: y {:.0}, height {h:.0}", p0.y);
    wheel(&r.win, p0.x + 20.0, p0.y + 20.0, -120.0);
    let again = if tall.is_valid() {
        tall.clone()
    } else {
        styled(&r.win).into_iter().find(|e| (e.absolute_position().x - p0.x).abs() < 1.0 && (e.size().height - h).abs() < 1.0).expect("the pane text after the wheel")
    };
    println!("still the same element: {}", tall.is_valid());
    let p1 = again.absolute_position();
    println!("after the wheel: y {:.0}", p1.y);
    assert!(p1.y < p0.y - 10.0, "the wheel did not scroll the pane: {:.0} -> {:.0}", p0.y, p1.y);
    r.sync();
    println!("same element after a refresh: {}", tall.is_valid());
    let after = styled(&r.win)
        .into_iter()
        .filter(|e| (e.absolute_position().x - p0.x).abs() < 1.0 && (e.size().height - h).abs() < 1.0)
        .min_by(|a, b| (a.absolute_position().y - p1.y).abs().total_cmp(&(b.absolute_position().y - p1.y).abs()))
        .expect("the pane text after a refresh");
    println!("after a refresh: y {:.0}", after.absolute_position().y);
    assert!((after.absolute_position().y - p1.y).abs() < 1.0, "a refresh scrolled the pane back");
}

#[test]
fn f_money_bars_widths_and_colours() {
    use poker_ui::aids::{money_rows, MONEY_BAR_GAIN, MONEY_BAR_LOSS, MONEY_EVEN, MONEY_GAIN, MONEY_LOSS};
    let m = money_rows(&[("Host".into(), 200, 194), ("Ann".into(), 200, 200), ("Bo".into(), 170, 188), ("Cy".into(), 3, 0)]);
    let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
    assert_eq!(m[0].change_text.as_str(), "-$6");
    assert_eq!((m[0].color, m[0].bar_color), (MONEY_LOSS, MONEY_BAR_LOSS));
    assert!(close(m[0].base, 0.97) && close(m[0].delta, 0.03), "{} {}", m[0].base, m[0].delta);
    assert_eq!(m[1].change_text.as_str(), "$0");
    assert_eq!(m[1].color, MONEY_EVEN);
    assert!(close(m[1].base, 1.0) && close(m[1].delta, 0.0));
    assert_eq!(m[2].change_text.as_str(), "+$18");
    assert_eq!((m[2].color, m[2].bar_color), (MONEY_GAIN, MONEY_BAR_GAIN));
    assert!(close(m[2].base, 0.85) && close(m[2].delta, 0.09));
    assert_eq!(m[2].stack_text.as_str(), "$170 \u{2192} $188");
    assert!(close(m[3].base, 0.0) && close(m[3].delta, 0.015));
    let r = Rig::new();
    r.play(3, &"c,".repeat(40));
    r.st.borrow_mut().summary_open = true;
    r.win.set_summary_stats(true);
    r.sync();
    let money = rows(r.win.get_summary_money());
    assert_eq!(money.len(), 6);
    let shown: Vec<String> = ElementHandle::find_by_element_type_name(&r.win, "Text").filter_map(|e| e.accessible_label().map(|l| l.to_string())).collect();
    for mv in &money {
        assert!(shown.iter().any(|t| t == mv.change_text.as_str()), "{} not shown", mv.change_text);
    }
    assert!(!shown.iter().any(|t| t.contains('\u{2192}') && (t.contains("(+") || t.contains("(-"))), "the old money line is still shown");
}

#[test]
fn g_folded_players_greyed_later_and_equity_at_the_fold() {
    let r = Rig::new();
    r.play(3, &"c,".repeat(40));
    r.st.borrow_mut().summary_open = true;
    r.win.set_summary_stats(true);
    r.sync();
    let folds = r.st.borrow().window().fold_equity.clone();
    assert!(!folds.is_empty(), "nobody folded in this hand");
    let streets = rows(r.win.get_summary());
    assert!(streets.len() >= 2, "the hand did not reach the flop");
    let order = ["Preflop", "Flop", "Turn", "River"];
    let mut checked_fold = 0;
    let mut checked_later = 0;
    for (fs, name, eq) in &folds {
        let fi = order.iter().position(|s| s == fs).unwrap();
        for s in &streets {
            let si = order.iter().position(|x| *x == s.title.as_str()).unwrap();
            let Some(row) = rows(s.rows.clone()).into_iter().find(|x| x.name.as_str() == name.as_str()) else { continue };
            if si == fi {
                assert_eq!(row.folded, 1, "{name} on {fs}");
                assert!((row.bar as f64 - eq).abs() < 1e-3, "{name}: bar {} vs equity when folding {eq}", row.bar);
                assert_eq!(row.eq.as_str(), format!("{:.0}%", eq * 100.0));
                checked_fold += 1;
                println!("{name} folded on the {fs} with {:.0}%", eq * 100.0);
            } else if si > fi {
                assert_eq!(row.folded, 2, "{name} on {} after folding on {fs}", s.title);
                for c in [row.bar_col, row.perc_col, row.rng_col] {
                    assert!(c.red() == c.green() && c.green() == c.blue(), "{name}: bar not grey on {}", s.title);
                }
                assert!(row.result.contains(fs.as_str()));
                assert_eq!(row.eq.as_str(), format!("{:.0}%", eq * 100.0), "{name} on {}: label equity", s.title);
                assert!((row.bar as f64 - eq).abs() < 1e-3, "{name} on {}: greyed bar {} vs {eq}", s.title, row.bar);
                println!("{name} on the {}: {} ({} then)", s.title, row.result, row.eq);
                checked_later += 1;
            } else {
                assert_eq!(row.folded, 0);
            }
        }
    }
    assert!(checked_fold > 0 && checked_later > 0, "fold rows {checked_fold}, later rows {checked_later}");
    assert!(folds.iter().any(|(_, _, e)| *e > 0.0));
    let live = rows(rows(r.win.get_summary())[0].rows.clone()).into_iter().find(|x| x.folded == 0).unwrap();
    assert!(live.perc_col == poker_ui::aids::BAR_RANDOM);
}

#[test]
fn headless_start_with_everything_on() {
    for k in ["POKER_TOM_TEXT", "POKER_SUIT_TEXT", "POKER_MONEY_BARS", "POKER_FOLD_STATS"] {
        assert!(std::env::var(k).map_or(true, |v| v != "0"), "{k} is off in this run");
    }
    let r = Rig::new();
    r.play(1, &"c,".repeat(40));
    assert!(r.win.get_tom_text() && r.win.get_suit_text() && r.win.get_money_on());
    assert!(r.st.borrow().window().g.hand_number >= 2);
}
