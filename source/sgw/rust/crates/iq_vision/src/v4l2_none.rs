// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::camera::{Camera, CameraError, CameraInfo, Control as CameraControl, ControlError, Frame};
use crate::ownership;
use std::path::{Path, PathBuf};

pub const UNAVAILABLE: &str = "the table camera works on Linux only in this version";

pub fn list_devices() -> Vec<PathBuf> {
    Vec::new()
}

#[derive(Clone, Debug)]
pub struct Request {
    pub width: u32,
    pub height: u32,
    pub formats: Vec<crate::camera::PixelFormat>,
    pub buffers: u32,
    pub timeout_ms: i32,
    pub head_tracker_home: Option<PathBuf>,
}

impl Default for Request {
    fn default() -> Self {
        Request {
            width: 1920,
            height: 1080,
            formats: vec![crate::camera::PixelFormat::Mjpeg, crate::camera::PixelFormat::Yuyv],
            buffers: 4,
            timeout_ms: 2000,
            head_tracker_home: ownership::default_head_tracker_home(),
        }
    }
}

pub enum V4l2Camera {}

impl V4l2Camera {
    pub fn open(_path: &Path, _req: &Request) -> Result<V4l2Camera, CameraError> {
        Err(CameraError::System(UNAVAILABLE.into()))
    }

    pub fn set_control_id(&self, _id: u32, _value: i32) -> Result<(), ControlError> {
        match *self {}
    }
}

impl Camera for V4l2Camera {
    fn info(&self) -> CameraInfo {
        match *self {}
    }

    fn set_control(&mut self, _control: CameraControl, _value: i32) -> Result<(), ControlError> {
        match *self {}
    }

    fn grab(&mut self) -> Result<Frame, CameraError> {
        match *self {}
    }
}
