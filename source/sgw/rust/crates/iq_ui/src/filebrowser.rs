// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_common::files::{Event, FileBrowser, Mode};

pub struct View {
    pub title: String,
    pub path: String,
    pub save_mode: bool,
    pub name: String,
    pub error: String,
    pub confirm: String,
    pub ok_text: String,
    pub selected: i32,
    pub rows: Vec<(String, bool)>,
    pub places: Vec<(String, bool)>,
}

pub fn view(b: &FileBrowser) -> View {
    View {
        title: b.title.clone(),
        path: b.dir().display().to_string(),
        save_mode: b.mode == Mode::Save,
        name: b.name().to_string(),
        error: b.error().to_string(),
        confirm: b.confirm_text().unwrap_or_default(),
        ok_text: b.ok_text().to_string(),
        selected: b.selected().map_or(-1, |i| i as i32),
        rows: b.entries().iter().map(|e| (e.name.clone(), e.is_dir)).collect(),
        places: b.places().iter().enumerate().map(|(i, p)| (p.label.clone(), b.is_here(i))).collect(),
    }
}

pub fn event_for(which: &str, i: i32) -> Event {
    let i = i.max(0) as usize;
    match which {
        "select" => Event::Select(i),
        "open" => Event::Open(i),
        _ => Event::Place(i),
    }
}

#[macro_export]
macro_rules! file_browser_data {
    ($b:expr, $data:ident, $row:ident, $place:ident) => {{
        let v = $crate::filebrowser::view($b);
        $data {
            title: v.title.into(),
            path: v.path.into(),
            save_mode: v.save_mode,
            name: v.name.into(),
            error: v.error.into(),
            confirm: v.confirm.into(),
            ok_text: v.ok_text.into(),
            selected: v.selected,
            rows: ::slint::ModelRc::new(::slint::VecModel::from(
                v.rows.into_iter().map(|(n, d)| $row { name: n.into(), is_dir: d }).collect::<Vec<_>>(),
            )),
            places: ::slint::ModelRc::new(::slint::VecModel::from(
                v.places.into_iter().map(|(l, h)| $place { label: l.into(), here: h }).collect::<Vec<_>>(),
            )),
        }
    }};
}
