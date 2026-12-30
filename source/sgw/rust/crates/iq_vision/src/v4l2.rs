// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::camera::{Camera, CameraError, CameraInfo, Control as CameraControl, ControlError, Frame, PixelFormat};
use crate::ownership::{self, Ownership};
use std::ffi::CString;
use std::path::{Path, PathBuf};

const fn ioc(dir: u64, nr: u64, size: usize) -> u64 {
    (dir << 30) | ((size as u64) << 16) | ((b'V' as u64) << 8) | nr
}
const IOC_W: u64 = 1;
const IOC_R: u64 = 2;
const IOC_RW: u64 = 3;

pub const VIDIOC_QUERYCAP: u64 = ioc(IOC_R, 0, std::mem::size_of::<Capability>());
pub const VIDIOC_S_FMT: u64 = ioc(IOC_RW, 5, std::mem::size_of::<Format>());
pub const VIDIOC_REQBUFS: u64 = ioc(IOC_RW, 8, std::mem::size_of::<RequestBuffers>());
pub const VIDIOC_QUERYBUF: u64 = ioc(IOC_RW, 9, std::mem::size_of::<Buffer>());
pub const VIDIOC_QBUF: u64 = ioc(IOC_RW, 15, std::mem::size_of::<Buffer>());
pub const VIDIOC_DQBUF: u64 = ioc(IOC_RW, 17, std::mem::size_of::<Buffer>());
pub const VIDIOC_STREAMON: u64 = ioc(IOC_W, 18, 4);
pub const VIDIOC_STREAMOFF: u64 = ioc(IOC_W, 19, 4);
pub const VIDIOC_S_CTRL: u64 = ioc(IOC_RW, 28, std::mem::size_of::<Control>());

const BUF_TYPE_VIDEO_CAPTURE: u32 = 1;
const MEMORY_MMAP: u32 = 1;
const CAP_VIDEO_CAPTURE: u32 = 0x0000_0001;
const CAP_STREAMING: u32 = 0x0400_0000;
const CAP_DEVICE_CAPS: u32 = 0x8000_0000;
const FIELD_NONE: u32 = 1;

pub const fn fourcc(c: &[u8; 4]) -> u32 {
    c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16 | (c[3] as u32) << 24
}
pub const FOURCC_MJPG: u32 = fourcc(b"MJPG");
pub const FOURCC_YUYV: u32 = fourcc(b"YUYV");

pub const CID_EXPOSURE_AUTO: u32 = 0x009a_0901;
pub const CID_FOCUS_AUTO: u32 = 0x009a_090c;
pub const CID_AUTO_WHITE_BALANCE: u32 = 0x0098_090c;
pub const EXPOSURE_MANUAL: i32 = 1;
pub const EXPOSURE_AUTO: i32 = 0;

