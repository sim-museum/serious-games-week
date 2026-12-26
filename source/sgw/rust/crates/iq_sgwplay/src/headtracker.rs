// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const SERVER: &str = "ltr_server1";
pub const BRIDGE: &str = "ltr_udp_bridge";
pub const CAMERA_SCRIPT: &str = "run-headtracker.sh";
pub const CAMERA_PROG: &str = "opentrack";
pub const SETTING_FILE: &str = "headtracking.toml";
pub const IR_VENDOR: &str = "131d";
pub const CAMERA_START_WAIT: Duration = Duration::from_millis(3000);
pub const EXIT_NO_BUNDLE: i32 = 2;
pub const EXIT_RUNNING_ELSEWHERE: i32 = 3;
pub const EXIT_NO_FIRMWARE: i32 = 4;
pub const EXIT_START_FAILED: i32 = 5;
pub const EXIT_NO_CAMERA: i32 = 6;
pub const EXIT_NO_FACE_MODEL: i32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Webcam,
    IrClip,
    IrTracker,
}

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Webcam, Kind::IrClip, Kind::IrTracker];
    pub fn word(self) -> &'static str {
        match self {
            Kind::Webcam => "webcam",
            Kind::IrClip => "ir-clip",
            Kind::IrTracker => "ir-tracker",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Kind::Webcam => "Webcam",
            Kind::IrClip => "Infrared clip and camera",
            Kind::IrTracker => "Infrared tracker",
        }
    }
    pub fn parse(word: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.word().eq_ignore_ascii_case(word.trim()))
    }
    pub fn uses_camera_bundle(self) -> bool {
        self != Kind::IrTracker
    }
    fn lower_label(self) -> &'static str {
        match self {
            Kind::Webcam => "webcam",
            Kind::IrClip => "infrared clip and camera",
            Kind::IrTracker => "infrared tracker",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setting {
    pub kind: Kind,
    pub on: bool,
}

impl Setting {
    pub fn defaults(env: &Env) -> Setting {
        if ir_tracker_ready(env) { Setting { kind: Kind::IrTracker, on: true } } else { Setting { kind: Kind::Webcam, on: false } }
    }
    pub fn load(env: &Env) -> Setting {
        let text = fs::read_to_string(setting_path(env)).unwrap_or_default();
        let mut kind = None;
        let mut on = None;
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("");
            let Some((k, v)) = line.split_once('=') else { continue };
            let v = v.trim().trim_matches('"');
            match k.trim() {
                "kind" => kind = Kind::parse(v).or(kind),
                "on" => on = v.parse::<bool>().ok().or(on),
                _ => {}
            }
        }
        let kind = kind.unwrap_or_else(|| Setting::defaults(env).kind);
        let on = on.unwrap_or_else(|| kind == Kind::IrTracker && ir_tracker_ready(env));
        Setting { kind, on }
    }
    pub fn save(&self, env: &Env) -> std::io::Result<()> {
        let p = setting_path(env);
        if let Some(d) = p.parent() {
            fs::create_dir_all(d)?;
        }
        let tmp = p.with_extension("toml.tmp");
        fs::write(&tmp, format!("# head tracking: kind = webcam | ir-clip | ir-tracker; on = the week menu starts it\nkind = \"{}\"\non = {}\n", self.kind.word(), self.on))?;
        fs::rename(&tmp, &p)
    }
}

pub fn setting_path(env: &Env) -> PathBuf {
    env.config_dir.join(SETTING_FILE)
}

pub fn camera_settings_dir(env: &Env) -> PathBuf {
    env.private_home.join("camera")
}

pub fn kind_available(env: &Env, kind: Kind) -> bool {
    match kind {
        Kind::IrTracker => env.bundle_ok().is_some(),
        Kind::IrClip => env.camera_script().is_some(),
        Kind::Webcam => env.camera_script().is_some() && env.face_model_ok(),
    }
}

pub fn ir_tracker_ready(env: &Env) -> bool {
    let fw = env.user_conf_dir().join("tir_firmware");
    fs::read_dir(env.sys_root.join("bus/usb/devices"))
        .map(|rd| {
            rd.flatten().any(|e| {
                let vendor = fs::read_to_string(e.path().join("idVendor")).is_ok_and(|v| v.trim().eq_ignore_ascii_case(IR_VENDOR));
                let product = fs::read_to_string(e.path().join("idProduct")).unwrap_or_default();
                vendor
                    && match ir_model(&product) {
                        Some((_, None)) => true,
                        Some((_, Some(file))) => fw.join(file).is_file(),
                        None => has_firmware(&fw),
                    }
            })
        })
        .unwrap_or(false)
}

pub fn ir_model(product: &str) -> Option<(&'static str, Option<&'static str>)> {
    Some(match product.trim().to_ascii_lowercase().as_str() {
        "0150" => ("infrared tracker, model 2", None),
        "0155" => ("infrared tracker, model 3", None),
        "0156" => ("infrared tracker, model 4", Some("tir4.fw.gz")),
        "0157" => ("infrared tracker, model 5", Some("tir5.fw.gz")),
        "0158" => ("infrared tracker, model 5, revision 2", Some("tir5v2.fw.gz")),
        "0159" => ("infrared tracker, model 5, revision 3", None),
        "0105" => ("infrared pointer, model 3", None),
        "0106" => ("infrared pointer, model 4", Some("sn4.fw.gz")),
        _ => return None,
    })
}

#[derive(Clone, Debug)]
pub struct Env {
    pub bundle: Option<PathBuf>,
    pub camera_bundle: Option<PathBuf>,
    pub home: PathBuf,
    pub private_home: PathBuf,
    pub config_dir: PathBuf,
    pub sys_root: PathBuf,
    pub proc_root: PathBuf,
    pub names: [String; 2],
    pub camera_prog: String,
    pub test_profile: Option<String>,
    pub child_env: Vec<(String, String)>,
}

