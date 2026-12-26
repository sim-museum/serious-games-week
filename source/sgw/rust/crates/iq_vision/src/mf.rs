// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::camera::{Camera, CameraError, CameraInfo, Control as CameraControl, ControlError, Frame, PixelFormat};
use crate::capture::{choose_mode, nv12_to_rgb, unpad_rows, DeviceReport, Mode, Subtype};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;
use std::ffi::c_void;
use std::sync::OnceLock;
use windows::core::{w, Interface, GUID, HRESULT, PCSTR, PWSTR};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows::Win32::Media::DirectShow::{
    CameraControl_Exposure, CameraControl_Flags_Auto, CameraControl_Flags_Manual, CameraControl_Focus, CameraControl_Zoom,
    IAMCameraControl, IAMVideoProcAmp, VideoProcAmp_Flags_Auto, VideoProcAmp_Flags_Manual, VideoProcAmp_WhiteBalance,
};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_MULTITHREADED};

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
            head_tracker_home: None,
        }
    }
}

type StartupFn = unsafe extern "system" fn(u32, u32) -> HRESULT;
type ShutdownFn = unsafe extern "system" fn() -> HRESULT;
type CreateAttributesFn = unsafe extern "system" fn(*mut *mut c_void, u32) -> HRESULT;
type EnumDeviceSourcesFn = unsafe extern "system" fn(*mut c_void, *mut *mut *mut c_void, *mut u32) -> HRESULT;
type CreateReaderFn = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut *mut c_void) -> HRESULT;

struct Api {
    startup: StartupFn,
    shutdown: ShutdownFn,
    create_attributes: CreateAttributesFn,
    enum_device_sources: EnumDeviceSourcesFn,
    create_reader: CreateReaderFn,
}

fn api() -> Result<&'static Api, String> {
    static API: OnceLock<Result<Api, String>> = OnceLock::new();
    API.get_or_init(|| {
        unsafe {
            let lib = |name: windows::core::PCWSTR, shown: &str| {
                LoadLibraryExW(name, None, LOAD_LIBRARY_SEARCH_SYSTEM32)
                    .map_err(|_| format!("this system has no media features ({shown} is missing), so no camera can be used"))
            };
            let plat = lib(w!("mfplat.dll"), "mfplat.dll")?;
            let mf = lib(w!("mf.dll"), "mf.dll")?;
            let rw = lib(w!("mfreadwrite.dll"), "mfreadwrite.dll")?;
            let get = |m, n: &[u8]| GetProcAddress(m, PCSTR(n.as_ptr())).ok_or_else(|| "the system's media library is too old".to_string());
            Ok(Api {
                startup: std::mem::transmute::<_, StartupFn>(get(plat, b"MFStartup\0")?),
                shutdown: std::mem::transmute::<_, ShutdownFn>(get(plat, b"MFShutdown\0")?),
                create_attributes: std::mem::transmute::<_, CreateAttributesFn>(get(plat, b"MFCreateAttributes\0")?),
                enum_device_sources: std::mem::transmute::<_, EnumDeviceSourcesFn>(get(mf, b"MFEnumDeviceSources\0")?),
                create_reader: std::mem::transmute::<_, CreateReaderFn>(get(rw, b"MFCreateSourceReaderFromMediaSource\0")?),
            })
        }
    })
    .as_ref()
    .map_err(|e| e.clone())
}

fn new_attributes() -> windows::core::Result<IMFAttributes> {
    let a = api().map_err(|_| windows::core::Error::from(HRESULT(-1)))?;
    let mut p: *mut c_void = std::ptr::null_mut();
    unsafe {
        (a.create_attributes)(&mut p, 1).ok()?;
        Ok(IMFAttributes::from_raw(p))
    }
}

struct MfThread {
    com: bool,
}

impl MfThread {
    fn start() -> Result<MfThread, String> {
        let a = api()?;
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let com = hr.is_ok();
        if let Err(e) = unsafe { (a.startup)(MF_VERSION, MFSTARTUP_FULL) }.ok() {
            if com {
                unsafe { CoUninitialize() };
            }
            return Err(format!("the system's media services did not start ({e})"));
        }
        Ok(MfThread { com })
    }
}

impl Drop for MfThread {
    fn drop(&mut self) {
        unsafe {
            if let Ok(a) = api() {
                let _ = (a.shutdown)();
            }
            if self.com {
                CoUninitialize();
            }
        }
    }
}

