// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use iq_pad::dev::PadSource;
use iq_pad::screen::Dispatcher;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::core::{UiCmd, User};
use crate::help::{translate, KeyAct};
use crate::model::{Outcome, State};
use crate::padlayer;
use crate::proto::{self, ScreenData};
use crate::server::{self, Auto, AutoOpts};

slint::include_modules!();

pub const MIN_LAYOUT: (f32, f32) = (760.0, 520.0);

pub const CARD_LINES: &str = "Combat Flight Sim 1940: plain screens\n\
Enter, Space or Alt + the underlined letter  use a button\n\
Up / Down  move over the messages or rows      Left / Right  change the value of a row, or move between buttons\n\
Enter on a row  the next value (a tick flips)      Directives: Alt + I  issue them, Alt + B  back; Intercept: Alt + I, F, T, D\n\
Briefing: Up / Down  unit, Left / Right  your seat, Alt + F  fly, Alt + S  Sim Config; Plan: Alt + O  OK, Alt + B  back\n\
Map dialogs: Up / Down  move between the filters, the column titles and the rows; Left / Right  choose; Enter  sort, change or open; Tab / Shift+Tab  next / previous filter value; Alt + C or Esc  close\n\
Page Up / Page Down  page the text      Ctrl + / - / 0  text size      F1  this card\n\
\n\
Pad: D-pad  move      A  use      B  back      LT / RT  page the text";

pub struct App {
    pub st: Option<State>,
    pub id: u64,
    pub d: Dispatcher,
    pub zoom: iq_ui::textzoom::TextZoom,
    pub source: Box<dyn PadSource>,
    pub pad_on: bool,
    pub follow: iq_pad::hints::Follow,
    pub monitor: i64,
    pub users: Option<Sender<User>>,
    pub aid_strip: Option<std::path::PathBuf>,
    aid_seen: Option<std::time::SystemTime>,
    aid_rows: (Vec<(String, [u8; 3], String, bool)>, Vec<String>),
    last_size: (i32, i32),
    pub menu: Option<i64>,
    pub rect: Option<(i32, i32, u32, u32)>,
    placed: Option<Place>,
    pub help: crate::help::ScreensHelp,
    thumb_img: Option<(usize, slint::Image)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    Full(i64),
    Beside,
    Plain,
    Rect(i32, i32, u32, u32),
}

pub fn parse_rect(v: &str) -> Option<(i32, i32, u32, u32)> {
    let p: Vec<&str> = v.split(',').map(str::trim).collect();
    if p.len() != 4 {
        return None;
    }
    let (w, h): (u32, u32) = (p[2].parse().ok()?, p[3].parse().ok()?);
    (w >= 200 && h >= 150).then_some((p[0].parse().ok()?, p[1].parse().ok()?, w, h))
}

pub fn place(live: bool, seat: i64, menu: Option<i64>) -> Place {
    if seat < 0 {
        return Place::Plain;
    }
    match menu {
        _ if !live => Place::Full(seat),
        Some(m) if m >= 0 && m != seat => Place::Full(m),
        _ => Place::Beside,
    }
}

fn is_live(d: &ScreenData) -> bool {
    d.is_live() && !matches!(d, ScreenData::Table(t) if t.name == "seats")
}

fn put(win: &ScreenWindow, p: Place) {
    match p {
        Place::Full(m) => {
            iq_ui::monitor::fullscreen_on(win.window(), m);
        }
        Place::Plain => {}
        Place::Rect(x, y, w, h) => {
            iq_ui::monitor::fullscreen_on(win.window(), -1);
            win.window().set_size(slint::PhysicalSize::new(w, h));
            win.window().set_position(slint::PhysicalPosition::new(x, y));
        }
        Place::Beside => {
            use slint::winit_030::{winit, WinitWindowAccessor};
            iq_ui::monitor::fullscreen_on(win.window(), -1);
            let geo = win.window().with_winit_window(|ww: &winit::window::Window| {
                let m = ww.current_monitor().or_else(|| ww.primary_monitor())?;
                Some((m.position().x, m.position().y, m.size().width as i32, m.size().height as i32, m.scale_factor()))
            });
            if let Some(Some((mx, my, mw, mh, sf))) = geo {
                let w = ((mw as f32 * 0.36) as i32).max((MIN_LAYOUT.0 as f64 * sf) as i32).min(mw);
                let h = (mh - (80.0 * sf) as i32).max((MIN_LAYOUT.1 as f64 * sf) as i32).min(mh);
                win.window().set_size(slint::PhysicalSize::new(w as u32, h as u32));
                win.window().set_position(slint::PhysicalPosition::new(mx + mw - w, my + (mh - h) / 2));
            }
        }
    }
}

impl App {
    pub fn new(monitor: i64) -> App {
        App {
            st: None,
            id: 0,
            d: padlayer::new_dispatcher(),
            zoom: iq_ui::textzoom::TextZoom::load("bob", MIN_LAYOUT),
            source: Box::new(iq_pad::dev::InjectedPads::new()),
            pad_on: false,
            follow: iq_pad::hints::Follow::last_used(iq_pad::InputKind::KeyboardMouse),
            monitor,
            users: None,
            aid_strip: None,
            aid_seen: None,
            aid_rows: (vec![], vec![]),
            last_size: (0, 0),
            menu: None,
            rect: None,
            placed: None,
            help: crate::help::ScreensHelp::default(),
            thumb_img: None,
        }
    }

    pub fn show(&mut self, id: u64, data: ScreenData) {
        self.id = id;
        let mut st = State::new(data);
        st.primary_first();
        self.st = Some(st);
        self.d = padlayer::new_dispatcher();
    }
}

