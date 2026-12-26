// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::io;
use std::path::PathBuf;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

pub const GRACE: Duration = Duration::from_secs(3);

pub const KILL_WITH_MENU: bool = false;

pub fn start_time(pid: u32) -> Option<u64> {
    os::start_time(pid)
}

pub fn alive(pid: u32, start: u64) -> bool {
    start_time(pid) == Some(start)
}

pub fn hard_exit(code: i32) -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    os::hard_exit(code)
}

pub fn exit_watchdog(after: Duration, code: i32, program: &str) {
    let program = program.to_string();
    let _ = std::thread::Builder::new().name("exit-watchdog".into()).spawn(move || {
        std::thread::sleep(after);
        eprintln!("{program}: the program had not ended {} s after its window closed; ended now", after.as_secs_f32());
        hard_exit(code)
    });
}

pub struct Game {
    child: Child,
    reaped: bool,
    #[cfg(windows)]
    job: Option<os::Job>,
}

impl Game {
    pub fn spawn(mut cmd: Command) -> io::Result<Game> {
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
            Ok(Game { child: cmd.spawn()?, reaped: false })
        }
        #[cfg(windows)]
        {
            let (child, job) = os::spawn_in_job(&mut cmd)?;
            Ok(Game { child, reaped: false, job })
        }
        #[cfg(not(any(unix, windows)))]
        {
            Ok(Game { child: cmd.spawn()?, reaped: false })
        }
    }

    pub fn id(&self) -> u32 {
        self.child.id()
    }

    pub fn running(&mut self) -> bool {
        if self.reaped {
            return false;
        }
        #[cfg(target_os = "linux")]
        {
            match os::exited_nowait(self.child.id()) {
                Some(false) => true,
                Some(true) => false,
                None => {
                    self.reaped = true;
                    false
                }
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            match self.child.try_wait() {
                Ok(None) => true,
                _ => {
                    #[cfg(unix)]
                    {
                        self.reaped = true;
                    }
                    false
                }
            }
        }
    }

    pub fn left(&mut self) -> bool {
        if self.running() {
            return true;
        }
        if self.reaped {
            return false;
        }
        #[cfg(target_os = "linux")]
        {
            if os::group_has_live_members(self.child.id()) {
                return true;
            }
            let _ = self.child.wait();
            self.reaped = true;
            false
        }
        #[cfg(windows)]
        {
            self.job.as_ref().is_some_and(|j| j.active() > 0)
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        {
            false
        }
    }

    pub fn close(&mut self) {
        if self.reaped || !self.left_quick() {
            return;
        }
        #[cfg(unix)]
        os::signal_group(self.child.id(), os::SIGTERM);
        #[cfg(windows)]
        match &self.job {
            Some(j) => os::close_windows(&j.pids_checked()),
            None => {
                if let Some(p) = os::Pinned::open(self.child.id()) {
                    os::close_windows(&[p]);
                }
            }
        }
    }

    pub fn kill(&mut self) {
        if self.reaped {
            return;
        }
        #[cfg(unix)]
        os::signal_group(self.child.id(), os::SIGKILL);
        #[cfg(windows)]
        match &self.job {
            Some(j) => j.terminate(),
            None => {
                let _ = self.child.kill();
            }
        }
        #[cfg(not(any(unix, windows)))]
        {
            let _ = self.child.kill();
        }
    }

    #[cfg(windows)]
    #[doc(hidden)]
    pub fn job_processes(&self) -> u32 {
        self.job.as_ref().map_or(0, |j| j.active())
    }

    fn left_quick(&mut self) -> bool {
        if self.running() {
            return true;
        }
        #[cfg(target_os = "linux")]
        {
            !self.reaped && os::group_has_live_members(self.child.id())
        }
        #[cfg(windows)]
        {
            self.job.as_ref().is_some_and(|j| j.active() > 0)
        }
        #[cfg(not(any(target_os = "linux", windows)))]
        {
            false
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub pid: u32,
    pub start: u64,
    pub group: bool,
    pub what: String,
}

impl Entry {
    pub fn alive(&self) -> bool {
        alive(self.pid, self.start)
    }

    pub fn close(&self) {
        os::entry_signal(self, false);
    }

    pub fn kill(&self) {
        os::entry_signal(self, true);
    }

    fn to_text(&self) -> String {
        format!("pid={}\nstart={}\ngroup={}\nwhat={}\n", self.pid, self.start, u8::from(self.group), self.what.replace('\n', " "))
    }

    fn parse(text: &str) -> Option<Entry> {
        let mut e = Entry { pid: 0, start: 0, group: false, what: String::new() };
        let (mut has_pid, mut has_start) = (false, false);
        for line in text.lines() {
            let (k, v) = line.split_once('=')?;
            match k {
                "pid" => (e.pid, has_pid) = (v.trim().parse().ok()?, true),
                "start" => (e.start, has_start) = (v.trim().parse().ok()?, true),
                "group" => e.group = v.trim() == "1",
                "what" => e.what = v.to_string(),
                _ => {}
            }
        }
        (has_pid && has_start && e.pid != 0).then_some(e)
    }
}

#[derive(Clone, Debug)]
pub struct Registry {
    pub dir: PathBuf,
}

impl Default for Registry {
    fn default() -> Self {
        Registry { dir: Registry::default_dir() }
    }
}

impl Registry {
    pub fn at(dir: impl Into<PathBuf>) -> Registry {
        Registry { dir: dir.into() }
    }

    pub fn default_dir() -> PathBuf {
        let get = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        if let Some(d) = get("SGW_PROC_DIR") {
            return d;
        }
        if let Some(h) = get("SGW_HOME") {
            return h.join("running");
        }
        let data = get("XDG_DATA_HOME")
            .or_else(|| get("LOCALAPPDATA"))
            .or_else(|| get("HOME").map(|h| h.join(".local").join("share")))
            .unwrap_or_else(std::env::temp_dir);
        data.join("sgw").join("running")
    }

    fn file(&self, pid: u32) -> PathBuf {
        self.dir.join(format!("{pid}.proc"))
    }

    pub fn register(&self, pid: u32, what: &str) -> io::Result<Entry> {
        let start = start_time(pid).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("process {pid} is not running")))?;
        let e = Entry { pid, start, group: os::leads_group(pid), what: what.to_string() };
        std::fs::create_dir_all(&self.dir)?;
        let tmp = self.dir.join(format!(".{pid}.{}.tmp", std::process::id()));
        std::fs::write(&tmp, e.to_text())?;
        std::fs::rename(&tmp, self.file(pid))?;
        Ok(e)
    }

    pub fn unregister(&self, pid: u32) {
        let _ = std::fs::remove_file(self.file(pid));
    }

    pub fn live(&self) -> Vec<Entry> {
        let Ok(rd) = std::fs::read_dir(&self.dir) else { return vec![] };
        let mut v = vec![];
        for f in rd.flatten() {
            let p = f.path();
            if p.extension().and_then(|x| x.to_str()) != Some("proc") {
                continue;
            }
            match std::fs::read_to_string(&p).ok().as_deref().and_then(Entry::parse) {
                Some(e) if e.alive() => v.push(e),
                _ => {
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
        v.sort_by_key(|e| e.pid);
        v
    }

    pub fn end_all(&self, grace: Duration) -> usize {
        let live = self.live();
        for e in &live {
            e.close();
        }
        let end = Instant::now() + grace;
        while Instant::now() < end && live.iter().any(Entry::alive) {
            std::thread::sleep(Duration::from_millis(50));
        }
        for e in live.iter().filter(|e| e.alive()) {
            e.kill();
        }
        for e in &live {
            self.unregister(e.pid);
        }
        live.len()
    }
}

pub fn register(pid: u32, what: &str) -> io::Result<Entry> {
    Registry::default().register(pid, what)
}

pub fn register_child(child: &Child, what: &str) -> io::Result<Entry> {
    register(child.id(), what)
}

pub fn unregister(pid: u32) {
    Registry::default().unregister(pid)
}

#[cfg(unix)]
mod os {
    use super::Entry;
    pub use libc::{SIGKILL, SIGTERM};

    #[cfg(target_os = "linux")]
    struct Stat {
        state: char,
        pgrp: i64,
        start: u64,
    }

    #[cfg(target_os = "linux")]
    fn stat(pid: u32) -> Option<Stat> {
        let s = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let rest = &s[s.rfind(')')? + 1..];
        let f: Vec<&str> = rest.split_whitespace().collect();
        Some(Stat { state: f.first()?.chars().next()?, pgrp: f.get(2)?.parse().ok()?, start: f.get(19)?.parse().ok()? })
    }

    #[cfg(target_os = "linux")]
    pub fn start_time(pid: u32) -> Option<u64> {
        stat(pid).filter(|s| s.state != 'Z' && s.state != 'X').map(|s| s.start)
    }

    #[cfg(target_vendor = "apple")]
    pub fn start_time(pid: u32) -> Option<u64> {
        unsafe {
            let mut info: libc::proc_bsdinfo = std::mem::zeroed();
            let size = std::mem::size_of::<libc::proc_bsdinfo>() as libc::c_int;
            let n = libc::proc_pidinfo(pid as libc::c_int, libc::PROC_PIDTBSDINFO, 0, &mut info as *mut _ as *mut libc::c_void, size);
            if n != size || info.pbi_status == libc::SZOMB {
                return None;
            }
            Some(info.pbi_start_tvsec * 1_000_000 + info.pbi_start_tvusec)
        }
    }

    #[cfg(not(any(target_os = "linux", target_vendor = "apple")))]
    pub fn start_time(_pid: u32) -> Option<u64> {
        None
    }

    pub fn hard_exit(code: i32) -> ! {
        unsafe { libc::_exit(code) }
    }

    #[cfg(target_os = "linux")]
    pub fn exited_nowait(pid: u32) -> Option<bool> {
        unsafe {
            let mut info: libc::siginfo_t = std::mem::zeroed();
            let r = libc::waitid(libc::P_PID, pid as libc::id_t, &mut info, libc::WEXITED | libc::WNOHANG | libc::WNOWAIT);
            if r != 0 {
                return None;
            }
            Some(info.si_pid() == pid as libc::pid_t)
        }
    }

    #[cfg(target_os = "linux")]
    pub fn group_has_live_members(pgid: u32) -> bool {
        let Ok(rd) = std::fs::read_dir("/proc") else { return false };
        rd.flatten().filter_map(|e| e.file_name().to_str().and_then(|n| n.parse::<u32>().ok())).any(|p| {
            stat(p).is_some_and(|s| s.pgrp == i64::from(pgid) && s.state != 'Z' && s.state != 'X')
        })
    }

    pub fn signal_group(pgid: u32, sig: i32) {
        if pgid > 1 {
            unsafe {
                libc::kill(-(pgid as libc::pid_t), sig);
            }
        }
    }

    pub fn leads_group(pid: u32) -> bool {
        unsafe { libc::getpgid(pid as libc::pid_t) == pid as libc::pid_t }
    }

    pub fn entry_signal(e: &Entry, kill: bool) {
        if e.pid <= 1 || !e.alive() {
            return;
        }
        let sig = if kill { SIGKILL } else { SIGTERM };
        unsafe {
            if e.group && leads_group(e.pid) {
                libc::kill(-(e.pid as libc::pid_t), sig);
            } else {
                libc::kill(e.pid as libc::pid_t, sig);
            }
        }
    }
}

#[cfg(windows)]
mod os {
    use super::Entry;
    use std::ffi::c_void;
    use std::io;
    use std::os::windows::io::AsRawHandle;
    use std::os::windows::process::CommandExt;
    use std::process::{Child, Command};

    type Handle = *mut c_void;
    type Hwnd = *mut c_void;

    const CREATE_SUSPENDED: u32 = 0x4;
    const PROCESS_TERMINATE: u32 = 0x1;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const SYNCHRONIZE: u32 = 0x0010_0000;
    const THREAD_SUSPEND_RESUME: u32 = 0x2;
    const TH32CS_SNAPPROCESS: u32 = 0x2;
    const TH32CS_SNAPTHREAD: u32 = 0x4;
    const WAIT_TIMEOUT: u32 = 0x102;
    const WM_CLOSE: u32 = 0x10;
    const JOB_BASIC_ACCOUNTING: i32 = 1;
    const JOB_BASIC_PROCESS_ID_LIST: i32 = 3;
    const JOB_EXTENDED_LIMIT: i32 = 9;
    const KILL_ON_JOB_CLOSE: u32 = 0x2000;
    const INVALID: Handle = -1isize as Handle;

    #[repr(C)]
    struct ProcessEntry {
        size: u32,
        usage: u32,
        pid: u32,
        heap: usize,
        module: u32,
        threads: u32,
        parent: u32,
        pri: i32,
        flags: u32,
        exe: [u16; 260],
    }

    #[repr(C)]
    struct ThreadEntry {
        size: u32,
        usage: u32,
        tid: u32,
        owner: u32,
        base_pri: i32,
        delta_pri: i32,
        flags: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct Accounting {
        user: i64,
        kernel: i64,
        period_user: i64,
        period_kernel: i64,
        faults: u32,
        total: u32,
        active: u32,
        terminated: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct BasicLimit {
        per_process_time: i64,
        per_job_time: i64,
        flags: u32,
        min_ws: usize,
        max_ws: usize,
        active_limit: u32,
        affinity: usize,
        priority: u32,
        scheduling: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct ExtendedLimit {
        basic: BasicLimit,
        io: [u64; 6],
        process_memory: usize,
        job_memory: usize,
        peak_process: usize,
        peak_job: usize,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(attrs: *const c_void, name: *const u16) -> Handle;
        fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
        fn TerminateJobObject(job: Handle, code: u32) -> i32;
        fn QueryInformationJobObject(job: Handle, class: i32, info: *mut c_void, len: u32, ret: *mut u32) -> i32;
        fn SetInformationJobObject(job: Handle, class: i32, info: *const c_void, len: u32) -> i32;
        fn IsProcessInJob(process: Handle, job: Handle, result: *mut i32) -> i32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
        fn OpenThread(access: u32, inherit: i32, tid: u32) -> Handle;
        fn ResumeThread(thread: Handle) -> u32;
        fn CloseHandle(h: Handle) -> i32;
        fn GetProcessTimes(process: Handle, creation: *mut u64, exit: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
        fn WaitForSingleObject(h: Handle, ms: u32) -> u32;
        fn TerminateProcess(process: Handle, code: u32) -> i32;
        fn GetCurrentProcess() -> Handle;
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
        fn Process32FirstW(snap: Handle, e: *mut ProcessEntry) -> i32;
        fn Process32NextW(snap: Handle, e: *mut ProcessEntry) -> i32;
        fn Thread32First(snap: Handle, e: *mut ThreadEntry) -> i32;
        fn Thread32Next(snap: Handle, e: *mut ThreadEntry) -> i32;
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumWindows(cb: unsafe extern "system" fn(Hwnd, isize) -> i32, lparam: isize) -> i32;
        fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
        fn IsWindowVisible(hwnd: Hwnd) -> i32;
        fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32;
    }

    pub struct Pinned {
        h: Handle,
        pub pid: u32,
    }

    impl Pinned {
        pub fn open(pid: u32) -> Option<Pinned> {
            let h = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE | PROCESS_TERMINATE, 0, pid) };
            (!h.is_null()).then_some(Pinned { h, pid })
        }

        fn creation(&self) -> Option<u64> {
            let (mut c, mut e, mut k, mut u) = (0u64, 0u64, 0u64, 0u64);
            (unsafe { GetProcessTimes(self.h, &mut c, &mut e, &mut k, &mut u) } != 0).then_some(c)
        }

        fn running(&self) -> bool {
            unsafe { WaitForSingleObject(self.h, 0) == WAIT_TIMEOUT }
        }

        fn terminate(&self) {
            unsafe {
                TerminateProcess(self.h, 1);
            }
        }
    }

    impl Drop for Pinned {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.h);
            }
        }
    }

    pub fn start_time(pid: u32) -> Option<u64> {
        let p = Pinned::open(pid)?;
        if !p.running() {
            return None;
        }
        p.creation()
    }

    pub fn hard_exit(code: i32) -> ! {
        unsafe {
            TerminateProcess(GetCurrentProcess(), code as u32);
        }
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }

    pub fn leads_group(_pid: u32) -> bool {
        true
    }

    pub struct Job(Handle);

    unsafe impl Send for Job {}

    impl Drop for Job {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }

    impl Job {
        pub fn active(&self) -> u32 {
            let mut a = Accounting::default();
            let ok = unsafe { QueryInformationJobObject(self.0, JOB_BASIC_ACCOUNTING, &mut a as *mut _ as *mut c_void, std::mem::size_of::<Accounting>() as u32, std::ptr::null_mut()) };
            if ok != 0 { a.active } else { 0 }
        }

        pub fn pids_checked(&self) -> Vec<Pinned> {
            const N: usize = 256;
            #[repr(C)]
            struct List {
                assigned: u32,
                listed: u32,
                ids: [usize; N],
            }
            let mut l = List { assigned: 0, listed: 0, ids: [0; N] };
            let ok = unsafe { QueryInformationJobObject(self.0, JOB_BASIC_PROCESS_ID_LIST, &mut l as *mut _ as *mut c_void, std::mem::size_of::<List>() as u32, std::ptr::null_mut()) };
            if ok == 0 {
                return vec![];
            }
            l.ids[..(l.listed as usize).min(N)]
                .iter()
                .filter_map(|&pid| Pinned::open(pid as u32))
                .filter(|p| {
                    let mut inside = 0i32;
                    unsafe { IsProcessInJob(p.h, self.0, &mut inside) != 0 && inside != 0 }
                })
                .collect()
        }

        pub fn terminate(&self) {
            unsafe {
                TerminateJobObject(self.0, 1);
            }
        }
    }

    pub fn spawn_in_job(cmd: &mut Command) -> io::Result<(Child, Option<Job>)> {
        cmd.creation_flags(CREATE_SUSPENDED);
        let child = cmd.spawn()?;
        let job = unsafe {
            let h = CreateJobObjectW(std::ptr::null(), std::ptr::null());
            if h.is_null() {
                None
            } else {
                if super::KILL_WITH_MENU {
                    let mut x = ExtendedLimit::default();
                    x.basic.flags = KILL_ON_JOB_CLOSE;
                    SetInformationJobObject(h, JOB_EXTENDED_LIMIT, &x as *const _ as *const c_void, std::mem::size_of::<ExtendedLimit>() as u32);
                }
                let job = Job(h);
                (AssignProcessToJobObject(h, child.as_raw_handle() as Handle) != 0).then_some(job)
            }
        };
        resume(child.id());
        Ok((child, job))
    }

    fn resume(pid: u32) {
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
            if snap == INVALID {
                return;
            }
            let mut e: ThreadEntry = std::mem::zeroed();
            e.size = std::mem::size_of::<ThreadEntry>() as u32;
            let mut ok = Thread32First(snap, &mut e);
            while ok != 0 {
                if e.owner == pid {
                    let t = OpenThread(THREAD_SUSPEND_RESUME, 0, e.tid);
                    if !t.is_null() {
                        ResumeThread(t);
                        CloseHandle(t);
                    }
                }
                ok = Thread32Next(snap, &mut e);
            }
            CloseHandle(snap);
        }
    }

    unsafe extern "system" fn collect(hwnd: Hwnd, lparam: isize) -> i32 {
        let v = unsafe { &mut *(lparam as *mut Vec<(Hwnd, u32)>) };
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
            if IsWindowVisible(hwnd) != 0 {
                v.push((hwnd, pid));
            }
        }
        1
    }

    pub fn close_windows(procs: &[Pinned]) {
        let mut wins: Vec<(Hwnd, u32)> = vec![];
        unsafe {
            EnumWindows(collect, &mut wins as *mut _ as isize);
        }
        for (h, pid) in wins {
            if procs.iter().any(|p| p.pid == pid) {
                unsafe {
                    PostMessageW(h, WM_CLOSE, 0, 0);
                }
            }
        }
    }

    fn tree(e: &Entry) -> Vec<Pinned> {
        let Some(root) = Pinned::open(e.pid).filter(|p| p.running() && p.creation() == Some(e.start)) else { return vec![] };
        let mut pairs: Vec<(u32, u32)> = vec![];
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap != INVALID {
                let mut pe: ProcessEntry = std::mem::zeroed();
                pe.size = std::mem::size_of::<ProcessEntry>() as u32;
                let mut ok = Process32FirstW(snap, &mut pe);
                while ok != 0 {
                    pairs.push((pe.pid, pe.parent));
                    ok = Process32NextW(snap, &mut pe);
                }
                CloseHandle(snap);
            }
        }
        let mut out = vec![root];
        let mut i = 0;
        while i < out.len() {
            let (parent, born) = (out[i].pid, out[i].creation().unwrap_or(u64::MAX));
            for &(pid, pp) in &pairs {
                if pp == parent && pid != parent && !out.iter().any(|p| p.pid == pid) {
                    if let Some(c) = Pinned::open(pid).filter(|c| c.running() && c.creation().is_some_and(|t| t >= born)) {
                        out.push(c);
                    }
                }
            }
            i += 1;
        }
        out
    }

    pub fn entry_signal(e: &Entry, kill: bool) {
        let t = tree(e);
        if kill {
            for p in t.iter().rev() {
                p.terminate();
            }
        } else {
            close_windows(&t);
        }
    }
}

