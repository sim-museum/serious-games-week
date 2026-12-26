// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use bob_launcher::app::{pad_events, refresh, wire, App, LauncherWindow};
use bob_launcher::model::{Screen, State, TABS};
use bob_launcher::padlayer::{visible_rows, BobPad, CARD_CLOSE};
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
    root: PathBuf,
    win: LauncherWindow,
    app: Rc<RefCell<App>>,
}

fn getter(root: &Path) -> Box<dyn Fn(&str) -> Option<String>> {
    let r = root.to_string_lossy().to_string();
    Box::new(move |k| match k {
        "HOME" => Some(r.clone()),
        "XDG_CONFIG_HOME" => Some(format!("{r}/.config")),
        "BOB_PLAYER_DIR" => Some(format!("{r}/player")),
        "BOB_DRIVE_C" => Some(format!("{r}/c")),
        _ => None,
    })
}

impl Bed {
    fn fresh(&self, guest: bool, plan: bool, setup: &dyn Fn(&mut State)) {
        let _ = std::fs::remove_dir_all(self.root.join(".config"));
        let plan = plan.then(|| iq_sgwplay::seats::Plan::new("bob", "host", vec![]));
        let mut a = App::new(State::new(getter(&self.root), guest, plan));
        let w = self.win.window();
        w.set_fullscreen(false);
        w.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor: 1.0 });
        w.set_size(slint::PhysicalSize::new(W as u32, H as u32));
        a.zoom.apply(w);
        a.st.fit(visible_rows(H));
        setup(&mut a.st);
        a.pad_on = true;
        a.follow = iq_pad::hints::Follow::fixed(iq_pad::InputKind::Pad);
        *self.app.borrow_mut() = a;
        refresh(&self.win, &mut self.app.borrow_mut());
    }

    fn print(&self) -> String {
        let a = self.app.borrow();
        let s = &a.st;
        format!(
            "{:?} {:?} first={} rows={:?} bottom={:?} note={:?} card={} edit={:?} save={} out={:?} zoom={} full={} size={} win={:?}",
            s.screen, s.cur, s.first, s.rows(), s.bottom(), s.note, s.card_open, s.editing, s.save_sel, a.outcome, a.zoom.zoom, a.win_mode.is_full, a.win_mode.size_text(), self.win.window().size()
        )
    }

    fn points(&self) -> Vec<Point> {
        let mut a = self.app.borrow_mut();
        let g = BobPad { st: &mut a.st, w: W, h: H };
        g.grid_points()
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

fn check_screen(b: &Bed, name: &str, guest: bool, plan: bool, setup: &dyn Fn(&mut State)) -> usize {
    b.fresh(guest, plan, setup);
    let pts = b.points();
    let base = b.print();
    let w = Rect::new(0, 0, W, H);
    assert!(b.hint().starts_with(iq_pad::grid::HINT_OPEN), "{name}: the keys line: {}", b.hint());
    let bad = unreachable(&pts, w);
    assert!(bad.is_empty(), "{name}: unreachable {bad:?}");
    eprintln!("{name}: {} points: {:?}", pts.len(), pts.iter().map(|p| format!("{}={}", p.id, p.label)).collect::<Vec<_>>());
    let mut did = 0;
    for (k, p) in pts.iter().enumerate() {
        b.fresh(guest, plan, setup);
        let (x, y) = centre_of(p.rect);
        iq_ui::pad::click(b.win.window(), x, y);
        let mouse = b.print();
        b.fresh(guest, plan, setup);
        grid_click(b, &p.id, k % 3 == 1).unwrap_or_else(|e| panic!("{name}: the grid did not click {} ({}): {e}", p.id, p.label));
        let pad = b.print();
        assert_eq!(pad, mouse, "{name}: the grid's click on {} ({}) is the mouse's", p.id, p.label);
        did += (pad != base) as usize;
    }
    assert!(did * 2 >= pts.len(), "{name}: only {did} of {} clicks did something", pts.len());
    b.fresh(guest, plan, setup);
    let scanned = iq_ui::pointscan::scan(&b.win, None);
    assert!(!scanned.is_empty(), "{name}: the scan found the window's controls");
    let mut dead = vec![];
    for s in &scanned {
        let (cx, cy) = s.rect.center();
        if pts.iter().any(|p| p.rect.contains(cx, cy)) {
            continue;
        }
        dead.push(format!("{:?} {:?}", s.label, s.rect));
        b.fresh(guest, plan, setup);
        let (x, y) = centre_of(s.rect);
        iq_ui::pad::click(b.win.window(), x, y);
        assert_eq!(b.print(), base, "{name}: the mouse's click on {} at {:?} does something, and no grid point is there", s.label, s.rect);
    }
    eprintln!("{name}: {} mouse spots scanned, {} with no grid point (their click does nothing): {dead:?}", scanned.len(), dead.len());
    pts.len()
}

#[test]
fn the_point_grid_reaches_and_clicks_everything_and_every_row_has_a_letter() {
    let root = std::env::temp_dir().join(format!("bobl_pointgrid_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    unsafe { iq_common::test_support::isolate_home(&root) };
    std::fs::create_dir_all(root.join("player/SAVEGAME")).unwrap();
    std::fs::create_dir_all(root.join("player/VIDEOS")).unwrap();
    for n in ["SAVEGAME/Adler.BSL", "SAVEGAME/Kenley.BSR", "VIDEOS/raid 1.acmi", "VIDEOS/raid 2.acmi"] {
        std::fs::write(root.join("player").join(n), "x").unwrap();
    }
    i_slint_backend_testing::init_no_event_loop();
    let win = LauncherWindow::new().unwrap();
    win.window().set_size(slint::PhysicalSize::new(W as u32, H as u32));
    let app = Rc::new(RefCell::new(App::new(State::new(getter(&root), false, None))));
    wire(&win, &app);
    win.show().unwrap();
    let b = Bed { root: root.clone(), win, app };

    let on = |s: Screen| -> Setup { Box::new(move |st: &mut State| st.set_screen(s)) };
    let scrolled = |s: Screen| -> Setup {
        Box::new(move |st: &mut State| {
            st.set_screen(s);
            st.wheel(-4000.0);
        })
    };
    let mut counts: Vec<(String, usize)> = vec![];
    let screens: Vec<(&str, bool, bool, Setup)> = vec![
        ("Quick mission", false, false, on(Screen::Quick)),
        ("Campaign", false, false, on(Screen::Campaign)),
        ("Campaign, scrolled", false, false, scrolled(Screen::Campaign)),
        ("Load", false, false, on(Screen::Load)),
        ("Replay", false, false, on(Screen::Replay)),
        ("Settings", false, false, on(Screen::Settings)),
        ("Settings, scrolled", false, false, scrolled(Screen::Settings)),
        ("Menu", false, false, Box::new(|st: &mut State| st.toggle_menu())),
        ("Menu, scrolled", false, false, Box::new(|st: &mut State| {
            st.toggle_menu();
            st.wheel(-4000.0);
        })),
        ("Your seat (a guest)", true, false, Box::new(|_: &mut State| {})),
        ("Typing the pilot name", false, false, Box::new(|st: &mut State| {
            st.set_screen(Screen::Campaign);
            st.use_point("row:c_pilot");
        })),
    ];
    for (name, guest, plan, setup) in &screens {
        let n = check_screen(&b, name, *guest, *plan, setup.as_ref());
        counts.push((name.to_string(), n));
    }
    let find = |name: &str| counts.iter().find(|c| c.0 == name).unwrap().1;
    let _ = find;
    b.fresh(false, false, &|st: &mut State| st.card_open = true);
    assert!(b.app.borrow().help.open, "the card's flag opens the help");
    b.press(ev("rs"));
    assert!(b.grid().is_none(), "the help takes R3");
    b.press(ev("back"));
    assert!(!b.app.borrow().help.open && !b.app.borrow().st.card_open, "Back closes the help");
    let _ = CARD_CLOSE;
    b.fresh(false, false, &|st: &mut State| st.set_screen(Screen::Settings));
    let top = b.points();
    b.fresh(false, false, &|st: &mut State| {
        st.set_screen(Screen::Settings);
        st.wheel(-4000.0);
    });
    let end = b.points();
    assert!(end.iter().any(|p| p.id == "row:reset") && !top.iter().any(|p| p.id == "row:reset"), "the scrolled list's points are its rows on show");
    b.fresh(true, false, &|_: &mut State| {});
    assert_eq!(b.points().iter().filter(|p| p.id.starts_with("tab:")).count(), 1, "a guest sees only Your seat");

    b.fresh(false, false, &|_: &mut State| {});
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

    for (guest, screens) in [(false, TABS.iter().copied().chain([Screen::Menu]).collect::<Vec<_>>()), (true, vec![Screen::Seat])] {
        for s in screens {
            b.fresh(guest, true, &move |st: &mut State| if s == Screen::Menu { st.toggle_menu() } else if !guest { st.set_screen(s) });
            let a = b.app.borrow();
            let (tabs, rows) = a.st.marks();
            let mut heads: Vec<String> = tabs.iter().map(|t| t.1.to_lowercase()).collect();
            assert!(heads.iter().all(|h| !h.is_empty()), "every screen has a letter: {tabs:?}");
            heads.sort();
            heads.dedup();
            assert_eq!(heads.len(), tabs.len(), "the screens' letters are unique: {tabs:?}");
            let n = a.st.rows().len() + a.st.bottom().is_some() as usize;
            assert_eq!(rows.len(), n, "{s:?}: a mark for every row and the button");
            let mut l: Vec<String> = rows.iter().map(|r| r.1.to_lowercase()).collect();
            assert!(l.iter().all(|x| !x.is_empty()), "{s:?}: every row and button has a letter: {rows:?}");
            l.sort();
            l.dedup();
            assert_eq!(l.len(), rows.len(), "{s:?}: no letter twice: {rows:?}");
            eprintln!("{s:?}: {} letters", rows.len());
        }
    }
    eprintln!("POINTS PER SCREEN {counts:?}");
    let _ = std::fs::remove_dir_all(&root);
}