fn size_of(win: &ScreenWindow) -> (i32, i32) {
    let s = win.window().size().to_logical(win.window().scale_factor());
    (s.width as i32, s.height as i32)
}

pub const PAD_KEYS: &str = "D-pad  move    A  use    B  back    LT / RT  page the text    Back  help";

fn keys_hint(st: &State) -> String {
    if matches!(st.data, ScreenData::Thumbnail(_)) {
        return "Arrows  move the map    Click  centre the map there    Enter  centre on the box    Alt+C or Esc  Close    F1  keys".into();
    }
    if matches!(&st.data, ScreenData::Directives(d) if d.name == "pageform") {
        return "Up/Down  row    Left/Right  change    Enter  next value or button    Alt+letter  button    Esc  Close    F1  keys".into();
    }
    if let ScreenData::Table(t) = &st.data {
        if t.name == "seats" && t.buttons.iter().any(|b| b == "leavegame") {
            return "Up/Down  move    Left/Right  Seats, Players, Chat    Enter  sort    Alt+T  take    Alt+C  chat    Alt+R  your seat    Alt+G  leave the game    F1  keys".into();
        }
        return if st.view.dossier {
            "Esc  back to the list    Up/Down  page the text    Alt+C  Close    F1  keys".into()
        } else if !t.commands.is_empty() {
            "Up/Down  move    Left/Right  Commands or Messages    Enter  open    Alt+letter  command or button    Esc  Close    F1  keys".into()
        } else if t.open {
            let alts: Vec<String> = st.buttons().iter().filter(|b| b.id != "close").map(|b| format!("Alt+{}  {}", b.mn.to_ascii_uppercase(), b.label())).collect();
            let lr = if t.tabs.len() > 1 { "tab, choose" } else { "choose" };
            format!("Up/Down  move    Left/Right  {lr}    Enter  sort, change, open    {}    Alt+C or Esc  Close    F1  keys", alts.join("    ")).replace("        ", "    ")
        } else if t.cur_tab().rows.iter().all(|r| r.detail.is_empty()) && t.tabs.len() == 1 {
            "Up/Down  move    Enter  sort    Alt+C or Esc  Close    F1  keys".into()
        } else if t.tabs.iter().all(|x| x.rows.iter().all(|r| r.detail.is_empty())) {
            "Up/Down  move    Left/Right  tab    Enter  sort    Alt+C or Esc  Close    F1  keys".into()
        } else {
            "Up/Down  move    Left/Right  tab    Enter  dossier    Alt+D  Dossier    Alt+C or Esc  Close    F1  keys".into()
        };
    }
    if matches!(&st.data, ScreenData::Directives(d) if d.live) {
        return "Up/Down  row    Left/Right  change    Enter  next value    Alt+C or Esc  Close    F1  keys".into();
    }
    if matches!(st.data, ScreenData::Briefing(_)) {
        "Up/Down  unit    Left/Right  your seat    Enter  select    Alt+F  Fly    Alt+S  Sim Config    Alt+B  Back    F1  keys".into()
    } else if matches!(st.data, ScreenData::PlanResults(_)) {
        "Up/Down  scroll the list    Left/Right  buttons    Enter  use    Alt+O  OK    Alt+B  Back to the directives    F1  keys".into()
    } else if st.has_list() {
        "Up/Down  messages    Enter  OK    Alt+O  OK    PgUp/PgDn  page    F1  keys    Ctrl +/-  text size".into()
    } else if st.is_editable_form() {
        "Up/Down  row    Left/Right  change    Enter  next value or button    Alt+letter  button    F1  keys".into()
    } else if st.has_form() {
        "Up/Down  scroll    Enter  OK    Alt+O  OK    F1  keys    Ctrl +/-  text size".into()
    } else {
        "Enter  OK    Alt+O  OK    F1  keys    Ctrl +/-  text size".into()
    }
}

pub const AIDS_USED: &str = "Aids used";

