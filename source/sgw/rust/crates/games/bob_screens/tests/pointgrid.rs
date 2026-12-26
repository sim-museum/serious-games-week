// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::{channel, Receiver};

use bob_screens::app::{pad_events, refresh, wire, App, ScreenWindow};
use bob_screens::core::User;
use bob_screens::model::State;
use bob_screens::padlayer::{visible_rows, ScreenPad, CARD_CLOSE};
use bob_screens::proto::{sample, ScreenData};
use iq_pad::dev::{stick_event, PadEvent};
use iq_pad::focus::Point;
use iq_pad::grid::{digit_at, dpad_to, ninth, unreachable};
use iq_pad::screen::PadScreen;
use iq_pad::Rect;
use slint::ComponentHandle;

const W: i32 = 1200;
const H: i32 = 800;

type Setup = Box<dyn Fn(&mut State)>;

struct Bed {
    win: ScreenWindow,
    app: Rc<RefCell<App>>,
    rx: RefCell<Option<Receiver<User>>>,
}

impl Bed {
    fn fresh(&self, data: &ScreenData, setup: &dyn Fn(&mut State)) {
        let w = self.win.window();
        w.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: 1.0 });
        w.set_size(slint::PhysicalSize::new(W as u32, H as u32));
        let mut a = App::new(-1);
        a.show(1, data.clone());
        let (tx, rx) = channel();
        a.users = Some(tx);
        *self.rx.borrow_mut() = Some(rx);
        if let Some(st) = a.st.as_mut() {
            st.win_w = W;
            st.fit(visible_rows(st, H));
            setup(st);
        }
        a.pad_on = true;
        a.follow = iq_pad::hints::Follow::fixed(iq_pad::InputKind::Pad);
        *self.app.borrow_mut() = a;
        self.win.show().unwrap();
        refresh(&self.win, &mut self.app.borrow_mut());
    }

    fn print(&self) -> String {
        let a = self.app.borrow();
        let sent: Vec<String> = self.rx.borrow().as_ref().map(|r| r.try_iter().map(|u| format!("{u:?}")).collect()).unwrap_or_default();
        let st = a.st.as_ref().map(|s| {
            format!(
                "{:?} cur={:?} sel={} seat={} first={} body={} card={} note={:?} form={:?} view={:?} out={:?} ev={:?}",
                s.data, s.cur, s.selected, s.seat, s.first, s.body_scroll, s.card_open, s.note, s.form, s.view, s.outcome, s.events
            )
        });
        format!("{st:?} sent={sent:?}")
    }

    fn points(&self) -> Vec<Point> {
        let mut a = self.app.borrow_mut();
        let Some(st) = a.st.as_mut() else { return vec![] };
        ScreenPad { st, w: W, h: H }.grid_points()
    }

    fn press(&self, e: PadEvent) {
        pad_events(&self.win, &mut self.app.borrow_mut(), vec![e]);
    }

    fn grid(&self) -> Option<iq_pad::grid::PointGrid> {
        self.app.borrow().d.grid.clone()
    }

    fn hint(&self) -> String {
        self.win.get_keys_hint().to_string()
    }
}

fn ev(name: &str) -> PadEvent {
    PadEvent { pad: "gilrs:0".into(), name: name.into(), repeat: false }
}

