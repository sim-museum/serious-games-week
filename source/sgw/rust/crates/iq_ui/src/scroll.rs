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

#[cfg(test)]
mod tests {
    use super::*;

    fn view(offset: f32, scale: f32) -> View {
        View { offset, max: 1000.3, page: 400.0, line: 54.0, overlap: 26.0, scale }
    }

    #[test]
    fn a_page_is_the_view_less_one_line_and_the_ends_hold() {
        let v = view(0.0, 1.0);
        assert_eq!(apply(&v, Cmd::Page(1.0)), 374.0);
        assert_eq!(apply(&view(374.0, 1.0), Cmd::Page(-1.0)), 0.0);
        assert_eq!(apply(&v, Cmd::Page(-1.0)), 0.0, "never above the top");
        assert_eq!(apply(&v, Cmd::Bottom), 1000.0, "the end on a whole pixel, not past the text");
        assert_eq!(apply(&view(1000.0, 1.0), Cmd::Page(1.0)), 1000.0, "never past the end");
        assert_eq!(apply(&view(500.0, 1.0), Cmd::Top), 0.0);
        assert_eq!(apply(&v, Cmd::Line(1.0)), 54.0);
        assert_eq!(apply(&v, Cmd::Wheel(-60.0)), 60.0);
        assert_eq!(apply(&view(60.0, 1.0), Cmd::Wheel(60.0)), 0.0);
        let tiny = View { page: 10.0, ..v };
        assert!(apply(&tiny, Cmd::Page(1.0)) >= 26.0);
    }

    #[test]
    fn offsets_sit_on_whole_physical_pixels_at_every_scale() {
        for scale in [1.0f32, 1.25, 1.5, 1.75, 2.0] {
            let mut o = 0.0;
            for cmd in [Cmd::Page(1.0), Cmd::Line(1.0), Cmd::Wheel(-37.3), Cmd::Page(1.0), Cmd::Bottom, Cmd::Page(-1.0), Cmd::Line(-1.0)] {
                o = apply(&View { offset: o, max: 1234.567, page: 401.7, line: 54.0, overlap: 26.1, scale }, cmd);
                let px = o * scale;
                assert!((px - px.round()).abs() < 1e-3, "{scale}: {o} is {px} physical px");
                assert!(o >= 0.0 && o <= 1234.567, "{scale}: {o}");
                assert_eq!(snap(o, scale), o);
                assert_eq!(reclamp(o, 1234.567, scale), o);
            }
        }
    }

    #[test]
    fn an_end_that_moves_back_and_forth_does_not_move_the_view_back_and_forth() {
        let scale = 1.25;
        let o = apply(&View { offset: 0.0, max: 900.0, page: 400.0, line: 54.0, overlap: 26.0, scale }, Cmd::Bottom);
        assert_eq!(o, 900.0);
        let o2 = reclamp(o, 880.4, scale);
        assert!(o2 <= 880.4 && (o2 * scale - (o2 * scale).round()).abs() < 1e-3);
        let mut seen = vec![];
        for i in 0..100 {
            let max = if i % 2 == 0 { 900.0 } else { 880.4 };
            seen.push(reclamp(o2, max, scale));
        }
        assert!(seen.iter().all(|&x| x == o2), "{seen:?}");
    }

    #[test]
    fn keys() {
        use slint::platform::Key;
        let s = |k: Key| char::from(k).to_string();
        assert_eq!(key_cmd(&s(Key::PageDown), false), Some(Cmd::Page(1.0)));
        assert_eq!(key_cmd(&s(Key::PageUp), false), Some(Cmd::Page(-1.0)));
        assert_eq!(key_cmd(&s(Key::Home), false), Some(Cmd::Top));
        assert_eq!(key_cmd(&s(Key::End), false), Some(Cmd::Bottom));
        assert_eq!(key_cmd(&s(Key::DownArrow), false), None);
        assert_eq!(key_cmd(&s(Key::DownArrow), true), Some(Cmd::Line(1.0)));
        assert_eq!(key_cmd("a", true), None);
    }
}
