// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Quiet,
    Verbose,
    Debug,
}

pub const DEFAULT_MAX_MB: u64 = 4;
pub const DEFAULT_DIR_MAX_MB: u64 = 100;
const MIN_CAP: u64 = 16 * 1024;

pub fn mode_from(env: &dyn Fn(&str) -> Option<String>, env_names: &[String], args: &[String]) -> Mode {
    if args.iter().any(|a| a == "--verbose" || a == "-v") {
        return Mode::Verbose;
    }
    match env("SGW_LOG").map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("verbose" | "terminal" | "1" | "on") => return Mode::Verbose,
        Some("debug") => return Mode::Debug,
        Some("quiet" | "file" | "0" | "off") => return Mode::Quiet,
        _ => {}
    }
    if env("RUST_LOG").is_some_and(|v| !v.trim().is_empty()) {
        return Mode::Verbose;
    }
    if env("CARGO_MANIFEST_DIR").is_some() || args.iter().any(|a| a == "--smoke") {
        return Mode::Verbose;
    }
    if env_names.iter().any(|k| harness_var(k)) {
        return Mode::Verbose;
    }
    Mode::Quiet
}

fn harness_var(k: &str) -> bool {
    let k = k.to_ascii_uppercase();
    k.contains("SMOKE") || k.contains("_SHOT")
}

pub fn mode() -> Mode {
    let env = |k: &str| std::env::var(k).ok();
    let names: Vec<String> = std::env::vars_os().filter_map(|(k, _)| k.into_string().ok()).collect();
    let args: Vec<String> = std::env::args().skip(1).collect();
    mode_from(&env, &names, &args)
}

pub fn take_verbose_flag(args: &mut Vec<String>) -> bool {
    let n = args.len();
    args.retain(|a| a != "--verbose" && a != "-v");
    let had = args.len() != n;
    if had {
        unsafe { std::env::set_var("SGW_LOG", "verbose") };
    }
    had
}

pub fn dir() -> PathBuf {
    let get = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(d) = get("SGW_LOG_DIR") {
        return d;
    }
    if let Some(h) = get("SGW_HOME") {
        return h.join("logs");
    }
    let data = get("XDG_DATA_HOME")
        .or_else(|| get("LOCALAPPDATA"))
        .or_else(|| get("HOME").map(|h| h.join(".local").join("share")))
        .unwrap_or_else(std::env::temp_dir);
    data.join("sgw").join("logs")
}

fn mb_env(k: &str, default: u64) -> u64 {
    let mb: f64 = std::env::var(k).ok().and_then(|v| v.trim().parse().ok()).filter(|v: &f64| *v > 0.0).unwrap_or(default as f64);
    ((mb * 1024.0 * 1024.0) as u64).max(MIN_CAP)
}

pub fn header(program: &str) -> String {
    let t = crate::localtime::local_parts(crate::localtime::unix_now());
    let args: Vec<String> = std::env::args().skip(1).collect();
    format!(
        "==== {program} | Serious Games Week {} | {} {} | started {:04}-{:02}-{:02} {:02}:{:02}:{:02} | process {} | args: {}\n",
        crate::release::line(),
        std::env::consts::OS,
        std::env::consts::ARCH,
        t[0],
        t[1],
        t[2],
        t[3],
        t[4],
        t[5],
        std::process::id(),
        if args.is_empty() { "(none)".to_string() } else { args.join(" ") }
    )
}

pub struct RollingFile {
    dir: PathBuf,
    stem: String,
    file: Option<File>,
    size: u64,
    cap: u64,
    dir_cap: u64,
    header: String,
    _lock: File,
}

impl RollingFile {
    pub fn open(dir: &Path, name: &str, header: &str, cap: u64, dir_cap: u64) -> std::io::Result<RollingFile> {
        std::fs::create_dir_all(dir)?;
        let mut last_err = None;
        for k in 1..=9 {
            let stem = if k == 1 { name.to_string() } else { format!("{name}-{k}") };
            match open_locked(&dir.join(format!("{stem}.lock"))) {
                Ok(lock) => {
                    let f = OpenOptions::new().create(true).append(true).open(dir.join(format!("{stem}.log")))?;
                    let size = f.metadata().map(|m| m.len()).unwrap_or(0);
                    let mut r = RollingFile { dir: dir.to_path_buf(), stem, file: Some(f), size, cap: cap.max(MIN_CAP), dir_cap, header: header.to_string(), _lock: lock };
                    if r.size >= r.cap {
                        r.roll();
                    } else {
                        let h = r.header.clone();
                        r.put(h.as_bytes());
                        r.prune();
                    }
                    return Ok(r);
                }
                Err(e) => last_err = Some(e),
            }
        }
        Err(last_err.unwrap_or_else(|| std::io::Error::other("no free log file")))
    }

