// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![allow(dead_code)]
use i_slint_backend_testing::{ElementHandle, ElementQuery};
use slint::ComponentHandle;

#[derive(Clone, Debug)]
pub struct El {
    pub kind: String,
    pub id: String,
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl El {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
}

fn describe(e: &ElementHandle) -> El {
    let mut text = String::new();
    for t in [e.accessible_label(), e.accessible_value(), e.accessible_description(), e.accessible_placeholder_text()].into_iter().flatten() {
        if !t.is_empty() {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(&t);
        }
    }
    let (p, s) = (e.absolute_position(), e.size());
    El { kind: e.type_name().map(|s| s.to_string()).unwrap_or_default(), id: e.id().map(|s| s.to_string()).unwrap_or_default(), text, x: p.x, y: p.y, w: s.width, h: s.height }
}

pub fn elements<C: ComponentHandle>(win: &C) -> Vec<El> {
    ElementQuery::from_root(win).match_descendants().find_all().iter().map(describe).collect()
}

pub fn texts<C: ComponentHandle>(win: &C) -> Vec<String> {
    elements(win).into_iter().map(|e| e.text).filter(|t| !t.is_empty()).collect()
}
