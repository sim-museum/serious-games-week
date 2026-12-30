// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Line(f32),
    Page(f32),
    Wheel(f32),
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub offset: f32,
    pub max: f32,
    pub page: f32,
    pub line: f32,
    pub overlap: f32,
    pub scale: f32,
}

pub fn snap(v: f32, scale: f32) -> f32 {
    let s = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    (v * s).round() / s
}

pub fn snap_max(max: f32, scale: f32) -> f32 {
    let s = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
    if !max.is_finite() || max <= 0.0 {
        return 0.0;
    }
    ((max * s + 1e-3).floor() / s).max(0.0)
}

pub fn page_step(page: f32, overlap: f32) -> f32 {
    (page - overlap).max(overlap.max(1.0)).max(1.0)
}

pub fn apply(v: &View, cmd: Cmd) -> f32 {
    let max = snap_max(v.max, v.scale);
    let target = match cmd {
        Cmd::Line(n) => v.offset + n * v.line,
        Cmd::Page(n) => v.offset + n * page_step(v.page, v.overlap),
        Cmd::Wheel(dy) => v.offset - dy,
        Cmd::Top => 0.0,
        Cmd::Bottom => max,
    };
    let t = if target.is_finite() { target } else { v.offset };
    snap(t.clamp(0.0, max), v.scale).clamp(0.0, max)
}

pub fn reclamp(offset: f32, max: f32, scale: f32) -> f32 {
    let m = snap_max(max, scale);
    if offset > m { m } else { offset }
}

pub fn key_cmd(text: &str, arrows: bool) -> Option<Cmd> {
    use slint::platform::Key;
    let k = |key: Key| text == char::from(key).to_string();
    if k(Key::PageUp) {
        Some(Cmd::Page(-1.0))
    } else if k(Key::PageDown) {
        Some(Cmd::Page(1.0))
    } else if k(Key::Home) {
        Some(Cmd::Top)
    } else if k(Key::End) {
        Some(Cmd::Bottom)
    } else if arrows && k(Key::UpArrow) {
        Some(Cmd::Line(-1.0))
    } else if arrows && k(Key::DownArrow) {
        Some(Cmd::Line(1.0))
    } else {
        None
    }
}

