// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use slint::{ComponentHandle, SharedString};

use crate::charts::scene_of;
use crate::dash::Dash;
use crate::ui::{DashState, DashWindow, Launcher, State};

#[derive(Default)]
pub struct DashHolder {
    pub dash: Option<Dash>,
    pub error: Option<String>,
    pub wh: (f64, f64),
    pub wwh: (f64, f64),
    pub hot: Vec<(crate::scene::Rect, crate::dashview::Hot)>,
    pub dirty: bool,
    pub last_fill: Option<std::time::Instant>,
    pub whot: Vec<(crate::scene::Rect, crate::dashview::Hot)>,
    pub timer: Option<Rc<slint::Timer>>,
    pub window: Option<DashWindow>,
    pub zoom: Option<iq_ui::textzoom::TextZoom>,
    pub full_screen: bool,
    pub logged: (bool, bool, bool, u64, u64, u64),
    pub start_note: Option<String>,
}

pub fn default_port() -> u16 {
    std::env::var("JM_TELEMETRY_PORT").ok().and_then(|v| v.parse().ok()).unwrap_or(crate::launch::TELEMETRY_PORT)
}

pub fn ensure(h: &mut DashHolder, port: u16) {
    if h.dash.is_none() {
        match Dash::listen(port) {
            Ok(d) => {
                h.dash = Some(d);
                h.error = None;
            }
            Err(e) => h.error = Some(e),
        }
    }
}

pub fn status(h: &DashHolder) -> String {
    match (&h.dash, &h.error) {
        (_, Some(e)) => format!("The telemetry stream cannot be listened to ({e})."),
        (Some(d), _) if d.frames == 0 && h.window.is_some() => match &h.start_note {
            Some(n) => n.clone(),
            None => format!("Waiting for the drive's first data (listening on 127.0.0.1:{}).", d.port),
        },
        (Some(d), _) if d.frames == 0 => format!("Listening on 127.0.0.1:{}. Start a drive with the Telemetry window box ticked on the Drive page.", d.port),
        (Some(d), _) => {
            let note = d.note.as_ref().filter(|(_, t)| t.elapsed().as_secs() < 4).map(|(s, _)| format!(" \u{b7} {s}")).unwrap_or_default();
            let csv = match (&d.log.path, d.log.active()) {
                (Some(p), true) => format!(" \u{b7} Telemetry CSV File: {}", p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()),
                _ if d.model.logging => " \u{b7} Telemetry CSV File: starts with the next sample".to_string(),
                _ => String::new(),
            };
            format!("{} \u{b7} {} \u{b7} {} samples{}{csv}{note}", d.track, d.car, d.frames, if d.ended { " \u{b7} the session ended" } else { "" })
        }
        _ => "Not listening.".into(),
    }
}

fn fill(h: &mut DashHolder, s: &DashState, win: bool) {
    s.set_status(SharedString::from(status(h)));
    let (w, hh) = if win { h.wwh } else { h.wh };
    if w >= 4.0 && hh >= 4.0 {
        let live = h.dash.as_ref().is_some_and(|d| d.last_rx.is_some_and(|t| t.elapsed().as_secs_f64() < 1.0));
        let model = h.dash.as_ref().map(|d| &d.model);
        let empty = crate::dashmodel::DashModel::new();
        let (p, hot) = crate::dashview::View::new(model.unwrap_or(&empty), w, hh, live).paint();
        s.set_scene(scene_of(&p));
        if win { h.whot = hot } else { h.hot = hot }
    }
}

