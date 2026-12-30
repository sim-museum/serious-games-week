// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::{headless, suittext, PEdge, PNode, PadRing, SuitInk, ToolWindow};
use iq_pad::dev::PadEvent;
use iq_ui::pointpad::WindowGrid;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

pub const PLAN: usize = 0;
pub const ANALYSIS: usize = 1;
pub const RAISE_KEY: &str = "Ctrl+G";
pub const FOOT: &str = "Esc closes this window. + / - zoom the drawing, Ctrl+Plus / Ctrl+Minus the text (pad: LB / RB, LT / RT). The table keeps playing while it is open; Ctrl+G in the table brings this window back.";

#[derive(Clone, Default)]
pub struct Content {
    pub title: String,
    pub heading: String,
    pub made_for: String,
    pub header: String,
    pub goal: String,
    pub takeaway: String,
    pub text: String,
    pub nodes: Vec<PNode>,
    pub edges: Vec<PEdge>,
    pub cw: f32,
    pub ch: f32,
    pub diagram: bool,
}

struct Tool {
    win: ToolWindow,
    grid: RefCell<WindowGrid>,
    placed: std::cell::Cell<bool>,
}

thread_local! {
    static TOOLS: RefCell<[Option<Rc<Tool>>; 2]> = const { RefCell::new([None, None]) };
}

fn tool(slot: usize) -> Option<Rc<Tool>> {
    TOOLS.with(|t| t.borrow().get(slot).cloned().flatten())
}

fn make(slot: usize) -> Option<Rc<Tool>> {
    if let Some(t) = tool(slot) {
        return Some(t);
    }
    headless::separate_next();
    let win = match ToolWindow::new() {
        Ok(w) => w,
        Err(e) => {
            eprintln!("Bridge: the tool window could not open: {e}");
            return None;
        }
    };
    win.global::<SuitInk>().on_styled(|text, dark, bold, _| suittext::styled(&text, dark, bold));
    win.global::<SuitInk>().set_gen(suittext::generation());
    win.set_f(crate::viewtext::load(TEXT_VIEW));
    let ww = win.as_weak();
    win.on_text_size(move |d| {
        if let Some(w) = ww.upgrade() {
            text_step(&w, d);
        }
    });
    let ww = win.as_weak();
    win.on_close_window(move || {
        if let Some(w) = ww.upgrade() {
            let _ = w.hide();
        }
    });
    let t = Rc::new(Tool { win, grid: RefCell::new(WindowGrid::new()), placed: std::cell::Cell::new(false) });
    TOOLS.with(|ts| ts.borrow_mut()[slot] = Some(t.clone()));
    Some(t)
}

pub fn window(slot: usize) -> Option<ToolWindow> {
    tool(slot).map(|t| t.win.clone_strong())
}

pub fn is_open(slot: usize) -> bool {
    tool(slot).is_some_and(|t| t.win.window().is_visible())
}

pub fn any_made() -> bool {
    (0..2).any(|i| tool(i).is_some())
}

pub fn open(slot: usize, c: &Content, table: Option<&slint::Window>) -> Option<ToolWindow> {
    let t = make(slot)?;
    let w = &t.win;
    w.set_win_title(c.title.clone().into());
    w.set_heading(c.heading.clone().into());
    w.set_made_for(c.made_for.clone().into());
    w.set_header(c.header.clone().into());
    w.set_goal(c.goal.clone().into());
    w.set_takeaway(c.takeaway.clone().into());
    w.set_text(c.text.clone().into());
    w.set_has_diagram(c.diagram);
    w.set_nodes(ModelRc::new(VecModel::from(c.nodes.clone())));
    w.set_edges(ModelRc::new(VecModel::from(c.edges.clone())));
    w.set_cw(c.cw);
    w.set_ch(c.ch);
    w.set_as_text(!c.diagram);
    w.set_zoom(1.0);
    w.set_foot(FOOT.into());
    w.invoke_top();
    show(&t, table);
    Some(w.clone_strong())
}

fn show(t: &Tool, table: Option<&slint::Window>) {
    let w = &t.win;
    if !w.window().is_visible() {
        let _ = w.show();
    }
    if !t.placed.replace(true) {
        place(w.window(), table);
    }
    raise_one(w.window());
}