    pub fn path(&self) -> PathBuf {
        self.dir.join(format!("{}.log", self.stem))
    }

    pub fn previous_path(&self) -> PathBuf {
        self.dir.join(format!("{}.log.1", self.stem))
    }

    fn put(&mut self, b: &[u8]) {
        if let Some(f) = self.file.as_mut() {
            if f.write_all(b).is_ok() {
                self.size += b.len() as u64;
            }
        }
    }

    pub fn write_bytes(&mut self, mut data: &[u8]) {
        let mut fresh = false;
        while !data.is_empty() {
            if self.size >= self.cap {
                self.roll();
                fresh = true;
            }
            let room = self.cap.saturating_sub(self.size).max(1) as usize;
            if data.len() <= room {
                self.put(data);
                return;
            }
            let cut = match data[..room].iter().rposition(|&c| c == b'\n') {
                Some(i) => i + 1,
                None if !fresh => {
                    self.size = self.size.max(self.cap);
                    continue;
                }
                None => room,
            };
            let (now, rest) = data.split_at(cut);
            self.put(now);
            self.size = self.size.max(self.cap);
            fresh = false;
            data = rest;
        }
    }

    fn roll(&mut self) {
        let (cur, prev) = (self.path(), self.previous_path());
        self.file = None;
        let _ = std::fs::remove_file(&prev);
        let _ = std::fs::rename(&cur, &prev);
        self.file = OpenOptions::new().create(true).append(true).open(&cur).ok();
        self.size = 0;
        let h = format!("{}(continued: the earlier text of this run is in {})\n", self.header, prev.display());
        self.put(h.as_bytes());
        self.prune();
    }

    fn prune(&mut self) {
        let Ok(rd) = std::fs::read_dir(&self.dir) else { return };
        let mine = [self.path(), self.previous_path()];
        let mut files: Vec<(std::time::SystemTime, u64, PathBuf)> = rd
            .flatten()
            .filter_map(|e| {
                let m = e.metadata().ok()?;
                m.is_file().then(|| (m.modified().unwrap_or(std::time::UNIX_EPOCH), m.len(), e.path()))
            })
            .collect();
        let mut total: u64 = files.iter().map(|f| f.1).sum();
        if total <= self.dir_cap {
            return;
        }
        files.sort();
        for (_, len, p) in files {
            if total <= self.dir_cap {
                break;
            }
            if mine.contains(&p) {
                continue;
            }
            if p.extension().is_some_and(|x| x == "lock") {
                continue;
            }
            if p.extension().is_some_and(|x| x == "log") && open_locked(&p.with_extension("lock")).is_err() {
                continue;
            }
            if std::fs::remove_file(&p).is_ok() {
                total = total.saturating_sub(len);
            }
        }
    }

    pub fn size(&self) -> u64 {
        self.size
    }
}