pub fn refresh(win: &ScreenWindow, a: &mut App) {
    let size = size_of(win);
    a.last_size = size;
    if let Some(p) = a.aid_strip.clone() {
        let m = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
        if m != a.aid_seen {
            a.aid_seen = m;
            a.aid_rows = crate::launch::read_aid_strip(&p);
        }
    }
    {
        let debrief = a.st.as_ref().is_some_and(|s| matches!(s.data.name(), "debrief" | "campdebrief"));
        let (rows, report) = &a.aid_rows;
        let colour_of = |name: &str| rows.iter().find(|r| r.0 == name).map_or([200, 200, 200], |r| r.1);
        let v: Vec<AidStripRow> = if debrief {
            report.iter().map(|l| { let (n, t) = l.split_once(": ").unwrap_or(("", l)); let c = colour_of(n); AidStripRow { name: n.into(), colour: slint::Color::from_rgb_u8(c[0], c[1], c[2]), text: t.into(), any: !t.starts_with("no aids") } }).collect()
        } else {
            vec![]
        };
        win.set_aid_title(AIDS_USED.into());
        win.set_aid_rows(slint::ModelRc::new(slint::VecModel::from(v)));
    }
    let pad = a.pad_on && a.follow.kind().is_pad();
    if let Some(st) = a.st.as_mut() {
        st.pad_hints = pad;
    }
    a.help.sync(a.st.as_ref(), pad);
    if a.help.help.open {
        help_push(win, &a.help.help.view());
    }
    let Some(st) = a.st.as_mut() else { return };
    st.win_w = size.0;
    st.fit(padlayer::visible_rows(st, size.1));
    set_thumb(win, st, size, &mut a.thumb_img);
    let mut rows: Vec<RowView> = vec![];
    let rv = |cols: &[String; 5], header: bool, selected: bool| RowView { a: cols[0].clone().into(), b: cols[1].clone().into(), c: cols[2].clone().into(), d: cols[3].clone().into(), e: cols[4].clone().into(), selected, header };
    if let Some(h) = st.header() {
        rows.push(rv(&h, true, false));
    }
    let all = st.data_rows();
    let end = (st.first + st.visible).min(all.len());
    for r in &all[st.first.min(end)..end] {
        rows.push(rv(&r.cols, r.header, r.selected));
    }
    let lw = padlayer::list_w(st, size.0);
    let cx: Vec<f32> = padlayer::col_x(st, lw).to_vec();
    let body = st.body();
    let br = padlayer::body_rect(st, size.0, size.1);
    win.set_heading(st.heading().into());
    win.set_sub(st.sub().into());
    win.set_rows(ModelRc::new(VecModel::from(rows)));
    win.set_col_x(ModelRc::new(VecModel::from(cx)));
    win.set_stacked(st.has_list());
    win.set_margin(padlayer::MARGIN as f32);
    win.set_list_y(padlayer::list_top(st) as f32);
    win.set_list_w(lw as f32);
    win.set_row_h(padlayer::row_h(st) as f32);
    win.set_show_body(body.is_some());
    win.set_body_x(br.x as f32);
    win.set_body_y(br.y as f32);
    win.set_body_w(br.w as f32);
    win.set_body_h(br.h as f32);
    let (bt, bb) = body.unwrap_or_default();
    win.set_body_title(bt.into());
    win.set_body(bb.into());
    let view_h = (br.h - 80) as f32;
    st.body_page = (view_h * 0.8).max(40.0);
    st.body_max = (win.get_body_text_h() - view_h + 8.0).max(0.0);
    st.body_scroll = st.body_scroll.min(st.body_max);
    win.set_body_scroll(st.body_scroll);
    let btn = |r: iq_common::zoom::Rect, pre: &str, mn: &str, post: &str| BtnView { pre: pre.into(), mn: mn.into(), post: post.into(), x: r.x as f32, y: r.y as f32, w: r.w as f32, h: r.h as f32 };
    let bv: Vec<BtnView> = st.buttons().iter().enumerate().map(|(i, b)| btn(padlayer::btn_rect(st, i, size.0, size.1), b.pre, b.mn, b.post)).collect();
    win.set_buttons(ModelRc::new(VecModel::from(bv)));
    set_table(win, st, size);
    let n = st.count();
    let shown = st.visible.min(n);
    let (bx, by, bh) = if let ScreenData::Table(_) = &st.data {
        let l = padlayer::tl(st, size.0, size.1);
        (size.0 - padlayer::MARGIN + 8, l.row0_y, shown as i32 * padlayer::T_ROW - 6)
    } else {
        let r0 = padlayer::row_rect(st, 0, size.0);
        (r0.x + r0.w + 8, r0.y, shown as i32 * padlayer::row_h(st) - 6)
    };
    win.set_first_row(st.first.min(n) as i32);
    win.set_row_count(n as i32);
    win.set_rows_shown(shown as i32);
    win.set_bar_x(bx as f32);
    win.set_bar_y(by as f32);
    win.set_bar_h(bh.max(0) as f32);
    win.set_info(SharedString::from(st.info()));
    let pad = padlayer::hint(st, &a.d, size);
    let hint = if a.d.grid.is_some() {
        pad
    } else if a.pad_on && a.follow.kind().is_pad() {
        format!("{pad}    {PAD_KEYS}")
    } else {
        keys_hint(st)
    };
    win.set_keys_hint(hint.into());
    win.set_card_open(st.card_open);
    win.set_card_text(iq_ui::padnav::card_grid(CARD_LINES).into());
    padlayer::sync_focus(st, &mut a.d);
    let rings = iq_ui::pad::ring_views(&padlayer::rings(st, &a.d, size));
    let rings: Vec<PadRing> = rings.iter().map(|r| PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label.clone(), kind: r.kind }).collect();
    win.set_pad_rings(ModelRc::new(VecModel::from(rings)));
}

fn set_thumb(win: &ScreenWindow, st: &State, size: (i32, i32), cache: &mut Option<(usize, slint::Image)>) {
    let (ScreenData::Thumbnail(t), Some((r, s))) = (&st.data, padlayer::thumb_rect(st, size.0, size.1)) else {
        win.set_thumb(false);
        return;
    };
    let key = std::sync::Arc::as_ptr(&t.rgb.0) as usize;
    if cache.as_ref().is_none_or(|(k, _)| *k != key) {
        let buf = slint::SharedPixelBuffer::<slint::Rgb8Pixel>::clone_from_slice(&t.rgb.0, t.w as u32, t.h as u32);
        *cache = Some((key, slint::Image::from_rgb8(buf)));
    }
    if let Some((_, img)) = cache.as_ref() {
        win.set_thumb_image(img.clone());
    }
    win.set_thumb(true);
    win.set_thumb_x(r.x as f32);
    win.set_thumb_y(r.y as f32);
    win.set_thumb_w(r.w as f32);
    win.set_thumb_h(r.h as f32);
    let [bx, by, bw, bh] = t.view.unwrap_or([0, 0, 0, 0]);
    win.set_box_on(t.view.is_some());
    win.set_box_x(bx as f32 * s);
    win.set_box_y(by as f32 * s);
    win.set_box_w(bw as f32 * s);
    win.set_box_h(bh as f32 * s);
}

