// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod bind;
pub mod calib;
pub mod buttons;
pub mod default_controller;
pub mod dev;
pub mod evdev;
pub mod fallback;
pub mod focus;
pub mod grid;
pub mod haptic;
pub mod kind;
pub mod letters;
pub mod menu;
pub mod pick;
pub mod privacy;
pub mod report;
pub mod ring;
pub mod screen;
pub mod sdl;
pub mod sdl_win;
pub mod seat;

pub use dev::{Button, PadEvent, PadInfo, PadSource};
pub use iq_common::zoom::Rect;
pub use iq_common::hints;
pub use iq_common::hints::InputKind;