fn open_locked(p: &Path) -> std::io::Result<File> {
    let f = OpenOptions::new().create(true).append(true).open(p)?;
    match f.try_lock() {
        Ok(()) => Ok(f),
        Err(std::fs::TryLockError::WouldBlock) => Err(std::io::Error::new(std::io::ErrorKind::WouldBlock, "in use")),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}

struct Active {
    program: String,
    path: PathBuf,
    sink: Mutex<RollingFile>,
    last_line: Mutex<String>,
    copied: AtomicU64,
    waiting: AtomicBool,
    told: AtomicBool,
    #[cfg(unix)]
    term_fd: Option<i32>,
}

static ACTIVE: OnceLock<Active> = OnceLock::new();

pub fn to_file() -> bool {
    ACTIVE.get().is_some()
}

pub fn path() -> Option<PathBuf> {
    ACTIVE.get().map(|a| a.path.clone())
}

pub fn engine_stderr() -> std::process::Stdio {
    if to_file() { std::process::Stdio::inherit() } else { std::process::Stdio::null() }
}

pub fn detached_output(name: &str) -> (std::process::Stdio, std::process::Stdio) {
    use std::process::Stdio;
    if to_file() {
        if let Ok(f) = File::create(dir().join(format!("{name}.log"))) {
            if let Ok(g) = f.try_clone() {
                return (Stdio::from(f), Stdio::from(g));
            }
        }
        return (Stdio::null(), Stdio::null());
    }
    (Stdio::inherit(), Stdio::inherit())
}

pub fn start(program: &str) -> Option<PathBuf> {
    if let Some(a) = ACTIVE.get() {
        return Some(a.path.clone());
    }
    match mode() {
        Mode::Verbose => return None,
        Mode::Debug => {
            if std::env::var_os("RUST_LOG").is_none() {
                unsafe { std::env::set_var("RUST_LOG", "debug") };
            }
            return None;
        }
        Mode::Quiet => {}
    }
    let dir = dir();
    let sink = RollingFile::open(&dir, program, &header(program), mb_env("SGW_LOG_MAX_MB", DEFAULT_MAX_MB), mb_env("SGW_LOG_DIR_MAX_MB", DEFAULT_DIR_MAX_MB)).ok()?;
    let path = sink.path();
    let (reader, writer) = std::io::pipe().ok()?;
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    #[cfg(unix)]
    let term_fd = sys::terminal_fd();
    if !sys::redirect(&writer) {
        return None;
    }
    drop(writer);
    unsafe {
        std::env::set_var("SGW_LOG", "quiet");
        std::env::set_var("SGW_LOG_DIR", &dir);
        if std::env::var_os("NO_COLOR").is_none() {
            std::env::set_var("NO_COLOR", "1");
        }
        #[cfg(unix)]
        if let Some(fd) = term_fd {
            std::env::set_var("SGW_TERM_FD", sys::describe_fd(fd));
        }
    }
    let active = Active {
        program: program.to_string(),
        path: path.clone(),
        sink: Mutex::new(sink),
        last_line: Mutex::new(String::new()),
        copied: AtomicU64::new(0),
        waiting: AtomicBool::new(false),
        told: AtomicBool::new(false),
        #[cfg(unix)]
        term_fd,
    };
    if ACTIVE.set(active).is_err() {
        return None;
    }
    let _ = std::thread::Builder::new().name("sgw-log".into()).spawn(move || copy_loop(reader));
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(a) = ACTIVE.get() {
            let name = std::thread::current().name().unwrap_or("<unnamed>").to_string();
            let text = format!("\nthread '{name}' {info}\nbacktrace:\n{}\n", std::backtrace::Backtrace::force_capture());
            finish();
            if let Ok(mut s) = a.sink.lock() {
                s.write_bytes(text.as_bytes());
            }
            if name == "main" {
                let p = info.payload();
                let msg = p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_default();
                let first: String = msg.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("").chars().take(160).collect();
                let why = if first.is_empty() { String::new() } else { format!(" ({first})") };
                tell_terminal(&format!("Something went wrong in {}{why}; details in {}", a.program, a.path.display()));
            }
        } else {
            prev(info);
        }
    }));
    Some(path)
}

fn copy_loop(mut reader: std::io::PipeReader) {
    let Some(a) = ACTIVE.get() else { return };
    let mut buf = vec![0u8; 16 * 1024];
    loop {
        a.waiting.store(true, Ordering::SeqCst);
        let n = match reader.read(&mut buf) {
            Ok(0) => return,
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => return,
        };
        a.waiting.store(false, Ordering::SeqCst);
        let chunk = &buf[..n];
        if let Ok(mut s) = a.sink.lock() {
            s.write_bytes(chunk);
        }
        if let Some(line) = String::from_utf8_lossy(chunk).lines().rev().map(str::trim).find(|l| !l.is_empty()) {
            if let Ok(mut l) = a.last_line.lock() {
                *l = line.chars().take(200).collect();
            }
        }
        a.copied.fetch_add(n as u64, Ordering::SeqCst);
    }
}

pub fn finish() {
    let Some(a) = ACTIVE.get() else { return };
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    let end = Instant::now() + Duration::from_secs(1);
    let mut seen = a.copied.load(Ordering::SeqCst);
    let mut quiet_since = Instant::now();
    while Instant::now() < end {
        std::thread::sleep(Duration::from_millis(5));
        let now = a.copied.load(Ordering::SeqCst);
        if now != seen || !a.waiting.load(Ordering::SeqCst) {
            seen = now;
            quiet_since = Instant::now();
        } else if quiet_since.elapsed() >= Duration::from_millis(25) {
            return;
        }
    }
}