fn enum_devices() -> windows::core::Result<Vec<(IMFActivate, String, String)>> {
    let api = api().map_err(|_| windows::core::Error::from(HRESULT(-1)))?;
    unsafe {
        let attrs = new_attributes()?;
        attrs.SetGUID(&MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_GUID)?;
        let mut arr: *mut *mut c_void = std::ptr::null_mut();
        let mut n: u32 = 0;
        (api.enum_device_sources)(attrs.as_raw(), &mut arr, &mut n).ok()?;
        let mut out = Vec::new();
        if !arr.is_null() {
            for i in 0..n as usize {
                let p = *arr.add(i);
                if !p.is_null() {
                    let a = IMFActivate::from_raw(p);
                    let link = string_attr(&a, &MF_DEVSOURCE_ATTRIBUTE_SOURCE_TYPE_VIDCAP_SYMBOLIC_LINK).unwrap_or_default();
                    let name = string_attr(&a, &MF_DEVSOURCE_ATTRIBUTE_FRIENDLY_NAME).unwrap_or_default();
                    out.push((a, link, name));
                }
            }
            CoTaskMemFree(Some(arr as *const c_void));
        }
        Ok(out)
    }
}

fn string_attr(a: &IMFActivate, key: &GUID) -> Option<String> {
    let mut p = PWSTR::null();
    let mut len = 0u32;
    unsafe {
        a.GetAllocatedString(key, &mut p, &mut len).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const c_void));
        s
    }
}

pub fn list_devices() -> Vec<PathBuf> {
    let Ok(_mf) = MfThread::start() else { return Vec::new() };
    enum_devices().map(|v| v.into_iter().map(|(_, link, _)| PathBuf::from(link)).collect()).unwrap_or_default()
}

fn fourcc_of(sub: &GUID) -> [u8; 4] {
    sub.data1.to_le_bytes()
}

fn pair(v: u64) -> (u32, u32) {
    ((v >> 32) as u32, v as u32)
}

fn native_modes(reader: &IMFSourceReader) -> Vec<(Mode, IMFMediaType)> {
    let stream = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
    let mut out = Vec::new();
    for i in 0..512u32 {
        let Ok(mt) = (unsafe { reader.GetNativeMediaType(stream, i) }) else { break };
        let (sub, size, rate) = unsafe {
            (mt.GetGUID(&MF_MT_SUBTYPE), mt.GetUINT64(&MF_MT_FRAME_SIZE), mt.GetUINT64(&MF_MT_FRAME_RATE))
        };
        let (Ok(sub), Ok(size)) = (sub, size) else { continue };
        let (w, h) = pair(size);
        let fps = rate.ok().map(pair).map(|(n, d)| if d == 0 { 0.0 } else { n as f32 / d as f32 }).unwrap_or(0.0);
        out.push((Mode { subtype: Subtype::from_fourcc(fourcc_of(&sub)), width: w, height: h, fps }, mt));
    }
    out
}

fn create_reader(source: &IMFMediaSource) -> windows::core::Result<IMFSourceReader> {
    let api = api().map_err(|_| windows::core::Error::from(HRESULT(-1)))?;
    unsafe {
        let attrs = new_attributes()?;
        attrs.SetUINT32(&MF_READWRITE_DISABLE_CONVERTERS, 1)?;
        let mut p: *mut c_void = std::ptr::null_mut();
        (api.create_reader)(source.as_raw(), attrs.as_raw(), &mut p).ok()?;
        Ok(IMFSourceReader::from_raw(p))
    }
}

const E_ACCESSDENIED: i32 = 0x8007_0005_u32 as i32;
const MF_E_HW_MFT_FAILED_START_STREAMING: i32 = 0xC00D_3704_u32 as i32;
const MF_E_VIDEO_RECORDING_DEVICE_LOCKED: i32 = 0xC00D_3E85_u32 as i32;
const HR_SHARING_VIOLATION: i32 = 0x8007_0020_u32 as i32;
const HR_DEVICE_IN_USE: i32 = 0x8007_00AA_u32 as i32;

fn camera_error(e: &windows::core::Error, what: &str) -> CameraError {
    match e.code().0 {
        E_ACCESSDENIED => CameraError::NoPermission(what.into()),
        MF_E_HW_MFT_FAILED_START_STREAMING | MF_E_VIDEO_RECORDING_DEVICE_LOCKED | HR_SHARING_VIOLATION | HR_DEVICE_IN_USE => {
            CameraError::Busy("another program".into())
        }
        _ => CameraError::System(format!("{what}: {e}")),
    }
}