pub fn v4l2_control(control: CameraControl, value: i32) -> (u32, i32) {
    let on = value != 0;
    match control {
        CameraControl::ExposureAuto => (CID_EXPOSURE_AUTO, if on { EXPOSURE_AUTO } else { EXPOSURE_MANUAL }),
        CameraControl::AutoWhiteBalance => (CID_AUTO_WHITE_BALANCE, on as i32),
        CameraControl::AutoFocus => (CID_FOCUS_AUTO, on as i32),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Capability {
    pub driver: [u8; 16],
    pub card: [u8; 32],
    pub bus_info: [u8; 32],
    pub version: u32,
    pub capabilities: u32,
    pub device_caps: u32,
    pub reserved: [u32; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PixFormat {
    pub width: u32,
    pub height: u32,
    pub pixelformat: u32,
    pub field: u32,
    pub bytesperline: u32,
    pub sizeimage: u32,
    pub colorspace: u32,
    pub priv_: u32,
    pub flags: u32,
    pub ycbcr_enc: u32,
    pub quantization: u32,
    pub xfer_func: u32,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Format {
    pub type_: u32,
    pub _pad: u32,
    pub pix: PixFormat,
    pub _rest: [u8; 152],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RequestBuffers {
    pub count: u32,
    pub type_: u32,
    pub memory: u32,
    pub capabilities: u32,
    pub flags: u8,
    pub reserved: [u8; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Timecode {
    pub type_: u32,
    pub flags: u32,
    pub frames: u8,
    pub seconds: u8,
    pub minutes: u8,
    pub hours: u8,
    pub userbits: [u8; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Buffer {
    pub index: u32,
    pub type_: u32,
    pub bytesused: u32,
    pub flags: u32,
    pub field: u32,
    pub _pad: u32,
    pub timestamp: [i64; 2],
    pub timecode: Timecode,
    pub sequence: u32,
    pub memory: u32,
    pub m: u64,
    pub length: u32,
    pub reserved2: u32,
    pub request_fd: i32,
    pub _pad2: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Control {
    pub id: u32,
    pub value: i32,
}

fn zeroed<T: Copy>() -> T {
    unsafe { std::mem::zeroed() }
}

fn last_os_error() -> std::io::Error {
    std::io::Error::last_os_error()
}

pub fn list_devices() -> Vec<PathBuf> {
    let mut v: Vec<(u32, PathBuf)> = std::fs::read_dir("/dev")
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let n = e.file_name().to_string_lossy().strip_prefix("video")?.parse::<u32>().ok()?;
                    Some((n, e.path()))
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v.into_iter().map(|(_, p)| p).collect()
}

struct Mapped {
    ptr: *mut libc::c_void,
    len: usize,
}

pub struct V4l2Camera {
    fd: libc::c_int,
    path: PathBuf,
    width: usize,
    height: usize,
    format: PixelFormat,
    buffers: Vec<Mapped>,
    timeout_ms: i32,
    seq: u64,
}

unsafe impl Send for V4l2Camera {}

#[derive(Clone, Debug)]
pub struct Request {
    pub width: u32,
    pub height: u32,
    pub formats: Vec<PixelFormat>,
    pub buffers: u32,
    pub timeout_ms: i32,
    pub head_tracker_home: Option<PathBuf>,
}

impl Default for Request {
    fn default() -> Self {
        Request {
            width: 1920,
            height: 1080,
            formats: vec![PixelFormat::Mjpeg, PixelFormat::Yuyv],
            buffers: 4,
            timeout_ms: 2000,
            head_tracker_home: ownership::default_head_tracker_home(),
        }
    }
}

impl V4l2Camera {
    pub fn open(path: &Path, req: &Request) -> Result<V4l2Camera, CameraError> {
        match ownership::check(path, Path::new("/proc"), req.head_tracker_home.as_deref()) {
            Ownership::Free => {}
            Ownership::HeadTracker => return Err(CameraError::UsedByHeadTracker),
            Ownership::OtherProgram { name, .. } => return Err(CameraError::Busy(name)),
        }
        let c = CString::new(path.as_os_str().as_encoded_bytes()).map_err(|e| CameraError::System(e.to_string()))?;
        let fd = unsafe { libc::open(c.as_ptr(), libc::O_RDWR | libc::O_NONBLOCK | libc::O_CLOEXEC) };
        if fd < 0 {
            let e = last_os_error();
            let shown = path.display().to_string();
            return Err(match e.raw_os_error() {
                Some(libc::ENOENT) | Some(libc::ENODEV) => CameraError::NotFound(shown),
                Some(libc::EACCES) | Some(libc::EPERM) => CameraError::NoPermission(shown),
                Some(libc::EBUSY) => CameraError::Busy(shown),
                _ => CameraError::System(e.to_string()),
            });
        }
        let mut cam = V4l2Camera {
            fd,
            path: path.to_path_buf(),
            width: 0,
            height: 0,
            format: PixelFormat::Mjpeg,
            buffers: Vec::new(),
            timeout_ms: req.timeout_ms,
            seq: 0,
        };
        cam.setup(req)?;
        Ok(cam)
    }

    fn ioctl<T>(&self, request: u64, arg: &mut T) -> Result<(), std::io::Error> {
        loop {
            let r = unsafe { libc::ioctl(self.fd, request as _, arg as *mut T) };
            if r >= 0 {
                return Ok(());
            }
            let e = last_os_error();
            if e.raw_os_error() != Some(libc::EINTR) {
                return Err(e);
            }
        }
    }

    fn setup(&mut self, req: &Request) -> Result<(), CameraError> {
        let mut cap: Capability = zeroed();
        self.ioctl(VIDIOC_QUERYCAP, &mut cap).map_err(|e| CameraError::NotFound(format!("{}: {e}", self.path.display())))?;
        let caps = if cap.capabilities & CAP_DEVICE_CAPS != 0 { cap.device_caps } else { cap.capabilities };
        if caps & CAP_VIDEO_CAPTURE == 0 || caps & CAP_STREAMING == 0 {
            return Err(CameraError::NotFound(format!("{} (not a capture camera)", self.path.display())));
        }
        let mut chosen = None;
        'outer: for &(w, h) in &[(req.width, req.height), (1280, 720)] {
            for &f in &req.formats {
                let code = match f {
                    PixelFormat::Mjpeg => FOURCC_MJPG,
                    PixelFormat::Yuyv => FOURCC_YUYV,
                    PixelFormat::Rgb => continue,
                };
                let mut fmt: Format = zeroed();
                fmt.type_ = BUF_TYPE_VIDEO_CAPTURE;
                fmt.pix.width = w;
                fmt.pix.height = h;
                fmt.pix.pixelformat = code;
                fmt.pix.field = FIELD_NONE;
                if self.ioctl(VIDIOC_S_FMT, &mut fmt).is_ok() && fmt.pix.pixelformat == code {
                    chosen = Some((fmt.pix.width as usize, fmt.pix.height as usize, f));
                    break 'outer;
                }
            }
        }
        let (w, h, f) = chosen.ok_or(CameraError::NoUsableFormat)?;
        (self.width, self.height, self.format) = (w, h, f);

        let mut rb = RequestBuffers { count: req.buffers.max(2), type_: BUF_TYPE_VIDEO_CAPTURE, memory: MEMORY_MMAP, ..zeroed() };
        self.ioctl(VIDIOC_REQBUFS, &mut rb).map_err(|e| CameraError::System(format!("buffers: {e}")))?;
        for i in 0..rb.count {
            let mut b: Buffer = zeroed();
            b.index = i;
            b.type_ = BUF_TYPE_VIDEO_CAPTURE;
            b.memory = MEMORY_MMAP;
            self.ioctl(VIDIOC_QUERYBUF, &mut b).map_err(|e| CameraError::System(format!("buffer {i}: {e}")))?;
            let ptr = unsafe {
                libc::mmap(
                    std::ptr::null_mut(),
                    b.length as usize,
                    libc::PROT_READ | libc::PROT_WRITE,
                    libc::MAP_SHARED,
                    self.fd,
                    (b.m & 0xffff_ffff) as libc::off_t,
                )
            };
            if ptr == libc::MAP_FAILED {
                return Err(CameraError::System(format!("map buffer {i}: {}", last_os_error())));
            }
            self.buffers.push(Mapped { ptr, len: b.length as usize });
            self.ioctl(VIDIOC_QBUF, &mut b).map_err(|e| CameraError::System(format!("queue {i}: {e}")))?;
        }
        let mut t: i32 = BUF_TYPE_VIDEO_CAPTURE as i32;
        self.ioctl(VIDIOC_STREAMON, &mut t).map_err(|e| CameraError::System(format!("start: {e}")))?;
        Ok(())
    }

    pub fn set_control_id(&self, id: u32, value: i32) -> Result<(), ControlError> {
        let mut c = Control { id, value };
        self.ioctl(VIDIOC_S_CTRL, &mut c).map_err(|e| match e.raw_os_error() {
            Some(libc::EINVAL) | Some(libc::ENOTTY) => ControlError::NotOffered,
            _ => ControlError::Refused(e.to_string()),
        })
    }
}

impl Camera for V4l2Camera {
    fn info(&self) -> CameraInfo {
        CameraInfo { source: self.path.display().to_string(), width: self.width, height: self.height, format: self.format }
    }

    fn set_control(&mut self, control: CameraControl, value: i32) -> Result<(), ControlError> {
        let (id, v) = v4l2_control(control, value);
        self.set_control_id(id, v)
    }

    fn grab(&mut self) -> Result<Frame, CameraError> {
        let mut pfd = libc::pollfd { fd: self.fd, events: libc::POLLIN, revents: 0 };
        let r = unsafe { libc::poll(&mut pfd, 1, self.timeout_ms) };
        if r == 0 {
            return Err(CameraError::Timeout);
        }
        if r < 0 {
            return Err(CameraError::System(last_os_error().to_string()));
        }
        let mut b: Buffer = zeroed();
        b.type_ = BUF_TYPE_VIDEO_CAPTURE;
        b.memory = MEMORY_MMAP;
        self.ioctl(VIDIOC_DQBUF, &mut b).map_err(|e| CameraError::System(format!("take frame: {e}")))?;
        let m = self.buffers.get(b.index as usize).ok_or_else(|| CameraError::System("unknown buffer".into()))?;
        let used = (b.bytesused as usize).min(m.len);
        let data = unsafe { std::slice::from_raw_parts(m.ptr as *const u8, used) }.to_vec();
        self.ioctl(VIDIOC_QBUF, &mut b).map_err(|e| CameraError::System(format!("give frame back: {e}")))?;
        let seq = self.seq;
        self.seq += 1;
        Ok(Frame { width: self.width, height: self.height, format: self.format, data, sequence: seq })
    }
}

impl Drop for V4l2Camera {
    fn drop(&mut self) {
        let mut t: i32 = BUF_TYPE_VIDEO_CAPTURE as i32;
        let _ = self.ioctl(VIDIOC_STREAMOFF, &mut t);
        for m in self.buffers.drain(..) {
            unsafe { libc::munmap(m.ptr, m.len) };
        }
        unsafe { libc::close(self.fd) };
    }
}

#[cfg(all(test, target_os = "linux", target_pointer_width = "64"))]
mod tests {
    use super::*;

    #[test]
    fn layouts_and_request_numbers_match_the_kernel() {
        assert_eq!(std::mem::size_of::<Capability>(), 104);
        assert_eq!(std::mem::size_of::<Format>(), 208);
        assert_eq!(std::mem::size_of::<RequestBuffers>(), 20);
        assert_eq!(std::mem::size_of::<Buffer>(), 88);
        assert_eq!(std::mem::offset_of!(Buffer, m), 64);
        assert_eq!(std::mem::offset_of!(Buffer, sequence), 56);
        assert_eq!(VIDIOC_QUERYCAP, 0x8068_5600);
        assert_eq!(VIDIOC_S_FMT, 0xc0d0_5605);
        assert_eq!(VIDIOC_REQBUFS, 0xc014_5608);
        assert_eq!(VIDIOC_QUERYBUF, 0xc058_5609);
        assert_eq!(VIDIOC_QBUF, 0xc058_560f);
        assert_eq!(VIDIOC_DQBUF, 0xc058_5611);
        assert_eq!(VIDIOC_STREAMON, 0x4004_5612);
        assert_eq!(VIDIOC_S_CTRL, 0xc008_561c);
        assert_eq!(FOURCC_MJPG, 0x4750_4a4d);
    }

    #[test]
    fn controls_map_to_the_kernel_ids_and_values() {
        use crate::camera::Control as C;
        assert_eq!(v4l2_control(C::ExposureAuto, 0), (CID_EXPOSURE_AUTO, EXPOSURE_MANUAL));
        assert_eq!(v4l2_control(C::ExposureAuto, 1), (CID_EXPOSURE_AUTO, EXPOSURE_AUTO));
        assert_eq!(v4l2_control(C::AutoWhiteBalance, 0), (CID_AUTO_WHITE_BALANCE, 0));
        assert_eq!(v4l2_control(C::AutoFocus, 1), (CID_FOCUS_AUTO, 1));
    }
}
