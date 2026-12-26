// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
use std::path::{Path, PathBuf};

use go::katago::{Event, EventExt, KataGoCommand, KataGoEngine, KataGoEngineExt};
use go::query::{EngineConfig, QueryOptions};
use go::sgf::{NodeId, Tree};

#[derive(Debug, Clone, PartialEq)]
pub struct EnginePaths {
    pub exe: String,
    pub model: String,
    pub config: String,
    pub human_model: Option<String>,
    pub opencl: bool,
    pub why: String,
    pub probe_gpu: Option<String>,
    pub gpu_auto: bool,
}

fn exists(p: &Path) -> bool {
    p.is_file()
}

#[cfg(windows)]
pub const WINDOWS_NO_ENGINE: &str = "the Go engine (THU\\katago-cpu\\katago.exe) is not in this folder, so there is no engine \
analysis and the computer cannot play its moves. Play against a person: Multiplayer, or a second player at this PC.";

fn cpu_exe(dir: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        #[cfg(target_arch = "x86_64")]
        let fast = std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma");
        #[cfg(not(target_arch = "x86_64"))]
        let fast = true;
        let slow = dir.join("katago-noavx2.exe");
        if !fast && slow.is_file() {
            return slow;
        }
        dir.join("katago.exe")
    }
    #[cfg(not(windows))]
    {
        dir.join("katago")
    }
}

pub fn sgw_root() -> Option<PathBuf> {
    if let Some(r) = std::env::var_os("SGW_ROOT") {
        return Some(PathBuf::from(r));
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut d = exe.parent().map(Path::to_path_buf);
        while let Some(dir) = d {
            if dir.join("THU/katago").is_dir() {
                return Some(dir);
            }
            d = dir.parent().map(Path::to_path_buf);
        }
    }
    let home = std::env::var_os("HOME")?;
    let r = PathBuf::from(home).join("sgw");
    r.join("THU/katago").is_dir().then_some(r)
}

pub fn want_opencl(env: Option<&str>, devices: impl FnOnce() -> usize) -> bool {
    match env {
        Some("opencl") => true,
        Some("cpu") => false,
        _ => devices() > 0,
    }
}

pub fn default_visits(opencl: bool) -> i64 {
    if opencl { 500 } else { 100 }
}

pub fn opencl_devices() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| {
        if std::env::var_os("RUSTICL_ENABLE").is_none() && has_amd_gpu() {
            unsafe { std::env::set_var("RUSTICL_ENABLE", "radeonsi") };
        }
        count_opencl_devices()
    })
}

fn has_amd_gpu() -> bool {
    std::fs::read_dir("/sys/class/drm").is_ok_and(|rd| {
        rd.flatten().any(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.starts_with("card") && !n.contains('-') && std::fs::read_to_string(e.path().join("device/vendor")).is_ok_and(|v| v.trim() == "0x1002")
        })
    })
}

#[cfg(target_os = "linux")]
fn count_opencl_devices() -> usize {
    use std::ffi::{c_char, c_int, c_uint, c_void};
    unsafe extern "C" {
        fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
        fn dlsym(h: *mut c_void, name: *const c_char) -> *mut c_void;
    }
    type GetPlatforms = unsafe extern "C" fn(c_uint, *mut *mut c_void, *mut c_uint) -> c_int;
    type GetDevices = unsafe extern "C" fn(*mut c_void, u64, c_uint, *mut *mut c_void, *mut c_uint) -> c_int;
    unsafe {
        let h = dlopen(c"libOpenCL.so.1".as_ptr(), 2);
        if h.is_null() {
            return 0;
        }
        let (a, b) = (dlsym(h, c"clGetPlatformIDs".as_ptr()), dlsym(h, c"clGetDeviceIDs".as_ptr()));
        if a.is_null() || b.is_null() {
            return 0;
        }
        let (get_platforms, get_devices): (GetPlatforms, GetDevices) = (std::mem::transmute(a), std::mem::transmute(b));
        let mut n: c_uint = 0;
        if get_platforms(0, std::ptr::null_mut(), &mut n) != 0 || n == 0 {
            return 0;
        }
        let mut plats = vec![std::ptr::null_mut::<c_void>(); n as usize];
        get_platforms(n, plats.as_mut_ptr(), std::ptr::null_mut());
        let mut total = 0usize;
        for p in plats {
            let mut d: c_uint = 0;
            if get_devices(p, 0xFFFF_FFFF, 0, std::ptr::null_mut(), &mut d) == 0 {
                total += d as usize;
            }
        }
        total
    }
}
#[cfg(not(target_os = "linux"))]
fn count_opencl_devices() -> usize {
    0
}