impl Env {
    pub fn from_env() -> Env {
        let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let home = var("HOME").unwrap_or_default();
        let data = var("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share"));
        let config = var("XDG_CONFIG_HOME").unwrap_or_else(|| home.join(".config"));
        let appdir = var("APPDIR");
        let bundle = var("SGW_HEADTRACKER_DIR").or_else(|| appdir.as_ref().map(|a| a.join("usr/lib/sgw-headtracker")));
        let camera_bundle = var("SGW_OPENTRACK_DIR").or_else(|| appdir.as_ref().map(|a| a.join("usr/lib/sgw-opentrack")));
        Env {
            bundle,
            camera_bundle,
            home,
            private_home: data.join("sgw/headtracker"),
            config_dir: config.join("sgw"),
            sys_root: var("SGW_SYS_ROOT").unwrap_or_else(|| PathBuf::from("/sys")),
            proc_root: PathBuf::from("/proc"),
            names: [SERVER.into(), BRIDGE.into()],
            camera_prog: CAMERA_PROG.into(),
            test_profile: std::env::var("SGW_HEADTRACK_TEST_PROFILE").ok().filter(|p| !p.is_empty()),
            child_env: Vec::new(),
        }
    }
    fn bundle_ok(&self) -> Option<&Path> {
        self.bundle.as_deref().filter(|b| b.join("bin").join(&self.names[0]).is_file() && b.join("bin").join(&self.names[1]).is_file())
    }
    fn camera_script(&self) -> Option<PathBuf> {
        self.camera_bundle.as_ref().map(|b| b.join(CAMERA_SCRIPT)).filter(|s| s.is_file())
    }
    fn face_model_ok(&self) -> bool {
        let Some(b) = &self.camera_bundle else { return false };
        fs::read_dir(b.join("libexec/opentrack/models"))
            .map(|rd| rd.flatten().any(|e| e.path().extension().is_some_and(|x| x == "onnx")))
            .unwrap_or(false)
    }
    pub fn user_conf_dir(&self) -> PathBuf {
        self.home.join(".config/linuxtrack")
    }
    fn private_conf_dir(&self) -> PathBuf {
        self.private_home.join(".config/linuxtrack")
    }
    fn pid_file(&self) -> PathBuf {
        self.private_home.join("pids")
    }
    fn kind_file(&self) -> PathBuf {
        self.private_home.join("kind")
    }
}

pub fn run(args: &[String]) -> i32 {
    let env = Env::from_env();
    let usage = || {
        eprintln!("usage: sgw headtracker start [webcam|ir-clip|ir-tracker] | stop | status");
        64
    };
    let r = match (args.first().map(String::as_str), args.get(1)) {
        (Some("start"), None) => start(&env, Setting::load(&env).kind),
        (Some("start"), Some(w)) => match Kind::parse(w) {
            Some(k) => start(&env, k),
            None => return usage(),
        },
        (Some("stop"), None) => stop(&env),
        (Some("status"), None) => status(&env),
        _ => return usage(),
    };
    match r {
        Ok(msg) => {
            println!("{msg}");
            0
        }
        Err((code, msg)) => {
            if code == 1 { println!("{msg}") } else { eprintln!("sgw headtracker: {msg}") }
            code
        }
    }
}

fn stat_of(proc_root: &Path, pid: u32) -> Option<(char, u32)> {
    let s = fs::read_to_string(proc_root.join(pid.to_string()).join("stat")).ok()?;
    let rest = &s[s.rfind(')')? + 1..];
    let mut f = rest.split_whitespace();
    let state = f.next()?.chars().next()?;
    let ppid = f.next()?.parse().ok()?;
    Some((state, ppid))
}

fn comm_of(proc_root: &Path, pid: u32) -> Option<String> {
    Some(fs::read_to_string(proc_root.join(pid.to_string()).join("comm")).ok()?.trim().to_string())
}

fn pids_named(proc_root: &Path, name: &str) -> Vec<u32> {
    let mut v = Vec::new();
    if let Ok(rd) = fs::read_dir(proc_root) {
        for e in rd.flatten() {
            let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) else { continue };
            if comm_of(proc_root, pid).as_deref() == Some(name) && stat_of(proc_root, pid).is_some_and(|(s, _)| s != 'Z') {
                v.push(pid);
            }
        }
    }
    v.sort();
    v
}

fn alive_as(proc_root: &Path, pid: u32, name: &str) -> bool {
    comm_of(proc_root, pid).as_deref() == Some(name) && stat_of(proc_root, pid).is_some_and(|(s, _)| s != 'Z')
}

fn read_pids(env: &Env) -> Vec<(String, u32)> {
    let Ok(s) = fs::read_to_string(env.pid_file()) else { return Vec::new() };
    s.lines()
        .filter_map(|l| {
            let (n, p) = l.split_once(' ')?;
            Some((n.to_string(), p.trim().parse().ok()?))
        })
        .collect()
}

fn ours_alive(env: &Env) -> Vec<(String, u32)> {
    read_pids(env).into_iter().filter(|(n, p)| alive_as(&env.proc_root, *p, n)).collect()
}

fn descendants(proc_root: &Path, root: u32) -> Vec<u32> {
    let mut all: Vec<(u32, u32)> = Vec::new();
    if let Ok(rd) = fs::read_dir(proc_root) {
        for e in rd.flatten() {
            if let Some(pid) = e.file_name().to_str().and_then(|s| s.parse::<u32>().ok()) {
                if let Some((_, pp)) = stat_of(proc_root, pid) {
                    all.push((pid, pp));
                }
            }
        }
    }
    let mut out = vec![root];
    let mut i = 0;
    while i < out.len() {
        let p = out[i];
        for (c, pp) in &all {
            if *pp == p && !out.contains(c) {
                out.push(*c);
            }
        }
        i += 1;
    }
    out
}