fn grid_click(b: &Bed, id: &str, level2: bool) -> Result<(), String> {
    let w = Rect::new(0, 0, W, H);
    let pts = b.points();
    let Some(p) = pts.iter().find(|p| p.id == id) else { return Err(format!("{id} is not a point now: {pts:?}")) };
    let (cx, cy) = p.rect.center();
    let cell = digit_at(w, cx, cy);
    b.press(ev("rs"));
    if b.grid().is_none() {
        return Err("R3 did not open the grid".into());
    }
    if !b.hint().contains("D-pad: choose square") {
        return Err(format!("the keys line while the grid is open: {}", b.hint()));
    }
    b.press(stick_event("gilrs:0", 1.0, -1.0));
    b.press(stick_event("gilrs:0", 0.0, 0.0));
    if b.grid().map(|g| g.cell) != Some(5) {
        return Err("a stick moved the highlight".into());
    }
    for d in dpad_to(cell) {
        b.press(ev(d.name()));
    }
    if b.grid().map(|g| g.cell) != Some(cell) {
        return Err(format!("the D-pad did not reach square {cell}"));
    }
    if level2 {
        b.press(ev("ls"));
        let sub = digit_at(ninth(w, cell), cx, cy);
        for d in dpad_to(sub) {
            b.press(ev(d.name()));
        }
        if b.grid().map(|g| (g.path, g.cell)) != Some((vec![cell], sub)) {
            return Err(format!("L3 and the D-pad did not reach part {sub} of cell {cell}"));
        }
    }
    b.press(ev("a"));
    for _ in 0..=pts.len() {
        let Some(g) = b.grid() else { return Err("the grid closed".into()) };
        if g.chosen(w, &pts).is_some_and(|c| c.id == id) {
            b.press(ev("a"));
            return if b.grid().is_none() { Ok(()) } else { Err("A left the grid open".into()) };
        }
        b.press(ev("right"));
    }
    Err(format!("the D-pad did not reach {id} in cell {cell}"))
}

fn centre_of(r: Rect) -> (f32, f32) {
    let (x, y) = r.center();
    (x as f32, y as f32)
}

fn check_screen(b: &Bed, name: &str, data: &ScreenData, setup: &dyn Fn(&mut State)) -> usize {
    b.fresh(data, setup);
    let pts = b.points();
    let base = b.print();
    let w = Rect::new(0, 0, W, H);
    assert!(b.hint().starts_with(iq_pad::grid::HINT_OPEN), "{name}: the keys line: {}", b.hint());
    let bad = unreachable(&pts, w);
    assert!(bad.is_empty(), "{name}: unreachable {bad:?}");
    eprintln!("{name}: {} points: {:?}", pts.len(), pts.iter().map(|p| format!("{}={}", p.id, p.label)).collect::<Vec<_>>());
    let mut did = 0;
    for (k, p) in pts.iter().enumerate() {
        b.fresh(data, setup);
        let (x, y) = centre_of(p.rect);
        iq_ui::pad::click(b.win.window(), x, y);
        let mouse = b.print();
        b.fresh(data, setup);
        grid_click(b, &p.id, k % 3 == 1).unwrap_or_else(|e| panic!("{name}: the grid did not click {} ({}): {e}", p.id, p.label));
        let pad = b.print();
        assert_eq!(pad, mouse, "{name}: the grid's click on {} ({}) is the mouse's", p.id, p.label);
        did += (pad != base) as usize;
    }
    assert!(did * 2 >= pts.len(), "{name}: only {did} of {} clicks did something", pts.len());
    b.fresh(data, setup);
    let scanned = iq_ui::pointscan::scan(&b.win, None);
    assert!(!scanned.is_empty(), "{name}: the scan found the window's controls");
    let mut dead = vec![];
    for s in &scanned {
        let (cx, cy) = s.rect.center();
        if pts.iter().any(|p| p.rect.contains(cx, cy)) {
            continue;
        }
        dead.push(format!("{:?} {:?}", s.label, s.rect));
        b.fresh(data, setup);
        let (x, y) = centre_of(s.rect);
        iq_ui::pad::click(b.win.window(), x, y);
        assert_eq!(b.print(), base, "{name}: the mouse's click on {} at {:?} does something, and no grid point is there", s.label, s.rect);
    }
    eprintln!("{name}: {} mouse spots scanned, {} with no grid point (their click does nothing): {dead:?}", scanned.len(), dead.len());
    pts.len()
}