pub fn click(h: &mut DashHolder, x: f64, y: f64, win: bool) -> bool {
    use crate::dashview::{Hot, DH, DW};
    let (w, hh) = if win { h.wwh } else { h.wh };
    let (dx, dy) = (x / (w / DW), y / (hh / DH));
    let act = (if win { &h.whot } else { &h.hot }).iter().find(|(r, _)| dx >= r[0] && dx <= r[0] + r[2] && dy >= r[1] && dy <= r[1] + r[3]).map(|(_, a)| *a);
    let (Some(a), Some(d)) = (act, h.dash.as_mut()) else { return false };
    if let Hot::Go(k) = a {
        d.trainer_go(k);
        return true;
    }
    let m = &mut d.model;
    match a {
        Hot::Go(_) => {}
        Hot::NextLeft => m.left = (m.left + 1) % crate::dashmodel::LEFT_MODULES.len(),
        Hot::NextPage => m.dash_page = (m.dash_page + 1) % crate::dashmodel::DASH_PAGES.len(),
        Hot::NextTech => m.tech = (m.tech + 1) % crate::dashmodel::TECH_MODULES.len(),
        Hot::ToggleAvg => m.avg_mode = !m.avg_mode,
    }
    true
}

pub fn key(h: &mut DashHolder, k: &str) -> bool {
    h.dash.as_mut().is_some_and(|d| d.key(k))
}

pub fn push(h: &mut DashHolder, win: &Launcher) {
    fill(h, &win.global::<DashState>(), false);
    if let Some(w) = h.window.as_ref().map(|w| w.clone_strong()) {
        fill(h, &w.global::<DashState>(), true);
    }
}

pub fn tick(st: &Rc<RefCell<State>>, win: &Launcher) {
    let got = st.borrow_mut().dash.dash.as_mut().map_or(0, |d| d.poll());
    let keyed = st.borrow_mut().dash.dash.as_mut().is_some_and(|d| d.take_game_keys());
    log_stream(&mut st.borrow_mut().dash);
    let mut b = st.borrow_mut();
    let h = &mut b.dash;
    if got > 0 || keyed {
        h.dirty = true;
    }
    if h.dirty && h.last_fill.is_none_or(|t| t.elapsed().as_millis() >= 70) {
        h.dirty = false;
        h.last_fill = Some(std::time::Instant::now());
        if &*win.get_page() == "dash" {
            fill(h, &win.global::<DashState>(), false);
        } else {
            h.dirty = false;
        }
        if let Some(w) = h.window.as_ref().map(|w| w.clone_strong()) {
            fill(h, &w.global::<DashState>(), true);
        }
    }
}

pub fn wire(st: &Rc<RefCell<State>>, win: &Launcher) {
    let g = win.global::<DashState>();
    let (st2, wk) = (st.clone(), win.as_weak());
    g.on_resized(move |w, h| {
        if st2.borrow().dash.wh == (w as f64, h as f64) { return }
        st2.borrow_mut().dash.wh = (w as f64, h as f64);
        if let Some(win) = wk.upgrade() {
            push(&mut st2.borrow_mut().dash, &win);
        }
    });
    let (st2, wk) = (st.clone(), win.as_weak());
    g.on_shown(move || {
        ensure(&mut st2.borrow_mut().dash, default_port());
        if let Some(win) = wk.upgrade() {
            push(&mut st2.borrow_mut().dash, &win);
        }
    });
    let (st2, wk) = (st.clone(), win.as_weak());
    g.on_clicked(move |x, y| {
        let hit = dash_click(&st2, x as f64, y as f64, false);
        if let (true, Some(win)) = (hit, wk.upgrade()) { push(&mut st2.borrow_mut().dash, &win); }
    });
    let timer = Rc::new(slint::Timer::default());
    let (st2, wk) = (st.clone(), win.as_weak());
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(33), move || {
        if let Some(win) = wk.upgrade() {
            tick(&st2, &win);
        }
    });
    st.borrow_mut().dash.timer = Some(timer);
}

fn log_stream(h: &mut DashHolder) {
    let Some(d) = &h.dash else { return };
    let l = &mut h.logged;
    if l.2 { return }
    if d.starts > l.5 && d.frames > l.4 && !l.0 { eprintln!("launcher telemetry: stream start (JRMS): {} {}", d.track, d.car); l.0 = true; }
    if d.frames > l.4 && !l.1 { eprintln!("launcher telemetry: samples arriving (JRMD)"); l.1 = true; }
    if d.ends > l.3 { eprintln!("launcher telemetry: stream end (JRME) after {} samples", d.frames - l.4); l.2 = true; }
}