pub fn set_global(text: &str, key: &str, value: &str) -> String {
    let new_line = format!("{key} = \"{value}\"");
    let new_line = if key == "Prefix" { new_line } else { format!("{key} = {value}") };
    let mut out: Vec<String> = Vec::new();
    let mut in_global = false;
    let mut seen_global = false;
    let mut done = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            if in_global && !done {
                out.push(new_line.clone());
                done = true;
            }
            in_global = t.eq_ignore_ascii_case("[global]");
            seen_global |= in_global;
        } else if in_global {
            if let Some((k, _)) = t.split_once('=') {
                if k.trim().eq_ignore_ascii_case(key) {
                    if !done {
                        out.push(new_line.clone());
                        done = true;
                    }
                    continue;
                }
            }
        }
        out.push(line.to_string());
    }
    if !seen_global {
        out.insert(0, new_line.clone());
        out.insert(0, "[Global]".into());
    } else if !done {
        while out.last().is_some_and(|l| l.trim().is_empty()) {
            out.pop();
        }
        out.push(new_line);
        out.push(String::new());
    }
    let mut s = out.join("\n");
    s.push('\n');
    s
}

fn has_firmware(dir: &Path) -> bool {
    fs::read_dir(dir)
        .map(|rd| rd.flatten().any(|e| e.file_name().to_string_lossy().ends_with(".fw.gz")))
        .unwrap_or(false)
}

fn prepare_private_home(env: &Env, bundle: &Path) -> Result<(), String> {
    let cfg = env.private_conf_dir();
    fs::create_dir_all(&cfg).map_err(|e| format!("cannot create {}: {e}", cfg.display()))?;
    let prefix = bundle.join("bin");
    let prefix = prefix.to_string_lossy();
    let user_conf = fs::read_to_string(env.user_conf_dir().join("linuxtrack1.conf")).ok();
    let text = match user_conf {
        Some(t) => set_global(&t, "Prefix", &prefix),
        None => {
            let base = fs::read_to_string(bundle.join("share/linuxtrack1.conf")).unwrap_or_else(|_| "[Global]\n".into());
            let t = set_global(&base, "Prefix", &prefix);
            let t = set_global(&t, "Input", "TrackIR");
            set_global(&t, "Model", "NP TrackClip Pro")
        }
    };
    let conf = cfg.join("linuxtrack1.conf");
    fs::write(&conf, text).map_err(|e| format!("cannot write {}: {e}", conf.display()))?;
    let link = cfg.join("tir_firmware");
    let target = env.user_conf_dir().join("tir_firmware");
    if fs::read_link(&link).ok().as_deref() != Some(target.as_path()) {
        let _ = fs::remove_file(&link);
        #[cfg(unix)]
        std::os::unix::fs::symlink(&target, &link).map_err(|e| format!("cannot link {}: {e}", link.display()))?;
        #[cfg(not(unix))]
        return Err(format!("cannot link {}: head tracking works on Linux only in this version", link.display()));
    }
    Ok(())
}

fn send_signal(pid: u32, kill: bool) {
    #[cfg(unix)]
    unsafe {
        libc::kill(pid as i32, if kill { libc::SIGKILL } else { libc::SIGTERM });
    }
    #[cfg(not(unix))]
    let _ = (pid, kill);
}

fn spawn_tracker(env: &Env, bundle: &Path, prog: &str, args: &[&str]) -> Result<u32, String> {
    #[cfg(unix)]
    use std::os::unix::process::CommandExt;
    let log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(env.private_home.join(format!("{prog}.log")))
        .map_err(|e| format!("cannot open the log: {e}"))?;
    let log2 = log.try_clone().map_err(|e| e.to_string())?;
    let mut c = Command::new(bundle.join("bin").join(prog));
    c.args(args).env("HOME", &env.private_home).stdin(Stdio::null()).stdout(log).stderr(log2);
    #[cfg(unix)]
    unsafe {
        c.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    c.spawn().map(|ch| ch.id()).map_err(|e| format!("cannot start {prog}: {e}"))
}

pub fn start(env: &Env, kind: Kind) -> Result<String, (i32, String)> {
    match kind {
        Kind::IrTracker => start_ir(env),
        Kind::Webcam | Kind::IrClip => start_camera(env, kind),
    }
}

fn write_kind(env: &Env, kind: Kind) {
    let _ = fs::write(env.kind_file(), format!("{}\n", kind.word()));
}

pub fn running_kind(env: &Env) -> Option<Kind> {
    if ours_alive(env).is_empty() {
        return None;
    }
    Some(fs::read_to_string(env.kind_file()).ok().and_then(|w| Kind::parse(&w)).unwrap_or(Kind::IrTracker))
}

fn start_ir(env: &Env) -> Result<String, (i32, String)> {
    let Some(bundle) = env.bundle_ok().map(Path::to_path_buf) else {
        return Err((EXIT_NO_BUNDLE, "no head tracker is bundled with this program".into()));
    };
    let mine = ours_alive(env);
    if mine.iter().any(|(n, _)| *n == env.names[0]) && mine.iter().any(|(n, _)| *n == env.names[1]) {
        return Ok("the head tracker is already running (started by sgw)".into());
    }
    let mut other = Vec::new();
    for name in &env.names {
        for p in pids_named(&env.proc_root, name) {
            if !mine.iter().any(|(_, mp)| *mp == p) && !descendants_of_ours(env, &mine, p) {
                other.push(format!("{name} (pid {p})"));
            }
        }
    }
    if !other.is_empty() {
        return Err((
            EXIT_RUNNING_ELSEWHERE,
            format!("a head tracker is already running: {}; nothing was started", other.join(", ")),
        ));
    }
    if !has_firmware(&env.user_conf_dir().join("tir_firmware")) {
        return Err((EXIT_NO_FIRMWARE, "no tracker firmware yet: use Import firmware in the Head tracker box of the week menu".into()));
    }
    prepare_private_home(env, &bundle).map_err(|e| (EXIT_START_FAILED, e))?;
    if !mine.is_empty() {
        stop(env)?;
    }
    let mut started: Vec<(String, u32)> = Vec::new();
    let record = |started: &Vec<(String, u32)>| {
        let t: String = started.iter().map(|(n, p)| format!("{n} {p}\n")).collect();
        let _ = fs::write(env.pid_file(), t);
        write_kind(env, Kind::IrTracker);
    };
    for prog in env.names.iter().map(String::as_str) {
        let args: &[&str] = &[];
        match spawn_tracker(env, &bundle, prog, args) {
            Ok(pid) => {
                started.push((prog.to_string(), pid));
                record(&started);
            }
            Err(e) => {
                let _ = stop(env);
                return Err((EXIT_START_FAILED, e));
            }
        }
        std::thread::sleep(Duration::from_millis(300));
        if !alive_as(&env.proc_root, started.last().unwrap().1, prog) {
            let _ = stop(env);
            return Err((EXIT_START_FAILED, format!("{prog} ended at once (see {}/{prog}.log)", env.private_home.display())));
        }
    }
    Ok(format!(
        "head tracker started (server pid {}, bridge pid {}; poses go to 127.0.0.1:4242)",
        started[0].1, started[1].1
    ))
}

pub fn camera_exit_code(bundle_code: Option<i32>) -> i32 {
    match bundle_code {
        Some(4) => EXIT_NO_CAMERA,
        _ => EXIT_START_FAILED,
    }
}

fn last_line(path: &Path) -> String {
    fs::read_to_string(path).ok().and_then(|t| t.lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.trim().to_string())).unwrap_or_default()
}