fn set_table(win: &ScreenWindow, st: &State, size: (i32, i32)) {
    use crate::tables::Zone;
    let ScreenData::Table(t) = &st.data else {
        win.set_table(false);
        win.set_chips(ModelRc::new(VecModel::from(Vec::<ChipView>::new())));
        win.set_trows(ModelRc::new(VecModel::from(Vec::<TRowView>::new())));
        return;
    };
    win.set_table(true);
    let l = padlayer::tl(st, size.0, size.1);
    let tab = t.cur_tab();
    let mut chips: Vec<ChipView> = vec![];
    let cv = |r: &iq_common::zoom::Rect, label: String, value: String, selected: bool, active: bool| ChipView { x: r.x as f32, y: r.y as f32, w: r.w as f32, h: r.h as f32, label: label.into(), value: value.into(), selected, active };
    let mut trows: Vec<TRowView> = vec![];
    if !st.view.dossier {
        for (i, r) in l.tabs.iter().enumerate() {
            chips.push(cv(r, String::new(), t.tabs[i].name.clone(), st.view.zone == Zone::Tabs && i == t.tab, i == t.tab));
        }
        for (i, r) in l.filters.iter().enumerate() {
            let f = &t.filters[i];
            chips.push(cv(r, f.label.clone(), f.options[f.value].clone(), st.view.zone == Zone::Filters && i == st.view.filter, false));
        }
        let heads: Vec<SharedString> = tab.columns.iter().enumerate().map(|(j, c)| match st.view.sort {
            Some((x, d)) if x == j => format!("{} {}", c.label, if d { "v" } else { "^" }).into(),
            _ => c.label.clone().into(),
        }).collect();
        trows.push(TRowView { cells: ModelRc::new(VecModel::from(heads)), selected: false, header: true, focus_col: if st.view.zone == Zone::Header { st.view.col as i32 } else { -1 }, y: l.header.y as f32 });
        let rows = t.ordered(&st.view);
        let end = (st.first + st.visible).min(rows.len());
        for (slot, r) in rows[st.first.min(end)..end].iter().enumerate() {
            let cells: Vec<SharedString> = r.cells.iter().map(|c| c.clone().into()).collect();
            trows.push(TRowView { cells: ModelRc::new(VecModel::from(cells)), selected: Some(r.id) == st.view.row && st.view.zone == Zone::Rows, header: false, focus_col: -1, y: (l.row0_y + slot as i32 * padlayer::T_ROW) as f32 });
        }
    }
    win.set_chips(ModelRc::new(VecModel::from(chips)));
    win.set_trows(ModelRc::new(VecModel::from(trows)));
    win.set_tcol_x(ModelRc::new(VecModel::from(l.cols.iter().map(|c| c.0).collect::<Vec<f32>>())));
    win.set_tcol_w(ModelRc::new(VecModel::from(l.cols.iter().map(|c| c.1).collect::<Vec<f32>>())));
    win.set_trow_h((padlayer::T_ROW - 6) as f32);
}

fn after(win: &ScreenWindow, a: &mut App) -> bool {
    if let Some(d) = a.st.as_mut().and_then(|s| s.zoom.take()) {
        match d {
            0 => { a.zoom.reset(win.window()); }
            d => { a.zoom.step(d, win.window()); }
        }
        if let (Some(st), false) = (a.st.as_mut(), a.zoom.note.is_empty()) {
            st.note = a.zoom.note.clone();
        }
    }
    if let Some(st) = a.st.as_mut() {
        for ev in std::mem::take(&mut st.events) {
            if let Some(tx) = &a.users {
                let _ = tx.send(User::Event { id: a.id, event: ev });
            }
        }
    }
    let Some(o) = a.st.as_ref().and_then(|s| s.outcome.clone()) else { return false };
    let extra = a.st.as_ref().map(|s| s.reply_extra()).unwrap_or_default();
    let u = match o {
        Outcome::Ok(action) => User::Result { id: a.id, action: action.to_string(), extra },
        Outcome::Cancel => User::Cancel { id: a.id },
    };
    if let Some(tx) = &a.users {
        let _ = tx.send(u);
    }
    a.st = None;
    let _ = win.hide();
    server::log(&format!("answered id={}", a.id));
    true
}

fn finish(win: &ScreenWindow, a: &mut App) {
    if !after(win, a) {
        refresh(win, a);
    }
}

fn presses(win: &ScreenWindow, a: &mut App, names: Vec<(String, bool)>) {
    pad_events(win, a, names.into_iter().map(|(name, repeat)| iq_pad::dev::PadEvent { pad: String::new(), name, repeat }).collect());
}

pub fn pad_events(win: &ScreenWindow, a: &mut App, events: Vec<iq_pad::dev::PadEvent>) {
    let size = size_of(win);
    a.pad_on |= !events.is_empty();
    pad_run(a, size, events, Instant::now());
    finish(win, a);
}

pub fn pad_run(a: &mut App, size: (i32, i32), events: Vec<iq_pad::dev::PadEvent>, now: Instant) -> bool {
    let switched = if events.is_empty() { a.follow.tick(now) } else { a.follow.used(iq_pad::InputKind::Pad, now) };
    let Some(st) = a.st.as_mut() else { return switched };
    if a.help.help.open {
        let mut changed = false;
        for e in events {
            if !e.repeat || matches!(e.name.as_str(), "up" | "down" | "left" | "right") {
                if a.help.pad(&e.name) == Some(true) {
                    st.card_open = false;
                }
                changed = true;
            }
        }
        return changed;
    }
    padlayer::run_events(st, &mut a.d, size, events, now)
}

