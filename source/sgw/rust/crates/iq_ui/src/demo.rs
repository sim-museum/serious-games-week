// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::cell::RefCell;
use std::rc::Rc;

use iq_common::palette::{Command, Palette, PaletteEvent, PaletteKey};
use iq_common::zoom::{Effect, NumpadZoom, Pane, Screen};
use slint::ComponentHandle;

use crate::{KeyOptions, PaletteRow, ZoomDemo, key_input, palette_rows, palette_selected};

pub fn demo_screen(typing: bool) -> Screen {
    let mut s = Screen::new(1000, 700)
        .pane(Pane::new("a", 20, 20, 470, 250))
        .pane(Pane::new("b", 510, 20, 470, 250))
        .pane(Pane::new("board", 300, 290, 400, 400));
    s.typing = typing;
    s
}

fn commands() -> Vec<Command> {
    vec![
        Command::new(1, "Say hello").key("Ctrl+H").menu("Demo"),
        Command::new(2, "Restore normal view").menu("Demo"),
        Command::new(3, "Save game").disabled().menu("File"),
        Command::new(4, "Show hints").checkable(true).menu("View"),
    ]
}

pub struct Demo {
    pub zoom: NumpadZoom,
    pub palette: Option<Palette>,
}

pub fn wire(win: &ZoomDemo) -> Rc<RefCell<Demo>> {
    let st = Rc::new(RefCell::new(Demo { zoom: NumpadZoom::new(true), palette: None }));

    fn show_palette(win: &ZoomDemo, p: &Palette) {
        win.set_palette_rows(palette_rows(p, |label, menu, key, enabled| PaletteRow { label, menu, key, enabled }));
        win.set_palette_selected(palette_selected(p));
    }
    fn apply(win: &ZoomDemo, zoom: &NumpadZoom, e: Effect) {
        match e {
            Effect::Show(v) => {
                let r = v.source.rect;
                win.set_src_x(r.x as f32);
                win.set_src_y(r.y as f32);
                win.set_src_w(r.w as f32);
                win.set_src_h(r.h as f32);
                win.set_caption(zoom.caption(&demo_screen(false)).into());
                win.set_zoomed(true);
            }
            Effect::Restore | Effect::Flip { .. } => win.set_zoomed(false),
            Effect::None => {}
        }
    }

    let w = win.as_weak();
    let s = st.clone();
    win.on_key(move |text, ctrl, alt, shift, meta, repeat, typing| {
        let win = w.unwrap();
        let mut st = s.borrow_mut();
        let t = text.to_lowercase();
        if ctrl && !alt && (t == "k" || t == "\u{b}" || (shift && (t == "p" || t == "\u{10}"))) {
            let p = Palette::new(commands());
            show_palette(&win, &p);
            st.palette = Some(p);
            win.set_palette_open(true);
            return true;
        }
        let k = key_input(&text, ctrl, alt, shift, meta, repeat, KeyOptions::default());
        let out = st.zoom.handle_key(&demo_screen(typing), k);
        apply(&win, &st.zoom, out.effect);
        out.consumed
    });

    let (w, s) = (win.as_weak(), st.clone());
    win.on_palette_edited(move |q| {
        if let Some(p) = s.borrow_mut().palette.as_mut() {
            p.set_query(&q);
            show_palette(&w.unwrap(), p);
        }
    });
    let (w, s) = (win.as_weak(), st.clone());
    win.on_palette_navigate(move |step| {
        if let Some(p) = s.borrow_mut().palette.as_mut() {
            p.move_by(step);
            show_palette(&w.unwrap(), p);
        }
    });
    let (w, s) = (win.as_weak(), st.clone());
    win.on_palette_activate(move |row| {
        let win = w.unwrap();
        let ev = {
            let mut st = s.borrow_mut();
            let Some(p) = st.palette.as_mut() else { return };
            if row >= 0 {
                p.select(row as usize);
            }
            p.handle_key(PaletteKey::Enter)
        };
        if let PaletteEvent::Run(id) = ev {
            s.borrow_mut().palette = None;
            win.set_palette_open(false);
            win.invoke_focus_host();
            run_command(&win, &s, id);
        }
    });
    let (w, s) = (win.as_weak(), st.clone());
    win.on_palette_close(move || {
        let win = w.unwrap();
        s.borrow_mut().palette = None;
        win.set_palette_open(false);
        win.invoke_focus_host();
    });
    st
}

fn run_command(win: &ZoomDemo, st: &Rc<RefCell<Demo>>, id: usize) {
    match id {
        1 => win.set_last_event("hello".into()),
        2 => {
            st.borrow_mut().zoom.restore();
            win.set_zoomed(false);
        }
        _ => {}
    }
}
