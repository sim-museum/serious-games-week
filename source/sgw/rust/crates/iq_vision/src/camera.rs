// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::image::{decode_png, Rgb};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PixelFormat {
    Mjpeg,
    Yuyv,
    Rgb,
}

#[derive(Clone, Debug)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub format: PixelFormat,
    pub data: Vec<u8>,
    pub sequence: u64,
}

impl Frame {
    pub fn to_rgb(&self) -> Result<Rgb, CameraError> {
        match self.format {
            PixelFormat::Rgb => {
                if self.data.len() < self.width * self.height * 3 {
                    return Err(CameraError::BadFrame("the frame is shorter than its size".into()));
                }
                Ok(Rgb { width: self.width, height: self.height, data: self.data[..self.width * self.height * 3].to_vec() })
            }
            PixelFormat::Yuyv => decode_yuyv(&self.data, self.width, self.height),
            PixelFormat::Mjpeg => decode_mjpeg(&self.data),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CameraError {
    NotFound(String),
    NoPermission(String),
    UsedByHeadTracker,
    Busy(String),
    NoUsableFormat,
    Timeout,
    BadFrame(String),
    End,
    System(String),
}

impl std::fmt::Display for CameraError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CameraError::NotFound(d) => write!(f, "No camera found at {d}"),
            #[cfg(not(windows))]
            CameraError::NoPermission(d) => {
                write!(f, "This program may not use the camera at {d}; the user needs to be in the video group")
            }
            #[cfg(windows)]
            CameraError::NoPermission(_) => write!(
                f,
                "The system does not let this program use the camera: in Settings, Privacy and security, Camera, turn on \"Let desktop apps access your camera\""
            ),
            CameraError::UsedByHeadTracker => write!(f, "{}", crate::ownership::HEAD_TRACKER_MESSAGE),
            CameraError::Busy(who) => write!(f, "Another program is using the camera ({who}); close it and try again"),
            CameraError::NoUsableFormat => write!(f, "The camera offers no picture format this program can read"),
            CameraError::Timeout => write!(f, "The camera sent no picture in time"),
            CameraError::BadFrame(e) => write!(f, "A camera picture could not be read: {e}"),
            CameraError::End => write!(f, "No more pictures"),
            CameraError::System(e) => write!(f, "Camera error: {e}"),
        }
    }
}

impl std::error::Error for CameraError {}

#[derive(Clone, Debug, PartialEq)]
pub struct CameraInfo {
    pub source: String,
    pub width: usize,
    pub height: usize,
    pub format: PixelFormat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Control {
    ExposureAuto,
    AutoWhiteBalance,
    AutoFocus,
}

impl Control {
    pub const AUTOMATICS: [Control; 3] = [Control::ExposureAuto, Control::AutoWhiteBalance, Control::AutoFocus];

    pub fn name(self) -> &'static str {
        match self {
            Control::ExposureAuto => "automatic exposure",
            Control::AutoWhiteBalance => "automatic white balance",
            Control::AutoFocus => "automatic focus",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ControlError {
    NotOffered,
    Refused(String),
}

impl std::fmt::Display for ControlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ControlError::NotOffered => write!(f, "not offered by this camera"),
            ControlError::Refused(e) => write!(f, "refused by the camera ({e})"),
        }
    }
}

impl std::error::Error for ControlError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlResult {
    pub control: Control,
    pub outcome: Result<(), ControlError>,
}

impl ControlResult {
    pub fn locked(&self) -> bool {
        self.outcome.is_ok()
    }
    pub fn words(&self) -> String {
        match &self.outcome {
            Ok(()) => "locked".into(),
            Err(e) => e.to_string(),
        }
    }
}

pub trait Camera: Send {
    fn info(&self) -> CameraInfo;
    fn grab(&mut self) -> Result<Frame, CameraError>;
    fn set_control(&mut self, control: Control, value: i32) -> Result<(), ControlError> {
        let _ = (control, value);
        Err(ControlError::NotOffered)
    }
    fn lock_automatics(&mut self) -> Vec<ControlResult> {
        Control::AUTOMATICS.iter().map(|&control| ControlResult { control, outcome: self.set_control(control, 0) }).collect()
    }
}

#[derive(Clone)]
pub struct SharedCamera(std::sync::Arc<std::sync::Mutex<Box<dyn Camera>>>);

impl SharedCamera {
    pub fn new(c: Box<dyn Camera>) -> SharedCamera {
        SharedCamera(std::sync::Arc::new(std::sync::Mutex::new(c)))
    }
    fn get(&self) -> std::sync::MutexGuard<'_, Box<dyn Camera>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Camera for SharedCamera {
    fn info(&self) -> CameraInfo {
        self.get().info()
    }
    fn grab(&mut self) -> Result<Frame, CameraError> {
        self.get().grab()
    }
    fn set_control(&mut self, control: Control, value: i32) -> Result<(), ControlError> {
        self.get().set_control(control, value)
    }
    fn lock_automatics(&mut self) -> Vec<ControlResult> {
        self.get().lock_automatics()
    }
}

