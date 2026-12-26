// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
pub mod calib;
pub mod camera;
pub mod capture;
pub mod cards;
pub mod cardzones;
pub mod geom;
pub mod gridcount;
pub mod image;
pub mod inkcards;
pub mod marker;
pub mod ownership;
pub mod quad;
pub mod sheet;
pub mod status;
pub mod stones;
pub mod synth;
#[cfg(windows)]
pub mod mf;
#[cfg(target_os = "linux")]
pub mod v4l2;
#[cfg(windows)]
pub mod v4l2 {
    pub use crate::mf::{list_devices, Request, V4l2Camera};
}
#[cfg(not(any(target_os = "linux", windows)))]
#[path = "v4l2_none.rs"]
pub mod v4l2;

pub use camera::{Camera, CameraError, CameraInfo, Control, ControlError, ControlResult, Frame, PixelFormat, SharedCamera};
pub use geom::{Homography, Pt};
pub use image::{Gray, Rgb};
