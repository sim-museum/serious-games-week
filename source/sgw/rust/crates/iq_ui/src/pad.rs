// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use iq_pad::ring::{Ring, RingKind};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{Color, LogicalPosition, SharedString};

#[derive(Clone, Debug, PartialEq)]
pub struct RingView {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub colour: Color,
    pub label: SharedString,
    pub kind: i32,
}

pub fn kind_code(k: RingKind) -> i32 {
    match k {
        RingKind::Focus => 0,
        RingKind::Frame => 1,
        RingKind::Section => 2,
        RingKind::Chosen => 3,
    }
}

pub fn ring_views(rings: &[Ring]) -> Vec<RingView> {
    rings
        .iter()
        .map(|r| RingView {
            x: r.rect.x as f32,
            y: r.rect.y as f32,
            w: r.rect.w as f32,
            h: r.rect.h as f32,
            colour: Color::from_rgb_u8((r.colour >> 16) as u8, (r.colour >> 8) as u8, r.colour as u8),
            label: r.label.as_str().into(),
            kind: kind_code(r.kind),
        })
        .collect()
}

pub fn click(w: &slint::Window, x: f32, y: f32) {
    let position = LogicalPosition::new(x, y);
    w.dispatch_event(WindowEvent::PointerMoved { position });
    w.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
    w.dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
}

pub fn show_last_button() -> bool {
    std::env::var("SGW_PAD_DEBUG").is_ok_and(|v| !v.is_empty() && v != "0")
}

pub fn last_button_tail(last: &str) -> String {
    if last.is_empty() || !show_last_button() {
        String::new()
    } else {
        format!("      last button: {last}")
    }
}

pub fn rgb(c: (u8, u8, u8)) -> u32 {
    (c.0 as u32) << 16 | (c.1 as u32) << 8 | c.2 as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use iq_pad::Rect;

    #[test]
    fn rings_become_views() {
        let v = ring_views(&[Ring { rect: Rect::new(10, 20, 30, 40), colour: 0x3fa7f5, label: "Ann".into(), kind: RingKind::Frame }]);
        assert_eq!(v[0].kind, 1);
        assert_eq!((v[0].x, v[0].h), (10.0, 40.0));
        assert_eq!(v[0].colour, Color::from_rgb_u8(0x3f, 0xa7, 0xf5));
    }
}