struct Device {
    _mf: MfThread,
    source: IMFMediaSource,
    reader: IMFSourceReader,
    subtype: Subtype,
    width: usize,
    height: usize,
}

impl Device {
    fn open(link: &str, req: &Request) -> Result<(Device, PixelFormat), CameraError> {
        let mf = MfThread::start().map_err(CameraError::System)?;
        let list = enum_devices().map_err(|e| camera_error(&e, "list the cameras"))?;
        let Some((act, _, _)) = list.into_iter().find(|(_, l, _)| l.eq_ignore_ascii_case(link)) else {
            return Err(CameraError::NotFound("this camera (it was unplugged?)".into()));
        };
        let source: IMFMediaSource = unsafe { act.ActivateObject() }.map_err(|e| camera_error(&e, "open the camera"))?;
        let reader = create_reader(&source).map_err(|e| camera_error(&e, "start the camera"))?;
        let modes = native_modes(&reader);
        let plain: Vec<Mode> = modes.iter().map(|(m, _)| *m).collect();
        let Some(i) = choose_mode(&plain, req) else {
            let _ = unsafe { source.Shutdown() };
            return Err(CameraError::NoUsableFormat);
        };
        let (mode, mt) = &modes[i];
        let stream = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
        unsafe {
            let _ = reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false);
            reader.SetStreamSelection(stream, true).map_err(|e| camera_error(&e, "choose the picture"))?;
            reader.SetCurrentMediaType(stream, None, mt).map_err(|e| camera_error(&e, "set the picture mode"))?;
        }
        let pf = mode.subtype.readable().ok_or(CameraError::NoUsableFormat)?;
        Ok((
            Device { _mf: mf, source, reader, subtype: mode.subtype, width: mode.width as usize, height: mode.height as usize },
            pf,
        ))
    }

    fn grab(&mut self, timeout: Duration) -> Result<(PixelFormat, Vec<u8>), CameraError> {
        let stream = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
        let t0 = std::time::Instant::now();
        loop {
            let mut flags = 0u32;
            let mut ts = 0i64;
            let mut sample: Option<IMFSample> = None;
            unsafe { self.reader.ReadSample(stream, 0, None, Some(&mut flags), Some(&mut ts), Some(&mut sample)) }
                .map_err(|e| camera_error(&e, "take a picture"))?;
            if flags & (MF_SOURCE_READERF_ERROR.0 as u32) != 0 {
                return Err(CameraError::System("the camera stopped".into()));
            }
            if flags & (MF_SOURCE_READERF_ENDOFSTREAM.0 as u32) != 0 {
                return Err(CameraError::System("the camera stopped sending pictures".into()));
            }
            if let Some(s) = sample {
                let data = sample_bytes(&s).map_err(|e| camera_error(&e, "read a picture"))?;
                return self.convert(data);
            }
            if t0.elapsed() > timeout {
                return Err(CameraError::Timeout);
            }
        }
    }

    fn convert(&self, data: Vec<u8>) -> Result<(PixelFormat, Vec<u8>), CameraError> {
        let (w, h) = (self.width, self.height);
        match self.subtype {
            Subtype::Mjpeg => Ok((PixelFormat::Mjpeg, data)),
            Subtype::Yuy2 => Ok((PixelFormat::Yuyv, unpad_rows(&data, w * 2, h))),
            Subtype::Nv12 => {
                let stride = if h > 0 { (data.len() * 2 / (h * 3)).max(w) } else { w };
                Ok((PixelFormat::Rgb, nv12_to_rgb(&data, w, h, stride)?.data))
            }
            Subtype::Other(_) => Err(CameraError::NoUsableFormat),
        }
    }

    fn set_control(&self, control: CameraControl, value: i32) -> Result<(), ControlError> {
        let refused = |e: windows::core::Error| ControlError::Refused(e.to_string());
        match control {
            CameraControl::ExposureAuto | CameraControl::AutoFocus => {
                let cc: IAMCameraControl = self.source.cast().map_err(|_| ControlError::NotOffered)?;
                let prop = if control == CameraControl::AutoFocus { CameraControl_Focus } else { CameraControl_Exposure };
                let (mut v, mut f, mut caps) = (0i32, 0i32, 0i32);
                let (mut lo, mut hi, mut step, mut def) = (0i32, 0i32, 0i32, 0i32);
                unsafe {
                    cc.GetRange(prop.0, &mut lo, &mut hi, &mut step, &mut def, &mut caps).map_err(|_| ControlError::NotOffered)?;
                    let auto = CameraControl_Flags_Auto.0;
                    if value != 0 {
                        if caps & auto == 0 {
                            return Err(ControlError::NotOffered);
                        }
                        cc.Set(prop.0, def, auto).map_err(refused)
                    } else {
                        if cc.Get(prop.0, &mut v, &mut f).is_err() {
                            v = def;
                        }
                        cc.Set(prop.0, v, CameraControl_Flags_Manual.0).map_err(refused)
                    }
                }
            }
            CameraControl::AutoWhiteBalance => {
                let pa: IAMVideoProcAmp = self.source.cast().map_err(|_| ControlError::NotOffered)?;
                let prop = VideoProcAmp_WhiteBalance.0;
                let (mut v, mut f, mut caps) = (0i32, 0i32, 0i32);
                let (mut lo, mut hi, mut step, mut def) = (0i32, 0i32, 0i32, 0i32);
                unsafe {
                    pa.GetRange(prop, &mut lo, &mut hi, &mut step, &mut def, &mut caps).map_err(|_| ControlError::NotOffered)?;
                    if value != 0 {
                        if caps & VideoProcAmp_Flags_Auto.0 == 0 {
                            return Err(ControlError::NotOffered);
                        }
                        pa.Set(prop, def, VideoProcAmp_Flags_Auto.0).map_err(refused)
                    } else {
                        if pa.Get(prop, &mut v, &mut f).is_err() {
                            v = def;
                        }
                        pa.Set(prop, v, VideoProcAmp_Flags_Manual.0).map_err(refused)
                    }
                }
            }
        }
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        let _ = unsafe { self.source.Shutdown() };
    }
}

