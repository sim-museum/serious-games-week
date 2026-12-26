// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::Rect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RingKind {
    Focus,
    Frame,
    Section,
    Chosen,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ring {
    pub rect: Rect,
    pub colour: u32,
    pub label: String,
    pub kind: RingKind,
}

pub const WIDTH: f32 = 4.0;
