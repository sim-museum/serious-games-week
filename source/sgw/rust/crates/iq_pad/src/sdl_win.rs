// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use crate::sdl::HubStatus;
use std::sync::Arc;

pub const HINTS: &str = "SDL_JOYSTICK_RAWINPUT=0 SDL_JOYSTICK_WGI=0 SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS=1";

#[cfg(not(any(windows, target_os = "macos")))]
pub fn start() -> Result<Arc<crate::sdl::Hub>, HubStatus> {
    Err(HubStatus { backend: "SDL is used on Windows only".into(), ok: false, hints: String::new() })
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn ff_open(_hub: &Arc<crate::sdl::Hub>, _prefer: &str) -> Result<crate::haptic::FfWheel, String> {
    Err("SDL force feedback is used on Windows only".into())
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn ff_report(_hub: &crate::sdl::Hub) -> (String, Vec<crate::haptic::FfInfo>) {
    ("SDL force feedback is used on Windows only".into(), vec![])
}

#[cfg(any(windows, target_os = "macos"))]
pub use win::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Virtual {
    Pad,
    Stick,
    Wheel,
    Hid,
}

impl Virtual {
    pub fn parse(s: &str) -> Option<Virtual> {
        Some(match s.trim() {
            "pad" => Virtual::Pad,
            "stick" => Virtual::Stick,
            "wheel" => Virtual::Wheel,
            "hid" => Virtual::Hid,
            _ => return None,
        })
    }
    pub fn spec(self) -> (&'static str, u16, u16, u16, u16, u16, u16) {
        match self {
            Virtual::Pad => ("Virtual Xbox 360 Controller", 1, 6, 15, 0, 0x045e, 0x028e),
            Virtual::Stick => ("Virtual Extreme 3D", 4, 4, 12, 1, 0x046d, 0xc215),
            Virtual::Wheel => ("Virtual TX Racing Wheel", 2, 4, 13, 1, 0x044f, 0xb669),
            Virtual::Hid => ("Virtual HID controller", 0, 5, 12, 1, 0x0079, 0x0006),
        }
    }
}

#[cfg(any(windows, target_os = "macos"))]
#[allow(unsafe_op_in_unsafe_fn)]
mod win {
    use super::*;
    use crate::sdl::{Hub, SdlDevice};
    use std::ffi::{c_char, c_int, c_void, CStr, CString};
    #[cfg(windows)]
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::time::Duration;

    #[cfg(windows)]
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
        fn GetCurrentProcessId() -> u32;
        fn GetConsoleWindow() -> *mut c_void;
    }
    #[cfg(windows)]
    #[repr(C)]
    struct Msg {
        hwnd: *mut c_void,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: [i32; 2],
        private: u32,
    }
    #[cfg(windows)]
    #[link(name = "user32")]
    unsafe extern "system" {
        fn PeekMessageW(msg: *mut Msg, hwnd: *mut c_void, min: u32, max: u32, remove: u32) -> c_int;
        fn GetForegroundWindow() -> *mut c_void;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, pid: *mut u32) -> u32;
        fn TranslateMessage(msg: *const Msg) -> c_int;
        fn DispatchMessageW(msg: *const Msg) -> isize;
    }

    #[cfg(target_os = "macos")]
    #[allow(non_snake_case)]
    unsafe fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void {
        libc::dlsym(module, name)
    }
    #[cfg(target_os = "macos")]
    unsafe fn open_lib(path: &Path) -> *mut c_void {
        let Ok(c) = CString::new(path.as_os_str().as_encoded_bytes()) else { return std::ptr::null_mut() };
        libc::dlopen(c.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL)
    }
    #[cfg(windows)]
    unsafe fn open_lib(path: &Path) -> *mut c_void {
        LoadLibraryW(wide(path).as_ptr())
    }

    type J = *mut c_void;
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Guid {
        data: [u8; 16],
    }
    #[repr(C)]
    struct Version {
        major: u8,
        minor: u8,
        patch: u8,
    }
    #[repr(C)]
    struct VirtualDesc {
        version: u16,
        type_: u16,
        naxes: u16,
        nbuttons: u16,
        nhats: u16,
        vendor_id: u16,
        product_id: u16,
        padding: u16,
        button_mask: u32,
        axis_mask: u32,
        name: *const c_char,
        userdata: *mut c_void,
        callbacks: [*mut c_void; 6],
    }

    #[allow(non_snake_case)]
    pub struct Api {
        SetHint: unsafe extern "C" fn(*const c_char, *const c_char) -> c_int,
        SetMainReady: unsafe extern "C" fn(),
        Init: unsafe extern "C" fn(u32) -> c_int,
        GetError: unsafe extern "C" fn() -> *const c_char,
        GetVersion: unsafe extern "C" fn(*mut Version),
        JoystickUpdate: unsafe extern "C" fn(),
        JoystickEventState: unsafe extern "C" fn(c_int) -> c_int,
        GameControllerEventState: unsafe extern "C" fn(c_int) -> c_int,
        NumJoysticks: unsafe extern "C" fn() -> c_int,
        JoystickGetDeviceInstanceID: unsafe extern "C" fn(c_int) -> i32,
        JoystickOpen: unsafe extern "C" fn(c_int) -> J,
        JoystickClose: unsafe extern "C" fn(J),
        JoystickGetAttached: unsafe extern "C" fn(J) -> c_int,
        JoystickName: unsafe extern "C" fn(J) -> *const c_char,
        JoystickPath: unsafe extern "C" fn(J) -> *const c_char,
        JoystickGetVendor: unsafe extern "C" fn(J) -> u16,
        JoystickGetProduct: unsafe extern "C" fn(J) -> u16,
        JoystickGetGUID: unsafe extern "C" fn(J) -> Guid,
        JoystickGetGUIDString: unsafe extern "C" fn(Guid, *mut c_char, c_int),
        JoystickGetType: unsafe extern "C" fn(J) -> c_int,
        JoystickNumAxes: unsafe extern "C" fn(J) -> c_int,
        JoystickNumButtons: unsafe extern "C" fn(J) -> c_int,
        JoystickNumHats: unsafe extern "C" fn(J) -> c_int,
        JoystickGetAxis: unsafe extern "C" fn(J, c_int) -> i16,
        JoystickGetButton: unsafe extern "C" fn(J, c_int) -> u8,
        JoystickGetHat: unsafe extern "C" fn(J, c_int) -> u8,
        JoystickIsVirtual: unsafe extern "C" fn(c_int) -> c_int,
        IsGameController: unsafe extern "C" fn(c_int) -> c_int,
        GameControllerOpen: unsafe extern "C" fn(c_int) -> J,
        GameControllerClose: unsafe extern "C" fn(J),
        GameControllerGetJoystick: unsafe extern "C" fn(J) -> J,
        GameControllerName: unsafe extern "C" fn(J) -> *const c_char,
        GameControllerMapping: unsafe extern "C" fn(J) -> *mut c_char,
        GameControllerGetButton: unsafe extern "C" fn(J, c_int) -> u8,
        GameControllerGetAxis: unsafe extern "C" fn(J, c_int) -> i16,
        free: unsafe extern "C" fn(*mut c_void),
        JoystickAttachVirtualEx: unsafe extern "C" fn(*const VirtualDesc) -> c_int,
        JoystickDetachVirtual: unsafe extern "C" fn(c_int) -> c_int,
        JoystickSetVirtualAxis: unsafe extern "C" fn(J, c_int, i16) -> c_int,
        JoystickSetVirtualButton: unsafe extern "C" fn(J, c_int, u8) -> c_int,
        JoystickSetVirtualHat: unsafe extern "C" fn(J, c_int, u8) -> c_int,
        hap: Option<Hap>,
    }

    type H = *mut c_void;
    #[allow(non_snake_case)]
    #[derive(Clone, Copy)]
    pub struct Hap {
        InitSubSystem: unsafe extern "C" fn(u32) -> c_int,
        NumHaptics: unsafe extern "C" fn() -> c_int,
        HapticName: unsafe extern "C" fn(c_int) -> *const c_char,
        JoystickIsHaptic: unsafe extern "C" fn(J) -> c_int,
        HapticOpenFromJoystick: unsafe extern "C" fn(J) -> H,
        HapticClose: unsafe extern "C" fn(H),
        HapticQuery: unsafe extern "C" fn(H) -> u32,
        HapticNumAxes: unsafe extern "C" fn(H) -> c_int,
        HapticNumEffects: unsafe extern "C" fn(H) -> c_int,
        HapticNumEffectsPlaying: unsafe extern "C" fn(H) -> c_int,
        HapticNewEffect: unsafe extern "C" fn(H, *const crate::haptic::EffectBuf) -> c_int,
        HapticUpdateEffect: unsafe extern "C" fn(H, c_int, *const crate::haptic::EffectBuf) -> c_int,
        HapticRunEffect: unsafe extern "C" fn(H, c_int, u32) -> c_int,
        HapticStopEffect: unsafe extern "C" fn(H, c_int) -> c_int,
        HapticDestroyEffect: unsafe extern "C" fn(H, c_int),
        HapticSetGain: unsafe extern "C" fn(H, c_int) -> c_int,
        HapticSetAutocenter: unsafe extern "C" fn(H, c_int) -> c_int,
        HapticStopAll: unsafe extern "C" fn(H) -> c_int,
        HapticGetEffectStatus: unsafe extern "C" fn(H, c_int) -> c_int,
        JoystickHasRumble: Option<unsafe extern "C" fn(J) -> c_int>,
        GetError: unsafe extern "C" fn() -> *const c_char,
    }

    unsafe fn load_hap(m: *mut c_void) -> Option<Hap> {
        macro_rules! f {
            ($n:literal) => {{
                let p = GetProcAddress(m, concat!($n, "\0").as_ptr() as *const c_char);
                if p.is_null() {
                    return None;
                }
                std::mem::transmute::<*mut c_void, _>(p)
            }};
        }
        let rumble = GetProcAddress(m, c"SDL_JoystickHasRumble".as_ptr());
        Some(Hap {
            InitSubSystem: f!("SDL_InitSubSystem"),
            NumHaptics: f!("SDL_NumHaptics"),
            HapticName: f!("SDL_HapticName"),
            JoystickIsHaptic: f!("SDL_JoystickIsHaptic"),
            HapticOpenFromJoystick: f!("SDL_HapticOpenFromJoystick"),
            HapticClose: f!("SDL_HapticClose"),
            HapticQuery: f!("SDL_HapticQuery"),
            HapticNumAxes: f!("SDL_HapticNumAxes"),
            HapticNumEffects: f!("SDL_HapticNumEffects"),
            HapticNumEffectsPlaying: f!("SDL_HapticNumEffectsPlaying"),
            HapticNewEffect: f!("SDL_HapticNewEffect"),
            HapticUpdateEffect: f!("SDL_HapticUpdateEffect"),
            HapticRunEffect: f!("SDL_HapticRunEffect"),
            HapticStopEffect: f!("SDL_HapticStopEffect"),
            HapticDestroyEffect: f!("SDL_HapticDestroyEffect"),
            HapticSetGain: f!("SDL_HapticSetGain"),
            HapticSetAutocenter: f!("SDL_HapticSetAutocenter"),
            HapticStopAll: f!("SDL_HapticStopAll"),
            HapticGetEffectStatus: f!("SDL_HapticGetEffectStatus"),
            JoystickHasRumble: if rumble.is_null() { None } else { Some(std::mem::transmute::<*mut c_void, unsafe extern "C" fn(J) -> c_int>(rumble)) },
            GetError: f!("SDL_GetError"),
        })
    }

    pub struct SdlHaptic {
        hap: Hap,
        h: H,
        sup: u32,
    }
    impl SdlHaptic {
        fn err(&self, what: &str, rc: c_int) -> Result<(), String> {
            if rc < 0 { Err(format!("{what}: {}", unsafe { text((self.hap.GetError)()) })) } else { Ok(()) }
        }
    }
    impl crate::haptic::HapticDev for SdlHaptic {
        fn supported(&self) -> u32 { self.sup }
        fn new_effect(&mut self, e: &crate::haptic::Spec) -> Result<i32, String> {
            let b = e.bytes();
            let id = unsafe { (self.hap.HapticNewEffect)(self.h, &b) };
            self.err("SDL_HapticNewEffect", id).map(|_| id)
        }
        fn update(&mut self, id: i32, e: &crate::haptic::Spec) -> Result<(), String> {
            let b = e.bytes();
            self.err("SDL_HapticUpdateEffect", unsafe { (self.hap.HapticUpdateEffect)(self.h, id, &b) })
        }
        fn run(&mut self, id: i32) -> Result<(), String> {
            self.err("SDL_HapticRunEffect", unsafe { (self.hap.HapticRunEffect)(self.h, id, 1) })
        }
        fn stop(&mut self, id: i32) { unsafe { (self.hap.HapticStopEffect)(self.h, id) }; }
        fn destroy(&mut self, id: i32) { unsafe { (self.hap.HapticDestroyEffect)(self.h, id) }; }
        fn set_gain(&mut self, pct: u8) -> Result<(), String> {
            self.err("SDL_HapticSetGain", unsafe { (self.hap.HapticSetGain)(self.h, pct as c_int) })
        }
        fn set_autocenter(&mut self, pct: u8) -> Result<(), String> {
            self.err("SDL_HapticSetAutocenter", unsafe { (self.hap.HapticSetAutocenter)(self.h, pct as c_int) })
        }
        fn status(&mut self, id: i32) -> Result<bool, String> {
            let rc = unsafe { (self.hap.HapticGetEffectStatus)(self.h, id) };
            self.err("SDL_HapticGetEffectStatus", rc).map(|_| rc == 1)
        }
        fn stop_all(&mut self) { unsafe { (self.hap.HapticStopAll)(self.h) }; }
        fn close(&mut self) {
            if !self.h.is_null() { unsafe { (self.hap.HapticClose)(self.h) }; self.h = std::ptr::null_mut(); }
        }
    }

    struct Slot {
        key: u64,
        shared: Arc<crate::haptic::FfShared>,
        prefer: String,
        num: Option<usize>,
        run: crate::haptic::FfSlot<SdlHaptic>,
        rejected: Vec<usize>,
    }

    #[cfg(windows)]
    fn wide(p: &Path) -> Vec<u16> {
        p.as_os_str().encode_wide().chain(std::iter::once(0)).collect()
    }

    #[cfg(target_os = "macos")]
    const LIBS: [&str; 2] = ["libSDL2-2.0.0.dylib", "libs/libSDL2-2.0.0.dylib"];

    #[cfg(target_os = "macos")]
    pub fn dll_candidates() -> Vec<PathBuf> {
        let mut v = vec![];
        if let Some(p) = std::env::var_os("SGW_SDL_DLL").filter(|p| !p.is_empty()) {
            v.push(PathBuf::from(p));
        }
        let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
        let mut dirs: Vec<PathBuf> = vec![];
        if let Some(d) = &exe_dir {
            dirs.push(d.clone());
        }
        if let Some(r) = std::env::var_os("SGW_ROOT").filter(|p| !p.is_empty()) {
            dirs.push(PathBuf::from(r).join("SUN"));
        }
        if let Some(d) = &exe_dir {
            dirs.push(d.join("SUN"));
            if let Some(up) = d.parent() {
                dirs.push(up.join("SUN"));
            }
        }
        for d in dirs {
            for l in LIBS {
                v.push(d.join(l));
            }
        }
        v.push(PathBuf::from("/opt/homebrew/lib/libSDL2-2.0.0.dylib"));
        v
    }

    #[cfg(windows)]
    pub fn dll_candidates() -> Vec<PathBuf> {
        let mut v = vec![];
        if let Some(p) = std::env::var_os("SGW_SDL_DLL").filter(|p| !p.is_empty()) {
            v.push(PathBuf::from(p));
        }
        let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
        if let Some(d) = &exe_dir {
            v.push(d.join("SDL2.dll"));
        }
        if let Some(r) = std::env::var_os("SGW_ROOT").filter(|p| !p.is_empty()) {
            v.push(PathBuf::from(r).join("SUN").join("SDL2.dll"));
        }
        if let Some(d) = &exe_dir {
            v.push(d.join("SUN").join("SDL2.dll"));
            if let Some(up) = d.parent() {
                v.push(up.join("SUN").join("SDL2.dll"));
            }
        }
        v
    }

    unsafe fn load(path: &Path) -> Option<Api> {
        let m = open_lib(path);
        if m.is_null() {
            return None;
        }
        macro_rules! f {
            ($n:literal) => {{
                let p = GetProcAddress(m, concat!($n, "\0").as_ptr() as *const c_char);
                if p.is_null() {
                    return None;
                }
                std::mem::transmute::<*mut c_void, _>(p)
            }};
        }
        Some(Api {
            SetHint: f!("SDL_SetHint"),
            SetMainReady: f!("SDL_SetMainReady"),
            Init: f!("SDL_Init"),
            GetError: f!("SDL_GetError"),
            GetVersion: f!("SDL_GetVersion"),
            JoystickUpdate: f!("SDL_JoystickUpdate"),
            JoystickEventState: f!("SDL_JoystickEventState"),
            GameControllerEventState: f!("SDL_GameControllerEventState"),
            NumJoysticks: f!("SDL_NumJoysticks"),
            JoystickGetDeviceInstanceID: f!("SDL_JoystickGetDeviceInstanceID"),
            JoystickOpen: f!("SDL_JoystickOpen"),
            JoystickClose: f!("SDL_JoystickClose"),
            JoystickGetAttached: f!("SDL_JoystickGetAttached"),
            JoystickName: f!("SDL_JoystickName"),
            JoystickPath: f!("SDL_JoystickPath"),
            JoystickGetVendor: f!("SDL_JoystickGetVendor"),
            JoystickGetProduct: f!("SDL_JoystickGetProduct"),
            JoystickGetGUID: f!("SDL_JoystickGetGUID"),
            JoystickGetGUIDString: f!("SDL_JoystickGetGUIDString"),
            JoystickGetType: f!("SDL_JoystickGetType"),
            JoystickNumAxes: f!("SDL_JoystickNumAxes"),
            JoystickNumButtons: f!("SDL_JoystickNumButtons"),
            JoystickNumHats: f!("SDL_JoystickNumHats"),
            JoystickGetAxis: f!("SDL_JoystickGetAxis"),
            JoystickGetButton: f!("SDL_JoystickGetButton"),
            JoystickGetHat: f!("SDL_JoystickGetHat"),
            JoystickIsVirtual: f!("SDL_JoystickIsVirtual"),
            IsGameController: f!("SDL_IsGameController"),
            GameControllerOpen: f!("SDL_GameControllerOpen"),
            GameControllerClose: f!("SDL_GameControllerClose"),
            GameControllerGetJoystick: f!("SDL_GameControllerGetJoystick"),
            GameControllerName: f!("SDL_GameControllerName"),
            GameControllerMapping: f!("SDL_GameControllerMapping"),
            GameControllerGetButton: f!("SDL_GameControllerGetButton"),
            GameControllerGetAxis: f!("SDL_GameControllerGetAxis"),
            free: f!("SDL_free"),
            JoystickAttachVirtualEx: f!("SDL_JoystickAttachVirtualEx"),
            JoystickDetachVirtual: f!("SDL_JoystickDetachVirtual"),
            JoystickSetVirtualAxis: f!("SDL_JoystickSetVirtualAxis"),
            JoystickSetVirtualButton: f!("SDL_JoystickSetVirtualButton"),
            JoystickSetVirtualHat: f!("SDL_JoystickSetVirtualHat"),
            hap: load_hap(m),
        })
    }

    unsafe fn text(p: *const c_char) -> String {
        if p.is_null() { String::new() } else { CStr::from_ptr(p).to_string_lossy().into_owned() }
    }

    struct Open {
        num: usize,
        iid: i32,
        dinput: bool,
        joy: J,
        gc: J,
        pad: bool,
        naxes: usize,
        nbuttons: usize,
        nhats: usize,
    }
    unsafe impl Send for Open {}

    struct Driver {
        api: Api,
        hub: Arc<Hub>,
        open: Vec<Open>,
        next: usize,
        trace: bool,
        haptic: Result<(), String>,
        ff: Vec<Slot>,
        ff_keys: u64,
    }

    #[cfg(target_os = "macos")]
    fn in_front() -> bool {
        true
    }
    #[cfg(windows)]
    fn in_front() -> bool {
        if std::env::var_os("SGW_PADS_BACKGROUND").is_some() {
            return true;
        }
        unsafe {
            let w = GetForegroundWindow();
            if w.is_null() || w == GetConsoleWindow() {
                return true;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(w, &mut pid);
            pid == GetCurrentProcessId()
        }
    }

    thread_local! {
        static DRIVER: std::cell::RefCell<Option<Driver>> = const { std::cell::RefCell::new(None) };
    }

    impl Driver {
        unsafe fn detect(&mut self) {
            let a = &self.api;
            let n = (a.NumJoysticks)();
            for i in 0..n.max(0) {
                let iid = (a.JoystickGetDeviceInstanceID)(i);
                if iid < 0 || self.open.iter().any(|o| o.iid == iid) {
                    continue;
                }
                let controller = (a.IsGameController)(i) != 0;
                let gc = if controller { (a.GameControllerOpen)(i) } else { std::ptr::null_mut() };
                let joy = if gc.is_null() { (a.JoystickOpen)(i) } else { (a.GameControllerGetJoystick)(gc) };
                if joy.is_null() {
                    continue;
                }
                let mut g = [0 as c_char; 33];
                (a.JoystickGetGUIDString)((a.JoystickGetGUID)(joy), g.as_mut_ptr(), 33);
                let mapping = if gc.is_null() { String::new() } else {
                    let m = (a.GameControllerMapping)(gc);
                    let s = text(m);
                    if !m.is_null() { (a.free)(m as *mut c_void); }
                    s
                };
                let name = if gc.is_null() { text((a.JoystickName)(joy)) } else { text((a.GameControllerName)(gc)) };
                let dev = SdlDevice {
                    num: self.next,
                    name: if name.is_empty() { "Game controller".into() } else { name },
                    vendor: (a.JoystickGetVendor)(joy),
                    product: (a.JoystickGetProduct)(joy),
                    guid: text(g.as_ptr()),
                    path: text((a.JoystickPath)(joy)),
                    sdl_type: (a.JoystickGetType)(joy),
                    controller: !gc.is_null(),
                    mapping,
                    naxes: (a.JoystickNumAxes)(joy).max(0) as usize,
                    nbuttons: (a.JoystickNumButtons)(joy).max(0) as usize,
                    nhats: (a.JoystickNumHats)(joy).max(0) as usize,
                    virtual_: (a.JoystickIsVirtual)(i) != 0,
                };
                self.next += 1;
                let pad = dev.pad_layout();
                let dinput = dev.guid.get(28..30) == Some("00");
                let o = Open { num: dev.num, iid, dinput, joy, gc, pad, naxes: dev.naxes, nbuttons: dev.nbuttons, nhats: dev.nhats };
                let r = self.read(&o);
                if self.trace {
                    eprintln!("[pads] sdl:{} plugged in: {} ({})", dev.num, dev.name, dev.role());
                }
                self.hub.add(dev, &r);
                self.open.push(o);
            }
        }
        unsafe fn read(&self, o: &Open) -> Vec<(u16, u16, i32)> {
            let a = &self.api;
            if o.pad && !o.gc.is_null() {
                let b: Vec<u8> = (0..21).map(|i| (a.GameControllerGetButton)(o.gc, i)).collect();
                let ax: Vec<i16> = (0..6).map(|i| (a.GameControllerGetAxis)(o.gc, i)).collect();
                crate::sdl::pad_readings(&b, &ax)
            } else {
                let ax: Vec<i16> = (0..o.naxes as c_int).map(|i| (a.JoystickGetAxis)(o.joy, i)).collect();
                let b: Vec<u8> = (0..o.nbuttons as c_int).map(|i| (a.JoystickGetButton)(o.joy, i)).collect();
                let h: Vec<u8> = (0..o.nhats as c_int).map(|i| (a.JoystickGetHat)(o.joy, i)).collect();
                crate::sdl::joy_readings(&ax, &b, &h)
            }
        }
        unsafe fn tick(&mut self) {
            #[cfg(windows)]
            {
                let mut msg: Msg = std::mem::zeroed();
                while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, 1) != 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            (self.api.JoystickUpdate)();
            self.detect();
            let front = in_front();
            let a = &self.api;
            let listed: Vec<(i32, c_int)> = (0..(a.NumJoysticks)().max(0)).map(|i| ((a.JoystickGetDeviceInstanceID)(i), i)).collect();
            let leaving: Vec<(usize, &'static str)> = self.open.iter().filter_map(|o| {
                let index = listed.iter().find(|(iid, _)| *iid == o.iid).map(|(_, i)| *i);
                if (!o.joy.is_null() && (a.JoystickGetAttached)(o.joy) == 0) || index.is_none() { Some((o.num, "the wheel was unplugged")) }
                else if o.dinput && !front && !o.joy.is_null() { Some((o.num, "another program is in front: no force until the game is in front again")) }
                else { None }
            }).collect();
            for (num, why) in leaving { self.ff_release(num, why); }
            let a = &self.api;
            let mut gone = vec![];
            for o in self.open.iter_mut() {
                let index = listed.iter().find(|(iid, _)| *iid == o.iid).map(|(_, i)| *i);
                if (!o.joy.is_null() && (a.JoystickGetAttached)(o.joy) == 0) || index.is_none() {
                    gone.push(o.num);
                    continue;
                }
                if o.dinput && !front && !o.joy.is_null() {
                    if o.gc.is_null() { (a.JoystickClose)(o.joy) } else { (a.GameControllerClose)(o.gc) }
                    o.joy = std::ptr::null_mut();
                    o.gc = std::ptr::null_mut();
                    if self.trace { eprintln!("[pads] sdl:{} let go (another program is in front)", o.num); }
                } else if o.joy.is_null() && (front || !o.dinput) {
                    let i = index.unwrap_or(-1);
                    o.gc = if o.pad { (a.GameControllerOpen)(i) } else { std::ptr::null_mut() };
                    o.joy = if o.gc.is_null() { (a.JoystickOpen)(i) } else { (a.GameControllerGetJoystick)(o.gc) };
                    if self.trace { eprintln!("[pads] sdl:{} taken again: {}", o.num, if o.joy.is_null() { "failed" } else { "ok" }); }
                }
            }
            for o in &self.open {
                if !o.joy.is_null() && !gone.contains(&o.num) {
                    let r = self.read(o);
                    self.hub.update(o.num, &r);
                }
            }
            for num in gone {
                if let Some(k) = self.open.iter().position(|o| o.num == num) {
                    let o = self.open.remove(k);
                    if !o.gc.is_null() { (self.api.GameControllerClose)(o.gc) } else if !o.joy.is_null() { (self.api.JoystickClose)(o.joy) }
                    if self.trace {
                        eprintln!("[pads] sdl:{num} unplugged");
                    }
                }
                self.hub.remove(num);
            }
            self.ff_tick();
        }

        fn ff_release(&mut self, num: usize, why: &str) {
            for sl in self.ff.iter_mut().filter(|s| s.num == Some(num)) {
                let now = crate::haptic::now_ms();
                match sl.shared.status.lock() {
                    Ok(mut st) => sl.run.release(now, why, &mut st),
                    Err(_) => sl.run.release(now, why, &mut crate::haptic::FfStatus::default()),
                }
                sl.num = None;
                if self.trace { eprintln!("[pads] ff: sdl:{num} let go: {why}"); }
            }
        }

        unsafe fn haptic_of(&self, joy: J) -> Result<(H, u32, i32, i32, i32), String> {
            let Some(hp) = self.api.hap else { return Err("this SDL2.dll has no haptic functions".into()) };
            if let Err(e) = &self.haptic { return Err(e.clone()); }
            if joy.is_null() { return Err("the device is held by another program (bring this one to the front)".into()); }
            match (hp.JoystickIsHaptic)(joy) {
                1 => {}
                0 => return Err("SDL says the device has no force feedback".into()),
                _ => return Err(format!("SDL_JoystickIsHaptic: {}", text((hp.GetError)()))),
            }
            let h = (hp.HapticOpenFromJoystick)(joy);
            if h.is_null() { return Err(format!("SDL_HapticOpenFromJoystick: {}", text((hp.GetError)()))); }
            Ok((h, (hp.HapticQuery)(h), (hp.HapticNumAxes)(h), (hp.HapticNumEffects)(h), (hp.HapticNumEffectsPlaying)(h)))
        }

        unsafe fn ff_tick(&mut self) {
            if self.ff.is_empty() { return; }
            let now = crate::haptic::now_ms();
            let names: Vec<(usize, String)> = self.hub.devices().into_iter().map(|d| (d.num, d.name)).collect();
            for k in 0..self.ff.len() {
                { let sl = &mut self.ff[k]; if let (Ok(w), Ok(mut st)) = (sl.shared.want.lock(), sl.shared.status.lock()) { sl.run.account(now, &w, &mut st); } }
                if self.ff[k].run.engine.is_none() {
                    if !self.ff[k].run.wants_device(now) { continue; }
                    self.ff[k].run.back.later(now, 1000);
                    let taken: Vec<usize> = self.ff.iter().filter_map(|s| s.num).collect();
                    let prefer = self.ff[k].prefer.clone();
                    let rejected = self.ff[k].rejected.clone();
                    let mut order: Vec<(usize, J)> = self.open.iter().filter(|o| !o.joy.is_null() && !taken.contains(&o.num) && !rejected.contains(&o.num)).map(|o| (o.num, o.joy)).collect();
                    let is_pref = |n: usize| !prefer.is_empty() && (prefer == format!("sdl:{n}") || names.iter().any(|(m, nm)| *m == n && nm.eq_ignore_ascii_case(&prefer)));
                    order.sort_by_key(|(n, _)| !is_pref(*n));
                    for (num, joy) in order {
                        let Ok((h, sup, ..)) = self.haptic_of(joy) else { continue };
                        let hp = self.api.hap.unwrap();
                        let dev = SdlHaptic { hap: hp, h, sup };
                        let name = names.iter().find(|(m, _)| *m == num).map(|(_, n)| n.clone()).unwrap_or_default();
                        let label = format!("sdl:{num} {name}");
                        let sl = &mut self.ff[k];
                        let Ok(mut st) = sl.shared.status.lock() else { break };
                        match sl.run.take(dev, now, &label, &mut st) {
                            Ok(()) => {
                                sl.num = Some(num);
                                if self.trace { eprintln!("[pads] ff: driving {label}"); }
                                break;
                            }
                            Err((mut d, why, never)) => {
                                use crate::haptic::HapticDev;
                                d.close();
                                if self.trace { eprintln!("[pads] ff: {label} not taken: {why}"); }
                                if never { sl.rejected.push(num); } else { break; }
                            }
                        }
                    }
                    continue;
                }
                let sl = &mut self.ff[k];
                let (Ok(mut w), Ok(mut st)) = (sl.shared.want.lock(), sl.shared.status.lock()) else { continue };
                if let Some(e) = sl.run.pass(&mut w, now, &mut st) {
                    sl.num = None;
                    if self.trace { eprintln!("[pads] ff: let go after errors: {e}"); }
                }
            }
        }

        unsafe fn attach_virtual(&mut self, v: Virtual) -> Option<usize> {
            let (name, ty, na, nb, nh, vid, pid) = v.spec();
            let cname = CString::new(name).ok()?;
            let d = VirtualDesc { version: 1, type_: ty, naxes: na, nbuttons: nb, nhats: nh, vendor_id: vid, product_id: pid, padding: 0, button_mask: 0, axis_mask: 0, name: cname.as_ptr(), userdata: std::ptr::null_mut(), callbacks: [std::ptr::null_mut(); 6] };
            let idx = (self.api.JoystickAttachVirtualEx)(&d);
            std::mem::forget(cname);
            if idx < 0 {
                eprintln!("[pads] virtual {name}: {}", text((self.api.GetError)()));
                return None;
            }
            self.detect();
            self.open.last().map(|o| o.num)
        }
        fn handle(&self, num: usize) -> Option<J> {
            self.open.iter().find(|o| o.num == num).map(|o| o.joy).filter(|j| !j.is_null())
        }
    }

    fn status_of(api: &Api, dll: &Path) -> HubStatus {
        let mut v = Version { major: 0, minor: 0, patch: 0 };
        unsafe { (api.GetVersion)(&mut v) };
        HubStatus { backend: format!("SDL {}.{}.{} from {}", v.major, v.minor, v.patch, dll.display()), ok: true, hints: HINTS.into() }
    }

    pub fn start() -> Result<Arc<Hub>, HubStatus> {
        let (tx, rx) = std::sync::mpsc::channel::<Result<Arc<Hub>, HubStatus>>();
        let (ctx, crx) = std::sync::mpsc::channel::<Box<dyn FnOnce() + Send>>();
        let spawned = std::thread::Builder::new().name("sdl-pads".into()).spawn(move || {
            let trace = std::env::var_os("SGW_TRACE_PADS").is_some();
            let tried = dll_candidates();
            let found = tried.iter().find_map(|p| unsafe { load(p) }.map(|a| (a, p.clone())));
            let Some((api, dll)) = found else {
                let _ = tx.send(Err(HubStatus { backend: format!("SDL2.dll not found or not loadable (looked at {})", tried.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("; ")), ok: false, hints: String::new() }));
                return;
            };
            if trace { eprintln!("[pads] SDL2.dll loaded from {}", dll.display()); }
            unsafe {
                let hidapi_off = std::env::var("SGW_SDL_HIDAPI").is_ok_and(|v| v == "0");
                for (k, v) in [("SDL_JOYSTICK_RAWINPUT", "0"), ("SDL_JOYSTICK_WGI", "0"), ("SDL_JOYSTICK_ALLOW_BACKGROUND_EVENTS", "1")].into_iter().chain(hidapi_off.then_some(("SDL_JOYSTICK_HIDAPI", "0"))) {
                    let (k, v) = (CString::new(k).unwrap(), CString::new(v).unwrap());
                    (api.SetHint)(k.as_ptr(), v.as_ptr());
                }
                (api.SetMainReady)();
                if (api.Init)(0x200 | 0x2000) != 0 {
                    let e = text((api.GetError)());
                    let mut st = status_of(&api, &dll);
                    st.backend = format!("{}: SDL_Init failed: {e}", st.backend);
                    st.ok = false;
                    let _ = tx.send(Err(st));
                    return;
                }
                if trace { eprintln!("[pads] SDL_Init done"); }
                (api.JoystickEventState)(0);
                (api.GameControllerEventState)(0);
            }
            let haptic = match api.hap {
                None => Err("this SDL2.dll has no haptic functions".to_string()),
                Some(hp) => if unsafe { (hp.InitSubSystem)(0x1000) } == 0 { Ok(()) } else { Err(format!("SDL_InitSubSystem(SDL_INIT_HAPTIC) failed: {}", unsafe { text((hp.GetError)()) })) },
            };
            if trace { eprintln!("[pads] SDL haptic: {haptic:?}"); }
            let mut status = status_of(&api, &dll);
            if std::env::var("SGW_SDL_HIDAPI").is_ok_and(|v| v == "0") { status.hints += " SDL_JOYSTICK_HIDAPI=0"; }
            let hub = Hub::new(status);
            hub.set_cmd(ctx);
            let mut d = Driver { api, hub: hub.clone(), open: vec![], next: 0, trace, haptic, ff: vec![], ff_keys: 0 };
            unsafe {
                (d.api.JoystickUpdate)();
                d.detect();
                for v in std::env::var("SGW_SDL_VIRTUAL").unwrap_or_default().split(',').filter_map(Virtual::parse) {
                    d.attach_virtual(v);
                }
            }
            DRIVER.with(|x| *x.borrow_mut() = Some(d));
            let _ = tx.send(Ok(hub));
            loop {
                while let Ok(job) = crx.try_recv() {
                    job();
                }
                DRIVER.with(|x| {
                    if let Some(d) = x.borrow_mut().as_mut() {
                        unsafe { d.tick() };
                    }
                });
                std::thread::sleep(Duration::from_millis(4));
            }
        });
        if let Err(e) = spawned {
            return Err(HubStatus { backend: format!("no thread for SDL: {e}"), ok: false, hints: String::new() });
        }
        rx.recv_timeout(Duration::from_secs(30)).unwrap_or_else(|_| Err(HubStatus { backend: "SDL did not start within 30 s".into(), ok: false, hints: String::new() }))
    }

    pub fn attach_virtual(hub: &Hub, v: Virtual) -> Option<usize> {
        let (tx, rx) = std::sync::mpsc::channel();
        hub.on_driver(move || {
            let r = DRIVER.with(|x| x.borrow_mut().as_mut().and_then(|d| unsafe { d.attach_virtual(v) }));
            let _ = tx.send(r);
        });
        rx.try_recv().ok().flatten()
    }

    #[derive(Clone, Copy, Debug)]
    pub enum Set {
        Axis(i32, i16),
        Button(i32, u8),
        Hat(i32, u8),
        Detach,
    }

    pub fn set_virtual(hub: &Hub, num: usize, s: Set) -> bool {
        let (tx, rx) = std::sync::mpsc::channel();
        hub.on_driver(move || {
            let ok = DRIVER.with(|x| {
                let mut b = x.borrow_mut();
                let Some(d) = b.as_mut() else { return false };
                let Some(j) = d.handle(num) else { return false };
                unsafe {
                    let r = match s {
                        Set::Axis(i, v) => (d.api.JoystickSetVirtualAxis)(j, i, v),
                        Set::Button(i, v) => (d.api.JoystickSetVirtualButton)(j, i, v),
                        Set::Hat(i, v) => (d.api.JoystickSetVirtualHat)(j, i, v),
                        Set::Detach => {
                            let iid = d.open.iter().find(|o| o.num == num).map(|o| o.iid).unwrap_or(-1);
                            let n = (d.api.NumJoysticks)();
                            let idx = (0..n).find(|i| (d.api.JoystickGetDeviceInstanceID)(*i) == iid).unwrap_or(-1);
                            (d.api.JoystickDetachVirtual)(idx)
                        }
                    };
                    d.tick();
                    r == 0
                }
            });
            let _ = tx.send(ok);
        });
        rx.try_recv().unwrap_or(false)
    }

    pub fn ff_open(hub: &Arc<Hub>, prefer: &str) -> Result<crate::haptic::FfWheel, String> {
        let (tx, rx) = std::sync::mpsc::channel::<Result<(u64, Arc<crate::haptic::FfShared>), String>>();
        let prefer = prefer.to_string();
        let ran = hub.on_driver(move || {
            let r = DRIVER.with(|x| {
                let mut b = x.borrow_mut();
                let Some(d) = b.as_mut() else { return Err("SDL is not running".to_string()) };
                let Some(hp) = d.api.hap else { return Err("this SDL2.dll has no haptic functions".to_string()) };
                d.haptic.clone()?;
                let n = unsafe { (hp.NumHaptics)() }.max(0);
                let listed: Vec<String> = (0..n).map(|i| unsafe { text((hp.HapticName)(i)) }).collect();
                let any_listed = listed.iter().any(|nm| !nm.starts_with("XInput"));
                let any_open = d.open.iter().any(|o| !o.joy.is_null() && !o.pad && unsafe { (hp.JoystickIsHaptic)(o.joy) } == 1);
                if !any_listed && !any_open {
                    return Err(format!("no force-feedback wheel found (SDL lists {} haptic device{}{})", n, if n == 1 { "" } else { "s" }, if listed.is_empty() { String::new() } else { format!(": {}", listed.join("; ")) }));
                }
                d.ff_keys += 1;
                let key = d.ff_keys;
                let shared = Arc::new(crate::haptic::FfShared::default());
                if let Ok(mut w) = shared.want.lock() { w.autocenter = Some(100); }
                if let Ok(mut st) = shared.status.lock() { st.note = "waiting for the wheel (the game window must be in front)".into(); }
                d.ff.push(Slot { key, shared: shared.clone(), prefer: prefer.clone(), num: None, run: crate::haptic::FfSlot::default(), rejected: vec![] });
                unsafe { d.ff_tick() };
                Ok((key, shared))
            });
            let _ = tx.send(r);
        });
        if !ran { return Err("the SDL thread did not answer".into()); }
        static AT_EXIT: std::sync::Once = std::sync::Once::new();
        AT_EXIT.call_once(|| unsafe { atexit(ff_at_exit); });
        let (key, shared) = rx.try_recv().map_err(|_| "the SDL thread did not answer".to_string())??;
        let h = hub.clone();
        let closer: Box<dyn FnOnce() + Send> = Box::new(move || {
            {
                h.on_driver(move || DRIVER.with(|x| {
                    if let Some(d) = x.borrow_mut().as_mut() {
                        if let Some(i) = d.ff.iter().position(|s| s.key == key) {
                            let mut sl = d.ff.remove(i);
                            if let (Some(e), Ok(mut w), Ok(mut st)) = (sl.run.engine.as_mut(), sl.shared.want.lock(), sl.shared.status.lock()) { let _ = e.step(&mut w, crate::haptic::now_ms(), &mut st); }
                            sl.run.close_for_good();
                            if let Ok(mut st) = sl.shared.status.lock() { st.driving.clear(); st.note = "closed".into(); }
                        }
                    }
                }));
            }
        });
        Ok(crate::haptic::FfWheel::new(shared, closer))
    }

    unsafe extern "C" {
        fn atexit(cb: extern "C" fn()) -> c_int;
    }
    extern "C" fn ff_at_exit() {
        ff_stop_all();
    }

    pub fn ff_stop_all() {
        let Some(h) = crate::sdl::hub() else { return };
        h.on_driver(|| DRIVER.with(|x| {
            if let Ok(mut b) = x.try_borrow_mut() {
                if let Some(d) = b.as_mut() {
                    for sl in d.ff.iter_mut() {
                        sl.run.close_for_good();
                        sl.num = None;
                    }
                }
            }
        }));
    }

    pub fn ff_report(hub: &Hub) -> (String, Vec<crate::haptic::FfInfo>) {
        let (tx, rx) = std::sync::mpsc::channel();
        let ran = hub.on_driver(move || {
            let r = DRIVER.with(|x| {
                let b = x.borrow();
                let Some(d) = b.as_ref() else { return ("SDL is not running".to_string(), vec![]) };
                let Some(hp) = d.api.hap else { return ("SDL haptic: this SDL2.dll has no haptic functions".to_string(), vec![]) };
                let head = match &d.haptic {
                    Err(e) => format!("SDL haptic: not started: {e}"),
                    Ok(()) => {
                        let n = unsafe { (hp.NumHaptics)() }.max(0);
                        let names: Vec<String> = (0..n).map(|i| format!("\"{}\"", unsafe { text((hp.HapticName)(i)) })).collect();
                        format!("SDL haptic: started; {} haptic device{} listed{}", n, if n == 1 { "" } else { "s" }, if names.is_empty() { String::new() } else { format!(": {}", names.join(", ")) })
                    }
                };
                let devs = d.hub.devices();
                let mut out = vec![];
                for o in &d.open {
                    let dev = devs.iter().find(|x| x.num == o.num);
                    let mut i = crate::haptic::FfInfo { id: format!("sdl:{}", o.num), name: dev.map(|x| x.name.clone()).unwrap_or_default(), driver: crate::haptic::driver_of_guid(dev.map(|x| x.guid.as_str()).unwrap_or("")).to_string(), ..Default::default() };
                    if !o.joy.is_null() {
                        i.rumble = hp.JoystickHasRumble.is_some_and(|f| unsafe { f(o.joy) } == 1);
                    }
                    if o.joy.is_null() {
                        i.held = true;
                        i.error = "held by another program now: bring this window to the front (or close the game) and ask again".into();
                    } else if let Some(sl) = d.ff.iter().find(|s| s.num == Some(o.num)) {
                        let st = sl.shared.status.lock().map(|s| s.clone()).unwrap_or_default();
                        i.haptic = true; i.opened = true; i.supported = st.supported;
                        i.error = "driven by this program now".into();
                    } else {
                        match unsafe { d.haptic_of(o.joy) } {
                            Ok((h, sup, axes, ne, np)) => {
                                i.haptic = true; i.opened = true; i.supported = sup; i.axes = axes; i.max_effects = ne; i.max_playing = np;
                                unsafe { (hp.HapticClose)(h) };
                            }
                            Err(e) => {
                                i.haptic = !e.starts_with("SDL says the device has no") && !e.starts_with("SDL haptic") && !e.starts_with("SDL_InitSubSystem");
                                if !i.haptic && i.driver == "HIDAPI" { i.error = "read through HIDAPI, which has no force feedback in SDL: try SGW_SDL_HIDAPI=0".into(); }
                                else if i.haptic { i.error = e; }
                            }
                        }
                    }
                    out.push(i);
                }
                (head, out)
            });
            let _ = tx.send(r);
        });
        if !ran { return ("SDL haptic: the SDL thread did not answer".into(), vec![]); }
        rx.try_recv().unwrap_or_else(|_| ("SDL haptic: the SDL thread did not answer".into(), vec![]))
    }
}
