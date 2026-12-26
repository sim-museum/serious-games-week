// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::week::Menu;
use iq_pad::screen::{Dialog, DialogAct, PadScreen};
use iq_ui::dialogpad;
use slint::{ComponentHandle, Model};

pub struct WeekPad<'a> {
    pub menu: &'a Menu,
}

fn part(m: &Menu) -> Option<(&'static str, Option<&'static str>)> {
    if m.get_lobby_open() {
        Some(("lobby", Some("LobbyPanel")))
    } else if m.get_fb_open() {
        Some(("filebrowser", Some("FileBrowser")))
    } else if m.get_gs_open() {
        Some((if m.get_gs_tab() == crate::ht_box::HT_TAB { "settings-headtracking" } else { "settings-ai" }, Some("GlobalSettingsBox")))
    } else if m.get_about_open() {
        Some(("about", Some("AboutDialog")))
    } else if m.get_choice_open() {
        Some(("choice", Some("Menu::choice-box")))
    } else if m.get_flight_open() {
        Some(("flight", Some("Menu::flight-box")))
    } else {
        Some(("menu", None))
    }
}

impl PadScreen for WeekPad<'_> {
    fn dialog(&self) -> Option<Dialog> {
        match part(self.menu)? {
            (key, Some(c)) => dialogpad::dialog_under(self.menu, key, c),
            (key, None) => Some(dialogpad::dialog(self.menu, key, None)),
        }
    }
    fn dialog_start(&self) -> Option<String> {
        let (key, _) = part(self.menu)?;
        if key != "menu" {
            return None;
        }
        let i = usize::try_from(self.menu.get_selected()).ok()?;
        let d = self.menu.get_days().row_data(i)?;
        let label = format!("{} {}", d.label, d.game);
        self.dialog()?.points.into_iter().find(|p| p.label == label).map(|p| p.id)
    }
    fn dialog_activate(&mut self, _seat: i64, id: &str) {
        match part(self.menu) {
            Some((_, Some(c))) => {
                dialogpad::activate_under(self.menu, c, id);
            }
            Some((_, None)) => {
                dialogpad::activate(self.menu, None, id);
            }
            None => {}
        }
    }
    fn dialog_act(&mut self, _seat: i64, act: DialogAct) {
        let Some((_, Some(c))) = part(self.menu) else { return };
        match act {
            DialogAct::Back => {
                dialogpad::back_under(self.menu, c);
            }
            DialogAct::Scroll(p) => {
                dialogpad::scroll_under(self.menu, c, p);
            }
        }
    }
    fn screen(&self) -> iq_common::zoom::Screen {
        let s = self.menu.window().size().to_logical(self.menu.window().scale_factor());
        iq_common::zoom::Screen::new(s.width.round() as i32, s.height.round() as i32)
    }
    fn points(&self) -> Vec<iq_pad::focus::Point> {
        vec![]
    }
    fn activate(&mut self, _seat: i64, _point: &str) {}

    fn dialog_grid_points(&self, d: &Dialog) -> Vec<iq_pad::focus::Point> {
        match part(self.menu) {
            Some((_, c)) => iq_ui::pointscan::scan(self.menu, c),
            None => d.points.clone(),
        }
    }
    fn grid_points(&self) -> Vec<iq_pad::focus::Point> {
        iq_ui::pointscan::scan(self.menu, None)
    }
    fn grid_click(&mut self, id: &str) -> bool {
        iq_ui::pointscan::click_id(self.menu.window(), id)
    }
}
