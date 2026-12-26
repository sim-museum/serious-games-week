// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::camera::{CameraError, PixelFormat};
use crate::image::Rgb;
use std::path::Path;

pub use crate::v4l2::{list_devices, Request, V4l2Camera as SystemCamera};

#[cfg(target_os = "linux")]
pub const BACKEND: &str = "Linux video capture (v4l2)";
#[cfg(windows)]
pub const BACKEND: &str = "Windows Media Foundation";
#[cfg(not(any(target_os = "linux", windows)))]
pub const BACKEND: &str = "none (no camera capture on this system)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subtype {
    Mjpeg,
    Yuy2,
    Nv12,
    Other([u8; 4]),
}

impl Subtype {
    pub fn from_fourcc(f: [u8; 4]) -> Subtype {
        match &f {
            b"MJPG" => Subtype::Mjpeg,
            b"YUY2" | b"YUYV" => Subtype::Yuy2,
            b"NV12" => Subtype::Nv12,
            _ => Subtype::Other(f),
        }
    }
    pub fn label(self) -> String {
        match self {
            Subtype::Mjpeg => "MJPG".into(),
            Subtype::Yuy2 => "YUY2".into(),
            Subtype::Nv12 => "NV12".into(),
            Subtype::Other(f) => f.iter().map(|&b| if b.is_ascii_graphic() { b as char } else { '?' }).collect(),
        }
    }
    pub fn readable(self) -> Option<PixelFormat> {
        match self {
            Subtype::Mjpeg => Some(PixelFormat::Mjpeg),
            Subtype::Yuy2 => Some(PixelFormat::Yuyv),
            Subtype::Nv12 => Some(PixelFormat::Rgb),
            Subtype::Other(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mode {
    pub subtype: Subtype,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
}

impl Mode {
    pub fn label(&self) -> String {
        if self.fps > 0.0 {
            format!("{} {}x{} {:.0} fps", self.subtype.label(), self.width, self.height, self.fps)
        } else {
            format!("{} {}x{}", self.subtype.label(), self.width, self.height)
        }
    }
}

pub fn choose_mode(modes: &[Mode], req: &Request) -> Option<usize> {
    let rank_format = |s: Subtype| -> Option<usize> {
        let pf = s.readable()?;
        match req.formats.iter().position(|&f| f == pf) {
            Some(i) => Some(i),
            None if s == Subtype::Nv12 => Some(req.formats.len()),
            None => None,
        }
    };
    let want = req.width as u64 * req.height as u64;
    let score = |m: &Mode| -> Option<(u8, u64, usize, i64)> {
        let f = rank_format(m.subtype)?;
        let area = m.width as u64 * m.height as u64;
        let exact = m.width == req.width && m.height == req.height;
        let (class, dist) = if exact {
            (0, 0)
        } else if area <= want {
            (1, want - area)
        } else {
            (2, area - want)
        };
        Some((class, dist, f, -((m.fps * 100.0) as i64)))
    };
    modes.iter().enumerate().filter_map(|(i, m)| score(m).map(|s| (s, i))).min_by(|a, b| a.0.cmp(&b.0)).map(|(_, i)| i)
}

pub fn nv12_to_rgb(data: &[u8], width: usize, height: usize, stride: usize) -> Result<Rgb, CameraError> {
    let stride = stride.max(width);
    let need = stride * height + stride * height.div_ceil(2);
    if width == 0 || height == 0 || data.len() < need - (stride - width) {
        return Err(CameraError::BadFrame(format!("NV12 picture of {} bytes for {width}x{height}", data.len())));
    }
    let uv = &data[stride * height..];
    let mut out = Rgb::new(width, height, [0, 0, 0]);
    for y in 0..height {
        for x in 0..width {
            let yy = data[y * stride + x] as f32;
            let o = (y / 2) * stride + (x & !1);
            let u = uv.get(o).copied().unwrap_or(128) as f32 - 128.0;
            let v = uv.get(o + 1).copied().unwrap_or(128) as f32 - 128.0;
            let c = (yy - 16.0).max(0.0) * 1.164;
            let p = (y * width + x) * 3;
            out.data[p] = (c + 1.596 * v).clamp(0.0, 255.0) as u8;
            out.data[p + 1] = (c - 0.392 * u - 0.813 * v).clamp(0.0, 255.0) as u8;
            out.data[p + 2] = (c + 2.017 * u).clamp(0.0, 255.0) as u8;
        }
    }
    Ok(out)
}

pub fn unpad_rows(data: &[u8], row: usize, height: usize) -> Vec<u8> {
    if height == 0 || data.len() <= row * height {
        return data.to_vec();
    }
    let stride = data.len() / height;
    if stride < row {
        return data.to_vec();
    }
    let mut out = Vec::with_capacity(row * height);
    for y in 0..height {
        out.extend_from_slice(&data[y * stride..y * stride + row]);
    }
    out
}

pub fn short_name(device: &Path) -> String {
    let s = device.to_string_lossy();
    if s.starts_with(r"\\?\") || s.contains('#') || s.contains('{') {
        return String::new();
    }
    device.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeviceReport {
    pub id: String,
    pub name: String,
    pub modes: Vec<Mode>,
    pub controls: Vec<String>,
    pub note: String,
}

pub fn devices() -> Vec<DeviceReport> {
    platform_devices()
}

#[cfg(target_os = "linux")]
fn platform_devices() -> Vec<DeviceReport> {
    let tracker = crate::ownership::default_head_tracker_home();
    list_devices()
        .into_iter()
        .map(|d| {
            let node = d.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
            let sys = Path::new("/sys/class/video4linux").join(&node);
            let read = |f: &str| std::fs::read_to_string(sys.join(f)).map(|s| s.trim().to_string()).unwrap_or_default();
            let index = read("index");
            let mut note = match crate::ownership::check(&d, Path::new("/proc"), tracker.as_deref()) {
                crate::ownership::Ownership::Free => String::new(),
                crate::ownership::Ownership::HeadTracker => "in use by the head tracker".into(),
                crate::ownership::Ownership::OtherProgram { name, .. } => format!("in use by {name}"),
            };
            if !index.is_empty() && index != "0" {
                let extra = "a second node of the same camera (usually not the picture)";
                note = if note.is_empty() { extra.into() } else { format!("{note}; {extra}") };
            }
            DeviceReport {
                id: d.display().to_string(),
                name: read("name"),
                modes: Vec::new(),
                controls: vec![format!("formats and controls: v4l2-ctl -d {} --list-formats-ext --list-ctrls", d.display())],
                note,
            }
        })
        .collect()
}

#[cfg(windows)]
fn platform_devices() -> Vec<DeviceReport> {
    crate::mf::describe_devices()
}

#[cfg(not(any(target_os = "linux", windows)))]
fn platform_devices() -> Vec<DeviceReport> {
    Vec::new()
}

pub fn report_text(reports: &[DeviceReport]) -> String {
    let mut s = format!("Table cameras ({BACKEND}): {} found\n", reports.len());
    if reports.is_empty() {
        s.push_str("  none: connect the camera, then run this again\n");
    }
    for (i, r) in reports.iter().enumerate() {
        s.push_str(&format!("Camera {}: {}\n", i + 1, if r.name.is_empty() { "(no name)" } else { &r.name }));
        s.push_str(&format!("  id: {}\n", r.id));
        if !r.note.is_empty() {
            s.push_str(&format!("  note: {}\n", r.note));
        }
        if !r.modes.is_empty() {
            let req = Request::default();
            let pick = choose_mode(&r.modes, &req);
            s.push_str(&format!("  picture modes ({}):\n", r.modes.len()));
            for (j, m) in r.modes.iter().enumerate() {
                let mark = if Some(j) == pick { "  <- the games use this one" } else { "" };
                s.push_str(&format!("    {}{mark}\n", m.label()));
            }
            if pick.is_none() {
                s.push_str("    none the games can read (they need MJPG, YUY2 or NV12)\n");
            }
        }
        for c in &r.controls {
            s.push_str(&format!("  {c}\n"));
        }
    }
    s
}

pub fn report() -> String {
    report_text(&devices())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(s: &[u8; 4], w: u32, h: u32, fps: f32) -> Mode {
        Mode { subtype: Subtype::from_fourcc(*s), width: w, height: h, fps }
    }

    #[test]
    fn mode_choice_prefers_the_requested_size_and_format() {
        let req = Request::default();
        let modes = vec![m(b"YUY2", 1920, 1080, 5.0), m(b"MJPG", 1280, 720, 30.0), m(b"MJPG", 1920, 1080, 30.0)];
        assert_eq!(choose_mode(&modes, &req), Some(2));
        let modes = vec![m(b"YUY2", 1920, 1080, 5.0), m(b"MJPG", 1280, 720, 30.0)];
        assert_eq!(choose_mode(&modes, &req), Some(0), "the exact size beats a smaller one in a better format");
        let modes = vec![m(b"MJPG", 640, 480, 30.0), m(b"MJPG", 1280, 720, 30.0), m(b"MJPG", 2592, 1944, 15.0)];
        assert_eq!(choose_mode(&modes, &req), Some(1), "the largest not over the area");
        let modes = vec![m(b"NV12", 1920, 1080, 30.0), m(b"H264", 1920, 1080, 30.0)];
        assert_eq!(choose_mode(&modes, &req), Some(0), "NV12 is read when nothing better is offered");
        let modes = vec![m(b"H264", 1920, 1080, 30.0)];
        assert_eq!(choose_mode(&modes, &req), None);
        let modes = vec![m(b"MJPG", 1920, 1080, 15.0), m(b"MJPG", 1920, 1080, 30.0)];
        assert_eq!(choose_mode(&modes, &req), Some(1), "the faster on a tie");
    }

    #[test]
    fn nv12_grey_and_colour() {
        let data = [235, 235, 16, 16, 128, 128];
        let rgb = nv12_to_rgb(&data, 2, 2, 2).unwrap();
        assert!(rgb.data[..6].iter().all(|&v| v >= 250), "{:?}", &rgb.data[..6]);
        assert!(rgb.data[6..].iter().all(|&v| v <= 2));
        let data = [128, 128, 128, 128, 90, 240];
        let rgb = nv12_to_rgb(&data, 2, 2, 2).unwrap();
        assert!(rgb.data[0] > rgb.data[1] && rgb.data[0] > rgb.data[2], "{:?}", &rgb.data[..3]);
        assert!(nv12_to_rgb(&data[..3], 2, 2, 2).is_err());
    }

    #[test]
    fn padded_rows_are_packed() {
        let data = [1, 2, 9, 9, 3, 4, 9, 9];
        assert_eq!(unpad_rows(&data, 2, 2), vec![1, 2, 3, 4]);
        assert_eq!(unpad_rows(&[1, 2, 3, 4], 2, 2), vec![1, 2, 3, 4]);
    }

    #[test]
    fn short_names() {
        assert_eq!(short_name(Path::new("/dev/video0")), "video0");
        assert_eq!(short_name(Path::new(r"\\?\usb#vid_32e4&pid_9230&mi_00#6&1&0&0000#{e5323777-f976-4f5b-9b55-b94699c46e44}\global")), "");
    }

    #[test]
    fn report_text_marks_the_mode_used() {
        let r = DeviceReport {
            id: "x".into(),
            name: "USB camera".into(),
            modes: vec![m(b"YUY2", 640, 480, 30.0), m(b"MJPG", 1920, 1080, 30.0)],
            controls: vec!["focus: manual".into()],
            note: String::new(),
        };
        let t = report_text(&[r]);
        assert!(t.contains("1 found") && t.contains("MJPG 1920x1080 30 fps  <- the games use this one"), "{t}");
        assert!(report_text(&[]).contains("none: connect the camera"));
    }
}