#[cfg(not(any(unix, windows)))]
mod os {
    use super::Entry;
    pub fn start_time(_pid: u32) -> Option<u64> {
        None
    }
    pub fn hard_exit(code: i32) -> ! {
        std::process::exit(code)
    }
    pub fn leads_group(_pid: u32) -> bool {
        false
    }
    pub fn entry_signal(_e: &Entry, _kill: bool) {}
}

#[doc(hidden)]
pub fn test_registry(name: &str) -> Registry {
    let d = std::env::temp_dir().join(format!("iq_procs_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    Registry::at(d)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    fn sleeper(secs: u32) -> Command {
        let mut c = Command::new("sleep");
        c.arg(secs.to_string());
        c
    }

    fn family() -> Command {
        let mut c = Command::new("sh");
        c.args(["-c", "sleep 300 & sleep 300 & wait"]);
        c
    }

    fn wait_until(mut f: impl FnMut() -> bool, secs: u64) -> bool {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            if f() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        f()
    }

    fn group_members(pgid: u32) -> usize {
        std::fs::read_dir("/proc")
            .unwrap()
            .flatten()
            .filter_map(|e| e.file_name().to_str().and_then(|n| n.parse::<u32>().ok()))
            .filter(|&p| os_stat_pgrp(p) == Some(pgid))
            .count()
    }

    fn os_stat_pgrp(pid: u32) -> Option<u32> {
        let s = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
        let rest = &s[s.rfind(')')? + 1..];
        let f: Vec<&str> = rest.split_whitespace().collect();
        (f[0] != "Z").then(|| f[2].parse().ok()).flatten()
    }

    #[test]
    fn game_group_ends_and_bystander_lives() {
        let mut bystander = sleeper(300).spawn().unwrap();
        let mut g = Game::spawn(family()).unwrap();
        let pg = g.id();
        assert!(wait_until(|| group_members(pg) >= 3, 5), "the stand-in game and its two children run");
        assert!(g.running() && g.left());
        g.close();
        assert!(wait_until(|| !g.left(), 5), "SIGTERM to the group ends all three");
        assert!(!g.running());
        assert_eq!(group_members(pg), 0);
        assert!(matches!(bystander.try_wait(), Ok(None)), "a process outside the game is untouched");
        let _ = bystander.kill();
        let _ = bystander.wait();
    }

    #[test]
    fn leader_gone_children_left_then_killed() {
        let mut c = Command::new("sh");
        c.args(["-c", "trap '' TERM; (trap '' TERM; exec sleep 300) & exit 0"]);
        let mut g = Game::spawn(c).unwrap();
        assert!(wait_until(|| !g.running(), 5), "the program itself ends");
        assert!(g.left(), "its child is left in the group (the zombie program keeps the group's id taken)");
        g.close();
        std::thread::sleep(Duration::from_millis(300));
        g.kill();
        assert!(wait_until(|| !g.left(), 5), "SIGKILL ends the child that ignored SIGTERM");
    }

    #[test]
    fn registry_round_trip_and_stale_entries() {
        let r = test_registry("rt");
        let mut a = sleeper(300).spawn().unwrap();
        let e = r.register(a.id(), "replaylab").unwrap();
        assert!(r.dir.join(format!("{}.proc", a.id())).is_file());
        assert_eq!(r.live(), vec![e.clone()]);
        let mut b = sleeper(300).spawn().unwrap();
        std::fs::write(r.dir.join(format!("{}.proc", b.id())), format!("pid={}\nstart=1\ngroup=0\nwhat=old\n", b.id())).unwrap();
        assert_eq!(r.live().len(), 1, "the stale entry is not live");
        assert!(!r.dir.join(format!("{}.proc", b.id())).exists(), "its file is removed");
        assert_eq!(r.end_all(Duration::from_secs(2)), 1);
        assert!(wait_until(|| a.try_wait().map(|s| s.is_some()).unwrap_or(true), 5), "the registered process ended");
        assert!(matches!(b.try_wait(), Ok(None)), "the process behind the stale entry is untouched");
        let _ = b.kill();
        let _ = b.wait();
        assert!(r.live().is_empty());
        let _ = std::fs::remove_dir_all(&r.dir);
    }

    #[test]
    fn watchdog_ends_a_stuck_process() {
        if std::env::var_os("IQ_PROCS_WATCHDOG_CHILD").is_some() {
            exit_watchdog(Duration::from_millis(300), 7, "test");
            std::thread::sleep(Duration::from_secs(60));
            return;
        }
        let t0 = Instant::now();
        let st = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "procs::tests::watchdog_ends_a_stuck_process", "--nocapture", "--test-threads=1"])
            .env("IQ_PROCS_WATCHDOG_CHILD", "1")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap();
        assert_eq!(st.code(), Some(7));
        assert!(t0.elapsed() < Duration::from_secs(10));
    }
}