pub fn discover(use_py_config: bool) -> Result<EnginePaths, String> {
    discover_with(use_py_config, None)
}

pub fn discover_with(use_py_config: bool, settings: Option<&serde_json::Map<String, serde_json::Value>>) -> Result<EnginePaths, String> {
    let root = sgw_root();
    let kd = root.as_ref().map(|r| r.join("THU/katago"));
    let cpu = root.as_ref().map(|r| cpu_exe(&r.join("THU/katago-cpu")));
    let gpu = kd.as_ref().map(|k| k.join(iq_common::platform::exe_name("katago"))).filter(|p| exists(p)).or_else(|| kd.as_ref().map(|k| k.join("katago.AppDir/AppRun")));
    #[cfg(not(windows))]
    let (want_opencl, why) = (want_opencl(std::env::var("GO_KATAGO_BUILD").ok().as_deref(), opencl_devices), String::new());
    #[cfg(windows)]
    let decision = {
        let setting = settings.and_then(|c| c.get("gpu")).and_then(|v| v.as_str());
        let gpu_exe = gpu.as_ref().filter(|p| p.extension().is_some_and(|e| e == "exe"));
        crate::gpu::decide(&crate::gpu::facts_here(gpu_exe.map(PathBuf::as_path), cpu.as_deref(), setting))
    };
    #[cfg(windows)]
    let (want_opencl, why) = (decision.build == crate::gpu::Build::OpenCl, decision.why.clone());
    let pick = |a: &Option<PathBuf>, b: &Option<PathBuf>| -> Option<PathBuf> {
        let (a, b) = (a.clone().filter(|p| exists(p)), b.clone().filter(|p| exists(p)));
        a.or(b)
    };
    let (mut exe, mut opencl) = if want_opencl {
        (pick(&gpu, &cpu), true)
    } else {
        (pick(&cpu, &gpu), false)
    };
    if exe.as_ref() == gpu.as_ref() && gpu.is_some() {
        opencl = true;
    }
    let auto_exe = exe.clone();
    let mut model = kd.as_ref().map(|k| k.join("main_model.bin.gz"));
    let mut human = kd.as_ref().map(|k| k.join("b18c384nbt-humanv0.bin.gz")).filter(|p| exists(p));
    let mut config = kd.as_ref().map(|k| k.join("analysis_example.cfg"));
    if use_py_config {
        if let Some(c) = read_py_engine_config() {
            let keep = |key: &str| c.get(key).and_then(|v| v.as_str()).map(PathBuf::from).filter(|p| exists(p));
            if exe.is_none() {
                if let Some(p) = keep("katago") {
                    exe = Some(p);
                    opencl = false;
                }
            }
            model = model.filter(|p| exists(p)).or_else(|| keep("model"));
            config = config.filter(|p| exists(p)).or_else(|| keep("config"));
            human = human.or_else(|| keep("humanlike_model"));
        }
    }
    if let Some(c) = settings {
        let keep = |key: &str| c.get(key).and_then(|v| v.as_str()).map(str::trim).filter(|s| !s.is_empty() && !s.starts_with("katrain")).map(PathBuf::from).filter(|p| exists(p));
        if let Some(p) = keep("katago") {
            exe = Some(p);
            opencl = false;
        }
        model = keep("model").or(model);
        config = keep("config").or(config);
        human = keep("humanlike_model").or(human);
    }
    let env_path = |k: &str| std::env::var_os(k).map(PathBuf::from);
    if let Some(p) = env_path("GO_KATAGO_EXE") {
        exe = Some(p);
    }
    if let Some(p) = env_path("GO_KATAGO_MODEL") {
        model = Some(p);
    }
    if let Some(p) = env_path("GO_KATAGO_CONFIG") {
        config = Some(p);
    }
    if let Some(p) = env_path("GO_KATAGO_HUMAN") {
        human = Some(p);
    }
    #[cfg(windows)]
    let exe = exe.ok_or(WINDOWS_NO_ENGINE)?;
    #[cfg(not(windows))]
    let exe = exe.ok_or("KataGo not found (set SGW_ROOT or GO_KATAGO_EXE)")?;
    let model = model.filter(|p| exists(p)).ok_or("KataGo model not found (set GO_KATAGO_MODEL)")?;
    let config = config.filter(|p| exists(p)).ok_or("KataGo analysis config not found (set GO_KATAGO_CONFIG)")?;
    let chosen = auto_exe.as_ref() == Some(&exe);
    #[cfg(windows)]
    let (probe_gpu, gpu_auto) = (
        gpu.as_ref().filter(|_| chosen && decision.build == crate::gpu::Build::CpuWhileProbing).map(|g| g.to_string_lossy().into_owned()),
        chosen && opencl && decision.build == crate::gpu::Build::OpenCl && !why.contains(" says opencl"),
    );
    #[cfg(not(windows))]
    let (probe_gpu, gpu_auto) = {
        let _ = chosen;
        (None, false)
    };
    Ok(EnginePaths {
        exe: exe.to_string_lossy().into(),
        model: model.to_string_lossy().into(),
        config: config.to_string_lossy().into(),
        human_model: human.map(|p| p.to_string_lossy().into()),
        opencl,
        why: if chosen || why.is_empty() { why } else { "an engine file named in the settings or the environment".into() },
        probe_gpu,
        gpu_auto,
    })
}

