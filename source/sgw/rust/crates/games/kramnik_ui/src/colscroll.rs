// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_ui::scroll::{self, Cmd, View};
use slint::ComponentHandle;

use crate::MainWindow;

pub const LINE: f32 = 38.0;

pub fn view(win: &MainWindow) -> View {
    View { offset: win.get_col_scroll(), max: win.get_col_max(), page: win.get_col_view_h().max(40.0), line: LINE, overlap: LINE, scale: win.window().scale_factor() }
}

fn set(win: &MainWindow, y: f32) {
    if y != win.get_col_scroll() {
        win.set_col_scroll(y);
    }
}

pub fn apply(win: &MainWindow, cmd: Cmd) {
    set(win, scroll::apply(&view(win), cmd));
}

pub fn drag(win: &MainWindow, target: f32) {
    let v = view(win);
    let max = scroll::snap_max(v.max, v.scale);
    let t = if target.is_finite() { target } else { v.offset };
    set(win, scroll::snap(t.clamp(0.0, max), v.scale).clamp(0.0, max));
}

pub fn reclamp(win: &MainWindow) {
    set(win, scroll::reclamp(win.get_col_scroll(), win.get_col_max(), win.window().scale_factor()));
}

pub fn wire(win: &MainWindow) {
    let w = win.as_weak();
    win.on_col_wheel(move |dy| {
        if let Some(win) = w.upgrade() {
            apply(&win, Cmd::Wheel(dy));
        }
    });
    let w = win.as_weak();
    win.on_col_page(move |n| {
        if let Some(win) = w.upgrade() {
            apply(&win, Cmd::Page(n as f32));
        }
    });
    let w = win.as_weak();
    win.on_col_drag(move |y| {
        if let Some(win) = w.upgrade() {
            drag(&win, y);
        }
    });
}