fn start_camera(env: &Env, kind: Kind) -> Result<String, (i32, String)> {
    #[cfg(unix)]
    use std::os::unix::process::CommandExt;
    let what = kind.lower_label();
    let Some(script) = env.camera_script() else {
        return Err((EXIT_NO_BUNDLE, format!("no {what} head tracking is bundled with this program")));
    };
    if kind == Kind::Webcam && env.test_profile.is_none() && !env.face_model_ok() {
        return Err((EXIT_NO_FACE_MODEL, "webcam head tracking is not available in this version (no face model)".into()));
    }
    let mine = ours_alive(env);
    if !mine.is_empty() && running_kind(env) == Some(kind) {
        return Ok(format!("{what} head tracking is already running (started by sgw)"));
    }
    let mut other = Vec::new();
    for name in env.names.iter().chain([&env.camera_prog]) {
        for p in pids_named(&env.proc_root, name) {
            if !mine.iter().any(|(_, mp)| *mp == p) && !descendants_of_ours(env, &mine, p) {
                other.push(format!("{name} (pid {p})"));
            }
        }
    }
    if !other.is_empty() {
        return Err((
            EXIT_RUNNING_ELSEWHERE,
            format!("a head tracker is already running: {}; nothing was started", other.join(", ")),
        ));
    }
    if !mine.is_empty() {
        stop(env)?;
    }
    let settings = camera_settings_dir(env);
    fs::create_dir_all(&settings).map_err(|e| (EXIT_START_FAILED, format!("cannot create {}: {e}", settings.display())))?;
    let log_path = env.private_home.join("run-headtracker.log");
    let log = fs::File::create(&log_path).map_err(|e| (EXIT_START_FAILED, format!("cannot open the log: {e}")))?;
    let log2 = log.try_clone().map_err(|e| (EXIT_START_FAILED, e.to_string()))?;
    let profile = env.test_profile.clone().unwrap_or_else(|| kind.word().to_string());
    let mut c = Command::new(&script);
    c.arg(&profile)
        .env("SGW_HEADTRACK_DIR", &settings)
        .env("HOME", &env.private_home)
        .envs(env.child_env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(log2);
    #[cfg(unix)]
    unsafe {
        c.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut child = c.spawn().map_err(|e| (EXIT_START_FAILED, format!("cannot start {what} head tracking: {e}")))?;
    let pid = child.id();
    let comm = comm_of(&env.proc_root, pid).unwrap_or_else(|| "run-headtracker".into());
    let _ = fs::write(env.pid_file(), format!("{comm} {pid}\n"));
    write_kind(env, kind);
    let t0 = Instant::now();
    while t0.elapsed() < CAMERA_START_WAIT {
        if let Ok(Some(st)) = child.try_wait() {
            let _ = fs::remove_file(env.pid_file());
            let _ = fs::remove_file(env.kind_file());
            let code = camera_exit_code(st.code());
            let why = last_line(&log_path);
            let msg = if code == EXIT_NO_CAMERA {
                format!("{what} head tracking not started: no camera, or the camera could not be opened ({why})")
            } else {
                format!("{what} head tracking ended while starting ({st}; {why}; see {})", log_path.display())
            };
            return Err((code, msg));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(format!("{what} head tracking started (pid {pid}; poses go to 127.0.0.1:4242)"))
}

fn descendants_of_ours(env: &Env, mine: &[(String, u32)], pid: u32) -> bool {
    mine.iter().any(|(_, mp)| descendants(&env.proc_root, *mp).contains(&pid))
}

fn all_ended(env: &Env, pids: &[u32]) -> bool {
    pids.iter().all(|p| stat_of(&env.proc_root, *p).is_none_or(|(s, _)| s == 'Z'))
}

pub fn stop(env: &Env) -> Result<String, (i32, String)> {
    let recorded = read_pids(env);
    let camera = fs::read_to_string(env.kind_file()).ok().and_then(|w| Kind::parse(&w)).is_some_and(Kind::uses_camera_bundle);
    let mut victims: Vec<u32> = Vec::new();
    let mut roots: Vec<u32> = Vec::new();
    for (name, pid) in &recorded {
        if alive_as(&env.proc_root, *pid, name) {
            roots.push(*pid);
            for d in descendants(&env.proc_root, *pid) {
                if !victims.contains(&d) {
                    victims.push(d);
                }
            }
        }
    }
    let _ = fs::remove_file(env.pid_file());
    let _ = fs::remove_file(env.kind_file());
    if victims.is_empty() {
        return Ok("no head tracker started by sgw is running".into());
    }
    if camera {
        for p in &roots {
            send_signal(*p, false);
        }
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(5) {
            if all_ended(env, &victims) {
                return Ok(format!("head tracking stopped ({} processes)", victims.len()));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    for kill in [false, true] {
        for p in &victims {
            if stat_of(&env.proc_root, *p).is_some_and(|(s, _)| s != 'Z') {
                send_signal(*p, kill);
            }
        }
        let t0 = Instant::now();
        while t0.elapsed() < Duration::from_secs(2) {
            if all_ended(env, &victims) {
                return Ok(format!("head tracker stopped ({} processes)", victims.len()));
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    Ok("head tracker stopped".into())
}

pub fn status(env: &Env) -> Result<String, (i32, String)> {
    if env.bundle_ok().is_none() && env.camera_script().is_none() {
        return Err((EXIT_NO_BUNDLE, "no head tracker is bundled with this program".into()));
    }
    let mine = ours_alive(env);
    let mut lines = Vec::new();
    if let Some(k) = running_kind(env) {
        lines.push(format!("kind: {} ({})", k.word(), k.label()));
    }
    let mut any = false;
    for name in env.names.iter().chain([&env.camera_prog]).map(String::as_str) {
        let all = pids_named(&env.proc_root, name);
        let ours: Vec<u32> = all.iter().copied().filter(|p| mine.iter().any(|(_, mp)| mp == p) || descendants_of_ours(env, &mine, *p)).collect();
        let elsewhere: Vec<u32> = all.iter().copied().filter(|p| !ours.contains(p)).collect();
        if !ours.is_empty() {
            any = true;
            lines.push(format!("{name}: running (started by sgw, pid {})", ours[0]));
        } else if !elsewhere.is_empty() {
            any = true;
            lines.push(format!("{name}: running elsewhere (pid {})", elsewhere[0]));
        } else {
            lines.push(format!("{name}: not running"));
        }
    }
    if let Some((n, p)) = mine.iter().find(|(n, _)| !env.names.contains(n)) {
        any = true;
        lines.push(format!("{n}: running (started by sgw, pid {p})"));
    }
    let text = lines.join("\n");
    if any { Ok(text) } else { Err((1, text)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    fn names() -> [String; 2] {
        let n = std::process::id() % 100000;
        [format!("ltrt_s_{n}"), format!("ltrt_b_{n}")]
    }

    fn scratch(tag: &str) -> PathBuf {
        let base = std::env::var_os("SGW_TEST_SCRATCH").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let d = base.join(format!("headtracker-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn fake_bundle(root: &Path, fail_server: bool) -> PathBuf {
        let b = root.join("bundle");
        fs::create_dir_all(b.join("bin")).unwrap();
        fs::create_dir_all(b.join("share")).unwrap();
        fs::write(b.join("share/linuxtrack1.conf"), "[Global]\nModel = NP TrackClip\n\n[Default]\nTitle = Default\n").unwrap();
        for (i, p) in names().iter().enumerate() {
            let body = if fail_server && i == 0 { "#!/bin/sh\nexit 1\n" } else { "#!/bin/sh\necho \"$HOME\" > \"$HOME/ran.$(basename \"$0\")\"\nsleep 300\n" };
            let f = b.join("bin").join(p);
            fs::write(&f, body).unwrap();
            fs::set_permissions(&f, fs::Permissions::from_mode(0o755)).unwrap();
        }
        b
    }

    fn env_in(root: &Path, bundle: Option<PathBuf>) -> Env {
        let home = root.join("home");
        fs::create_dir_all(&home).unwrap();
        Env {
            bundle,
            camera_bundle: None,
            home: home.clone(),
            private_home: root.join("data/sgw/headtracker"),
            config_dir: root.join("config/sgw"),
            sys_root: root.join("sys"),
            proc_root: PathBuf::from("/proc"),
            names: names(),
            camera_prog: format!("otkt_{}", std::process::id() % 100000),
            test_profile: None,
            child_env: Vec::new(),
        }
    }

    fn add_firmware(env: &Env) {
        let d = env.user_conf_dir().join("tir_firmware");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("fake5.fw.gz"), b"not a real firmware").unwrap();
    }

    #[test]
    fn set_global_replaces_or_adds() {
        let t = set_global("[Global]\nPrefix = \"/old/bin\"\nInput = X\n[Other]\nPrefix = keep\n", "Prefix", "/new/bin");
        assert_eq!(t, "[Global]\nPrefix = \"/new/bin\"\nInput = X\n[Other]\nPrefix = keep\n");
        let t = set_global("[Global]\nInput = X\n\n[Other]\nA = 1\n", "Prefix", "/p");
        assert_eq!(t, "[Global]\nInput = X\n\nPrefix = \"/p\"\n[Other]\nA = 1\n");
        assert_eq!(set_global("[A]\nx = 1\n", "Model", "M"), "[Global]\nModel = M\n[A]\nx = 1\n");
        assert_eq!(set_global("[Global]\nModel = a\n", "Model", "b"), "[Global]\nModel = b\n");
    }

    #[test]
    fn webcam_without_face_model_is_7() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = scratch("nofacemodel");
        let mut env = env_in(&root, None);
        let cam = root.join("camera");
        fs::create_dir_all(cam.join("libexec/opentrack/models")).unwrap();
        fs::write(cam.join(CAMERA_SCRIPT), "#!/bin/sh\nexit 4\n").unwrap();
        env.camera_bundle = Some(cam.clone());
        assert!(!kind_available(&env, Kind::Webcam) && kind_available(&env, Kind::IrClip));
        let e = start(&env, Kind::Webcam).unwrap_err();
        assert_eq!(e.0, EXIT_NO_FACE_MODEL, "{}", e.1);
        assert!(e.1.contains("not available"), "{}", e.1);
        fs::write(cam.join("libexec/opentrack/models/head-pose.onnx"), b"x").unwrap();
        assert!(kind_available(&env, Kind::Webcam));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn no_bundle_is_2() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = scratch("nobundle");
        let env = env_in(&root, None);
        assert_eq!(start(&env, Kind::IrTracker).unwrap_err().0, EXIT_NO_BUNDLE);
        assert_eq!(status(&env).unwrap_err().0, EXIT_NO_BUNDLE);
        let env = env_in(&root, Some(root.join("missing")));
        assert_eq!(start(&env, Kind::IrTracker).unwrap_err().0, EXIT_NO_BUNDLE);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn no_firmware_is_4_and_starts_nothing() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = scratch("nofw");
        let env = env_in(&root, Some(fake_bundle(&root, false)));
        assert_eq!(start(&env, Kind::IrTracker).unwrap_err().0, EXIT_NO_FIRMWARE);
        assert!(!env.private_home.join("pids").exists());
        fs::create_dir_all(env.user_conf_dir().join("tir_firmware")).unwrap();
        assert_eq!(start(&env, Kind::IrTracker).unwrap_err().0, EXIT_NO_FIRMWARE);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn start_status_stop_with_private_home() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = scratch("run");
        let bundle = fake_bundle(&root, false);
        let env = env_in(&root, Some(bundle.clone()));
        add_firmware(&env);
        let user_conf = "[Global]\nPrefix = \"/somewhere/else/bin\"\nInput = Wiimote\n\n[Default]\nTitle = Mine\n";
        fs::write(env.user_conf_dir().join("linuxtrack1.conf"), user_conf).unwrap();

        let msg = start(&env, Kind::IrTracker).unwrap();
        assert!(msg.contains("started"), "{msg}");
        let pids = read_pids(&env);
        assert_eq!(pids.len(), 2);
        assert!(pids.iter().all(|(n, p)| alive_as(&env.proc_root, *p, n)));
        let c = fs::read_to_string(env.private_home.join(".config/linuxtrack/linuxtrack1.conf")).unwrap();
        assert_eq!(c, format!("[Global]\nPrefix = \"{}\"\nInput = Wiimote\n\n[Default]\nTitle = Mine\n", bundle.join("bin").display()));
        assert_eq!(fs::read_to_string(env.user_conf_dir().join("linuxtrack1.conf")).unwrap(), user_conf);
        let l = env.private_home.join(".config/linuxtrack/tir_firmware");
        assert_eq!(fs::read_link(&l).unwrap(), env.user_conf_dir().join("tir_firmware"));
        std::thread::sleep(Duration::from_millis(200));
        let ran = fs::read_dir(&env.private_home).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("ran.")).count();
        assert!(ran >= 1);
        let mut names: Vec<String> = fs::read_dir(env.user_conf_dir()).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into()).collect();
        names.sort();
        assert_eq!(names, vec!["linuxtrack1.conf", "tir_firmware"]);

        assert!(start(&env, Kind::IrTracker).unwrap().contains("already running"));
        assert_eq!(read_pids(&env), pids);
        let st = status(&env).unwrap();
        assert!(st.contains("started by sgw"), "{st}");

        let msg = stop(&env).unwrap();
        assert!(msg.contains("stopped"), "{msg}");
        assert!(pids.iter().all(|(n, p)| !alive_as(&env.proc_root, *p, n)));
        assert_eq!(status(&env).unwrap_err().0, 1);
        assert!(stop(&env).unwrap().contains("no head tracker"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn default_conf_without_a_user_file() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = scratch("defconf");
        let bundle = fake_bundle(&root, false);
        let env = env_in(&root, Some(bundle.clone()));
        add_firmware(&env);
        start(&env, Kind::IrTracker).unwrap();
        let c = fs::read_to_string(env.private_home.join(".config/linuxtrack/linuxtrack1.conf")).unwrap();
        assert!(c.contains(&format!("Prefix = \"{}\"", bundle.join("bin").display())), "{c}");
        assert!(c.contains("Input = TrackIR") && c.contains("Model = NP TrackClip Pro") && !c.contains("Model = NP TrackClip\n"), "{c}");
        assert!(c.contains("[Default]"));
        stop(&env).unwrap();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn something_running_elsewhere_is_3_and_untouched() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = scratch("else");
        let bundle = fake_bundle(&root, false);
        let env = env_in(&root, Some(bundle.clone()));
        add_firmware(&env);
        let other = root.join("other");
        fs::create_dir_all(&other).unwrap();
        let prog = other.join(&names()[1]);
        fs::copy(bundle.join("bin").join(&names()[1]), &prog).unwrap();
        let mut ch = Command::new(&prog).env("HOME", &other).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        std::thread::sleep(Duration::from_millis(200));
        let e = start(&env, Kind::IrTracker).unwrap_err();
        assert_eq!(e.0, EXIT_RUNNING_ELSEWHERE, "{}", e.1);
        assert!(!env.private_home.join("pids").exists(), "nothing may be started");
        assert!(status(&env).unwrap().contains("running elsewhere"));
        assert!(stop(&env).unwrap().contains("no head tracker started by sgw"));
        assert!(alive_as(&env.proc_root, ch.id(), &names()[1]));
        ch.kill().unwrap();
        let _ = ch.wait();
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_program_that_ends_at_once_is_5() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = scratch("fail");
        let env = env_in(&root, Some(fake_bundle(&root, true)));
        add_firmware(&env);
        let e = start(&env, Kind::IrTracker).unwrap_err();
        assert_eq!(e.0, EXIT_START_FAILED, "{}", e.1);
        assert!(read_pids(&env).is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    fn make_ir_ready(env: &Env) {
        let d = env.sys_root.join("bus/usb/devices/1-4");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("idVendor"), "131d\n").unwrap();
        add_firmware(env);
    }

    #[test]
    fn kinds_and_the_saved_choice() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        for k in Kind::ALL {
            assert_eq!(Kind::parse(k.word()), Some(k));
        }
        assert_eq!(Kind::parse(" IR-Clip "), Some(Kind::IrClip));
        assert_eq!(Kind::parse("trackir"), None);
        let root = scratch("setting");
        let env = env_in(&root, None);
        assert_eq!(Setting::load(&env), Setting { kind: Kind::Webcam, on: false });
        assert!(!ir_tracker_ready(&env));
        make_ir_ready(&env);
        assert!(ir_tracker_ready(&env));
        {
            let dev = env.sys_root.join("bus/usb/devices/sgw-ir-model");
            fs::create_dir_all(&dev).unwrap();
            fs::write(dev.join("idVendor"), "131d\n").unwrap();
            let fw = env.user_conf_dir().join("tir_firmware");
            let saved: Vec<_> = fs::read_dir(&fw).unwrap().flatten().map(|e| (e.path(), fs::read(e.path()).unwrap())).collect();
            for (p, _) in &saved { fs::remove_file(p).unwrap(); }
            for d in fs::read_dir(env.sys_root.join("bus/usb/devices")).unwrap().flatten() {
                if d.path() != dev { fs::remove_dir_all(d.path()).unwrap(); }
            }
            fs::write(dev.join("idProduct"), "0158\n").unwrap();
            assert!(!ir_tracker_ready(&env), "model 5 revision 2 without its file");
            fs::write(fw.join("tir5.fw.gz"), b"x").unwrap();
            assert!(!ir_tracker_ready(&env), "another model's file is not enough");
            fs::write(fw.join("tir5v2.fw.gz"), b"x").unwrap();
            assert!(ir_tracker_ready(&env));
            for f in ["tir5.fw.gz", "tir5v2.fw.gz"] { fs::remove_file(fw.join(f)).unwrap(); }
            fs::write(dev.join("idProduct"), "0159\n").unwrap();
            assert!(ir_tracker_ready(&env), "a model that needs no firmware");
            fs::remove_dir_all(&dev).unwrap();
            make_ir_ready(&env);
            assert!(ir_tracker_ready(&env), "back to the plain setup");
            drop(saved);
        }
        assert_eq!(Setting::load(&env), Setting { kind: Kind::IrTracker, on: true });
        fs::create_dir_all(&env.config_dir).unwrap();
        fs::write(setting_path(&env), "kind = \"webcam\"\n").unwrap();
        assert_eq!(Setting::load(&env), Setting { kind: Kind::Webcam, on: false });
        let s = Setting { kind: Kind::IrClip, on: true };
        s.save(&env).unwrap();
        assert_eq!(Setting::load(&env), s);
        let text = fs::read_to_string(setting_path(&env)).unwrap();
        assert!(text.contains("kind = \"ir-clip\"\non = true\n"), "{text}");
        assert_eq!(setting_path(&env), root.join("config/sgw/headtracking.toml"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn camera_kinds_without_a_bundle_are_2() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = scratch("nocam");
        let mut env = env_in(&root, None);
        for k in [Kind::Webcam, Kind::IrClip] {
            assert_eq!(start(&env, k).unwrap_err().0, EXIT_NO_BUNDLE);
        }
        assert_eq!(status(&env).unwrap_err().0, EXIT_NO_BUNDLE);
        env.camera_bundle = Some(root.join("missing"));
        assert_eq!(start(&env, Kind::Webcam).unwrap_err().0, EXIT_NO_BUNDLE);
        assert!(!env.private_home.join("pids").exists());
        let _ = fs::remove_dir_all(&root);
    }

    fn fake_camera_bundle(root: &Path) -> PathBuf {
        let b = root.join("camera-bundle");
        fs::create_dir_all(&b).unwrap();
        let f = b.join(CAMERA_SCRIPT);
        fs::write(
            &f,
            "#!/bin/sh\necho \"$1|$SGW_HEADTRACK_DIR|$HOME\" > \"$SGW_HEADTRACK_DIR/args\"\nif [ -n \"$FAKE_RC\" ]; then echo \"run-headtracker: fake exit $FAKE_RC\" >&2; exit \"$FAKE_RC\"; fi\ntrap 'kill $!; exit 0' TERM\nsleep 300 &\nwait\n",
        )
        .unwrap();
        fs::set_permissions(&f, fs::Permissions::from_mode(0o755)).unwrap();
        fs::create_dir_all(b.join("libexec/opentrack/models")).unwrap();
        fs::write(b.join("libexec/opentrack/models/head-pose.onnx"), b"stand-in").unwrap();
        b
    }

    #[test]
    fn camera_bundle_exit_codes_are_mapped() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = scratch("camcodes");
        let mut env = env_in(&root, None);
        env.camera_bundle = Some(fake_camera_bundle(&root));
        for (rc, want, kind) in [(2, EXIT_START_FAILED, Kind::Webcam), (3, EXIT_START_FAILED, Kind::IrClip), (4, EXIT_NO_CAMERA, Kind::Webcam), (0, EXIT_START_FAILED, Kind::Webcam)] {
            env.child_env = vec![("FAKE_RC".into(), rc.to_string())];
            let (code, msg) = start(&env, kind).unwrap_err();
            assert_eq!(code, want, "bundle exit {rc}: {msg}");
            assert!(msg.contains(&format!("fake exit {rc}")), "{msg}");
            assert!(!env.private_home.join("pids").exists() && running_kind(&env).is_none());
            let args = fs::read_to_string(camera_settings_dir(&env).join("args")).unwrap();
            assert_eq!(args.trim(), format!("{}|{}|{}", kind.word(), camera_settings_dir(&env).display(), env.private_home.display()));
        }
        env.child_env = vec![("FAKE_RC".into(), "4".into())];
        assert!(start(&env, Kind::Webcam).unwrap_err().1.contains("no camera"), "exit 4 says so");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn switching_kinds_stops_the_other_one() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let root = scratch("switch");
        let mut env = env_in(&root, Some(fake_bundle(&root, false)));
        env.camera_bundle = Some(fake_camera_bundle(&root));
        add_firmware(&env);
        assert!(start(&env, Kind::IrClip).unwrap().contains("started"));
        assert_eq!(running_kind(&env), Some(Kind::IrClip));
        let cam = read_pids(&env);
        assert_eq!(cam.len(), 1);
        let tree = descendants(&env.proc_root, cam[0].1);
        assert!(status(&env).unwrap().starts_with("kind: ir-clip (Infrared clip and camera)"));
        assert!(start(&env, Kind::IrClip).unwrap().contains("already running"));
        assert!(start(&env, Kind::IrTracker).unwrap().contains("started"));
        assert!(all_ended(&env, &tree), "the camera kind's processes are gone");
        assert_eq!(running_kind(&env), Some(Kind::IrTracker));
        assert!(status(&env).unwrap().starts_with("kind: ir-tracker (Infrared tracker)"));
        stop(&env).unwrap();
        assert_eq!(running_kind(&env), None);
        assert_eq!(status(&env).unwrap_err().0, 1);
        let _ = fs::remove_dir_all(&root);
    }

    fn real_camera_bundle() -> Option<PathBuf> {
        let b = std::env::var_os("SGW_TEST_OPENTRACK_DIR").map(PathBuf::from).filter(|b| b.join(CAMERA_SCRIPT).is_file());
        if b.is_none() {
            eprintln!("SKIPPED: no camera bundle in $SGW_TEST_OPENTRACK_DIR");
        }
        b
    }

    fn real_env(root: &Path, bundle: PathBuf) -> Env {
        let mut env = env_in(root, None);
        env.camera_bundle = Some(bundle);
        env.camera_prog = CAMERA_PROG.into();
        env.child_env = vec![("QT_QPA_PLATFORM".into(), "offscreen".into())];
        env
    }

    #[test]
    fn webcam_kind_sends_poses_and_stops_clean() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let Some(bundle) = real_camera_bundle() else { return };
        let root = scratch("udp");
        let sock = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let port = sock.local_addr().unwrap().port();
        sock.set_read_timeout(Some(Duration::from_secs(15))).unwrap();
        let text = fs::read_to_string(bundle.join("profiles/selftest.ini")).unwrap();
        assert!(text.contains("port=4242\n"));
        let prof = root.join("selftest-test.ini");
        fs::write(&prof, text.replace("port=4242\n", &format!("port={port}\n"))).unwrap();
        let mut env = real_env(&root, bundle);
        env.test_profile = Some(prof.to_string_lossy().into_owned());

        let ts = Instant::now();
        let msg = start(&env, Kind::Webcam).unwrap();
        let start_took = ts.elapsed();
        assert!(msg.contains("webcam head tracking started"), "{msg}");
        assert_eq!(running_kind(&env), Some(Kind::Webcam));
        let st = status(&env).unwrap();
        assert!(st.starts_with("kind: webcam (Webcam)") && st.contains("opentrack: running (started by sgw"), "{st}");
        let launcher = read_pids(&env)[0].1;

        let mut buf = [0u8; 128];
        let t0 = Instant::now();
        let mut poses = Vec::new();
        while poses.len() < 50 {
            let (n, _) = sock.recv_from(&mut buf).expect("poses arrive on the test port");
            assert_eq!(n, 48);
            let v: Vec<f64> = buf[..48].chunks(8).map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
            assert!(v.iter().all(|x| x.is_finite()));
            poses.push(v);
        }
        let fifty_took = t0.elapsed();
        let tree = descendants(&env.proc_root, launcher);
        assert!(tree.len() >= 3, "launcher, tracker and keep-alive: {tree:?}");
        assert!(start(&env, Kind::Webcam).unwrap().contains("already running"));

        let t1 = Instant::now();
        let msg = stop(&env).unwrap();
        let stop_took = t1.elapsed();
        assert!(msg.contains("stopped"), "{msg}");
        assert!(all_ended(&env, &tree), "no process left: {tree:?}");
        assert_eq!(running_kind(&env), None);
        assert_eq!(status(&env).unwrap_err().0, 1);
        assert!(!camera_settings_dir(&env).join("headtracker.pid").exists());
        sock.set_read_timeout(Some(Duration::from_millis(200))).unwrap();
        while sock.recv_from(&mut buf).is_ok() {}
        sock.set_read_timeout(Some(Duration::from_millis(1500))).unwrap();
        assert!(sock.recv_from(&mut buf).is_err(), "poses after stop");

        let base = std::env::var_os("SGW_TEST_SCRATCH").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let _ = fs::write(
            base.join("headtracker-udp-proof.txt"),
            format!(
                "start(Webcam) with the selftest profile on UDP 127.0.0.1:{port}: start returned after {:.2} s, then {} poses of 48 bytes in {:.3} s; first {:?}; last {:?}; processes {}; stop took {:.2} s, none left, no poses after stop\n",
                start_took.as_secs_f64(), poses.len(), fifty_took.as_secs_f64(), poses[0], poses[poses.len() - 1], tree.len(), stop_took.as_secs_f64()
            ),
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn webcam_without_a_camera_is_6() {
        let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let Some(bundle) = real_camera_bundle() else { return };
        let has_camera = fs::read_dir("/dev").map(|rd| rd.flatten().any(|e| e.file_name().to_string_lossy().starts_with("video"))).unwrap_or(true);
        if has_camera {
            eprintln!("SKIPPED: this PC has a camera");
            return;
        }
        let root = scratch("nocamera");
        let env = real_env(&root, bundle);
        for k in [Kind::Webcam, Kind::IrClip] {
            let (code, msg) = start(&env, k).unwrap_err();
            assert_eq!(code, EXIT_NO_CAMERA, "{msg}");
            assert!(msg.contains("no camera"), "{msg}");
            assert!(running_kind(&env).is_none() && !env.private_home.join("pids").exists());
        }
        let _ = fs::remove_dir_all(&root);
    }
}