fn read_py_engine_config() -> Option<serde_json::Map<String, serde_json::Value>> {
    let home = std::env::var_os("HOME")?;
    let text = std::fs::read_to_string(PathBuf::from(home).join(".katrain/config.json")).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    v.get("engine")?.as_object().cloned()
}

pub fn data_dir() -> String {
    #[cfg(windows)]
    let default = || crate::gpu::katago_home().to_string_lossy().into_owned();
    #[cfg(not(windows))]
    let default = go::katago::default_data_dir;
    std::env::var("GO_DATA_DIR").unwrap_or_else(|_| default())
}

static CFG_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub(crate) fn private_config(src: &str, data: &str) -> Result<String, String> {
    let text = std::fs::read_to_string(src).map_err(|e| format!("{src}: {e}"))?;
    let _ = std::fs::create_dir_all(data);
    let out = Path::new(data).join(format!("go_ui_analysis_{}_{}.cfg", std::process::id(), CFG_COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
    let text: String = text
        .lines()
        .map(|l| if l.trim_start().starts_with("logDir") { format!("logDir = {data}/analysis_logs") } else { l.to_string() })
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&out, text).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(out.to_string_lossy().into())
}

pub struct Analyzer {
    pub engine: KataGoEngine,
    pub paths: EnginePaths,
    private_cfg: String,
    pub pid: Option<u32>,
    pub epoch: std::sync::atomic::AtomicU64,
}

fn child_pids() -> std::collections::HashSet<u32> {
    let mut set = std::collections::HashSet::new();
    if let Ok(rd) = std::fs::read_dir("/proc/self/task") {
        for t in rd.flatten() {
            if let Ok(text) = std::fs::read_to_string(t.path().join("children")) {
                set.extend(text.split_whitespace().filter_map(|w| w.parse::<u32>().ok()));
            }
        }
    }
    set
}

fn is_katago(pid: u32) -> bool {
    std::fs::read_to_string(format!("/proc/{pid}/comm")).is_ok_and(|c| c.trim().starts_with("katago"))
}

#[cfg(unix)]
fn kill_pid(pid: u32, sig: i32) {
    unsafe extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    unsafe {
        kill(pid as i32, sig);
    }
}
#[cfg(not(unix))]
fn kill_pid(_pid: u32, _sig: i32) {}

impl Analyzer {
    pub fn start(paths: EnginePaths, visits: i64) -> Result<Analyzer, String> {
        Analyzer::start_with(paths, visits, None)
    }

    pub fn start_with(paths: EnginePaths, visits: i64, custom: Option<&str>) -> Result<Analyzer, String> {
        Analyzer::start_tuned(paths, visits, custom, 8.0, 0.04)
    }

    pub fn start_tuned(paths: EnginePaths, visits: i64, custom: Option<&str>, max_time: f64, wide_root_noise: f64) -> Result<Analyzer, String> {
        let data = data_dir();
        let cfg = if custom.is_some() { String::new() } else { private_config(&paths.config, &data)? };
        if paths.opencl && std::env::var_os("RUSTICL_ENABLE").is_none() {
            unsafe { std::env::set_var("RUSTICL_ENABLE", "radeonsi") };
        }
        let cmd = match custom {
            Some(c) => KataGoCommand::custom(c),
            None => KataGoCommand::local(&paths.exe, &paths.model, &cfg, paths.human_model.as_deref(), &data),
        };
        let config = EngineConfig { max_visits: visits, fast_visits: Some((visits / 4).max(1)), max_time, wide_root_noise, enable_ownership: true, ..Default::default() };
        let before = child_pids();
        let engine = KataGoEngine::new(cmd, config)?;
        let mut pid = engine.pid();
        if custom.is_some() {
            for _ in 0..50 {
                if let Some(p) = child_pids().difference(&before).copied().find(|p| is_katago(*p)) {
                    pid = Some(p);
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
        Ok(Analyzer { engine, paths, private_cfg: cfg, pid, epoch: std::sync::atomic::AtomicU64::new(0) })
    }

    pub fn request(&self, tree: &mut Tree, node: NodeId, fast: bool) {
        self.request_in(tree, node, fast, None, None);
    }

    pub fn request_setup(&self, tree: &mut Tree, node: NodeId, visits: i64) {
        let mut o = QueryOptions { analyze_fast: true, priority: 900, visits: Some(visits), ..Default::default() };
        o.extra_settings.insert("wideRootNoise".into(), serde_json::json!(0.03));
        let _ = self.engine.request_analysis(tree, node, &o);
    }

    pub fn request_in(&self, tree: &mut Tree, node: NodeId, fast: bool, visits: Option<i64>, region: Option<[i32; 4]>) {
        if visits.is_none() && tree.analysis_complete(node) {
            return;
        }
        let o = QueryOptions { analyze_fast: fast, priority: if fast { 900 } else { 1000 }, visits, region_of_interest: region, problem_region: true, ..Default::default() };
        let _ = self.engine.request_analysis(tree, node, &o);
    }

    pub fn request_roi(&self, tree: &mut Tree, node: NodeId, fast: bool, region: [i32; 4]) {
        let o = QueryOptions { analyze_fast: fast, priority: if fast { 900 } else { 1000 }, region_of_interest: Some(region), problem_region: false, ..Default::default() };
        let _ = self.engine.request_analysis(tree, node, &o);
    }

    pub fn new_game(&self) {
        self.epoch.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.engine.on_new_game();
        let _ = self.engine.poll_events();
    }

    pub fn poll(&self, tree: &mut Tree) -> (bool, Option<String>) {
        let mut changed = false;
        let mut err = None;
        for ev in self.engine.poll_events() {
            match &ev {
                Event::Analysis { pending, .. } => {
                    if pending.node.is_some_and(|n| n >= tree.nodes.len()) {
                        continue;
                    }
                    if ev.apply(tree).unwrap_or(false) {
                        changed = true;
                    }
                }
                Event::EngineError { message, .. } => err = Some(message.clone()),
                Event::QueryError { error, .. } => err = Some(format!("KataGo: {error}")),
                Event::Log(_) => {}
            }
        }
        (changed, err)
    }

    pub fn busy(&self) -> bool {
        !self.engine.is_idle()
    }

    pub fn stop(&self) {
        self.engine.shutdown();
        if let Some(pid) = self.pid {
            if is_katago(pid) {
                kill_pid(pid, 9);
            }
        }
        if !self.private_cfg.is_empty() {
            let _ = std::fs::remove_file(&self.private_cfg);
        }
    }
}

impl Drop for Analyzer {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_choice_follows_devices_and_env() {
        assert!(want_opencl(None, || 1));
        assert!(!want_opencl(None, || 0));
        assert!(!want_opencl(Some("cpu"), || panic!("not counted when forced")));
        assert!(want_opencl(Some("opencl"), || panic!("not counted when forced")));
        assert!(want_opencl(Some("auto"), || 2));
    }

    #[test]
    fn default_visits_follow_the_build() {
        assert_eq!(default_visits(true), 500);
        assert_eq!(default_visits(false), 100);
    }
}