fn dash_click(st: &Rc<RefCell<State>>, x: f64, y: f64, win: bool) -> bool {
    click(&mut st.borrow_mut().dash, x, y, win)
}

pub fn open_window(st: &Rc<RefCell<State>>) {
    {
        let h = &mut st.borrow_mut().dash;
        if let Some(d) = h.dash.as_mut() { d.clear(); }
        h.dirty = true;
        if let Some(w) = h.window.as_ref().map(|w| w.clone_strong()) { fill(h, &w.global::<DashState>(), true); }
    }
    { let h = &mut st.borrow_mut().dash; h.logged = (false, false, false, h.dash.as_ref().map_or(0, |d| d.ends), h.dash.as_ref().map_or(0, |d| d.frames), h.dash.as_ref().map_or(0, |d| d.starts)); }
    if st.borrow().dash.window.is_some() { return }
    let w = match DashWindow::new() { Ok(w) => w, Err(e) => { eprintln!("launcher telemetry: no window ({e})"); return } };
    w.set_ui_scale(st.borrow().font_scale());
    let (st2, wk) = (st.clone(), w.as_weak());
    w.on_text_size(move |d| {
        st2.borrow_mut().text_step(d);
        if let Some(l) = st2.borrow().launcher.upgrade() { st2.borrow().sync(&l); }
        if let Some(w) = wk.upgrade() { fill(&mut st2.borrow_mut().dash, &w.global::<DashState>(), true); }
    });
    let st2 = st.clone();
    w.on_toggle_full_screen(move || {
        st2.borrow_mut().toggle_full_screen(true);
    });
    let g = w.global::<DashState>();
    let (st2, wk) = (st.clone(), w.as_weak());
    g.on_resized(move |ww, hh| {
        if st2.borrow().dash.wwh == (ww as f64, hh as f64) { return }
        st2.borrow_mut().dash.wwh = (ww as f64, hh as f64);
        if let Some(w) = wk.upgrade() { fill(&mut st2.borrow_mut().dash, &w.global::<DashState>(), true); }
    });
    let (st2, wk) = (st.clone(), w.as_weak());
    g.on_shown(move || {
        if let Some(w) = wk.upgrade() { fill(&mut st2.borrow_mut().dash, &w.global::<DashState>(), true); }
    });
    let (st2, wk) = (st.clone(), w.as_weak());
    g.on_clicked(move |x, y| {
        let hit = dash_click(&st2, x as f64, y as f64, true);
        if let (true, Some(w)) = (hit, wk.upgrade()) { fill(&mut st2.borrow_mut().dash, &w.global::<DashState>(), true); }
    });
    let (st2, wk) = (st.clone(), w.as_weak());
    g.on_key(move |k| {
        let hit = key(&mut st2.borrow_mut().dash, &k);
        if let (true, Some(w)) = (hit, wk.upgrade()) { fill(&mut st2.borrow_mut().dash, &w.global::<DashState>(), true); }
    });
    crate::padlayer::wire_window(st, &w);
    crate::help::wire_window(st, &w);
    if let Err(e) = w.show() { eprintln!("launcher telemetry: window not shown ({e})"); return }
    fill(&mut st.borrow_mut().dash, &w.global::<DashState>(), true);
    eprintln!("launcher telemetry: window opened");
    st.borrow_mut().dash.window = Some(w);
    st.borrow_mut().dash.full_screen = false;
    let st2 = st.clone();
    slint::Timer::single_shot(std::time::Duration::from_millis(30), move || st2.borrow_mut().apply_dash_zoom());
}

pub fn close_window(st: &Rc<RefCell<State>>) {
    if let Some(d) = st.borrow_mut().dash.dash.as_mut() {
        d.stop_log();
    }
    let w = st.borrow_mut().dash.window.take();
    st.borrow_mut().dash.zoom = None;
    if let Some(w) = w {
        let _ = w.hide();
        eprintln!("launcher telemetry: window closed");
    }
}