fn data(name: &str, key: &str, edit: &dyn Fn(&mut serde_json::Value)) -> ScreenData {
    let mut j = sample(key).unwrap_or_else(|| panic!("a sample {key}"));
    edit(&mut j);
    ScreenData::parse(name, &j).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn the_point_grid_reaches_and_clicks_everything_and_every_button_has_a_letter() {
    let root = std::env::temp_dir().join(format!("bobs_pointgrid_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    unsafe { iq_common::test_support::isolate_home(&root) };
    i_slint_backend_testing::init_no_event_loop();
    let win = ScreenWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(W as u32, H as u32));
    let app = Rc::new(RefCell::new(App::new(-1)));
    wire(&win, &app);
    win.show().unwrap();
    let b = Bed { win, app, rx: RefCell::new(None) };

    let none = || -> Setup { Box::new(|_: &mut State| {}) };
    let scrolled = || -> Setup {
        Box::new(|st: &mut State| {
            st.wheel(-4000.0);
        })
    };
    let same = |_: &mut serde_json::Value| {};
    let logbook = |j: &mut serde_json::Value| {
        j["logbook"] = serde_json::json!({"hour": "15:05", "aircraft": "Hurricane I", "duty": "Patrol Dover", "remarks": "Engaged a raid of Ju 88s over Dover; one damaged.", "claims": "1 Ju 88 damaged"});
    };
    let viewable = |j: &mut serde_json::Value| {
        j["view"] = serde_json::json!(true);
        j["logbook"] = serde_json::json!({"hour": "15:05", "aircraft": "Hurricane I", "duty": "Patrol Dover", "remarks": "A long patrol.", "claims": ""});
    };
    let mut live = data("rafdirectives", "rafdirectives", &same);
    if let ScreenData::Directives(d) = &mut live {
        d.live = true;
    }
    let screens: Vec<(&str, ScreenData, Setup)> = vec![
        ("end of day", data("enddayreview", "enddayreview", &same), none()),
        ("orders", data("orders", "orders", &same), none()),
        ("quick debrief", data("debrief", "debrief", &same), none()),
        ("quick debrief, View replay and the Log Book", data("debrief", "debrief", &viewable), none()),
        ("quick debrief, scrolled", data("debrief", "debrief", &viewable), scrolled()),
        ("campaign debrief", data("campdebrief", "campdebrief", &logbook), none()),
        ("plan results", data("planresults", "planresults", &same), none()),
        ("plan results (Luftwaffe)", data("planresults", "planresults_lw", &same), none()),
        ("briefing", data("briefing", "briefing", &same), none()),
        ("RAF directives", data("rafdirectives", "rafdirectives", &same), none()),
        ("RAF directives, scrolled", data("rafdirectives", "rafdirectives", &same), scrolled()),
        ("RAF directives (pilot)", data("rafdirectives", "rafdirectives_pilot", &same), none()),
        ("Luftwaffe directives", data("lwdirectives", "lwdirectives", &same), none()),
        ("Luftwaffe directives, scrolled", data("lwdirectives", "lwdirectives", &same), scrolled()),
        ("Luftwaffe directives (pilot)", data("lwdirectives", "lwdirectives_pilot", &same), none()),
        ("live directives", live.clone(), none()),
        ("intercept", data("intercept", "intercept", &same), none()),
        ("squadron list", data("squadlist", "squadlist", &same), none()),
        ("squadron list, scrolled", data("squadlist", "squadlist", &same), scrolled()),
        ("Geschwader list", data("geschwaderlist", "geschwaderlist", &same), none()),
        ("bases", data("bases", "bases", &same), none()),
        ("bases, a dossier", data("bases", "bases", &same), Box::new(|st: &mut State| st.use_point("dossier"))),
        ("bases (Luftwaffe)", data("bases", "bases_lw", &same), none()),
    ];
    let mut counts: Vec<(String, usize)> = vec![];
    for (name, d, setup) in &screens {
        let n = check_screen(&b, name, d, setup.as_ref());
        counts.push((name.to_string(), n));
    }
    let find = |name: &str| counts.iter().find(|c| c.0 == name).unwrap().1;
    let _ = find;
    b.fresh(&data("orders", "orders", &same), &|st: &mut State| st.card_open = true);
    assert!(b.app.borrow().help.help.open, "the card's flag opens the help");
    b.press(ev("rs"));
    assert!(b.grid().is_none(), "the help takes R3");
    b.press(ev("back"));
    assert!(!b.app.borrow().help.help.open && !b.app.borrow().st.as_ref().unwrap().card_open, "Back closes the help");
    let _ = CARD_CLOSE;
    let (_, d, s) = screens.iter().find(|x| x.0 == "bases, a dossier").unwrap();
    b.fresh(d, s.as_ref());
    assert!(b.app.borrow().st.as_ref().unwrap().view.dossier, "the dossier is on show");
    for (a, z) in [("squadron list", "squadron list, scrolled"), ("RAF directives", "RAF directives, scrolled")] {
        let (_, d, s) = screens.iter().find(|x| x.0 == a).unwrap();
        b.fresh(d, s.as_ref());
        let top: Vec<String> = b.points().into_iter().map(|p| p.id).collect();
        let (_, d, s) = screens.iter().find(|x| x.0 == z).unwrap();
        b.fresh(d, s.as_ref());
        let end: Vec<String> = b.points().into_iter().map(|p| p.id).collect();
        assert_ne!(top, end, "{z}: other rows are points");
        assert!(b.app.borrow().st.as_ref().unwrap().first > 0, "{z}: the wheel scrolled");
    }

    let orders = data("orders", "orders", &same);
    b.fresh(&orders, &|_: &mut State| {});
    let before = b.print();
    b.press(ev("rs"));
    b.press(ev("ls"));
    assert_eq!(b.grid().map(|g| g.depth()), Some(1));
    b.press(ev("b"));
    assert_eq!(b.grid().map(|g| g.depth()), Some(0));
    b.press(ev("b"));
    assert!(b.grid().is_none());
    assert_eq!(b.print(), before, "B closed the grid and did nothing else");
    assert!(b.hint().starts_with(iq_pad::grid::HINT_OPEN));
    let joy = |n: &str| PadEvent { pad: "evdev:js0".into(), name: n.into(), repeat: false };
    b.press(joy("rs"));
    assert!(b.grid().is_some_and(|g| g.stepped), "R3 opens the stepped grid on a joystick");
    b.press(joy("b"));
    assert!(b.grid().is_none());
    b.app.borrow_mut().pad_on = false;
    refresh(&b.win, &mut b.app.borrow_mut());
    assert!(!b.hint().contains("R3"), "{}", b.hint());
    b.app.borrow_mut().pad_on = true;
    refresh(&b.win, &mut b.app.borrow_mut());

    for (name, d, setup) in &screens {
        b.fresh(d, setup.as_ref());
        let bs = b.app.borrow().st.as_ref().unwrap().buttons();
        let mut l: Vec<String> = bs.iter().map(|x| x.mn.to_lowercase()).collect();
        assert!(l.iter().all(|x| x.chars().count() == 1), "{name}: every button has a letter: {bs:?}");
        l.sort();
        l.dedup();
        assert_eq!(l.len(), bs.len(), "{name}: no letter twice: {bs:?}");
        for x in &bs {
            b.fresh(d, setup.as_ref());
            let mut a = b.app.borrow_mut();
            let st = a.st.as_mut().unwrap();
            assert!(st.letter(x.mn.chars().next().unwrap()), "{name}: {} answers its letter", x.label());
            if !matches!(x.id, "open" | "dossier" | "back") || !matches!(st.data, ScreenData::Table(_)) {
                assert_eq!(st.outcome, Some(x.outcome.clone()), "{name}: the letter of {} used it", x.label());
            }
        }
        eprintln!("{name}: {} buttons, letters {l:?}", bs.len());
    }
    eprintln!("POINTS PER SCREEN {counts:?}");
    let _ = std::fs::remove_dir_all(&root);
}