fn place(w: &slint::Window, table: Option<&slint::Window>) {
    use slint::winit_030::{winit, WinitWindowAccessor};
    let Some(table) = table else { return };
    let geo = table
        .with_winit_window(|tw: &winit::window::Window| {
            let m = tw.current_monitor()?;
            let (mp, ms) = (m.position(), m.size());
            let tp = tw.outer_position().ok();
            let ts = tw.outer_size();
            Some((mp.x, mp.y, ms.width as i32, ms.height as i32, tp.map(|p| (p.x, p.y)), (ts.width as i32, ts.height as i32)))
        })
        .flatten();
    let Some((mx, my, mw, mh, tpos, (tw, _th))) = geo else { return };
    if mw <= 0 || mh <= 0 {
        return;
    }
    let (ww, wh) = (mw * 45 / 100, mh * 80 / 100);
    w.set_size(slint::PhysicalSize::new(ww as u32, wh as u32));
    let x = match tpos {
        Some((tx, _)) if tx + tw + ww <= mx + mw => tx + tw,
        Some((tx, _)) if tx - ww >= mx => tx - ww,
        _ => mx + mw - ww,
    };
    let y = my + (mh - wh) / 2;
    let _ = iq_ui::monitor::move_to(w, x, y);
}

fn raise_one(w: &slint::Window) {
    use slint::winit_030::{winit, WinitWindowAccessor};
    let _ = w.with_winit_window(|ww: &winit::window::Window| {
        ww.set_minimized(false);
        ww.focus_window();
    });
}

pub fn raise_all() -> bool {
    let mut any = false;
    for i in 0..2 {
        if let Some(t) = tool(i) {
            show(&t, None);
            any = true;
        }
    }
    any
}

pub fn close_all() {
    for i in 0..2 {
        if let Some(t) = tool(i) {
            let _ = t.win.hide();
        }
    }
}

pub const TEXT_VIEW: &str = "bridge_tool";

pub fn text_step(w: &ToolWindow, d: i32) -> bool {
    let cur = w.get_f();
    let f = if d == 0 { 1.0 } else { crate::viewtext::step(cur, d) };
    if (f - cur).abs() < 1e-4 {
        return false;
    }
    for i in 0..2 {
        if let Some(t) = tool(i) {
            t.win.set_f(f);
        }
    }
    w.set_f(f);
    iq_ui::textzoom::save_view(TEXT_VIEW, f);
    true
}

fn has_keyboard(w: &ToolWindow) -> bool {
    use slint::winit_030::{winit, WinitWindowAccessor};
    w.window().with_winit_window(|ww: &winit::window::Window| ww.has_focus()).unwrap_or_else(|| w.get_active())
}

pub fn pad(e: &PadEvent) -> bool {
    for i in 0..2 {
        let Some(t) = tool(i) else { continue };
        let w = &t.win;
        if !w.window().is_visible() || !has_keyboard(w) {
            continue;
        }
        let colour = crate::youare::COLOURS[2];
        let took = t.grid.borrow_mut().feed(w, None, e, colour, Instant::now());
        if !took && !e.repeat {
            match e.name.as_str() {
                "b" => w.invoke_close_window(),
                "x" => w.invoke_toggle(),
                "y" => w.invoke_fit(),
                "lb" => w.invoke_zoom_step(-1),
                "rb" => w.invoke_zoom_step(1),
                "lt" => {
                    text_step(w, -1);
                }
                "rt" => {
                    text_step(w, 1);
                }
                _ => {}
            }
        }
        if !took {
            match e.name.as_str() {
                "down" => w.invoke_scroll_by(60.0),
                "up" => w.invoke_scroll_by(-60.0),
                _ => {}
            }
        }
        let g = t.grid.borrow();
        let rings: Vec<PadRing> = g.rings(w, None).into_iter().map(|r| PadRing { x: r.x, y: r.y, w: r.w, h: r.h, colour: r.colour, label: r.label, kind: r.kind }).collect();
        w.set_pad_rings(ModelRc::new(VecModel::from(rings)));
        w.set_pad_hint(if g.open() { g.hint(w, None).into() } else { Default::default() });
        return true;
    }
    false
}