pub fn decode_yuyv(data: &[u8], width: usize, height: usize) -> Result<Rgb, CameraError> {
    if width % 2 != 0 || data.len() < width * height * 2 {
        return Err(CameraError::BadFrame("a YUYV frame has the wrong size".into()));
    }
    let mut out = Vec::with_capacity(width * height * 3);
    let conv = |y: u8, u: u8, v: u8| -> [u8; 3] {
        let c = (y as f32 - 16.0) * 1.164;
        let d = u as f32 - 128.0;
        let e = v as f32 - 128.0;
        let cl = |x: f32| x.round().clamp(0.0, 255.0) as u8;
        [cl(c + 1.596 * e), cl(c - 0.392 * d - 0.813 * e), cl(c + 2.017 * d)]
    };
    for q in data[..width * height * 2].chunks_exact(4) {
        out.extend_from_slice(&conv(q[0], q[1], q[3]));
        out.extend_from_slice(&conv(q[2], q[1], q[3]));
    }
    Ok(Rgb { width, height, data: out })
}

pub fn encode_yuyv(img: &Rgb) -> Vec<u8> {
    let mut out = Vec::with_capacity(img.width * img.height * 2);
    let yuv = |p: &[u8]| -> (f32, f32, f32) {
        let (r, g, b) = (p[0] as f32, p[1] as f32, p[2] as f32);
        let y = 16.0 + 0.257 * r + 0.504 * g + 0.098 * b;
        let u = 128.0 - 0.148 * r - 0.291 * g + 0.439 * b;
        let v = 128.0 + 0.439 * r - 0.368 * g - 0.071 * b;
        (y, u, v)
    };
    let cl = |x: f32| x.round().clamp(0.0, 255.0) as u8;
    for pair in img.data.chunks_exact(6) {
        let (y0, u0, v0) = yuv(&pair[0..3]);
        let (y1, u1, v1) = yuv(&pair[3..6]);
        out.extend_from_slice(&[cl(y0), cl((u0 + u1) / 2.0), cl(y1), cl((v0 + v1) / 2.0)]);
    }
    out
}

pub fn decode_mjpeg(data: &[u8]) -> Result<Rgb, CameraError> {
    use zune_core::bytestream::ZCursor;
    use zune_core::colorspace::ColorSpace;
    use zune_core::options::DecoderOptions;
    let opts = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut d = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(data), opts);
    let px = d.decode().map_err(|e| CameraError::BadFrame(format!("{e:?}")))?;
    let info = d.info().ok_or_else(|| CameraError::BadFrame("no picture size".into()))?;
    let (w, h) = (info.width as usize, info.height as usize);
    if px.len() != w * h * 3 {
        return Err(CameraError::BadFrame("unexpected JPEG colour layout".into()));
    }
    Ok(Rgb { width: w, height: h, data: px })
}

pub struct PictureCamera {
    frames: Vec<Rgb>,
    next: usize,
    repeat: bool,
    seq: u64,
    label: String,
}

impl PictureCamera {
    pub fn new(label: &str, frames: Vec<Rgb>, repeat: bool) -> PictureCamera {
        PictureCamera { frames, next: 0, repeat, seq: 0, label: label.into() }
    }
    pub fn from_folder(dir: &Path, repeat: bool) -> Result<PictureCamera, CameraError> {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
            .map_err(|e| CameraError::NotFound(format!("{}: {e}", dir.display())))?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
            .collect();
        files.sort();
        let mut frames = Vec::new();
        for f in files {
            let bytes = std::fs::read(&f).map_err(|e| CameraError::System(e.to_string()))?;
            frames.push(decode_png(&bytes).map_err(CameraError::BadFrame)?);
        }
        Ok(PictureCamera::new(&dir.display().to_string(), frames, repeat))
    }
}

impl Camera for PictureCamera {
    fn info(&self) -> CameraInfo {
        let (w, h) = self.frames.first().map(|f| (f.width, f.height)).unwrap_or((0, 0));
        CameraInfo { source: self.label.clone(), width: w, height: h, format: PixelFormat::Rgb }
    }
    fn grab(&mut self) -> Result<Frame, CameraError> {
        if self.next >= self.frames.len() {
            if !self.repeat || self.frames.is_empty() {
                return Err(CameraError::End);
            }
            self.next = 0;
        }
        let f = &self.frames[self.next];
        self.next += 1;
        let seq = self.seq;
        self.seq += 1;
        Ok(Frame { width: f.width, height: f.height, format: PixelFormat::Rgb, data: f.data.clone(), sequence: seq })
    }
}

pub struct SyntheticCamera<F: FnMut(u64) -> Option<Rgb> + Send> {
    render: F,
    seq: u64,
    width: usize,
    height: usize,
}

impl<F: FnMut(u64) -> Option<Rgb> + Send> SyntheticCamera<F> {
    pub fn new(width: usize, height: usize, render: F) -> Self {
        SyntheticCamera { render, seq: 0, width, height }
    }
}

impl<F: FnMut(u64) -> Option<Rgb> + Send> Camera for SyntheticCamera<F> {
    fn info(&self) -> CameraInfo {
        CameraInfo { source: "synthetic".into(), width: self.width, height: self.height, format: PixelFormat::Rgb }
    }
    fn grab(&mut self) -> Result<Frame, CameraError> {
        let img = (self.render)(self.seq).ok_or(CameraError::End)?;
        let seq = self.seq;
        self.seq += 1;
        Ok(Frame { width: img.width, height: img.height, format: PixelFormat::Rgb, data: img.data, sequence: seq })
    }
}
