// SPDX-License-Identifier: MPL-2.0

use super::menu::{self, geo, ROWS, W};
use super::{Ctx, Ui};
use crate::input::MenuEv;
use bevy::prelude::Vec2;

pub const REAL_MOVE: f32 = 6.0;

#[derive(Default, Clone, Debug)]
pub struct Pointer {
    pub travelled: f32,
    pub wheel: f32,
}

impl Pointer {
    pub fn used_elsewhere(&mut self) {
        self.travelled = 0.0;
    }
}

pub fn row_at(ui: &Ui, x: f32, y: f32) -> Option<usize> {
    let size = ui.size / crate::canvas::ui_scale(ui.size);
    let g = geo(ui.menu.items.len(), size);
    if x < g.o.0 + 30.0 || x > g.o.0 + W - 30.0 || y < g.o.1 + 106.0 {
        return None;
    }
    let k = ((y - (g.o.1 + 106.0)) / g.row) as usize;
    let i = menu::scrolled(ui.menu.top, ui.menu.selected, g.shown) + k;
    (k < g.shown && i < ui.menu.items.len() && ui.menu.items[i].0 != "noop").then_some(i)
}

pub fn row_rects(ui: &Ui, size: Vec2) -> Vec<(usize, (f32, f32, f32, f32))> {
    let g = geo(ui.menu.items.len(), size);
    let top = menu::scrolled(ui.menu.top, ui.menu.selected, g.shown);
    (0..g.shown)
        .filter(|k| ui.menu.items.get(top + k).is_some_and(|it| it.0 != "noop"))
        .map(|k| (top + k, (g.o.0 + 30.0, g.o.1 + 106.0 + k as f32 * g.row, W - 60.0, g.row - 8.0)))
        .collect()
}

pub fn handle(ui: &mut Ui, c: &mut Ctx, ev: MenuEv) {
    match ev {
        MenuEv::Hover { x, y, rel } => {
            if rel <= 0.0 {
                return;
            }
            ui.ptr.travelled += rel;
            if ui.ptr.travelled < REAL_MOVE {
                return;
            }
            if let Some(i) = row_at(ui, x, y) {
                if i != ui.menu.selected {
                    ui.menu.selected = i;
                }
            }
        }
        MenuEv::Click { x, y, right } => {
            if right {
                menu::back(ui, c);
                menu::labels(ui, c);
            } else if let Some(i) = row_at(ui, x, y) {
                ui.menu.selected = i;
                let w = ui.menu.chosen();
                menu::choose_then_labels(ui, c, &w);
            }
        }
        MenuEv::Wheel { dy } => {
            ui.ptr.wheel += dy;
            let n = ui.ptr.wheel.trunc() as i64;
            if n == 0 {
                return;
            }
            ui.ptr.wheel -= n as f32;
            let len = ui.menu.items.len();
            let size = Vec2::new(ui.size.x, ui.size.y) / crate::canvas::ui_scale(ui.size);
            let shown = geo(len, size).shown.min(ROWS);
            if len <= shown {
                return;
            }
            let top = (ui.menu.top as i64 - n).clamp(0, (len - shown) as i64) as usize;
            ui.menu.top = top;
            if ui.menu.selected < top {
                ui.menu.selected = top;
            } else if ui.menu.selected >= top + shown {
                ui.menu.selected = top + shown - 1;
            }
        }
        _ => {}
    }
}