fn sample_bytes(s: &IMFSample) -> windows::core::Result<Vec<u8>> {
    unsafe {
        let buf = s.ConvertToContiguousBuffer()?;
        let mut p: *mut u8 = std::ptr::null_mut();
        let mut len = 0u32;
        buf.Lock(&mut p, None, Some(&mut len))?;
        let v = if p.is_null() { Vec::new() } else { std::slice::from_raw_parts(p, len as usize).to_vec() };
        let _ = buf.Unlock();
        Ok(v)
    }
}

enum Cmd {
    Grab(Sender<Result<(PixelFormat, Vec<u8>), CameraError>>),
    Control(CameraControl, i32, Sender<Result<(), ControlError>>),
    Stop,
}

pub struct V4l2Camera {
    tx: Sender<Cmd>,
    done: Receiver<()>,
    source: String,
    width: usize,
    height: usize,
    format: PixelFormat,
    timeout: Duration,
    seq: u64,
}

impl V4l2Camera {
    pub fn open(path: &Path, req: &Request) -> Result<V4l2Camera, CameraError> {
        let link = path.to_string_lossy().to_string();
        let timeout = Duration::from_millis(req.timeout_ms.max(100) as u64);
        let (tx, rx) = channel::<Cmd>();
        let (ready_tx, ready_rx) = channel();
        let (done_tx, done_rx) = channel();
        let req2 = req.clone();
        let link2 = link.clone();
        std::thread::Builder::new()
            .name("table camera".into())
            .spawn(move || {
                let mut dev = match Device::open(&link2, &req2) {
                    Ok((d, pf)) => {
                        let _ = ready_tx.send(Ok((d.width, d.height, pf)));
                        d
                    }
                    Err(e) => {
                        let _ = ready_tx.send(Err(e));
                        let _ = done_tx.send(());
                        return;
                    }
                };
                while let Ok(cmd) = rx.recv() {
                    match cmd {
                        Cmd::Grab(back) => {
                            let _ = back.send(dev.grab(timeout));
                        }
                        Cmd::Control(c, v, back) => {
                            let _ = back.send(dev.set_control(c, v));
                        }
                        Cmd::Stop => break,
                    }
                }
                drop(dev);
                let _ = done_tx.send(());
            })
            .map_err(|e| CameraError::System(e.to_string()))?;
        let (width, height, format) = ready_rx
            .recv_timeout(Duration::from_secs(15))
            .map_err(|_| CameraError::System("the camera did not start in 15 s".into()))??;
        Ok(V4l2Camera { tx, done: done_rx, source: link, width, height, format, timeout, seq: 0 })
    }