pub fn wire(win: &ScreenWindow, app: &Rc<RefCell<App>>) {
    let (w, s) = (win.as_weak(), app.clone());
    win.on_key(move |text, ctrl, alt, shift| {
        let (Some(win), mut a) = (w.upgrade(), s.borrow_mut()) else { return false };
        let a = &mut *a;
        if a.follow.used(iq_pad::InputKind::KeyboardMouse, Instant::now()) {
            refresh(&win, a);
        }
        if iq_ui::winmode::is_f11(text.as_str(), ctrl, alt) {
            iq_ui::winmode::toggle_window(win.window());
            return true;
        }
        let Some(st) = a.st.as_mut() else { return false };
        if st.card_open && a.help.help.open {
            if let Some(closed) = a.help.key(text.as_str(), ctrl, shift) {
                if closed {
                    st.card_open = false;
                }
                refresh(&win, a);
                return true;
            }
            if iq_ui::help::help_takes(text.as_str(), ctrl) {
                return true;
            }
        }
        if !ctrl && !alt && st.text_editing() && st.text_key(text.as_str()) {
            finish(&win, a);
            return true;
        }
        let used = match translate(text.as_str(), ctrl, alt) {
            KeyAct::Press(n) => {
                presses(&win, a, vec![(n.to_string(), false)]);
                return true;
            }
            KeyAct::Letter(c) => st.letter(c),
            KeyAct::Zoom(d) => {
                st.zoom = Some(d);
                true
            }
            KeyAct::Card => {
                st.card_open = true;
                true
            }
            KeyAct::Ignore => false,
        };
        if used {
            finish(&win, a);
        }
        used
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_row_clicked(move |slot| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        let a = &mut *a;
        if let Some(st) = a.st.as_mut() {
            let i = st.first + slot as usize;
            if st.has_list() {
                st.use_point(&format!("msg:{i}"));
            } else if st.has_form() {
                st.use_point(&format!("row:{i}"));
            }
        }
        finish(&win, a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_chip_clicked(move |i| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        let a = &mut *a;
        if let Some(st) = a.st.as_mut() {
            if let ScreenData::Table(t) = &st.data {
                let nt = if t.tabs.len() > 1 { t.tabs.len() } else { 0 };
                let i = i as usize;
                st.use_point(&if i < nt { format!("tabsel:{i}") } else { format!("filt:{}", i - nt) });
            }
        }
        finish(&win, a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_trow_clicked(move |i, x| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        let a = &mut *a;
        let size = size_of(&win);
        if let Some(st) = a.st.as_mut() {
            let l = padlayer::tl(st, size.0, size.1);
            if let ScreenData::Table(t) = &st.data {
                if i == 0 {
                    let x = x as f32 - 6.0;
                    let col = l.cols.iter().position(|(cx, cw)| x >= *cx && x < *cx + *cw).unwrap_or(0);
                    st.use_point(&format!("col:{col}"));
                } else {
                    let rows = t.ordered(&st.view);
                    if let Some(r) = rows.get(st.first + i as usize - 1) {
                        let id = r.id;
                        st.use_point(&format!("trow:{id}"));
                    }
                }
            }
        }
        finish(&win, a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_thumb_clicked(move |mx, my| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        let a = &mut *a;
        let size = size_of(&win);
        if let Some(st) = a.st.as_mut() {
            if let Some((x, y)) = padlayer::thumb_pixel(st, size.0, size.1, mx, my) {
                st.thumb_point(x, y);
            }
        }
        finish(&win, a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_button_clicked(move |i| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        if let Some(st) = a.st.as_mut() {
            let id = st.buttons().get(i as usize).map_or("own", |b| b.id);
            st.use_point(id);
        }
        finish(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_wheel(move |dy| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        let Some(st) = a.st.as_mut() else { return };
        if st.card_open {
            return;
        }
        if st.wheel(dy) {
            refresh(&win, &mut a);
        }
    });
    let (w, s) = (win.as_weak(), app.clone());
    win.on_body_wheel(move |dy| {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        let Some(st) = a.st.as_mut() else { return };
        if st.card_open {
            return;
        }
        st.wheel_body(dy);
        refresh(&win, &mut a);
    });
    let (w, s) = (win.as_weak(), app.clone());
    {
        let (w, s) = (win.as_weak(), app.clone());
        help_clicks(win, move |c| {
            let Some(win) = w.upgrade() else { return };
            let mut a = s.borrow_mut();
            let a = &mut *a;
            if a.help.help.click(c) == iq_help::Outcome::Close {
                if let Some(st) = a.st.as_mut() {
                    st.card_open = false;
                }
            }
            refresh(&win, a);
        });
    }
    win.on_card_close(move || {
        let Some(win) = w.upgrade() else { return };
        let mut a = s.borrow_mut();
        if let Some(st) = a.st.as_mut() {
            st.card_open = false;
        }
        refresh(&win, &mut a);
    });
}

fn shown_size(s: &str) -> Option<(u32, u32)> {
    let (a, b) = s.split_once('x')?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

fn run_shot(path: &str) -> i32 {
    let (w, h) = std::env::var("BOB_SCREENS_SHOT_SIZE").ok().and_then(|s| shown_size(&s)).unwrap_or((1200, 800));
    let sw = crate::shot::install(w, h);
    let name = std::env::var("BOB_SCREENS_SHOT_SCREEN").unwrap_or_else(|_| "enddayreview".into());
    let data = match std::env::var("BOB_SCREENS_SHOT_JSON") {
        Ok(f) => {
            let line = std::fs::read_to_string(&f).unwrap_or_default();
            match proto::parse_from_bob(line.lines().next().unwrap_or("")) {
                Ok(proto::ToScreens::Screen { name, data, .. }) => ScreenData::parse(&name, &data),
                other => Err(format!("{f}: not a screen line ({other:?})")),
            }
        }
        Err(_) => proto::sample(&name).ok_or_else(|| format!("unknown screen {name}")).and_then(|v| ScreenData::parse(name.trim_end_matches("_pilot").trim_end_matches("_lw"), &v)),
    };
    let data = match data {
        Ok(d) => d,
        Err(e) => {
            eprintln!("bob_screens: {e}");
            return 2;
        }
    };
    let mut a = App::new(-1);
    a.show(1, data);
    let win = ScreenWindow::new().expect("window");
    win.window().set_size(slint::PhysicalSize::new(w, h));
    win.show().expect("show");
    if let Some(z) = std::env::var("BOB_SCREENS_SHOT_ZOOM").ok().and_then(|v| v.parse::<f32>().ok()) {
        a.zoom.zoom = z;
        a.zoom.apply(win.window());
        win.window().set_size(slint::PhysicalSize::new(w, h));
    }
    refresh(&win, &mut a);
    crate::shot::render(&sw, w, h);
    refresh(&win, &mut a);
    if let Ok(p) = std::env::var("BOB_SCREENS_SHOT_PAD") {
        let q: Vec<(String, bool)> = p.split(',').map(|t| t.trim()).filter(|t| !t.is_empty()).map(|t| (t.to_string(), false)).collect();
        if let Some(st) = a.st.as_mut() {
            padlayer::run(st, &mut a.d, size_of(&win), q, Instant::now());
        }
        refresh(&win, &mut a);
    }
    let rgb = crate::shot::render(&sw, w, h);
    match crate::shot::write_png(&rgb, w, h, path) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("bob_screens: {e}");
            1
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Opts {
    pub sock: Option<PathBuf>,
    pub screen: Option<i64>,
    pub once: bool,
    pub auto: Option<String>,
    pub menu_screen: Option<i64>,
    pub rect: Option<(i32, i32, u32, u32)>,
    pub auto_opts: AutoOpts,
    pub pad: Option<String>,
}

static OWN_PAD: std::sync::OnceLock<String> = std::sync::OnceLock::new();
thread_local!(static PAD_IDS: std::cell::RefCell<iq_pad::seat::NodeIds> = Default::default());

fn own_pad(src: &mut dyn PadSource, e: &iq_pad::dev::PadEvent) -> bool {
    obeys(OWN_PAD.get().map(String::as_str), src, e)
}

fn obeys(own: Option<&str>, src: &mut dyn PadSource, e: &iq_pad::dev::PadEvent) -> bool {
    let Some(p) = own else { return true };
    PAD_IDS.with(|ids| iq_pad::seat::SeatInput::new(&[p]).accepts_from(e, &mut ids.borrow_mut(), src))
}

pub fn parse_args(args: &[String], get: &dyn Fn(&str) -> Option<String>) -> Result<Opts, String> {
    let mut o = Opts { sock: get("BOB_SCREENS_SOCK").filter(|s| !s.is_empty()).map(PathBuf::from), screen: get("BOB_SCREENS_SCREEN").and_then(|v| v.parse().ok()), once: false, auto: get("BOB_SCREENS_AUTO").filter(|s| !s.is_empty()), menu_screen: get("BOB_SCREENS_MENU_SCREEN").and_then(|v| v.parse().ok()), rect: get("BOB_SCREENS_RECT").and_then(|v| parse_rect(&v)), auto_opts: AutoOpts::default(), pad: get("BOB_SCREENS_PAD").filter(|s| !s.is_empty()) };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--sock" => o.sock = Some(PathBuf::from(it.next().ok_or("--sock needs a path")?)),
            "--screen" => o.screen = Some(it.next().and_then(|v| v.parse().ok()).ok_or("--screen needs a number")?),
            "--once" => o.once = true,
            "--pad" => o.pad = Some(it.next().ok_or("--pad needs a pad id")?.clone()),
            "--rect" => o.rect = Some(it.next().and_then(|v| parse_rect(v)).ok_or("--rect needs X,Y,W,H")?),
            "--menu-screen" => o.menu_screen = Some(it.next().and_then(|v| v.parse().ok()).ok_or("--menu-screen needs a number")?),
            "--auto" => o.auto = Some(it.next().ok_or("--auto needs ok, ok:MS, cancel or silent")?.clone()),
            "--action" => o.auto_opts.action = Some(it.next().ok_or("--action needs a name")?.clone()),
            "--set" => {
                let kv = it.next().ok_or("--set needs KEY=VALUE")?;
                let (k, v) = kv.split_once('=').ok_or("--set needs KEY=VALUE")?;
                o.auto_opts.sets.push((k.to_string(), v.to_string()));
            }
            "--for" => o.auto_opts.only = Some(it.next().ok_or("--for needs a screen name")?.clone()),
            "--event" => {
                let v = it.next().ok_or("--event needs SCREEN=JSON, SCREEN#N=JSON or JSON")?;
                let (only, js) = match v.split_once('=') {
                    Some((n, j)) if !n.contains('{') => (Some(n.to_string()), j),
                    _ => (None, v.as_str()),
                };
                if let Some((_, k)) = only.as_deref().and_then(|n| n.split_once('#')) {
                    if k.parse::<usize>().ok().is_none_or(|k| k == 0) {
                        return Err(format!("--event: in SCREEN#N, N is \"{k}\" (1 or more)"));
                    }
                }
                o.auto_opts.events.push((only, serde_json::from_str(js).map_err(|e| format!("--event: {e}"))?));
            }
            "--live-ms" => o.auto_opts.live_ms = Some(it.next().and_then(|v| v.parse().ok()).ok_or("--live-ms needs a number")?),
            "--dontshow" => o.auto_opts.dontshow = Some(it.next().ok_or("--dontshow needs true or false")? == "true"),
            other => return Err(format!("unknown option {other} (--sock PATH, --screen N, --once, --auto SPEC, --action NAME, --set KEY=VALUE, --dontshow BOOL, --for SCREEN, --event [SCREEN=|SCREEN#N=]JSON: an event on every opening of a live screen, of SCREEN, or of its N-th opening only, --live-ms MS)")),
        }
    }
    Ok(o)
}

pub fn run(args: &[String]) -> i32 {
    if let Ok(p) = std::env::var("BOB_SCREENS_SHOT") {
        return run_shot(&p);
    }
    let o = match parse_args(args, &|k| std::env::var(k).ok()) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("bob_screens: {e}");
            return 2;
        }
    };
    let Some(sock) = o.sock.clone() else {
        eprintln!("bob_screens: no socket path (--sock PATH or BOB_SCREENS_SOCK)");
        return 2;
    };
    let stop = Arc::new(AtomicBool::new(false));
    if let Some(spec) = &o.auto {
        let Some(auto) = Auto::parse(spec) else {
            eprintln!("bob_screens: bad --auto {spec}");
            return 2;
        };
        return match server::run_auto_with(&sock, o.once, auto, o.auto_opts.clone(), stop) {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("bob_screens: {}: {e}", sock.display());
                1
            }
        };
    }
    if let Some(p) = &o.pad {
        let _ = OWN_PAD.set(p.clone());
    }
    window_mode(&sock, o.screen.unwrap_or(0), o.menu_screen, o.rect, o.once, stop)
}

fn window_mode(sock: &std::path::Path, screen: i64, menu: Option<i64>, rect: Option<(i32, i32, u32, u32)>, once: bool, stop: Arc<AtomicBool>) -> i32 {
    if rect.is_some() && std::env::var_os("DISPLAY").is_some_and(|d| !d.is_empty()) && std::env::var_os("WAYLAND_DISPLAY").is_some() {
        unsafe { std::env::remove_var("WAYLAND_DISPLAY") };
    }
    let (ctx, crx): (Sender<UiCmd>, Receiver<UiCmd>) = std::sync::mpsc::channel();
    let (utx, urx) = std::sync::mpsc::channel();
    let win = match ScreenWindow::new() {
        Ok(w) => w,
        Err(e) => {
            eprintln!("bob_screens: no window ({e})");
            return 1;
        }
    };
    iq_ui::app_id();
    let app = Rc::new(RefCell::new(App::new(screen)));
    {
        let mut a = app.borrow_mut();
        a.source = Box::new(iq_pad::dev::GilrsPads::new().with_pick_stick());
        a.users = Some(utx);
        a.menu = menu;
        a.rect = rect;
        a.aid_strip = Some(crate::launch::aid_strip_path(sock));
    }
    wire(&win, &app);
    {
        let (w, s) = (win.as_weak(), app.clone());
        win.window().on_close_requested(move || {
            if let (Some(win), Ok(mut a)) = (w.upgrade(), s.try_borrow_mut()) {
                let a = &mut *a;
                if let Some(st) = a.st.as_mut() {
                    st.back();
                    server::log("the window's close box: Esc on the open screen");
                    finish(&win, a);
                }
            }
            slint::CloseRequestResponse::KeepWindowShown
        });
    }
    let sock2 = sock.to_path_buf();
    let stop2 = stop.clone();
    let srv = std::thread::spawn(move || {
        let r = server::serve(&sock2, once, ctx, urx, stop2);
        if let Err(e) = &r {
            eprintln!("bob_screens: {}: {e}", sock2.display());
        }
        let _ = slint::invoke_from_event_loop(|| {
            let _ = slint::quit_event_loop();
        });
        r.is_ok()
    });
    let timer = slint::Timer::default();
    {
        let (w, s) = (win.as_weak(), app.clone());
        timer.start(slint::TimerMode::Repeated, Duration::from_millis(40), move || {
            let Some(win) = w.upgrade() else { return };
            let mut a = s.borrow_mut();
            let a = &mut *a;
            while let Ok(c) = crx.try_recv() {
                match c {
                    UiCmd::Monitor(m) => a.monitor = m,
                    UiCmd::Open { id, data } => {
                        let p = a.rect.map_or_else(|| place(is_live(&data), a.monitor, a.menu), |(x, y, w, h)| Place::Rect(x, y, w, h));
                        a.show(id, data);
                        let rect = matches!(p, Place::Rect(..));
                        if rect {
                            put(&win, p);
                        }
                        let _ = win.show();
                        if matches!(p, Place::Full(_)) || a.placed != Some(p) || rect {
                            put(&win, p);
                        }
                        if rect {
                            let w = win.as_weak();
                            slint::Timer::single_shot(Duration::from_millis(300), move || {
                                if let Some(w) = w.upgrade() {
                                    put(&w, p);
                                }
                            });
                        }
                        a.placed = Some(p);
                        a.zoom.apply(win.window());
                        refresh(&win, a);
                        refresh(&win, a);
                    }
                    UiCmd::Update { id, data } => {
                        if a.id == id {
                            if let Some(st) = a.st.as_mut() {
                                st.update(data);
                            }
                            refresh(&win, a);
                        }
                    }
                    UiCmd::Hide => {
                        a.st = None;
                        let _ = win.hide();
                    }
                }
            }
            if a.st.is_none() {
                let q = a.source.poll(Instant::now());
                if q.iter().any(|e| e.name == "start" && !e.repeat) {
                    if let Some(tx) = &a.users {
                        let _ = tx.send(User::Menu);
                    }
                    server::log("pad Start between screens: the map menu is asked for");
                }
                for e in q.iter().filter(|e| !e.repeat) {
                    if let Some(k) = map_key(&e.name) {
                        if let Some(tx) = &a.users {
                            let _ = tx.send(User::MapKey(k));
                        }
                    }
                }
                return;
            }
            let now = Instant::now();
            let mut q = a.source.poll(now);
            q.retain(|e| own_pad(&mut *a.source, e));
            let size = size_of(&win);
            let pad_on = !q.is_empty() || !a.source.pads().is_empty();
            let plugged = pad_on != a.pad_on;
            a.pad_on = pad_on;
            let changed = pad_run(a, size, q, now) || plugged;
            let ticked = a.st.as_mut().map(|st| st.tick(now)).unwrap_or(false);
            if changed || ticked || size != a.last_size || a.st.as_ref().is_some_and(|s| s.outcome.is_some() || s.zoom.is_some()) {
                finish(&win, a);
            }
        });
    }
    let r = slint::run_event_loop_until_quit();
    stop.store(true, Ordering::Relaxed);
    drop(timer);
    let ok = srv.join().unwrap_or(false);
    if r.is_ok() && ok { 0 } else { 1 }
}

pub fn map_key(button: &str) -> Option<&'static str> {
    match button {
        "a" => Some("fly"),
        "x" => Some("pause"),
        "lb" => Some("slower"),
        "rb" => Some("faster"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pad_between_screens_drives_the_simple_campaign_bar() {
        assert_eq!(map_key("a"), Some("fly"));
        assert_eq!(map_key("x"), Some("pause"));
        assert_eq!((map_key("lb"), map_key("rb")), (Some("slower"), Some("faster")));
        assert_eq!(map_key("start"), None, "Start stays the map menu (User::Menu)");
        assert_eq!(map_key("b"), None);
    }

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |k| pairs.iter().find(|(a, _)| *a == k).map(|(_, v)| v.to_string())
    }

    #[test]
    fn options_come_from_the_command_line_over_the_environment() {
        let o = parse_args(&[], &env(&[("BOB_SCREENS_SOCK", "/run/x.sock"), ("BOB_SCREENS_SCREEN", "2")])).unwrap();
        assert_eq!((o.sock, o.screen, o.once, o.auto), (Some(PathBuf::from("/run/x.sock")), Some(2), false, None));
        let a: Vec<String> = ["--sock", "/t/y", "--screen", "1", "--once", "--auto", "ok:50"].iter().map(|s| s.to_string()).collect();
        let o = parse_args(&a, &env(&[("BOB_SCREENS_SOCK", "/run/x.sock")])).unwrap();
        assert_eq!((o.sock, o.screen, o.once, o.auto), (Some(PathBuf::from("/t/y")), Some(1), true, Some("ok:50".into())));
        assert!(parse_args(&["--bogus".to_string()], &env(&[])).is_err());
        assert!(parse_args(&["--screen".to_string()], &env(&[])).is_err());
    }

    #[test]
    fn the_map_screens_go_to_the_menu_monitor_else_beside_the_map() {
        assert_eq!(place(false, 0, Some(1)), Place::Full(0), "a modal screen fills the seat's monitor");
        assert_eq!(place(true, 0, Some(1)), Place::Full(1), "a map screen fills the menu monitor");
        assert_eq!(place(true, 0, None), Place::Beside, "one monitor: beside the map");
        assert_eq!(place(true, 1, Some(1)), Place::Beside, "the menu monitor is the seat's");
        assert_eq!(place(true, -1, Some(1)), Place::Plain);
        let seats = ScreenData::parse("seats", &crate::proto::sample("seats").unwrap()).unwrap();
        assert!(!is_live(&seats));
        assert_eq!(place(is_live(&seats), 0, None), Place::Full(0));
        let o = parse_args(&["--menu-screen".to_string(), "1".to_string()], &env(&[])).unwrap();
        assert_eq!(o.menu_screen, Some(1));
        let o = parse_args(&["--pad".to_string(), "gilrs:1".to_string()], &env(&[])).unwrap();
        assert_eq!(o.pad.as_deref(), Some("gilrs:1"));
        let mut src = iq_pad::dev::InjectedPads::new();
        let ev = |p: &str| iq_pad::dev::PadEvent { pad: p.into(), name: "rs".into(), repeat: false };
        assert!(obeys(Some("gilrs:1"), &mut src, &ev("gilrs:1")) && !obeys(Some("gilrs:1"), &mut src, &ev("gilrs:0")));
        assert!(!obeys(Some("keyboard"), &mut src, &ev("gilrs:0")) && obeys(None, &mut src, &ev("gilrs:0")));
        let o = parse_args(&["--rect".to_string(), "960,40,960,700".to_string()], &env(&[])).unwrap();
        assert_eq!(o.rect, Some((960, 40, 960, 700)));
        assert!(parse_args(&["--rect".to_string(), "1,2,3".to_string()], &env(&[])).is_err());
        assert_eq!(parse_args(&[], &env(&[("BOB_SCREENS_MENU_SCREEN", "2")])).unwrap().menu_screen, Some(2));
        let mut a = App::new(-1);
        a.show(1, ScreenData::parse("strip", &proto::sample("strip").unwrap()).unwrap());
        let k = keys_hint(a.st.as_ref().unwrap());
        assert!(k.contains("Alt+letter  command or button"), "{k}");
    }

    #[test]
    fn keys_become_presses_letters_and_zoom() {
        use slint::platform::Key;
        let k = |x: Key| String::from(char::from(x));
        assert_eq!(translate(&k(Key::UpArrow), false, false), KeyAct::Press("up"));
        assert_eq!(translate(&k(Key::Return), false, false), KeyAct::Press("a"));
        assert_eq!(translate(&k(Key::Escape), false, false), KeyAct::Press("b"));
        assert_eq!(translate(&k(Key::PageDown), false, false), KeyAct::Press("rt"));
        assert_eq!(translate("o", false, true), KeyAct::Letter('o'));
        assert_eq!(translate("+", true, false), KeyAct::Zoom(1));
        assert_eq!(translate(&k(Key::F1), false, false), KeyAct::Card);
    }
}

iq_ui::help_bridge!(ScreenWindow);