#[cfg(all(test, windows))]
mod wintests {
    use super::*;

    const STAND_IN: &str = "procs::wintests::stand_in";

    fn me(mode: &str) -> Command {
        let mut c = Command::new(std::env::current_exe().unwrap());
        c.args(["--exact", STAND_IN, "--test-threads=1", "--nocapture"]).env("IQ_PROCS_WIN", mode);
        c.stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        c
    }

    #[test]
    fn stand_in() {
        match std::env::var("IQ_PROCS_WIN").as_deref() {
            Ok("sleep") => std::thread::sleep(Duration::from_secs(300)),
            Ok("family") => {
                let _kid = me("sleep").spawn();
                std::thread::sleep(Duration::from_secs(300));
            }
            _ => {}
        }
    }

    fn wait_until(mut f: impl FnMut() -> bool, secs: u64) -> bool {
        let end = Instant::now() + Duration::from_secs(secs);
        while Instant::now() < end {
            if f() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        f()
    }

    #[test]
    fn job_holds_the_game_and_its_child_and_nothing_else() {
        let mut bystander = me("sleep").spawn().unwrap();
        let mut g = Game::spawn(me("family")).unwrap();
        assert!(wait_until(|| g.job_processes() == 2, 20), "the game and the child it started are in its job ({})", g.job_processes());
        assert!(g.running() && g.left());
        g.kill();
        assert!(wait_until(|| !g.left(), 20), "the job's processes all ended ({} left)", g.job_processes());
        assert!(!g.running());
        assert!(matches!(bystander.try_wait(), Ok(None)), "a process outside the job is untouched");
        let _ = bystander.kill();
        let _ = bystander.wait();
    }

    #[test]
    fn registered_tree_is_ended_and_stale_entries_are_not() {
        let r = test_registry("win");
        let mut fam = me("family").spawn().unwrap();
        std::thread::sleep(Duration::from_millis(1500));
        let e = r.register(fam.id(), "replaylab").unwrap();
        assert!(e.alive());
        let mut other = me("sleep").spawn().unwrap();
        std::fs::write(r.dir.join(format!("{}.proc", other.id())), format!("pid={}\nstart=1\ngroup=1\nwhat=old\n", other.id())).unwrap();
        assert_eq!(r.end_all(Duration::from_millis(500)), 1);
        assert!(wait_until(|| fam.try_wait().map(|s| s.is_some()).unwrap_or(true), 20), "the registered process ended");
        assert!(matches!(other.try_wait(), Ok(None)), "the process behind the stale entry is untouched");
        let _ = other.kill();
        let _ = other.wait();
        let _ = std::fs::remove_dir_all(&r.dir);
    }
}