    pub fn set_control_id(&self, _id: u32, _value: i32) -> Result<(), ControlError> {
        Err(ControlError::NotOffered)
    }
}

impl Camera for V4l2Camera {
    fn info(&self) -> CameraInfo {
        CameraInfo { source: self.source.clone(), width: self.width, height: self.height, format: self.format }
    }

    fn set_control(&mut self, control: CameraControl, value: i32) -> Result<(), ControlError> {
        let (back, wait) = channel();
        self.tx.send(Cmd::Control(control, value, back)).map_err(|_| ControlError::Refused("the camera stopped".into()))?;
        wait.recv_timeout(Duration::from_secs(5)).map_err(|_| ControlError::Refused("no answer from the camera".into()))?
    }

    fn grab(&mut self) -> Result<Frame, CameraError> {
        let (back, wait) = channel();
        self.tx.send(Cmd::Grab(back)).map_err(|_| CameraError::System("the camera stopped".into()))?;
        let (format, data) = wait.recv_timeout(self.timeout + Duration::from_millis(500)).map_err(|_| CameraError::Timeout)??;
        let seq = self.seq;
        self.seq += 1;
        Ok(Frame { width: self.width, height: self.height, format, data, sequence: seq })
    }
}

impl Drop for V4l2Camera {
    fn drop(&mut self) {
        let _ = self.tx.send(Cmd::Stop);
        let _ = self.done.recv_timeout(Duration::from_secs(3));
    }
}

pub fn describe_devices() -> Vec<DeviceReport> {
    let _mf = match MfThread::start() {
        Ok(m) => m,
        Err(e) => return vec![DeviceReport { note: e, ..Default::default() }],
    };
    let list = match enum_devices() {
        Ok(l) => l,
        Err(e) => return vec![DeviceReport { note: format!("the camera list failed: {e}"), ..Default::default() }],
    };
    list.into_iter()
        .map(|(act, link, name)| {
            let mut r = DeviceReport { id: link, name, ..Default::default() };
            match unsafe { act.ActivateObject::<IMFMediaSource>() } {
                Err(e) => r.note = camera_error(&e, "open the camera").to_string(),
                Ok(source) => {
                    match create_reader(&source) {
                        Ok(reader) => r.modes = native_modes(&reader).into_iter().map(|(m, _)| m).collect(),
                        Err(e) => r.note = camera_error(&e, "start the camera").to_string(),
                    }
                    r.controls = control_lines(&source);
                    let _ = unsafe { source.Shutdown() };
                }
            }
            let _ = unsafe { act.ShutdownObject() };
            r
        })
        .collect()
}

fn control_lines(source: &IMFMediaSource) -> Vec<String> {
    let mut out = Vec::new();
    let line = |name: &str, r: windows::core::Result<()>, lo: i32, hi: i32, def: i32, caps: i32, auto: i32| -> String {
        match r {
            Err(_) => format!("{name}: not offered"),
            Ok(()) => {
                let a = if caps & auto != 0 { ", automatic offered" } else { ", manual only" };
                format!("{name}: range {lo}..{hi}, default {def}{a}")
            }
        }
    };
    match source.cast::<IAMCameraControl>() {
        Ok(cc) => {
            for (name, p) in [("exposure", CameraControl_Exposure), ("focus", CameraControl_Focus), ("zoom", CameraControl_Zoom)] {
                let (mut lo, mut hi, mut st, mut def, mut caps) = (0, 0, 0, 0, 0);
                let r = unsafe { cc.GetRange(p.0, &mut lo, &mut hi, &mut st, &mut def, &mut caps) };
                out.push(line(name, r, lo, hi, def, caps, CameraControl_Flags_Auto.0));
            }
        }
        Err(_) => out.push("camera controls (exposure, focus, zoom): not offered".into()),
    }
    match source.cast::<IAMVideoProcAmp>() {
        Ok(pa) => {
            let (mut lo, mut hi, mut st, mut def, mut caps) = (0, 0, 0, 0, 0);
            let r = unsafe { pa.GetRange(VideoProcAmp_WhiteBalance.0, &mut lo, &mut hi, &mut st, &mut def, &mut caps) };
            out.push(line("white balance", r, lo, hi, def, caps, VideoProcAmp_Flags_Auto.0));
        }
        Err(_) => out.push("picture controls (white balance): not offered".into()),
    }
    out
}