pub fn exit(code: i32) -> ! {
    finish();
    if code != 0 {
        if let Some(a) = ACTIVE.get() {
            let last = a.last_line.lock().map(|l| l.clone()).unwrap_or_default();
            let why = if last.is_empty() { String::new() } else { format!(" ({last})") };
            tell_terminal(&format!("Something went wrong in {}{why}; details in {}", a.program, a.path.display()));
        }
    }
    std::process::exit(code)
}

pub fn tell_terminal(line: &str) {
    let Some(a) = ACTIVE.get() else {
        eprintln!("{line}");
        return;
    };
    if let Ok(mut s) = a.sink.lock() {
        s.write_bytes(format!("{line}\n").as_bytes());
    }
    if a.told.swap(true, Ordering::SeqCst) {
        return;
    }
    #[cfg(unix)]
    if let Some(fd) = a.term_fd {
        sys::write_fd(fd, format!("{line}\n").as_bytes());
    }
    #[cfg(windows)]
    sys::write_console(&format!("{line}\r\n"));
}

#[cfg(unix)]
mod sys {
    use std::os::fd::{AsRawFd, BorrowedFd};
    use std::os::unix::fs::MetadataExt;

    unsafe extern "C" {
        fn dup2(old: i32, new: i32) -> i32;
        fn fcntl(fd: i32, cmd: i32, ...) -> i32;
        fn write(fd: i32, buf: *const core::ffi::c_void, n: usize) -> isize;
    }
    const F_DUPFD: i32 = 0;

    fn dev_ino(fd: i32) -> Option<(u64, u64)> {
        if unsafe { fcntl(fd, 1) } == -1 {
            return None;
        }
        let b = unsafe { BorrowedFd::borrow_raw(fd) };
        let m = std::fs::File::from(b.try_clone_to_owned().ok()?).metadata().ok()?;
        Some((m.dev(), m.ino()))
    }

    pub fn describe_fd(fd: i32) -> String {
        let (d, i) = dev_ino(fd).unwrap_or((0, 0));
        format!("{fd}:{d}:{i}")
    }

    pub fn terminal_fd() -> Option<i32> {
        if let Ok(v) = std::env::var("SGW_TERM_FD") {
            let p: Vec<&str> = v.split(':').collect();
            if let [fd, d, i] = p[..] {
                if let (Ok(fd), Ok(d), Ok(i)) = (fd.parse::<i32>(), d.parse::<u64>(), i.parse::<u64>()) {
                    if fd > 2 && dev_ino(fd) == Some((d, i)) {
                        return Some(fd);
                    }
                }
            }
        }
        let fd = unsafe { fcntl(2, F_DUPFD, 10) };
        (fd >= 0).then_some(fd)
    }

    pub fn redirect(w: &std::io::PipeWriter) -> bool {
        let fd = w.as_raw_fd();
        unsafe { dup2(fd, 1) >= 0 && dup2(fd, 2) >= 0 }
    }

    pub fn write_fd(fd: i32, b: &[u8]) {
        let _ = unsafe { write(fd, b.as_ptr().cast(), b.len()) };
    }
}

#[cfg(windows)]
mod sys {
    use std::os::windows::io::AsRawHandle;

    unsafe extern "system" {
        fn SetStdHandle(which: u32, h: *mut core::ffi::c_void) -> i32;
        fn AttachConsole(pid: u32) -> i32;
    }
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const STD_ERROR_HANDLE: u32 = -12i32 as u32;

    pub fn redirect(w: &std::io::PipeWriter) -> bool {
        let Ok(keep) = w.try_clone() else { return false };
        let h = keep.as_raw_handle();
        std::mem::forget(keep);
        unsafe { SetStdHandle(STD_OUTPUT_HANDLE, h as _) != 0 && SetStdHandle(STD_ERROR_HANDLE, h as _) != 0 }
    }

