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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Human;

    fn world() -> (Ui, Human, crate::sim::Sim, crate::camera::CameraRig) {
        let cfg = crate::args::init(true);
        let dir = std::env::temp_dir().join(format!("vu_mouse_{}_{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut ui = Ui::new(dir);
        ui.size = Vec2::new(1600.0, 900.0);
        (ui, Human::new(cfg), crate::sim::build_sim(1), crate::camera::CameraRig::default())
    }

    fn centre(ui: &Ui, i: usize) -> (f32, f32) {
        let g = geo(ui.menu.items.len(), ui.size / crate::canvas::ui_scale(ui.size));
        (g.o.0 + W * 0.5, g.o.1 + 110.0 + (i - ui.menu.top) as f32 * g.row + g.row * 0.4)
    }

    #[test]
    fn hover_highlights_and_a_left_click_chooses_a_row() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.open_menu(&mut c);
        assert_eq!(ui.menu.page, "main");
        let target = ui.menu.items.iter().position(|(id, _)| id == "practice" || id == "levels").unwrap_or(2).max(1);
        let (x, y) = centre(&ui, target);
        ui.route_screen(&mut c, MenuEv::Hover { x, y, rel: 30.0 });
        assert_eq!(ui.menu.selected, target, "hover highlights");
        let page = ui.menu.page.clone();
        let (x, y) = centre(&ui, target);
        ui.route_screen(&mut c, MenuEv::Click { x, y, right: false });
        assert!(ui.menu.page != page || !ui.menu.visible, "the click chose the row ({}), page {}", ui.menu.chosen(), ui.menu.page);
    }

    #[test]
    fn a_stray_mouse_move_never_changes_the_choice_after_key_or_pad_use() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.open_menu(&mut c);
        let at = ui.menu.selected;
        let other = if at == 3 { 4 } else { 3 };
        let (x, y) = centre(&ui, other);
        ui.route_screen(&mut c, MenuEv::Hover { x, y, rel: 0.0 });
        ui.route_screen(&mut c, MenuEv::Hover { x, y, rel: 1.0 });
        ui.route_screen(&mut c, MenuEv::Hover { x, y, rel: 1.0 });
        assert_eq!(ui.menu.selected, at, "a tremble is not a movement");
        ui.route(&mut c, MenuEv::Key { code: 4194322, ctrl: false, shift: false, alt: false });
        let moved = ui.menu.selected;
        assert_eq!(moved, at + 1, "down moved one row");
        ui.route_screen(&mut c, MenuEv::Hover { x, y, rel: 2.0 });
        assert_eq!(ui.menu.selected, moved, "a little movement after a key does not take the choice back");
        ui.route_screen(&mut c, MenuEv::Hover { x, y, rel: 25.0 });
        assert_eq!(ui.menu.selected, other, "a real movement does");
        ui.route(&mut c, MenuEv::Btn { dev: 0, index: crate::bindings::jb::DPAD_UP });
        let after = ui.menu.selected;
        ui.route_screen(&mut c, MenuEv::Hover { x, y: centre(&ui, other).1, rel: 3.0 });
        assert_eq!(ui.menu.selected, after, "after a pad press, 3 px is a stray movement");
    }

    #[test]
    fn the_wheel_scrolls_a_long_list_and_a_right_click_goes_back() {
        let (mut ui, mut h, mut sim, mut cam) = world();
        let mut c = Ctx { h: &mut h, sim: &mut sim, cam: &mut cam };
        ui.open_menu(&mut c);
        ui.menu.show_advanced();
        let len = ui.menu.items.len();
        assert!(len > ROWS, "the advanced list has {len} rows");
        assert_eq!(ui.menu.top, 0);
        ui.route_screen(&mut c, MenuEv::Wheel { dy: -1.0 });
        ui.route_screen(&mut c, MenuEv::Wheel { dy: -1.0 });
        ui.route_screen(&mut c, MenuEv::Wheel { dy: -1.0 });
        assert_eq!(ui.menu.top, 3, "three notches down scroll three rows");
        assert!(ui.menu.selected >= 3, "the chosen row stays on show");
        ui.route_screen(&mut c, MenuEv::Wheel { dy: 1.0 });
        assert_eq!(ui.menu.top, 2, "and one back up");
        for _ in 0..100 {
            ui.route_screen(&mut c, MenuEv::Wheel { dy: -1.0 });
        }
        assert_eq!(ui.menu.top, len - ROWS, "the end of the list stops it");
        assert_eq!(ui.menu.page, "advanced");
        ui.route_screen(&mut c, MenuEv::Click { x: 10.0, y: 10.0, right: true });
        assert_eq!(ui.menu.page, "levels", "right click goes back, as Esc does");
    }
}