    pub fn write_console(s: &str) {
        unsafe { AttachConsole(u32::MAX) };
        if let Ok(mut f) = std::fs::OpenOptions::new().write(true).open("CONOUT$") {
            use std::io::Write;
            let _ = f.write_all(s.as_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("iq_logs_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn modes() {
        let none = |_: &str| None;
        assert_eq!(mode_from(&none, &[], &[]), Mode::Quiet);
        assert_eq!(mode_from(&none, &[], &["--verbose".into()]), Mode::Verbose);
        assert_eq!(mode_from(&none, &[], &["-v".into()]), Mode::Verbose);
        assert_eq!(mode_from(&none, &[], &["--smoke".into()]), Mode::Verbose);
        assert_eq!(mode_from(&none, &["SGW_SMOKE".into()], &[]), Mode::Verbose);
        assert_eq!(mode_from(&none, &["KRAMNIK_SHOT".into()], &[]), Mode::Verbose);
        assert_eq!(mode_from(&none, &["SGW_HOME".into()], &[]), Mode::Quiet);
        let v = |k: &str| (k == "SGW_LOG").then(|| "verbose".to_string());
        assert_eq!(mode_from(&v, &[], &[]), Mode::Verbose);
        let d = |k: &str| (k == "SGW_LOG").then(|| "debug".to_string());
        assert_eq!(mode_from(&d, &[], &[]), Mode::Debug);
        let q = |k: &str| (k == "SGW_LOG").then(|| "quiet".to_string());
        assert_eq!(mode_from(&q, &[], &[]), Mode::Quiet);
        assert_eq!(mode_from(&q, &["SGW_SMOKE".into()], &[]), Mode::Quiet, "explicit quiet wins over a harness");
        assert_eq!(mode_from(&q, &[], &["-v".into()]), Mode::Verbose, "the flag wins over everything");
        let r = |k: &str| (k == "RUST_LOG").then(|| "warn".to_string());
        assert_eq!(mode_from(&r, &[], &[]), Mode::Verbose);
        let c = |k: &str| (k == "CARGO_MANIFEST_DIR").then(|| "/x".to_string());
        assert_eq!(mode_from(&c, &[], &[]), Mode::Verbose);
    }

    #[test]
    fn capped_rolling_keeps_header_and_latest_lines() {
        let d = tmp("roll");
        let cap = 64 * 1024;
        let mut f = RollingFile::open(&d, "game", "==== game header\n", cap, 100 * 1024 * 1024).unwrap();
        let mut total = 0usize;
        for i in 0..20_000 {
            let line = format!("line {i} some engine chatter that goes on and on\n");
            total += line.len();
            f.write_bytes(line.as_bytes());
        }
        assert!(total as u64 > 4 * cap, "wrote more than the cap");
        let cur = std::fs::read_to_string(d.join("game.log")).unwrap();
        let prev = std::fs::read_to_string(d.join("game.log.1")).unwrap();
        assert!(cur.len() as u64 <= cap && prev.len() as u64 <= cap, "{} {}", cur.len(), prev.len());
        assert!(cur.starts_with("==== game header\n(continued"), "header copied to the new file");
        assert!(prev.starts_with("==== game header\n"));
        assert!(cur.ends_with("line 19999 some engine chatter that goes on and on\n"), "latest line kept");
        if let Some(l) = cur.lines().skip(2).find(|l| !l.starts_with("line ")) { panic!("rolled at line ends: {l:?}"); }
        assert!(!d.join("game.log.2").exists());
        drop(f);
        let mut g = RollingFile::open(&d, "game", "==== second run\n", cap, 100 * 1024 * 1024).unwrap();
        g.write_bytes(b"hello\n");
        let cur = std::fs::read_to_string(d.join("game.log")).unwrap();
        assert!(cur.contains("==== second run\nhello\n"));
        g.write_bytes(&vec![b'x'; 3 * cap as usize]);
        assert!(std::fs::metadata(d.join("game.log")).unwrap().len() <= cap);
        assert!(std::fs::metadata(d.join("game.log.1")).unwrap().len() <= cap);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn second_copy_gets_its_own_file_and_folder_is_capped() {
        let d = tmp("two");
        let a = RollingFile::open(&d, "poker", "h\n", MIN_CAP, 1 << 30).unwrap();
        let b = RollingFile::open(&d, "poker", "h\n", MIN_CAP, 1 << 30).unwrap();
        assert_eq!(a.path(), d.join("poker.log"));
        assert_eq!(b.path(), d.join("poker-2.log"));
        drop((a, b));
        for k in 0..10 {
            std::fs::write(d.join(format!("old{k}.log.1")), vec![b'o'; 50_000]).unwrap();
        }
        let c = RollingFile::open(&d, "chess", "h\n", MIN_CAP, 200_000).unwrap();
        let total: u64 = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.metadata().unwrap().len()).sum();
        assert!(total <= 200_000, "folder {total}");
        assert!(c.path().exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
